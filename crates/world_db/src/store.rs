//! Import, freshness check and reading of the `monde` schema.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use postgres::{Client, IsolationLevel, Transaction};
use serde_json::Value;
use world::{Cause, Layout, LoadError, Location, Notice, Sources, Table};

use crate::config::PgConfig;
use crate::error::DbError;
use crate::{WorldData, files};

/// Region used to submit the facts when an import checks the data: the kernel is then dropped.
const CHECK_REGION: &str = "r1";
const RANK: &str = "rang";

/// A file that differs between the repository and the last import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drift {
    pub file: String,
    pub kind: DriftKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriftKind {
    Added,
    Removed,
    Changed,
}

impl DriftKind {
    pub fn code(self) -> &'static str {
        match self {
            DriftKind::Added => "added",
            DriftKind::Removed => "removed",
            DriftKind::Changed => "changed",
        }
    }
}

/// Refuses an integer that a `bigint` column cannot hold.
fn check_range(sources: &Sources) -> Result<(), DbError> {
    for table in sources.catalogue.values().chain(sources.world.values()) {
        for (index, row) in table.rows.iter().enumerate() {
            let too_large = row.as_object().into_iter().flatten().find(|(_, value)| {
                value
                    .as_u64()
                    .is_some_and(|number| i64::try_from(number).is_err())
            });
            if let Some((column, _)) = too_large {
                // The place of the sheet for a row taken from one.
                let at = sources.place(Location {
                    file: table.file.clone(),
                    line: Some(index + 1),
                    column: Some(column.clone()),
                });
                return Err(DbError::ValueOutOfRange { at });
            }
        }
    }
    Ok(())
}

/// Rebuilds the `monde` schema from the files under `root`, in one transaction. The files are
/// first checked as a loading would check them: refused data never reaches the database (WD-I3).
/// Returns what the loading leaves out of the imported data.
pub fn import(config: &PgConfig, root: &Path) -> Result<Vec<Notice>, DbError> {
    let layout = Layout::under(root);
    let sources = world::read_sources(&layout)?;
    check_range(&sources)?;
    world::load_sources(CHECK_REGION, &sources)?;
    world::read_time(&layout)?;
    let parameters = files::parameters(&layout)?;
    let fingerprints = files::fingerprints(root)?;
    let path = root.join(files::DEFINITION);
    let definition = std::fs::read_to_string(&path)
        .map_err(|_| LoadError::at(Cause::Unreadable, &path.display().to_string(), None, None))?;

    let mut client = config.connect()?;
    let mut transaction = client.transaction()?;
    transaction.batch_execute("drop schema if exists monde cascade")?;
    transaction.batch_execute(&definition)?;
    for (name, table) in sources.catalogue.iter().chain(sources.world.iter()) {
        insert_rows(&mut transaction, name, table)?;
    }
    for (name, text) in &parameters {
        transaction.execute(
            "insert into monde.\"parametre\" values ($1, $2::text::json)",
            &[name, text],
        )?;
    }
    for (file, fingerprint) in &fingerprints {
        transaction.execute(
            "insert into monde.\"import\" values ($1, $2)",
            &[file, fingerprint],
        )?;
    }
    transaction.commit()?;
    Ok(world::notices(&sources))
}

/// What a loading leaves out of the files under `root`; nothing for data a loading refuses, which
/// the drift of the files already shows.
pub fn file_notices(root: &Path) -> Vec<Notice> {
    match world::read_sources(&Layout::under(root)) {
        Ok(sources) if world::load_sources(CHECK_REGION, &sources).is_ok() => {
            world::notices(&sources)
        }
        _ => Vec::new(),
    }
}

/// `name` comes from a table schema of the repository: the loader refuses any other file.
fn insert_rows(
    transaction: &mut Transaction<'_>,
    name: &str,
    table: &Table,
) -> Result<(), DbError> {
    let statement = transaction.prepare(&format!(
        "insert into monde.\"{name}\" \
         select * from json_populate_record(null::monde.\"{name}\", $1::text::json)"
    ))?;
    for (rank, row) in table.rows.iter().enumerate() {
        let mut row = row.clone();
        if let Some(object) = row.as_object_mut() {
            object.insert(RANK.to_owned(), Value::from(rank));
        }
        transaction.execute(&statement, &[&row.to_string()])?;
    }
    Ok(())
}

/// Names of the tables of the `monde` schema; refuses a schema that is not there.
fn existing_tables(client: &mut impl postgres::GenericClient) -> Result<BTreeSet<String>, DbError> {
    if client
        .query_opt("select 1 from pg_namespace where nspname = 'monde'", &[])?
        .is_none()
    {
        return Err(DbError::WorldMissing);
    }
    Ok(client
        .query(
            "select tablename::text from pg_tables where schemaname = 'monde'",
            &[],
        )?
        .iter()
        .map(|row| row.get(0))
        .collect())
}

fn require(tables: &BTreeSet<String>, name: &str) -> Result<(), DbError> {
    if tables.contains(name) {
        Ok(())
    } else {
        Err(DbError::WorldIncomplete {
            table: name.to_owned(),
        })
    }
}

/// The rows of a table in file order; a null column is an absent key.
fn rows(transaction: &mut Transaction<'_>, name: &str) -> Result<Vec<Value>, DbError> {
    let query = format!("select row_to_json(t)::text from monde.\"{name}\" t order by \"{RANK}\"");
    transaction
        .query(&query, &[])?
        .iter()
        .map(|row| {
            let text: String = row.get(0);
            let mut value: Value = serde_json::from_str(&text)
                .map_err(|_| LoadError::at(Cause::NotJson, name, None, None))?;
            if let Some(object) = value.as_object_mut() {
                object.retain(|key, cell| key != RANK && !cell.is_null());
            }
            Ok(value)
        })
        .collect()
}

/// The content of the world parameter `name`; `None` when the world has none.
fn parameter(transaction: &mut Transaction<'_>, name: &str) -> Result<Option<Value>, DbError> {
    let row = transaction.query_opt(
        "select contenu::text from monde.\"parametre\" where nom = $1",
        &[&name],
    )?;
    row.map(|row| {
        let text: String = row.get(0);
        serde_json::from_str(&text)
            .map_err(|_| LoadError::at(Cause::NotJson, "monde.parametre", None, None).into())
    })
    .transpose()
}

/// Reads the whole world in one read-only transaction, so that a concurrent import never mixes
/// two states. The table schemas, rules and fact types come from the repository.
pub fn read(config: &PgConfig, root: &Path) -> Result<WorldData, DbError> {
    let layout = Layout::under(root);
    let schemas = world::read_schemas(&layout)?;
    let definitions = world::read_definitions(&layout)?;
    let mut client: Client = config.connect()?;
    let mut transaction = client
        .build_transaction()
        .isolation_level(IsolationLevel::RepeatableRead)
        .read_only(true)
        .start()?;
    let tables = existing_tables(&mut transaction)?;
    let mut catalogue = BTreeMap::new();
    let mut world_tables = BTreeMap::new();
    for (name, schema) in &schemas {
        require(&tables, name)?;
        let rows = rows(&mut transaction, name)?;
        if rows.is_empty() {
            continue;
        }
        let table = Table {
            file: format!("monde.{name}"),
            rows,
        };
        if schema["x-scope"].as_str() == Some("catalogue") {
            catalogue.insert(name.clone(), table);
        } else {
            world_tables.insert(name.clone(), table);
        }
    }
    require(&tables, "parametre")?;
    let place = "monde.parametre";
    let data = parameter(&mut transaction, "temps")?
        .ok_or_else(|| LoadError::at(Cause::Unreadable, place, None, None))?;
    let time = world::check_time(&layout, &data, place)?;
    let retention = match parameter(&mut transaction, "conservation")? {
        Some(data) => Some(world::check_retention(&layout, &data, place, time.k)?),
        None => None,
    };
    transaction.commit()?;
    Ok(WorldData {
        sources: Sources {
            schemas,
            catalogue,
            world: world_tables,
            definitions,
            retention,
            // The database holds the rows of the sheets, not the sheets.
            origins: BTreeMap::new(),
            crew_max_hp: None,
            needs: None,
            interception: None,
            reputation: None,
            guests: None,
            customs: None,
            // The name lists stay with the genesis sheets, outside the database.
            inhabitant_names: None,
        },
        time,
    })
}

/// The files that changed since the last import, in path order.
pub fn check(config: &PgConfig, root: &Path) -> Result<Vec<Drift>, DbError> {
    let current = files::fingerprints(root)?;
    let mut client = config.connect()?;
    let tables = existing_tables(&mut client)?;
    require(&tables, "import")?;
    let imported: BTreeMap<String, String> = client
        .query("select fichier, empreinte from monde.\"import\"", &[])?
        .iter()
        .map(|row| (row.get(0), row.get(1)))
        .collect();
    let names: BTreeSet<&String> = current.keys().chain(imported.keys()).collect();
    Ok(names
        .into_iter()
        .filter_map(|file| {
            let kind = match (current.get(file), imported.get(file)) {
                (Some(_), None) => DriftKind::Added,
                (None, Some(_)) => DriftKind::Removed,
                (Some(now), Some(then)) if now != then => DriftKind::Changed,
                _ => return None,
            };
            Some(Drift {
                file: file.clone(),
                kind,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sources(value: u64) -> Sources {
        let table = Table {
            file: "lieu.json".to_owned(),
            rows: vec![json!({"id": 1}), json!({"id": value})],
        };
        Sources {
            world: BTreeMap::from([("lieu".to_owned(), table)]),
            ..Sources::default()
        }
    }

    // Section 3.5: an integer beyond `bigint` is refused before the database is touched.
    #[test]
    fn an_integer_beyond_bigint_is_refused_with_its_place() {
        assert!(check_range(&sources(i64::MAX as u64)).is_ok());
        let error = check_range(&sources(i64::MAX as u64 + 1)).expect_err("too large");
        assert_eq!(error.code(), "value_out_of_range");
        assert_eq!(error.location(), "lieu.json:2:id");
    }

    // Catalogue sheets, section 3.6: for a row taken from a sheet, the place is the sheet's.
    #[test]
    fn an_integer_beyond_bigint_in_a_sheet_names_the_sheet() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut sources = world::read_sources(&Layout::under(&root)).expect("the files");
        let declared = sources
            .catalogue
            .get_mut("declarer_systeme")
            .expect("a table");
        let row = &mut declared.rows[0];
        row["valeur"] = json!(u64::MAX);
        let expected = format!(
            "equipements/{}.json:proprietes/{}",
            row["systeme_embarque"].as_str().expect("a system"),
            row["propriete"].as_str().expect("a property")
        );
        let error = check_range(&sources).expect_err("too large");
        assert!(
            error.location().ends_with(&expected),
            "{}",
            error.location()
        );
    }
}
