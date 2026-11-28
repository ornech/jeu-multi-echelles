//! A world with holds, containers and ports, for the technical guarantees of the cargo and of
//! the credits. Models, properties and values are those of the tests.

#![allow(dead_code)]

use kernel::{
    Aggregation, ComponentSpec, EntityId, FactPayload, Kernel, Owner, PlannedEquipment,
    PlannedSystem, RuleDefinition, SubmitError, SystemSpec, philox4x64_10,
};

use crate::common;
use crate::market_support::{self, Line, TICK_MS, fields, inject};

pub const MASS: &str = "test_mass";
pub const PUSH: &str = "test_push";
pub const SPEED: &str = "test_speed";
pub const REACH: &str = "test_reach";
/// The two names the component reads (CG-I8).
pub const SLOTS: &str = "container_slots";
pub const CAPACITY: &str = "container_capacity";
pub const UNIT: &str = "unit.test";

pub const HOLD: &str = "test_hold";
pub const ENGINE: &str = "test_engine";
pub const SMALL_ENGINE: &str = "test_small_engine";
/// Declares nothing, not even the required property.
pub const BARE: &str = "test_bare";

// Apart from the identifiers of the containers, which start at 1.
pub const OWNER: EntityId = EntityId(5_001);
pub const PORTS: [EntityId; 2] = [EntityId(5_002), EntityId(5_003)];
pub const CATEGORY: &str = "test_fitting";
pub const GOODS: [i64; 2] = [1, 2];
/// A good counted in another unit than the capacity of a hold.
pub const OTHER_UNIT_GOOD: i64 = 3;
pub const SLOT_COUNT: i64 = 3;
pub const HOLD_CAPACITY: i64 = 500;

pub fn record(kernel: &mut Kernel, fact: FactPayload) -> Result<(), SubmitError> {
    kernel.record_world_fact(1, fact).map(drop)
}

pub fn accept(kernel: &mut Kernel, facts: Vec<FactPayload>) {
    for fact in facts {
        record(kernel, fact).expect("an accepted fact");
    }
}

pub fn property(id: &str, aggregation: Aggregation, required: bool) -> FactPayload {
    FactPayload::PropertyDefined {
        property: id.to_string(),
        designation: format!("property.{id}"),
        unit: UNIT.to_string(),
        aggregation,
        required,
        reason: common::reason(),
    }
}

pub fn model(id: &str) -> FactPayload {
    FactPayload::EquipmentModelDefined {
        equipment_model: id.to_string(),
        designation: format!("equipment.{id}"),
        system_category: CATEGORY.to_string(),
        initial_state: "test_state".to_string(),
        reason: common::reason(),
    }
}

pub fn value(model: &str, property: &str, value: i64) -> FactPayload {
    FactPayload::EquipmentPropertyDeclared {
        equipment_model: model.to_string(),
        property: property.to_string(),
        value,
        reason: common::reason(),
    }
}

pub fn place(id: EntityId) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: id,
        enclosing_place: None,
        name: Some(format!("place {}", id.0)),
        reason: common::reason(),
    }
}

pub fn good(good: i64, unit: &str) -> FactPayload {
    FactPayload::MarketGoodDefined {
        good,
        designation: format!("good.{good}"),
        unit: unit.to_string(),
        reason: common::reason(),
    }
}

/// Properties, models and values, a character and the two ports.
pub fn definitions() -> Vec<FactPayload> {
    vec![
        property(MASS, Aggregation::Sum, true),
        property(PUSH, Aggregation::Sum, false),
        property(SPEED, Aggregation::Minimum, false),
        property(REACH, Aggregation::Maximum, false),
        property(SLOTS, Aggregation::Sum, false),
        property(CAPACITY, Aggregation::Minimum, false),
        model(HOLD),
        model(ENGINE),
        model(SMALL_ENGINE),
        model(BARE),
        value(HOLD, MASS, 30),
        value(HOLD, SLOTS, SLOT_COUNT),
        value(HOLD, CAPACITY, HOLD_CAPACITY),
        value(ENGINE, MASS, 40),
        value(ENGINE, PUSH, 700),
        value(ENGINE, SPEED, 90),
        value(ENGINE, REACH, 90),
        value(SMALL_ENGINE, MASS, 10),
        value(SMALL_ENGINE, PUSH, 100),
        value(SMALL_ENGINE, SPEED, 60),
        value(SMALL_ENGINE, REACH, 60),
        good(GOODS[0], UNIT),
        good(GOODS[1], UNIT),
        good(OTHER_UNIT_GOOD, "unit.other"),
        place(PORTS[0]),
        place(PORTS[1]),
        FactPayload::CharacterCreationCompleted {
            character: OWNER,
            name: "owner".to_string(),
            place: PORTS[0],
            reason: common::reason(),
        },
    ]
}

/// A kernel with the market and cargo types, `rules` and the definitions of the tests.
pub fn world_with(rules: Vec<RuleDefinition>) -> Kernel {
    let mut kernel = common::kernel_with_catalog();
    for id in market_support::REASONS {
        let reason = FactPayload::LedgerReasonDefined {
            ledger_reason: id.to_string(),
            designation: format!("ledger_reason.{id}"),
            direction: market_support::direction_of(id),
            reason: common::reason(),
        };
        accept(&mut kernel, vec![reason]);
    }
    accept(&mut kernel, definitions());
    let mut types = market_support::types();
    types.extend(market_support::cargo_types());
    kernel
        .record_rules(1, types, rules)
        .expect("admitted batch");
    kernel
}

pub fn world() -> Kernel {
    world_with(market_support::rules())
}

/// Registers vessel `id`, berthed at `port`, with `modules`; its components are numbered from
/// `100 * id` in the order given.
pub fn register(
    kernel: &mut Kernel,
    id: u64,
    port: EntityId,
    modules: &[(&str, u32)],
) -> Vec<EntityId> {
    let planned = vec![PlannedSystem {
        category: CATEGORY.to_string(),
        equipment: modules
            .iter()
            .map(|(model, quantity)| PlannedEquipment {
                equipment_model: (*model).to_string(),
                quantity: *quantity,
            })
            .collect(),
    }];
    let vessel_type = format!("test_type.{id}");
    let mut next = 100 * id;
    let components: Vec<ComponentSpec> = modules
        .iter()
        .flat_map(|(model, quantity)| (0..*quantity).map(move |_| *model))
        .map(|model| {
            next += 1;
            ComponentSpec {
                component: EntityId(next),
                equipment_model: model.to_string(),
                state: "test_state".to_string(),
            }
        })
        .collect();
    let ids = components.iter().map(|c| c.component).collect();
    let hull_place = EntityId(100 * id + 99);
    accept(
        kernel,
        vec![
            FactPayload::VesselTypeDefined {
                vessel_type: vessel_type.clone(),
                designation: format!("vessel.{id}"),
                planned_systems: planned,
                reason: common::reason(),
            },
            place(hull_place),
            FactPayload::VesselRegistrationCompleted {
                vessel: EntityId(id),
                owner: Owner::Character(OWNER),
                vessel_type,
                place: hull_place,
                moored_at: port,
                permanent_identity: format!("PI-{id}"),
                name: format!("vessel {id}"),
                flag: "reference_flag".to_string(),
                systems: vec![SystemSpec {
                    system: EntityId(100 * id + 98),
                    category: CATEGORY.to_string(),
                    components,
                }],
                reason: common::reason(),
            },
        ],
    );
    ids
}

pub fn container(
    kernel: &mut Kernel,
    tick: u64,
    id: i64,
    hold: EntityId,
) -> Result<(), SubmitError> {
    let hold = i64::try_from(hold.0).expect("small");
    let values = [("container", id), ("hold_component", hold)];
    inject(kernel, tick, "cargo.container.declared", fields(&values)).map(drop)
}

/// A loading or an unloading, as `(container, station, good, quantity)`.
pub type Movement = (i64, i64, i64, i64);

pub fn movement(
    kernel: &mut Kernel,
    tick: u64,
    name: &str,
    m: Movement,
) -> Result<(), SubmitError> {
    let values = [
        ("container", m.0),
        ("station", m.1),
        ("good", m.2),
        ("quantity", m.3),
    ];
    inject(kernel, tick, name, fields(&values)).map(drop)
}

pub fn load(kernel: &mut Kernel, tick: u64, m: Movement) -> Result<(), SubmitError> {
    movement(kernel, tick, "cargo.container.loaded", m)
}

pub fn unload(kernel: &mut Kernel, tick: u64, m: Movement) -> Result<(), SubmitError> {
    movement(kernel, tick, "cargo.container.unloaded", m)
}

pub fn line(station: i64, good: i64, initial_stock: i64) -> Line {
    Line {
        station,
        good,
        initial_stock,
        initial_price: 1_000,
        production: 0,
        period_ms: 4 * TICK_MS,
        first_deadline_ms: 4 * TICK_MS,
        reference_demand: 0,
        reference_price: 1_000,
        demand_sensitivity: 0,
        coverage: 1,
        price_sensitivity: 0,
    }
}

pub const PORT_A: i64 = 5_002;
pub const PORT_B: i64 = 5_003;

pub fn sample(seed: u64, i: u64) -> u64 {
    philox4x64_10([i, 0, 0, 0], [seed, 11])[0]
}

pub fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    low + i64::try_from(sample(seed, i) % u64::try_from(high - low + 1).unwrap()).unwrap()
}
