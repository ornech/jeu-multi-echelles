//! DE-T01 and DE-T10 (`specs/noyau/service-de-depannage.md`, section 3.1): the reference world
//! loads the rescue company, its vessel, its service and the responses, and rescue data that
//! breaks a rule of the model is refused.

use std::path::Path;

use kernel::{EntityId, FactPayload, GenesisError};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

const COMPANY: u64 = 78;
const VESSEL: u64 = 81;
/// Deimos station.
const BASE: u64 = 1;
const SERVICES: &str = "service_de_depannage";
const NATURES: &str = "nature_de_detresse";

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn service(s: &mut Sources) -> &mut Value {
    &mut s.world.get_mut(SERVICES).expect("the table").rows[0]
}

fn nature(s: &mut Sources) -> &mut Value {
    &mut s.catalogue.get_mut(NATURES).expect("the table").rows[0]
}

/// DE-T01: the company with an empty account, its full vessel moored at its base, the service
/// and the four responses.
#[test]
fn de_t01_the_reference_world_loads_the_rescue_service() {
    let kernel = load_sources("r1", &sources()).expect("the reference world loads");
    assert_eq!(kernel.credit_balance(EntityId(COMPANY)), Some(0));
    assert_eq!(kernel.moored_at(EntityId(VESSEL)), Some(EntityId(BASE)));
    assert_eq!(kernel.fuel_on_board(EntityId(VESSEL), 0), Ok(24_000));
    let mut responses = Vec::new();
    let mut services = Vec::new();
    for fact in kernel.fact_log().iter() {
        match fact.payload() {
            FactPayload::RescueResponseDefined {
                nature, response, ..
            } => responses.push((*nature, *response)),
            FactPayload::Declared(d) if d.fact.name == "rescue.service.declared" => {
                services.push(d.fields.clone());
            }
            _ => {}
        }
    }
    // A transfer for a dry tank, a tow for the other failures, nothing for a boarding.
    assert_eq!(responses, [(1, 1), (2, 2), (3, 2), (5, 2)]);
    let declared: Vec<(&str, i64)> = services
        .first()
        .expect("a service")
        .iter()
        .map(|(name, value)| (name.as_str(), *value))
        .collect();
    assert_eq!(
        declared,
        [
            ("acceleration", 9_810),
            ("base", 1),
            ("fuel_margin", 100),
            ("fuel_price", 10_000),
            ("vessel_id", 81),
        ]
    );
    assert_eq!(services.len(), 1);
}

fn refusal(s: &Sources) -> LoadError {
    load_sources("r1", s).expect_err("the data must be refused")
}

fn assert_refused_at(s: &Sources, cause: Cause, table: &str, column: &str) {
    let error = refusal(s);
    assert_eq!(error.cause, cause, "{column}: {error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with(&format!("{table}.json")), "{}", at.file);
    assert_eq!(at.line, Some(1), "{column}");
    assert_eq!(at.column.as_deref(), Some(column));
}

/// DE-T10: a service without status.
#[test]
fn de_t10_a_service_without_status_is_refused() {
    let mut s = sources();
    service(&mut s)
        .as_object_mut()
        .expect("a row")
        .remove("statut");
    assert_refused_at(&s, Cause::ValueWithoutStatusOrSource, SERVICES, "statut");
}

/// DE-T10: a negative value.
#[test]
fn de_t10_a_negative_value_is_refused() {
    for column in [
        "acceleration",
        "prix_du_carburant",
        "marge_de_carburant",
        "duree_du_plein",
    ] {
        let mut s = sources();
        service(&mut s)[column] = json!(-1);
        assert_refused_at(&s, Cause::SchemaViolation, SERVICES, column);
    }
}

/// DE-T10: an unknown vessel or base, and a reference to another table.
#[test]
fn de_t10_an_unknown_reference_is_refused() {
    for column in ["vaisseau", "base"] {
        let mut s = sources();
        service(&mut s)[column] = json!(9_999);
        assert_refused_at(&s, Cause::DanglingReference, SERVICES, column);
        let mut s = sources();
        service(&mut s)[column] = json!(COMPANY);
        assert_refused_at(&s, Cause::WrongTable, SERVICES, column);
    }
}

/// DE-T10: a response outside the three values, empty or unknown.
#[test]
fn de_t10_a_response_outside_the_three_values_is_refused() {
    for (response, cause) in [
        // The schema refuses an empty text, the loader an unknown one.
        ("", Cause::SchemaViolation),
        ("test_response", Cause::FactMalformed),
    ] {
        let mut s = sources();
        nature(&mut s)["reponse"] = json!(response);
        assert_refused_at(&s, cause, NATURES, "reponse");
    }
}

/// Section 3.9: a value the schema admits and the kernel refuses, with its code.
#[test]
fn de_t10_a_service_the_kernel_refuses_stops_the_launch() {
    let mut s = sources();
    service(&mut s)["acceleration"] = json!(0);
    let error = refusal(&s);
    let Cause::Genesis(refused @ GenesisError::Submission { .. }) = &error.cause else {
        panic!("{error:?}");
    };
    assert_eq!(refused.code(), Some("rescue_bad_value"));
}
