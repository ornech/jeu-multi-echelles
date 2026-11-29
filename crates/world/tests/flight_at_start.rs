//! FL-T01 and FL-T13 (`specs/noyau/vol-et-carburant.md`, section 3.1): the reference world
//! defines the flight limit and fills the tank of Aube, and starting tank data that breaks a
//! rule of the model is refused.

use std::path::Path;

use kernel::{EntityId, FactPayload, GenesisError, Kernel, VesselState};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

const B1: u64 = 1;
const AUBE: u64 = 5;
const TANK: i64 = 24_000;

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn world() -> Kernel {
    load_sources("r1", &sources()).expect("the reference world loads")
}

fn tanks(s: &mut Sources) -> &mut Vec<Value> {
    &mut s.world.get_mut("plein_initial").expect("the table").rows
}

/// FL-T01: one limit, and Aube moored at B1 with its tank full.
#[test]
fn fl_t01_the_reference_world_defines_the_limit_and_fills_its_vessels() {
    let kernel = world();
    let limits: Vec<i64> = kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::FlightLimitDefined {
                max_acceleration, ..
            } => Some(*max_acceleration),
            _ => None,
        })
        .collect();
    assert_eq!(limits, [9_810]);
    let filled: Vec<_> = kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == "vessel.tank.filled" => {
                Some((d.fields["vessel_id"], d.fields["quantity"]))
            }
            _ => None,
        })
        .collect();
    assert_eq!(filled, [(5, TANK), (44, TANK), (81, TANK)]);
    assert_eq!(kernel.fuel_on_board(EntityId(AUBE), 0), Ok(TANK));
    let moored = VesselState::Moored {
        station: EntityId(B1),
    };
    assert_eq!(kernel.vessel_state(EntityId(AUBE)), Ok(moored));
}

fn refusal(s: &Sources) -> LoadError {
    load_sources("r1", s).expect_err("the data must be refused")
}

fn assert_refused_at(s: &Sources, cause: Cause, line: usize, column: &str) {
    let error = refusal(s);
    assert_eq!(error.cause, cause, "{error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with("plein_initial.json"), "{}", at.file);
    assert_eq!(at.line, Some(line));
    assert_eq!(at.column.as_deref(), Some(column));
}

fn kernel_code(s: &Sources) -> Option<&'static str> {
    let error = refusal(s);
    let Cause::Genesis(refused @ GenesisError::Submission { .. }) = &error.cause else {
        panic!("{error:?}");
    };
    refused.code()
}

/// FL-T13: a filling without status.
#[test]
fn fl_t13_a_filling_without_status_is_refused() {
    let mut s = sources();
    tanks(&mut s)[0]
        .as_object_mut()
        .expect("a row")
        .remove("statut");
    assert_refused_at(&s, Cause::ValueWithoutStatusOrSource, 1, "statut");
}

/// FL-T13: a negative or decimal quantity.
#[test]
fn fl_t13_a_negative_or_decimal_quantity_is_refused() {
    for quantity in [json!(-1), json!(10.5)] {
        let mut s = sources();
        tanks(&mut s)[0]["quantite"] = quantity;
        assert_refused_at(&s, Cause::SchemaViolation, 1, "quantite");
    }
}

/// FL-T13: an unknown vessel, and an entity that is no vessel.
#[test]
fn fl_t13_an_unknown_vessel_is_refused() {
    let mut s = sources();
    tanks(&mut s)[0]["vaisseau"] = json!(9_999);
    assert_refused_at(&s, Cause::DanglingReference, 1, "vaisseau");
    let mut s = sources();
    tanks(&mut s)[0]["vaisseau"] = json!(B1);
    assert_refused_at(&s, Cause::WrongTable, 1, "vaisseau");
}

/// Section 3.1: a tank is filled with fuel; another unit of the registry is refused.
#[test]
fn fl_t13_a_filling_in_another_unit_is_refused() {
    let mut s = sources();
    tanks(&mut s)[0]["unite"] = json!("credit");
    assert_refused_at(&s, Cause::FactMalformed, 1, "unite");
}

/// FL-T13: above the capacity of the tank, refused by the kernel with its code.
#[test]
fn fl_t13_a_quantity_above_the_capacity_is_refused() {
    let mut s = sources();
    tanks(&mut s)[0]["quantite"] = json!(TANK + 1);
    assert_eq!(kernel_code(&s), Some("flight_bad_quantity"));
}

/// FL-T13: two fillings of one vessel, refused by the kernel with its code.
#[test]
fn fl_t13_two_fillings_of_one_vessel_are_refused() {
    let mut s = sources();
    let again = tanks(&mut s)[0].clone();
    tanks(&mut s).push(again);
    assert_eq!(kernel_code(&s), Some("flight_tank_exists"));
}
