//! What the scenarios of `pilotage_auto_manuel.feature` leave to the technique: who refuses a
//! thrust, what a command repeated records, the tank that runs dry and a vessel joined by hand.
//! The world is that of the flight tests.

mod common;
mod flight_support;
mod market_support;

use flight_support::*;
use kernel::{EntityId, FlightError, Kernel, SubmitError, VesselState};
use market_support::TICK_MS;

const THRUST: &str = "vessel.thrust.changed";
/// Joins or tows the other vessel.
const SECOURS: u64 = 31;

fn number(vessel: u64) -> i64 {
    i64::try_from(vessel).unwrap()
}

fn time(tick: u64) -> i64 {
    i64::try_from(tick).unwrap() * TICK_MS
}

fn thrust(
    kernel: &mut Kernel,
    tick: u64,
    vessel: u64,
    setpoint: i64,
    backward: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", number(vessel)),
        ("mode", 2),
        ("cause", 1),
        ("setpoint", setpoint),
        ("backward", backward),
    ];
    send(kernel, tick, THRUST, &values)
}

fn refusal(result: Result<(), SubmitError>) -> FlightError {
    match result {
        Err(SubmitError::Flight(error)) => error,
        other => panic!("not refused by the flight: {other:?}"),
    }
}

fn state(kernel: &Kernel, vessel: u64) -> VesselState {
    kernel.vessel_state(EntityId(vessel)).expect("a vessel")
}

/// AUBE and SECOURS at B1; AUBE leaves for P1 at tick 0 with `fuel` aboard.
fn leaving(fuel: i64) -> Kernel {
    let mut kernel = world();
    register(&mut kernel, SECOURS, B1, &[DRIVE, HOLD]);
    fill(&mut kernel, 0, AUBE, fuel).expect("filled");
    fill(&mut kernel, 0, SECOURS, TANK).expect("filled");
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    kernel
}

/// SECOURS leaves at tick 20 to join AUBE, whose engine was cut at tick 10.
fn joining() -> Kernel {
    let mut kernel = leaving(TANK);
    kernel.advance_to(10).expect("advanced");
    send(
        &mut kernel,
        10,
        "vessel.engine.cut",
        &[("vessel_id", number(AUBE))],
    )
    .expect("cut");
    kernel.advance_to(20).expect("advanced");
    let values = [
        ("vessel_id", number(SECOURS)),
        ("target", number(AUBE)),
        ("acceleration", LIMIT),
        ("pursuit", 0),
    ];
    send(&mut kernel, 20, "vessel.rendezvous.programmed", &values).expect("programmed");
    kernel
}

#[test]
fn a_vessel_clearing_its_station_takes_no_thrust() {
    let mut kernel = world();
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    let values = [
        ("vessel_id", number(AUBE)),
        ("destination", P1),
        ("acceleration", LIMIT),
        ("distance", 100_000),
    ];
    send(&mut kernel, 0, "vessel.clearance.programmed", &values).expect("clearing");
    kernel.advance_to(5).expect("advanced");
    let refused = refusal(thrust(&mut kernel, 5, AUBE, 5_000, 0));
    assert_eq!(refused, FlightError::InManoeuvre);
}

#[test]
fn neither_a_tug_nor_the_vessel_it_tows_takes_a_thrust() {
    let mut kernel = joining();
    kernel.advance_to(60).expect("advanced");
    assert_eq!(
        state(&kernel, SECOURS),
        VesselState::Alongside {
            target: EntityId(AUBE)
        }
    );
    let values = [
        ("vessel_id", number(SECOURS)),
        ("towed", number(AUBE)),
        ("destination", B1),
        ("acceleration", 2_000),
    ];
    send(&mut kernel, 60, "vessel.tow.programmed", &values).expect("towing");
    let tug = refusal(thrust(&mut kernel, 60, SECOURS, 5_000, 0));
    assert_eq!(tug, FlightError::InManoeuvre);
    let towed = refusal(thrust(&mut kernel, 60, AUBE, 5_000, 0));
    assert_eq!(towed, FlightError::NotFlying);
}

/// A lever touched without being moved is recorded, and changes nothing: neither the fuel, nor
/// the start of the thrust under way.
#[test]
fn the_same_thrust_again_changes_nothing() {
    let mut kernel = leaving(TANK);
    kernel.advance_to(20).expect("advanced");
    thrust(&mut kernel, 20, AUBE, 3_000, 0).expect("thrust");
    kernel.advance_to(25).expect("advanced");
    let seen = |kernel: &Kernel| {
        let at = |time_ms| {
            kernel
                .flight_progress(EntityId(AUBE), time_ms)
                .expect("a vessel")
        };
        (
            at(time(25)),
            at(time(40)),
            kernel.fuel_on_board(EntityId(AUBE), time(40)),
        )
    };
    let before = seen(&kernel);
    thrust(&mut kernel, 25, AUBE, 3_000, 0).expect("thrust");
    assert_eq!(seen(&kernel), before);
    assert_eq!(facts(&kernel, THRUST).len(), 2);
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// The tank runs dry by hand as it does under a plan: the vessel drifts, nothing is left to burn.
#[test]
fn a_dry_tank_ends_a_flight_by_hand() {
    let mut kernel = leaving(4_600);
    kernel.advance_to(20).expect("advanced");
    // Away from P1, no braking point ever comes.
    thrust(&mut kernel, 20, AUBE, 10_000, 1).expect("thrust");
    kernel.advance_to(200).expect("advanced");
    assert_eq!(state(&kernel, AUBE), VesselState::Adrift);
    assert_eq!(facts(&kernel, "vessel.flight.exhausted").len(), 1);
    assert_eq!(kernel.fuel_on_board(EntityId(AUBE), time(200)), Ok(0));
    let refused = refusal(thrust(&mut kernel, 200, AUBE, 10_000, 0));
    assert_eq!(refused, FlightError::NotFlying);
}

/// Taken over on its way to another vessel, SECOURS is given its rendezvous back at the braking
/// point.
#[test]
fn a_rendezvous_left_by_hand_is_resumed_at_the_braking_point() {
    let mut kernel = joining();
    kernel.advance_to(25).expect("advanced");
    thrust(&mut kernel, 25, SECOURS, 4_000, 0).expect("thrust");
    let shown = kernel
        .flight_progress(EntityId(SECOURS), time(25))
        .expect("asked")
        .and_then(|flight| flight.manual)
        .expect("by hand");
    let aim = kernel.vessel_position(EntityId(AUBE), time(25));
    assert_eq!(aim, Ok(shown.aim), "the cockpit is told where AUBE is");
    let mut tick = 25;
    while facts(&kernel, "vessel.rendezvous.completed").is_empty() {
        tick += 1;
        assert!(
            tick < 1_000,
            "never alongside: {:?}",
            state(&kernel, SECOURS)
        );
        kernel.advance_to(tick).expect("advanced");
    }
    assert_eq!(facts(&kernel, "vessel.braking.alarm").len(), 1);
    let (_, back) = facts(&kernel, THRUST).pop().expect("a change");
    assert_eq!([back["mode"], back["cause"]], [1, 2]);
    assert_eq!(
        state(&kernel, SECOURS),
        VesselState::Alongside {
            target: EntityId(AUBE)
        }
    );
    assert_eq!(kernel.check_live_state(), Ok(()));
}
