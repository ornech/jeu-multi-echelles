//! VV-T01 and VV-T02 (`specs/noyau/vue-du-vaisseau.md`, section 5): the reference world gives
//! the sheet of the vessel Alma is aboard, and refuses a character ashore; PE-T04
//! (`specs/noyau/porte-exterieure.md`): the view carries the exterior doors.

use std::collections::BTreeSet;
use std::path::Path;

use kernel::{EntityId, QueryRefusal};
use serde_json::{Value, json};
use world::{Layout, Sources, load_sources, read_sources};

const ALMA: EntityId = EntityId(3);
const GABRIEL: EntityId = EntityId(4);
const AUBE: EntityId = EntityId(5);

/// One category of the view, as the test compares it: its code and its systems.
type CategoryRows<'a> = Vec<(&'a str, Vec<(&'a str, &'a str, u32)>)>;

fn kernel() -> kernel::Kernel {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let layout = world::Layout::under(&root);
    let sources = world::read_sources(&layout).expect("the files are readable");
    world::load_sources("r1", &sources).expect("the reference world loads")
}

fn sources() -> Sources {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_sources(&Layout::under(&root)).expect("the files are readable")
}

/// VV-T01: the class, the four module places, the six properties with their values, the
/// systems by category and the modules of the Aube.
#[test]
fn vv_t01_the_aube_gives_its_sheet() {
    let kernel = kernel();
    let view = kernel.vessel_view(ALMA).expect("Alma is aboard the Aube");
    assert_eq!((view.vessel, view.name.as_str()), (AUBE, "Aube"));
    assert_eq!(view.vessel_class, "light_freighter");
    assert_eq!(view.class_designation, "vessel_class.light_freighter");
    assert_eq!(view.module_places, 4);

    let properties: Vec<(&str, &str, Option<i64>, i64, &str)> = view
        .properties
        .iter()
        .map(|p| {
            (
                p.property.as_str(),
                p.designation.as_str(),
                p.class_value,
                p.value,
                p.unit.as_str(),
            )
        })
        .collect();
    assert_eq!(
        properties,
        [
            (
                "container_capacity",
                "property.container_capacity",
                None,
                10_000,
                "unit.kilogram"
            ),
            (
                "container_slots",
                "property.container_slots",
                Some(4),
                4,
                "unit.container"
            ),
            (
                "exhaust_velocity",
                "property.exhaust_velocity",
                None,
                1_000_000,
                "unit.metre_per_second"
            ),
            (
                "fuel_capacity",
                "property.fuel_capacity",
                None,
                24_000,
                "unit.kilogram"
            ),
            (
                "mass",
                "property.mass",
                Some(15_000),
                60_000,
                "unit.kilogram"
            ),
            ("thrust", "property.thrust", None, 1_216_440, "unit.newton"),
        ]
    );

    let categories: CategoryRows = view
        .categories
        .iter()
        .map(|c| {
            (
                c.category.as_str(),
                c.systems
                    .iter()
                    .map(|s| (s.onboard_system.as_str(), s.designation.as_str(), s.count))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        categories,
        [
            (
                "propulsion",
                vec![
                    ("fuel_tank", "onboard_system.fuel_tank", 1),
                    ("fusion_reactor", "onboard_system.fusion_reactor", 1),
                    ("thruster", "onboard_system.thruster", 2),
                ]
            ),
            ("power", vec![("generator", "onboard_system.generator", 1)]),
            (
                "heat_rejection",
                vec![("radiator", "onboard_system.radiator", 1)]
            ),
            (
                "life_support",
                vec![("recycler", "onboard_system.recycler", 1)]
            ),
            (
                "sensors_comms",
                vec![("antenna", "onboard_system.antenna", 1)]
            ),
            (
                "navigation",
                vec![("flight_computer", "onboard_system.flight_computer", 1)]
            ),
            (
                "security",
                vec![("airlock_control", "onboard_system.airlock_control", 1)]
            ),
        ]
    );

    let modules: Vec<(&str, &str, u32)> = view
        .modules
        .iter()
        .map(|m| (m.module.as_str(), m.designation.as_str(), m.count))
        .collect();
    assert_eq!(
        modules,
        [
            ("hold", "module.hold", 1),
            ("infirmary", "module.infirmary", 1)
        ]
    );

    // The bridge screens come first, by name; then the modules by identifier.
    let screens: Vec<(&str, &str, &str)> = view
        .screens
        .iter()
        .map(|s| (s.screen.as_str(), s.designation.as_str(), s.place.as_str()))
        .collect();
    assert_eq!(
        screens,
        [
            ("communications", "screen.communications", "bridge"),
            ("navigation", "screen.navigation", "bridge"),
            ("propulsion", "screen.propulsion", "bridge"),
            ("cargo", "screen.cargo", "hold"),
        ]
    );

    assert_eq!(view.plan.hull, [60, 18]);
    assert_eq!(view.plan.pieces.len(), 15);
    assert_eq!(
        view.plan
            .pieces
            .iter()
            .filter(|p| p.kind == "system_room")
            .count(),
        7
    );
    assert_eq!(view.plan.doors.len(), 14);
}

/// VV-T02: a character on a station is not aboard a vessel.
#[test]
fn vv_t02_a_character_ashore_is_not_aboard() {
    let kernel = kernel();
    let refusal = kernel
        .vessel_view(GABRIEL)
        .expect_err("Gabriel is at a station");
    assert_eq!(refusal, QueryRefusal::NotAboard);
    assert_eq!(refusal.reason(), "vessel.not_aboard");
}

/// VV-T11: two systems declaring the same screen give one bridge entry; a module without a
/// screen adds none; the order is the bridge, then the modules by identifier.
#[test]
fn vv_t11_screens_are_deduplicated_and_ordered() {
    let kernel = kernel();
    let view = kernel.vessel_view(ALMA).expect("Alma is aboard the Aube");
    let bridge: Vec<&str> = view
        .screens
        .iter()
        .filter(|s| s.place == "bridge")
        .map(|s| s.screen.as_str())
        .collect();
    // fusion_reactor and thruster both declare the propulsion screen.
    assert_eq!(bridge, ["communications", "navigation", "propulsion"]);
    let modules: Vec<(&str, &str)> = view
        .screens
        .iter()
        .filter(|s| s.place != "bridge")
        .map(|s| (s.place.as_str(), s.screen.as_str()))
        .collect();
    // The infirmary declares no screen: only the hold adds one.
    assert_eq!(modules, [("hold", "cargo")]);
}

/// VV-T12: the plan of the Aube has the frame of its class, its fixed pieces, one room per
/// category aboard and none for the categories without a system; its doors name drawn pieces.
#[test]
fn vv_t12_the_plan_keeps_the_rooms_of_the_categories_aboard() {
    let view = kernel().vessel_view(ALMA).expect("Alma is aboard the Aube");
    assert_eq!(view.plan.hull, [60, 18]);
    let kinds: BTreeSet<&str> = view.plan.pieces.iter().map(|p| p.kind.as_str()).collect();
    assert_eq!(
        kinds,
        BTreeSet::from([
            "bridge",
            "corridor",
            "mess",
            "module_bay",
            "quarters",
            "system_room"
        ])
    );
    let rooms: BTreeSet<&str> = view
        .plan
        .pieces
        .iter()
        .filter_map(|p| p.category.as_deref())
        .collect();
    assert_eq!(
        rooms,
        BTreeSet::from([
            "heat_rejection",
            "life_support",
            "navigation",
            "power",
            "propulsion",
            "security",
            "sensors_comms"
        ])
    );
    let drawn: BTreeSet<&str> = view.plan.pieces.iter().map(|p| p.piece.as_str()).collect();
    let served: BTreeSet<&str> = view
        .plan
        .doors
        .iter()
        .flat_map(|door| door.between.iter().map(String::as_str))
        .collect();
    assert_eq!(served, drawn, "every door names two drawn pieces");
}

fn world_rows<'a>(s: &'a mut Sources, table: &str) -> &'a mut Vec<Value> {
    &mut s.world.get_mut(table).expect("the table").rows
}

/// VV-T13: with two modules aboard, the first two bays carry `hold` then `infirmary`; one
/// more module fills the third bay; an empty bay has no `module`.
#[test]
fn vv_t13_the_bays_take_the_modules_by_identifier() {
    let bays = |view: &kernel::VesselView| -> Vec<(String, Option<String>)> {
        view.plan
            .pieces
            .iter()
            .filter(|p| p.kind == "module_bay")
            .map(|p| (p.piece.clone(), p.module.clone()))
            .collect()
    };
    let view = kernel().vessel_view(ALMA).expect("Alma is aboard the Aube");
    assert_eq!(
        bays(&view),
        [
            ("bay_1".to_string(), Some("hold".to_string())),
            ("bay_2".to_string(), Some("infirmary".to_string())),
            ("bay_3".to_string(), None),
            ("bay_4".to_string(), None),
        ]
    );

    let mut s = sources();
    world_rows(&mut s, "module_installe").push(json!({
        "id": 9_200, "etat": "operational",
        "installer_module": "infirmary", "equiper_vaisseau": 5,
    }));
    let view = load_sources("r1", &s)
        .expect("the reference world loads")
        .vessel_view(ALMA)
        .expect("Alma is aboard the Aube");
    assert_eq!(
        bays(&view),
        [
            ("bay_1".to_string(), Some("hold".to_string())),
            ("bay_2".to_string(), Some("infirmary".to_string())),
            ("bay_3".to_string(), Some("infirmary".to_string())),
            ("bay_4".to_string(), None),
        ]
    );
}

/// PE-T04 (`specs/noyau/porte-exterieure.md`, 2.2 and PE3): the view carries the exterior doors
/// of the pieces it gives, and none of a piece it leaves out (the medical room of the Aube, whose
/// category is not aboard).
#[test]
fn pe_t04_the_view_carries_the_exterior_doors_of_its_pieces() {
    let mut s = sources();
    let exits = &mut s
        .catalogue
        .get_mut("porte_exterieure")
        .expect("the table")
        .rows;
    for (piece, rect) in [("bay_3", [55, 1, 2, 1]), ("medical", [36, 2, 2, 1])] {
        exits.push(json!({
            "id": format!("light_freighter/{piece}/0"),
            "x": rect[0], "y": rect[1], "largeur": rect[2], "hauteur": rect[3],
            "donner_sur": format!("light_freighter/{piece}"),
        }));
    }
    let view = load_sources("r1", &s)
        .expect("the reference world loads")
        .vessel_view(ALMA)
        .expect("Alma is aboard the Aube");
    let found: Vec<(&str, [u64; 4])> = view
        .plan
        .exterior_doors
        .iter()
        .map(|door| (door.piece.as_str(), door.rect))
        .collect();
    assert_eq!(found, [("bay_3", [55, 1, 2, 1])]);
    assert!(
        kernel()
            .vessel_view(ALMA)
            .expect("a view")
            .plan
            .exterior_doors
            .is_empty()
    );
}
