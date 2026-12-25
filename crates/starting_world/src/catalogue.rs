//! The part of the catalogue the vessels of the starting world need: classes, presets and
//! equipment, read from their description files. No class, preset, equipment or property is
//! named here: the files and `peuplement.toml` name them.

use serde_json::Value;
use std::collections::BTreeMap;

use crate::{LoadError, refuse};

/// The description files of the catalogue, one JSON text per file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalogue {
    pub classes: Vec<String>,
    pub presets: Vec<String>,
    pub equipment: Vec<String>,
    /// The module sheets.
    pub modules: Vec<String>,
    /// The sorts of equipment (`sortes.json`), which give the category of a system.
    pub sorts: String,
    /// The flight convention (`convention_de_vol.json`): the unit of the tanks and the property
    /// of their capacity.
    pub flight: String,
    /// The cargo convention (`convention_de_cargaison.json`): the property of the capacity of a
    /// container, which marks a hold module.
    pub cargo: String,
    /// The credit convention (`convention_de_credit.json`): the unit of the accounts.
    pub credit: String,
    /// The bodies (`corps.json`): their rotation, synchronous radius and Lagrange distances
    /// place the establishments (specs/noyau/positions-des-etablissements.md, section 3.3).
    pub bodies: String,
    /// The goods catalogue (`bien.json`), used to assign stable market codes.
    pub goods: String,
}

/// The row of `body` in `corps.json`.
pub(crate) fn body_row(catalogue: &Catalogue, body: &str) -> Result<Value, LoadError> {
    json(&catalogue.bodies, "corps")?
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"].as_str() == Some(body)))
        .cloned()
        .ok_or_else(|| crate::LoadError {
            reason: "genesis.unknown_body",
            detail: body.to_string(),
        })
}

/// The bodies a vessel can orbit, those with a gravitational parameter, and their label keys, in
/// the order of the catalogue.
pub(crate) fn orbited(catalogue: &Catalogue) -> Result<Vec<(String, String)>, LoadError> {
    let rows = json(&catalogue.bodies, "corps")?;
    Ok(rows
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["parametre_gravitationnel"].is_i64())
        .filter_map(|row| {
            let read = |field: &str| row[field].as_str().map(str::to_string);
            Some((read("id")?, read("designation")?))
        })
        .collect())
}

/// The one row of a convention file, refused unless there is exactly one.
fn convention(text: &str, kind: &str) -> Result<Value, LoadError> {
    match json(text, kind)?.as_array().map(Vec::as_slice) {
        Some([row]) => Ok(row.clone()),
        _ => refuse("genesis.missing_field", kind.to_string()),
    }
}

/// The property of the capacity of a container, from the cargo convention.
pub(crate) fn container_capacity(catalogue: &Catalogue) -> Result<String, LoadError> {
    let row = convention(&catalogue.cargo, "convention_de_cargaison")?;
    string(&row, &["capacite_de_caisson"], "convention_de_cargaison")
}

/// The unit of the accounts, from the credit convention.
pub(crate) fn credit_unit(catalogue: &Catalogue) -> Result<String, LoadError> {
    let row = convention(&catalogue.credit, "convention_de_credit")?;
    string(&row, &["unite"], "convention_de_credit")
}

/// The unit of the tanks and the property that gives their capacity, from the one flight
/// convention of the catalogue.
pub(crate) fn tank(catalogue: &Catalogue) -> Result<(String, String), LoadError> {
    let rows = json(&catalogue.flight, "convention_de_vol")?;
    match rows.as_array().map(Vec::as_slice) {
        Some([row]) => Ok((
            string(row, &["unite"], "convention_de_vol")?,
            string(row, &["capacite_du_reservoir"], "convention_de_vol")?,
        )),
        _ => refuse("genesis.missing_field", "convention_de_vol"),
    }
}

/// What the starting world needs to know of a class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VesselClass {
    pub id: String,
    pub crew_min: i64,
    pub crew_max: i64,
    pub dockable: bool,
    /// The length of the hull, in metres.
    pub length: i64,
    /// The container slots of the class sheet.
    pub container_slots: i64,
    /// The presets of the class, by identifier.
    pub presets: Vec<Preset>,
}

/// A preset of a class and what it gives a vessel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Preset {
    pub id: String,
    /// Its weight in the draw of the presets of its class (`part`, 1 when absent).
    pub share: i64,
    /// What a full tank holds with that preset.
    pub full_tank: i64,
    /// What the preset installs.
    pub fitting: Fitting,
    /// The first module of the preset that holds containers: one whose sheet declares the
    /// capacity of a container.
    pub hold: Option<String>,
}

/// What a preset installs on a vessel: its systems, one per category in the order the preset
/// first names it, each made of components (equipment and initial state), and its modules
/// (module and initial state).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Fitting {
    pub systems: Vec<(String, Vec<(String, String)>)>,
    pub modules: Vec<(String, String)>,
}

fn json(text: &str, kind: &str) -> Result<Value, LoadError> {
    serde_json::from_str(text)
        .or_else(|e| refuse("genesis.unreadable_file", format!("{kind}: {e}")))
}

fn field<'a>(v: &'a Value, path: &[&str], what: &str) -> Result<&'a Value, LoadError> {
    let mut at = v;
    for key in path {
        at = match at.get(key) {
            Some(next) => next,
            None => {
                return refuse(
                    "genesis.missing_field",
                    format!("{what}: {}", path.join(".")),
                );
            }
        };
    }
    Ok(at)
}

fn int(v: &Value, path: &[&str], what: &str) -> Result<i64, LoadError> {
    match field(v, path, what)?.as_i64() {
        Some(n) => Ok(n),
        None => refuse(
            "genesis.missing_field",
            format!("{what}: {}", path.join(".")),
        ),
    }
}

fn string(v: &Value, path: &[&str], what: &str) -> Result<String, LoadError> {
    match field(v, path, what)?.as_str() {
        Some(s) => Ok(s.to_string()),
        None => refuse(
            "genesis.missing_field",
            format!("{what}: {}", path.join(".")),
        ),
    }
}

/// The classes of the catalogue, with their presets and what their tanks hold in the property
/// `capacity`.
pub(crate) fn classes(
    catalogue: &Catalogue,
    capacity: &str,
    container: &str,
) -> Result<Vec<VesselClass>, LoadError> {
    let equipment = catalogue
        .equipment
        .iter()
        .map(|text| json(text, "equipement"))
        .collect::<Result<Vec<_>, _>>()?;
    let presets = catalogue
        .presets
        .iter()
        .map(|text| json(text, "prereglage"))
        .collect::<Result<Vec<_>, _>>()?;
    let modules = catalogue
        .modules
        .iter()
        .map(|text| json(text, "module"))
        .collect::<Result<Vec<_>, _>>()?;
    let sorts = json(&catalogue.sorts, "sortes")?;
    let sorts = sorts.as_array().cloned().unwrap_or_default();
    let mut classes = Vec::new();
    for text in &catalogue.classes {
        let class = json(text, "classe")?;
        let id = string(&class, &["id"], "classe")?;
        let own: Vec<&Value> = presets
            .iter()
            .filter(|p| p.get("classe").and_then(Value::as_str) == Some(id.as_str()))
            .collect();
        let mut own = own
            .into_iter()
            .map(|p| preset(p, &equipment, &modules, &sorts, capacity, container))
            .collect::<Result<Vec<_>, _>>()?;
        own.sort_by(|a, b| a.id.cmp(&b.id));
        classes.push(VesselClass {
            crew_min: int(&class, &["informations", "equipage", "minimum"], &id)?,
            crew_max: int(&class, &["informations", "equipage", "maximum"], &id)?,
            dockable: field(&class, &["amarrable"], &id)?
                .as_bool()
                .unwrap_or(false),
            length: int(&class, &["dimensions_m", "longueur"], &id)?,
            container_slots: int(&class, &["soute", "caissons"], &id)?,
            id,
            presets: own,
        });
    }
    Ok(classes)
}

/// The most people the crew of each class counts, by class identifier.
pub(crate) fn crew_places(catalogue: &Catalogue) -> Result<BTreeMap<String, i64>, LoadError> {
    let sheets = catalogue.classes.iter();
    sheets
        .map(|text| {
            let class = json(text, "classe")?;
            let id = string(&class, &["id"], "classe")?;
            let places = int(&class, &["informations", "equipage", "maximum"], &id)?;
            Ok((id, places))
        })
        .collect()
}

/// A preset sheet read for the starting world (`specs/noyau/choix-du-prereglage.md`).
fn preset(
    preset: &Value,
    equipment: &[Value],
    modules: &[Value],
    sorts: &[Value],
    capacity: &str,
    container: &str,
) -> Result<Preset, LoadError> {
    let mut hold = None;
    let preset_id = string(preset, &["id"], "prereglage")?;
    let mut full = 0_i64;
    let mut fitting = Fitting::default();
    let Some(systems) = field(preset, &["systemes"], &preset_id)?.as_array() else {
        return refuse("genesis.missing_field", format!("{preset_id}: systemes"));
    };
    for s in systems {
        let system = string(s, &["systeme"], &preset_id)?;
        let Some(item) = equipment
            .iter()
            .find(|e| e.get("id").and_then(Value::as_str) == Some(system.as_str()))
        else {
            return refuse(
                "genesis.unknown_equipment",
                format!("{preset_id}: {system}"),
            );
        };
        let held = item
            .get("proprietes")
            .and_then(|p| p.get(capacity))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let quantity = int(s, &["quantite"], &preset_id)?;
        full += held * quantity;
        let sort = string(item, &["sorte"], &system)?;
        let Some(category) = sorts
            .iter()
            .find(|k| k.get("id").and_then(Value::as_str) == Some(sort.as_str()))
            .and_then(|k| k.get("appartenir"))
            .and_then(Value::as_str)
        else {
            return refuse("genesis.unknown_equipment", format!("{system}: {sort}"));
        };
        let state = string(item, &["etat_initial"], &system)?;
        let at = match fitting.systems.iter().position(|(c, _)| c == category) {
            Some(at) => at,
            None => {
                fitting.systems.push((category.to_string(), Vec::new()));
                fitting.systems.len() - 1
            }
        };
        for _ in 0..quantity {
            fitting.systems[at].1.push((system.clone(), state.clone()));
        }
    }
    let names = field(preset, &["modules"], &preset_id)?
        .as_array()
        .cloned()
        .unwrap_or_default();
    for name in names {
        let Some(name) = name.as_str() else {
            return refuse("genesis.missing_field", format!("{preset_id}: modules"));
        };
        let Some(module) = modules
            .iter()
            .find(|m| m.get("id").and_then(Value::as_str) == Some(name))
        else {
            return refuse("genesis.unknown_equipment", format!("{preset_id}: {name}"));
        };
        let state = string(module, &["etat_initial"], name)?;
        if hold.is_none()
            && module
                .get("proprietes")
                .and_then(|p| p.get(container))
                .is_some()
        {
            hold = Some(name.to_string());
        }
        fitting.modules.push((name.to_string(), state));
    }
    let share = match preset.get("part") {
        None => 1,
        Some(v) => match v.as_i64() {
            Some(n) if n > 0 => n,
            _ => return refuse("genesis.invalid_preset_share", preset_id),
        },
    };
    Ok(Preset {
        id: preset_id,
        share,
        full_tank: full,
        fitting,
        hold,
    })
}
