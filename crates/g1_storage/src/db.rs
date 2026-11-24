//! PROVISIONAL(g1-storage): the only code that talks to PostgreSQL (plan section 3) ; exit: accepted
//! decision on the durable FactLog schema. Every error names host, port and database, never the URL,
//! the user or the password (BS-I5, plan P10). The bench counts its own COMMITs here (plan P9).
use crate::batching::{self, TickSink};
use crate::grid::{Organisation, Writing};
use crate::pgconfig::PgConfig;
use crate::report::Settings;
use crate::sql::{self, Body};
use crate::verify::{FactKey, Read, Written};
use postgres::binary_copy::BinaryCopyInWriter;
use postgres::types::{ToSql, Type};
use postgres::{Client, NoTls};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DbError(pub String);

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn query_error(error: postgres::Error) -> DbError {
    match error.as_db_error() {
        Some(db) => DbError(format!("the server refused a statement: {}", db.message())),
        None => DbError("a statement failed on the connection".to_string()),
    }
}

pub struct Connection {
    client: Client,
    commits: u64,
    others: u64,
    schema: String,
}

fn as_i64(value: u64) -> i64 {
    i64::try_from(value).expect("fact keys fit a bigint")
}

impl Connection {
    /// Connects with a configuration already checked by `PgConfig::load` (BS-I5, BS-I6).
    pub fn open(config: &PgConfig) -> Result<Connection, DbError> {
        let client = config.client_config().connect(NoTls).map_err(|_| {
            DbError(format!(
                "cannot connect to {}:{} (database {}): the server did not accept the connection",
                config.host(),
                config.port(),
                config.dbname()
            ))
        })?;
        Ok(Connection {
            client,
            commits: 0,
            others: 0,
            schema: config.schema().to_string(),
        })
    }

    /// COMMITs issued by the bench on this connection (plan P9).
    /// Statements the bench sent that are not a `COMMIT` (`BEGIN`, writes, `ROLLBACK`): the ones that may
    /// take a transaction number besides the counted commits (plan P9).
    pub fn preparation_statements(&self) -> u64 {
        self.others
    }

    pub fn commits(&self) -> u64 {
        self.commits
    }

    pub fn execute_all(&mut self, statements: &[String]) -> Result<(), DbError> {
        for statement in statements {
            self.client.batch_execute(statement).map_err(query_error)?;
        }
        Ok(())
    }

    pub fn set_synchronous_commit(&mut self, on: bool) -> Result<(), DbError> {
        let value = if on { "on" } else { "off" };
        self.execute_all(&[format!("SET synchronous_commit = {value}")])
    }

    fn show(&mut self, name: &str) -> Result<String, DbError> {
        let row = self
            .client
            .query_one(&format!("SHOW {name}"), &[])
            .map_err(query_error)?;
        Ok(row.get::<_, String>(0))
    }

    pub fn server_version(&mut self) -> Result<String, DbError> {
        self.show("server_version")
    }

    pub fn settings(&mut self) -> Result<Settings, DbError> {
        Ok(Settings {
            shared_buffers: self.show("shared_buffers")?,
            wal_level: self.show("wal_level")?,
            fsync: self.show("fsync")?,
            synchronous_commit: self.show("synchronous_commit")?,
            full_page_writes: self.show("full_page_writes")?,
            wal_compression: self.show("wal_compression")?,
            checkpoint_timeout: self.show("checkpoint_timeout")?,
            max_wal_size: self.show("max_wal_size")?,
            wal_buffers: self.show("wal_buffers")?,
            commit_delay: self.show("commit_delay")?,
            wal_sync_method: self.show("wal_sync_method")?,
        })
    }

    /// Drops and recreates the measure schema (plan P8).
    pub fn reset_schema(
        &mut self,
        body: Body,
        organisation: Organisation,
        regions: &[u64],
        autovacuum: bool,
    ) -> Result<(), DbError> {
        let statements = if autovacuum {
            sql::schema_statements_with_autovacuum(&self.schema, body, organisation, regions)
        } else {
            sql::schema_statements(&self.schema, body, organisation, regions)
        };
        self.execute_all(&statements)
    }

    /// Next transaction number the server will assign (plan P9 cross-check).
    pub fn next_transaction(&mut self) -> Result<u64, DbError> {
        let row = self
            .client
            .query_one("SELECT pg_snapshot_xmax(pg_current_snapshot())::text", &[])
            .map_err(query_error)?;
        row.get::<_, String>(0)
            .parse()
            .map_err(|_| DbError("unreadable transaction number".to_string()))
    }

    /// Writes the facts of one tick, in the way of `writing`; they belong to one region and one tick.
    pub fn write_tick(
        &mut self,
        writing: Writing,
        body: Body,
        facts: &[Written],
        parameter_limit: u64,
    ) -> Result<(), DbError> {
        match writing {
            Writing::TransactionPerFact => {
                for fact in facts {
                    let mut sink = InsertSink {
                        connection: self,
                        body,
                    };
                    batching::write_tick(&mut sink, std::slice::from_ref(fact), parameter_limit)
                        .map_err(batch_error)?;
                }
                Ok(())
            }
            Writing::MultiRowInsertPerTick => {
                let mut sink = InsertSink {
                    connection: self,
                    body,
                };
                batching::write_tick(&mut sink, facts, parameter_limit)
                    .map(|_| ())
                    .map_err(batch_error)
            }
            Writing::CopyPerTick => self.copy_tick(facts),
        }
    }

    fn copy_tick(&mut self, facts: &[Written]) -> Result<(), DbError> {
        self.others += 1;
        self.client.batch_execute("BEGIN").map_err(query_error)?;
        let result = self.copy_rows(facts);
        self.finish(result)
    }

    fn copy_rows(&mut self, facts: &[Written]) -> Result<(), DbError> {
        self.others += 1;
        let writer = self
            .client
            .copy_in(&sql::copy_statement(&self.schema))
            .map_err(query_error)?;
        let types = [Type::INT8, Type::INT8, Type::INT8, Type::BYTEA];
        let mut writer = BinaryCopyInWriter::new(writer, &types);
        for fact in facts {
            let key = (
                as_i64(fact.key.region),
                as_i64(fact.key.tick),
                as_i64(fact.key.sequence),
            );
            let row: [&(dyn ToSql + Sync); 4] = [&key.0, &key.1, &key.2, &fact.bytes];
            writer.write(&row).map_err(query_error)?;
        }
        writer.finish().map_err(query_error)?;
        Ok(())
    }

    fn finish(&mut self, result: Result<(), DbError>) -> Result<(), DbError> {
        match result {
            Ok(()) => {
                self.client.batch_execute("COMMIT").map_err(query_error)?;
                self.commits += 1;
                Ok(())
            }
            Err(error) => {
                self.others += 1;
                let _ = self.client.batch_execute("ROLLBACK");
                Err(error)
            }
        }
    }

    /// Every fact in key order, the JSON types read as text (plan P7).
    pub fn read_all(&mut self, body: Body) -> Result<Vec<Read>, DbError> {
        let rows = self
            .client
            .query(&sql::read_statement(&self.schema, body), &[])
            .map_err(query_error)?;
        Ok(rows
            .iter()
            .map(|row| {
                let bytes = match body {
                    Body::Bytea => row.get::<_, Vec<u8>>(3),
                    Body::Json | Body::Jsonb => row.get::<_, String>(3).into_bytes(),
                };
                Read {
                    key: FactKey {
                        region: row.get::<_, i64>(0) as u64,
                        tick: row.get::<_, i64>(1) as u64,
                        sequence: row.get::<_, i64>(2) as u64,
                    },
                    bytes,
                }
            })
            .collect())
    }

    /// Table size (with its out-of-line data) and index size, in bytes.
    pub fn sizes(&mut self) -> Result<(u64, u64), DbError> {
        let row = self
            .client
            .query_one(&sql::size_statement(&self.schema), &[])
            .map_err(query_error)?;
        Ok((row.get::<_, i64>(0) as u64, row.get::<_, i64>(1) as u64))
    }
}

fn batch_error(error: batching::BatchError<DbError>) -> DbError {
    DbError(error.to_string())
}

/// Insert path: one transaction per tick, any number of multi-row `INSERT`s.
struct InsertSink<'a> {
    connection: &'a mut Connection,
    body: Body,
}

impl TickSink<Written> for InsertSink<'_> {
    type Error = DbError;

    fn begin(&mut self) -> Result<(), DbError> {
        self.connection.others += 1;
        self.connection
            .client
            .batch_execute("BEGIN")
            .map_err(query_error)
    }

    fn insert(&mut self, rows: &[Written]) -> Result<(), DbError> {
        let integers: Vec<i64> = rows
            .iter()
            .flat_map(|fact| {
                [
                    as_i64(fact.key.region),
                    as_i64(fact.key.tick),
                    as_i64(fact.key.sequence),
                ]
            })
            .collect();
        let texts: Vec<String> = match self.body {
            Body::Bytea => Vec::new(),
            Body::Json | Body::Jsonb => rows
                .iter()
                .map(|fact| String::from_utf8_lossy(&fact.bytes).into_owned())
                .collect(),
        };
        let mut params: Vec<&(dyn ToSql + Sync)> = Vec::with_capacity(rows.len() * sql::COLUMNS);
        for (index, fact) in rows.iter().enumerate() {
            params.push(&integers[index * 3]);
            params.push(&integers[index * 3 + 1]);
            params.push(&integers[index * 3 + 2]);
            match self.body {
                Body::Bytea => params.push(&fact.bytes),
                Body::Json | Body::Jsonb => params.push(&texts[index]),
            }
        }
        self.connection.others += 1;
        let result = self
            .connection
            .client
            .execute(
                &sql::insert_statement(&self.connection.schema, self.body, rows.len()),
                &params,
            )
            .map(|_| ())
            .map_err(query_error);
        if result.is_err() {
            self.connection.others += 1;
            let _ = self.connection.client.batch_execute("ROLLBACK");
        }
        result
    }

    fn commit(&mut self) -> Result<(), DbError> {
        self.connection
            .client
            .batch_execute("COMMIT")
            .map_err(query_error)?;
        self.connection.commits += 1;
        Ok(())
    }
}
