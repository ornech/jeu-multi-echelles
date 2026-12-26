//! What keeps a vessel nobody steers off the ground (specs/noyau/pilotage-auto-manuel.md,
//! section 4.5), in the world of the flight tests.

mod common;
mod flight_support;
mod market_support;

use flight_support::*;
use kernel::{EntityId, Kernel, VesselState};
use market_support::TICK_MS;

const AVOIDED: &str = "vessel.ground.avoided";
/// Radius of the bodies of the tests, in m.
const RADIUS: i64 = 1_000_000;

fn time(tick: u64) -> i64 {
    i64::try_from(tick).unwrap() * TICK_MS
}

fn vessel() -> i64 {
    i64::try_from(AUBE).unwrap()
}

fn state(kernel: &Kernel) -> VesselState {
    kernel.vessel_state(EntityId(AUBE)).expect("a vessel")
}

/// Distance between AUBE and a station, itself at the centre of its body, in m.
fn away(kernel: &Kernel, station: i64, time_ms: i64) -> i64 {
    let vessel = kernel
        .vessel_position(EntityId(AUBE), time_ms)
        .expect("a position");
    let place = kernel.place_position(id(station), time_ms).expect("placed");
    ((vessel.x_m - place.x_m).pow(2) + (vessel.y_m - place.y_m).pow(2)).isqrt()
}

/// The world of the flight tests, where the ground is watched when `watched`.
fn world_watched(watched: bool) -> Kernel {
    let mut kernel = world();
    if watched {
        let types = vec![market_support::fact_type(AVOIDED)];
        kernel
            .record_rules(0, types, Vec::new())
            .expect("admitted type");
    }
    kernel
}

/// AUBE left B1 for P1 at `acceleration`; its engine is cut at `cut`, straight towards the body.
fn adrift(watched: bool, acceleration: i64, cut: u64) -> Kernel {
    let mut kernel = world_watched(watched);
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    program(&mut kernel, 0, AUBE, P1, acceleration).expect("programmed");
    kernel.advance_to(cut).expect("advanced");
    send(
        &mut kernel,
        cut,
        "vessel.engine.cut",
        &[("vessel_id", vessel())],
    )
    .expect("cut");
    kernel
}

fn until(kernel: &mut Kernel, tick: u64) {
    kernel.advance_to(tick).expect("advanced");
}

/// The only avoidance recorded: its tick and whether a tug did it.
fn avoidance(kernel: &Kernel) -> (u64, i64) {
    let avoided = facts(kernel, AVOIDED);
    assert_eq!(avoided.len(), 1, "{avoided:?}");
    assert_eq!(avoided[0].1["destination"], P1);
    (avoided[0].0, avoided[0].1["assisted"])
}

fn moored(kernel: &Kernel) -> bool {
    state(kernel) == VesselState::Moored { station: id(P1) }
}

/// The height above the ground at which the vessel is at rest, once braked.
fn stopped_at(kernel: &Kernel, tick: u64) -> i64 {
    let flight = kernel
        .flight_progress(EntityId(AUBE), time(tick))
        .expect("asked")
        .expect("in flight");
    let braking = flight.legs.first().expect("a braking");
    let (start_ms, end_ms) = (braking.start_ms, braking.end_ms);
    let height = |time_ms| away(kernel, P1, time_ms) - RADIUS;
    let least = (0..=60)
        .map(|part| height(start_ms + (end_ms - start_ms) * part / 60))
        .min();
    assert_eq!(least, Some(height(end_ms)), "it only comes closer");
    height(end_ms)
}

/// Its engines brake it at the last moment, high enough, and bring it to its destination.
#[test]
fn a_vessel_adrift_brakes_by_itself_above_the_ground() {
    for cut in [40, 45, 50, 60] {
        let mut kernel = adrift(true, LIMIT / 2, cut);
        let mut now = cut;
        while facts(&kernel, AVOIDED).is_empty() {
            now += 1;
            until(&mut kernel, now);
        }
        let (tick, assisted) = avoidance(&kernel);
        assert_eq!(assisted, 0);
        let height = stopped_at(&kernel, tick);
        assert!((1_000..RADIUS).contains(&height), "cut {cut}: {height} m");
        let aboard = kernel.fuel_on_board(EntityId(AUBE), time(tick)).unwrap();
        let fuel = facts(&kernel, AVOIDED)[0].1["fuel_kg"];
        until(&mut kernel, 200);
        assert!(moored(&kernel), "{:?}", state(&kernel));
        let left = kernel.fuel_on_board(EntityId(AUBE), time(200));
        assert_eq!(left, Ok(aboard - fuel));
        assert_eq!(kernel.check_live_state(), Ok(()));
    }
}

/// Too fast to stop, even at once: a tug does it, and burns nothing of the tank.
#[test]
fn a_vessel_that_can_no_longer_stop_is_held_by_a_tug() {
    for cut in [35, 40, 50] {
        let mut kernel = adrift(true, LIMIT, cut);
        let aboard = kernel.fuel_on_board(EntityId(AUBE), time(cut));
        until(&mut kernel, cut + 1);
        assert_eq!(avoidance(&kernel), (cut + 1, 1), "at once");
        assert!(stopped_at(&kernel, cut + 1) >= 1_000);
        let refused = send(
            &mut kernel,
            cut + 1,
            "vessel.thrust.changed",
            &[
                ("vessel_id", vessel()),
                ("mode", 2),
                ("cause", 1),
                ("setpoint", 5_000),
                ("backward", 0),
            ],
        );
        assert!(refused.is_err(), "the tug flies it");
        until(&mut kernel, 300);
        assert!(moored(&kernel), "{:?}", state(&kernel));
        let left = kernel.fuel_on_board(EntityId(AUBE), time(300));
        assert_eq!(left, aboard);
        assert_eq!(kernel.check_live_state(), Ok(()));
    }
}

/// By hand, past the point where the vessel could stop: the engine never gives the plan back.
#[test]
fn a_vessel_pushed_by_hand_towards_the_ground_is_held_too() {
    let mut kernel = world_watched(true);
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    until(&mut kernel, 45);
    let push = [
        ("vessel_id", vessel()),
        ("mode", 2),
        ("cause", 1),
        ("setpoint", 10_000),
        ("backward", 0),
    ];
    send(&mut kernel, 45, "vessel.thrust.changed", &push).expect("thrust");
    until(&mut kernel, 300);
    assert_eq!(avoidance(&kernel).1, 1);
    assert!(moored(&kernel), "{:?}", state(&kernel));
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// The vessels under a plan, or adrift towards nothing, are left alone.
#[test]
fn a_vessel_that_meets_no_ground_is_left_alone() {
    let mut kernel = adrift(true, LIMIT / 2, 30);
    until(&mut kernel, 300);
    assert!(facts(&kernel, AVOIDED).is_empty());
    assert_eq!(state(&kernel), VesselState::Adrift);
}

/// A game started before the rule goes on without it.
#[test]
fn a_world_without_the_fact_does_not_watch_the_ground() {
    let mut kernel = adrift(false, LIMIT, 40);
    until(&mut kernel, 300);
    assert_eq!(state(&kernel), VesselState::Adrift);
}

/// The fact belongs to the engine, and the same facts give the same avoidance whatever the
/// steps of the advance.
#[test]
fn an_avoidance_is_not_injected_and_is_found_again() {
    let mut kernel = adrift(true, LIMIT / 2, 45);
    let forged = [
        ("vessel_id", vessel()),
        ("destination", P1),
        ("acceleration", LIMIT),
        ("assisted", 1),
        ("fuel_kg", 0),
    ];
    assert!(send(&mut kernel, 45, AVOIDED, &forged).is_err());
    let mut stepped = kernel.clone();
    until(&mut kernel, 150);
    for tick in 46..=150 {
        until(&mut stepped, tick);
    }
    let log = |kernel: &Kernel| format!("{:?}", kernel.fact_log());
    assert_eq!(log(&kernel), log(&stepped));
    let hash = |kernel: &Kernel| kernel.clone().snapshot(150).expect("taken").state_hash();
    assert_eq!(hash(&kernel), hash(&stepped));
}
