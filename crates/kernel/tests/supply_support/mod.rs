//! A world of two stations with a carrier, for the acceptance steps and the technical
//! guarantees of the supply service. Stations, goods and values are those of the tests.

#![allow(dead_code)]

use std::collections::BTreeMap;

use kernel::{
    Aggregation, ComponentSpec, EntityId, Fact, FactPayload, Kernel, LedgerDirection, ModuleSpec,
    Owner, PropertyValue, SubmitError, SystemSlot, SystemSpec, VesselState, philox4x64_10,
};

use crate::common;
use crate::market_support::{self, Line, TICK_MS, declare, fields, inject};

/// On the surface of the central body.
pub const A: i64 = 5_002;
/// On a moon.
pub const B: i64 = 5_003;
/// A third station with an account, on another moon.
pub const C: i64 = 5_004;
/// A station carried by no body.
pub const UNATTACHED: i64 = 5_005;
/// A station without account.
pub const NO_ACCOUNT: i64 = 5_006;
const OWNER: EntityId = EntityId(5_001);

pub const GOODS: [i64; 3] = [1, 2, 3];
/// A good counted in another unit than the capacity of a container.
pub const OTHER_UNIT_GOOD: i64 = 4;
const UNIT: &str = "unit.test";

pub const CARRIER: u64 = 5;
/// A vessel without any container.
pub const BARE_VESSEL: u64 = 6;
pub const DRIVE: &str = "test_drive";
pub const HOLD: &str = "test_supply_hold";
pub const CONTAINERS: [i64; 4] = [9_001, 9_002, 9_003, 9_004];
pub const CAPACITY: i64 = 10_000;
pub const TANK: i64 = 24_000;
pub const DRY_MASS: i64 = 60_000;
pub const LIMIT: i64 = 9_810;
/// Fifteen ticks per container.
pub const HANDLING_MS: i64 = 15 * TICK_MS;
/// A period no test outlasts, unless it sets another one.
pub const LONG_PERIOD: u64 = 1_000;
/// The same period, in milliseconds.
pub const LONG_PERIOD_MS: i64 = 1_000 * TICK_MS;

/// What a world of the tests is made of.
#[derive(Clone)]
pub struct Setup {
    pub thrust: i64,
    /// Fuel in the tank of the carrier at the start.
    pub fuel: i64,
    pub handling_ms: i64,
    /// Balances of A and B, in thousandths of a credit.
    pub balances: [i64; 2],
    /// Lines of the stations, declared in this order.
    pub lines: Vec<Line>,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            thrust: 1_216_440,
            fuel: TANK,
            handling_ms: HANDLING_MS,
            balances: [1_000_000_000_000; 2],
            lines: Vec::new(),
        }
    }
}

/// A line whose price never moves: `stock` kilograms at the start, `demand` consumed and
/// `production` produced each period of `LONG_PERIOD` ticks, a reserve of four periods, a
/// first deadline at tick 1.
pub fn line(station: i64, good: i64, stock: i64, demand: i64, production: i64) -> Line {
    Line {
        station,
        good,
        initial_stock: stock,
        initial_price: 10_000,
        production,
        period_ms: LONG_PERIOD_MS,
        first_deadline_ms: TICK_MS,
        reference_demand: demand,
        reference_price: 10_000,
        demand_sensitivity: 0,
        coverage: 4,
        price_sensitivity: 0,
    }
}

pub fn priced(line: Line, price: i64) -> Line {
    Line {
        initial_price: price,
        reference_price: price,
        ..line
    }
}

pub fn id(number: i64) -> EntityId {
    EntityId(number.unsigned_abs())
}

pub fn accept(kernel: &mut Kernel, facts: Vec<FactPayload>) {
    for fact in facts {
        kernel.record_world_fact(0, fact).expect("an accepted fact");
    }
}

fn place(station: i64) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: id(station),
        enclosing_place: None,
        name: Some(format!("place {station}")),
        reason: common::reason(),
        docks: None,
    }
}

fn body(name: &str, orbit: Option<(i64, i64, i64)>) -> FactPayload {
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

fn property(name: &str, unit: &str, aggregation: Aggregation, required: bool) -> FactPayload {
    FactPayload::PropertyDefined {
        property: name.to_string(),
        designation: format!("property.{name}"),
        unit: unit.to_string(),
        aggregation,
        required,
        reason: common::reason(),
    }
}

fn system(name: &str, values: &[(&str, i64)]) -> FactPayload {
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

fn module(name: &str, values: &[(&str, i64)]) -> FactPayload {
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

/// The hold of a vessel is module `100 * vessel + 2`.
fn register(kernel: &mut Kernel, vessel: u64, station: i64, models: &[&str]) {
    register_owned(kernel, vessel, station, models, Owner::Character(OWNER));
}

/// The same registration, under the given owner.
pub fn register_owned(
    kernel: &mut Kernel,
    vessel: u64,
    station: i64,
    models: &[&str],
    owner: Owner,
) {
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
    let vessel_class = format!("test_type.{vessel}");
    let hull = EntityId(100 * vessel + 99);
    accept(
        kernel,
        vec![
            FactPayload::VesselClassDefined {
                vessel_class: vessel_class.clone(),
                designation: format!("vessel.{vessel}"),
                categories: vec!["test_fitting".to_string()],
                slots,
                module_places,
                plan: common::plan(),
                reason: common::reason(),
                dockable: None,
            },
            FactPayload::VesselClassPropertyDeclared {
                vessel_class: vessel_class.clone(),
                property: "mass".to_string(),
                value: 1_000,
                reason: common::reason(),
            },
            FactPayload::VesselClassPropertyDeclared {
                vessel_class: vessel_class.clone(),
                property: "container_slots".to_string(),
                value: 4,
                reason: common::reason(),
            },
            place(i64::try_from(hull.0).unwrap()),
            FactPayload::VesselRegistrationCompleted {
                vessel: EntityId(vessel),
                owner,
                vessel_class,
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
        ],
    );
}

pub fn send(
    kernel: &mut Kernel,
    tick: u64,
    name: &str,
    values: &[(&str, i64)],
) -> Result<(), SubmitError> {
    inject(kernel, tick, name, fields(values)).map(drop)
}

/// Definitions, stations, the carrier berthed at A with four empty containers, lines, accounts
/// and fuel, all at tick 0; no service.
pub fn bare_world(setup: &Setup) -> Kernel {
    bare_world_owned(setup, Owner::Character(OWNER))
}

/// The same world, the carrier registered under `carrier_owner`.
pub fn bare_world_owned(setup: &Setup, carrier_owner: Owner) -> Kernel {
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
    facts.extend([
        ledger("fuel.initial", LedgerDirection::Creation),
        ledger("fuel.refuel", LedgerDirection::Creation),
        ledger("fuel.burn", LedgerDirection::Destruction),
        ledger("credit.initial", LedgerDirection::Creation),
    ]);
    for (unit, decimals) in [("fuel", 0), ("credit", 3)] {
        facts.push(FactPayload::LedgerUnitDefined {
            unit: unit.to_string(),
            designation: format!("unit.{unit}"),
            decimals,
            reason: common::reason(),
        });
    }
    facts.push(market_support::flight_convention(common::reason()));
    facts.push(market_support::credit_convention(common::reason()));
    for good in GOODS.into_iter().chain([OTHER_UNIT_GOOD]) {
        let unit = if good == OTHER_UNIT_GOOD {
            "unit.other"
        } else {
            UNIT
        };
        facts.push(FactPayload::MarketGoodDefined {
            good,
            designation: format!("good.{good}"),
            unit: unit.to_string(),
            freight_tariff: 1_000,
            reason: common::reason(),
        });
    }
    facts.extend([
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
        property("container_capacity", UNIT, Aggregation::Minimum, false),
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
    ]);
    facts.push(system(
        DRIVE,
        &[
            ("mass", DRY_MASS - 4_500),
            ("thrust", setup.thrust),
            ("exhaust_velocity", 1_000_000),
            ("fuel_capacity", TANK),
        ],
    ));
    facts.push(module(
        HOLD,
        &[("mass", 3_500), ("container_capacity", CAPACITY)],
    ));
    facts.extend([A, B, C, UNATTACHED, NO_ACCOUNT].map(place));
    for (station, name) in [
        (A, "mars"),
        (B, "deimos"),
        (C, "phobos"),
        (NO_ACCOUNT, "phobos"),
    ] {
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
        place: id(A),
        reason: common::reason(),
    });
    accept(&mut kernel, facts);
    let mut types = market_support::types();
    types.extend(market_support::cargo_types());
    types.extend(market_support::credit_types());
    types.extend(market_support::flight_types());
    types.extend(market_support::supply_types());
    let mut rules = market_support::rules();
    rules.extend(market_support::supply_rules());
    kernel
        .record_rules(0, types, rules)
        .expect("admitted batch");
    accept(
        &mut kernel,
        vec![FactPayload::FlightLimitDefined {
            max_acceleration: LIMIT,
            reason: common::reason(),
        }],
    );
    if let Owner::Organisation(organization) = carrier_owner {
        accept(
            &mut kernel,
            vec![FactPayload::OrganizationDeclared {
                organization,
                name: "carrier owner".to_string(),
                organization_type: "test".to_string(),
            }],
        );
    }
    register_owned(&mut kernel, CARRIER, A, &[DRIVE, HOLD], carrier_owner);
    register(&mut kernel, BARE_VESSEL, A, &[DRIVE]);
    for line in &setup.lines {
        declare(&mut kernel, 0, line).expect("a line");
    }
    let hold = i64::try_from(100 * CARRIER + 2).unwrap();
    for container in CONTAINERS {
        let values = [("container", container), ("hold_module", hold)];
        send(&mut kernel, 0, "cargo.container.declared", &values).expect("declared");
    }
    let accounts = [
        (A, setup.balances[0]),
        (B, setup.balances[1]),
        (C, 0),
        (UNATTACHED, 0),
    ];
    for (station, balance) in accounts {
        let values = [("station", station), ("initial_balance", balance)];
        send(&mut kernel, 0, "credit.account.opened", &values).expect("opened");
    }
    let values = [
        ("vessel_id", i64::try_from(CARRIER).unwrap()),
        ("quantity", setup.fuel),
    ];
    send(&mut kernel, 0, "vessel.tank.filled", &values).expect("filled");
    kernel
}

pub fn declare_service(
    kernel: &mut Kernel,
    tick: u64,
    vessel: u64,
    stations: [i64; 2],
    acceleration: i64,
    handling_ms: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", i64::try_from(vessel).unwrap()),
        ("first_station", stations[0]),
        ("second_station", stations[1]),
        ("acceleration", acceleration),
        ("handling_ms", handling_ms),
    ];
    send(kernel, tick, "supply.service.declared", &values)
}

/// The bare world with the service of the carrier between A and B.
pub fn world(setup: &Setup) -> Kernel {
    let mut kernel = bare_world(setup);
    declare_service(&mut kernel, 0, CARRIER, [A, B], LIMIT, setup.handling_ms).expect("declared");
    kernel
}

/// A declared fact of the log: its tick, its type and its fields.
pub type Entry = (u64, String, BTreeMap<String, i64>);

/// The declared facts of the log whose type starts with one of `prefixes`.
pub fn entries(kernel: &Kernel, prefixes: &[&str]) -> Vec<Entry> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if prefixes.iter().any(|p| d.fact.name.starts_with(p)) => {
                Some((fact.tick(), d.fact.name.clone(), d.fields.clone()))
            }
            _ => None,
        })
        .collect()
}

/// Tick and fields of each fact of a type.
pub fn facts(kernel: &Kernel, name: &str) -> Vec<(u64, BTreeMap<String, i64>)> {
    entries(kernel, &[name])
        .into_iter()
        .filter(|entry| entry.1 == name)
        .map(|entry| (entry.0, entry.2))
        .collect()
}

pub fn declared(fact: &Fact) -> Option<(&str, &BTreeMap<String, i64>)> {
    match fact.payload() {
        FactPayload::Declared(d) => Some((d.fact.name.as_str(), &d.fields)),
        _ => None,
    }
}

pub fn berth(kernel: &Kernel) -> Option<i64> {
    match kernel.vessel_state(EntityId(CARRIER)).expect("a vessel") {
        VesselState::Moored { station } => Some(i64::try_from(station.0).unwrap()),
        _ => None,
    }
}

/// What the containers of the carrier hold, all goods together.
pub fn carried(kernel: &Kernel) -> i64 {
    CONTAINERS
        .iter()
        .filter_map(|number| kernel.cargo_container(id(*number))?.content())
        .map(|content| content.quantity)
        .sum()
}

pub fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let sample = philox4x64_10([i, 0, 0, 0], [seed, 21])[0];
    low + i64::try_from(sample % u64::try_from(high - low + 1).unwrap()).unwrap()
}
