//! The starting world gives rows of the tables of `schemas/tables/` (GE-T09), with the
//! establishments, vessels and crews of the decisions of departure
//! (`2026-12-03-lieux-et-classes-du-depart.md`).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;
use starting_world::{Rows, load};
use support::{classes, replace_once, sources};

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
    let places: Vec<&Value> = rows["lieu"]
        .iter()
        .filter(|p| p.get("etablissement").is_some())
        .collect();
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

fn by_id(rows: &[Value]) -> BTreeMap<i64, &Value> {
    rows.iter()
        .map(|r| (r["id"].as_i64().expect("an id"), r))
        .collect()
}

#[test]
fn every_id_is_unique_across_the_tables() {
    let mut seen = BTreeSet::new();
    for (table, rows) in rows() {
        for row in rows {
            if let Some(id) = row.get("id").and_then(Value::as_i64) {
                assert!(seen.insert(id), "{table}: {id}");
            }
        }
    }
}

#[test]
fn every_organization_has_a_seat_or_a_home_port() {
    let rows = rows();
    let places = by_id(&rows["lieu"]);
    for o in &rows["organisation"] {
        let seat = o.get("sieger").and_then(Value::as_i64);
        let port = o.get("attacher_au_port").and_then(Value::as_i64);
        let place = match (seat, port) {
            (Some(p), None) | (None, Some(p)) => p,
            _ => panic!("{o}"),
        };
        assert!(places[&place].get("etablissement").is_some(), "{o}");
        if o["type"] == "equipage_independant" {
            assert!(port.is_some(), "{o}");
        }
        if o["type"] == "etat" || o["type"] == "marine" {
            assert!(seat.is_some(), "{o}");
        }
    }
}

#[test]
fn the_vessels_crews_and_docks_are_those_of_the_decisions() {
    let rows = rows();
    let vessels = &rows["vaisseau"];
    assert_eq!(vessels.len(), 2391);
    assert_eq!(rows["equipage"].len(), 2391);
    assert_eq!(rows["plein_initial"].len(), 2391);
    assert_eq!(rows["personnage"].len(), 25000);
    let docked = vessels
        .iter()
        .filter(|v| v.get("amarrer").is_some())
        .count();
    assert_eq!(docked, 117);
    let places = by_id(&rows["lieu"]);
    let mut docks = BTreeSet::new();
    for v in vessels {
        if let Some(place) = v.get("amarrer").and_then(Value::as_i64) {
            let number = v["amarrer_numero_de_dock"].as_i64().expect("a dock");
            assert!(
                number >= 1 && number <= places[&place]["nombre_de_docks"].as_i64().expect("docks")
            );
            assert!(docks.insert((place, number)), "{v}");
        } else {
            assert_eq!(v["attendre_depuis_le_tick"], 0, "{v}");
            assert!(places[&v["attendre"].as_i64().expect("a place")]["nombre_de_docks"].is_i64());
        }
    }
    let registrations: BTreeSet<&str> = vessels
        .iter()
        .map(|v| v["identite_permanente"].as_str().expect("a registration"))
        .collect();
    assert_eq!(registrations.len(), vessels.len());
}

#[test]
fn every_crew_fits_its_class_and_its_organization() {
    let rows = rows();
    let classes: BTreeMap<String, _> = classes().into_iter().map(|c| (c.id.clone(), c)).collect();
    let vessels = by_id(&rows["vaisseau"]);
    let organizations = by_id(&rows["organisation"]);
    let crews = by_id(&rows["equipage"]);
    let mut aboard: BTreeMap<i64, i64> = BTreeMap::new();
    for p in &rows["personnage"] {
        *aboard
            .entry(p["appartenir_equipage"].as_i64().expect("a crew"))
            .or_insert(0) += 1;
        let crew = crews[&p["appartenir_equipage"].as_i64().expect("a crew")];
        let vessel = vessels[&crew["exploiter"].as_i64().expect("a vessel")];
        assert_eq!(p["se_trouver_personnage"], vessel["constituer_lieu"]);
    }
    for (crew, n) in &aboard {
        let vessel = vessels[&crews[crew]["exploiter"].as_i64().expect("a vessel")];
        let class = &classes[vessel["etre_de_classe"].as_str().expect("a class")];
        assert!(
            class.crew_min <= *n && *n <= class.crew_max,
            "{vessel}: {n}"
        );
        let owner = organizations[&vessel["posseder_par_organisation"]
            .as_i64()
            .expect("an owner")];
        assert_eq!(crews[crew]["preter_allegeance_equipage"], owner["id"]);
        if owner["type"] == "equipage_independant" {
            assert_eq!(*n, 6, "{owner}");
        }
    }
}

#[test]
fn the_heavy_classes_are_capped_and_kept_for_the_states() {
    let rows = rows();
    let organizations = by_id(&rows["organisation"]);
    let mut capped: BTreeMap<i64, i64> = BTreeMap::new();
    for v in &rows["vaisseau"] {
        let owner = organizations[&v["posseder_par_organisation"].as_i64().expect("an owner")];
        let class = v["etre_de_classe"].as_str().expect("a class");
        if class == "copernic" {
            assert_eq!(owner["type"], "marine", "{v}");
        }
        if class == "copernic" || class == "terechkova" {
            *capped
                .entry(owner["id"].as_i64().expect("an id"))
                .or_insert(0) += 1;
        }
    }
    assert!(capped.values().all(|n| *n <= 6), "{capped:?}");
}

#[test]
fn the_class_draw_follows_the_size_of_the_organization() {
    let rows = rows();
    let organizations = by_id(&rows["organisation"]);
    let count = |kind: &str, class: &str| {
        rows["vaisseau"]
            .iter()
            .filter(|v| {
                organizations[&v["posseder_par_organisation"].as_i64().expect("an owner")]["type"]
                    == kind
            })
            .filter(|v| v["etre_de_classe"] == class)
            .count()
    };
    assert!(count("compagnie_marchande", "polo") > 0);
    assert!(count("marine", "polo") == 0);
}

#[test]
fn a_vessel_class_unknown_to_the_catalogue_is_refused() {
    let mut data = sources();
    data.settlement = replace_once(
        &data.settlement,
        "classes = [\"hopper\"]",
        "classes = [\"zeppelin\"]",
    );
    assert_eq!(reason(&data), "genesis.unknown_class");
}

#[test]
fn more_occupied_docks_than_docks_is_refused() {
    let mut data = sources();
    data.places = replace_once(&data.places, "docks_occupes = 117", "docks_occupes = 341");
    assert_eq!(reason(&data), "genesis.dock_capacity_exceeded");
}

#[test]
fn a_neighbour_without_dock_is_refused() {
    let mut data = sources();
    data.places = replace_once(
        &data.places,
        "voisin = \"vesta-l1\"",
        "voisin = \"habitat-ceres\"",
    );
    assert_eq!(reason(&data), "genesis.unknown_neighbour");
}

#[test]
fn a_crew_total_that_the_classes_cannot_hold_is_refused() {
    let mut data = sources();
    data.places = replace_once(
        &data.places,
        "a_bord = { zone = \"vaisseaux\", habitants = 25000 }",
        "a_bord = { zone = \"vaisseaux\", habitants = 2000 }",
    );
    data.places = replace_once(&data.places, "total = 300000", "total = 277000");
    assert_eq!(reason(&data), "genesis.crew_total_mismatch");
}

#[test]
fn no_undockable_class_is_at_a_dock_and_every_tank_is_full() {
    let rows = rows();
    let classes: BTreeMap<String, _> = classes().into_iter().map(|c| (c.id.clone(), c)).collect();
    let tanks: BTreeMap<i64, i64> = rows["plein_initial"]
        .iter()
        .map(|p| {
            (
                p["vaisseau"].as_i64().expect("a vessel"),
                p["quantite"].as_i64().expect("a quantity"),
            )
        })
        .collect();
    for v in &rows["vaisseau"] {
        let class = &classes[v["etre_de_classe"].as_str().expect("a class")];
        assert!(class.dockable || v.get("amarrer").is_none(), "{v}");
        assert_eq!(v["appliquer_prereglage"], class.preset.as_str());
        assert_eq!(
            tanks[&v["id"].as_i64().expect("an id")],
            class.fuel_kg,
            "{v}"
        );
        assert!(class.fuel_kg > 0, "{v}");
    }
}

#[test]
fn too_few_dockable_vessels_for_the_occupied_docks_is_refused() {
    let mut data = sources();
    for class in &mut data.classes {
        class.dockable = class.id == "gagarine";
    }
    assert_eq!(reason(&data), "genesis.docked_count_mismatch");
}
