//! The starting world gives rows of the tables of `schemas/tables/` (GE-T09), with the
//! establishments of the decisions of departure (`2026-12-03-lieux-et-classes-du-depart.md`).

mod support;

use std::fs;
use std::path::Path;

use serde_json::Value;
use starting_world::{Rows, load};
use support::{replace_once, sources};

fn rows() -> Rows {
    load(&sources(), 42).expect("the starting world loads")
}

fn reason(data: &starting_world::Sources) -> &'static str {
    match load(data, 42) {
        Err(error) => error.reason,
        Ok(_) => panic!("the starting world must be refused"),
    }
}

#[test]
fn every_row_follows_the_schema_of_its_table() {
    let schemas = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/tables");
    for (table, rows) in rows() {
        let path = schemas.join(format!("{table}.schema.json"));
        let schema: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("a table schema"))
                .expect("a JSON schema");
        let validator = jsonschema::validator_for(&schema).expect("a valid schema");
        for row in &rows {
            assert!(validator.is_valid(row), "{table}: {row}");
        }
    }
}

#[test]
fn the_establishments_and_their_docks_are_those_of_the_decisions() {
    let rows = rows();
    let places = &rows["lieu"];
    assert_eq!(places.len(), 50);
    let docks: i64 = places
        .iter()
        .filter_map(|p| p["nombre_de_docks"].as_i64())
        .sum();
    assert_eq!(docks, 340);
    assert!(places.iter().all(|p| p["nom"] != "En vaisseau"));
    let organizations = &rows["organisation"];
    assert_eq!(organizations.len(), 2351);
    let of_type = |kind: &str| organizations.iter().filter(|o| o["type"] == kind).count();
    assert_eq!((of_type("etat"), of_type("marine")), (8, 4));
}

#[test]
fn the_same_files_and_root_give_the_same_rows() {
    assert_eq!(load(&sources(), 7).ok(), load(&sources(), 7).ok());
}

#[test]
fn a_population_total_that_does_not_match_is_refused() {
    let mut data = sources();
    data.places = replace_once(&data.places, "habitants = 6250", "habitants = 6249");
    assert_eq!(reason(&data), "genesis.population_total_mismatch");
}

#[test]
fn an_establishment_of_an_unknown_state_is_refused() {
    let mut data = sources();
    data.places = replace_once(&data.places, "etat = \"hellas\"", "etat = \"atlantis\"");
    assert_eq!(reason(&data), "genesis.unknown_state");
}

#[test]
fn a_type_without_seat_is_refused() {
    let mut data = sources();
    data.settlement = replace_once(
        &data.settlement,
        "sieges = { vaisseaux = 1000 }",
        "sieges = { venus = 1000 }",
    );
    assert_eq!(reason(&data), "genesis.seat_missing");
}

#[test]
fn an_attitude_towards_itself_is_refused() {
    let mut data = sources();
    data.attitudes = replace_once(
        &data.attitudes,
        "de = \"tycho\"\nenvers = \"serenitatis\"",
        "de = \"tycho\"\nenvers = \"tycho\"",
    );
    assert_eq!(reason(&data), "genesis.attitude_towards_self");
}
