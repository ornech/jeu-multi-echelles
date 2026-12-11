//! CG-T01, CG-T11 and CG-T12 (`specs/noyau/cargaison.md`, sections 3.1 to 3.3): the reference
//! world gives its test freighter the calibrated properties and its empty containers, and data
//! that breaks a rule of the model is refused.

use std::path::Path;

use kernel::{EntityId, FactPayload, GenesisError, Kernel};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

/// The vessel `Aube` of the reference world, its hold and its propulsion system.
const AUBE: EntityId = EntityId(5);
const HOLD: u64 = 28;
const INFIRMARY: u64 = 29;
const PROPULSION: u64 = 9;

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn world() -> Kernel {
    load_sources("r1", &sources()).expect("the reference world loads")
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

/// The position of the first row of `table` whose columns have these values.
fn position(s: &mut Sources, table: &str, columns: &[(&str, &str)]) -> usize {
    rows(s, table)
        .iter()
        .position(|row| columns.iter().all(|(c, v)| row[*c] == *v))
        .expect("the row")
}

/// CG-T01: the six properties of the calibration, computed from the reference data.
#[test]
fn cg_t01_the_aube_has_the_calibrated_properties() {
    let kernel = world();
    let before = kernel.fact_log().len();
    for (property, expected) in [
        ("mass", 60_000),
        ("thrust", 1_216_440),
        ("exhaust_velocity", 1_000_000),
        ("fuel_capacity", 24_000),
        ("container_slots", 4),
        ("container_capacity", 10_000),
    ] {
        assert_eq!(
            kernel.vessel_property(AUBE, property),
            Ok(expected),
            "{property}"
        );
    }
    assert_eq!(kernel.fact_log().len(), before);
}

/// CG-T12.
#[test]
fn cg_t12_the_reference_world_holds_the_tank_and_four_empty_containers() {
    let kernel = world();
    let tanks = kernel
        .fact_log()
        .iter()
        .filter_map(|f| match f.payload() {
            FactPayload::VesselRegistrationCompleted {
                vessel, systems, ..
            } if *vessel == AUBE => Some(systems),
            _ => None,
        })
        .flatten()
        .filter(|system| system.system == EntityId(PROPULSION))
        .flat_map(|system| &system.components)
        .filter(|component| component.onboard_system == "fuel_tank")
        .count();
    assert_eq!(tanks, 1);
    let containers: Vec<EntityId> = kernel.containers_in(EntityId(HOLD)).collect();
    assert_eq!(containers, [38, 39, 40, 41].map(EntityId));
    for id in containers {
        let container = kernel.cargo_container(id).expect("declared");
        assert_eq!(container.content(), None);
    }
}

fn refusal(s: &Sources) -> LoadError {
    load_sources("r1", s).expect_err("the data must be refused")
}

/// A refusal names the sheet and the field (specs/noyau/fiches-de-catalogue.md, section 3.6).
fn assert_refused_at(s: &Sources, cause: Cause, sheet: &str, field: &str) {
    let error = refusal(s);
    assert_eq!(error.cause, cause, "{error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with(sheet), "{}", at.file);
    assert_eq!(at.line, None);
    assert_eq!(at.column.as_deref(), Some(field));
}

/// CG-T11: a value without status. A property carries none (view 12).
#[test]
fn cg_t11_a_value_without_status_is_refused() {
    let mut s = sources();
    rows(&mut s, "declarer_module")[0]
        .as_object_mut()
        .expect("a row")
        .remove("statut");
    let cause = Cause::ValueWithoutStatusOrSource;
    // The first value is that of `hold.json`, by ascending property: its container capacity.
    assert_refused_at(&s, cause, "modules/hold.json", "statut");
}

/// CG-T11: a decimal value.
#[test]
fn cg_t11_a_decimal_value_is_refused() {
    let mut s = sources();
    rows(&mut s, "declarer_module")[0]["valeur"] = json!(15_000.5);
    let sheet = "modules/hold.json";
    assert_refused_at(
        &s,
        Cause::SchemaViolation,
        sheet,
        "proprietes/container_capacity",
    );
}

/// CG-T11: a module that lacks a required property.
#[test]
fn cg_t11_a_module_without_a_required_property_is_refused() {
    let mut s = sources();
    let at = position(
        &mut s,
        "declarer_module",
        &[("module", "infirmary"), ("propriete", "mass")],
    );
    rows(&mut s, "declarer_module").remove(at);
    let cause = Cause::RequiredPropertyMissing;
    assert_eq!(cause.id(), "world.required_property_missing");
    assert_refused_at(&s, cause, "modules/infirmary.json", "id");
}

/// CG-T11: an unknown aggregation.
#[test]
fn cg_t11_an_unknown_aggregation_is_refused() {
    let mut s = sources();
    rows(&mut s, "propriete")[0]["agregation"] = json!("moyenne");
    assert_eq!(refusal(&s).cause, Cause::FactMalformed);
}

/// CG-T11: a container outside a hold, refused by the kernel with its code.
#[test]
fn cg_t11_a_container_outside_a_hold_is_refused() {
    let mut s = sources();
    // The infirmary of Aube is an installed module, but not a hold.
    rows(&mut s, "caisson")[0]["ranger"] = json!(INFIRMARY);
    let error = refusal(&s);
    let Cause::Genesis(refused @ GenesisError::Submission { .. }) = &error.cause else {
        panic!("{error:?}");
    };
    assert_eq!(refused.code(), Some("cargo_not_a_hold"));
}
