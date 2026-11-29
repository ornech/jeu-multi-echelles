//! CP-T01, CP-T02, CP-T05, CP-T06, CP-T07 and CP-T09
//! (`specs/noyau/classes-et-prereglages.md`, section 5.2): the reference world gives its three
//! vessels the values of their class, their systems and their modules; a vessel stays within
//! the slots and module places of its class; the containers of a vessel stay within the count
//! of its class; a new sort, system and property load without a code change; the same sheets
//! give the same bytes. The tests alter `Sources` in memory.

use std::path::Path;

use kernel::{EntityId, FactPayload, GenesisError};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

/// The three vessels of the reference world, and the systems and hold of `Aube`.
const AUBE: EntityId = EntityId(5);
const NAVETTE: EntityId = EntityId(44);
const ENTRAIDE: EntityId = EntityId(81);
const AUBE_PROPULSION: i64 = 9;
const AUBE_HOLD: i64 = 28;

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn rows<'a>(s: &'a mut Sources, table: &str) -> &'a mut Vec<Value> {
    let catalogue = s.schemas[table]["x-scope"] == "catalogue";
    let tables = if catalogue {
        &mut s.catalogue
    } else {
        &mut s.world
    };
    &mut tables.get_mut(table).expect("the table").rows
}

fn refused(s: &Sources) -> LoadError {
    load_sources("r1", s).expect_err("the data must be refused")
}

/// Asserts that the creation of the vessel is refused with `cause`.
fn assert_creation_refused(error: &LoadError, expected: kernel::CreationError) {
    match &error.cause {
        Cause::Genesis(GenesisError::Creation { cause, .. }) => assert_eq!(*cause, expected),
        other => panic!("{other:?}"),
    }
}

/// CP-T01: the class, system and module values of the three vessels.
#[test]
fn cp_t01_the_three_vessels_have_the_calibrated_values() {
    let kernel = load_sources("r1", &sources()).expect("the reference world loads");
    for vessel in [AUBE, NAVETTE, ENTRAIDE] {
        for (property, expected) in [
            ("mass", 60_000),
            ("thrust", 1_216_440),
            ("exhaust_velocity", 1_000_000),
            ("fuel_capacity", 24_000),
            ("container_slots", 4),
        ] {
            assert_eq!(
                kernel.vessel_property(vessel, property),
                Ok(expected),
                "vessel {} property {property}",
                vessel.0
            );
        }
    }
}

/// Adds `count` thrusters to the propulsion system of `Aube`.
fn add_thrusters(s: &mut Sources, count: i64) {
    let start = rows(s, "composant").len() as i64;
    for rank in 0..count {
        rows(s, "composant").push(json!({
            "id": 9_000 + start + rank, "etat": "operational",
            "installer_systeme": "thruster", "integrer_composant": AUBE_PROPULSION,
        }));
    }
}

/// CP-T02 (CP-I1): another onboard system changes the propulsion of the vessel, not its class.
#[test]
fn cp_t02_another_onboard_system_changes_the_propulsion_only() {
    let mut s = sources();
    rows(&mut s, "systeme_embarque").push(json!({
        "id": "test_thruster", "designation": "onboard_system.test_thruster",
        "etat_initial": "operational", "avoir_sorte": "thruster",
    }));
    for (property, value) in [
        ("mass", 1_000),
        ("thrust", 500_000),
        ("exhaust_velocity", 2_000_000),
    ] {
        rows(&mut s, "declarer_systeme").push(json!({
            "systeme_embarque": "test_thruster", "propriete": property, "valeur": value,
            "statut": "CHOIX FICTIF", "source": "aucune",
        }));
    }
    for row in rows(&mut s, "composant") {
        if row["integrer_composant"] == json!(AUBE_PROPULSION)
            && row["installer_systeme"] == json!("thruster")
        {
            row["installer_systeme"] = json!("test_thruster");
        }
    }
    let kernel = load_sources("r1", &s).expect("the altered world loads");
    assert_eq!(kernel.vessel_property(AUBE, "mass"), Ok(54_000));
    assert_eq!(kernel.vessel_property(AUBE, "thrust"), Ok(1_000_000));
    assert_eq!(
        kernel.vessel_property(AUBE, "exhaust_velocity"),
        Ok(2_000_000)
    );
    // The class side is untouched: its fuel capacity and its slots keep their values.
    assert_eq!(kernel.vessel_property(AUBE, "fuel_capacity"), Ok(24_000));
    assert_eq!(kernel.vessel_property(AUBE, "container_slots"), Ok(4));
}

/// CP-T05 (CP-I3, section 3.6): a vessel within its slots and places is admitted.
#[test]
fn cp_t05_a_vessel_within_its_slots_is_admitted() {
    let mut s = sources();
    add_thrusters(&mut s, 1);
    let kernel = load_sources("r1", &s).expect("the vessel is admitted");
    assert_eq!(kernel.vessel_property(AUBE, "thrust"), Ok(1_824_660));
}

/// CP-T05: a fifth thruster exceeds the four slots of the class.
#[test]
fn cp_t05_a_fifth_thruster_is_refused() {
    let mut s = sources();
    add_thrusters(&mut s, 3);
    assert_creation_refused(&refused(&s), kernel::CreationError::SlotsExceeded);
}

/// CP-T05: a fifth module exceeds the four module places of the class.
#[test]
fn cp_t05_a_fifth_module_is_refused() {
    let mut s = sources();
    for rank in 0..3 {
        rows(&mut s, "module_installe").push(json!({
            "id": 9_100 + rank, "etat": "operational",
            "installer_module": "infirmary", "equiper_vaisseau": 5,
        }));
    }
    assert_creation_refused(&refused(&s), kernel::CreationError::PlacesExceeded);
}

/// CP-T05: a component outside the category of its sort is refused.
#[test]
fn cp_t05_a_component_in_another_category_is_refused() {
    let mut s = sources();
    let component = rows(&mut s, "composant")
        .iter_mut()
        .find(|row| row["installer_systeme"] == json!("airlock_control"))
        .expect("the airlock control");
    component["integrer_composant"] = json!(AUBE_PROPULSION);
    assert_creation_refused(&refused(&s), kernel::CreationError::RecipeMismatch);
}

/// CP-T05: a component in another state than the initial state of its system is refused.
#[test]
fn cp_t05_a_component_in_another_state_is_refused() {
    let mut s = sources();
    rows(&mut s, "composant")[0]["etat"] = json!("broken");
    assert_eq!(refused(&s).cause, Cause::StateMismatch);
}

/// CP-T06 (CP-I4): for every number of declarations, the containers aboard stay within the
/// count its class admits, whatever the holds.
#[test]
fn cp_t06_the_containers_aboard_never_exceed_the_class_count() {
    for count in 0..=6i64 {
        let mut s = sources();
        rows(&mut s, "caisson").retain(|row| row["ranger"] != json!(AUBE_HOLD));
        for rank in 0..count {
            rows(&mut s, "caisson").push(json!({"id": 9_200 + rank, "ranger": AUBE_HOLD}));
        }
        match load_sources("r1", &s) {
            Ok(kernel) => {
                assert!(count <= 4, "{count} containers were admitted");
                let aboard = kernel.containers_in(EntityId(AUBE_HOLD as u64)).count();
                assert_eq!(aboard as i64, count);
            }
            Err(error) => {
                assert!(count > 4, "{count}: {error:?}");
                let Cause::Genesis(refusal) = &error.cause else {
                    panic!("{count}: {error:?}")
                };
                assert_eq!(refusal.code(), Some("cargo_hold_full"));
            }
        }
    }
}

/// CP-T07 (PR10): a new sort of onboard system, with a new property, loads without a code
/// change.
#[test]
fn cp_t07_a_new_sort_system_and_property_load() {
    let mut s = sources();
    rows(&mut s, "sorte").push(json!({
        "id": "radar", "designation": "sort.radar", "appartenir": "sensors_comms",
    }));
    rows(&mut s, "propriete").push(json!({
        "id": "range", "designation": "property.range", "unite": "unit.metre",
        "agregation": "maximum", "exigee": 0,
    }));
    rows(&mut s, "systeme_embarque").push(json!({
        "id": "radar", "designation": "onboard_system.radar",
        "etat_initial": "operational", "avoir_sorte": "radar",
    }));
    for (property, value) in [("mass", 500), ("range", 15_000)] {
        rows(&mut s, "declarer_systeme").push(json!({
            "systeme_embarque": "radar", "propriete": property, "valeur": value,
            "statut": "CHOIX FICTIF", "source": "aucune",
        }));
    }
    rows(&mut s, "offrir").push(json!({
        "classe_de_vaisseau": "light_freighter", "sorte": "radar", "emplacements": 1,
    }));
    rows(&mut s, "systeme").push(json!({
        "id": 9_101, "comprendre_systeme": 5, "concretiser_systeme": "sensors_comms",
    }));
    rows(&mut s, "composant").push(json!({
        "id": 9_100, "etat": "operational",
        "installer_systeme": "radar", "integrer_composant": 9_101,
    }));
    let kernel = load_sources("r1", &s).expect("the data loads without a code change");
    assert_eq!(kernel.vessel_property(AUBE, "range"), Ok(15_000));
    assert!(kernel.fact_log().iter().any(|fact| matches!(
        fact.payload(),
        FactPayload::VesselSystemDefined { onboard_system, .. } if onboard_system == "radar"
    )));
}

/// CP-T09 (CP-I5): two loads of the same sheets give the same bytes.
#[test]
fn cp_t09_two_loads_give_the_same_bytes() {
    let first = load_sources("r1", &sources()).expect("the first load");
    let second = load_sources("r1", &sources()).expect("the second load");
    assert_eq!(first.fact_log().len(), second.fact_log().len());
    assert_eq!(first.fact_log().head(), second.fact_log().head());
    for (one, other) in first.fact_log().iter().zip(second.fact_log().iter()) {
        assert_eq!(one.fact_type(), other.fact_type());
        assert_eq!(one.hash(), other.hash());
    }
}
