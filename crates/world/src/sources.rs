//! Reading the files: schemas of the tables, catalogue, reference world.
//! This is the only place that touches the disk.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::{Cause, LoadError};

/// The three directories the loader reads.
#[derive(Clone, Debug)]
pub struct Layout {
    pub schemas: PathBuf,
    pub catalogue: PathBuf,
    pub world: PathBuf,
    /// Directory of the world parameters (not tables): `temps.json`.
    pub parameters: PathBuf,
    /// Directory of the hand-written schemas of the parameters.
    pub parameter_schemas: PathBuf,
}

impl Layout {
    /// The layout of the repository whose root is `root`.
    pub fn under(root: &Path) -> Self {
        Layout {
            schemas: root.join("schemas/tables"),
            catalogue: root.join("data/catalogue"),
            world: root.join("data/monde-reference"),
            parameters: root.join("data/monde-reference/parametres"),
            parameter_schemas: root.join("schemas/parametres"),
        }
    }
}

/// The rows of one table and the file they come from.
#[derive(Clone, Debug)]
pub struct Table {
    pub file: String,
    pub rows: Vec<Value>,
}

/// Everything read, by table name (the file stem). Fields are public so that
/// a test can alter the data in memory before checking it.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    pub schemas: BTreeMap<String, Value>,
    pub catalogue: BTreeMap<String, Table>,
    pub world: BTreeMap<String, Table>,
}

pub(crate) fn read_json(path: &Path) -> Result<Value, LoadError> {
    let file = path.display().to_string();
    let text = std::fs::read_to_string(path)
        .map_err(|_| LoadError::at(Cause::Unreadable, &file, None, None))?;
    serde_json::from_str(&text).map_err(|_| LoadError::at(Cause::NotJson, &file, None, None))
}

fn json_files(dir: &Path) -> Result<Vec<PathBuf>, LoadError> {
    // A missing directory is an empty set of tables (Q9: absent = empty).
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(Vec::new());
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    Ok(files)
}

fn table_name(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn read_tables(
    dir: &Path,
    scope: &str,
    schemas: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, Table>, LoadError> {
    let mut tables = BTreeMap::new();
    for path in json_files(dir)? {
        let name = table_name(&path);
        let file = path.display().to_string();
        let in_scope = schemas
            .get(&name)
            .is_some_and(|s| s["x-scope"].as_str() == Some(scope));
        if !in_scope {
            return Err(LoadError::at(Cause::UnknownTable, &file, None, None));
        }
        let Value::Array(rows) = read_json(&path)? else {
            return Err(LoadError::at(Cause::NotAnArray, &file, None, None));
        };
        tables.insert(name, Table { file, rows });
    }
    Ok(tables)
}

/// Reads the table schemas of `layout`, by table name. They are a format contract of the
/// repository, wherever the rows come from.
pub fn read_schemas(layout: &Layout) -> Result<BTreeMap<String, Value>, LoadError> {
    let mut schemas = BTreeMap::new();
    for path in json_files(&layout.schemas)? {
        let name = table_name(&path)
            .strip_suffix(".schema")
            .map(str::to_string)
            .unwrap_or_default();
        schemas.insert(name, read_json(&path)?);
    }
    Ok(schemas)
}

/// Reads the schemas, then the catalogue and the world.
pub fn read_sources(layout: &Layout) -> Result<Sources, LoadError> {
    let schemas = read_schemas(layout)?;
    Ok(Sources {
        catalogue: read_tables(&layout.catalogue, "catalogue", &schemas)?,
        world: read_tables(&layout.world, "world", &schemas)?,
        schemas,
    })
}
