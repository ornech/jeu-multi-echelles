//! Builds the facts from validated data: definition facts (module properties and their values
//! after the vessel modules, bodies last), ledger reasons, goods, population definitions, fact
//! types and rules, creation facts (body attachments after the places), market lines, residents,
//! then containers. Pure: no disk, no clock, no randomness; same data, same facts.

use std::collections::{BTreeMap, BTreeSet};

use kernel::{
    BOOTSTRAP_REASON, DeclaredFact, FactPayload, Flight, ItemCapability, ItemId, ItemLocation,
    ItemTypeId, TypeRef,
};
use serde_json::{Value, json};

use crate::cargo;
use crate::credit;
use crate::distress;
use crate::error::{Cause, LoadError};
use crate::flight;
use crate::market;
use crate::population;
use crate::presence;
use crate::radar;
use crate::rescue;
use crate::retention;
use crate::routine;
use crate::sources::{Sources, Table};
use crate::supply;

const EMPTY: &[Value] = &[];

fn rows<'a>(map: &'a BTreeMap<String, Table>, name: &str) -> &'a [Value] {
    map.get(name).map_or(EMPTY, |t| t.rows.as_slice())
}

fn file<'a>(map: &'a BTreeMap<String, Table>, name: &str) -> &'a str {
    map.get(name).map_or("", |t| t.file.as_str())
}

/// A malformed value, located by table and row.
pub(crate) struct Row<'a> {
    pub(crate) file: &'a str,
    pub(crate) line: usize,
    pub(crate) row: &'a Value,
}

impl Row<'_> {
    pub(crate) fn bad(&self, col: &str) -> LoadError {
        LoadError::at(Cause::FactMalformed, self.file, Some(self.line), Some(col))
    }

    pub(crate) fn text(&self, col: &str) -> Result<String, LoadError> {
        self.row[col]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| self.bad(col))
    }

    pub(crate) fn id(&self, col: &str) -> Result<u64, LoadError> {
        self.row[col].as_u64().ok_or_else(|| self.bad(col))
    }

    pub(crate) fn number(&self, col: &str) -> Result<u64, LoadError> {
        self.id(col)
    }
}

pub(crate) fn each<'a>(
    map: &'a BTreeMap<String, Table>,
    name: &'a str,
) -> impl Iterator<Item = Row<'a>> + 'a {
    let f = file(map, name);
    rows(map, name).iter().enumerate().map(move |(i, row)| Row {
        file: f,
        line: i + 1,
        row,
    })
}

pub(crate) fn same(row: &Value, col: &str, value: &str) -> bool {
    row[col].as_str() == Some(value)
}

/// Column `admis_en_genese` of a creation reason: 0 (default) or 1.
fn admitted_at_genesis(r: &Row) -> Result<bool, LoadError> {
    match r.row.get("admis_en_genese") {
        None => Ok(false),
        Some(v) => match v.as_u64() {
            Some(0) => Ok(false),
            Some(1) => Ok(true),
            _ => Err(r.bad("admis_en_genese")),
        },
    }
}

pub(crate) fn typed(fact_type: &str, payload: Value) -> Result<FactPayload, LoadError> {
    // The body and place declarations carrying the fields of their v2
    // (specs/noyau/positions-des-etablissements.md, sections 3.2 and 3.3), and the flight
    // convention naming its acceleration cap (specs/noyau/propulsion-longue-portee.md, PL-I1).
    let own_fields: &[&str] = if fact_type.starts_with("crew.order.") {
        &["direction", "container", "code"]
    } else {
        &[
            "rotation_initial_ndeg",
            "anchor",
            "crew_travel",
            "acceleration_cap_property",
        ]
    };
    let extended = own_fields.iter().any(|field| payload.get(*field).is_some());
    let version = if payload.get("gm_micro_km3_s2").is_some() {
        3 // specs/noyau/mise-en-orbite.md
    } else if extended {
        2
    } else {
        1
    };
    FactPayload::deserialize_typed(fact_type, version, &payload)
        .map_err(|_| LoadError::new(Cause::FactMalformed))
}

fn kind_of(nature: &str) -> Value {
    match nature.strip_prefix("entity:") {
        Some(kind) => json!({ "entity": kind }),
        None => json!(nature),
    }
}

/// The number of a sourced value (`valeur_sourcee`) designated by the column
/// `col` of `r`. The value must carry a status and a source: the schema only
/// requires the identifier, so the loader does.
fn sourced(src: &Sources, r: &Row, col: &str) -> Result<u64, LoadError> {
    let id = r.text(col)?;
    let v = each(&src.catalogue, "valeur_sourcee")
        .find(|v| same(v.row, "id", &id))
        .ok_or_else(|| r.bad(col))?;
    for needed in ["statut", "source"] {
        if v.row[needed].as_str().is_none_or(str::is_empty) {
            return Err(LoadError::at(
                Cause::ValueWithoutStatusOrSource,
                v.file,
                Some(v.line),
                Some(needed),
            ));
        }
    }
    v.number("valeur")
}

/// Definition facts, in the order of `specs/noyau/catalogue-du-monde.md` §6.
fn definitions(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let c = &src.catalogue;
    let mut out = Vec::new();

    // Reasons: the bootstrap reason first, the others in file order.
    let mut reasons: Vec<Row> = each(c, "motif_de_creation").collect();
    reasons.sort_by_key(|r| r.row["id"].as_str() != Some(BOOTSTRAP_REASON));
    for r in reasons {
        out.push(typed(
            "world.creation_reason.defined",
            json!({"creation_reason": r.text("id")?, "designation": r.text("designation")?,
                   "genesis_admitted": admitted_at_genesis(&r)?,
                   "reason": BOOTSTRAP_REASON}),
        )?);
    }
    for r in each(c, "type_d_interface") {
        out.push(typed(
            "interface.type.defined",
            json!({"interface_type": r.text("id")?, "designation": r.text("designation")?,
                   "reason": reason}),
        )?);
    }
    out.extend(items(c)?);
    let templates = quest_templates(c)?;
    if !templates.is_empty()
        && let Some((given_names, family_names)) = &src.inhabitant_names
    {
        out.push(FactPayload::InhabitantNamesDefined {
            given_names: given_names.clone(),
            family_names: family_names.clone(),
        });
    }
    out.extend(templates);
    for r in each(c, "categorie_d_entree") {
        let category = r.text("id")?;
        let mut claimable = Vec::new();
        for link in
            each(c, "etre_affirmable").filter(|l| same(l.row, "categorie_d_entree", &category))
        {
            let fact_type = link.text("type_affirmable")?;
            let mut params = Vec::new();
            for p in each(c, "parametre_affirmable")
                .filter(|p| same(p.row, "decrire_parametre", &fact_type))
            {
                params.push(json!({"name": p.text("nom")?, "kind": kind_of(&p.text("nature")?)}));
            }
            claimable.push(json!({"fact_type": fact_type, "params": params}));
        }
        out.push(typed(
            "logbook.entry_category.defined",
            json!({"category": category, "designation": r.text("designation")?,
                   "claimable": claimable, "reason": reason}),
        )?);
    }
    // The properties first: an onboard system and a module declare their values.
    out.extend(cargo::definitions(src, reason)?);
    for r in each(c, "module") {
        let module = r.text("id")?;
        let mut fact = json!({"module": module, "designation": r.text("designation")?,
                              "initial_state": r.text("etat_initial")?,
                              "properties": declared(c, "declarer_module", "module", &r.text("id")?)?,
                              "reason": reason});
        if let Some(screen) = screen_of(&r)? {
            fact["screen"] = screen;
        }
        out.push(typed("vessel.module.defined", fact)?);
    }
    for r in each(c, "systeme_embarque") {
        let system = r.text("id")?;
        let mut fact = json!({"onboard_system": system, "designation": r.text("designation")?,
                              "sort": r.text("avoir_sorte")?,
                              "initial_state": r.text("etat_initial")?,
                              "properties": declared(c, "declarer_systeme", "systeme_embarque", &system)?,
                              "reason": reason});
        if let Some(screen) = screen_of(&r)? {
            fact["screen"] = screen;
        }
        out.push(typed("vessel.system.defined", fact)?);
    }
    let categories = categories_in_order(c)?;
    for r in each(c, "classe_de_vaisseau") {
        let vessel_class = r.text("id")?;
        let present = categories_of(c, &vessel_class, &categories);
        let mut slots = Vec::new();
        for o in each(c, "offrir").filter(|o| same(o.row, "classe_de_vaisseau", &vessel_class)) {
            let sort = o.text("sorte")?;
            let category = each(c, "sorte")
                .find(|s| same(s.row, "id", &sort))
                .ok_or_else(|| o.bad("sorte"))?
                .text("appartenir")?;
            slots.push(json!({"sort": sort, "category": category,
                              "count": o.number("emplacements")?}));
        }
        slots.sort_by(|a, b| a["sort"].as_str().cmp(&b["sort"].as_str()));
        out.push(typed(
            "vessel.class.defined",
            json!({"vessel_class": vessel_class, "designation": r.text("designation")?,
                   "categories": present, "slots": slots,
                   "module_places": r.number("places_de_module")?,
                   "plan": plan_of(c, &vessel_class, [r.number("longueur")?, r.number("largeur")?])?,
                   "dockable": r.row.get("amarrable").filter(|v| !v.is_null()),
                   "reason": reason}),
        )?);
    }
    for r in each(c, "declarer_classe") {
        out.push(typed(
            "vessel.class.property.declared",
            json!({"vessel_class": r.text("classe_de_vaisseau")?,
                   "property": r.text("propriete")?, "value": r.number("valeur")?,
                   "reason": reason}),
        )?);
    }
    for r in each(c, "prereglage") {
        let vessel_preset = r.text("id")?;
        let mut grouped: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for e in each(c, "emporter_systeme").filter(|e| same(e.row, "prereglage", &vessel_preset)) {
            let system = e.text("systeme_embarque")?;
            let category = category_of(c, &system)?;
            grouped.entry(category.clone()).or_default().push(json!({
                "onboard_system": system, "quantity": e.number("quantite")?}));
        }
        let mut systems = Vec::new();
        for category in &categories {
            if let Some(entries) = grouped.remove(category) {
                systems.push(json!({"category": category, "onboard_systems": entries}));
            }
        }
        let modules: Vec<String> = each(c, "emporter_module")
            .filter(|m| same(m.row, "prereglage", &vessel_preset))
            .map(|m| m.text("module"))
            .collect::<Result<_, _>>()?;
        out.push(typed(
            "vessel.preset.defined",
            json!({"vessel_preset": vessel_preset, "vessel_class": r.text("configurer")?,
                   "designation": r.text("designation")?, "systems": systems,
                   "modules": modules, "reason": reason}),
        )?);
    }
    for r in each(c, "modele_de_robot") {
        out.push(typed(
            "robot.model.defined",
            json!({"robot_model": r.text("id")?, "designation": r.text("designation")?,
                   "reason": reason}),
        )?);
    }
    for r in each(c, "version_de_modele_de_robot") {
        let version = r.text("id")?;
        let mut protocol = Vec::new();
        for l in
            each(c, "regle_de_consignation").filter(|l| same(l.row, "consigner_selon", &version))
        {
            let id = l.text("id")?;
            let mut params = Vec::new();
            for p in each(c, "parametre_de_message").filter(|p| same(p.row, "definir_message", &id))
            {
                params.push(json!({"name": p.text("nom")?, "source": p.text("source")?}));
            }
            protocol.push(json!({"fact_type": l.text("type_de_fait")?,
                                 "category": l.text("classer_en")?,
                                 "message_id": l.text("identifiant_de_message")?,
                                 "params": params}));
        }
        out.push(typed(
            "robot.model_version.defined",
            json!({"robot_model": r.text("versionner")?, "model_version": version,
                   "version_number": r.number("numero_de_version")?, "protocol": protocol,
                   "reason": reason}),
        )?);
    }
    for r in each(c, "asteroide") {
        out.push(typed(
            "asteroid.defined",
            json!({"asteroid": r.text("id")?, "designation": r.text("designation")?,
                   "spectral_class": r.text("classe_spectrale")?,
                   "reserve_g": sourced(src, &r, "contenir_reserve")?, "reason": reason}),
        )?);
    }
    for r in each(c, "modele_de_foreuse") {
        out.push(typed(
            "drill.model.defined",
            json!({"drill_model": r.text("id")?, "designation": r.text("designation")?,
                   "yield_g_per_h": sourced(src, &r, "rendre")?,
                   "base_mtbf_ms": sourced(src, &r, "durer_entre_pannes")?,
                   "reliability_factor": sourced(src, &r, "multiplier_fiabilite")?,
                   "repair_ms": sourced(src, &r, "durer_reparation")?,
                   "parts_per_repair": sourced(src, &r, "consommer_pieces")?,
                   "reason": reason}),
        )?);
    }
    for r in each(c, "modele_de_mine") {
        out.push(typed(
            "mine.model.defined",
            json!({"mine_model": r.text("id")?, "designation": r.text("designation")?,
                   "drill_model": r.text("equiper_mine")?,
                   "stock_days": sourced(src, &r, "stocker_jours")?, "reason": reason}),
        )?);
    }
    for r in each(c, "source_de_pieces") {
        out.push(typed(
            "parts_source.defined",
            json!({"parts_source": r.text("id")?, "designation": r.text("designation")?,
                   "initial_lots": sourced(src, &r, "approvisionner")?, "reason": reason}),
        )?);
    }
    // Each body after its central body: an orbit names one already defined
    // (specs/noyau/positions-des-etablissements.md, section 3.1).
    let all: Vec<Row> = each(c, "corps").collect();
    let depth = |r: &Row| {
        let mut depth = 0;
        let mut at = r.row;
        while let Some(center) = at["orbiter"].as_str() {
            match all.iter().find(|o| same(o.row, "id", center)) {
                Some(o) if depth < all.len() => {
                    depth += 1;
                    at = o.row;
                }
                _ => break,
            }
        }
        depth
    };
    let mut order: Vec<(usize, Option<&str>, usize)> = all
        .iter()
        .enumerate()
        .map(|(at, r)| (depth(r), r.row["id"].as_str(), at))
        .collect();
    order.sort();
    for (_, _, at) in order {
        let r = &all[at];
        let mut p = json!({"body": r.text("id")?, "designation": r.text("designation")?,
                           "mean_radius_m": r.row["rayon_moyen"], "reason": reason});
        for (field, column) in ORBIT_COLUMNS {
            if !r.row[column].is_null() {
                p[field] = r.row[column].clone();
            }
        }
        out.push(typed("space.body.defined", p)?);
    }
    Ok(out)
}

/// The values a definition declares, by ascending property.
fn declared(
    c: &BTreeMap<String, Table>,
    table: &str,
    column: &str,
    owner: &str,
) -> Result<Value, LoadError> {
    let mut rows: Vec<Row> = each(c, table)
        .filter(|r| same(r.row, column, owner))
        .collect();
    rows.sort_by_key(|r| r.row["propriete"].as_str().map(str::to_string));
    let mut values = Vec::new();
    for r in rows {
        values.push(json!({"property": r.text("propriete")?, "value": r.number("valeur")?}));
    }
    Ok(Value::Array(values))
}

/// The screen a sheet declares, when it declares one.
fn screen_of(r: &Row) -> Result<Option<Value>, LoadError> {
    match r.row["ecran"].as_str() {
        None => Ok(None),
        Some(name) => Ok(Some(
            json!({"name": name, "designation": r.text("designation_d_ecran")?}),
        )),
    }
}

/// The categories of the catalogue, in the order of their file.
fn categories_in_order(c: &BTreeMap<String, Table>) -> Result<Vec<String>, LoadError> {
    each(c, "categorie_de_systeme")
        .map(|r| r.text("id"))
        .collect()
}

/// The deck plan a class declares: its hull, its pieces by identifier, its doors.
/// The identifier a sheet declares: the rows key a piece by its class (`<class>/<piece>`).
pub(crate) fn piece_name(key: &str) -> String {
    key.split_once('/')
        .map_or(key, |(_, name)| name)
        .to_string()
}

/// Millimetres walked through a door: centre of a piece to the centre of the door to the
/// centre of the other piece, in Manhattan distance. Transitional: until a class has a `graphe`
/// section, the cost is derived from its rectangles here and the kernel only receives the cost
/// (`specs/noyau/graphe-de-pont.md`, section 3.2).
fn crossing_cost_mm(first: Option<&[u64; 4]>, door: [u64; 4], second: Option<&[u64; 4]>) -> u64 {
    let centre = |r: &[u64; 4]| (r[0] * 1000 + r[2] * 500, r[1] * 1000 + r[3] * 500);
    let leg = |a: (u64, u64), b: (u64, u64)| a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
    let d = centre(&door);
    first
        .zip(second)
        .map_or(0, |(f, s)| leg(centre(f), d) + leg(d, centre(s)))
}

fn plan_of(
    c: &BTreeMap<String, Table>,
    vessel_class: &str,
    hull: [u64; 2],
) -> Result<Value, LoadError> {
    let mut pieces = Vec::new();
    let mut ids = BTreeSet::new();
    let mut rects: BTreeMap<String, [u64; 4]> = BTreeMap::new();
    for p in each(c, "piece_de_pont").filter(|p| same(p.row, "composer_pont", vessel_class)) {
        let key = p.text("id")?;
        let mut entry = json!({
            "piece": piece_name(&key),
            "kind": p.text("genre")?,
            "rect": [p.number("x")?, p.number("y")?, p.number("largeur")?,
                     p.number("hauteur")?],
        });
        if let Some(category) = p.row["loger_systeme"].as_str() {
            entry["category"] = json!(category);
        }
        if p.row["cabine_privee"].as_bool() == Some(true) {
            entry["private_to_captain"] = json!(true);
        }
        rects.insert(
            key.clone(),
            [
                p.number("x")?,
                p.number("y")?,
                p.number("largeur")?,
                p.number("hauteur")?,
            ],
        );
        ids.insert(key);
        pieces.push(entry);
    }
    pieces.sort_by(|a, b| a["piece"].as_str().cmp(&b["piece"].as_str()));
    let mut doors = Vec::new();
    for d in each(c, "percer") {
        let first = d.text("premiere_piece")?;
        let second = d.text("seconde_piece")?;
        if !ids.contains(&first) || !ids.contains(&second) {
            continue;
        }
        let rect = [
            d.number("x")?,
            d.number("y")?,
            d.number("largeur")?,
            d.number("hauteur")?,
        ];
        let cost_mm = crossing_cost_mm(rects.get(&first), rect, rects.get(&second));
        doors.push(json!({
            "between": [piece_name(&first), piece_name(&second)],
            "rect": rect,
            "cost_mm": cost_mm,
        }));
    }
    doors.sort_by(|a, b| {
        let key = |door: &Value| {
            (
                door["between"][0].as_str().map(str::to_string),
                door["between"][1].as_str().map(str::to_string),
            )
        };
        key(a).cmp(&key(b))
    });
    let mut exits = Vec::new();
    for d in each(c, "porte_exterieure") {
        let piece = d.text("donner_sur")?;
        if !ids.contains(&piece) {
            continue;
        }
        exits.push(json!({
            "piece": piece_name(&piece),
            "rect": [d.number("x")?, d.number("y")?, d.number("largeur")?,
                     d.number("hauteur")?],
        }));
    }
    exits.sort_by_key(|door| {
        let rect: Vec<u64> = door["rect"]
            .as_array()
            .map(|r| r.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default();
        (door["piece"].as_str().map(str::to_string), rect)
    });
    let mut plan = json!({"hull": hull, "pieces": pieces, "doors": doors});
    if !exits.is_empty() {
        plan["exterior_doors"] = json!(exits);
    }
    Ok(plan)
}

/// The categories a class has, in the order of the categories file.
fn categories_of(
    c: &BTreeMap<String, Table>,
    vessel_class: &str,
    categories: &[String],
) -> Vec<String> {
    let present: BTreeSet<String> = each(c, "classer")
        .filter(|row| same(row.row, "classe_de_vaisseau", vessel_class))
        .filter_map(|row| row.row["categorie_de_systeme"].as_str().map(str::to_string))
        .collect();
    categories
        .iter()
        .filter(|category| present.contains(*category))
        .cloned()
        .collect()
}

/// The category of the sort of an onboard system.
fn category_of(c: &BTreeMap<String, Table>, system: &str) -> Result<String, LoadError> {
    let definition = each(c, "systeme_embarque")
        .find(|r| same(r.row, "id", system))
        .ok_or_else(|| LoadError::new(Cause::FactMalformed))?;
    let sort = definition.text("avoir_sorte")?;
    each(c, "sorte")
        .find(|r| same(r.row, "id", &sort))
        .ok_or_else(|| LoadError::new(Cause::FactMalformed))?
        .text("appartenir")
}

/// Field of the body fact, column of the body that gives it. The kernel refuses an orbit, or a
/// rotation, that has some of them only.
const ORBIT_COLUMNS: [(&str, &str); 7] = [
    ("central_body", "orbiter"),
    ("orbit_radius_m", "rayon_d_orbite"),
    ("mean_motion_ndeg_per_day", "mouvement_moyen"),
    ("initial_phase_ndeg", "phase_initiale"),
    ("rotation_initial_ndeg", "rotation_initiale"),
    ("rotation_ndeg_per_day", "rotation_par_jour"),
    ("gm_micro_km3_s2", "parametre_gravitationnel"),
];

/// Rows of a world table by ascending id.
pub(crate) fn by_id<'a>(w: &'a BTreeMap<String, Table>, name: &'a str) -> Vec<Row<'a>> {
    let mut v: Vec<Row> = each(w, name).collect();
    v.sort_by_key(|r| r.row["id"].as_u64());
    v
}

/// Creation facts: places, characters, vessels, logbooks, robots. A vessel
/// cites its place, so every place exists before the vessels. For a zero state, a vessel may
/// hold near an establishment instead of being moored: it is registered at that establishment,
/// and its holding follows the registrations.
fn creations(src: &Sources, reason: &str, zero: bool) -> Result<Vec<FactPayload>, LoadError> {
    let (c, w) = (&src.catalogue, &src.world);
    let mut out = Vec::new();
    for r in by_id(w, "lieu") {
        let mut p = json!({"place": r.id("id")?, "reason": reason});
        if let Some(enclosing) = r.row["contenir_lieu"].as_u64() {
            p["enclosing_place"] = json!(enclosing);
        }
        if let Some(name) = r.row["nom"].as_str() {
            p["name"] = json!(name);
        }
        if let Some(docks) = r.row.get("nombre_de_docks").and_then(Value::as_u64) {
            p["docks"] = json!(docks);
        }
        out.push(typed("place.creation.completed", p)?);
    }
    // Body attachments, after every place exists.
    for r in by_id(w, "lieu") {
        if !r.row["se_rattacher"].is_null() {
            let mut p = json!({"place": r.id("id")?, "body": r.text("se_rattacher")?});
            // An anchor (specs/noyau/positions-des-etablissements.md, section 3.3).
            if let Some(anchor) = r.row["se_rattacher_ancrage"].as_str() {
                p["anchor"] = json!(anchor);
                p["distance_m"] = json!(r.row["se_rattacher_distance"].as_i64().unwrap_or(0));
                p["angle_ndeg"] = json!(r.row["se_rattacher_angle"].as_i64().unwrap_or(0));
            }
            out.push(typed("place.body.declared", p)?);
        }
    }
    for r in by_id(w, "personnage") {
        out.push(typed(
            "character.creation.completed",
            json!({"character": r.id("id")?, "name": r.row["nom"],
                   "place": r.id("se_trouver_personnage")?, "reason": reason}),
        )?);
    }
    // Account attachments, after every character exists: column `controler` (opaque account id).
    for r in by_id(w, "personnage") {
        if let Some(account) = r.row["controler"].as_str() {
            out.push(typed(
                "character.control.assigned",
                json!({"character": r.id("id")?, "account": account, "reason": reason}),
            )?);
        }
    }
    let mut holdings = Vec::new();
    // Indexed once: systems by vessel, components by system, modules by vessel, in id order.
    let mut systems_of: BTreeMap<u64, Vec<Row>> = BTreeMap::new();
    for s in by_id(w, "systeme") {
        if let Some(vessel) = s.row["comprendre_systeme"].as_u64() {
            systems_of.entry(vessel).or_default().push(s);
        }
    }
    let mut components_of: BTreeMap<u64, Vec<Row>> = BTreeMap::new();
    for k in by_id(w, "composant") {
        if let Some(system) = k.row["integrer_composant"].as_u64() {
            components_of.entry(system).or_default().push(k);
        }
    }
    let mut modules_of: BTreeMap<u64, Vec<Row>> = BTreeMap::new();
    for m in by_id(w, "module_installe") {
        if let Some(vessel) = m.row["equiper_vaisseau"].as_u64() {
            modules_of.entry(vessel).or_default().push(m);
        }
    }
    let categories_order = categories_in_order(c)?;
    for r in by_id(w, "vaisseau") {
        let vessel = r.id("id")?;
        let owner = match (
            r.row["posseder_par_personnage"].as_u64(),
            r.row["posseder_par_organisation"].as_u64(),
        ) {
            (Some(id), None) => json!({"character": id}),
            (None, Some(id)) => json!({"organisation": id}),
            _ => {
                return Err(LoadError::at(
                    Cause::OwnerNotExactlyOne,
                    r.file,
                    Some(r.line),
                    None,
                ));
            }
        };
        let holding = r
            .row
            .get("attendre")
            .and_then(Value::as_u64)
            .filter(|_| zero);
        if let Some(station) = holding {
            let dockable = each(c, "classe_de_vaisseau")
                .find(|k| same(k.row, "id", &r.text("etre_de_classe").unwrap_or_default()))
                .and_then(|k| k.row.get("amarrable").and_then(Value::as_bool))
                .unwrap_or(true);
            holdings.push(Flight::holding(
                i64::try_from(vessel).map_err(|_| r.bad("id"))?,
                i64::try_from(station).map_err(|_| r.bad("attendre"))?,
                dockable,
            ));
        }
        let Some(moored_at) = r.row["amarrer"].as_u64().or(holding) else {
            return Err(LoadError::at(
                Cause::NotMooredAtCreation,
                r.file,
                Some(r.line),
                Some("amarrer"),
            ));
        };
        let vessel_class = r.text("etre_de_classe")?;
        let mut systems = Vec::new();
        for s in systems_of.get(&vessel).into_iter().flatten() {
            let system = s.id("id")?;
            let category = s.text("concretiser_systeme")?;
            let mut components = Vec::new();
            for k in components_of.get(&system).into_iter().flatten() {
                components.push(json!({"component": k.id("id")?,
                                       "onboard_system": k.text("installer_systeme")?,
                                       "state": k.text("etat")?}));
            }
            systems.push(json!({"system": system, "category": category, "components": components}));
        }
        let modules: Vec<Value> = modules_of
            .get(&vessel)
            .into_iter()
            .flatten()
            .map(|m| {
                Ok(
                    json!({"installed_module": m.id("id")?, "module": m.text("installer_module")?,
                          "state": m.text("etat")?}),
                )
            })
            .collect::<Result<_, LoadError>>()?;
        let categories = categories_of(c, &vessel_class, &categories_order);
        out.push(typed(
            "vessel.registration.completed",
            json!({"vessel": vessel, "owner": owner, "vessel_class": vessel_class,
                   "place": r.id("constituer_lieu")?, "moored_at": moored_at,
                   "dock": r.row.get("amarrer_numero_de_dock").filter(|v| !v.is_null()),
                   "permanent_identity": r.text("identite_permanente")?,
                   "name": r.text("nom")?, "flag": r.text("pavillon")?,
                   "categories": categories, "systems": systems, "modules": modules,
                   "reason": reason}),
        )?);
    }
    out.extend(holdings);
    if zero {
        out.extend(crews(src, reason)?);
    }
    for r in by_id(w, "journal") {
        out.push(typed(
            "logbook.creation.completed",
            json!({"logbook": r.id("id")?, "rights_holder": r.id("detenir_droits")?,
                   "original_vessel": r.id("placer_original")?, "reason": reason}),
        )?);
    }
    for r in by_id(w, "robot") {
        let port = r.id("equiper_robot")?;
        let interface_type = each(w, "interface")
            .find(|i| i.row["id"].as_u64() == Some(port))
            .ok_or_else(|| r.bad("equiper_robot"))?
            .text("etre_d_un_type_d_interface")?;
        out.push(typed(
            "robot.creation.completed",
            json!({"robot": r.id("id")?, "logbook": r.id("servir_journal")?,
                   "place": r.id("se_trouver_robot")?, "interface_port": port,
                   "interface_type": interface_type,
                   "model_version": r.text("installer_version")?, "reason": reason}),
        )?);
    }
    if zero {
        for r in by_id(w, "objet_personnel") {
            let owner = r.id("etre_possede_par_personnage")?;
            let location = match r.text("emplacement")?.as_str() {
                "porte" => ItemLocation::Carried(kernel::EntityId(owner)),
                "placard" => ItemLocation::Locker(kernel::EntityId(owner)),
                "sol" => ItemLocation::StationFloor {
                    station: kernel::EntityId(r.id("reposer_dans_lieu")?),
                    module: u32::try_from(r.id("module")?).map_err(|_| r.bad("module"))?,
                },
                _ => return Err(r.bad("emplacement")),
            };
            out.push(FactPayload::PersonalItemInstanceDeclared {
                item: ItemId(r.id("id")?),
                item_type: ItemTypeId(
                    r.text("appartenir_au_type")?
                        .parse()
                        .map_err(|_| r.bad("appartenir_au_type"))?,
                ),
                owner: kernel::EntityId(owner),
                location,
                quantity: r.id("quantite")?,
            });
        }
    }
    Ok(out)
}

/// The crew of each vessel and the initial affiliation of its members: a character of a crew
/// serves the organization its crew owes allegiance to, in its trade (column `metier`).
fn crews(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let w = &src.world;
    let crews: BTreeMap<u64, (u64, u64)> = by_id(w, "equipage")
        .into_iter()
        .map(|r| {
            Ok((
                r.id("id")?,
                (r.id("exploiter")?, r.id("preter_allegeance_equipage")?),
            ))
        })
        .collect::<Result<_, LoadError>>()?;
    let mut out = Vec::new();
    for r in by_id(w, "personnage") {
        let character = r.id("id")?;
        let organization =
            if let Some(crew) = r.row.get("appartenir_equipage").and_then(Value::as_u64) {
                let (vessel, organization) = *crews
                    .get(&crew)
                    .ok_or_else(|| r.bad("appartenir_equipage"))?;
                out.push(typed(
                    "vessel.crew.member.assigned",
                    json!({"vessel": vessel, "character": character, "reason": reason}),
                )?);
                organization
            } else if let Some(organization) = r
                .row
                .get("preter_allegeance_personnage")
                .and_then(Value::as_u64)
            {
                organization
            } else {
                continue;
            };
        out.push(typed(
            "character.initial_affiliation.assigned",
            json!({"character": character, "organization": organization,
                   "profession": r.text("metier")?, "reason": reason}),
        )?);
    }
    Ok(out)
}

/// The steps of a quest, each with the text key `<template key>.<step>` (QC-R1); a quest with a
/// reply to bring back adds `answered`.
const QUEST_STEPS: [&str; 6] = [
    "offered",
    "accepted",
    "delivered",
    "refused",
    "expired",
    "failed",
];

/// The functions of an object that the kernel carries out, by the name the catalogue gives them.
/// A function the kernel does not know is refused: its name says where it runs.
const KERNEL_FUNCTIONS: [&str; 4] = ["tirer", "ouvrir", "porter", "reparer"];

/// The functions of an object that the client carries out; the kernel only lets them through.
pub const CLIENT_FUNCTIONS: [&str; 2] = ["eclairer", "lire_heure"];

/// The functions of a catalogue object: each entry names one function and holds its parameters.
fn functions<'a>(r: &Row<'a>) -> Result<Vec<(&'a str, &'a Value)>, LoadError> {
    let Some(list) = r.row["fonctions"].as_array() else {
        return Err(r.bad("fonctions"));
    };
    list.iter()
        .map(|entry| {
            entry
                .as_object()
                .and_then(|map| map.iter().next())
                .filter(|(name, _)| {
                    KERNEL_FUNCTIONS.contains(&name.as_str())
                        || CLIENT_FUNCTIONS.contains(&name.as_str())
                })
                .map(|(name, params)| (name.as_str(), params))
                .ok_or_else(|| r.bad("fonctions"))
        })
        .collect()
}

/// The item type code of the catalogue object named in column `col` of `r`; an object that
/// cannot be carried by hand is refused when `carried`.
fn item_type_code(
    c: &BTreeMap<String, Table>,
    r: &Row,
    id: &str,
    col: &str,
) -> Result<u64, LoadError> {
    let object = each(c, "objet")
        .find(|o| same(o.row, "id", id))
        .ok_or_else(|| r.bad(col))?;
    if object.row["portable"] != Value::Bool(true) {
        return Err(r.bad(col));
    }
    id.parse().map_err(|_| r.bad(col))
}

/// The definition of each catalogue object and one capability per function it confers
/// (`specs/noyau/capacites-des-objets.md`); the object identifier is its item type code.
fn items(c: &BTreeMap<String, Table>) -> Result<Vec<FactPayload>, LoadError> {
    let mut out = Vec::new();
    for r in each(c, "objet") {
        let item_type: u64 = r.text("id")?.parse().map_err(|_| r.bad("id"))?;
        let functions = functions(&r)?;
        out.push(typed(
            "personal_item.type.defined",
            json!({"item_type": item_type,
                   "equipable": functions.iter().any(|(name, _)| *name == "porter")}),
        )?);
        for (name, params) in functions {
            let capability = match name {
                "tirer" => ItemCapability::Shoot {
                    damage: params["degat"]
                        .as_u64()
                        .and_then(|d| u32::try_from(d).ok())
                        .ok_or_else(|| r.bad("fonctions"))?,
                },
                "ouvrir" => ItemCapability::Open {
                    services: vec![
                        params["service"]
                            .as_str()
                            .ok_or_else(|| r.bad("fonctions"))?
                            .to_string(),
                    ],
                },
                "reparer" => ItemCapability::Repair,
                _ => continue,
            };
            out.push(FactPayload::PersonalItemCapabilityDefined {
                item_type: ItemTypeId(item_type),
                capability,
            });
        }
    }
    for r in each(c, "dotation_de_depart") {
        item_type_code(c, &r, &r.text("doter")?, "doter")?;
    }
    for r in each(c, "convention_d_objets") {
        let count = |column: &str| {
            r.number(column)
                .and_then(|n| u32::try_from(n).map_err(|_| r.bad(column)))
        };
        out.push(FactPayload::PersonalItemLimitsDefined {
            carried: count("objets_portes")?,
            locker: count("objets_au_casier")?,
        });
    }
    for r in each(c, "offre_d_objet") {
        out.push(FactPayload::PersonalItemOfferDefined {
            offer: r.text("id")?.parse().map_err(|_| r.bad("id"))?,
            item_type: ItemTypeId(item_type_code(
                c,
                &r,
                &r.text("vendre_objet")?,
                "vendre_objet",
            )?),
            shop: r.text("boutique")?,
            price_credits: r.number("prix")?,
        });
    }
    Ok(out)
}

/// The vessels the shipyards sell, each built from a preset already defined.
fn vessel_offers(c: &BTreeMap<String, Table>) -> Result<Vec<FactPayload>, LoadError> {
    let mut out = Vec::new();
    for r in each(c, "offre_de_vaisseau") {
        out.push(FactPayload::VesselOfferDefined {
            offer: r.text("id")?.parse().map_err(|_| r.bad("id"))?,
            shop: r.text("boutique")?,
            vessel_preset: r.text("vendre_vaisseau")?,
            name: r.text("nom")?,
            flag: r.text("pavillon")?,
            price_credits: r.number("prix")?,
            reason: r.text("motiver_la_vente")?,
        });
    }
    Ok(out)
}

/// The onboard systems the shipyards fit.
fn equipment_offers(c: &BTreeMap<String, Table>) -> Result<Vec<FactPayload>, LoadError> {
    let mut out = Vec::new();
    for r in each(c, "offre_d_equipement") {
        out.push(FactPayload::EquipmentOfferDefined {
            offer: r.text("id")?.parse().map_err(|_| r.bad("id"))?,
            shop: r.text("boutique")?,
            onboard_system: r.text("poser_systeme")?,
            price_credits: r.number("prix")?,
            fitting_ticks: u32::try_from(r.number("delai_de_pose")?)
                .map_err(|_| r.bad("delai_de_pose"))?,
            by_unit: r.row.get("a_l_unite").and_then(Value::as_bool) == Some(true),
        });
    }
    Ok(out)
}

/// One definition per quest template of the catalogue (QC-R1).
fn quest_templates(c: &BTreeMap<String, Table>) -> Result<Vec<FactPayload>, LoadError> {
    let mut out = Vec::new();
    for r in each(c, "gabarit_de_quete") {
        let id = r.text("id")?;
        let template: u64 = id.parse().map_err(|_| r.bad("id"))?;
        let key = r.text("cle_de_texte")?;
        let item = |code: &str, column| item_type_code(c, &r, code, column).map(ItemTypeId);
        let items = |column: &'static str| {
            (r.row
                .get(column)
                .and_then(Value::as_array)
                .into_iter()
                .flatten())
            .map(|code| item(code.as_str().ok_or_else(|| r.bad(column))?, column))
            .collect::<Result<Vec<_>, _>>()
        };
        let one = |column: &'static str| {
            (r.row.get(column).and_then(Value::as_str))
                .map(|code| item(code, column))
                .transpose()
        };
        let reply_type = one("rapporter_colis")?;
        let sums = (r
            .row
            .get("sommes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten())
        .map(|sum| sum.as_u64().ok_or_else(|| r.bad("sommes")))
        .collect::<Result<Vec<_>, _>>()?;
        out.push(FactPayload::QuestTemplateDefined {
            template,
            parcel_type: one("transporter_colis")?,
            reply_type,
            wanted: items("objets_demandes")?,
            hunt: r.row.get("chasse").and_then(Value::as_bool) == Some(true),
            smuggling: r.row.get("contrebande").and_then(Value::as_bool) == Some(true),
            rewards: items("recompenses")?,
            sums,
            period_ticks: r.number("periode_de_declenchement")?,
            max_offers: u32::try_from(r.number("offres_maximales")?)
                .map_err(|_| r.bad("offres_maximales"))?,
            validity_ticks: r.number("duree_de_validite")?,
            delay_ticks: r.number("delai_de_livraison")?,
            texts: QUEST_STEPS
                .iter()
                .chain(reply_type.map(|_| &"answered"))
                .map(|step| (step.to_string(), format!("{key}.{step}")))
                .collect(),
        });
    }
    Ok(out)
}

/// Whether the catalogue defines a quest template.
pub(crate) fn has_quest_templates(src: &Sources) -> bool {
    each(&src.catalogue, "gabarit_de_quete").next().is_some()
}

/// A fact of the delivery contracting, declared with integer fields.
fn declared_integers(fact_type: &str, fields: &[(&str, i64)]) -> FactPayload {
    FactPayload::Declared(DeclaredFact {
        fact: TypeRef {
            name: fact_type.into(),
            version: 1,
        },
        fields: fields
            .iter()
            .map(|(name, value)| ((*name).to_string(), *value))
            .collect(),
    })
}

/// The delivery terms of the catalogue, and the deposit rate of each organization by its type;
/// a type without a row requires no deposit.
fn delivery_terms(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let mut out = Vec::new();
    for r in each(&src.catalogue, "convention_de_livraison") {
        out.push(declared_integers(
            "delivery.terms.defined",
            &[
                ("min_quantity", r.number("quantite_minimale")? as i64),
                ("delivery_delay", r.number("delai_de_livraison")? as i64),
                ("penalty_rate", r.number("taux_de_penalite")? as i64),
                (
                    "late_period",
                    r.number("duree_de_periode_de_retard")? as i64,
                ),
                (
                    "max_late_periods",
                    r.number("periodes_de_retard_maximales")? as i64,
                ),
            ],
        ));
    }
    let mut rates = BTreeMap::new();
    for r in each(&src.catalogue, "caution_de_type") {
        rates.insert(r.text("type_d_organisation")?, r.number("taux_de_caution")?);
    }
    for r in by_id(&src.world, "organisation") {
        if let Some(rate) = rates.get(&r.text("type")?) {
            out.push(declared_integers(
                "organization.deposit_rate.defined",
                &[("organization", r.id("id")? as i64), ("rate", *rate as i64)],
            ));
        }
    }
    Ok(out)
}

/// The station containing each counter of the world (R1 of the counter specification).
fn counter_stations(src: &Sources) -> BTreeMap<u64, u64> {
    by_id(&src.world, "lieu")
        .into_iter()
        .filter(|r| r.row["archetype"].as_str() == Some(starting_world::COUNTER_ARCHETYPE))
        .filter_map(|r| Some((r.row["id"].as_u64()?, r.row["contenir_lieu"].as_u64()?)))
        .collect()
}

/// One declaration per counter place: the counter and the station containing it.
fn counters(src: &Sources) -> Vec<FactPayload> {
    counter_stations(src)
        .into_iter()
        .map(|(counter, station)| {
            declared_integers(
                "commerce.counter.declared",
                &[("counter", counter as i64), ("station", station as i64)],
            )
        })
        .collect()
}

/// The freight zone of each place served, then the tariff of each pair of zones.
fn freight_zones(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let places = by_id(&src.world, "lieu_de_fret").into_iter().map(|r| {
        Ok(declared_integers(
            "delivery.freight_zone.assigned",
            &[
                ("station", r.id("desservir_en_fret")? as i64),
                ("zone", r.number("zone")? as i64),
            ],
        ))
    });
    let tariffs = by_id(&src.world, "tarif_de_zone").into_iter().map(|r| {
        Ok(declared_integers(
            "delivery.zone_tariff.declared",
            &[
                ("first_zone", r.number("premiere_zone")? as i64),
                ("second_zone", r.number("seconde_zone")? as i64),
                ("tariff", r.number("tarif")? as i64),
                ("trip_expense", r.number("frais_de_trajet")? as i64),
                ("full_load", r.number("charge_complete")? as i64),
                ("crew_share", r.number("part_equipage")? as i64),
            ],
        ))
    });
    places.chain(tariffs).collect()
}

fn delivery_contracts(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let stations = counter_stations(src);
    by_id(&src.world, "contrat_de_livraison")
        .into_iter()
        .map(|r| -> Result<Vec<FactPayload>, LoadError> {
            let contract_id = r.id("id")? as i64;
            // An offer or a destination that is not a counter is refused (R4).
            let station_of = |col: &str| -> Result<(i64, i64), LoadError> {
                let counter = r.id(col)?;
                let station = stations.get(&counter).ok_or_else(|| r.bad(col))?;
                Ok((counter as i64, *station as i64))
            };
            let (_, offer_station) = station_of("comptoir_offre")?;
            let (_, destination) = station_of("comptoir_destination")?;
            let fields = [
                ("contract", contract_id),
                ("offer_station", offer_station),
                ("destination", destination),
                ("good", r.number("bien")? as i64),
                ("quantity", r.number("quantite")? as i64),
                ("payment", r.number("paiement")? as i64),
            ]
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect::<BTreeMap<_, _>>();
            let mut fields = fields;
            if let Some(issuer) = r.row["emetteur"].as_u64() {
                fields.insert("issuer".to_string(), issuer as i64);
            }
            let declared = FactPayload::Declared(DeclaredFact {
                fact: TypeRef {
                    name: "delivery.contract.declared".into(),
                    version: 1,
                },
                fields,
            });
            let mut facts = vec![declared];
            if let (Some(published_at), Some(acceptance_deadline), Some(expires_at)) = (
                r.row["publie_a"].as_u64(),
                r.row["echeance_attribution"].as_u64(),
                r.row["echeance_expiration"].as_u64(),
            ) {
                facts.push(FactPayload::Declared(DeclaredFact {
                    fact: TypeRef {
                        name: "delivery.contract.scheduled".into(),
                        version: 1,
                    },
                    fields: [
                        ("contract".into(), contract_id),
                        ("published_at".into(), published_at as i64),
                        ("acceptance_deadline".into(), acceptance_deadline as i64),
                        ("expires_at".into(), expires_at as i64),
                    ]
                    .into_iter()
                    .collect(),
                }));
            }
            Ok(facts)
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|groups| groups.into_iter().flatten().collect())
}

fn industrial_processes(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    let processes = by_id(&src.world, "processus_industriel")
        .into_iter()
        .map(|row| {
            Ok(FactPayload::Declared(DeclaredFact {
                fact: TypeRef {
                    name: "industry.process.declared".into(),
                    version: 1,
                },
                fields: [
                    ("process".into(), row.id("id")? as i64),
                    ("station".into(), row.id("lieu")? as i64),
                    ("activity".into(), row.number("activite")? as i64),
                    ("product".into(), row.number("bien")? as i64),
                    (
                        "nominal_capacity".into(),
                        row.number("capacite_nominale")? as i64,
                    ),
                    ("period_ms".into(), row.number("duree_de_periode")? as i64),
                    (
                        "first_deadline_ms".into(),
                        row.number("premiere_echeance")? as i64,
                    ),
                ]
                .into_iter()
                .collect(),
            }))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let inputs = by_id(&src.world, "intrant_industriel")
        .into_iter()
        .map(|row| {
            Ok(FactPayload::Declared(DeclaredFact {
                fact: TypeRef {
                    name: "industry.input.declared".into(),
                    version: 1,
                },
                fields: [
                    ("process".into(), row.id("processus")? as i64),
                    ("good".into(), row.number("bien")? as i64),
                    ("quantity".into(), row.number("quantite_par_cycle")? as i64),
                ]
                .into_iter()
                .collect(),
            }))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(processes.into_iter().chain(inputs).collect())
}

/// The definitions and the objects of the zero state of a starting world
/// (`specs/noyau/genese-du-monde-de-depart.md`, section 2): the facts of the catalogue, to record,
/// then the objects, each in the form of the fact that would have created it, to import without
/// any fact.
pub fn build_zero_state(src: &Sources) -> Result<(Vec<FactPayload>, Vec<FactPayload>), LoadError> {
    let facts = facts_of(src, true).map_err(|e| src.locate(e))?;
    let (definitions, objects): (Vec<_>, Vec<_>) = facts.into_iter().partition(|f| !is_object(f));
    // The authority over a place follows every place.
    let (authorities, objects): (Vec<_>, Vec<_>) = objects
        .into_iter()
        .partition(|f| matches!(f, FactPayload::PlaceAuthorityDeclared { .. }));
    // The cohorts follow the authorities: a cohort's category belongs to the one in power.
    let (cohorts, mut objects): (Vec<_>, Vec<_>) = objects.into_iter().partition(|f| {
        matches!(
            f,
            FactPayload::CohortDeclared { .. } | FactPayload::CohortChildrenDeclared { .. }
        )
    });
    objects.extend(authorities);
    objects.extend(cohorts);
    Ok((definitions, objects))
}

/// Whether a fact describes an object of the zero state rather than a definition.
fn is_object(fact: &FactPayload) -> bool {
    matches!(
        fact,
        FactPayload::OrganizationDeclared { .. }
            | FactPayload::PlaceAuthorityDeclared { .. }
            | FactPayload::CohortDeclared { .. }
            | FactPayload::CohortChildrenDeclared { .. }
            // The categories belong to the organizations in power, objects of the world.
            | FactPayload::PopulationCategoryDefined { .. }
            | FactPayload::PopulationConsumptionDefined { .. }
            | FactPayload::PopulationWeightDefined { .. }
            | FactPayload::PopulationDepartureDefined { .. }
            | FactPayload::PopulationDemographyDefined { .. }
            | FactPayload::PlaceCreationCompleted { .. }
            | FactPayload::PlaceBodyDeclared { .. }
            | FactPayload::CharacterCreationCompleted { .. }
            | FactPayload::VesselRegistrationCompleted { .. }
            | FactPayload::VesselCrewMemberAssigned { .. }
            | FactPayload::CharacterInitialAffiliationAssigned { .. }
            | FactPayload::CharacterControlAssigned { .. }
            | FactPayload::LogbookCreationCompleted { .. }
    ) || kernel::is_zero_state_declaration(fact)
}

/// The facts of the genesis, in the order the kernel expects
/// (specs/noyau/marche-au-lancement.md, section 3.2, and specs/noyau/cohortes.md,
/// section 3.3).
pub fn build_facts(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    facts(src).map_err(|e| src.locate(e))
}

fn facts(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    facts_of(src, false)
}

/// The conventions of the credit, the cargo and the population: by catalogue table, its fact
/// type and the fields of the fact, by column.
/// A catalogue table, the fact type it gives and the field of each column.
type Convention = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

const CONVENTIONS: [Convention; 3] = [
    (
        "convention_de_credit",
        "credit.convention.defined",
        &[("unite", "unit"), ("motif_d_ouverture", "opening_reason")],
    ),
    (
        "convention_de_cargaison",
        "cargo.convention.defined",
        &[
            ("places_de_caissons", "slots_property"),
            ("capacite_de_caisson", "capacity_property"),
        ],
    ),
    (
        "convention_de_population",
        "population.convention.defined",
        &[("motif_initial", "initial_reason")],
    ),
];

/// The conventions of the catalogue, by table then in file order: the kernel accepts one of
/// each.
fn conventions(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
    let mut out = Vec::new();
    for (table, fact_type, columns) in CONVENTIONS {
        for r in each(&src.catalogue, table) {
            let mut fields = serde_json::Map::new();
            for (column, field) in columns {
                fields.insert((*field).to_string(), json!(r.text(column)?));
            }
            fields.insert("reason".to_string(), json!(reason));
            out.push(typed(fact_type, fields.into())?);
        }
    }
    for r in each(&src.catalogue, "conteneur") {
        out.push(typed(
            "cargo.container.format.defined",
            json!({
                "capacity": r.number("capacite")?,
                "unit": r.text("unite")?,
                "preparation": r.number("duree_de_preparation")?,
                "reason": reason,
            }),
        )?);
    }
    for r in each(&src.catalogue, "manutention") {
        out.push(typed(
            "handling.convention.defined",
            json!({
                "exoskeleton": r.text("exosquelette")?,
                "ramp_travel": r.number("duree_de_mouvement_de_rampe")?,
                "task_duration": r.number("duree_de_tache")?,
                "crew_travel": r.number("duree_de_trajet_equipier")?,
                "damage_probability": r.number("probabilite_de_dommage")?,
                "damage_fraction": r.number("fraction_de_dommage")?,
                "reason": reason,
            }),
        )?);
    }
    Ok(out)
}

fn relations(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    each(&src.world, "etre_envers")
        .map(|row| {
            let level = match row.text("niveau")?.as_str() {
                "alliance" => 0,
                "amitie" => 1,
                "neutralite" => 2,
                "mefiance" => 3,
                "rivalite" => 4,
                "hostilite" => 5,
                "conflit_ouvert" => 6,
                _ => return Err(row.bad("niveau")),
            };
            Ok(FactPayload::Declared(DeclaredFact {
                fact: TypeRef {
                    name: "relation.attitude.declared".to_string(),
                    version: 1,
                },
                fields: [
                    ("source".to_string(), row.id("de")? as i64),
                    ("target".to_string(), row.id("envers")? as i64),
                    ("level".to_string(), level),
                ]
                .into_iter()
                .collect(),
            }))
        })
        .collect()
}

fn facts_of(src: &Sources, zero: bool) -> Result<Vec<FactPayload>, LoadError> {
    // The reason of the genesis facts is the first one the catalogue marks as
    // admitted at genesis (never chosen by its name).
    let mut reason = None;
    for r in each(&src.catalogue, "motif_de_creation") {
        if reason.is_none() && r.text("id")? != BOOTSTRAP_REASON && admitted_at_genesis(&r)? {
            reason = Some(r.text("id")?);
        }
    }
    let reason = reason.ok_or_else(|| LoadError::new(Cause::NoCreationReason))?;
    let mut facts = definitions(src, &reason)?;
    facts.extend(vessel_offers(&src.catalogue)?);
    facts.extend(equipment_offers(&src.catalogue)?);
    // Among the definitions of the catalogue, after the classes, whose plans the starting genre
    // must name once.
    let presence = presence::convention(src, &reason, &facts)?;
    facts.extend(presence);
    facts.extend(routine::definition(src, &reason)?);
    facts.extend(routine::speech(src, &reason)?);
    facts.extend(radar::convention(src, &reason)?);
    facts.extend(market::ledger_reasons(src, &reason)?);
    facts.extend(market::goods(src, &reason)?);
    // After the ledger reasons, one of which opens the accounts.
    facts.extend(credit::units(src, &reason)?);
    // After the units, the ledger reasons and the properties the conventions name.
    facts.extend(conventions(src, &reason)?);
    // After the units, the ledger reasons and the properties the convention names.
    facts.extend(flight::conventions(src, &reason)?);
    facts.extend(flight::limits(src, &reason)?);
    facts.extend(distress::natures(src, &reason)?);
    facts.extend(rescue::responses(src, &reason)?);
    facts.extend(population::definitions(src, &reason)?);
    facts.extend(market::rules(src)?);
    // After the rules, which declare the types, and the organizations, which the rates name.
    facts.extend(delivery_terms(src)?);
    // After the rules, which declare types; before the facts the kept sorts cover.
    facts.extend(retention::definitions(src, &reason)?);
    facts.extend(creations(src, &reason, zero)?);
    facts.extend(relations(src)?);
    facts.extend(counters(src));
    facts.extend(freight_zones(src)?);
    facts.extend(delivery_contracts(src)?);
    facts.extend(market::lines(src)?);
    facts.extend(industrial_processes(src)?);
    facts.extend(population::residents(src)?);
    // After the market, which gives the goods and their units, and after every entity, so that
    // an identifier already taken is refused here.
    facts.extend(cargo::containers(src)?);
    // After the unit of the accounts and the places that hold them.
    facts.extend(credit::accounts(src)?);
    // After the unit of the tanks and the vessels that carry them.
    facts.extend(flight::tanks(src)?);
    // After the containers, the accounts and the tanks a service relies on.
    facts.extend(supply::services(src)?);
    facts.extend(rescue::services(src)?);
    Ok(facts)
}
