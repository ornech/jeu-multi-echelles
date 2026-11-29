//! Catalogue sheets (`specs/noyau/fiches-de-catalogue.md`): one file per vessel module and per
//! vessel class. They become the rows of five catalogue tables, so that everything after the
//! reading is the same as for the other tables.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::error::{Cause, LoadError};
use crate::sources::{Layout, Table, json_files, read_json};

/// The tables the sheets give. No file of the catalogue may carry their name.
pub(crate) const SHEET_TABLES: [&str; 5] = [
    "modele_d_equipement",
    "declarer",
    "type_de_vaisseau",
    "systeme_prevu",
    "emporter",
];

/// The directories of the catalogue that hold the sheets: modules, then classes.
pub fn sheet_directories(layout: &Layout) -> [PathBuf; 2] {
    [
        layout.catalogue.join("modules"),
        layout.catalogue.join("classes-de-vaisseau"),
    ]
}

/// The mentions a value inherits from its sheet, in the pairs a correction replaces.
const PAIRS: [[&str; 2]; 2] = [["statut", "source"], ["provisoire", "remplace_par"]];

/// Where a row taken from a sheet was written.
#[derive(Clone, Debug)]
pub struct RowOrigin {
    pub file: String,
    /// The field of the sheet behind a column, when their names differ.
    fields: BTreeMap<String, String>,
}

impl RowOrigin {
    pub(crate) fn field<'a>(&'a self, column: &'a str) -> &'a str {
        self.fields.get(column).map_or(column, String::as_str)
    }
}

/// The rows the sheets give and where each was written, both by table name.
#[derive(Default)]
pub(crate) struct Sheets {
    pub(crate) tables: BTreeMap<String, Table>,
    pub(crate) origins: BTreeMap<String, Vec<RowOrigin>>,
}

impl Sheets {
    fn push(&mut self, layout: &Layout, table: &str, row: Value, origin: RowOrigin) {
        self.tables
            .entry(table.to_string())
            .or_insert_with(|| Table {
                // No such file: it names the table in a refusal, which `Sources::locate`
                // turns into the sheet and the field.
                file: layout
                    .catalogue
                    .join(format!("{table}.json"))
                    .display()
                    .to_string(),
                rows: Vec::new(),
            })
            .rows
            .push(row);
        self.origins
            .entry(table.to_string())
            .or_default()
            .push(origin);
    }
}

/// One sheet, checked against its schema.
struct Sheet {
    id: String,
    file: String,
    content: Value,
}

impl Sheet {
    fn refused(&self, cause: Cause, field: &str) -> LoadError {
        LoadError::at(cause, &self.file, None, Some(field))
    }

    fn origin(&self, fields: impl IntoIterator<Item = (&'static str, String)>) -> RowOrigin {
        RowOrigin {
            file: self.file.clone(),
            fields: fields
                .into_iter()
                .map(|(column, field)| (column.to_string(), field))
                .collect(),
        }
    }

    fn text(&self, field: &str) -> &str {
        self.content[field].as_str().unwrap_or_default()
    }
}

/// The columns `names` of the sheet, as the row of a table.
fn head(sheet: &Sheet, names: &[&str]) -> Map<String, Value> {
    names
        .iter()
        .map(|name| (name.to_string(), sheet.content[*name].clone()))
        .collect()
}

/// Gives `row` the mentions of `pairs`: those `written` corrects, else those of the sheet.
fn inherit(
    row: &mut Map<String, Value>,
    fields: &mut Vec<(&'static str, String)>,
    sheet: &Sheet,
    written: &Value,
    path: &str,
    pairs: &[[&'static str; 2]],
) {
    for pair in pairs {
        for name in *pair {
            if let Some(value) = written.get(name) {
                row.insert(name.to_string(), value.clone());
                fields.push((name, format!("{path}/{name}")));
            } else if let Some(value) = sheet.content.get(name) {
                row.insert(name.to_string(), value.clone());
            }
        }
    }
}

/// The field a schema violation concerns: where it was found, then the name it is about.
fn violated_field(error: &jsonschema::ValidationError) -> Option<String> {
    use jsonschema::error::ValidationErrorKind as Kind;
    let at = error.instance_path().to_string();
    let name = match error.kind() {
        Kind::Required { property } => property.as_str().map(str::to_string),
        Kind::AdditionalProperties { unexpected } => unexpected.first().cloned(),
        _ => None,
    };
    let parts: Vec<&str> = [Some(at.trim_start_matches('/')), name.as_deref()]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// The sheets of `directory`, by ascending identifier, checked against `schema`.
fn read_directory(directory: &Path, schema: &Path) -> Result<Vec<Sheet>, LoadError> {
    let mut paths = json_files(directory)?;
    paths.sort_by_key(|path| path.file_stem().map(|stem| stem.to_os_string()));
    let schema = read_json(schema)?;
    let validator =
        jsonschema::draft202012::new(&schema).map_err(|_| LoadError::new(Cause::SchemaInvalid))?;
    let mut sheets = Vec::new();
    for path in paths {
        let file = path.display().to_string();
        let content = read_json(&path)?;
        if let Some(e) = validator.iter_errors(&content).next() {
            let field = violated_field(&e);
            return Err(LoadError::at(
                Cause::SchemaViolation,
                &file,
                None,
                field.as_deref(),
            ));
        }
        let sheet = Sheet {
            id: content["id"].as_str().unwrap_or_default().to_string(),
            file,
            content,
        };
        for name in PAIRS[0] {
            if sheet.content.get(name).is_none() {
                return Err(sheet.refused(Cause::ValueWithoutStatusOrSource, name));
            }
        }
        if path.file_stem().and_then(|stem| stem.to_str()) != Some(sheet.id.as_str()) {
            return Err(sheet.refused(Cause::SheetNameMismatch, "id"));
        }
        sheets.push(sheet);
    }
    Ok(sheets)
}

/// The rows of a module sheet: the module, then its values by ascending property.
fn module(sheets: &mut Sheets, layout: &Layout, sheet: &Sheet) {
    let row = head(
        sheet,
        &["id", "designation", "categorie_de_systeme", "etat_initial"],
    );
    sheets.push(
        layout,
        "modele_d_equipement",
        Value::Object(row),
        sheet.origin([]),
    );
    let mut properties: Vec<(&String, &Value)> = sheet.content["proprietes"]
        .as_object()
        .into_iter()
        .flatten()
        .collect();
    properties.sort_by_key(|(name, _)| *name);
    for (property, written) in properties {
        let path = format!("proprietes/{property}");
        let (value, value_field) = match written.get("valeur") {
            Some(value) => (value, format!("{path}/valeur")),
            None => (written, path.clone()),
        };
        let mut row = Map::from_iter([
            ("modele_d_equipement".to_string(), json!(sheet.id)),
            ("propriete".to_string(), json!(property)),
            ("valeur".to_string(), value.clone()),
        ]);
        let mut fields = vec![
            ("modele_d_equipement", "id".to_string()),
            ("propriete", path.clone()),
            ("valeur", value_field),
        ];
        inherit(&mut row, &mut fields, sheet, written, &path, &PAIRS);
        sheets.push(layout, "declarer", Value::Object(row), sheet.origin(fields));
    }
}

/// The rows of a class sheet: the class, its systems and the modules they carry, in the order
/// written. `categories` gives the system category of every module.
fn vessel_class(
    sheets: &mut Sheets,
    layout: &Layout,
    sheet: &Sheet,
    categories: &BTreeMap<&str, &str>,
) -> Result<(), LoadError> {
    let row = head(sheet, &["id", "designation"]);
    sheets.push(
        layout,
        "type_de_vaisseau",
        Value::Object(row),
        sheet.origin([]),
    );
    let list = |name: &str| {
        sheet.content[name]
            .as_array()
            .map_or(&[][..], Vec::as_slice)
    };
    let planned = |category: &str| format!("{}.{category}", sheet.id);
    let mut systems = BTreeSet::new();
    for (index, category) in list("systemes").iter().enumerate() {
        let category = category.as_str().unwrap_or_default();
        let path = format!("systemes/{index}");
        if !systems.insert(category) {
            return Err(sheet.refused(Cause::DuplicateIdentifier, &path));
        }
        let row = json!({"id": planned(category), "categorie_de_systeme": category,
                         "prevoir_systeme": sheet.id});
        let origin = sheet.origin([
            ("id", path.clone()),
            ("categorie_de_systeme", path),
            ("prevoir_systeme", "id".to_string()),
        ]);
        sheets.push(layout, "systeme_prevu", row, origin);
    }
    let mut carried = BTreeSet::new();
    for (index, line) in list("modules").iter().enumerate() {
        let module = line["module"].as_str().unwrap_or_default();
        let path = format!("modules/{index}");
        let field = format!("{path}/module");
        if !carried.insert(module) {
            return Err(sheet.refused(Cause::DuplicateIdentifier, &field));
        }
        let category = categories
            .get(module)
            .ok_or_else(|| sheet.refused(Cause::DanglingReference, &field))?;
        if !systems.contains(category) {
            return Err(sheet.refused(Cause::CategoryMismatch, &field));
        }
        let mut row = Map::from_iter([
            ("systeme_prevu".to_string(), json!(planned(category))),
            ("modele_d_equipement".to_string(), json!(module)),
            ("quantite".to_string(), line["quantite"].clone()),
        ]);
        let mut fields = vec![
            ("systeme_prevu", field.clone()),
            ("modele_d_equipement", field),
            ("quantite", format!("{path}/quantite")),
        ];
        // The table of the carried modules has no column for the provisional mention.
        inherit(&mut row, &mut fields, sheet, line, &path, &PAIRS[..1]);
        sheets.push(layout, "emporter", Value::Object(row), sheet.origin(fields));
    }
    Ok(())
}

/// Reads the sheets of `layout`. A missing directory holds none.
pub(crate) fn read(layout: &Layout) -> Result<Sheets, LoadError> {
    let [modules, classes] = sheet_directories(layout);
    let modules = read_directory(&modules, &layout.sheet_schemas.join("module.schema.json"))?;
    let classes = read_directory(
        &classes,
        &layout.sheet_schemas.join("classe-de-vaisseau.schema.json"),
    )?;
    let mut sheets = Sheets::default();
    for sheet in &modules {
        module(&mut sheets, layout, sheet);
    }
    let categories: BTreeMap<&str, &str> = modules
        .iter()
        .map(|sheet| (sheet.id.as_str(), sheet.text("categorie_de_systeme")))
        .collect();
    for sheet in &classes {
        vessel_class(&mut sheets, layout, sheet, &categories)?;
    }
    Ok(sheets)
}
