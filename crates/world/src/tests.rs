//! Tests of the loader: W1-W11 of `specs/noyau/monde-de-reference.md` and the
//! loader-related C7, C9, C10 of `specs/noyau/catalogue-du-monde.md`. The data
//! tests alter `Sources` in memory: no temporary file.

use std::path::Path;

use kernel::{Claim, ClaimParams, ClaimValue, EntityId, FactPayload, Intent, IntentBody, Kernel};
use serde_json::{Value, json};

use crate::{Cause, Layout, LoadError, Sources, build_facts, load, load_sources, read_sources};

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn sources() -> Sources {
    read_sources(&Layout::under(root())).expect("the reference data is readable")
}

fn world_row<'a>(s: &'a mut Sources, table: &str, id: u64) -> &'a mut Value {
    s.world
        .get_mut(table)
        .unwrap()
        .rows
        .iter_mut()
        .find(|r| r["id"].as_u64() == Some(id))
        .unwrap()
}

fn catalogue_row<'a>(s: &'a mut Sources, table: &str, id: &str) -> &'a mut Value {
    s.catalogue
        .get_mut(table)
        .unwrap()
        .rows
        .iter_mut()
        .find(|r| r["id"].as_str() == Some(id))
        .unwrap()
}

fn refused(s: &Sources) -> LoadError {
    match load_sources("r1", s) {
        Err(e) => e,
        Ok(_) => panic!("the data must be refused"),
    }
}

fn assert_at(e: &LoadError, cause: Cause, file_end: &str, line: usize, column: &str) {
    assert_eq!(e.cause, cause);
    let l = e.location.as_ref().expect("a location");
    assert!(l.file.ends_with(file_end), "file {} vs {file_end}", l.file);
    assert_eq!(l.line, Some(line));
    assert_eq!(l.column.as_deref(), Some(column));
}

fn kinds(facts: &[FactPayload]) -> Vec<&'static str> {
    facts.iter().map(FactPayload::fact_type).collect()
}

fn creation_types(facts: &[FactPayload]) -> Vec<&'static str> {
    kinds(facts)
        .into_iter()
        .filter(|k| k.ends_with(".creation.completed") || k.ends_with(".registration.completed"))
        .collect()
}

// W1: the reference world loads, 7 creation facts in order, state rebuilt.
#[test]
fn w1_the_reference_world_loads_in_order() {
    let facts = build_facts(&sources()).unwrap();
    assert_eq!(
        creation_types(&facts),
        [
            "place.creation.completed",
            "place.creation.completed",
            "character.creation.completed",
            "character.creation.completed",
            "vessel.registration.completed",
            "logbook.creation.completed",
            "robot.creation.completed",
        ]
    );
    let defs: Vec<_> = kinds(&facts)
        .into_iter()
        .take_while(|k| k.ends_with(".defined"))
        .collect();
    assert_eq!(defs[0], "world.creation_reason.defined");
    let k = load("r1", &Layout::under(root())).unwrap();
    let (b1, aube_place, alma, gabriel) = (EntityId(1), EntityId(2), EntityId(3), EntityId(4));
    assert_eq!(k.location_of(alma), Some(aube_place));
    assert_eq!(k.location_of(gabriel), Some(b1));
    assert_eq!(k.moored_at(EntityId(5)), Some(b1));
    assert_eq!(k.logbook_of_vessel(EntityId(5)), Some(EntityId(6)));
    assert_eq!(k.serving_robot(EntityId(5)), Some(EntityId(7)));
}

// W2 / C7: same files, same facts, same log.
#[test]
fn w2_c7_loading_twice_gives_the_same_facts_and_log() {
    let a = build_facts(&sources()).unwrap();
    let b = build_facts(&sources()).unwrap();
    assert_eq!(a, b);
    let k1 = load("r1", &Layout::under(root())).unwrap();
    let k2 = load("r1", &Layout::under(root())).unwrap();
    let ids = |k: &Kernel| {
        k.fact_log()
            .iter()
            .map(|f| (f.id().to_string(), f.tick()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&k1), ids(&k2));
}

// W3: a broken foreign key.
#[test]
fn w3_a_broken_foreign_key_is_refused_with_its_location() {
    let mut s = sources();
    world_row(&mut s, "personnage", 3)["se_trouver_personnage"] = json!(99);
    let e = refused(&s);
    assert_at(
        &e,
        Cause::DanglingReference,
        "personnage.json",
        1,
        "se_trouver_personnage",
    );
}

// W4: a mandatory link removed.
#[test]
fn w4_a_missing_mandatory_link_is_refused() {
    let mut s = sources();
    world_row(&mut s, "journal", 6)
        .as_object_mut()
        .unwrap()
        .remove("placer_original");
    let e = refused(&s);
    assert_at(
        &e,
        Cause::MissingMandatoryLink,
        "journal.json",
        1,
        "placer_original",
    );
}

// W5: a vessel citing a place that does not exist.
#[test]
fn w5_a_vessel_citing_a_missing_place_is_refused() {
    let mut s = sources();
    world_row(&mut s, "vaisseau", 5)["constituer_lieu"] = json!(77);
    let e = refused(&s);
    assert_at(
        &e,
        Cause::DanglingReference,
        "vaisseau.json",
        1,
        "constituer_lieu",
    );
}

// W6: a place enclosed by a place created after it (ascending ids).
#[test]
fn w6_a_reference_to_a_higher_rank_is_refused() {
    let mut s = sources();
    world_row(&mut s, "lieu", 1)["contenir_lieu"] = json!(2);
    let e = refused(&s);
    assert_at(&e, Cause::HigherRank, "lieu.json", 1, "contenir_lieu");
}

// W7: a reference to a row of another table.
#[test]
fn w7_a_reference_to_the_wrong_table_is_refused() {
    let mut s = sources();
    world_row(&mut s, "personnage", 3)["se_trouver_personnage"] = json!(4);
    let e = refused(&s);
    assert_at(
        &e,
        Cause::WrongTable,
        "personnage.json",
        1,
        "se_trouver_personnage",
    );
}

// W8: an unknown column and a schema violation.
#[test]
fn w8_unknown_column_and_schema_violation_are_refused() {
    let mut s = sources();
    world_row(&mut s, "lieu", 1)["inconnue"] = json!(1);
    assert_at(
        &refused(&s),
        Cause::UnknownColumn,
        "lieu.json",
        1,
        "inconnue",
    );
    let mut s = sources();
    world_row(&mut s, "personnage", 3)["nom"] = json!(12);
    assert_at(
        &refused(&s),
        Cause::SchemaViolation,
        "personnage.json",
        1,
        "nom",
    );
}

// W9: a duplicate identifier across world tables.
#[test]
fn w9_a_duplicate_identifier_is_refused() {
    let mut s = sources();
    world_row(&mut s, "personnage", 4)["id"] = json!(3);
    let e = refused(&s);
    assert_eq!(e.cause, Cause::DuplicateIdentifier);
}

// W10: the kernel does not depend on the loader.
#[test]
fn w10_the_kernel_does_not_depend_on_world() {
    let toml = std::fs::read_to_string(root().join("crates/kernel/Cargo.toml")).unwrap();
    let declared = toml
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .any(|l| l.trim_start().starts_with("world"));
    assert!(!declared, "the kernel must not depend on world");
}

// W11: the table schemas are those generated from the MLD.
#[test]
fn w11_every_data_file_has_its_schema() {
    let s = sources();
    for name in s.catalogue.keys().chain(s.world.keys()) {
        assert!(s.schemas.contains_key(name), "no schema for {name}");
    }
}

// C9: a robot without installed version.
#[test]
fn c9_a_robot_without_version_is_refused() {
    let mut s = sources();
    world_row(&mut s, "robot", 7)
        .as_object_mut()
        .unwrap()
        .remove("installer_version");
    let e = refused(&s);
    assert_at(
        &e,
        Cause::MissingMandatoryLink,
        "robot.json",
        1,
        "installer_version",
    );
}

// C10: an equipment model whose category differs from the planned system's.
#[test]
fn c10_a_model_of_another_category_is_refused() {
    let mut s = sources();
    let planned = s.catalogue["emporter"].rows[0]["modele_d_equipement"]
        .as_str()
        .unwrap()
        .to_string();
    let model = catalogue_row(&mut s, "modele_d_equipement", &planned);
    let current = model["categorie_de_systeme"].as_str().unwrap().to_string();
    model["categorie_de_systeme"] = json!(format!("{current}_other"));
    let e = refused(&s);
    assert_eq!(e.cause, Cause::CategoryMismatch);
}

// A vessel both moored and in flight, or owned twice, is refused (MCD-7/8).
#[test]
fn a_vessel_without_exactly_one_owner_is_refused() {
    let mut s = sources();
    world_row(&mut s, "vaisseau", 5)["posseder_par_personnage"] = Value::Null;
    let e = refused(&s);
    assert!(matches!(
        e.cause,
        Cause::OwnerNotExactlyOne | Cause::MissingMandatoryLink
    ));
}

// End to end: Alma is in Aube, R1 serves her logbook, her intent is accepted.
#[test]
fn end_to_end_alma_adds_a_logbook_entry() {
    let mut k = load("r1", &Layout::under(root())).unwrap();
    let (alma, aube, logbook, robot) = (EntityId(3), EntityId(5), EntityId(6), EntityId(7));
    assert_eq!(k.location_of(alma), Some(EntityId(2)));
    assert_eq!(k.serving_robot(aube), Some(robot));
    assert_eq!(k.logbook_of_vessel(aube), Some(logbook));
    let params: ClaimParams = [
        ("vessel", ClaimValue::Entity(aube)),
        ("base", ClaimValue::Text("B1".to_string())),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_string(), v))
    .collect();
    let intent = Intent {
        intent_id: "i-1".to_string(),
        character: alma,
        session_character: alma,
        body: IntentBody::LogbookEntryAdd {
            logbook,
            category: "navigation".to_string(),
            claim: Claim {
                claim_type: "vessel.departure.occurred".to_string(),
                params,
            },
        },
    };
    assert!(k.submit_intent(10, &intent).is_ok());
    assert_eq!(k.logbook_entries(logbook).count(), 1);
}
