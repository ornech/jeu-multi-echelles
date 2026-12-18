//! Catalogue sheets (`specs/noyau/classes-et-prereglages.md`): one file per module, per onboard
//! system, per vessel class and per preset. They become the rows of eleven catalogue tables, so
//! that everything after the reading is the same as for the other tables.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::error::{Cause, LoadError};
use crate::sources::{Layout, Table, json_files, read_json};

/// The tables the sheets give. No file of the catalogue may carry their name.
pub(crate) const SHEET_TABLES: [&str; 14] = [
    "module",
    "systeme_embarque",
    "declarer_module",
    "declarer_systeme",
    "classe_de_vaisseau",
    "classer",
    "offrir",
    "declarer_classe",
    "piece_de_pont",
    "percer",
    "porte_exterieure",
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
    class_values: &[(String, &str)],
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
            ("amarrable", "amarrable"),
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
    // The values the class declares, under the properties the conventions name: its container slots.
    for (property, path) in class_values {
        let path = *path;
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
    // The deck plan: pieces and doors, checked against the hull and the class.
    let present: BTreeSet<&str> = written
        .iter()
        .filter(|(_, value)| value.as_bool() == Some(true))
        .map(|(category, _)| category.as_str())
        .collect();
    plan(sheets, layout, sheet, &present)?;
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

/// The genres a piece of the deck may have (`classes-et-prereglages.md`, section 3.4).
const PIECE_GENRES: [&str; 10] = [
    "bridge",
    "airlock",
    "corridor",
    "quarters",
    "mess",
    "common",
    "cargo_hold",
    "engine_room",
    "module_bay",
    "system_room",
];

/// The rectangle `[x, y, width, height]` written at `value`, when it is four integers.
fn rectangle(value: &Value) -> Option<[u64; 4]> {
    let [x, y, width, height] = value.as_array()?.as_slice() else {
        return None;
    };
    Some([x.as_u64()?, y.as_u64()?, width.as_u64()?, height.as_u64()?])
}

/// Whether two rectangles share more than their edges.
fn overlaps(a: &[u64; 4], b: &[u64; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// A piece of the deck plan as the sheet writes it.
struct Piece {
    genre: String,
    rect: [u64; 4],
    category: Option<String>,
    private_to_captain: bool,
}

/// The rows of the deck plan: one per piece, then one per door.
fn plan(
    sheets: &mut Sheets,
    layout: &Layout,
    sheet: &Sheet,
    present: &BTreeSet<&str>,
) -> Result<(), LoadError> {
    let invalid = |field: &str| sheet.refused(Cause::PlanInvalid, field);
    // A piece identifier is unique within its class: the rows key it by class, and the fact
    // and the view keep the identifier the sheet declares.
    let key = |id: &str| format!("{}/{}", sheet.id, id);
    let length = sheet
        .at("dimensions_m/longueur")
        .as_u64()
        .unwrap_or_default();
    let width = sheet
        .at("dimensions_m/largeur")
        .as_u64()
        .unwrap_or_default();
    let places = sheet.at("places_de_module").as_u64().unwrap_or_default();
    let mut pieces: BTreeMap<String, Piece> = BTreeMap::new();
    let mut rooms: BTreeSet<String> = BTreeSet::new();
    let mut private_room = false;
    let written = sheet.content["plan"]["pieces"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for (index, piece) in written.iter().enumerate() {
        let path = format!("plan/pieces/{index}");
        let id = piece["id"].as_str().unwrap_or_default();
        let genre = piece["genre"].as_str().unwrap_or_default();
        let rect = rectangle(&piece["rect"]).ok_or_else(|| invalid(&format!("{path}/rect")))?;
        if id.is_empty() || pieces.contains_key(id) || !PIECE_GENRES.contains(&genre) {
            return Err(invalid(&path));
        }
        if rect[0] + rect[2] > length || rect[1] + rect[3] > width {
            return Err(invalid(&format!("{path}/rect")));
        }
        let category = piece["categorie"].as_str().map(str::to_string);
        let private_to_captain = match piece.get("private_to_captain") {
            None => false,
            Some(Value::Bool(value)) => *value,
            Some(_) => return Err(invalid(&format!("{path}/private_to_captain"))),
        };
        if private_to_captain && genre != "quarters" {
            return Err(invalid(&format!("{path}/private_to_captain")));
        }
        if private_to_captain && core::mem::replace(&mut private_room, true) {
            return Err(invalid(&format!("{path}/private_to_captain")));
        }
        if genre == "system_room" {
            let category = category
                .as_ref()
                .ok_or_else(|| invalid(&format!("{path}/categorie")))?;
            if !present.contains(category.as_str()) || !rooms.insert(category.clone()) {
                return Err(invalid(&format!("{path}/categorie")));
            }
        } else if category.is_some() {
            return Err(invalid(&format!("{path}/categorie")));
        }
        if pieces.values().any(|other| overlaps(&rect, &other.rect)) {
            return Err(invalid(&format!("{path}/rect")));
        }
        pieces.insert(
            id.to_string(),
            Piece {
                genre: genre.to_string(),
                rect,
                category,
                private_to_captain,
            },
        );
    }
    let count = |genre: &str| pieces.values().filter(|piece| piece.genre == genre).count();
    if count("bridge") != 1 || count("module_bay") as u64 > places {
        return Err(invalid("plan/pieces"));
    }
    let mut served: BTreeSet<String> = BTreeSet::new();
    let mut doors = Vec::new();
    let written = sheet.content["plan"]["portes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for (index, door) in written.iter().enumerate() {
        let path = format!("plan/portes/{index}");
        let ends = door["entre"].as_array().cloned().unwrap_or_default();
        let [first, second] = ends.as_slice() else {
            return Err(invalid(&format!("{path}/entre")));
        };
        let first = first.as_str().unwrap_or_default().to_string();
        let second = second.as_str().unwrap_or_default().to_string();
        if first == second || !pieces.contains_key(&first) || !pieces.contains_key(&second) {
            return Err(invalid(&format!("{path}/entre")));
        }
        let rect = rectangle(&door["rect"]).ok_or_else(|| invalid(&format!("{path}/rect")))?;
        if rect[0] + rect[2] > length || rect[1] + rect[3] > width {
            return Err(invalid(&format!("{path}/rect")));
        }
        served.insert(first.clone());
        served.insert(second.clone());
        doors.push((path, first, second, rect));
    }
    if pieces.keys().any(|id| !served.contains(id)) {
        return Err(invalid("plan/portes"));
    }
    let mut exits = Vec::new();
    let written = sheet.content["plan"]["portes_exterieures"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for (index, door) in written.iter().enumerate() {
        let path = format!("plan/portes_exterieures/{index}");
        let id = door["piece"].as_str().unwrap_or_default().to_string();
        if !pieces.contains_key(&id) {
            return Err(invalid(&format!("{path}/piece")));
        }
        let rect = rectangle(&door["rect"]).ok_or_else(|| invalid(&format!("{path}/rect")))?;
        if rect[0] + rect[2] > length
            || rect[1] + rect[3] > width
            || !opens_on_the_hull(&rect, &id, &pieces)
        {
            return Err(invalid(&format!("{path}/rect")));
        }
        exits.push((path, id, rect));
    }
    for (id, piece) in &pieces {
        let path = format!("plan/pieces/{id}");
        let mut row = Map::from_iter([
            ("id".to_string(), json!(key(id))),
            ("genre".to_string(), json!(piece.genre)),
            ("x".to_string(), json!(piece.rect[0])),
            ("y".to_string(), json!(piece.rect[1])),
            ("largeur".to_string(), json!(piece.rect[2])),
            ("hauteur".to_string(), json!(piece.rect[3])),
            ("composer_pont".to_string(), json!(sheet.id)),
        ]);
        let mut fields = vec![
            ("id", path.clone()),
            ("genre", format!("{path}/genre")),
            ("x", format!("{path}/rect")),
            ("y", format!("{path}/rect")),
            ("largeur", format!("{path}/rect")),
            ("hauteur", format!("{path}/rect")),
            ("composer_pont", "id".to_string()),
        ];
        if let Some(category) = &piece.category {
            row.insert("loger_systeme".to_string(), json!(category));
            fields.push(("loger_systeme", format!("{path}/categorie")));
        }
        if piece.private_to_captain {
            row.insert("cabine_privee".to_string(), json!(true));
            fields.push(("cabine_privee", format!("{path}/private_to_captain")));
        }
        let origin = sheet.origin(fields);
        sheets.push(layout, "piece_de_pont", Value::Object(row), origin);
    }
    for (path, first, second, rect) in doors {
        let row = Map::from_iter([
            ("premiere_piece".to_string(), json!(key(&first))),
            ("seconde_piece".to_string(), json!(key(&second))),
            ("x".to_string(), json!(rect[0])),
            ("y".to_string(), json!(rect[1])),
            ("largeur".to_string(), json!(rect[2])),
            ("hauteur".to_string(), json!(rect[3])),
        ]);
        let origin = sheet.origin([
            ("premiere_piece", format!("{path}/entre")),
            ("seconde_piece", format!("{path}/entre")),
            ("x", format!("{path}/rect")),
            ("y", format!("{path}/rect")),
            ("largeur", format!("{path}/rect")),
            ("hauteur", format!("{path}/rect")),
        ]);
        sheets.push(layout, "percer", Value::Object(row), origin);
    }
    for (index, (path, piece, rect)) in exits.into_iter().enumerate() {
        let row = Map::from_iter([
            ("id".to_string(), json!(format!("{}/{index}", key(&piece)))),
            ("x".to_string(), json!(rect[0])),
            ("y".to_string(), json!(rect[1])),
            ("largeur".to_string(), json!(rect[2])),
            ("hauteur".to_string(), json!(rect[3])),
            ("donner_sur".to_string(), json!(key(&piece))),
        ]);
        let origin = sheet.origin([
            ("id", path.clone()),
            ("x", format!("{path}/rect")),
            ("y", format!("{path}/rect")),
            ("largeur", format!("{path}/rect")),
            ("hauteur", format!("{path}/rect")),
            ("donner_sur", format!("{path}/piece")),
        ]);
        sheets.push(layout, "porte_exterieure", Value::Object(row), origin);
    }
    Ok(())
}

/// Whether the opening `rect` of an exterior door lies on an edge of the piece `id` that no other
/// piece touches along the opening: the door gives onto the hull.
fn opens_on_the_hull(rect: &[u64; 4], id: &str, pieces: &BTreeMap<String, Piece>) -> bool {
    let [x, y, w, h] = *rect;
    // An opening along a horizontal or vertical wall, from `lo` to `hi`.
    let on_edge = |r: &[u64; 4], horizontal: bool| {
        let (lo, hi) = if horizontal { (x, x + w) } else { (y, y + h) };
        let (start, size, from, span) = if horizontal {
            (r[1], r[3], r[0], r[2])
        } else {
            (r[0], r[2], r[1], r[3])
        };
        let at_edge = if horizontal {
            y == start || y == start + size || y + h == start || y + h == start + size
        } else {
            x == start || x == start + size || x + w == start || x + w == start + size
        };
        at_edge && lo < from + span && from < hi
    };
    let inside = |r: &[u64; 4], horizontal: bool| {
        if horizontal {
            r[0] <= x && x + w <= r[0] + r[2]
        } else {
            r[1] <= y && y + h <= r[1] + r[3]
        }
    };
    let piece = &pieces[id].rect;
    [(h == 1, true), (w == 1, false)]
        .into_iter()
        .filter(|(possible, _)| *possible)
        .any(|(_, horizontal)| {
            on_edge(piece, horizontal)
                && inside(piece, horizontal)
                && pieces
                    .iter()
                    .filter(|(other, _)| other.as_str() != id)
                    .all(|(_, other)| !on_edge(&other.rect, horizontal))
        })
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
/// `class_values` gives the property each value of a class sheet declares, by its path.
pub(crate) fn read(
    layout: &Layout,
    categories: &BTreeSet<&str>,
    class_values: &[(String, &str)],
) -> Result<Sheets, LoadError> {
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
        vessel_class(&mut sheets, layout, sheet, categories, class_values)?;
    }
    for sheet in &presets {
        preset(&mut sheets, layout, sheet)?;
    }
    Ok(sheets)
}
