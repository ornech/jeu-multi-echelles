//! Builds the facts from validated data: definition facts (module properties and their values
//! after the equipment models, bodies last), ledger reasons, goods, population definitions, fact
//! types and rules, creation facts (body attachments after the places), market lines, residents,
//! then containers. Pure: no disk, no clock, no randomness; same data, same facts.

use std::collections::BTreeMap;

use kernel::{BOOTSTRAP_REASON, FactPayload};
use serde_json::{Value, json};

use crate::cargo;
use crate::credit;
use crate::distress;
use crate::error::{Cause, LoadError};
use crate::flight;
use crate::market;
use crate::population;
use crate::rescue;
use crate::retention;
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
    FactPayload::deserialize_typed(fact_type, 1, &payload)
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
    for r in each(c, "modele_d_equipement") {
        out.push(typed(
            "equipment.model.defined",
            json!({"equipment_model": r.text("id")?, "designation": r.text("designation")?,
                   "system_category": r.text("categorie_de_systeme")?,
                   "initial_state": r.text("etat_initial")?, "reason": reason}),
        )?);
    }
    out.extend(cargo::definitions(src, reason)?);
    for r in each(c, "type_de_vaisseau") {
        let vessel_type = r.text("id")?;
        let mut planned = Vec::new();
        for p in each(c, "systeme_prevu").filter(|p| same(p.row, "prevoir_systeme", &vessel_type)) {
            let id = p.text("id")?;
            let mut equipment = Vec::new();
            for e in each(c, "emporter").filter(|e| same(e.row, "systeme_prevu", &id)) {
                equipment.push(json!({"equipment_model": e.text("modele_d_equipement")?,
                                      "quantity": e.number("quantite")?}));
            }
            planned
                .push(json!({"category": p.text("categorie_de_systeme")?, "equipment": equipment}));
        }
        out.push(typed(
            "vessel.type.defined",
            json!({"vessel_type": vessel_type, "designation": r.text("designation")?,
                   "planned_systems": planned, "reason": reason}),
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
    // Central bodies first: an orbit names one already defined.
    let mut bodies: Vec<Row> = each(c, "corps").collect();
    bodies.sort_by_key(|r| (!r.row["orbiter"].is_null(), r.row["id"].as_str()));
    for r in bodies {
        let mut p = json!({"body": r.text("id")?, "designation": r.text("designation")?,
                           "reason": reason});
        for (field, column) in ORBIT_COLUMNS {
            if !r.row[column].is_null() {
                p[field] = r.row[column].clone();
            }
        }
        out.push(typed("space.body.defined", p)?);
    }
    Ok(out)
}

/// Field of the body fact, column of the body that gives it. The kernel refuses an orbit that
/// has some of them only.
const ORBIT_COLUMNS: [(&str, &str); 4] = [
    ("central_body", "orbiter"),
    ("orbit_radius_m", "rayon_d_orbite"),
    ("mean_motion_ndeg_per_day", "mouvement_moyen"),
    ("initial_phase_ndeg", "phase_initiale"),
];

/// Rows of a world table by ascending id.
pub(crate) fn by_id<'a>(w: &'a BTreeMap<String, Table>, name: &'a str) -> Vec<Row<'a>> {
    let mut v: Vec<Row> = each(w, name).collect();
    v.sort_by_key(|r| r.row["id"].as_u64());
    v
}

/// Creation facts: places, characters, vessels, logbooks, robots. A vessel
/// cites its place, so every place exists before the vessels.
fn creations(src: &Sources, reason: &str) -> Result<Vec<FactPayload>, LoadError> {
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
        out.push(typed("place.creation.completed", p)?);
    }
    // Body attachments, after every place exists.
    for r in by_id(w, "lieu") {
        if !r.row["se_rattacher"].is_null() {
            out.push(typed(
                "place.body.declared",
                json!({"place": r.id("id")?, "body": r.text("se_rattacher")?}),
            )?);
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
        let Some(moored_at) = r.row["amarrer"].as_u64() else {
            return Err(LoadError::at(
                Cause::NotMooredAtCreation,
                r.file,
                Some(r.line),
                Some("amarrer"),
            ));
        };
        let mut systems = Vec::new();
        for s in by_id(w, "systeme")
            .into_iter()
            .filter(|s| s.row["comprendre_systeme"].as_u64() == Some(vessel))
        {
            let system = s.id("id")?;
            let planned = s.text("concretiser_systeme")?;
            let category = each(c, "systeme_prevu")
                .find(|p| same(p.row, "id", &planned))
                .ok_or_else(|| s.bad("concretiser_systeme"))?
                .text("categorie_de_systeme")?;
            let mut components = Vec::new();
            for k in by_id(w, "composant")
                .into_iter()
                .filter(|k| k.row["integrer_composant"].as_u64() == Some(system))
            {
                components.push(json!({"component": k.id("id")?,
                                       "equipment_model": k.text("installer_modele")?,
                                       "state": k.text("etat")?}));
            }
            systems.push(json!({"system": system, "category": category, "components": components}));
        }
        out.push(typed(
            "vessel.registration.completed",
            json!({"vessel": vessel, "owner": owner, "vessel_type": r.text("etre_de_type")?,
                   "place": r.id("constituer_lieu")?, "moored_at": moored_at,
                   "permanent_identity": r.text("identite_permanente")?,
                   "name": r.text("nom")?, "flag": r.text("pavillon")?,
                   "systems": systems, "reason": reason}),
        )?);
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
    Ok(out)
}

/// The facts of the genesis, in the order the kernel expects
/// (specs/noyau/marche-au-lancement.md, section 3.2, and specs/noyau/cohortes.md,
/// section 3.3).
pub fn build_facts(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
    facts(src).map_err(|e| src.locate(e))
}

fn facts(src: &Sources) -> Result<Vec<FactPayload>, LoadError> {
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
    facts.extend(market::ledger_reasons(src, &reason)?);
    facts.extend(market::goods(src, &reason)?);
    // After the ledger reasons, one of which opens the accounts.
    facts.extend(credit::units(src, &reason)?);
    facts.extend(flight::limits(src, &reason)?);
    facts.extend(distress::natures(src, &reason)?);
    facts.extend(rescue::responses(src, &reason)?);
    facts.extend(population::definitions(src, &reason)?);
    facts.extend(market::rules(src)?);
    // After the rules, which declare types; before the facts the kept sorts cover.
    facts.extend(retention::definitions(src, &reason)?);
    facts.extend(creations(src, &reason)?);
    facts.extend(market::lines(src)?);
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
