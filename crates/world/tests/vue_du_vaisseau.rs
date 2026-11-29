//! VV-T01 and VV-T02 (`specs/noyau/vue-du-vaisseau.md`, section 5): the reference world gives
//! the sheet of the vessel Alma is aboard, and refuses a character ashore.

use std::path::Path;

use kernel::{EntityId, QueryRefusal};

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
