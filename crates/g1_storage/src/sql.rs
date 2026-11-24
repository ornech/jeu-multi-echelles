//! PROVISIONAL(g1-storage): pure SQL text of the storage bench (BS-I9, BS-T15) ; exit: accepted
//! decision on the durable FactLog schema. Written values are always bound parameters.
use crate::grid::{Form, Organisation, Writing};

/// Columns of the measure table: region, tick, sequence, body.
pub const COLUMNS: usize = 4;

const SCHEMA: &str = "g1_storage";
const KEY: &str = "NOT NULL, PRIMARY KEY (region, tick, sequence))";
const NO_AUTOVACUUM: &str = "WITH (autovacuum_enabled = false)";

/// Column type of the body. `Jsonb` is the witness outside the grid (BS-I10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Bytea,
    Json,
    Jsonb,
}

impl From<Form> for Body {
    fn from(form: Form) -> Self {
        match form {
            Form::Bytea => Body::Bytea,
            Form::Json => Body::Json,
        }
    }
}

impl Body {
    fn column_type(self) -> &'static str {
        match self {
            Body::Bytea => "bytea",
            Body::Json => "json",
            Body::Jsonb => "jsonb",
        }
    }

    /// The parameter is sent as text for the JSON types, so that the received text is what is stored.
    fn placeholder(self, number: usize) -> String {
        match self {
            Body::Bytea => format!("${number}"),
            Body::Json => format!("${number}::text::json"),
            Body::Jsonb => format!("${number}::text::jsonb"),
        }
    }
}

/// Statements that drop and recreate the measure schema (BS-I6, P8), to run in this order.
pub fn schema_statements(body: Body, organisation: Organisation, regions: &[u64]) -> Vec<String> {
    statements(body, organisation, regions, NO_AUTOVACUUM)
}

/// The same schema with the server's autovacuum left on: the witness outside the grid.
pub fn schema_statements_with_autovacuum(
    body: Body,
    organisation: Organisation,
    regions: &[u64],
) -> Vec<String> {
    statements(body, organisation, regions, "")
}

fn statements(
    body: Body,
    organisation: Organisation,
    regions: &[u64],
    storage_clause: &str,
) -> Vec<String> {
    let table = format!(
        "CREATE TABLE {SCHEMA}.facts (region bigint NOT NULL, tick bigint NOT NULL, sequence bigint NOT NULL, body {} {KEY}",
        body.column_type()
    );
    let with = |statement: String| {
        if storage_clause.is_empty() {
            statement
        } else {
            format!("{statement} {storage_clause}")
        }
    };
    let mut statements = vec![
        format!("DROP SCHEMA IF EXISTS {SCHEMA} CASCADE"),
        format!("CREATE SCHEMA {SCHEMA}"),
    ];
    match organisation {
        Organisation::SingleTable => statements.push(with(table)),
        Organisation::PartitionedByRegion => {
            statements.push(format!("{table} PARTITION BY LIST (region)"));
            for region in regions {
                statements.push(with(format!(
                    "CREATE TABLE {SCHEMA}.facts_r{region} PARTITION OF {SCHEMA}.facts FOR VALUES IN ({region})"
                )));
            }
        }
    }
    statements
}

/// `INSERT` of `rows` rows, four bound parameters per row.
pub fn insert_statement(body: Body, rows: usize) -> String {
    let values: Vec<String> = (0..rows)
        .map(|row| {
            let first = row * COLUMNS;
            format!(
                "(${}, ${}, ${}, {})",
                first + 1,
                first + 2,
                first + 3,
                body.placeholder(first + 4)
            )
        })
        .collect();
    format!(
        "INSERT INTO {SCHEMA}.facts (region, tick, sequence, body) VALUES {}",
        values.join(", ")
    )
}

/// Binary `COPY` (P3): the bytes are sent without any escaping.
pub fn copy_statement() -> String {
    format!("COPY {SCHEMA}.facts (region, tick, sequence, body) FROM STDIN BINARY")
}

/// The statement a writing mode uses for a tick of `tick_rows` facts.
pub fn write_statement(writing: Writing, body: Body, tick_rows: usize) -> String {
    match writing {
        Writing::TransactionPerFact => insert_statement(body, 1),
        Writing::MultiRowInsertPerTick => insert_statement(body, tick_rows),
        Writing::CopyPerTick => copy_statement(),
    }
}

/// Read-back of every fact in key order; the JSON types are read as text.
pub fn read_statement(body: Body) -> String {
    let column = match body {
        Body::Bytea => "body",
        Body::Json | Body::Jsonb => "body::text",
    };
    format!(
        "SELECT region, tick, sequence, {column} FROM {SCHEMA}.facts ORDER BY region, tick, sequence"
    )
}

/// Table size (with its out-of-line data) and index size, summed over the leaf tables.
pub fn size_statement() -> String {
    format!(
        "SELECT COALESCE(SUM(pg_table_size(c.oid)), 0)::bigint, COALESCE(SUM(pg_indexes_size(c.oid)), 0)::bigint FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = '{SCHEMA}' AND c.relkind = 'r'"
    )
}
