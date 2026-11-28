//! Technical guarantees of `specs/noyau/vol-et-carburant.md`, section 6, FL-T02 to FL-T11,
//! FL-T14 and FL-T15, and BL-T05 to BL-T07 of `specs/noyau/trajectoire-a-bascule-libre.md`.
//! FL-T01 and FL-T13 belong to the loader, and FL-T12 is carried by the
//! frozen reference hashes (`live_state_reference.rs`, `canonical_reference.rs`), which this
//! component leaves unchanged. The vessel has the masses of the control values (section 3.5 of
//! the trajectory); stations and quantities are those of the tests.

mod common;
mod market_support;

use std::collections::BTreeMap;

use kernel::{
    AdmissionCause, Aggregation, ComponentSpec, DefinitionError, Emitter, EntityId, FactPayload,
    FlightError, Kernel, LedgerDirection, Owner, PlannedEquipment, PlannedSystem, RegionState,
    Replay, SubmitError, SystemSpec, TypeRef, VesselState, philox4x64_10,
};
use market_support::{FLIGHT_CONVENTION, Line, TICK_MS, declare, fields, inject};

/// A good counted like the capacity of a hold.
const GOOD: i64 = 1;
const UNIT: &str = "unit.test";
const OWNER: EntityId = EntityId(5_001);
const B1: i64 = 5_002;
const P1: i64 = 5_003;
/// A station on a third body.
const R1: i64 = 5_004;
/// A station carried by no body.
const NOWHERE: i64 = 5_005;
const STATIONS: [i64; 3] = [B1, P1, R1];
const AUBE: u64 = 5;

/// Carries mass, thrust, exhaust velocity and tank.
const DRIVE: &str = "test_drive";
const HOLD: &str = "test_hold";
/// A vessel with it only can be pushed by nothing.
const HULL: &str = "test_hull";

const TANK: i64 = 24_000;
const THRUST: i64 = 1_216_440;
const DRY_MASS: i64 = 60_000;
const CONTAINER: i64 = 10_000;
const LIMIT: i64 = 9_810;

/// What a world of the tests is made of.
#[derive(Clone, Copy)]
struct Setup {
    /// `None` defines no flight limit.
    limit: Option<i64>,
    fuel_unit: bool,
    /// Directions of `fuel.initial`, `fuel.refuel` and `fuel.burn`.
    reasons: [LedgerDirection; 3],
    capacity_unit: &'static str,
    tank: i64,
    thrust: i64,
    exhaust: i64,
}

const SETUP: Setup = Setup {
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

fn accept(kernel: &mut Kernel, facts: Vec<FactPayload>) {
    for fact in facts {
        kernel.record_world_fact(0, fact).expect("an accepted fact");
    }
}

fn id(number: i64) -> EntityId {
    EntityId(number.unsigned_abs())
}

fn place(station: i64) -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: id(station),
        enclosing_place: None,
        name: Some(format!("place {station}")),
        reason: common::reason(),
    }
}

fn body(name: &str, orbit: Option<(i64, i64, i64)>) -> FactPayload {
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

fn model(name: &str, values: &[(&str, i64)]) -> Vec<FactPayload> {
    let definition = FactPayload::EquipmentModelDefined {
        equipment_model: name.to_string(),
        designation: format!("equipment.{name}"),
        system_category: "test_fitting".to_string(),
        initial_state: "test_state".to_string(),
        reason: common::reason(),
    };
    let declared = values
        .iter()
        .map(|(property, value)| FactPayload::EquipmentPropertyDeclared {
            equipment_model: name.to_string(),
            property: (*property).to_string(),
            value: *value,
            reason: common::reason(),
        });
    std::iter::once(definition).chain(declared).collect()
}

fn limit(max_acceleration: i64) -> FactPayload {
    FactPayload::FlightLimitDefined {
        max_acceleration,
        reason: common::reason(),
    }
}

/// Bodies, stations, models, the fuel and the types, all at tick 0; no vessel.
fn world_of(setup: Setup) -> Kernel {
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
fn register(kernel: &mut Kernel, vessel: u64, station: i64, models: &[&str]) {
    let vessel_type = format!("test_type.{vessel}");
    let components = models
        .iter()
        .zip(1..)
        .map(|(model, rank)| ComponentSpec {
            component: EntityId(100 * vessel + rank),
            equipment_model: (*model).to_string(),
            state: "test_state".to_string(),
        })
        .collect();
    let hull = EntityId(100 * vessel + 99);
    accept(
        kernel,
        vec![
            FactPayload::VesselTypeDefined {
                vessel_type: vessel_type.clone(),
                designation: format!("vessel.{vessel}"),
                planned_systems: vec![PlannedSystem {
                    category: "test_fitting".to_string(),
                    equipment: models
                        .iter()
                        .map(|model| PlannedEquipment {
                            equipment_model: (*model).to_string(),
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
                vessel_type,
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
fn world() -> Kernel {
    let mut kernel = world_of(SETUP);
    register(&mut kernel, AUBE, B1, &[DRIVE, HOLD]);
    kernel
}

fn send(
    kernel: &mut Kernel,
    tick: u64,
    name: &str,
    values: &[(&str, i64)],
) -> Result<(), SubmitError> {
    inject(kernel, tick, name, fields(values)).map(drop)
}

fn fill(kernel: &mut Kernel, tick: u64, vessel: u64, quantity: i64) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", i64::try_from(vessel).unwrap()),
        ("quantity", quantity),
    ];
    send(kernel, tick, "vessel.tank.filled", &values)
}

fn refuel(
    kernel: &mut Kernel,
    tick: u64,
    vessel: u64,
    station: i64,
    quantity: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", i64::try_from(vessel).unwrap()),
        ("station", station),
        ("quantity", quantity),
    ];
    send(kernel, tick, "vessel.refuel.completed", &values)
}

fn program(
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

/// Loads `containers` full containers into the hold of a vessel at B1.
fn load(kernel: &mut Kernel, vessel: u64, containers: i64) {
    let line = Line {
        station: B1,
        good: GOOD,
        initial_stock: 4 * CONTAINER,
        initial_price: 1_000,
        production: 0,
        period_ms: TICK_MS,
        first_deadline_ms: 1_000_000 * TICK_MS,
        reference_demand: 1,
        reference_price: 1_000,
        demand_sensitivity: 0,
        coverage: 1,
        price_sensitivity: 0,
    };
    declare(kernel, 0, &line).expect("a line");
    for rank in 1..=containers {
        let container = 9_000 + rank;
        let hold = i64::try_from(100 * vessel + 2).unwrap();
        let values = [("container", container), ("hold_component", hold)];
        send(kernel, 0, "cargo.container.declared", &values).expect("declared");
        let values = [
            ("container", container),
            ("station", B1),
            ("good", GOOD),
            ("quantity", CONTAINER),
        ];
        send(kernel, 0, "cargo.container.loaded", &values).expect("loaded");
    }
}

fn facts(kernel: &Kernel, name: &str) -> Vec<(u64, BTreeMap<String, i64>)> {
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

fn only(kernel: &Kernel, name: &str) -> (u64, BTreeMap<String, i64>) {
    let found = facts(kernel, name);
    assert_eq!(found.len(), 1, "{name}: {found:?}");
    found.into_iter().next().unwrap()
}

fn close(what: &str, found: i64, expected: i64, tolerance: i64) {
    assert!(
        (found - expected).abs() <= tolerance,
        "{what}: {found}, expected {expected} within {tolerance}"
    );
}

fn fuel(kernel: &Kernel, vessel: u64, time_ms: i64) -> i64 {
    kernel
        .fuel_on_board(EntityId(vessel), time_ms)
        .expect("fuel on board")
}

fn state(kernel: &Kernel, vessel: u64) -> VesselState {
    kernel.vessel_state(EntityId(vessel)).expect("a vessel")
}

fn position(kernel: &Kernel, vessel: u64, time_ms: i64) -> (i64, i64) {
    let point = kernel
        .vessel_position(EntityId(vessel), time_ms)
        .expect("a position");
    (point.x_m, point.y_m)
}

fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let sample = philox4x64_10([i, 0, 0, 0], [seed, 14])[0];
    low + i64::try_from(sample % u64::try_from(high - low + 1).unwrap()).unwrap()
}

const FLIGHT_MS: i64 = 3_600_665;

/// BL-T05, which holds the control values of FL-T02: the six flight cases, within the
/// precision of section 3.4 of the trajectory.
#[test]
fn bl_t05_fl_t02_the_control_values_are_found_again() {
    // Fuel on board, containers loaded, fuel burned on arrival.
    for (on_board, containers, burned) in
        [(24_000, 0, 2_916), (24_000, 4, 4_304), (2_158, 0, 2_158)]
    {
        let mut kernel = world();
        load(&mut kernel, AUBE, containers);
        fill(&mut kernel, 0, AUBE, on_board).expect("filled");
        program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
        kernel.advance_to(61).expect("advanced");
        let (tick, arrival) = only(&kernel, "vessel.flight.arrived");
        assert_eq!(tick, 61);
        close("arrival", arrival["arrived_at"], FLIGHT_MS, 20);
        close("burned", arrival["burned"], burned, 1);
        assert!(arrival["burned"] <= on_board);
    }
    // Fuel on board, time of exhaustion, speed there in m/s.
    for (on_board, dry_at, speed) in [
        (2_130, 3_556_004, 1_783),
        (2_000, 3_342_490, 1_358),
        (1_000, 1_684_944, 16_052),
    ] {
        let mut kernel = world();
        fill(&mut kernel, 0, AUBE, on_board).expect("filled");
        program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
        kernel.advance_to(61).expect("advanced");
        assert!(facts(&kernel, "vessel.flight.arrived").is_empty());
        let (_, dry) = only(&kernel, "vessel.flight.exhausted");
        close("dry", dry["dry_at"], dry_at, 20);
        assert_eq!(dry["burned"], on_board);
        let squared = dry["velocity_x"].pow(2) + dry["velocity_y"].pow(2);
        close("speed", squared.isqrt(), speed * 1_000, 1_000);
    }
    let mut kernel = world();
    fill(&mut kernel, 0, AUBE, 24_000).expect("filled");
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    close(
        "in flight",
        24_000 - fuel(&kernel, AUBE, 1_800_000),
        1_471,
        1,
    );
    close(
        "tick 60",
        24_000 - fuel(&kernel, AUBE, 60 * TICK_MS),
        2_915,
        1,
    );
    let mut kernel = world();
    fill(&mut kernel, 0, AUBE, 1_000).expect("filled");
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    kernel.advance_to(29).expect("advanced");
    let (tick, dry) = only(&kernel, "vessel.flight.exhausted");
    assert_eq!(tick, 29);
    for (name, expected) in [("x", -11_085_316), ("y", -112_147)] {
        close(name, dry[name], expected, 500);
    }
    for (name, expected) in [("velocity_x", 13_066_564), ("velocity_y", 9_323_258)] {
        close(name, dry[name], expected, 1_000);
    }
    // An hour later: the errors on the position and the speed have grown.
    let (x, y) = position(&kernel, AUBE, 5_284_944);
    close("x later", x, 35_954_316, 5_000);
    close("y later", y, 33_451_583, 5_000);
}

/// CN-T02 (specs/noyau/colonie-et-navette.md, section 2): from the surface of a central body
/// to a moon and back.
#[test]
fn cn_t02_a_flight_leaves_the_surface_docks_on_the_moon_and_comes_back() {
    let surface = 5_006;
    let mut kernel = world_of(SETUP);
    accept(
        &mut kernel,
        vec![
            place(surface),
            FactPayload::PlaceBodyDeclared {
                place: id(surface),
                body: "mars".to_string(),
            },
        ],
    );
    register(&mut kernel, AUBE, surface, &[DRIVE, HOLD]);
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    program(&mut kernel, 0, AUBE, B1, LIMIT).expect("programmed");
    // 3 100 440 ms of flight end during tick 52.
    kernel.advance_to(52).expect("advanced");
    assert_eq!(
        state(&kernel, AUBE),
        VesselState::Moored { station: id(B1) }
    );
    program(&mut kernel, 52, AUBE, surface, LIMIT).expect("programmed back");
    kernel.advance_to(104).expect("advanced");
    assert_eq!(
        state(&kernel, AUBE),
        VesselState::Moored {
            station: id(surface)
        }
    );
    let arrivals = facts(&kernel, "vessel.flight.arrived");
    assert_eq!(arrivals.len(), 2, "{arrivals:?}");
    for (_, arrival) in arrivals {
        assert!(arrival["burned"] > 0 && arrival["burned"] < TANK);
    }
}

/// FL-T03: on random departures, the fuel burned grows with time and stays within the tank.
#[test]
fn fl_t03_the_fuel_burned_grows_and_stays_within_the_tank() {
    let (mut arrived, mut dry) = (0, 0);
    for seed in 0..120 {
        let mut kernel = world();
        let on_board = between(seed, 0, 1, if seed % 2 == 0 { TANK } else { 3_000 });
        fill(&mut kernel, 0, AUBE, on_board).expect("filled");
        let acceleration = between(seed, 1, 981, LIMIT);
        let destination = if seed % 3 == 0 { R1 } else { P1 };
        program(&mut kernel, 0, AUBE, destination, acceleration).expect("programmed");
        let mut before = on_board;
        let (mut time, mut step) = (0, 0);
        while time < 40_000_000 {
            let left = fuel(&kernel, AUBE, time);
            assert!(left <= before && left >= 0, "seed {seed}, time {time}");
            before = left;
            step += 1;
            time += between(seed, 1 + step, 1, 400_000);
        }
        // Far beyond the end, a query is brought back to it.
        let at_end = fuel(&kernel, AUBE, 1_000_000_000);
        assert!(at_end <= before && at_end >= 0, "seed {seed}");
        assert!(on_board - at_end <= DRY_MASS + on_board, "seed {seed}");
        kernel.advance_to(2_000_000).expect("advanced");
        let ends = [
            facts(&kernel, "vessel.flight.arrived"),
            facts(&kernel, "vessel.flight.exhausted"),
        ];
        assert_eq!(ends[0].len() + ends[1].len(), 1, "seed {seed}");
        arrived += ends[0].len();
        dry += ends[1].len();
        let burned = ends.concat()[0].1["burned"];
        assert_eq!(burned, on_board - at_end, "seed {seed}");
    }
    assert!(arrived > 20 && dry > 20, "{arrived} arrivals, {dry} dry");
}

const FLEET: [u64; 4] = [11, 12, 13, 14];

#[derive(Default)]
struct Tally {
    departures: usize,
    arrivals: usize,
    exhaustions: usize,
    refused: usize,
}

/// A fleet, then random refuels, programmings and time passing; refused attempts are part of
/// the draw.
fn random_run(seed: u64, attempts: u64, check: &mut impl FnMut(&Kernel, u64)) -> (Kernel, u64) {
    let mut kernel = world_of(SETUP);
    for vessel in FLEET {
        register(&mut kernel, vessel, B1, &[DRIVE]);
    }
    for vessel in FLEET {
        let quantity = between(seed, vessel, 0, 6_000);
        fill(&mut kernel, 0, vessel, quantity).expect("filled");
    }
    let mut tick = 0;
    for i in 0..attempts {
        let draw = |k: u64, low, high| between(seed, 100 + 8 * i + k, low, high);
        let vessel = FLEET[usize::try_from(draw(0, 0, 3)).unwrap()];
        tick += u64::try_from(draw(1, 0, 25)).unwrap();
        kernel.advance_to(tick).expect("advanced");
        let station = match kernel.moored_at(EntityId(vessel)) {
            Some(berth) if draw(2, 0, 9) > 0 => i64::try_from(berth.0).unwrap(),
            _ => STATIONS[usize::try_from(draw(3, 0, 2)).unwrap()],
        };
        let before = kernel.fact_log().len();
        let outcome = if draw(4, 0, 2) == 0 {
            refuel(&mut kernel, tick, vessel, station, draw(5, -1, 9_000))
        } else {
            let destination = STATIONS[usize::try_from(draw(6, 0, 2)).unwrap()];
            program(
                &mut kernel,
                tick,
                vessel,
                destination,
                draw(7, 200, LIMIT + 100),
            )
        };
        if outcome.is_err() {
            assert_eq!(kernel.fact_log().len(), before);
        }
        check(&kernel, tick);
    }
    (kernel, tick)
}

/// FL-T04 and FL-T05 (FL-I1 to FL-I4): after every attempt, each vessel balances its fuel,
/// stays within its tank, stands in one state, and each departure has one end at most.
#[test]
fn fl_t04_and_t05_fuel_balances_and_each_departure_has_one_end() {
    let mut tally = Tally::default();
    for seed in 0..12 {
        let (mut kernel, last) = random_run(seed, 150, &mut |kernel, tick| {
            check_fleet(kernel, tick);
        });
        let end = last + 10_000;
        kernel.advance_to(end).expect("advanced");
        let counted = check_fleet(&kernel, end);
        tally.departures += counted.departures;
        tally.arrivals += counted.arrivals;
        tally.exhaustions += counted.exhaustions;
        tally.refused += counted.refused;
        // Long after the last departure, nothing is still flying.
        assert_eq!(
            counted.departures,
            counted.arrivals + counted.exhaustions,
            "seed {seed}"
        );
        assert_eq!(kernel.check_live_state(), Ok(()), "seed {seed}");
    }
    // The runs exercise what they check.
    assert!(tally.departures > 150, "{} departures", tally.departures);
    assert!(tally.arrivals > 50, "{} arrivals", tally.arrivals);
    assert!(tally.exhaustions > 10, "{} exhaustions", tally.exhaustions);
}

/// What the log says of each vessel, compared with what the kernel answers.
fn check_fleet(kernel: &Kernel, tick: u64) -> Tally {
    let mut tally = Tally::default();
    for vessel in FLEET {
        let number = i64::try_from(vessel).unwrap();
        let mut held = 0;
        // The state the facts give: moored, flying since a time, or adrift.
        let mut berth = Some(B1);
        let mut flying: Option<i64> = None;
        let mut adrift = false;
        for fact in kernel.fact_log().iter() {
            let FactPayload::Declared(d) = fact.payload() else {
                continue;
            };
            if d.fields.get("vessel_id") != Some(&number) {
                continue;
            }
            match d.fact.name.as_str() {
                "vessel.tank.filled" | "vessel.refuel.completed" => {
                    assert!(flying.is_none() && !adrift, "refuel away from a berth");
                    held += d.fields["quantity"];
                }
                "vessel.destination.programmed" => {
                    assert!(flying.is_none(), "programmed in flight");
                    if berth.is_some() && held > 0 {
                        berth = None;
                        flying = Some(i64::try_from(fact.tick()).unwrap() * TICK_MS);
                        tally.departures += 1;
                    }
                }
                "vessel.flight.arrived" => {
                    assert!(flying.take().is_some(), "an arrival without departure");
                    held -= d.fields["burned"];
                    berth = Some(-1);
                    tally.arrivals += 1;
                }
                "vessel.flight.exhausted" => {
                    assert!(flying.take().is_some(), "an exhaustion without departure");
                    held -= d.fields["burned"];
                    assert_eq!(held, 0, "an exhaustion leaves nothing");
                    adrift = true;
                    tally.exhaustions += 1;
                }
                "vessel.docking.completed" => {
                    assert_eq!(berth.replace(d.fields["station"]), Some(-1));
                }
                other => panic!("{other}"),
            }
            assert!((0..=TANK).contains(&held), "vessel {vessel}: {held}");
        }
        let now = i64::try_from(tick).unwrap() * TICK_MS;
        let answered = state(kernel, vessel);
        let moored = kernel.moored_at(EntityId(vessel));
        match answered {
            VesselState::Moored { station } => {
                assert_eq!(
                    (berth, flying, adrift),
                    (moored_number(moored), None, false)
                );
                assert_eq!(moored, Some(station));
                assert_eq!(fuel(kernel, vessel, now), held);
            }
            VesselState::InFlight { .. } => {
                assert_eq!((berth, adrift, moored), (None, false, None));
                let departure = flying.expect("a departure");
                assert_eq!(fuel(kernel, vessel, departure), held);
                assert!((0..=held).contains(&fuel(kernel, vessel, now.max(departure))));
            }
            VesselState::Adrift => {
                assert_eq!((berth, flying, adrift, moored), (None, None, true, None));
                assert_eq!(fuel(kernel, vessel, now), 0);
            }
            // The engine docks in the tick of the arrival.
            VesselState::Approaching { .. } => panic!("vessel {vessel} left approaching"),
        }
    }
    tally
}

fn moored_number(berth: Option<EntityId>) -> Option<i64> {
    berth.map(|station| i64::try_from(station.0).unwrap())
}

/// The fact is refused with `code`, and neither the log nor the state changes.
fn assert_refused(
    kernel: &mut Kernel,
    tick: u64,
    code: &str,
    attempt: impl FnOnce(&mut Kernel) -> Result<(), SubmitError>,
) {
    kernel.advance_to(tick).expect("advanced");
    let log = kernel.fact_log().clone();
    let before = kernel.clone().snapshot(tick).expect("taken").state_hash();
    let found = match attempt(kernel).expect_err("refused") {
        SubmitError::Flight(error) => error.code(),
        other => panic!("{code}: {other:?}"),
    };
    assert_eq!(found, code);
    assert_eq!(kernel.fact_log(), &log, "{code}");
    let after = kernel.clone().snapshot(tick).expect("taken").state_hash();
    assert_eq!(after, before, "{code}");
}

/// FL-T06: the largest acceleration is accepted and a millimetre above refused, empty as
/// loaded, whether the limit or the thrust bounds it.
#[test]
fn fl_t06_the_largest_acceleration_is_the_limit_or_the_thrust() {
    let (mut by_limit, mut by_thrust) = (0, 0);
    for seed in 0..60 {
        let setup = Setup {
            limit: Some(if seed % 2 == 0 { LIMIT } else { 30_000 }),
            ..SETUP
        };
        let mut kernel = world_of(setup);
        register(&mut kernel, AUBE, B1, &[DRIVE, HOLD]);
        let containers = between(seed, 0, 0, 4);
        load(&mut kernel, AUBE, containers);
        let on_board = if seed % 5 == 0 {
            0
        } else {
            between(seed, 1, 1, TANK)
        };
        fill(&mut kernel, 0, AUBE, on_board).expect("filled");
        let mass = DRY_MASS + containers * CONTAINER + on_board;
        let pushed = THRUST * 1_000 / mass;
        let largest = pushed.min(setup.limit.unwrap());
        by_limit += usize::from(largest < pushed);
        by_thrust += usize::from(largest == pushed);
        assert_refused(&mut kernel, 0, "flight_acceleration_too_high", |k| {
            program(k, 0, AUBE, P1, largest + 1)
        });
        program(&mut kernel, 0, AUBE, P1, largest).expect("the largest acceleration");
    }
    assert!(by_limit > 10 && by_thrust > 10, "{by_limit} {by_thrust}");
}

/// FL-T07: a flight starts at its origin and ends at its destination; past an exhaustion the
/// vessel moves at a constant velocity.
#[test]
fn fl_t07_a_flight_joins_its_stations_and_a_dry_vessel_goes_straight_on() {
    for seed in 0..20 {
        let mut kernel = world();
        // Vessels that stay put give the position of the stations.
        register(&mut kernel, 21, B1, &[DRIVE]);
        register(&mut kernel, 22, P1, &[DRIVE]);
        fill(&mut kernel, 0, AUBE, TANK).expect("filled");
        let departure = u64::try_from(between(seed, 0, 0, 3_000)).unwrap();
        let acceleration = between(seed, 1, 500, LIMIT);
        program(&mut kernel, departure, AUBE, P1, acceleration).expect("programmed");
        let start = i64::try_from(departure).unwrap() * TICK_MS;
        let origin = position(&kernel, 21, start);
        assert_eq!(position(&kernel, AUBE, start), origin);
        let mut flight = kernel.clone();
        flight.advance_to(departure + 5_000).expect("advanced");
        let end = only(&flight, "vessel.flight.arrived").1["arrived_at"];
        let target = position(&kernel, 22, end);
        let found = position(&kernel, AUBE, end);
        close("x", found.0, target.0, 1);
        close("y", found.1, target.1, 1);

        let mut kernel = world();
        fill(&mut kernel, 0, AUBE, between(seed, 2, 1, 900)).expect("filled");
        program(&mut kernel, departure, AUBE, P1, LIMIT).expect("programmed");
        kernel.advance_to(departure + 200).expect("advanced");
        let (_, dry) = only(&kernel, "vessel.flight.exhausted");
        let at = |time| position(&kernel, AUBE, time);
        let later = i64::try_from(departure + 200).unwrap() * TICK_MS;
        for time in [dry["dry_at"], later, later + 7_777_777] {
            let elapsed = i128::from(time - dry["dry_at"]);
            let moved = |start: i64, velocity: i64| {
                start + i64::try_from(i128::from(velocity) * elapsed / 1_000_000).unwrap()
            };
            let expected = (
                moved(dry["x"], dry["velocity_x"]),
                moved(dry["y"], dry["velocity_y"]),
            );
            let found = at(time);
            close("x adrift", found.0, expected.0, 1);
            close("y adrift", found.1, expected.1, 1);
        }
        assert_eq!(
            kernel.vessel_position(EntityId(AUBE), dry["dry_at"] - 1),
            Err(FlightError::BadTime)
        );
    }
}

/// FL-T08: the end of a flight is written at the first tick that reaches it, after the station
/// deadlines of that tick and by vessel; the docking follows in the same tick.
#[test]
fn fl_t08_flight_facts_follow_the_deadlines_of_their_tick() {
    let mut kernel = world();
    register(&mut kernel, 31, B1, &[DRIVE]);
    // A deadline at the tick of the arrivals, 61.
    let line = Line {
        station: P1,
        good: GOOD,
        initial_stock: 100,
        initial_price: 1_000,
        production: 1,
        period_ms: 61 * TICK_MS,
        first_deadline_ms: 61 * TICK_MS,
        reference_demand: 0,
        reference_price: 1_000,
        demand_sensitivity: 0,
        coverage: 1,
        price_sensitivity: 0,
    };
    declare(&mut kernel, 0, &line).expect("a line");
    for vessel in [31, AUBE] {
        fill(&mut kernel, 0, vessel, TANK).expect("filled");
    }
    // The vessel of the higher identifier leaves first.
    for vessel in [31, AUBE] {
        program(&mut kernel, 0, vessel, P1, LIMIT).expect("programmed");
    }
    kernel.advance_to(60).expect("advanced");
    assert!(facts(&kernel, "vessel.flight.arrived").is_empty());
    let before = kernel.fact_log().len();
    kernel.advance_to(61).expect("advanced");
    let written: Vec<(String, u64, Option<i64>)> = kernel
        .fact_log()
        .iter()
        .skip(before)
        .map(|fact| {
            let vessel = match fact.payload() {
                FactPayload::Declared(d) => d.fields.get("vessel_id").copied(),
                _ => None,
            };
            (fact.fact_type().to_string(), fact.tick(), vessel)
        })
        .collect();
    assert!(written.iter().all(|(_, tick, _)| *tick == 61));
    let market = written
        .iter()
        .take_while(|(name, ..)| name.starts_with("market."))
        .count();
    assert!(market > 0, "{written:?}");
    let flights: Vec<_> = written[market..]
        .iter()
        .map(|(name, _, vessel)| (name.as_str(), vessel.unwrap()))
        .collect();
    assert_eq!(
        flights,
        [
            ("vessel.flight.arrived", 5),
            ("vessel.docking.completed", 5),
            ("vessel.flight.arrived", 31),
            ("vessel.docking.completed", 31),
        ]
    );
    // The arrival is caused by the programming, the docking by the arrival.
    let log: Vec<_> = kernel.fact_log().iter().collect();
    let cause = |name: &str| {
        let fact = log.iter().find(|f| f.fact_type() == name).unwrap();
        let cause = fact.causation().expect("a cause");
        log.iter().find(|f| f.id() == cause).unwrap().fact_type()
    };
    assert_eq!(
        cause("vessel.flight.arrived"),
        "vessel.destination.programmed"
    );
    assert_eq!(cause("vessel.docking.completed"), "vessel.flight.arrived");

    // A flight shorter than a tick ends at the next one.
    let mut kernel = world_of(Setup {
        limit: Some(100_000_000),
        thrust: 10_000_000_000,
        exhaust: 1_000_000_000,
        ..SETUP
    });
    register(&mut kernel, AUBE, B1, &[DRIVE]);
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    program(&mut kernel, 7, AUBE, P1, 100_000_000).expect("programmed");
    kernel.advance_to(7).expect("advanced");
    assert!(matches!(state(&kernel, AUBE), VesselState::InFlight { .. }));
    kernel.advance_to(8).expect("advanced");
    let (tick, arrival) = only(&kernel, "vessel.flight.arrived");
    assert_eq!(tick, 8);
    assert!(arrival["arrived_at"] < 8 * TICK_MS);
}

/// FL-T09: every refusal of a flight limit.
#[test]
fn fl_t09_a_second_or_empty_limit_is_refused() {
    let refusal = |kernel: &mut Kernel, max| {
        let log = kernel.fact_log().clone();
        let code = match kernel.record_world_fact(0, limit(max)) {
            Err(SubmitError::Definition(DefinitionError::Flight(error))) => error.code(),
            Err(other) => panic!("{max}: {other:?}"),
            Ok(_) => panic!("{max}: accepted"),
        };
        assert_eq!(kernel.fact_log(), &log);
        code
    };
    assert_eq!(refusal(&mut world(), LIMIT), "flight_limit_exists");
    let mut kernel = world_of(Setup {
        limit: None,
        ..SETUP
    });
    for max in [0, -1] {
        assert_eq!(refusal(&mut kernel, max), "flight_bad_limit");
    }
}

/// FL-T09: every refusal of the fillings and refuels.
#[test]
fn fl_t09_each_refused_filling_or_refuel_changes_nothing() {
    let mut kernel = world();
    for vessel in [999, B1.unsigned_abs()] {
        assert_refused(&mut kernel, 0, "flight_unknown_vessel", |k| {
            fill(k, 0, vessel, 1)
        });
        assert_refused(&mut kernel, 0, "flight_unknown_vessel", |k| {
            refuel(k, 0, vessel, B1, 1)
        });
    }
    for quantity in [-1, TANK + 1] {
        assert_refused(&mut kernel, 0, "flight_bad_quantity", |k| {
            fill(k, 0, AUBE, quantity)
        });
    }
    fill(&mut kernel, 0, AUBE, 100).expect("filled");
    assert_refused(&mut kernel, 0, "flight_tank_exists", |k| {
        fill(k, 0, AUBE, 1)
    });
    for quantity in [0, -1, TANK - 99] {
        assert_refused(&mut kernel, 0, "flight_bad_quantity", |k| {
            refuel(k, 0, AUBE, B1, quantity)
        });
    }
    for station in [P1, -1] {
        assert_refused(&mut kernel, 0, "flight_not_moored_here", |k| {
            refuel(k, 0, AUBE, station, 1)
        });
    }
    refuel(&mut kernel, 0, AUBE, B1, TANK - 100).expect("up to the capacity");
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    assert_refused(&mut kernel, 1, "flight_not_moored_here", |k| {
        refuel(k, 1, AUBE, B1, 1)
    });

    let mut kernel = world_of(Setup {
        fuel_unit: false,
        ..SETUP
    });
    register(&mut kernel, AUBE, B1, &[DRIVE]);
    assert_refused(&mut kernel, 0, "flight_unit_undefined", |k| {
        fill(k, 0, AUBE, 1)
    });
    assert_refused(&mut kernel, 0, "flight_unit_undefined", |k| {
        refuel(k, 0, AUBE, B1, 1)
    });

    use LedgerDirection::{Creation, Destruction};
    for (reasons, wrong) in [
        ([Destruction, Creation, Destruction], 0),
        ([Creation, Destruction, Destruction], 1),
        ([Creation, Creation, Creation], 2),
    ] {
        let mut kernel = world_of(Setup { reasons, ..SETUP });
        register(&mut kernel, AUBE, B1, &[DRIVE]);
        assert_refused(&mut kernel, 0, "unknown_reason", |k| match wrong {
            0 => fill(k, 0, AUBE, 1),
            1 => refuel(k, 0, AUBE, B1, 1),
            _ => program(k, 0, AUBE, P1, LIMIT),
        });
    }

    // Two tanks whose sum no integer holds.
    let mut kernel = world_of(Setup {
        tank: i64::MAX,
        ..SETUP
    });
    for vessel in [AUBE, 6] {
        register(&mut kernel, vessel, B1, &[DRIVE]);
    }
    fill(&mut kernel, 0, AUBE, i64::MAX).expect("filled");
    assert_refused(&mut kernel, 0, "depassement", |k| fill(k, 0, 6, 1));
}

/// FL-T09: every refusal of a programming and of the queries.
#[test]
fn fl_t09_each_refused_programming_or_query_changes_nothing() {
    let mut kernel = world();
    register(&mut kernel, 41, B1, &[HULL]);
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    assert_refused(&mut kernel, 0, "flight_unknown_vessel", |k| {
        program(k, 0, 999, P1, 1)
    });
    for acceleration in [0, -5] {
        assert_refused(&mut kernel, 0, "flight_bad_acceleration", |k| {
            program(k, 0, AUBE, P1, acceleration)
        });
    }
    // The refusals of the trip estimate and of a vessel property.
    for (destination, code) in [
        (B1, "travel_same_body"),
        (NOWHERE, "travel_unattached_place"),
        (999, "space_unknown_place"),
        (-1, "space_unknown_place"),
    ] {
        assert_refused(&mut kernel, 0, code, |k| {
            program(k, 0, AUBE, destination, 1)
        });
    }
    assert_refused(&mut kernel, 0, "vessel_property_absent", |k| {
        program(k, 0, 41, P1, 1)
    });
    program(&mut kernel, 3, AUBE, P1, LIMIT).expect("programmed");
    assert_refused(&mut kernel, 4, "flight_not_moored", |k| {
        program(k, 4, AUBE, B1, LIMIT)
    });
    let aube = EntityId(AUBE);
    let early = 3 * TICK_MS - 1;
    assert_eq!(kernel.fuel_on_board(aube, early), Err(FlightError::BadTime));
    assert_eq!(
        kernel.vessel_position(aube, early),
        Err(FlightError::BadTime)
    );
    let unknown = EntityId(999);
    let refused = Err(FlightError::UnknownVessel);
    assert_eq!(kernel.vessel_state(unknown).map(drop), refused);
    assert_eq!(kernel.programmed_destination(unknown).map(drop), refused);
    assert_eq!(kernel.fuel_on_board(unknown, 0).map(drop), refused);
    assert_eq!(kernel.vessel_position(unknown, 0).map(drop), refused);

    let mut kernel = world_of(Setup {
        limit: None,
        ..SETUP
    });
    register(&mut kernel, AUBE, B1, &[DRIVE]);
    assert_refused(&mut kernel, 0, "flight_limit_undefined", |k| {
        program(k, 0, AUBE, P1, 1)
    });
    let mut kernel = world_of(Setup {
        capacity_unit: "unit.other",
        ..SETUP
    });
    register(&mut kernel, AUBE, B1, &[DRIVE, HOLD]);
    assert_refused(&mut kernel, 0, "flight_unit_mismatch", |k| {
        program(k, 0, AUBE, P1, 1)
    });
}

/// Section 3.3: the facts of the engine are not injected, and no rule emits a flight fact.
#[test]
fn flight_facts_come_from_the_engine_or_a_source_only() {
    let mut kernel = world();
    for name in [
        "vessel.flight.arrived",
        "vessel.flight.exhausted",
        "vessel.docking.completed",
    ] {
        let log = kernel.fact_log().clone();
        let fact = TypeRef {
            name: name.to_string(),
            version: 1,
        };
        let refused = kernel.inject_source_fact(0, Emitter::WorldEngine, fact, BTreeMap::new());
        assert_eq!(refused.map(drop), Err(SubmitError::EmitterNotAllowed));
        assert_eq!(kernel.fact_log(), &log);
    }
    for fact in market_support::flight_types() {
        let mut definition = market_support::rules().remove(0);
        definition.key = "test_flight".to_string();
        definition.emissions[0].fact = TypeRef {
            name: fact.name.clone(),
            version: fact.version,
        };
        let refused = kernel
            .record_rules(0, Vec::new(), vec![definition])
            .expect_err("refused");
        let SubmitError::Admission(error) = refused else {
            panic!("{refused:?}");
        };
        assert_eq!(error.cause, AdmissionCause::UnhandledType);
    }
}

/// What the queries answer about the fleet at a tick.
fn answers(kernel: &Kernel, tick: u64) -> Vec<String> {
    let time = i64::try_from(tick).unwrap() * TICK_MS;
    FLEET
        .iter()
        .map(|vessel| {
            let id = EntityId(*vessel);
            format!(
                "{:?} {:?} {:?} {:?}",
                kernel.vessel_state(id),
                kernel.programmed_destination(id),
                kernel.fuel_on_board(id, time),
                kernel.vessel_position(id, time),
            )
        })
        .collect()
}

/// FL-T10 (FL-I5): a replay of the log and a restart from a snapshot taken in flight give the
/// same facts, those of the engine included.
#[test]
fn fl_t10_replay_and_snapshot_give_the_same_flights() {
    let mut in_flight = 0;
    for seed in 0..6 {
        let (mut kernel, tick) = random_run(seed, 40, &mut |_, _| {});
        in_flight += FLEET
            .iter()
            .filter(|v| matches!(state(&kernel, **v), VesselState::InFlight { .. }))
            .count();
        assert_eq!(kernel.check_live_state(), Ok(()));
        let snapshot = kernel.snapshot(tick).expect("taken");
        let log = kernel.fact_log().clone();
        // Restarted at once, or after facts the restart has to replay.
        let mut at_once = Kernel::restore(&snapshot, log.clone(), log.head()).expect("restored");
        kernel.advance_to(tick + 30).expect("advanced");
        let later = kernel.fact_log().clone();
        let mut after = Kernel::restore(&snapshot, later.clone(), later.head()).expect("restored");
        for k in [&mut at_once, &mut after, &mut kernel] {
            k.advance_to(tick + 10_000).expect("advanced");
            assert_eq!(k.check_live_state(), Ok(()));
        }
        for restored in [&at_once, &after] {
            assert_eq!(restored.fact_log(), kernel.fact_log(), "seed {seed}");
            assert_eq!(
                answers(restored, tick + 10_000),
                answers(&kernel, tick + 10_000),
                "seed {seed}"
            );
        }
        let [a, b, c] = [kernel, at_once, after]
            .map(|mut k| k.snapshot(tick + 10_000).expect("taken").state_hash());
        assert_eq!((a, b), (c, a), "seed {seed}");
    }
    assert!(in_flight > 3, "{in_flight} vessels in flight at a snapshot");
}

/// FL-T11 (FL-I6): queries change neither the log nor the state.
#[test]
fn fl_t11_queries_change_nothing() {
    let (mut kernel, tick) = random_run(3, 60, &mut |_, _| {});
    let log = kernel.fact_log().clone();
    let before = kernel.clone().snapshot(tick).expect("taken").state_hash();
    for i in 0..4_000 {
        answers(&kernel, tick + i % 700);
    }
    assert_eq!(kernel.fact_log(), &log);
    let after = kernel.snapshot(tick).expect("taken").state_hash();
    assert_eq!(after, before);
}

/// BL-T06 (BL-I4): a flight rebuilt from its facts, or restarted from a snapshot taken before
/// or after its switch, writes the same facts and answers the same positions.
#[test]
fn bl_t06_replay_and_snapshots_around_the_switch_agree() {
    // The switch of this flight falls during tick 29.
    for tick in [20, 40] {
        let mut kernel = world();
        fill(&mut kernel, 0, AUBE, TANK).expect("filled");
        program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
        kernel.advance_to(tick).expect("advanced");
        let snapshot = kernel.snapshot(tick).expect("taken");
        let log = kernel.fact_log().clone();
        let restored = Kernel::restore(&snapshot, log.clone(), log.head()).expect("restored");
        let mut replayed = kernel.clone();
        replayed.rebuild_live_state();
        let mut others = [restored, replayed];
        for other in &others {
            for time in
                [tick, tick + 5, tick + 15].map(|tick| i64::try_from(tick).unwrap() * TICK_MS)
            {
                assert_eq!(
                    position(other, AUBE, time),
                    position(&kernel, AUBE, time),
                    "{time}"
                );
            }
        }
        kernel.advance_to(200).expect("advanced");
        let log = kernel.fact_log().clone();
        let hash = kernel.snapshot(200).expect("taken").state_hash();
        for other in &mut others {
            other.advance_to(200).expect("advanced");
            assert_eq!(other.fact_log(), &log, "snapshot at {tick}");
            assert_eq!(other.snapshot(200).expect("taken").state_hash(), hash);
        }
    }
}

/// BL-T07 (section 3.4): a programming without a feasible duration is refused and changes
/// nothing.
#[test]
fn bl_t07_a_programming_without_a_feasible_duration_is_refused() {
    let remote = 5_006;
    let mut kernel = world_of(SETUP);
    accept(
        &mut kernel,
        vec![
            FactPayload::SpaceBodyDefined {
                body: "remote".to_string(),
                designation: "remote".to_string(),
                central_body: Some("mars".to_string()),
                orbit_radius_m: Some(1_000_000_000_000_000_000),
                mean_motion_ndeg_per_day: Some(1),
                initial_phase_ndeg: Some(0),
                reason: common::reason(),
            },
            place(remote),
            FactPayload::PlaceBodyDeclared {
                place: id(remote),
                body: "remote".to_string(),
            },
        ],
    );
    register(&mut kernel, AUBE, B1, &[DRIVE]);
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    assert_refused(&mut kernel, 0, "travel_not_converged", |k| {
        program(k, 0, AUBE, remote, 1)
    });
}

/// Checks the progress of each vessel at random times from `tick` on against the other
/// queries, and against a replay of the log; returns the answers and the flights seen.
fn check_progress(kernel: &Kernel, seed: u64, tick: u64) -> (Vec<String>, u64, u64) {
    let mut replay = Replay::default();
    for fact in kernel.fact_log().iter() {
        replay.apply(fact).expect("replayed");
    }
    let now = i64::try_from(tick).unwrap() * TICK_MS;
    let (mut answers, mut flights, mut dry) = (Vec::new(), 0, 0);
    for vessel in FLEET {
        let id = EntityId(vessel);
        for k in 0..4 {
            let draw = between(seed, 1_000_000 + 16 * tick + 4 * vessel + k, 0, 4_000_000);
            let time = now + draw;
            let progress = kernel.flight_progress(id, time).expect("a vessel");
            assert_eq!(replay.flight_progress(id, time), Ok(progress));
            answers.push(format!("{progress:?}"));
            let VesselState::InFlight {
                origin,
                destination,
            } = state(kernel, vessel)
            else {
                assert_eq!(progress, None, "vessel {vessel}");
                continue;
            };
            let flight = progress.expect("a flight");
            flights += 1;
            dry += u64::from(flight.runs_dry);
            assert_eq!((flight.origin, flight.destination), (origin, destination));
            assert!(flight.departure_ms <= flight.switch_at_ms);
            assert!(flight.switch_at_ms <= flight.arrival_ms);
            assert!(flight.departure_ms <= flight.end_ms);
            assert!(flight.end_ms <= flight.arrival_ms);
            assert!(flight.runs_dry || flight.end_ms == flight.arrival_ms);
            let at = |time| position(kernel, vessel, time);
            let pair = |point: kernel::OrbitalPoint| (point.x_m, point.y_m);
            assert_eq!(pair(flight.position), at(time));
            assert_eq!(pair(flight.departure_point), at(flight.departure_ms));
            if !flight.runs_dry {
                assert_eq!(pair(flight.arrival_point), at(flight.end_ms));
            }
            // A second later, the vessel is where its velocity takes it, within the push of
            // that second.
            let inside = flight.departure_ms + draw % (flight.end_ms - flight.departure_ms);
            if inside >= now && inside + 1_000 <= flight.end_ms {
                let here = kernel
                    .flight_progress(id, inside)
                    .expect("a vessel")
                    .unwrap();
                let (x, y) = at(inside + 1_000);
                close("x", x, here.position.x_m + here.velocity_mm_s.0 / 1_000, 8);
                close("y", y, here.position.y_m + here.velocity_mm_s.1 / 1_000, 8);
            }
            assert_eq!(
                kernel.flight_progress(id, flight.departure_ms - 1),
                Err(FlightError::BadTime)
            );
        }
    }
    let nobody = EntityId(1);
    assert_eq!(
        kernel.flight_progress(nobody, now),
        Err(FlightError::UnknownVessel)
    );
    (answers, flights, dry)
}

/// VM-T01 (specs/noyau/carte-vaisseaux-en-mouvement.md, section 3.1): the progress agrees
/// with the position, is empty out of flight, and the same seed gives the same answers.
#[test]
fn vm_t01_the_progress_agrees_with_the_position() {
    let run = |seed| {
        let (mut answers, mut flights, mut dry) = (Vec::new(), 0, 0);
        random_run(seed, 60, &mut |kernel, tick| {
            let (found, flown, ran_dry) = check_progress(kernel, seed, tick);
            answers.extend(found);
            flights += flown;
            dry += ran_dry;
        });
        (answers, flights, dry)
    };
    let (mut flights, mut dry) = (0, 0);
    for seed in 0..6 {
        let first = run(seed);
        flights += first.1;
        dry += first.2;
        assert_eq!(run(seed), first, "seed {seed}");
    }
    assert!(
        flights > 200 && dry > 20,
        "{flights} flights seen, {dry} dry"
    );
}

/// FL-T14 (FL-I7): the component names no data identifier beyond the convention, and no
/// value of the world.
#[test]
fn fl_t14_the_flight_names_no_data_beyond_the_convention() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut ids = Vec::new();
    for file in [
        "unite.json",
        "motif_comptable.json",
        "propriete.json",
        "limite_de_vol.json",
        "modele_d_equipement.json",
        "bien.json",
        "corps.json",
    ] {
        let path = root.join("../../data/catalogue").join(file);
        let text = std::fs::read_to_string(&path).expect("readable catalogue file");
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON rows");
        assert!(!rows.is_empty(), "{file}");
        for row in rows {
            ids.push(row["id"].as_str().expect("an identifier").to_string());
        }
    }
    for name in FLIGHT_CONVENTION {
        assert!(ids.iter().any(|id| id == name), "{name} is not in the data");
    }
    ids.retain(|id| !FLIGHT_CONVENTION.contains(&id.as_str()));
    let source = std::fs::read_to_string(root.join("src/flight.rs")).expect("readable source");
    let mut literals = 0;
    for line in source.lines() {
        let line = line.split("//").next().unwrap_or("");
        for literal in line.split('"').skip(1).step_by(2) {
            literals += 1;
            assert!(!ids.contains(&literal.to_string()), "{literal}");
        }
        // The limit of the reference data is not written in the component.
        let digits: String = line.chars().filter(|c| *c != '_').collect();
        assert!(!digits.contains("9810"), "{line}");
    }
    assert!(literals > 10, "the guard must read the component");
}

/// FL-T15: with an empty tank, moored or adrift, the destination is programmed and nothing
/// moves; a refuel does not make a vessel leave.
#[test]
fn fl_t15_an_empty_tank_keeps_the_destination_and_nothing_moves() {
    let mut kernel = world();
    let aube = EntityId(AUBE);
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed, never filled");
    let here = VesselState::Moored { station: id(B1) };
    assert_eq!(state(&kernel, AUBE), here);
    assert_eq!(kernel.programmed_destination(aube), Ok(Some(id(P1))));
    refuel(&mut kernel, 1, AUBE, B1, 500).expect("refuelled");
    let before = kernel.fact_log().len();
    kernel.advance_to(5_000).expect("advanced");
    assert_eq!(kernel.fact_log().len(), before);
    assert_eq!(state(&kernel, AUBE), here);
    assert_eq!(fuel(&kernel, AUBE, 5_000 * TICK_MS), 500);

    // Programmed again, it leaves, runs dry and drifts, keeping its destination.
    program(&mut kernel, 5_000, AUBE, P1, LIMIT).expect("programmed");
    kernel.advance_to(6_000).expect("advanced");
    assert_eq!(state(&kernel, AUBE), VesselState::Adrift);
    assert_eq!(kernel.programmed_destination(aube), Ok(Some(id(P1))));
    let later = 7_000 * TICK_MS;
    let course = position(&kernel, AUBE, later);
    let before = kernel.fact_log().len();
    // Even the station it left, since there is no trip to estimate.
    for destination in [B1, R1] {
        program(&mut kernel, 6_000, AUBE, destination, LIMIT).expect("programmed adrift");
        assert_eq!(
            kernel.programmed_destination(aube),
            Ok(Some(id(destination)))
        );
    }
    for (destination, code) in [
        (NOWHERE, "travel_unattached_place"),
        (999, "space_unknown_place"),
    ] {
        assert_refused(&mut kernel, 6_000, code, |k| {
            program(k, 6_000, AUBE, destination, LIMIT)
        });
    }
    kernel.advance_to(7_000).expect("advanced");
    assert_eq!(kernel.fact_log().len(), before + 2);
    assert_eq!(position(&kernel, AUBE, later), course);
}
