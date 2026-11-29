//! DS-T01 and DS-T02 (`specs/noyau/appels-de-detresse.md`, section 3.1): the reference world
//! defines the distress natures, and nature data that breaks a rule of the model is refused.

use std::path::Path;

use kernel::{FactPayload, GenesisError};
use serde_json::{Value, json};
use world::{Cause, Layout, LoadError, Sources, load_sources, read_sources};

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

fn natures(s: &mut Sources) -> &mut Vec<Value> {
    &mut s
        .catalogue
        .get_mut("nature_de_detresse")
        .expect("the table")
        .rows
}

/// DS-T01: the five natures, with their codes and transponder codes.
#[test]
fn ds_t01_the_reference_world_defines_the_distress_natures() {
    let kernel = load_sources("r1", &sources()).expect("the reference world loads");
    let defined: Vec<_> = kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::DistressNatureDefined {
                nature,
                code,
                transponder_code,
                ..
            } => Some((nature.as_str(), *code, *transponder_code)),
            _ => None,
        })
        .collect();
    assert_eq!(
        defined,
        [
            ("fuel_exhaustion", 1, 7_700),
            ("system_failure", 2, 7_700),
            ("hull_leak", 3, 7_700),
            ("boarding", 4, 7_500),
            ("radio_failure", 5, 7_600),
        ]
    );
    assert_eq!(kernel.distress_calls(), []);
}

fn assert_refused_at(s: &Sources, cause: Cause, line: usize, column: &str) {
    let error: LoadError = load_sources("r1", s).expect_err("the data must be refused");
    assert_eq!(error.cause, cause, "{error:?}");
    let at = error.location.expect("a location");
    assert!(at.file.ends_with("nature_de_detresse.json"), "{}", at.file);
    assert_eq!(at.line, Some(line));
    assert_eq!(at.column.as_deref(), Some(column));
}

/// DS-T02: a nature without status.
#[test]
fn ds_t02_a_nature_without_status_is_refused() {
    let mut s = sources();
    natures(&mut s)[1]
        .as_object_mut()
        .expect("a row")
        .remove("statut");
    assert_refused_at(&s, Cause::ValueWithoutStatusOrSource, 2, "statut");
}

/// DS-T02: a nature without transponder code.
#[test]
fn ds_t02_a_nature_without_transponder_code_is_refused() {
    let mut s = sources();
    natures(&mut s)[1]
        .as_object_mut()
        .expect("a row")
        .remove("code_de_transpondeur");
    assert_refused_at(&s, Cause::FactMalformed, 2, "code_de_transpondeur");
}

fn kernel_code(s: &Sources) -> Option<&'static str> {
    let error = load_sources("r1", s).expect_err("the data must be refused");
    let Cause::Genesis(refused @ GenesisError::Definition { .. }) = &error.cause else {
        panic!("{error:?}");
    };
    refused.code()
}

/// DS-T02: a code of zero and a code used twice, refused by the kernel with its code.
#[test]
fn ds_t02_a_nature_with_a_zero_or_repeated_code_is_refused() {
    for column in ["code", "code_de_transpondeur"] {
        let mut s = sources();
        natures(&mut s)[1][column] = json!(0);
        assert_eq!(kernel_code(&s), Some("distress_bad_definition"), "{column}");
    }
    let mut s = sources();
    natures(&mut s)[1]["code"] = json!(1);
    assert_eq!(kernel_code(&s), Some("distress_nature_exists"));
}
