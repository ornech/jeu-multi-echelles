//! Steps of `vol_et_carburant.feature`: tanks are filled, destinations programmed and the
//! world advanced, then the kernel is asked. Bodies, stations, vessels and containers are
//! those of the other steps.

use std::collections::BTreeMap;

use cucumber::{given, then, when};
use kernel::{EntityId, FactPayload, LedgerDirection, VesselState};

use crate::cargo_steps::{SUGAR, accepted, attempt, number, record};
use crate::{KernelWorld, QueryResult, common, market_support};

/// The unit, the reasons, the fact types and the limit a flight needs.
#[given(regex = r"^la limite de vol de (\d+) mm/s²$")]
pub(crate) fn flight_limit(world: &mut KernelWorld, max_acceleration: i64) {
    for (id, direction) in [
        ("fuel.initial", LedgerDirection::Creation),
        ("fuel.refuel", LedgerDirection::Creation),
        ("fuel.burn", LedgerDirection::Destruction),
    ] {
        record(
            world,
            FactPayload::LedgerReasonDefined {
                ledger_reason: id.to_string(),
                designation: format!("ledger_reason.{id}"),
                direction,
                reason: common::reason(),
            },
        );
    }
    record(
        world,
        FactPayload::LedgerUnitDefined {
            unit: "fuel".to_string(),
            designation: "unit.fuel".to_string(),
            decimals: 0,
            reason: common::reason(),
        },
    );
    // The convention names the acceleration cap once its property is defined, as the data does.
    let cap_defined = world.kernel.fact_log().iter().any(|fact| {
        matches!(fact.payload(), FactPayload::PropertyDefined { property, .. }
            if property == market_support::ACCELERATION_CAP)
    });
    let mut convention = market_support::flight_convention(common::reason());
    if let FactPayload::FlightConventionDefined {
        acceleration_cap_property,
        ..
    } = &mut convention
    {
        *acceleration_cap_property = cap_defined.then(|| market_support::ACCELERATION_CAP.into());
    }
    record(world, convention);
    let tick = world.tick;
    world
        .kernel
        .record_rules(tick, market_support::flight_types(), Vec::new())
        .expect("admitted types");
    record(
        world,
        FactPayload::FlightLimitDefined {
            max_acceleration,
            braking_notice_ms: 30_000,
            reason: common::reason(),
        },
    );
}

#[given(expr = "le réservoir de {string} rempli de {int} kg")]
pub(crate) fn filled_tank(world: &mut KernelWorld, vessel: String, quantity: i64) {
    let vessel = number(world, &vessel);
    attempt(
        world,
        "vessel.tank.filled",
        &[("vessel_id", vessel), ("quantity", quantity)],
    );
    accepted(world);
}

pub(crate) fn program(world: &mut KernelWorld, destination: &str, vessel: &str, acceleration: i64) {
    let fields = [
        ("vessel_id", number(world, vessel)),
        ("destination", number(world, destination)),
        ("acceleration", acceleration),
    ];
    attempt(world, "vessel.destination.programmed", &fields);
}

#[given(regex = r#"^la destination "([^"]*)" est programmée pour "([^"]*)" à (\d+) mm/s²$"#)]
fn programmed(world: &mut KernelWorld, destination: String, vessel: String, acceleration: i64) {
    program(world, &destination, &vessel, acceleration);
    accepted(world);
}

#[when(regex = r#"^la destination "([^"]*)" est programmée pour "([^"]*)" à (\d+) mm/s²$"#)]
fn programming(world: &mut KernelWorld, destination: String, vessel: String, acceleration: i64) {
    program(world, &destination, &vessel, acceleration);
}

fn refuel(world: &mut KernelWorld, quantity: i64, vessel: &str, station: &str) {
    let fields = [
        ("vessel_id", number(world, vessel)),
        ("station", number(world, station)),
        ("quantity", quantity),
    ];
    attempt(world, "vessel.refuel.completed", &fields);
}

#[given(expr = "le plein de {int} kg de {string} à {string} est enregistré")]
fn refuelled(world: &mut KernelWorld, quantity: i64, vessel: String, station: String) {
    refuel(world, quantity, &vessel, &station);
    accepted(world);
}

#[when(expr = "le plein de {int} kg de {string} à {string} est enregistré")]
fn refuelling(world: &mut KernelWorld, quantity: i64, vessel: String, station: String) {
    refuel(world, quantity, &vessel, &station);
}

#[given(
    expr = "{int} caissons de la soute de {string}, chargés chacun de {int} de sucre à {string}"
)]
fn loaded_containers(
    world: &mut KernelWorld,
    count: u32,
    vessel: String,
    quantity: i64,
    station: String,
) {
    for rank in 1..=count {
        let container = format!("C{rank}");
        crate::cargo_steps::empty_container(world, container.clone(), vessel.clone());
        let fields = [
            ("container", number(world, &container)),
            ("station", number(world, &station)),
            ("good", SUGAR),
            ("quantity", quantity),
        ];
        attempt(world, "cargo.container.loaded", &fields);
        accepted(world);
    }
}

pub(crate) fn advance(world: &mut KernelWorld, tick: u64) {
    world.kernel.advance_to(tick).expect("the time advances");
    world.propulsion.advance();
    world.tick = tick;
    for fact in world.kernel.fact_log().iter() {
        crate::assert_conforms_to_schema(fact);
    }
}

#[given(expr = "le monde avancé jusqu'au tick {int}")]
fn advanced(world: &mut KernelWorld, tick: u64) {
    advance(world, tick);
}

#[when(expr = "le monde avance jusqu'au tick {int}")]
fn advancing(world: &mut KernelWorld, tick: u64) {
    advance(world, tick);
}

/// The world time of the current tick.
fn now_ms(world: &KernelWorld) -> i64 {
    i64::try_from(world.tick).expect("a small tick") * market_support::TICK_MS
}

#[when(expr = "le carburant à bord de {string} est demandé au temps {int}")]
fn asks_fuel(world: &mut KernelWorld, vessel: String, time_ms: i64) {
    let vessel = world.id_of(&vessel);
    world.facts_before_query = world.kernel.fact_log().len();
    let result = world.kernel.fuel_on_board(vessel, time_ms);
    world.query = Some(QueryResult::Fuel(result));
}

fn assert_close(what: &str, found: i64, expected: i64, tolerance: i64) {
    assert!(
        (found - expected).abs() <= tolerance,
        "{what}: {found}, expected {expected} within {tolerance}"
    );
}

#[then(expr = "le carburant demandé est {int} kg, à {int} kg près")]
fn fuel_asked_is(world: &mut KernelWorld, expected: i64, tolerance: i64) {
    match world.query.as_ref().expect("no query made") {
        QueryResult::Fuel(Ok(found)) => assert_close("fuel", *found, expected, tolerance),
        other => panic!("no fuel: {other:?}"),
    }
}

pub(crate) fn tank(world: &mut KernelWorld, vessel: &str) -> i64 {
    let vessel = world.id_of(vessel);
    let now = now_ms(world);
    world
        .kernel
        .fuel_on_board(vessel, now)
        .expect("fuel on board")
}

#[then(expr = "le réservoir de {string} contient {int} kg")]
fn tank_holds(world: &mut KernelWorld, vessel: String, expected: i64) {
    assert_eq!(tank(world, &vessel), expected);
}

#[then(expr = "le réservoir de {string} contient {int} kg, à {int} kg près")]
fn tank_holds_about(world: &mut KernelWorld, vessel: String, expected: i64, tolerance: i64) {
    assert_close("tank", tank(world, &vessel), expected, tolerance);
}

/// The tick and the fields of the only fact of a type about a vessel.
fn only_fact(world: &mut KernelWorld, name: &str, vessel: &str) -> (u64, BTreeMap<String, i64>) {
    let vessel = number(world, vessel);
    let found: Vec<_> = world
        .kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if d.fact.name == name && d.fields["vessel_id"] == vessel => {
                Some((fact.tick(), d.fields.clone()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(found.len(), 1, "{name}: {found:?}");
    found.into_iter().next().expect("one fact")
}

#[then(expr = "le carburant à bord et le carburant détruit de {string} totalisent {int} kg")]
fn fuel_is_conserved(world: &mut KernelWorld, vessel: String, expected: i64) {
    let burned = only_fact(world, "vessel.flight.arrived", &vessel).1["burned"];
    assert_eq!(tank(world, &vessel) + burned, expected);
}

#[then(expr = "le carburant à bord et le carburant brûlé de {string} totalisent {int} kg")]
fn fuel_burned_is_conserved(world: &mut KernelWorld, vessel: String, expected: i64) {
    if progress_by_hand(world, &vessel) {
        let burned = crate::thrust_steps::burned_by_hand(world, &vessel);
        return assert_close("fuel", tank(world, &vessel) + burned, expected, 1);
    }
    fuel_is_conserved(world, vessel, expected);
}

/// Whether a vessel flies under the thrust its pilot commands.
fn progress_by_hand(world: &mut KernelWorld, vessel: &str) -> bool {
    let vessel = world.id_of(vessel);
    let progress = world.kernel.flight_progress(vessel, now_ms(world));
    matches!(progress, Ok(Some(flight)) if flight.manual.is_some())
}

#[then(expr = "le carburant brûlé par {string} est {int} kg, à {int} pour cent près")]
fn fuel_burned_is(world: &mut KernelWorld, vessel: String, expected: i64, percent: i64) {
    let burned = only_fact(world, "vessel.flight.arrived", &vessel).1["burned"];
    assert_close("burned fuel", burned, expected, expected * percent / 100);
}

/// Advances day by day until the vessel has a fact of this type; a year at most.
fn advance_until(world: &mut KernelWorld, name: &str, vessel: &str) {
    const DAY_TICKS: u64 = 24 * 60;
    let id = number(world, vessel);
    let seen = |world: &KernelWorld| {
        world.kernel.fact_log().iter().any(|fact| {
            matches!(fact.payload(), FactPayload::Declared(d)
                if d.fact.name == name && d.fields["vessel_id"] == id)
        })
    };
    for _ in 0..366 {
        if seen(world) {
            return;
        }
        let next = world.tick + DAY_TICKS;
        advance(world, next);
    }
    assert!(seen(world), "no {name} for {vessel} within a year");
}

#[when(expr = "le monde avance jusqu'à l'amarrage de {string}")]
fn advancing_to_docking(world: &mut KernelWorld, vessel: String) {
    advance_until(world, "vessel.docking.completed", &vessel);
}

#[when(expr = "le monde avance jusqu'à la panne sèche de {string}")]
fn advancing_to_exhaustion(world: &mut KernelWorld, vessel: String) {
    advance_until(world, "vessel.flight.exhausted", &vessel);
}

#[then(expr = "la programmation donne {string}")]
fn programming_gives(world: &mut KernelWorld, outcome: String) {
    if outcome == "acceptée" {
        accepted(world);
    } else {
        refused(world, &outcome);
    }
}

#[then(expr = "l'arrivée de {string} à {string} est enregistrée au tick {int}")]
fn arrival_recorded(world: &mut KernelWorld, vessel: String, station: String, tick: u64) {
    let (found, fields) = only_fact(world, "vessel.flight.arrived", &vessel);
    assert_eq!((found, fields["station"]), (tick, number(world, &station)));
}

#[then(expr = "l'amarrage de {string} à {string} est enregistré au tick {int}")]
fn docking_recorded(world: &mut KernelWorld, vessel: String, station: String, tick: u64) {
    let (found, fields) = only_fact(world, "vessel.docking.completed", &vessel);
    assert_eq!((found, fields["station"]), (tick, number(world, &station)));
}

pub(crate) fn state(world: &mut KernelWorld, vessel: &str) -> VesselState {
    let vessel = world.id_of(vessel);
    world.kernel.vessel_state(vessel).expect("a vessel")
}

#[then(expr = "{string} est en vol de {string} vers {string}")]
fn in_flight(world: &mut KernelWorld, vessel: String, from: String, to: String) {
    let expected = VesselState::InFlight {
        origin: world.id_of(&from),
        destination: world.id_of(&to),
    };
    assert_eq!(state(world, &vessel), expected);
}

#[then(expr = "{string} est à quai à {string}")]
fn moored(world: &mut KernelWorld, vessel: String, station: String) {
    let station: EntityId = world.id_of(&station);
    assert_eq!(state(world, &vessel), VesselState::Moored { station });
    let vessel = world.id_of(&vessel);
    assert_eq!(world.kernel.moored_at(vessel), Some(station));
}

#[then(expr = "{string} est à la dérive")]
fn adrift(world: &mut KernelWorld, vessel: String) {
    assert_eq!(state(world, &vessel), VesselState::Adrift);
}

#[then(
    expr = "la panne sèche de {string} est enregistrée au tick {int}, à l'heure {int} ms à {int} ms près"
)]
fn exhaustion_recorded(
    world: &mut KernelWorld,
    vessel: String,
    tick: u64,
    dry_at: i64,
    tolerance: i64,
) {
    let (found, fields) = only_fact(world, "vessel.flight.exhausted", &vessel);
    assert_eq!(found, tick);
    assert_close("dry time", fields["dry_at"], dry_at, tolerance);
}

/// The fields of the only exhaustion of the scenario.
fn exhaustion(world: &KernelWorld) -> BTreeMap<String, i64> {
    let found: Vec<_> = market_support::facts_of(&world.kernel, "vessel.flight.exhausted")
        .cloned()
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found.into_iter().next().expect("one fact")
}

#[then(expr = "la position à la panne est x = {int} m et y = {int} m, à {int} m près")]
fn exhaustion_position(world: &mut KernelWorld, x: i64, y: i64, tolerance: i64) {
    let fields = exhaustion(world);
    assert_close("x", fields["x"], x, tolerance);
    assert_close("y", fields["y"], y, tolerance);
}

#[then(
    regex = r"^la vitesse à la panne est x = (-?\d+) mm/s et y = (-?\d+) mm/s, à (\d+) mm/s près$"
)]
fn exhaustion_velocity(world: &mut KernelWorld, x: i64, y: i64, tolerance: i64) {
    let fields = exhaustion(world);
    assert_close("velocity x", fields["velocity_x"], x, tolerance);
    assert_close("velocity y", fields["velocity_y"], y, tolerance);
}

#[then(expr = "la destination programmée de {string} est {string}")]
fn destination_is(world: &mut KernelWorld, vessel: String, destination: String) {
    let (vessel, destination) = (world.id_of(&vessel), world.id_of(&destination));
    let found = world.kernel.programmed_destination(vessel);
    assert_eq!(found, Ok(Some(destination)));
}

#[when(expr = "la position de {string} est demandée au temps {int}")]
fn asks_position(world: &mut KernelWorld, vessel: String, time_ms: i64) {
    let vessel = world.id_of(&vessel);
    world.facts_before_query = world.kernel.fact_log().len();
    let result = world.kernel.vessel_position(vessel, time_ms);
    world.query = Some(QueryResult::VesselPosition(result));
}

#[then(expr = "la position est x = {int} m et y = {int} m, à {int} m près")]
fn position_is(world: &mut KernelWorld, x: i64, y: i64, tolerance: i64) {
    match world.query.as_ref().expect("no query made") {
        QueryResult::VesselPosition(Ok(point)) => {
            assert_close("x", point.x_m, x, tolerance);
            assert_close("y", point.y_m, y, tolerance);
        }
        other => panic!("no position: {other:?}"),
    }
}

#[then(
    expr = "au temps {int}, la position de {string} est x = {int} m et y = {int} m, à {int} m près"
)]
fn position_at(
    world: &mut KernelWorld,
    time_ms: i64,
    vessel: String,
    x: i64,
    y: i64,
    tolerance: i64,
) {
    asks_position(world, vessel, time_ms);
    position_is(world, x, y, tolerance);
}

#[then(expr = "la programmation est refusée avec le motif {string}")]
fn programming_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

#[then(expr = "le plein est refusé avec le motif {string}")]
fn refuel_refused(world: &mut KernelWorld, reason: String) {
    refused(world, &reason);
}

fn refused(world: &KernelWorld, reason: &str) {
    assert_eq!(world.cargo.refusal, Some(reason));
    assert_eq!(world.kernel.fact_log().len(), world.cargo.facts_before);
}
