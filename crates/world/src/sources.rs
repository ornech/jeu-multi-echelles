//! Reading the files: schemas of the tables, catalogue, reference world.
//! This is the only place that touches the disk.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::{Cause, LoadError, Location};
use crate::retention::{RetentionParameters, read_retention};
use crate::sheets::{self, RowOrigin, SHEET_TABLES};

/// The directories the loader reads.
#[derive(Clone, Debug)]
pub struct Layout {
    pub schemas: PathBuf,
    pub catalogue: PathBuf,
    /// Directory of the hand-written schemas of the catalogue sheets.
    pub sheet_schemas: PathBuf,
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
            sheet_schemas: root.join("schemas/fiches"),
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
    /// Where each row taken from a sheet was written, by table name, in the order of the rows.
    pub origins: BTreeMap<String, Vec<RowOrigin>>,
    pub world: BTreeMap<String, Table>,
    pub definitions: Definitions,
    /// Which facts are kept and for how long; `None`: the world never deletes a fact.
    pub retention: Option<RetentionParameters>,
    /// Health of each individual crew member in the starting world.
    pub crew_max_hp: Option<NonZeroU32>,
    /// Hunger and tiredness of the played characters; `None`: they have none.
    pub needs: Option<kernel::NeedsPolicy>,
    /// Pirates on the way of the loaded vessels; `None`: nobody attacks.
    pub interception: Option<kernel::InterceptionPolicy>,
    /// What the deeds of a carrier change in its clients' eyes; `None`: nothing.
    pub reputation: Option<kernel::ReputationPolicy>,
    /// Players in the crew of another one; `None`: nobody may invite.
    pub guests: Option<kernel::GuestPolicy>,
    /// What each State forbids to bring in, and its customs; `None`: nothing is inspected.
    pub customs: Option<kernel::CustomsPolicy>,
    /// The given and family names of the population, which materialized inhabitants are
    /// named from (QC-R4).
    pub inhabitant_names: Option<(Vec<String>, Vec<String>)>,
}

impl Sources {
    pub fn with_crew_max_hp(mut self, max_hp: NonZeroU32) -> Self {
        self.crew_max_hp = Some(max_hp);
        self
    }
    pub fn with_needs(mut self, needs: kernel::NeedsPolicy) -> Self {
        self.needs = Some(needs);
        self
    }
    pub fn with_interception(mut self, interception: kernel::InterceptionPolicy) -> Self {
        self.interception = Some(interception);
        self
    }
    pub fn with_reputation(mut self, reputation: kernel::ReputationPolicy) -> Self {
        self.reputation = Some(reputation);
        self
    }
    pub fn with_guests(mut self, guests: kernel::GuestPolicy) -> Self {
        self.guests = Some(guests);
        self
    }
    pub fn with_customs(mut self, customs: kernel::CustomsPolicy) -> Self {
        self.customs = Some(customs);
        self
    }
    /// What the zero state of these sources comes with.
    pub fn policies(&self) -> kernel::Policies {
        kernel::Policies {
            crew_max_hp: self.crew_max_hp,
            needs: self.needs,
            interception: self.interception.clone(),
            reputation: self.reputation.clone(),
            guests: self.guests.clone(),
            customs: self.customs.clone(),
        }
    }
    pub fn with_inhabitant_names(mut self, given: Vec<String>, family: Vec<String>) -> Self {
        self.inhabitant_names = Some((given, family));
        self
    }
    /// The same catalogue and definitions with the tables of the world replaced by `rows`, those
    /// a starting world develops (`specs/noyau/genese-du-monde-de-depart.md`, section 2). The
    /// parameters of the reference world do not follow: a starting world without its own
    /// retention never deletes a fact.
    pub fn with_world_rows<'a>(
        mut self,
        rows: impl IntoIterator<Item = (&'a str, Vec<Value>)>,
    ) -> Self {
        self.world = rows
            .into_iter()
            .map(|(name, rows)| {
                let table = Table {
                    file: format!("monde-depart/{name}"),
                    rows,
                };
                (name.to_string(), table)
            })
            .collect();
        self.retention = None;
        self
    }

    /// The place to report for `at`: the sheet and the field for a row taken from a sheet,
    /// `at` itself for any other.
    pub fn place(&self, mut at: Location) -> Location {
        if let Some(line) = at.line
            && let Some((name, _)) = self.catalogue.iter().find(|(_, t)| t.file == at.file)
            && let Some(origin) = self.origins.get(name).and_then(|rows| rows.get(line - 1))
        {
            at.file.clone_from(&origin.file);
            at.line = None;
            at.column = at.column.map(|c| origin.field(&c).to_string());
        }
        at
    }

    /// The refusal `error`, at the place to report.
    pub(crate) fn locate(&self, mut error: LoadError) -> LoadError {
        error.location = error.location.map(|at| self.place(at));
        error
    }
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

pub(crate) fn json_files(dir: &Path) -> Result<Vec<PathBuf>, LoadError> {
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
    renamed: &[(&str, &str)],
) -> Result<BTreeMap<String, Table>, LoadError> {
    let mut tables = BTreeMap::new();
    for path in json_files(dir)? {
        let name = renamed
            .iter()
            .find(|(file, _)| *file == table_name(&path))
            .map_or_else(|| table_name(&path), |(_, table)| (*table).to_string());
        let file = path.display().to_string();
        // A table the sheets give has no file of its own.
        let in_scope = !SHEET_TABLES.contains(&name.as_str())
            && schemas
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
    // Two files of the catalogue carry the name the specification gives them, not the one of
    // their table (`specs/noyau/classes-et-prereglages.md`, section 3).
    let renamed = [("systemes", "categorie_de_systeme"), ("sortes", "sorte")];
    let mut catalogue = read_tables(&layout.catalogue, "catalogue", &schemas, &renamed)?;
    let sheets = {
        let categories: BTreeSet<&str> = catalogue
            .get("categorie_de_systeme")
            .into_iter()
            .flat_map(|t| &t.rows)
            .filter_map(|row| row["id"].as_str())
            .collect();
        // The class values the sheets give, under the properties the conventions name.
        let convention = |table: &str, column: &str| -> Option<String> {
            catalogue.get(table)?.rows.first()?[column]
                .as_str()
                .map(str::to_string)
        };
        let class_values = [(
            convention("convention_de_cargaison", "places_de_caissons"),
            "soute/caissons",
        )]
        .into_iter()
        .filter_map(|(property, path)| Some((property?, path)))
        .collect::<Vec<_>>();
        sheets::read(layout, &categories, &class_values)?
    };
    catalogue.extend(sheets.tables);
    Ok(Sources {
        catalogue,
        origins: sheets.origins,
        world: read_tables(&layout.world, "world", &schemas, &[])?,
        definitions: read_definitions(layout)?,
        retention: read_retention(layout)?,
        crew_max_hp: None,
        needs: None,
        interception: None,
        reputation: None,
        guests: None,
        customs: None,
        inhabitant_names: None,
        schemas,
    })
}
