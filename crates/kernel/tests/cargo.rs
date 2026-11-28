//! Technical guarantees of `specs/noyau/cargaison.md`, section 6, CG-T02 to CG-T10; the other
//! criteria belong to the loader. CG-T09 is carried by the frozen reference hashes
//! (`live_state_reference.rs`, `canonical_reference.rs`), which this component leaves unchanged;
//! the part of CG-T02 that reads the state bytes is a unit test of the component. Models,
//! properties and values are those of the tests.

mod common;
mod market_support;

use std::collections::BTreeMap;

use kernel::{
    AdmissionCause, Aggregation, CargoContent, CargoError, ComponentSpec, DefinitionError,
    EntityId, FactPayload, Kernel, Market, Owner, PlannedEquipment, PlannedSystem, RuleDefinition,
    SubmitError, SystemSpec, TypeRef, philox4x64_10,
};
use market_support::{Line, TICK_MS, declare, fields, inject, market};

const MASS: &str = "test_mass";
const PUSH: &str = "test_push";
const SPEED: &str = "test_speed";
const REACH: &str = "test_reach";
/// The two names the component reads (CG-I8).
const SLOTS: &str = "container_slots";
const CAPACITY: &str = "container_capacity";
const UNIT: &str = "unit.test";

const HOLD: &str = "test_hold";
const ENGINE: &str = "test_engine";
const SMALL_ENGINE: &str = "test_small_engine";
/// Declares nothing, not even the required property.
const BARE: &str = "test_bare";

// Apart from the identifiers of the containers, which start at 1.
const OWNER: EntityId = EntityId(5_001);
const PORTS: [EntityId; 2] = [EntityId(5_002), EntityId(5_003)];
const CATEGORY: &str = "test_fitting";
const GOODS: [i64; 2] = [1, 2];
/// A good counted in another unit than the capacity of a hold.
const OTHER_UNIT_GOOD: i64 = 3;
const SLOT_COUNT: i64 = 3;
const HOLD_CAPACITY: i64 = 500;

fn record(kernel: &mut Kernel, fact: FactPayload) -> Result<(), SubmitError> {
    kernel.record_world_fact(1, fact).map(drop)
}

fn accept(kernel: &mut Kernel, facts: Vec<FactPayload>) {
    for fact in facts {
        record(kernel, fact).expect("an accepted fact");
    }
}

fn property(id: &str, aggregation: Aggregation, required: bool) -> FactPayload {
    FactPayload::PropertyDefined {
        property: id.to_string(),
        designation: format!("property.{id}"),
        unit: UNIT.to_string(),
        aggregation,
        required,
        reason: common::reason(),
    }
}

fn model(id: &str) -> FactPayload {
    FactPayload::EquipmentModelDefined {
        equipment_model: id.to_string(),
        designation: format!("equipment.{id}"),
        system_category: CATEGORY.to_string(),
        initial_state: "test_state".to_string(),
        reason: common::reason(),
    }
}

fn value(model: &str, property: &str, value: i64) -> FactPayload {
    FactPayload::EquipmentPropertyDeclared {
        equipment_model: model.to_string(),
        property: property.to_string(),
        value,
        reason: common::reason(),
    }
}

fn place(id: EntityId) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: id,
        enclosing_place: None,
        name: Some(format!("place {}", id.0)),
        reason: common::reason(),
    }
}

fn good(good: i64, unit: &str) -> FactPayload {
    FactPayload::MarketGoodDefined {
        good,
        designation: format!("good.{good}"),
        unit: unit.to_string(),
        reason: common::reason(),
    }
}

/// Properties, models and values, a character and the two ports.
fn definitions() -> Vec<FactPayload> {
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
fn world_with(rules: Vec<RuleDefinition>) -> Kernel {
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

fn world() -> Kernel {
    world_with(market_support::rules())
}

/// Registers vessel `id`, berthed at `port`, with `modules`; its components are numbered from
/// `100 * id` in the order given.
fn register(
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

fn container(kernel: &mut Kernel, tick: u64, id: i64, hold: EntityId) -> Result<(), SubmitError> {
    let hold = i64::try_from(hold.0).expect("small");
    let values = [("container", id), ("hold_component", hold)];
    inject(kernel, tick, "cargo.container.declared", fields(&values)).map(drop)
}

/// A loading or an unloading, as `(container, station, good, quantity)`.
type Movement = (i64, i64, i64, i64);

fn movement(kernel: &mut Kernel, tick: u64, name: &str, m: Movement) -> Result<(), SubmitError> {
    let values = [
        ("container", m.0),
        ("station", m.1),
        ("good", m.2),
        ("quantity", m.3),
    ];
    inject(kernel, tick, name, fields(&values)).map(drop)
}

fn load(kernel: &mut Kernel, tick: u64, m: Movement) -> Result<(), SubmitError> {
    movement(kernel, tick, "cargo.container.loaded", m)
}

fn unload(kernel: &mut Kernel, tick: u64, m: Movement) -> Result<(), SubmitError> {
    movement(kernel, tick, "cargo.container.unloaded", m)
}

fn line(station: i64, good: i64, initial_stock: i64) -> Line {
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

const PORT_A: i64 = 5_002;
const PORT_B: i64 = 5_003;

/// CG-T02, CG-I4: one component more or less changes the sum with nothing else written; the
/// query writes no fact and leaves the state as it was.
#[test]
fn cg_t02_a_component_more_or_less_changes_the_sum_without_any_other_write() {
    let mut kernel = world();
    register(&mut kernel, 10, PORTS[0], &[(ENGINE, 2), (HOLD, 1)]);
    register(&mut kernel, 11, PORTS[0], &[(ENGINE, 1), (HOLD, 1)]);
    let before = kernel.fact_log().clone();
    assert_eq!(kernel.vessel_property(EntityId(10), MASS), Ok(110));
    assert_eq!(kernel.vessel_property(EntityId(11), MASS), Ok(70));
    assert_eq!(kernel.vessel_property(EntityId(10), PUSH), Ok(1_400));
    assert_eq!(kernel.vessel_property(EntityId(11), PUSH), Ok(700));
    assert_eq!(kernel.fact_log(), &before);
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// Section 3.3: the smallest and the largest declared value, over the components that declare
/// the property.
#[test]
fn a_minimum_and_a_maximum_read_only_the_components_that_declare_them() {
    let mut kernel = world();
    let modules = [(HOLD, 1), (ENGINE, 1), (SMALL_ENGINE, 1)];
    register(&mut kernel, 10, PORTS[0], &modules);
    assert_eq!(kernel.vessel_property(EntityId(10), SPEED), Ok(60));
    assert_eq!(kernel.vessel_property(EntityId(10), REACH), Ok(90));
}

/// CG-T03.
#[test]
fn cg_t03_each_query_refusal() {
    let mut kernel = world();
    register(&mut kernel, 10, PORTS[0], &[(HOLD, 1), (BARE, 1)]);
    register(&mut kernel, 11, PORTS[0], &[]);
    accept(
        &mut kernel,
        vec![model("test_giant"), value("test_giant", PUSH, i64::MAX)],
    );
    register(&mut kernel, 12, PORTS[0], &[("test_giant", 2)]);
    let ask = |vessel, property| {
        kernel
            .vessel_property(EntityId(vessel), property)
            .map_err(CargoError::code)
    };
    assert_eq!(ask(10, "test_unknown"), Err("property_unknown"));
    assert_eq!(ask(99, MASS), Err("property_unknown_vessel"));
    assert_eq!(ask(10, PUSH), Err("vessel_property_absent"));
    assert_eq!(ask(11, MASS), Err("vessel_property_absent"));
    assert_eq!(ask(10, MASS), Err("vessel_property_incomplete"));
    assert_eq!(ask(12, PUSH), Err("depassement"));
}

fn sample(seed: u64, i: u64) -> u64 {
    philox4x64_10([i, 0, 0, 0], [seed, 11])[0]
}

fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    low + i64::try_from(sample(seed, i) % u64::try_from(high - low + 1).unwrap()).unwrap()
}

/// Two vessels, one per port, four lines whose goods are produced and consumed, then random
/// container declarations, loadings and unloadings between deadlines. The refused attempts are
/// part of the draw.
fn random_run(seed: u64, last: u64) -> (Kernel, [EntityId; 2], Vec<Line>) {
    let mut kernel = world();
    let first = register(&mut kernel, 10, PORTS[0], &[(HOLD, 1)])[0];
    let second = register(&mut kernel, 11, PORTS[1], &[(HOLD, 1)])[0];
    let holds = [first, second];
    let mut lines = Vec::new();
    for (i, (station, good)) in [PORT_A, PORT_B]
        .into_iter()
        .flat_map(|s| GOODS.map(|g| (s, g)))
        .enumerate()
    {
        let i = u64::try_from(i).unwrap();
        let drawn = Line {
            production: between(seed, 100 + i, 0, 300),
            reference_demand: between(seed, 200 + i, 0, 300),
            demand_sensitivity: between(seed, 300 + i, 0, 500),
            price_sensitivity: between(seed, 400 + i, 0, 500),
            coverage: 4,
            ..line(station, good, between(seed, 500 + i, 0, 2_000))
        };
        declare(&mut kernel, 1, &drawn).expect("accepted line");
        lines.push(drawn);
    }
    for tick in 2..=last {
        let draw = |i, low, high| between(seed, 1_000 * tick + i, low, high);
        for turn in 0..4 {
            let base = 10 * turn;
            // Containers 1 to 8: more than the six the two holds admit.
            let id = draw(base, 1, 8);
            let attempt = match draw(base + 1, 0, 4) {
                0 => {
                    let hold = holds[usize::from(draw(base + 2, 0, 1) == 1)];
                    container(&mut kernel, tick, id, hold)
                }
                1 | 2 => {
                    let m = (
                        id,
                        draw(base + 3, PORT_A, PORT_B),
                        draw(base + 4, GOODS[0], GOODS[1]),
                        draw(base + 5, -1, HOLD_CAPACITY + 1),
                    );
                    load(&mut kernel, tick, m)
                }
                _ => {
                    let held = kernel
                        .cargo_container(EntityId(id.unsigned_abs()))
                        .and_then(|c| c.content);
                    let (good, quantity) = held.map_or((GOODS[0], 1), |c| (c.good, c.quantity));
                    // Sometimes one unit too many.
                    let extra = i64::from(draw(base + 6, 0, 9) == 0);
                    let station = draw(base + 7, PORT_A, PORT_B);
                    unload(&mut kernel, tick, (id, station, good, quantity + extra))
                }
            };
            assert!(
                matches!(attempt, Ok(()) | Err(SubmitError::Cargo(_))),
                "seed {seed}, tick {tick}: {attempt:?}"
            );
        }
        let reactions = kernel.advance_to(tick).expect("advance");
        assert!(reactions.refusals.is_empty(), "{reactions:?}");
    }
    (kernel, holds, lines)
}

/// CG-T04 (CG-I1) and CG-T05 (CG-I2, CG-I3): after every fact of a random run, the books of
/// each good balance and no container nor hold leaves its bounds.
#[test]
fn cg_t04_and_t05_the_books_balance_and_the_bounds_hold_after_every_fact() {
    let (mut loadings, mut unloadings, mut full_holds) = (0, 0, 0);
    for seed in 0..10 {
        let (kernel, holds, lines) = random_run(seed, 120);
        let mut state = Market::default();
        // Containers, by identifier, as the facts of the log say.
        let mut containers: BTreeMap<i64, (i64, Option<CargoContent>)> = BTreeMap::new();
        let mut books: BTreeMap<i64, i64> = BTreeMap::new();
        for line in &lines {
            *books.entry(line.good).or_default() += line.initial_stock;
        }
        let mut declared = 0;
        for fact in kernel.fact_log().iter() {
            kernel::RegionState::apply(&mut state, fact).expect("replayable");
            let FactPayload::Declared(payload) = fact.payload() else {
                continue;
            };
            let f = &payload.fields;
            match payload.fact.name.as_str() {
                "market.line.declared" => declared += 1,
                "market.flows.applied" => {
                    *books.get_mut(&f["good"]).unwrap() += f["produced"] - f["consumed"];
                }
                "cargo.container.declared" => {
                    let before = containers.insert(f["container"], (f["hold_component"], None));
                    assert!(before.is_none(), "declared twice");
                }
                "cargo.container.loaded" => {
                    let held = &mut containers.get_mut(&f["container"]).unwrap().1;
                    assert!(held.is_none(), "loaded while full");
                    assert!((1..=HOLD_CAPACITY).contains(&f["quantity"]));
                    *held = Some(CargoContent {
                        good: f["good"],
                        quantity: f["quantity"],
                    });
                    loadings += 1;
                }
                "cargo.container.unloaded" => {
                    let held = containers.get_mut(&f["container"]).unwrap().1.take();
                    let named = CargoContent {
                        good: f["good"],
                        quantity: f["quantity"],
                    };
                    assert_eq!(held, Some(named));
                    unloadings += 1;
                }
                _ => {}
            }
            for hold in holds {
                let hold = i64::try_from(hold.0).unwrap();
                let carried = containers.values().filter(|c| c.0 == hold).count();
                assert!(i64::try_from(carried).unwrap() <= SLOT_COUNT);
            }
            if declared < lines.len() {
                continue;
            }
            for (good, expected) in &books {
                let in_stations: i64 = [PORT_A, PORT_B]
                    .iter()
                    .map(|station| {
                        let stock = state.line(*station, *good).unwrap().stock;
                        assert!(stock >= 0);
                        stock
                    })
                    .sum();
                let in_containers: i64 = containers
                    .values()
                    .filter_map(|c| c.1)
                    .filter(|c| c.good == *good)
                    .map(|c| c.quantity)
                    .sum();
                let held = in_stations + in_containers;
                assert_eq!(held, *expected, "seed {seed}, fact {}", fact.id());
            }
        }
        for (id, (hold, content)) in &containers {
            let found = kernel
                .cargo_container(EntityId(id.unsigned_abs()))
                .expect("declared");
            assert_eq!(found.hold.0, hold.unsigned_abs());
            assert_eq!(found.content, *content);
        }
        for hold in holds {
            let carried = kernel.containers_in(hold).count();
            full_holds += usize::from(i64::try_from(carried).unwrap() == SLOT_COUNT);
        }
        assert_eq!(market(&kernel), state);
        assert_eq!(kernel.check_live_state(), Ok(()));
    }
    // The runs exercise what they check.
    assert!(loadings > 100, "{loadings} loadings");
    assert!(unloadings > 50, "{unloadings} unloadings");
    assert!(full_holds >= 10, "{full_holds} full holds");
}

fn assert_refused(
    kernel: &mut Kernel,
    code: &str,
    write: impl FnOnce(&mut Kernel) -> Result<(), SubmitError>,
) {
    let before = kernel.fact_log().clone();
    let found = match write(kernel).expect_err(code) {
        SubmitError::Cargo(error) => error.code(),
        SubmitError::Definition(DefinitionError::Cargo(error)) => error.code(),
        other => panic!("{code}: {other:?}"),
    };
    assert_eq!(found, code);
    assert_eq!(kernel.fact_log(), &before, "{code}");
    assert_eq!(kernel.check_live_state(), Ok(()), "{code}");
}

/// CG-T06 (CG-I6, section 3.5).
#[test]
fn cg_t06_each_refused_fact_leaves_the_log_and_the_state_unchanged() {
    let mut kernel = world();
    let parts = register(&mut kernel, 10, PORTS[0], &[(HOLD, 1), (ENGINE, 1)]);
    let (hold, engine) = (parts[0], parts[1]);
    declare(&mut kernel, 1, &line(PORT_A, GOODS[0], 1_000)).unwrap();
    declare(&mut kernel, 1, &line(PORT_A, OTHER_UNIT_GOOD, 1_000)).unwrap();
    declare(&mut kernel, 1, &line(PORT_B, GOODS[0], 1_000)).unwrap();
    container(&mut kernel, 1, 1, hold).unwrap();
    container(&mut kernel, 1, 2, hold).unwrap();
    load(&mut kernel, 1, (2, PORT_A, GOODS[0], 100)).unwrap();
    let definitions: [(&str, FactPayload); 5] = [
        ("property_exists", property(MASS, Aggregation::Sum, true)),
        ("property_unknown", value(HOLD, "test_unknown", 1)),
        ("property_unknown_model", value("test_unknown", MASS, 1)),
        ("property_value_exists", value(HOLD, MASS, 31)),
        ("property_bad_value", value(BARE, MASS, 0)),
    ];
    for (code, fact) in definitions {
        assert_refused(&mut kernel, code, |k| record(k, fact));
    }
    assert_refused(&mut kernel, "property_bad_value", |k| {
        record(k, value(BARE, MASS, -1))
    });
    // An identifier taken by another entity or by another container.
    for taken in [i64::try_from(OWNER.0).unwrap(), 1] {
        assert_refused(&mut kernel, "cargo_container_exists", |k| {
            container(k, 1, taken, hold)
        });
    }
    assert_refused(&mut kernel, "depassement", |k| container(k, 1, -1, hold));
    assert_refused(&mut kernel, "cargo_unknown_hold", |k| {
        container(k, 1, 3, EntityId(9_999))
    });
    assert_refused(&mut kernel, "cargo_not_a_hold", |k| {
        container(k, 1, 3, engine)
    });
    container(&mut kernel, 1, 3, hold).unwrap();
    assert_refused(&mut kernel, "cargo_hold_full", |k| container(k, 1, 4, hold));
    let loadings: [(&str, Movement); 8] = [
        ("cargo_unknown_container", (9, PORT_A, GOODS[0], 1)),
        ("cargo_not_docked", (1, PORT_B, GOODS[0], 1)),
        ("market_unknown_line", (1, PORT_A, GOODS[1], 1)),
        ("cargo_container_not_empty", (2, PORT_A, GOODS[0], 1)),
        ("cargo_bad_quantity", (1, PORT_A, GOODS[0], 0)),
        ("cargo_bad_quantity", (1, PORT_A, GOODS[0], -1)),
        (
            "cargo_bad_quantity",
            (1, PORT_A, GOODS[0], HOLD_CAPACITY + 1),
        ),
        ("cargo_unit_mismatch", (1, PORT_A, OTHER_UNIT_GOOD, 1)),
    ];
    for (code, m) in loadings {
        assert_refused(&mut kernel, code, |k| load(k, 1, m));
    }
    let unloadings: [(&str, Movement); 6] = [
        ("cargo_unknown_container", (9, PORT_A, GOODS[0], 100)),
        ("cargo_not_docked", (2, PORT_B, GOODS[0], 100)),
        ("market_unknown_line", (2, PORT_A, GOODS[1], 100)),
        ("cargo_content_mismatch", (1, PORT_A, GOODS[0], 100)),
        ("cargo_content_mismatch", (2, PORT_A, OTHER_UNIT_GOOD, 100)),
        ("cargo_content_mismatch", (2, PORT_A, GOODS[0], 99)),
    ];
    for (code, m) in unloadings {
        assert_refused(&mut kernel, code, |k| unload(k, 1, m));
    }
    // A stock below the quantity asked.
    let mut poor = world();
    let hold = register(&mut poor, 10, PORTS[0], &[(HOLD, 1)])[0];
    declare(&mut poor, 1, &line(PORT_A, GOODS[0], 5)).unwrap();
    container(&mut poor, 1, 1, hold).unwrap();
    assert_refused(&mut poor, "cargo_stock_insufficient", |k| {
        load(k, 1, (1, PORT_A, GOODS[0], 6))
    });
    // A stock that production filled to the largest integer takes nothing back.
    let mut rich = world();
    let hold = register(&mut rich, 10, PORTS[0], &[(HOLD, 1)])[0];
    let brim = Line {
        production: 100,
        ..line(PORT_A, GOODS[0], i64::MAX)
    };
    declare(&mut rich, 1, &brim).unwrap();
    container(&mut rich, 1, 1, hold).unwrap();
    load(&mut rich, 1, (1, PORT_A, GOODS[0], 100)).unwrap();
    rich.advance_to(4).unwrap();
    assert_eq!(
        market(&rich).line(PORT_A, GOODS[0]).unwrap().stock,
        i64::MAX
    );
    assert_refused(&mut rich, "depassement", |k| {
        unload(k, 4, (1, PORT_A, GOODS[0], 100))
    });
}

/// CG-T07 (CG-I5).
#[test]
fn cg_t07_replay_and_snapshot_give_the_same_contents_and_the_same_next_fact() {
    for seed in 0..5 {
        let (mut kernel, holds, _) = random_run(seed, 60);
        let snapshot = kernel.snapshot(60).expect("taken");
        // Movements after the snapshot: the restart replays them.
        for id in 1..=8 {
            let held = kernel.cargo_container(EntityId(id)).and_then(|c| c.content);
            let id = i64::try_from(id).unwrap();
            for station in [PORT_A, PORT_B] {
                // The port where the vessel is not berthed refuses.
                let _ = match held {
                    Some(c) => unload(&mut kernel, 61, (id, station, c.good, c.quantity)),
                    None => load(&mut kernel, 61, (id, station, GOODS[0], 1)),
                };
            }
        }
        assert_eq!(kernel.check_live_state(), Ok(()));
        let log = kernel.fact_log().clone();
        let head = log.head();
        let mut restored = Kernel::restore(&snapshot, log, head).expect("restored");
        assert_eq!(restored.check_live_state(), Ok(()));
        let contents = |k: &Kernel| {
            holds.map(|hold| {
                k.containers_in(hold)
                    .map(|id| (id, *k.cargo_container(id).expect("carried")))
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(contents(&restored), contents(&kernel), "seed {seed}");
        let [first, second] = [&mut kernel, &mut restored].map(|k| {
            let (id, held) = contents(k)[0][0];
            let id = i64::try_from(id.0).unwrap();
            let outcome = match held.content {
                Some(c) => unload(k, 62, (id, PORT_A, c.good, c.quantity)),
                None => load(k, 62, (id, PORT_A, GOODS[0], 1)),
            };
            (outcome, k.fact_log().iter().next_back().cloned())
        });
        assert_eq!(first, second, "seed {seed}");
        let [a, b] = [kernel, restored].map(|mut k| k.snapshot(63).expect("taken").state_hash());
        assert_eq!(a, b, "seed {seed}");
    }
}

/// CG-T08 (section 3.6).
#[test]
fn cg_t08_the_deadline_after_a_loading_starts_from_the_reduced_stock() {
    let mut kernel = world();
    let hold = register(&mut kernel, 10, PORTS[0], &[(HOLD, 1)])[0];
    let selling = Line {
        production: 20,
        reference_demand: 50,
        ..line(PORT_A, GOODS[0], 1_000)
    };
    declare(&mut kernel, 1, &selling).unwrap();
    container(&mut kernel, 1, 1, hold).unwrap();
    load(&mut kernel, 2, (1, PORT_A, GOODS[0], 300)).unwrap();
    kernel.advance_to(4).unwrap();
    let flows = market_support::facts_of(&kernel, "market.flows.applied")
        .next()
        .expect("a deadline");
    assert_eq!(flows["opening_stock"], 700);
    assert_eq!(market(&kernel).line(PORT_A, GOODS[0]).unwrap().stock, 670);
}

/// Section 3.4: no rule moves goods yet, so none may emit a cargo fact.
#[test]
fn a_rule_that_emits_a_cargo_fact_is_refused_at_admission() {
    let mut kernel = world_with(Vec::new());
    let type_ref = |name: &str| TypeRef {
        name: name.to_string(),
        version: 1,
    };
    for emitted in [
        "cargo.container.declared",
        "cargo.container.loaded",
        "cargo.container.unloaded",
    ] {
        let mut definition = market_support::rules().remove(0);
        definition.key = "test_cargo".to_string();
        definition.emissions[0].fact = type_ref(emitted);
        let before = kernel.fact_log().clone();
        let refused = kernel
            .record_rules(2, Vec::new(), vec![definition])
            .expect_err("refused");
        let SubmitError::Admission(error) = refused else {
            panic!("{emitted}: {refused:?}");
        };
        assert_eq!(error.cause, AdmissionCause::UnhandledType, "{emitted}");
        assert_eq!(kernel.fact_log(), &before);
    }
}

/// CG-T10 (CG-I8): no property nor equipment model of the game catalogue is named in the kernel,
/// apart from the two properties of a hold.
#[test]
fn cg_t10_no_property_nor_model_of_the_game_catalogue_is_a_literal_of_the_kernel() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let identifiers = |file: &str| -> Vec<String> {
        let path = root.join("../../data/catalogue").join(file);
        let text = std::fs::read_to_string(&path).expect("readable catalogue file");
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON rows");
        rows.iter()
            .map(|row| row["id"].as_str().expect("an identifier").to_string())
            .collect()
    };
    let mut ids = identifiers("propriete.json");
    assert!(ids.len() >= 6, "the guard must know the properties");
    ids.extend(identifiers("modele_d_equipement.json"));
    ids.retain(|id| id != SLOTS && id != CAPACITY);
    let mut sources = 0;
    for entry in std::fs::read_dir(root.join("src")).expect("src is readable") {
        let path = entry.expect("an entry").path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        sources += 1;
        let text = std::fs::read_to_string(&path).expect("readable source");
        let code = &text[..text.find("#[cfg(test)]").unwrap_or(text.len())];
        for line in code.lines() {
            let line = line.split("//").next().unwrap_or("");
            for literal in line.split('"').skip(1).step_by(2) {
                let literal = literal.to_string();
                assert!(!ids.contains(&literal), "{}: {literal}", path.display());
            }
        }
    }
    assert!(sources > 10);
}
