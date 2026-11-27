//! Reading the files: schemas of the tables, catalogue, reference world.
//! This is the only place that touches the disk.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::{Cause, LoadError};
use crate::retention::{RetentionParameters, read_retention};

/// The directories the loader reads.
#[derive(Clone, Debug)]
pub struct Layout {
    pub schemas: PathBuf,
    pub catalogue: PathBuf,
    pub world: PathBuf,
    /// Directory of the world parameters (not tables): `temps.json`, `conservation.json`.
    pub parameters: PathBuf,
    /// Directory of the hand-written schemas of the parameters.
    pub parameter_schemas: PathBuf,
    /// Rule files: `<key>.toml`.
    pub rules: PathBuf,
    /// Fact type schemas: `<name>.v<version>.schema.json`.
    pub fact_schemas: PathBuf,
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
            rules: root.join("regles"),
            fact_schemas: root.join("schemas/facts"),
        }
    }
}

/// The rows of one table and the file they come from.
#[derive(Clone, Debug)]
pub struct Table {
    pub file: String,
    pub rows: Vec<Value>,
}

/// A text file of the repository, read as it is.
#[derive(Clone, Debug)]
pub struct TextFile {
    pub file: String,
    pub text: String,
}

/// The rules and fact types of the repository. They are read from files wherever the rows
/// come from.
#[derive(Clone, Debug, Default)]
pub struct Definitions {
    /// Rule files, by rule key (the file stem).
    pub rules: BTreeMap<String, TextFile>,
    /// Fact type schemas, by `<name>.v<version>`.
    pub fact_schemas: BTreeMap<String, TextFile>,
    /// Directory of the fact type schemas, to name a missing one.
    pub fact_schema_directory: PathBuf,
}

/// Everything read, tables by name (the file stem). Fields are public so that
/// a test can alter the data in memory before checking it.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    pub schemas: BTreeMap<String, Value>,
    pub catalogue: BTreeMap<String, Table>,
    pub world: BTreeMap<String, Table>,
    pub definitions: Definitions,
    /// Which facts are kept and for how long; `None`: the world never deletes a fact.
    pub retention: Option<RetentionParameters>,
}

pub(crate) fn read_json(path: &Path) -> Result<Value, LoadError> {
    let file = path.display().to_string();
    let text = std::fs::read_to_string(path)
        .map_err(|_| LoadError::at(Cause::Unreadable, &file, None, None))?;
    serde_json::from_str(&text).map_err(|_| LoadError::at(Cause::NotJson, &file, None, None))
}

/// Checks a parameter already read against its schema, `schema` among the parameter schemas of
/// `layout`, then that it carries a status and a source. `file` names its origin in errors.
pub(crate) fn check_parameter(
    layout: &Layout,
    schema: &str,
    data: &Value,
    file: &str,
) -> Result<(), LoadError> {
    let schema = read_json(&layout.parameter_schemas.join(schema))?;
    let validator =
        jsonschema::draft202012::new(&schema).map_err(|_| LoadError::new(Cause::SchemaInvalid))?;
    if let Some(e) = validator.iter_errors(data).next() {
        let path = e.instance_path().to_string();
        let col = path.trim_start_matches('/');
        return Err(LoadError::at(
            Cause::SchemaViolation,
            file,
            None,
            (!col.is_empty()).then_some(col),
        ));
    }
    for key in ["statut", "source"] {
        if data.get(key).is_none() {
            return Err(LoadError::at(
                Cause::ValueWithoutStatusOrSource,
                file,
                None,
                Some(key),
            ));
        }
    }
    Ok(())
}

/// The files of `dir` with the extension `extension`, sorted.
fn files(dir: &Path, extension: &str) -> Result<Vec<PathBuf>, LoadError> {
    // A missing directory is an empty set of files (Q9: absent = empty).
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(Vec::new());
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == extension))
        .collect();
    files.sort();
    Ok(files)
}

fn json_files(dir: &Path) -> Result<Vec<PathBuf>, LoadError> {
    files(dir, "json")
}

/// The files of `dir` ending in `suffix`, by their name without it.
fn read_texts(
    dir: &Path,
    extension: &str,
    suffix: &str,
) -> Result<BTreeMap<String, TextFile>, LoadError> {
    let mut texts = BTreeMap::new();
    for path in files(dir, extension)? {
        let file = path.display().to_string();
        let Some(name) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(suffix))
        else {
            continue;
        };
        let text = std::fs::read_to_string(&path)
            .map_err(|_| LoadError::at(Cause::Unreadable, &file, None, None))?;
        texts.insert(name.to_string(), TextFile { file, text });
    }
    Ok(texts)
}

/// Reads the rule files and the fact type schemas of `layout`.
pub fn read_definitions(layout: &Layout) -> Result<Definitions, LoadError> {
    Ok(Definitions {
        rules: read_texts(&layout.rules, "toml", ".toml")?,
        fact_schemas: read_texts(&layout.fact_schemas, "json", ".schema.json")?,
        fact_schema_directory: layout.fact_schemas.clone(),
    })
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

/// Reads the schemas, then the catalogue, the world, the rules and the fact types.
pub fn read_sources(layout: &Layout) -> Result<Sources, LoadError> {
    let schemas = read_schemas(layout)?;
    Ok(Sources {
        catalogue: read_tables(&layout.catalogue, "catalogue", &schemas)?,
        world: read_tables(&layout.world, "world", &schemas)?,
        definitions: read_definitions(layout)?,
        retention: read_retention(layout)?,
        schemas,
    })
}
