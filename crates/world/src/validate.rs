//! Checks of the data before any fact is built: schemas, mandatory links,
//! foreign keys, MCD exclusions. The first error found is returned, with the
//! file, the line (1-based rank in the array) and the column.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::error::{Cause, LoadError};
use crate::sources::{Sources, Table};

/// Creation rank of the world tables the loader turns into facts: a row may
/// only cite a row of a rank not higher than its own (places by ascending id).
pub(crate) fn rank(table: &str) -> Option<u8> {
    match table {
        "lieu" => Some(0),
        "personnage" => Some(1),
        "vaisseau" | "systeme" | "composant" => Some(2),
        "journal" => Some(3),
        "robot" | "interface" => Some(4),
        "caisson" => Some(5),
        "caisse" | "caisse_de_personnage" | "caisse_d_organisation" => Some(6),
        "plein_initial" => Some(7),
        "service_de_ravitaillement" | "service_de_depannage" => Some(8),
        "processus_industriel" => Some(8),
        "intrant_industriel" => Some(9),
        _ => None,
    }
}

fn is_null(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

fn names(schema: &Value, key: &str) -> Vec<String> {
    schema[key]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Where a value is found: table and (world only) nothing else is needed.
struct Index {
    catalogue: BTreeMap<String, BTreeSet<String>>,
    world: BTreeMap<u64, String>,
}

fn build_index(src: &Sources) -> Result<Index, LoadError> {
    let mut catalogue: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, t) in &src.catalogue {
        let ids = catalogue.entry(name.clone()).or_default();
        for (i, row) in t.rows.iter().enumerate() {
            if let Some(id) = row.get("id").and_then(Value::as_str)
                && !ids.insert(id.to_string())
            {
                return Err(LoadError::at(
                    Cause::DuplicateIdentifier,
                    &t.file,
                    Some(i + 1),
                    Some("id"),
                ));
            }
        }
    }
    // World tables whose identifiers are texts are cited as catalogue rows are.
    for (name, t) in &src.world {
        if src.schemas[name]["properties"]["id"]["type"] != "string" {
            continue;
        }
        let ids = catalogue.entry(name.clone()).or_default();
        for (i, row) in t.rows.iter().enumerate() {
            if let Some(id) = row.get("id").and_then(Value::as_str)
                && !ids.insert(id.to_string())
            {
                return Err(LoadError::at(
                    Cause::DuplicateIdentifier,
                    &t.file,
                    Some(i + 1),
                    Some("id"),
                ));
            }
        }
    }
    let mut world: BTreeMap<u64, String> = BTreeMap::new();
    for (name, t) in &src.world {
        for (i, row) in t.rows.iter().enumerate() {
            if let Some(id) = row.get("id").and_then(Value::as_u64)
                && world.insert(id, name.clone()).is_some()
            {
                return Err(LoadError::at(
                    Cause::DuplicateIdentifier,
                    &t.file,
                    Some(i + 1),
                    Some("id"),
                ));
            }
        }
    }
    Ok(Index { catalogue, world })
}

/// What the checks of one table need.
struct Ctx<'a> {
    name: &'a str,
    t: &'a Table,
    schema: &'a Value,
    validator: &'a jsonschema::Validator,
    index: &'a Index,
}

fn check_row(
    ctx: &Ctx,
    i: usize,
    row: &Value,
    seen: &mut [BTreeSet<String>],
) -> Result<(), LoadError> {
    let Ctx {
        name,
        t,
        schema,
        validator,
        index,
    } = *ctx;
    let line = Some(i + 1);
    let err = |cause, col: Option<&str>| LoadError::at(cause, &t.file, line, col);
    let Some(obj): Option<&Map<String, Value>> = row.as_object() else {
        return Err(err(Cause::RowNotAnObject, None));
    };
    let props = schema["properties"].as_object();
    for key in obj.keys() {
        if !props.is_some_and(|p| p.contains_key(key)) {
            return Err(err(Cause::UnknownColumn, Some(key)));
        }
    }
    let required = names(schema, "required");
    let refs = schema["x-references"].as_object();
    for col in &required {
        if refs.is_some_and(|r| r.contains_key(col)) && is_null(obj.get(col)) {
            return Err(err(Cause::MissingMandatoryLink, Some(col)));
        }
    }
    if let Some(e) = validator.iter_errors(row).next() {
        let path = e.instance_path().to_string();
        let col = path.trim_start_matches('/').split('/').next().unwrap_or("");
        let col = (!col.is_empty()).then_some(col);
        return Err(err(Cause::SchemaViolation, col));
    }
    for (g, group) in schema["x-unique"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let cols: Vec<&str> = group
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if cols.is_empty() || cols.iter().any(|c| is_null(obj.get(*c))) {
            continue;
        }
        let key = cols
            .iter()
            .map(|c| obj[*c].to_string())
            .collect::<Vec<_>>()
            .join("\u{1f}");
        if !seen[g].insert(key) {
            return Err(err(Cause::UniqueViolation, Some(cols[0])));
        }
    }
    let own = obj.get("id").and_then(Value::as_u64);
    for (col, target) in refs.into_iter().flatten() {
        let (Some(v), Some(target)) = (obj.get(col).filter(|v| !v.is_null()), target.as_str())
        else {
            continue;
        };
        if let Some(ids) = index.catalogue.get(target) {
            if !v.as_str().is_some_and(|s| ids.contains(s)) {
                return Err(err(Cause::DanglingReference, Some(col)));
            }
        } else if index.catalogue_table(target) {
            // The target catalogue table is absent from the data: empty table.
            return Err(err(Cause::DanglingReference, Some(col)));
        } else {
            let Some(id) = v.as_u64() else {
                return Err(err(Cause::DanglingReference, Some(col)));
            };
            match index.world.get(&id) {
                None => return Err(err(Cause::DanglingReference, Some(col))),
                Some(found) if found != target => {
                    return Err(err(Cause::WrongTable, Some(col)));
                }
                Some(found) => {
                    let higher = match (rank(found), rank(name)) {
                        (Some(a), Some(b)) => a > b,
                        _ => false,
                    };
                    if higher || (found == name && own.is_some_and(|o| id >= o)) {
                        return Err(err(Cause::HigherRank, Some(col)));
                    }
                }
            }
        }
    }
    Ok(())
}

impl Index {
    /// True when `table` is a catalogue table (present or not in the data).
    fn catalogue_table(&self, table: &str) -> bool {
        self.catalogue.contains_key(table) || CATALOGUE_TABLES.contains(&table)
    }
}

/// Catalogue tables, so that an absent file is read as an empty table.
const CATALOGUE_TABLES: [&str; 59] = [
    "activite_avec_pause",
    "activite_muette",
    "activite_sans_ordre",
    "activite_sans_salutation",
    "bien",
    "categorie_d_entree",
    "caution_de_type",
    "categorie_de_systeme",
    "classe_de_vaisseau",
    "classer",
    "conteneur",
    "manutention",
    "convention_d_objets",
    "convention_d_ordre",
    "convention_de_cargaison",
    "convention_de_credit",
    "convention_de_livraison",
    "convention_de_population",
    "convention_de_presence",
    "convention_de_radar",
    "convention_de_routine",
    "convention_de_vol",
    "corps",
    "declarer_classe",
    "declarer_module",
    "declarer_systeme",
    "emporter_module",
    "emporter_systeme",
    "etre_affirmable",
    "evenement_a_signaler",
    "genre_reserve",
    "journee_type",
    "lieu_de_travail",
    "limite_de_vol",
    "metier_qui_commande",
    "modele_de_robot",
    "module",
    "motif_comptable",
    "motif_de_creation",
    "nature_de_detresse",
    "objet_trouvable",
    "offre_d_objet",
    "offre_de_vaisseau",
    "offre_d_equipement",
    "offrir",
    "parametre_affirmable",
    "parametre_de_message",
    "parole",
    "pause",
    "prereglage",
    "propriete",
    "regle_active",
    "regle_de_consignation",
    "sorte",
    "systeme_embarque",
    "type_affirmable",
    "type_d_interface",
    "unite",
    "version_de_modele_de_robot",
];

fn text<'a>(row: &'a Value, col: &str) -> Option<&'a str> {
    row.get(col).and_then(Value::as_str)
}

fn find<'a>(t: Option<&'a Table>, id: &str) -> Option<&'a Value> {
    t?.rows.iter().find(|r| text(r, "id") == Some(id))
}

/// C10 and the initial states: values that depend on two tables.
fn check_cross(src: &Sources) -> Result<(), LoadError> {
    check_required_properties(src)?;
    // A component and an installed module start in the state of their definition.
    for (table, link, definition) in [
        ("composant", "installer_systeme", "systeme_embarque"),
        ("module_installe", "installer_module", "module"),
    ] {
        if let Some(t) = src.world.get(table) {
            for (i, row) in t.rows.iter().enumerate() {
                let defined =
                    text(row, link).and_then(|id| find(src.catalogue.get(definition), id));
                if let Some(defined) = defined
                    && text(row, "etat") != text(defined, "etat_initial")
                {
                    return Err(LoadError::at(
                        Cause::StateMismatch,
                        &t.file,
                        Some(i + 1),
                        Some("etat"),
                    ));
                }
            }
        }
    }
    if let (Some(places), Some(vessels)) = (src.world.get("lieu"), src.world.get("vaisseau")) {
        for (i, row) in places.rows.iter().enumerate() {
            let id = row.get("id").and_then(Value::as_u64);
            let constituted = vessels
                .rows
                .iter()
                .any(|v| id.is_some() && v.get("constituer_lieu").and_then(Value::as_u64) == id);
            if constituted && !is_null(row.get("nom")) {
                return Err(LoadError::at(
                    Cause::PlaceNamedTwice,
                    &places.file,
                    Some(i + 1),
                    Some("nom"),
                ));
            }
            if !constituted && is_null(row.get("nom")) {
                return Err(LoadError::at(
                    Cause::PlaceWithoutName,
                    &places.file,
                    Some(i + 1),
                    Some("nom"),
                ));
            }
        }
    }
    if let Some(t) = src.world.get("personnage") {
        for (i, row) in t.rows.iter().enumerate() {
            if is_null(row.get("nom")) {
                return Err(LoadError::at(
                    Cause::CharacterWithoutName,
                    &t.file,
                    Some(i + 1),
                    Some("nom"),
                ));
            }
        }
    }
    if let Some(t) = src.world.get("vaisseau") {
        let flights = src.world.get("segment_trajectoire");
        for (i, row) in t.rows.iter().enumerate() {
            let at = |cause, col| LoadError::at(cause, &t.file, Some(i + 1), Some(col));
            let owners = ["posseder_par_personnage", "posseder_par_organisation"]
                .iter()
                .filter(|c| !is_null(row.get(**c)))
                .count();
            if owners != 1 {
                return Err(at(Cause::OwnerNotExactlyOne, "posseder_par_personnage"));
            }
            let id = row.get("id").and_then(Value::as_u64);
            let in_flight = flights.is_some_and(|f| {
                f.rows
                    .iter()
                    .any(|s| id.is_some() && s.get("en_vol").and_then(Value::as_u64) == id)
            });
            // Moored, holding near an establishment, or in flight: exactly one
            // (docs/decisions/2026-12-03-attente-et-docks.md).
            let positions = [
                !is_null(row.get("amarrer")),
                !is_null(row.get("attendre")),
                in_flight,
            ];
            if positions.iter().filter(|p| **p).count() != 1 {
                return Err(at(Cause::MooringNotExactlyOne, "amarrer"));
            }
        }
    }
    Ok(())
}

/// Every onboard system and every module declares each property required of them
/// (specs/noyau/classes-et-prereglages.md, section 3.7).
fn check_required_properties(src: &Sources) -> Result<(), LoadError> {
    let rows = |table: &str| src.catalogue.get(table).map_or(&[][..], |t| &t.rows);
    let required: Vec<&str> = rows("propriete")
        .iter()
        .filter(|p| p.get("exigee").and_then(Value::as_u64) == Some(1))
        .filter_map(|p| text(p, "id"))
        .collect();
    for (definitions, declarations, column) in [
        ("systeme_embarque", "declarer_systeme", "systeme_embarque"),
        ("module", "declarer_module", "module"),
    ] {
        let Some(definitions) = src.catalogue.get(definitions) else {
            continue;
        };
        let declared: BTreeSet<(&str, &str)> = rows(declarations)
            .iter()
            .filter_map(|d| Some((text(d, column)?, text(d, "propriete")?)))
            .collect();
        for (i, row) in definitions.rows.iter().enumerate() {
            let Some(id) = text(row, "id") else {
                continue;
            };
            if required.iter().any(|p| !declared.contains(&(id, *p))) {
                return Err(LoadError::at(
                    Cause::RequiredPropertyMissing,
                    &definitions.file,
                    Some(i + 1),
                    Some("id"),
                ));
            }
        }
    }
    Ok(())
}

/// Checks every table of the sources.
pub fn validate(src: &Sources) -> Result<(), LoadError> {
    check_tables(src).map_err(|e| src.locate(e))
}

fn check_tables(src: &Sources) -> Result<(), LoadError> {
    let index = build_index(src)?;
    for tables in [&src.catalogue, &src.world] {
        for (name, t) in tables {
            let schema = &src.schemas[name];
            let validator = jsonschema::draft202012::new(schema)
                .map_err(|_| LoadError::new(Cause::SchemaInvalid))?;
            let ctx = Ctx {
                name,
                t,
                schema,
                validator: &validator,
                index: &index,
            };
            let mut seen = vec![BTreeSet::new(); schema["x-unique"].as_array().map_or(0, Vec::len)];
            for (i, row) in t.rows.iter().enumerate() {
                check_row(&ctx, i, row, &mut seen)?;
            }
        }
    }
    check_cross(src)
}
