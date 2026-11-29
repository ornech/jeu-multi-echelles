//! Catalogue sheets (`specs/noyau/classes-et-prereglages.md`): one file per module, per onboard
//! system, per vessel class and per preset. They become the rows of eleven catalogue tables, so
//! that everything after the reading is the same as for the other tables.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::error::{Cause, LoadError};
use crate::sources::{Layout, Table, json_files, read_json};

/// The tables the sheets give. No file of the catalogue may carry their name.
pub(crate) const SHEET_TABLES: [&str; 11] = [
    "module",
    "systeme_embarque",
    "declarer_module",
    "declarer_systeme",
    "classe_de_vaisseau",
    "classer",
    "offrir",
    "declarer_classe",
    "prereglage",
    "emporter_systeme",
    "emporter_module",
];

/// The directories of the catalogue that hold the sheets: modules, onboard systems, vessel
/// classes, then presets.
pub fn sheet_directories(layout: &Layout) -> [PathBuf; 4] {
    [
        layout.catalogue.join("modules"),
        layout.catalogue.join("equipements"),
        layout.catalogue.join("vaisseaux"),
        layout.catalogue.join("prereglages"),
    ]
}

/// The schema of the sheets of each directory, in the order of `sheet_directories`.
const SHEET_SCHEMAS: [&str; 4] = [
    "module.schema.json",
    "equipement.schema.json",
    "classe-de-vaisseau.schema.json",
    "prereglage.schema.json",
];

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

    fn origin<'a>(&self, fields: impl IntoIterator<Item = (&'a str, String)>) -> RowOrigin {
        RowOrigin {
            file: self.file.clone(),
            fields: fields
                .into_iter()
                .map(|(column, field)| (column.to_string(), field))
                .collect(),
        }
    }

    /// The value written at `path` (fields separated by `/`).
    fn at(&self, path: &str) -> &Value {
        path.split('/')
            .fold(&self.content, |value, name| &value[name])
    }
}

/// The columns `names` of the sheet, with the field each comes from.
fn head(
    sheet: &Sheet,
    names: &[(&'static str, &str)],
) -> (Map<String, Value>, Vec<(&'static str, String)>) {
    let mut row = Map::new();
    let mut fields = Vec::new();
    for (column, path) in names {
        row.insert((*column).to_string(), sheet.at(path).clone());
        fields.push((*column, (*path).to_string()));
    }
    (row, fields)
}

/// Gives `row` the mentions of `pairs`: those `written` corrects, else those of the sheet.
fn inherit(
    row: &mut Map<String, Value>,
    fields: &mut Vec<(&str, String)>,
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

/// The columns of the screen a sheet declares: the name, then its label key.
fn screen(row: &mut Map<String, Value>, fields: &mut Vec<(&'static str, String)>, sheet: &Sheet) {
    if let Some(screen) = sheet.content.get("ecran") {
        row.insert("ecran".to_string(), screen["nom"].clone());
        row.insert(
            "designation_d_ecran".to_string(),
            screen["designation"].clone(),
        );
        fields.push(("ecran", "ecran/nom".to_string()));
        fields.push(("designation_d_ecran", "ecran/designation".to_string()));
    }
}

/// The rows of the declared values of a sheet: one per property, by ascending property.
fn properties(sheets: &mut Sheets, layout: &Layout, sheet: &Sheet, table: &str, column: &str) {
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
            (column.to_string(), json!(sheet.id)),
            ("propriete".to_string(), json!(property)),
            ("valeur".to_string(), value.clone()),
        ]);
        let mut fields = vec![
            (column, "id".to_string()),
            ("propriete", path.clone()),
            ("valeur", value_field),
        ];
        inherit(&mut row, &mut fields, sheet, written, &path, &PAIRS);
        sheets.push(layout, table, Value::Object(row), sheet.origin(fields));
    }
}

/// The rows of a module sheet: the module, then its values.
fn module(sheets: &mut Sheets, layout: &Layout, sheet: &Sheet) {
    let (mut row, mut fields) = head(
        sheet,
        &[
            ("id", "id"),
            ("designation", "designation"),
            ("etat_initial", "etat_initial"),
        ],
    );
    screen(&mut row, &mut fields, sheet);
    sheets.push(layout, "module", Value::Object(row), sheet.origin(fields));
    properties(sheets, layout, sheet, "declarer_module", "module");
}

/// The rows of an onboard system sheet: the system, then its values.
fn onboard_system(sheets: &mut Sheets, layout: &Layout, sheet: &Sheet) {
    let (mut row, mut fields) = head(
        sheet,
        &[
            ("id", "id"),
            ("designation", "designation"),
            ("etat_initial", "etat_initial"),
            ("avoir_sorte", "sorte"),
        ],
    );
    screen(&mut row, &mut fields, sheet);
    sheets.push(
        layout,
        "systeme_embarque",
        Value::Object(row),
        sheet.origin(fields),
    );
    properties(
        sheets,
        layout,
        sheet,
        "declarer_systeme",
        "systeme_embarque",
    );
}

/// The rows of a class sheet: the class, its present categories, its values, its slots.
fn vessel_class(
    sheets: &mut Sheets,
    layout: &Layout,
    sheet: &Sheet,
    categories: &BTreeSet<&str>,
) -> Result<(), LoadError> {
    let (row, fields) = head(
        sheet,
        &[
            ("id", "id"),
            ("designation", "designation"),
            ("description", "description"),
            ("role", "informations/role"),
            ("equipage_minimum", "informations/equipage/minimum"),
            ("equipage_maximum", "informations/equipage/maximum"),
            ("longueur", "dimensions_m/longueur"),
            ("largeur", "dimensions_m/largeur"),
            ("hauteur", "dimensions_m/hauteur"),
            ("places_de_module", "places_de_module"),
        ],
    );
    sheets.push(
        layout,
        "classe_de_vaisseau",
        Value::Object(row),
        sheet.origin(fields),
    );
    // Every category is cited, with true or false; a cited category is a known one.
    let written = sheet.content["categories"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    for category in categories {
        if !written.contains_key(*category) {
            return Err(sheet.refused(Cause::SchemaViolation, "categories"));
        }
    }
    for (category, present) in &written {
        let path = format!("categories/{category}");
        if !categories.contains(category.as_str()) {
            return Err(sheet.refused(Cause::DanglingReference, &path));
        }
        match present.as_bool() {
            Some(true) => sheets.push(
                layout,
                "classer",
                json!({"classe_de_vaisseau": sheet.id.clone(), "categorie_de_systeme": category}),
                sheet.origin([("categorie_de_systeme", path)]),
            ),
            Some(false) => {}
            None => return Err(sheet.refused(Cause::SchemaViolation, &path)),
        }
    }
    // The values the class declares: its dry mass and its container slots.
    for (property, path) in [
        ("mass", "masse_a_vide_kg"),
        ("container_slots", "soute/caissons"),
    ] {
        let mut row = Map::from_iter([
            ("classe_de_vaisseau".to_string(), json!(sheet.id)),
            ("propriete".to_string(), json!(property)),
            ("valeur".to_string(), sheet.at(path).clone()),
        ]);
        let mut fields = vec![
            ("classe_de_vaisseau", "id".to_string()),
            ("propriete", path.to_string()),
            ("valeur", path.to_string()),
        ];
        inherit(&mut row, &mut fields, sheet, &Value::Null, path, &PAIRS);
        sheets.push(
            layout,
            "declarer_classe",
            Value::Object(row),
            sheet.origin(fields),
        );
    }
    // The slots: one line per offered sort, in ascending sort order.
    let slots = sheet.content["emplacements"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    for (sort, count) in &slots {
        let path = format!("emplacements/{sort}");
        sheets.push(
            layout,
            "offrir",
            json!({"classe_de_vaisseau": sheet.id.clone(), "sorte": sort, "emplacements": count}),
            sheet.origin([
                ("classe_de_vaisseau", "id".to_string()),
                ("sorte", path.clone()),
                ("emplacements", path),
            ]),
        );
    }
    Ok(())
}

/// The rows of a preset sheet: the preset, the systems it carries, its modules.
fn preset(sheets: &mut Sheets, layout: &Layout, sheet: &Sheet) -> Result<(), LoadError> {
    let (row, fields) = head(
        sheet,
        &[
            ("id", "id"),
            ("designation", "designation"),
            ("configurer", "classe"),
        ],
    );
    sheets.push(
        layout,
        "prereglage",
        Value::Object(row),
        sheet.origin(fields),
    );
    let mut carried = BTreeSet::new();
    for (index, line) in sheet.content["systemes"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let path = format!("systemes/{index}");
        let system = line["systeme"].as_str().unwrap_or_default();
        if !carried.insert(system) {
            return Err(sheet.refused(Cause::DuplicateIdentifier, &format!("{path}/systeme")));
        }
        let mut row = Map::from_iter([
            ("prereglage".to_string(), json!(sheet.id)),
            ("systeme_embarque".to_string(), json!(system)),
            ("quantite".to_string(), line["quantite"].clone()),
        ]);
        let mut fields = vec![
            ("prereglage", "id".to_string()),
            ("systeme_embarque", format!("{path}/systeme")),
            ("quantite", format!("{path}/quantite")),
        ];
        inherit(&mut row, &mut fields, sheet, line, &path, &PAIRS[..1]);
        sheets.push(
            layout,
            "emporter_systeme",
            Value::Object(row),
            sheet.origin(fields),
        );
    }
    let mut modules = BTreeSet::new();
    for (index, module) in sheet.content["modules"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let path = format!("modules/{index}");
        let module = module.as_str().unwrap_or_default();
        if !modules.insert(module) {
            return Err(sheet.refused(Cause::DuplicateIdentifier, &path));
        }
        sheets.push(
            layout,
            "emporter_module",
            json!({"prereglage": sheet.id.clone(), "module": module}),
            sheet.origin([("module", path)]),
        );
    }
    Ok(())
}

/// Reads the sheets of `layout`. A missing directory holds none. `categories` gives the known
/// categories of the catalogue.
pub(crate) fn read(layout: &Layout, categories: &BTreeSet<&str>) -> Result<Sheets, LoadError> {
    let directories = sheet_directories(layout);
    let mut sheets_of = Vec::new();
    for (directory, schema) in directories.iter().zip(SHEET_SCHEMAS) {
        sheets_of.push(read_directory(
            directory,
            &layout.sheet_schemas.join(schema),
        )?);
    }
    let [modules, systems, classes, presets] =
        <[Vec<Sheet>; 4]>::try_from(sheets_of).map_err(|_| LoadError::new(Cause::SchemaInvalid))?;
    let mut sheets = Sheets::default();
    for sheet in &modules {
        module(&mut sheets, layout, sheet);
    }
    for sheet in &systems {
        onboard_system(&mut sheets, layout, sheet);
    }
    for sheet in &classes {
        vessel_class(&mut sheets, layout, sheet, categories)?;
    }
    for sheet in &presets {
        preset(&mut sheets, layout, sheet)?;
    }
    Ok(sheets)
}
