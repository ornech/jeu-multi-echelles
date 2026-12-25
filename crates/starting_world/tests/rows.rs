//! The starting world gives rows of the tables of `schemas/tables/` (GE-T09), with the
//! establishments, vessels and crews of the decisions of departure
//! (`2026-12-03-lieux-et-classes-du-depart.md`). The expected values are read from the data
//! files and the catalogue, never written here: a class, a preset or a total can change in the
//! files without changing these tests.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;
use starting_world::{Rows, load};
use support::{catalogue, convention, data, replace_once, sources};

fn rows() -> Rows {
    load(&sources(), 42).expect("the starting world loads")
}

fn reason(data: &starting_world::Sources) -> &'static str {
    match load(data, 42) {
        Err(error) => error.reason,
        Ok(_) => panic!("the starting world must be refused"),
    }
}

fn by_id(rows: &[Value]) -> BTreeMap<i64, &Value> {
    rows.iter()
        .map(|r| (r["id"].as_i64().expect("an id"), r))
        .collect()
}

/// The organization a vessel answers to: its owner, or the one its crew serves when the vessel
/// belongs to a played character.
fn owning_organization(vessel: &Value, crews: &BTreeMap<i64, &Value>) -> i64 {
    vessel["posseder_par_organisation"]
        .as_i64()
        .unwrap_or_else(|| {
            assert!(vessel["posseder_par_personnage"].is_i64(), "{vessel}");
            crews
                .values()
                .find(|crew| crew["exploiter"] == vessel["id"])
                .and_then(|crew| crew["preter_allegeance_equipage"].as_i64())
                .expect("the crew of a character's vessel serves an organization")
        })
}

fn int(t: &toml::Table, key: &str) -> i64 {
    t[key].as_integer().expect("an integer")
}

fn text<'a>(t: &'a toml::Table, key: &str) -> &'a str {
    t[key].as_str().expect("a string")
}

fn table<'a>(t: &'a toml::Table, key: &str) -> &'a toml::Table {
    t[key].as_table().expect("a table")
}

fn list(t: &toml::Table, key: &str) -> Vec<String> {
    t.get(key)
        .and_then(toml::Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|i| i.as_str().expect("a string").to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn tables<'a>(t: &'a toml::Table, key: &str) -> Vec<&'a toml::Table> {
    t[key]
        .as_array()
        .expect("an array of tables")
        .iter()
        .map(|i| i.as_table().expect("a table"))
        .collect()
}

/// `text` with the value of its first `key = <integer>` replaced by `value`.
fn set_number(text: &str, key: &str, value: i64) -> String {
    let start = text.find(&format!("{key} = ")).expect("the key") + key.len() + 3;
    let end = start
        + text[start..]
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(text.len() - start);
    format!("{}{value}{}", &text[..start], &text[end..])
}

/// What the catalogue says of each class and preset: the class files, the class and share of
/// each preset, and what the tanks of each preset hold.
struct Expected {
    classes: BTreeMap<String, Value>,
    full_tank: BTreeMap<String, i64>,
    preset: BTreeMap<String, String>,
    share: BTreeMap<String, i64>,
}

fn expected() -> Expected {
    let capacity = convention("capacite_du_reservoir");
    let equipment: BTreeMap<String, Value> = catalogue("equipements")
        .into_iter()
        .map(|e| (e["id"].as_str().expect("an id").to_string(), e))
        .collect();
    let mut full_tank = BTreeMap::new();
    let mut preset = BTreeMap::new();
    let mut share = BTreeMap::new();
    for p in catalogue("prereglages") {
        let class = p["classe"].as_str().expect("a class").to_string();
        let id = p["id"].as_str().expect("an id").to_string();
        let full: i64 = p["systemes"]
            .as_array()
            .expect("systems")
            .iter()
            .map(|s| {
                equipment[s["systeme"].as_str().expect("a system")]["proprietes"][capacity.as_str()]
                    .as_i64()
                    .unwrap_or(0)
                    * s["quantite"].as_i64().expect("a quantity")
            })
            .sum();
        full_tank.insert(id.clone(), full);
        share.insert(
            id.clone(),
            p.get("part").map_or(1, |n| n.as_i64().expect("a share")),
        );
        preset.insert(id, class);
    }
    Expected {
        classes: catalogue("vaisseaux")
            .into_iter()
            .map(|c| (c["id"].as_str().expect("an id").to_string(), c))
            .collect(),
        full_tank,
        preset,
        share,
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
fn the_establishments_and_organizations_are_those_of_the_files() {
    let rows = rows();
    let places_file = data("lieux.toml");
    let establishments = tables(&places_file, "etablissement");
    let places: Vec<&Value> = rows["lieu"]
        .iter()
        .filter(|p| p.get("etablissement").is_some())
        .collect();
    assert_eq!(places.len(), establishments.len());
    let docks: i64 = places
        .iter()
        .filter_map(|p| p["nombre_de_docks"].as_i64())
        .sum();
    let expected_docks: i64 = establishments
        .iter()
        .filter_map(|e| e.get("docks").and_then(toml::Value::as_integer))
        .sum();
    assert_eq!(docks, expected_docks);
    let states_file = data("etats.toml");
    let states = tables(&states_file, "etat");
    let organizations = &rows["organisation"];
    assert_eq!(
        i64::try_from(organizations.len()).expect("a count"),
        int(&data("peuplement.toml"), "total_organisations")
    );
    let of_type = |kind: &str| organizations.iter().filter(|o| o["type"] == kind).count();
    assert_eq!(of_type(text(&states_file, "type_etat")), states.len());
    assert_eq!(
        of_type(text(&states_file, "type_marine")),
        states.iter().filter(|s| s.contains_key("marine")).count()
    );
}

#[test]
fn every_starting_place_has_its_effective_controller() {
    let rows = rows();
    let places = by_id(&rows["lieu"]);
    let organizations: BTreeMap<i64, &str> = rows["organisation"]
        .iter()
        .map(|row| (row["id"].as_i64().unwrap(), row["nom"].as_str().unwrap()))
        .collect();
    let names: BTreeSet<&str> = organizations.values().copied().collect();

    // Nobody controls the places that only stand for a body to orbit.
    let orbits = i64::try_from(starting_world::ORBIT_ID_BASE).expect("an identifier");
    assert!(places.keys().any(|id| *id >= orbits));
    for (id, place) in &places {
        if *id >= orbits {
            assert!(place["organisation_au_pouvoir"].is_null(), "place {id}");
            continue;
        }
        let controller = place["organisation_au_pouvoir"]
            .as_str()
            .unwrap_or_else(|| panic!("place {id} has no controller"));
        assert!(
            names.contains(controller),
            "place {id}: unknown controller {controller}"
        );
        if let Some(parent) = place["contenir_lieu"].as_i64() {
            assert_eq!(
                controller,
                places[&parent]["organisation_au_pouvoir"].as_str().unwrap()
            );
        }
    }

    let crews = by_id(&rows["equipage"]);
    let mut docked_under_another_authority = 0;
    for vessel in &rows["vaisseau"] {
        let interior = vessel["constituer_lieu"].as_i64().unwrap();
        let owner = owning_organization(vessel, &crews);
        assert_eq!(
            places[&interior]["organisation_au_pouvoir"]
                .as_str()
                .unwrap(),
            organizations[&owner],
            "vessel interior {interior} must follow its owner even at a foreign port"
        );
        if let Some(port) = vessel["amarrer"].as_i64()
            && places[&port]["organisation_au_pouvoir"].as_str() != Some(organizations[&owner])
        {
            docked_under_another_authority += 1;
        }
    }
    assert!(docked_under_another_authority > 0);
}

#[test]
fn the_same_files_and_root_give_the_same_rows() {
    assert_eq!(load(&sources(), 7).ok(), load(&sources(), 7).ok());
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
    let states_file = data("etats.toml");
    let public = [
        text(&states_file, "type_etat"),
        text(&states_file, "type_marine"),
    ];
    for o in &rows["organisation"] {
        let seat = o.get("sieger").and_then(Value::as_i64);
        let port = o.get("attacher_au_port").and_then(Value::as_i64);
        let place = match (seat, port) {
            (Some(p), None) | (None, Some(p)) => p,
            _ => panic!("{o}"),
        };
        assert!(places[&place].get("etablissement").is_some(), "{o}");
        if public.iter().any(|kind| o["type"] == *kind) {
            assert!(seat.is_some(), "{o}");
        }
    }
}

#[test]
fn the_vessels_crews_and_docks_are_those_of_the_files() {
    let rows = rows();
    let settlement = data("peuplement.toml");
    let states_file = data("etats.toml");
    let places_file = data("lieux.toml");
    let expected_vessels: i64 = tables(&settlement, "type")
        .iter()
        .map(|t| int(t, "vaisseaux_total"))
        .chain(
            tables(&states_file, "etat")
                .iter()
                .filter_map(|s| s.get("marine_vaisseaux").and_then(toml::Value::as_integer)),
        )
        .sum();
    let count = |name: &str| i64::try_from(rows[name].len()).expect("a count");
    assert_eq!(count("vaisseau"), expected_vessels);
    assert_eq!(count("equipage"), expected_vessels);
    assert_eq!(count("plein_initial"), expected_vessels);
    assert_eq!(
        count("personnage"),
        int(table(&places_file, "a_bord"), "habitants")
    );
    let vessels = &rows["vaisseau"];
    let docked = vessels
        .iter()
        .filter(|v| v.get("amarrer").is_some())
        .count();
    assert_eq!(
        i64::try_from(docked).expect("a count"),
        int(&places_file, "docks_occupes")
    );
    let places = by_id(&rows["lieu"]);
    let mut docks = BTreeSet::new();
    for v in vessels {
        if let Some(place) = v.get("amarrer").and_then(Value::as_i64) {
            let number = v["amarrer_numero_de_dock"].as_i64().expect("a dock");
            let available = places[&place]["nombre_de_docks"].as_i64().expect("docks");
            assert!((1..=available).contains(&number), "{v}");
            assert!(docks.insert((place, number)), "{v}");
        } else {
            assert_eq!(v["attendre_depuis_le_tick"], 0, "{v}");
            let place = v["attendre"].as_i64().expect("a place");
            assert!(places[&place]["nombre_de_docks"].is_i64(), "{v}");
        }
    }
    let registrations: BTreeSet<&str> = vessels
        .iter()
        .map(|v| v["identite_permanente"].as_str().expect("a registration"))
        .collect();
    assert_eq!(registrations.len(), vessels.len());
}

#[test]
fn the_game_account_keeps_its_vessel_and_moves_it_to_a_dock() {
    let rows = rows();
    let character = rows["personnage"]
        .iter()
        .find(|row| row.get("controler").and_then(Value::as_str) == Some("compte-test"))
        .expect("the game account character");
    let crew = rows["equipage"]
        .iter()
        .find(|row| row["id"] == character["appartenir_equipage"])
        .expect("the character crew");
    let vessel = rows["vaisseau"]
        .iter()
        .find(|row| row["id"] == crew["exploiter"])
        .expect("the crew vessel");
    assert_eq!(vessel["identite_permanente"], "PI0014-01");
    assert_eq!(vessel["etre_de_classe"], "slocum");
    assert_eq!(vessel["amarrer"], 1);
    assert!(vessel.get("amarrer_numero_de_dock").is_some());
    assert!(vessel.get("attendre").is_none());
}

#[test]
fn every_vessel_has_a_class_its_organization_may_own() {
    let rows = rows();
    let crews = by_id(&rows["equipage"]);
    let organizations = by_id(&rows["organisation"]);
    let settlement = data("peuplement.toml");
    let states_file = data("etats.toml");
    let mut allowed: BTreeMap<String, Vec<String>> = tables(&settlement, "type")
        .iter()
        .map(|t| (text(t, "id").to_string(), list(t, "classes")))
        .collect();
    allowed.insert(
        text(&states_file, "type_marine").to_string(),
        list(&states_file, "marine_classes"),
    );
    for v in &rows["vaisseau"] {
        let owner = organizations[&owning_organization(v, &crews)];
        let kind = owner["type"].as_str().expect("a type");
        let class = v["etre_de_classe"].as_str().expect("a class").to_string();
        assert!(allowed[kind].contains(&class), "{v}");
    }
}

#[test]
fn every_crew_fits_its_class_and_its_organization() {
    let rows = rows();
    let expected = expected();
    let settlement = data("peuplement.toml");
    let modes = table(&settlement, "affectation_lieux");
    let whole_aboard: BTreeMap<&str, i64> = tables(&settlement, "type")
        .iter()
        .filter(|t| {
            modes.get(text(t, "id")).and_then(toml::Value::as_str) == Some("vaisseau_de_l_equipage")
        })
        .map(|t| (text(t, "id"), int(t, "membres")))
        .collect();
    let member_settings = table(&settlement, "vaisseaux");
    let vessels = by_id(&rows["vaisseau"]);
    let organizations = by_id(&rows["organisation"]);
    let crews = by_id(&rows["equipage"]);
    let mut aboard: BTreeMap<i64, i64> = BTreeMap::new();
    for p in &rows["personnage"] {
        let crew = p["appartenir_equipage"].as_i64().expect("a crew");
        *aboard.entry(crew).or_insert(0) += 1;
        let vessel = vessels[&crews[&crew]["exploiter"].as_i64().expect("a vessel")];
        assert_eq!(p["se_trouver_personnage"], vessel["constituer_lieu"]);
        assert_eq!(p["statut"], text(member_settings, "statut_des_membres"));
        assert_eq!(p["etat"], text(member_settings, "etat_des_membres"));
    }
    for (crew, n) in &aboard {
        let vessel = vessels[&crews[crew]["exploiter"].as_i64().expect("a vessel")];
        let class = &expected.classes[vessel["etre_de_classe"].as_str().expect("a class")];
        let range = &class["informations"]["equipage"];
        let min = range["minimum"].as_i64().expect("a minimum");
        let max = range["maximum"].as_i64().expect("a maximum");
        assert!(min <= *n && *n <= max, "{vessel}: {n}");
        let owner = organizations[&owning_organization(vessel, &crews)];
        assert_eq!(crews[crew]["preter_allegeance_equipage"], owner["id"]);
        if let Some(whole) = whole_aboard.get(owner["type"].as_str().expect("a type")) {
            assert_eq!(n, whole, "{owner}");
        }
    }
}

#[test]
fn the_capped_classes_are_capped_and_the_reserved_ones_kept_for_the_states() {
    let rows = rows();
    let crews = by_id(&rows["equipage"]);
    let organizations = by_id(&rows["organisation"]);
    let states_file = data("etats.toml");
    let cap = table(&states_file, "plafond");
    let capped_classes = list(cap, "classes");
    let most = int(cap, "vaisseaux");
    let reserved = list(&states_file, "reservees_aux_etats");
    let public = [
        text(&states_file, "type_etat"),
        text(&states_file, "type_marine"),
    ];
    let mut capped: BTreeMap<i64, i64> = BTreeMap::new();
    for v in &rows["vaisseau"] {
        let owner = organizations[&owning_organization(v, &crews)];
        let class = v["etre_de_classe"].as_str().expect("a class").to_string();
        if reserved.contains(&class) {
            assert!(public.iter().any(|kind| owner["type"] == *kind), "{v}");
        }
        if capped_classes.contains(&class) {
            *capped
                .entry(owner["id"].as_i64().expect("an id"))
                .or_insert(0) += 1;
        }
    }
    assert!(capped.values().all(|n| *n <= most), "{capped:?}");
}

#[test]
fn every_vessel_has_the_preset_of_its_class_and_a_full_tank() {
    let rows = rows();
    let expected = expected();
    let unit = convention("unite");
    let tanks: BTreeMap<i64, &Value> = rows["plein_initial"]
        .iter()
        .map(|p| (p["vaisseau"].as_i64().expect("a vessel"), p))
        .collect();
    for v in &rows["vaisseau"] {
        let class = v["etre_de_classe"].as_str().expect("a class");
        let dockable = expected.classes[class]["amarrable"].as_bool() == Some(true);
        assert!(dockable || v.get("amarrer").is_none(), "{v}");
        let preset = v["appliquer_prereglage"].as_str().expect("a preset");
        assert_eq!(expected.preset[preset], class, "{v}");
        let tank = tanks[&v["id"].as_i64().expect("an id")];
        assert_eq!(tank["unite"], unit);
        assert_eq!(tank["quantite"], expected.full_tank[preset], "{v}");
        assert!(expected.full_tank[preset] > 0, "{v}");
    }
}

#[test]
fn a_population_total_that_does_not_match_is_refused() {
    let mut data = sources();
    let total = int(&support::data("lieux.toml"), "total");
    data.places = set_number(&data.places, "total", total + 1);
    assert_eq!(reason(&data), "genesis.population_total_mismatch");
}

#[test]
fn an_establishment_of_an_unknown_state_is_refused() {
    let mut data = sources();
    data.places = replace_once(&data.places, "\netat = \"", "\netat = \"inconnu-");
    assert_eq!(reason(&data), "genesis.unknown_state");
}

#[test]
fn a_type_without_seat_is_refused() {
    let mut data = sources();
    data.settlement = replace_once(
        &data.settlement,
        "sieges = {",
        "sieges = { zone_inconnue = 0,",
    );
    assert_eq!(reason(&data), "genesis.seat_missing");
}

#[test]
fn an_attitude_towards_itself_is_refused() {
    let mut data = sources();
    let attitudes = support::data("attitudes.toml");
    let first = tables(&attitudes, "attitude")[0];
    let (from, to) = (text(first, "de"), text(first, "envers"));
    data.attitudes = replace_once(
        &data.attitudes,
        &format!("de = \"{from}\"\nenvers = \"{to}\""),
        &format!("de = \"{from}\"\nenvers = \"{from}\""),
    );
    assert_eq!(reason(&data), "genesis.attitude_towards_self");
}

#[test]
fn a_vessel_class_unknown_to_the_catalogue_is_refused() {
    let mut data = sources();
    data.states = replace_once(
        &data.states,
        "marine_classes = [",
        "marine_classes = [\"classe-inconnue\", ",
    );
    assert_eq!(reason(&data), "genesis.unknown_class");
}

#[test]
fn a_class_without_preset_is_refused() {
    let mut data = sources();
    data.catalogue.presets.clear();
    assert_eq!(reason(&data), "genesis.preset_missing");
}

#[test]
fn more_occupied_docks_than_docks_is_refused() {
    let mut data = sources();
    let docks: i64 = tables(&support::data("lieux.toml"), "etablissement")
        .iter()
        .filter_map(|e| e.get("docks").and_then(toml::Value::as_integer))
        .sum();
    data.places = set_number(&data.places, "docks_occupes", docks + 1);
    assert_eq!(reason(&data), "genesis.dock_capacity_exceeded");
}

#[test]
fn a_neighbour_without_dock_is_refused() {
    let mut data = sources();
    data.places = replace_once(&data.places, "voisin = \"", "voisin = \"inconnu-");
    assert_eq!(reason(&data), "genesis.unknown_neighbour");
}

#[test]
fn a_crew_total_that_the_classes_cannot_hold_is_refused() {
    let mut data = sources();
    let places = support::data("lieux.toml");
    let aboard = int(table(&places, "a_bord"), "habitants");
    let at = data.places.find("a_bord = ").expect("a_bord");
    let line = data.places[at..]
        .lines()
        .next()
        .expect("a line")
        .to_string();
    data.places = replace_once(&data.places, &line, &set_number(&line, "habitants", 0));
    data.places = set_number(&data.places, "total", int(&places, "total") - aboard);
    assert_eq!(reason(&data), "genesis.crew_total_mismatch");
}

#[test]
fn too_few_dockable_vessels_for_the_occupied_docks_is_refused() {
    let mut data = sources();
    for class in &mut data.catalogue.classes {
        *class = class.replace("\"amarrable\": true", "\"amarrable\": false");
    }
    assert_eq!(reason(&data), "genesis.docked_count_mismatch");
}

#[test]
fn every_vessel_carries_what_its_preset_installs() {
    let rows = rows();
    let presets: BTreeMap<String, Value> = catalogue("prereglages")
        .into_iter()
        .map(|p| (p["id"].as_str().expect("an id").to_string(), p))
        .collect();
    let states: BTreeMap<String, String> = catalogue("equipements")
        .into_iter()
        .chain(catalogue("modules"))
        .map(|e| {
            let id = e["id"].as_str().expect("an id").to_string();
            (id, e["etat_initial"].as_str().expect("a state").to_string())
        })
        .collect();
    let system_of: BTreeMap<i64, i64> = rows["systeme"]
        .iter()
        .map(|s| {
            let id = s["id"].as_i64().expect("an id");
            (id, s["comprendre_systeme"].as_i64().expect("a vessel"))
        })
        .collect();
    let mut fitted: BTreeMap<i64, BTreeMap<String, i64>> = BTreeMap::new();
    for c in &rows["composant"] {
        let equipment = c["installer_systeme"].as_str().expect("an equipment");
        assert_eq!(c["etat"].as_str(), Some(states[equipment].as_str()));
        let vessel = system_of[&c["integrer_composant"].as_i64().expect("a system")];
        *fitted
            .entry(vessel)
            .or_default()
            .entry(equipment.to_string())
            .or_default() += 1;
    }
    let mut modules: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    for m in &rows["module_installe"] {
        let module = m["installer_module"].as_str().expect("a module");
        assert_eq!(m["etat"].as_str(), Some(states[module].as_str()));
        modules
            .entry(m["equiper_vaisseau"].as_i64().expect("a vessel"))
            .or_default()
            .push(module.to_string());
    }
    for v in &rows["vaisseau"] {
        let id = v["id"].as_i64().expect("an id");
        let preset = &presets[v["appliquer_prereglage"].as_str().expect("a preset")];
        let mut expected: BTreeMap<String, i64> = BTreeMap::new();
        for s in preset["systemes"].as_array().expect("systems") {
            *expected
                .entry(s["systeme"].as_str().expect("a system").to_string())
                .or_default() += s["quantite"].as_i64().expect("a quantity");
        }
        assert_eq!(fitted.get(&id), Some(&expected), "vessel {id}");
        let named: Vec<String> = preset["modules"]
            .as_array()
            .expect("modules")
            .iter()
            .map(|m| m.as_str().expect("a module").to_string())
            .collect();
        assert_eq!(
            modules.get(&id).cloned().unwrap_or_default(),
            named,
            "vessel {id}"
        );
    }
}

#[test]
fn every_organization_has_its_own_name() {
    let rows = rows();
    let names: Vec<&str> = rows["organisation"]
        .iter()
        .map(|o| o["nom"].as_str().expect("a name"))
        .collect();
    let distinct: BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(distinct.len(), names.len());
}

#[test]
fn the_written_rows_read_back_table_by_table() {
    let rows = rows();
    let directory = std::env::temp_dir().join(format!("starting-rows-{}", std::process::id()));
    starting_world::write_rows(&rows, &directory).expect("written");
    for (table, lines) in &rows {
        let text =
            std::fs::read_to_string(directory.join(format!("{table}.json"))).expect("a file");
        let read: Vec<Value> = serde_json::from_str(&text).expect("JSON rows");
        assert_eq!(&read, lines, "{table}");
    }
    std::fs::remove_dir_all(&directory).expect("removed");
}

/// GE-T10: the played character holds the Logbook whose original lies on its own vessel; no
/// other character holds one.
#[test]
fn the_played_character_alone_holds_a_logbook_on_its_vessel() {
    let rows = rows();
    let character = rows["personnage"]
        .iter()
        .find(|row| row.get("controler").and_then(Value::as_str) == Some("compte-test"))
        .expect("the game account character");
    let crew = rows["equipage"]
        .iter()
        .find(|row| row["id"] == character["appartenir_equipage"])
        .expect("the character crew");
    let logbooks = &rows["journal"];
    assert_eq!(logbooks.len(), 1, "{logbooks:?}");
    assert_eq!(logbooks[0]["detenir_droits"], character["id"]);
    assert_eq!(logbooks[0]["placer_original"], crew["exploiter"]);
}

/// The preset of each vessel, by vessel id.
fn presets_of(rows: &Rows) -> BTreeMap<i64, String> {
    rows["vaisseau"]
        .iter()
        .map(|v| {
            (
                v["id"].as_i64().expect("an id"),
                v["appliquer_prereglage"]
                    .as_str()
                    .expect("a preset")
                    .to_string(),
            )
        })
        .collect()
}

/// The starting world at `root`, the vessels the game accounts name left where genesis puts
/// them: only the game root keeps them at their establishment.
fn try_rows_at(root: u64) -> Option<Rows> {
    let mut data = sources();
    data.game = data
        .game
        .lines()
        .filter(|l| !l.starts_with("vaisseau = "))
        .collect::<Vec<_>>()
        .join("\n");
    load(&data, root).ok()
}

/// CH-T01: the same files and root give each vessel the same preset.
#[test]
fn the_same_root_draws_the_same_presets() {
    assert_eq!(
        try_rows_at(7).map(|r| presets_of(&r)),
        try_rows_at(7).map(|r| presets_of(&r))
    );
}

/// CH-T02: over many roots, the presets of a class follow their shares.
#[test]
fn the_presets_of_a_class_follow_their_shares() {
    let expected = expected();
    let mut drawn: BTreeMap<String, i64> = BTreeMap::new();
    // Roots that other draws of genesis refuse are left out; twelve worlds are counted.
    let worlds: Vec<Rows> = (1..200).filter_map(try_rows_at).take(12).collect();
    assert_eq!(worlds.len(), 12, "twelve roots load");
    for rows in &worlds {
        for preset in presets_of(rows).into_values() {
            *drawn.entry(preset).or_default() += 1;
        }
    }
    for class in expected.classes.keys() {
        let own: Vec<&String> = expected
            .preset
            .iter()
            .filter(|(_, c)| *c == class)
            .map(|(p, _)| p)
            .collect();
        let total_share: i64 = own.iter().map(|p| expected.share[*p]).sum();
        let total_drawn: i64 = own
            .iter()
            .map(|p| drawn.get(*p).copied().unwrap_or(0))
            .sum();
        if own.len() < 2 || total_drawn < 40 {
            continue;
        }
        for p in own {
            let observed = drawn.get(p).copied().unwrap_or(0) as f64 / total_drawn as f64;
            let wanted = expected.share[p] as f64 / total_share as f64;
            assert!(
                (observed - wanted).abs() < 0.02,
                "{p}: {observed:.3} drawn, {wanted:.3} expected over {total_drawn} vessels"
            );
        }
    }
}

/// CH-T03: a class with one preset draws nothing; removing the other presets of a class
/// changes only the presets of its vessels.
#[test]
fn a_single_preset_draws_nothing() {
    let expected = expected();
    let mut data = sources();
    let mut kept: BTreeSet<String> = BTreeSet::new();
    data.catalogue.presets.retain(|text| {
        let p: Value = serde_json::from_str(text).expect("a preset");
        kept.insert(p["classe"].as_str().expect("a class").to_string())
    });
    let single = load(&data, 42).expect("loads");
    let full = rows();
    let strip = |rows: &Rows| -> Vec<Value> {
        rows["vaisseau"]
            .iter()
            .map(|v| {
                let mut v = v.clone();
                v.as_object_mut()
                    .expect("a row")
                    .remove("appliquer_prereglage");
                v
            })
            .collect()
    };
    assert_eq!(strip(&single), strip(&full));
    for v in &single["vaisseau"] {
        let preset = v["appliquer_prereglage"].as_str().expect("a preset");
        assert_eq!(
            expected.preset[preset],
            v["etre_de_classe"].as_str().expect("a class")
        );
    }
}

/// CH-T04: a null or negative share is refused.
#[test]
fn a_share_that_is_not_positive_is_refused() {
    for share in ["0", "-1"] {
        let mut data = sources();
        let index = data
            .catalogue
            .presets
            .iter()
            .position(|t| t.contains("\"part\": "))
            .expect("a preset with a share");
        let text = &data.catalogue.presets[index];
        let start = text.find("\"part\": ").expect("a share") + 8;
        let end = start + text[start..].find(',').expect("the end of the share");
        data.catalogue.presets[index] = format!("{}{share}{}", &text[..start], &text[end..]);
        assert_eq!(reason(&data), "genesis.invalid_preset_share");
    }
}

/// Each organization of a type that carries freight opens an account with the balance of its
/// type, and each of its moored vessels has the empty containers its class holds.
#[test]
fn the_carriers_of_the_world_have_an_account_and_empty_containers() {
    let rows = rows();
    let file: toml::Table = sources().settlement.parse().expect("peuplement.toml");
    let balances: Vec<i64> = tables(&file, "type")
        .into_iter()
        .filter(|t| t.contains_key("solde_de_transporteur"))
        .flat_map(|t| {
            let count = usize::try_from(int(t, "nombre")).expect("a count");
            std::iter::repeat_n(int(t, "solde_de_transporteur"), count)
        })
        .collect();
    let accounts: BTreeMap<i64, i64> = rows["caisse_d_organisation"]
        .iter()
        .map(|a| {
            (
                a["organisation"].as_i64().expect("an organization"),
                a["solde_initial"].as_i64().expect("a balance"),
            )
        })
        .collect();
    assert!(!balances.is_empty());
    // The States hold their treasury besides.
    let states = data("etats.toml");
    let per_inhabitant = int(states["tresor"].as_table().expect("tresor"), "par_habitant");
    let treasuries = tables(&states, "etat")
        .into_iter()
        .map(|state| int(state, "habitants") * per_inhabitant);
    let balances: Vec<i64> = balances.into_iter().chain(treasuries).collect();
    let sorted = |mut values: Vec<i64>| {
        values.sort_unstable();
        values
    };
    assert_eq!(
        sorted(accounts.values().copied().collect()),
        sorted(balances)
    );

    let slots: BTreeMap<String, i64> = catalogue("vaisseaux")
        .into_iter()
        .map(|c| {
            (
                c["id"].as_str().expect("an id").to_string(),
                c["soute"]["caissons"].as_i64().expect("the slots"),
            )
        })
        .collect();
    let vessel_of: BTreeMap<i64, i64> = rows["module_installe"]
        .iter()
        .map(|m| {
            (
                m["id"].as_i64().expect("an id"),
                m["equiper_vaisseau"].as_i64().expect("a vessel"),
            )
        })
        .collect();
    let mut containers: BTreeMap<i64, i64> = BTreeMap::new();
    for container in &rows["caisson"] {
        let hold = container["ranger"].as_i64().expect("a hold");
        *containers.entry(vessel_of[&hold]).or_default() += 1;
    }
    let character = rows["personnage"]
        .iter()
        .find(|row| row.get("controler").is_some())
        .expect("the played character");
    let played = rows["equipage"]
        .iter()
        .find(|row| row["id"] == character["appartenir_equipage"])
        .and_then(|crew| crew["exploiter"].as_i64())
        .expect("the played vessel");
    assert_eq!(
        containers.get(&played),
        None,
        "the station packs the containers of a player"
    );
    let mut equipped = 0;
    for v in &rows["vaisseau"] {
        let id = v["id"].as_i64().expect("an id");
        let carrier = v["posseder_par_organisation"]
            .as_i64()
            .is_some_and(|owner| accounts.contains_key(&owner));
        if !carrier || id == played || v.get("amarrer").is_none() {
            continue;
        }
        // A vessel is equipped once, also when a player or a supply service uses it.
        let class = v["etre_de_classe"].as_str().expect("a class");
        assert_eq!(
            containers.get(&id).copied().unwrap_or(0),
            slots[class],
            "vessel {id}"
        );
        equipped += 1;
    }
    assert!(equipped > 0, "a carrier is moored");
}

/// Each tanker waits at its base, is of one of the classes of the file, serves only once, and
/// belongs to an organization that has an account.
#[test]
fn the_tankers_wait_moored_at_their_base() {
    let file = data("ravitaillement.toml");
    let written = tables(&file, "depannage");
    let rows = rows();
    let services = &rows["service_de_depannage"];
    assert!(!written.is_empty());
    assert_eq!(services.len(), written.len());
    let vessels = by_id(&rows["vaisseau"]);
    let crews = by_id(&rows["equipage"]);
    let mut seen: BTreeSet<i64> = rows["service_de_ravitaillement"]
        .iter()
        .map(|row| row["vaisseau"].as_i64().expect("a vessel"))
        .collect();
    for (service, written) in services.iter().zip(written) {
        let id = service["vaisseau"].as_i64().expect("a vessel");
        assert!(seen.insert(id), "one service only");
        let vessel = vessels[&id];
        let class = vessel["etre_de_classe"].as_str().expect("a class");
        assert!(list(written, "classes").iter().any(|name| name == class));
        assert_eq!(vessel["amarrer"], service["base"]);
        let owner = owning_organization(vessel, &crews);
        assert!(
            rows["caisse_d_organisation"]
                .iter()
                .any(|row| row["organisation"] == owner)
        );
    }
}

#[test]
fn a_tanker_of_a_class_unknown_to_the_catalogue_is_refused() {
    let mut data = sources();
    data.supply = data
        .supply
        .replacen("classes = [", "classes = [\"inconnue\", ", 1);
    assert_eq!(reason(&data), "genesis.unknown_class");
}
