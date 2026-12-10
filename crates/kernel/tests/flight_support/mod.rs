//! The world of the flight tests: three bodies, four stations, the control vessel and the
//! facts that drive it. The vessel has the masses of the control values (section 3.5 of the
//! free-switch trajectory); stations and quantities are those of the tests.

#![allow(dead_code)]

use std::collections::BTreeMap;

use kernel::{
    Aggregation, ComponentSpec, EntityId, FactPayload, Kernel, LedgerDirection, ModuleSpec, Owner,
    PropertyValue, SubmitError, SystemSlot, SystemSpec,
};

use crate::common;
use crate::market_support::{self, fields, inject};

/// A good counted like the capacity of a hold.
pub const GOOD: i64 = 1;
pub const UNIT: &str = "unit.test";
pub const OWNER: EntityId = EntityId(5_001);
pub const B1: i64 = 5_002;
pub const P1: i64 = 5_003;
/// A station on a third body.
pub const R1: i64 = 5_004;
/// A station carried by no body.
pub const NOWHERE: i64 = 5_005;
pub const STATIONS: [i64; 3] = [B1, P1, R1];
pub const AUBE: u64 = 5;

/// Carries mass, thrust, exhaust velocity and tank.
pub const DRIVE: &str = "test_drive";
pub const HOLD: &str = "test_flight_hold";
/// A vessel with it only can be pushed by nothing.
pub const HULL: &str = "test_hull";

pub const TANK: i64 = 24_000;
pub const THRUST: i64 = 1_216_440;
pub const DRY_MASS: i64 = 60_000;
pub const CONTAINER: i64 = 10_000;
pub const LIMIT: i64 = 9_810;

/// What a world of the tests is made of.
#[derive(Clone, Copy)]
pub struct Setup {
    /// `None` defines no flight limit.
    pub limit: Option<i64>,
    pub fuel_unit: bool,
    /// Directions of `fuel.initial`, `fuel.refuel` and `fuel.burn`.
    pub reasons: [LedgerDirection; 3],
    pub capacity_unit: &'static str,
    pub tank: i64,
    pub thrust: i64,
    pub exhaust: i64,
}

pub const SETUP: Setup = Setup {
    limit: Some(LIMIT),
    fuel_unit: true,
    reasons: [
        LedgerDirection::Creation,
        LedgerDirection::Creation,
        LedgerDirection::Destruction,
    ],
    capacity_unit: UNIT,
    tank: TANK,
    thrust: THRUST,
    exhaust: 1_000_000,
};

pub fn accept(kernel: &mut Kernel, facts: Vec<FactPayload>) {
    for fact in facts {
        kernel.record_world_fact(0, fact).expect("an accepted fact");
    }
}

pub fn id(number: i64) -> EntityId {
    EntityId(number.unsigned_abs())
}

pub fn place(station: i64) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: id(station),
        enclosing_place: None,
        name: Some(format!("place {station}")),
        reason: common::reason(),
        docks: None,
    }
}

pub fn body(name: &str, orbit: Option<(i64, i64, i64)>) -> FactPayload {
    FactPayload::SpaceBodyDefined {
        body: name.to_string(),
        designation: name.to_string(),
        mean_radius_m: 1_000_000,
        central_body: orbit.map(|_| "mars".to_string()),
        orbit_radius_m: orbit.map(|o| o.0),
        mean_motion_ndeg_per_day: orbit.map(|o| o.1),
        initial_phase_ndeg: orbit.map(|o| o.2),
        reason: common::reason(),
        rotation_initial_ndeg: None,
        rotation_ndeg_per_day: None,
    }
}

pub fn property(name: &str, unit: &str, aggregation: Aggregation, required: bool) -> FactPayload {
    FactPayload::PropertyDefined {
        property: name.to_string(),
        designation: format!("property.{name}"),
        unit: unit.to_string(),
        aggregation,
        required,
        reason: common::reason(),
    }
}

pub fn system(name: &str, values: &[(&str, i64)]) -> FactPayload {
    FactPayload::VesselSystemDefined {
        onboard_system: name.to_string(),
        designation: format!("onboard_system.{name}"),
        sort: name.to_string(),
        initial_state: "test_state".to_string(),
        properties: properties(values),
        screen: None,
        reason: common::reason(),
    }
}

pub fn module(name: &str, values: &[(&str, i64)]) -> FactPayload {
    FactPayload::VesselModuleDefined {
        module: name.to_string(),
        designation: format!("module.{name}"),
        initial_state: "test_state".to_string(),
        properties: properties(values),
        screen: None,
        reason: common::reason(),
    }
}

fn properties(values: &[(&str, i64)]) -> Vec<PropertyValue> {
    values
        .iter()
        .map(|(property, value)| PropertyValue {
            property: (*property).to_string(),
            value: *value,
        })
        .collect()
}

pub fn limit(max_acceleration: i64) -> FactPayload {
    FactPayload::FlightLimitDefined {
        max_acceleration,
        reason: common::reason(),
    }
}

/// Bodies, stations, models, the fuel and the types, all at tick 0; no vessel.
pub fn world_of(setup: Setup) -> Kernel {
    let mut kernel = Kernel::new("r1");
    common::record_catalog(&mut kernel, 0);
    let mut facts = catalogue_facts(setup);
    facts.extend(objects());
    accept(&mut kernel, facts);
    record_types(&mut kernel, setup);
    kernel
}

/// The fact types of the flights, then the flight limit of `setup`.
pub fn record_types(kernel: &mut Kernel, setup: Setup) {
    let mut types = market_support::types();
    types.extend(market_support::cargo_types());
    types.extend(market_support::flight_types());
    kernel
        .record_rules(0, types, Vec::new())
        .expect("admitted types");
    if let Some(max) = setup.limit {
        accept(kernel, vec![limit(max)]);
    }
}

/// What the world of the tests defines: bodies, properties, models, the fuel.
pub fn catalogue_facts(setup: Setup) -> Vec<FactPayload> {
    let ledger = |name: &str, direction| FactPayload::LedgerReasonDefined {
        ledger_reason: name.to_string(),
        designation: format!("ledger_reason.{name}"),
        direction,
        reason: common::reason(),
    };
    let mut facts: Vec<FactPayload> = market_support::REASONS
        .iter()
        .map(|name| ledger(name, market_support::direction_of(name)))
        .collect();
    for (name, direction) in ["fuel.initial", "fuel.refuel", "fuel.burn"]
        .iter()
        .zip(setup.reasons)
    {
        facts.push(ledger(name, direction));
    }
    if setup.fuel_unit {
        facts.push(FactPayload::LedgerUnitDefined {
            unit: "fuel".to_string(),
            designation: "unit.fuel".to_string(),
            decimals: 0,
            reason: common::reason(),
        });
    }
    facts.extend([
        FactPayload::MarketGoodDefined {
            good: GOOD,
            designation: "good.test".to_string(),
            unit: setup.capacity_unit.to_string(),
            freight_tariff: 1_000,
            reason: common::reason(),
        },
        property("mass", UNIT, Aggregation::Sum, true),
        property("thrust", "unit.push", Aggregation::Sum, false),
        property(
            "exhaust_velocity",
            "unit.speed",
            Aggregation::Minimum,
            false,
        ),
        property("fuel_capacity", UNIT, Aggregation::Sum, false),
        property("container_slots", "unit.slot", Aggregation::Sum, false),
        property(
            "container_capacity",
            setup.capacity_unit,
            Aggregation::Minimum,
            false,
        ),
        market_support::cargo_convention(common::reason()),
        body("mars", None),
        body(
            "phobos",
            Some((9_378_562, 1_127_970_594_380, 42_245_105_582)),
        ),
        body(
            "deimos",
            Some((23_458_413, 285_137_431_840, 197_050_705_314)),
        ),
        body("test_body", Some((50_000_000, 100_000_000_000, 0))),
    ]);
    facts.push(system(
        DRIVE,
        &[
            ("mass", DRY_MASS - 4_500),
            ("thrust", setup.thrust),
            ("exhaust_velocity", setup.exhaust),
            ("fuel_capacity", setup.tank),
        ],
    ));
    facts.push(module(
        HOLD,
        &[("mass", 3_500), ("container_capacity", CONTAINER)],
    ));
    facts.push(system(HULL, &[("mass", 1_000)]));
    if setup.fuel_unit && setup.reasons == SETUP.reasons {
        facts.push(market_support::flight_convention(common::reason()));
    }
    facts
}

/// The objects of the world of the tests: four stations, three on a body, and the owner.
pub fn objects() -> Vec<FactPayload> {
    let mut facts = vec![place(B1), place(P1), place(R1), place(NOWHERE)];
    for (station, name) in [(B1, "deimos"), (P1, "phobos"), (R1, "test_body")] {
        facts.push(FactPayload::PlaceBodyDeclared {
            place: id(station),
            body: name.to_string(),
            anchor: None,
            distance_m: None,
            angle_ndeg: None,
        });
    }
    facts.push(FactPayload::CharacterCreationCompleted {
        character: OWNER,
        name: "owner".to_string(),
        place: id(B1),
        reason: common::reason(),
    });
    facts
}

/// Registers vessel `vessel`, berthed at `station`; its hold is module `100 * vessel + 2`.
pub fn register(kernel: &mut Kernel, vessel: u64, station: i64, models: &[&str]) {
    let mut facts = class_facts(vessel, models, None);
    facts.extend(registration(vessel, station, models));
    accept(kernel, facts);
}

/// The class of vessel `vessel`, made of `models`, which can dock unless `dockable` says not.
pub fn class_facts(vessel: u64, models: &[&str], dockable: Option<bool>) -> Vec<FactPayload> {
    let mut slots: Vec<SystemSlot> = Vec::new();
    let mut module_places = 0u32;
    for model in models {
        if *model == HOLD {
            module_places += 1;
        } else {
            slots.push(SystemSlot {
                sort: (*model).to_string(),
                category: "test_fitting".to_string(),
                count: 1,
            });
        }
    }
    let vessel_class = format!("test_type.{vessel}");
    vec![
        FactPayload::VesselClassDefined {
            vessel_class: vessel_class.clone(),
            designation: format!("vessel.{vessel}"),
            categories: vec!["test_fitting".to_string()],
            slots,
            module_places,
            plan: common::plan(),
            reason: common::reason(),
            dockable,
        },
        FactPayload::VesselClassPropertyDeclared {
            vessel_class: vessel_class.clone(),
            property: "mass".to_string(),
            value: 1_000,
            reason: common::reason(),
        },
        FactPayload::VesselClassPropertyDeclared {
            vessel_class,
            property: "container_slots".to_string(),
            value: 4,
            reason: common::reason(),
        },
    ]
}

/// The interior of vessel `vessel` and its registration, berthed at `station`.
pub fn registration(vessel: u64, station: i64, models: &[&str]) -> [FactPayload; 2] {
    let mut components = Vec::new();
    let mut modules = Vec::new();
    for (model, rank) in models.iter().zip(1..) {
        let part = EntityId(100 * vessel + rank);
        if *model == HOLD {
            modules.push(ModuleSpec {
                installed_module: part,
                module: (*model).to_string(),
                state: "test_state".to_string(),
            });
        } else {
            components.push(ComponentSpec {
                component: part,
                onboard_system: (*model).to_string(),
                state: "test_state".to_string(),
            });
        }
    }
    let systems = if components.is_empty() {
        Vec::new()
    } else {
        vec![SystemSpec {
            system: EntityId(100 * vessel + 98),
            category: "test_fitting".to_string(),
            components,
        }]
    };
    let hull = EntityId(100 * vessel + 99);
    [
        place(i64::try_from(hull.0).unwrap()),
        FactPayload::VesselRegistrationCompleted {
            vessel: EntityId(vessel),
            owner: Owner::Character(OWNER),
            vessel_class: format!("test_type.{vessel}"),
            place: hull,
            moored_at: id(station),
            permanent_identity: format!("PI-{vessel}"),
            name: format!("vessel {vessel}"),
            flag: "reference_flag".to_string(),
            categories: vec!["test_fitting".to_string()],
            systems,
            modules,
            reason: common::reason(),
            dock: None,
        },
    ]
}

/// The default world with the control vessel at B1.
pub fn world() -> Kernel {
    let mut kernel = world_of(SETUP);
    register(&mut kernel, AUBE, B1, &[DRIVE, HOLD]);
    kernel
}

pub fn send(
    kernel: &mut Kernel,
    tick: u64,
    name: &str,
    values: &[(&str, i64)],
) -> Result<(), SubmitError> {
    inject(kernel, tick, name, fields(values)).map(drop)
}

pub fn fill(kernel: &mut Kernel, tick: u64, vessel: u64, quantity: i64) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", i64::try_from(vessel).unwrap()),
        ("quantity", quantity),
    ];
    send(kernel, tick, "vessel.tank.filled", &values)
}

pub fn program(
    kernel: &mut Kernel,
    tick: u64,
    vessel: u64,
    destination: i64,
    acceleration: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", i64::try_from(vessel).unwrap()),
        ("destination", destination),
        ("acceleration", acceleration),
    ];
    send(kernel, tick, "vessel.destination.programmed", &values)
}

pub fn facts(kernel: &Kernel, name: &str) -> Vec<(u64, BTreeMap<String, i64>)> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == name => {
                Some((fact.tick(), d.fields.clone()))
            }
            _ => None,
        })
        .collect()
}
