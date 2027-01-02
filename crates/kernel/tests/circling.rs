//! RV-T11 (specs/noyau/rendez-vous.md, section 3.4 ter): a vessel goes around the one it joined
//! under the thrust of its engines. The world is that of the flight tests.

mod common;
mod flight_support;
mod market_support;

use flight_support::*;
use kernel::{EntityId, Kernel, SubmitError, VesselState};
use market_support::TICK_MS;

const CIRCLING: &str = "vessel.circling.programmed";
const EXHAUSTED: &str = "vessel.flight.exhausted";
/// The vessel that joins the other.
const SECOURS: u64 = 31;
/// The tick at which the circle starts.
const START: u64 = 60;

fn number(vessel: u64) -> i64 {
    i64::try_from(vessel).unwrap()
}

fn time(tick: u64) -> i64 {
    i64::try_from(tick).unwrap() * TICK_MS
}

fn circle(
    kernel: &mut Kernel,
    tick: u64,
    radius_m: i64,
    lap_s: i64,
    retrograde: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", number(SECOURS)),
        ("radius_m", radius_m),
        ("lap_s", lap_s),
        ("retrograde", retrograde),
    ];
    send(kernel, tick, CIRCLING, &values)
}

fn cut(kernel: &mut Kernel, tick: u64, vessel: u64) {
    let values = [("vessel_id", number(vessel))];
    send(kernel, tick, "vessel.engine.cut", &values).expect("cut");
}

fn join(kernel: &mut Kernel, tick: u64) {
    let values = [
        ("vessel_id", number(SECOURS)),
        ("target", number(AUBE)),
        ("acceleration", LIMIT),
        ("pursuit", 1),
    ];
    send(kernel, tick, "vessel.rendezvous.programmed", &values).expect("programmed");
}

fn state(kernel: &Kernel, vessel: u64) -> VesselState {
    kernel.vessel_state(EntityId(vessel)).expect("a vessel")
}

fn fuel(kernel: &Kernel, time_ms: i64) -> i64 {
    kernel
        .fuel_on_board(EntityId(SECOURS), time_ms)
        .expect("fuel on board")
}

/// Where SECOURS is, seen from AUBE.
fn aside(kernel: &Kernel, time_ms: i64) -> (f64, f64) {
    let at = |vessel| {
        kernel
            .vessel_position(EntityId(vessel), time_ms)
            .expect("a position")
    };
    let (own, other) = (at(SECOURS), at(AUBE));
    ((own.x_m - other.x_m) as f64, (own.y_m - other.y_m) as f64)
}

/// SECOURS, with `joiner_fuel` at its departure, stands alongside AUBE, which drifts.
fn alongside(joiner_fuel: i64) -> Kernel {
    let mut kernel = world();
    register(&mut kernel, SECOURS, B1, &[DRIVE, HOLD]);
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    fill(&mut kernel, 0, SECOURS, joiner_fuel).expect("filled");
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    kernel.advance_to(10).expect("advanced");
    cut(&mut kernel, 10, AUBE);
    kernel.advance_to(20).expect("advanced");
    join(&mut kernel, 20);
    kernel.advance_to(START).expect("advanced");
    let target = EntityId(AUBE);
    assert_eq!(state(&kernel, SECOURS), VesselState::Alongside { target });
    kernel
}

/// Both senses: a spiral over the first lap, then a circle of the radius asked, always at the same
/// pace, paid at the rate of the thrust.
#[test]
fn the_circle_keeps_its_radius_and_burns_without_a_pause() {
    for retrograde in [0, 1] {
        let mut kernel = alongside(TANK);
        let held = fuel(&kernel, time(START));
        circle(&mut kernel, START, 1_000, 600, retrograde).expect("circling");
        let target = EntityId(AUBE);
        assert_eq!(state(&kernel, SECOURS), VesselState::Circling { target });
        let begins = time(START);
        assert_eq!(aside(&kernel, begins), (0.0, 0.0));
        let mut last = 0.0;
        for step in 1..=20 {
            let (x, y) = aside(&kernel, begins + step * 30_000);
            assert!(x.hypot(y) > last, "it widens");
            last = x.hypot(y);
        }
        for quarter in 4..12 {
            let (x, y) = aside(&kernel, begins + quarter * 150_000);
            let sense = if retrograde == 1 { -1.0 } else { 1.0 };
            let (sin, cos) = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)]
                [usize::try_from(quarter % 4).unwrap()];
            assert!((x - 1_000.0 * cos).abs() < 3.0, "{quarter}: x {x}");
            assert!((y - 1_000.0 * sin * sense).abs() < 3.0, "{quarter}: y {y}");
        }
        // 110 mm/s² out of 9 810: a ninetieth of the 1 216 g/s of a flight at full thrust.
        let burned = held - fuel(&kernel, begins + 36_000_000);
        assert!((480..=500).contains(&burned), "{burned} kg in ten hours");
    }
}

/// The cut lets the vessel go straight on, at the speed of the circle.
#[test]
fn the_cut_ends_the_circle_in_a_straight_line() {
    let mut kernel = alongside(TANK);
    circle(&mut kernel, START, 5_000, 300, 0).expect("circling");
    kernel.advance_to(START + 20).expect("advanced");
    let from = time(START + 20);
    let held = fuel(&kernel, from);
    cut(&mut kernel, START + 20, SECOURS);
    assert_eq!(state(&kernel, SECOURS), VesselState::Adrift);
    assert_eq!(fuel(&kernel, from + 600_000), held);
    let (x, y) = aside(&kernel, from);
    let (later_x, later_y) = aside(&kernel, from + 100_000);
    let pace = (later_x - x).hypot(later_y - y) / 100.0;
    assert!((pace - 104.7).abs() < 0.5, "{pace} m/s");
}

#[test]
fn a_dry_tank_ends_the_circle() {
    let mut kernel = alongside(3_000);
    let held = fuel(&kernel, time(START));
    circle(&mut kernel, START, 5_000, 300, 0).expect("circling");
    let mut tick = START;
    while state(&kernel, SECOURS) != VesselState::Adrift {
        tick += 1;
        assert!(tick < START + 1_000, "{held} kg last too long");
        kernel.advance_to(tick).expect("advanced");
    }
    let ended = facts(&kernel, EXHAUSTED);
    let [(written, done)] = &ended[..] else {
        panic!("one end: {ended:?}")
    };
    // The tank runs dry within the minute before `tick`.
    assert_eq!((*written, done["burned"]), (tick - 1, held));
    assert_eq!(fuel(&kernel, time(tick)), 0);
}

/// Around the point the other vessel left, then on to that vessel again.
#[test]
fn the_circle_outlasts_the_vessel_and_a_rendezvous_ends_it() {
    let mut kernel = alongside(TANK);
    circle(&mut kernel, START, 1_000, 600, 0).expect("circling");
    kernel.advance_to(START + 20).expect("advanced");
    let held = fuel(&kernel, time(START + 20));
    join(&mut kernel, START + 20);
    assert_eq!(fuel(&kernel, time(START + 20)), held);
    kernel.advance_to(START + 40).expect("advanced");
    let target = EntityId(AUBE);
    assert_eq!(state(&kernel, SECOURS), VesselState::Alongside { target });
}

#[test]
fn the_refusals_change_nothing_and_the_replay_is_the_same() {
    let mut kernel = alongside(TANK);
    let log = kernel.fact_log().clone();
    for (radius_m, lap_s) in [(499, 600), (5_001, 600), (1_000, 299), (1_000, 1_801)] {
        let refused = circle(&mut kernel, START, radius_m, lap_s, 0).expect_err("out of bounds");
        let SubmitError::Flight(error) = refused else {
            panic!("{refused:?}")
        };
        assert_eq!(error.code(), "flight_bad_orbit");
    }
    assert_eq!(kernel.fact_log(), &log);
    circle(&mut kernel, START, 1_000, 600, 1).expect("circling");
    let refused = circle(&mut kernel, START, 1_000, 600, 1).expect_err("not alongside any more");
    let SubmitError::Flight(error) = refused else {
        panic!("{refused:?}")
    };
    assert_eq!(error.code(), "flight_not_alongside");
    kernel.advance_to(START + 30).expect("advanced");
    let mut replayed = alongside(TANK);
    circle(&mut replayed, START, 1_000, 600, 1).expect("circling");
    replayed.advance_to(START + 30).expect("advanced");
    let hash = |kernel: &Kernel| kernel.clone().snapshot(START + 30).unwrap().state_hash();
    assert_eq!(hash(&kernel), hash(&replayed));
}
