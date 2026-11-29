//! The world of the flight tests: three bodies, four stations, the control vessel and the
//! facts that drive it. The vessel has the masses of the control values (section 3.5 of the
//! free-switch trajectory); stations and quantities are those of the tests.

#![allow(dead_code)]

use std::collections::BTreeMap;

use kernel::{
    Aggregation, ComponentSpec, EntityId, FactPayload, Kernel, LedgerDirection, Owner,
    PlannedModule, PlannedSystem, SubmitError, SystemSpec,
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
pub const HOLD: &str = "test_hold";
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
    }
}

pub fn body(name: &str, orbit: Option<(i64, i64, i64)>) -> FactPayload {
    FactPayload::SpaceBodyDefined {
        body: name.to_string(),
        designation: name.to_string(),
        central_body: orbit.map(|_| "mars".to_string()),
        orbit_radius_m: orbit.map(|o| o.0),
        mean_motion_ndeg_per_day: orbit.map(|o| o.1),
        initial_phase_ndeg: orbit.map(|o| o.2),
        reason: common::reason(),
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

pub fn model(name: &str, values: &[(&str, i64)]) -> Vec<FactPayload> {
    let definition = FactPayload::VesselModuleDefined {
        vessel_module: name.to_string(),
        designation: format!("vessel_module.{name}"),
        system_category: "test_fitting".to_string(),
        initial_state: "test_state".to_string(),
        reason: common::reason(),
    };
    let declared =
        values.iter().map(
            |(property, value)| FactPayload::VesselModulePropertyDeclared {
                vessel_module: name.to_string(),
                property: (*property).to_string(),
                value: *value,
                reason: common::reason(),
            },
        );
    std::iter::once(definition).chain(declared).collect()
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
    facts.extend(model(
        DRIVE,
        &[
            ("mass", DRY_MASS - 3_500),
            ("thrust", setup.thrust),
            ("exhaust_velocity", setup.exhaust),
            ("fuel_capacity", setup.tank),
        ],
    ));
    facts.extend(model(
        HOLD,
        &[
            ("mass", 3_500),
            ("container_slots", 4),
            ("container_capacity", CONTAINER),
        ],
    ));
    facts.extend(model(HULL, &[("mass", 1_000)]));
    facts.extend([place(B1), place(P1), place(R1), place(NOWHERE)]);
    for (station, name) in [(B1, "deimos"), (P1, "phobos"), (R1, "test_body")] {
        facts.push(FactPayload::PlaceBodyDeclared {
            place: id(station),
            body: name.to_string(),
        });
    }
    facts.push(FactPayload::CharacterCreationCompleted {
        character: OWNER,
        name: "owner".to_string(),
        place: id(B1),
        reason: common::reason(),
    });
    accept(&mut kernel, facts);
    let mut types = market_support::types();
    types.extend(market_support::cargo_types());
    types.extend(market_support::flight_types());
    kernel
        .record_rules(0, types, Vec::new())
        .expect("admitted types");
    if let Some(max) = setup.limit {
        accept(&mut kernel, vec![limit(max)]);
    }
    kernel
}

/// Registers vessel `vessel`, berthed at `station`; its hold is component `100 * vessel + 2`.
pub fn register(kernel: &mut Kernel, vessel: u64, station: i64, models: &[&str]) {
    let vessel_class = format!("test_type.{vessel}");
    let components = models
        .iter()
        .zip(1..)
        .map(|(model, rank)| ComponentSpec {
            component: EntityId(100 * vessel + rank),
            vessel_module: (*model).to_string(),
            state: "test_state".to_string(),
        })
        .collect();
    let hull = EntityId(100 * vessel + 99);
    accept(
        kernel,
        vec![
            FactPayload::VesselClassDefined {
                vessel_class: vessel_class.clone(),
                designation: format!("vessel.{vessel}"),
                planned_systems: vec![PlannedSystem {
                    category: "test_fitting".to_string(),
                    modules: models
                        .iter()
                        .map(|model| PlannedModule {
                            vessel_module: (*model).to_string(),
                            quantity: 1,
                        })
                        .collect(),
                }],
                reason: common::reason(),
            },
            place(i64::try_from(hull.0).unwrap()),
            FactPayload::VesselRegistrationCompleted {
                vessel: EntityId(vessel),
                owner: Owner::Character(OWNER),
                vessel_class,
                place: hull,
                moored_at: id(station),
                permanent_identity: format!("PI-{vessel}"),
                name: format!("vessel {vessel}"),
                flag: "reference_flag".to_string(),
                systems: vec![SystemSpec {
                    system: EntityId(100 * vessel + 98),
                    category: "test_fitting".to_string(),
                    components,
                }],
                reason: common::reason(),
            },
        ],
    );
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
