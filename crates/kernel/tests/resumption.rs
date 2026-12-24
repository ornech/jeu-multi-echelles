//! Technical guarantees of `specs/noyau/reprise-et-remorquage.md`, section 6, RT-T01 to
//! RT-T06. RT-T07 is carried by the frozen reference hashes (`live_state_reference.rs`,
//! `canonical_reference.rs`), which this component leaves unchanged. The world is that of the
//! flight tests.

mod common;
mod flight_support;
mod market_support;

use std::collections::BTreeMap;

use flight_support::*;
use kernel::{
    AdmissionCause, EntityId, Fact, FactPayload, Kernel, SubmitError, TypeRef, VesselState,
    philox4x64_10,
};
use market_support::TICK_MS;

const CUT: &str = "vessel.engine.cut";
const RENDEZVOUS: &str = "vessel.rendezvous.programmed";
const RESUMED: &str = "vessel.resumption.programmed";
const TRANSFERRED: &str = "vessel.fuel.transferred";
const TOWED: &str = "vessel.tow.programmed";
const ARRIVED: &str = "vessel.flight.arrived";
const COMPLETED: &str = "vessel.rendezvous.completed";
const EXHAUSTED: &str = "vessel.flight.exhausted";
/// The vessel that joins the others.
const SECOURS: u64 = 31;

fn number(vessel: u64) -> i64 {
    i64::try_from(vessel).unwrap()
}

fn time(tick: u64) -> i64 {
    i64::try_from(tick).unwrap() * TICK_MS
}

fn cut(kernel: &mut Kernel, tick: u64, vessel: i64) -> Result<(), SubmitError> {
    send(kernel, tick, CUT, &[("vessel_id", vessel)])
}

fn join(
    kernel: &mut Kernel,
    tick: u64,
    vessel: i64,
    target: i64,
    acceleration: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", vessel),
        ("target", target),
        ("acceleration", acceleration),
    ];
    send(kernel, tick, RENDEZVOUS, &values)
}

fn state(kernel: &Kernel, vessel: u64) -> VesselState {
    kernel.vessel_state(EntityId(vessel)).expect("a vessel")
}

fn fuel(kernel: &Kernel, vessel: u64, time_ms: i64) -> i64 {
    kernel
        .fuel_on_board(EntityId(vessel), time_ms)
        .expect("fuel on board")
}

fn position(kernel: &Kernel, vessel: u64, time_ms: i64) -> (i64, i64) {
    let point = kernel
        .vessel_position(EntityId(vessel), time_ms)
        .expect("a position");
    (point.x_m, point.y_m)
}

fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let sample = philox4x64_10([i, 0, 0, 0], [seed, 17])[0];
    low + i64::try_from(sample % u64::try_from(high - low + 1).unwrap()).unwrap()
}

fn close(what: &str, found: i64, expected: i64, within: i64) {
    assert!(
        (found - expected).abs() <= within,
        "{what}: {found}, expected {expected}"
    );
}

fn recorded<'a>(kernel: &'a Kernel, name: &str) -> Vec<&'a Fact> {
    kernel
        .fact_log()
        .iter()
        .filter(|fact| fact.fact_type() == name)
        .collect()
}

fn state_hash(kernel: &Kernel, tick: u64) -> kernel::Hash {
    kernel.clone().snapshot(tick).expect("taken").state_hash()
}

/// The control vessels: both at B1, 84 000 kg each with a full tank.
fn pair(joiner_fuel: i64) -> Kernel {
    let mut kernel = world();
    register(&mut kernel, SECOURS, B1, &[DRIVE, HOLD]);
    fill(&mut kernel, 0, AUBE, TANK).expect("filled");
    fill(&mut kernel, 0, SECOURS, joiner_fuel).expect("filled");
    kernel
}

/// AUBE leaves for P1 at tick 0 and cuts its engine at tick 10.
fn cast_adrift(kernel: &mut Kernel) {
    program(kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    kernel.advance_to(10).expect("advanced");
    cut(kernel, 10, number(AUBE)).expect("cut");
}

fn only(kernel: &Kernel, name: &str) -> (u64, BTreeMap<String, i64>) {
    let mut found = facts(kernel, name);
    assert_eq!(found.len(), 1, "{name}: {found:?}");
    found.remove(0)
}

fn resume(
    kernel: &mut Kernel,
    tick: u64,
    vessel: i64,
    station: i64,
    acceleration: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", vessel),
        ("destination", station),
        ("acceleration", acceleration),
    ];
    send(kernel, tick, RESUMED, &values)
}

fn transfer(
    kernel: &mut Kernel,
    tick: u64,
    giver: i64,
    receiver: i64,
    quantity: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", giver),
        ("receiver", receiver),
        ("quantity", quantity),
    ];
    send(kernel, tick, TRANSFERRED, &values)
}

fn tow(
    kernel: &mut Kernel,
    tick: u64,
    tug: i64,
    towed: i64,
    station: i64,
    acceleration: i64,
) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", tug),
        ("towed", towed),
        ("destination", station),
        ("acceleration", acceleration),
    ];
    send(kernel, tick, TOWED, &values)
}

/// SECOURS joins AUBE, cut adrift, at tick 20; the world is then advanced to `tick`.
fn alongside(joiner_fuel: i64, tick: u64) -> Kernel {
    let mut kernel = pair(joiner_fuel);
    cast_adrift(&mut kernel);
    kernel.advance_to(20).expect("advanced");
    join(&mut kernel, 20, number(SECOURS), number(AUBE), LIMIT).expect("programmed");
    kernel.advance_to(tick).expect("advanced");
    assert_eq!(
        state(&kernel, SECOURS),
        VesselState::Alongside {
            target: EntityId(AUBE)
        }
    );
    kernel
}

/// RT-T01: the control values of section 3.8, computed outside the kernel.
#[test]
fn rt_t01_the_control_values_are_found_again() {
    // The cut, then a resumption.
    let mut kernel = pair(TANK);
    cast_adrift(&mut kernel);
    kernel.advance_to(20).expect("advanced");
    resume(&mut kernel, 20, number(AUBE), B1, LIMIT).expect("resumed");
    kernel.advance_to(100).expect("advanced");
    let (tick, done) = only(&kernel, ARRIVED);
    assert_eq!(tick, 58);
    close("duration", done["arrived_at"] - time(20), 2_269_781, 20);
    close("burned", done["burned"], 2_761, 1);

    // The tow.
    let mut kernel = alongside(TANK, 60);
    close("tug", fuel(&kernel, SECOURS, time(60)), 21_232, 1);
    close("towed", fuel(&kernel, AUBE, time(60)), 23_270, 1);
    assert_refused(&mut kernel, 60, "flight_acceleration_too_high", |k| {
        tow(k, 60, number(SECOURS), number(AUBE), B1, 9_811)
    });
    let mut at_most = kernel.clone();
    tow(&mut at_most, 60, number(SECOURS), number(AUBE), B1, 9_810).expect("towed");
    tow(&mut kernel, 60, number(SECOURS), number(AUBE), B1, 7_000).expect("towed");
    kernel.advance_to(70).expect("advanced");
    let at = position(&kernel, AUBE, time(70));
    close("x towed", at.0, -4_122_100, 500);
    close("y towed", at.1, 1_615_992, 500);
    // RT-I3: the towed vessel is where its tug is, flies its flight and burns nothing.
    for time_ms in [time(60), time(70), time(100)] {
        assert_eq!(
            position(&kernel, AUBE, time_ms),
            position(&kernel, SECOURS, time_ms)
        );
        assert_eq!(fuel(&kernel, AUBE, time_ms), fuel(&kernel, AUBE, time(60)));
    }
    let progress = |vessel| {
        kernel
            .flight_progress(EntityId(vessel), time(70))
            .expect("asked")
            .expect("a flight")
    };
    assert_eq!(progress(AUBE), progress(SECOURS));
    // The station the flight that led to the drift left.
    assert_eq!(progress(SECOURS).origin, id(B1));
    kernel.advance_to(200).expect("advanced");
    let (tick, done) = only(&kernel, ARRIVED);
    assert_eq!(tick, 132);
    close("duration", done["arrived_at"] - time(60), 4_273_157, 20);
    close("burned", done["burned"], 3_708, 1);
    let docked: Vec<u64> = recorded(&kernel, "vessel.docking.completed")
        .iter()
        .map(|fact| fact.tick())
        .collect();
    assert_eq!(docked, [132, 132]);

    // A dry vessel receives fuel; both then leave.
    let mut kernel = dry_and_joined();
    let (tick, done) = only(&kernel, COMPLETED);
    assert_eq!(tick, 84);
    close("burned", done["burned"], 3_920, 1);
    transfer(&mut kernel, 118, number(SECOURS), number(AUBE), 8_000).expect("transferred");
    assert_eq!(fuel(&kernel, AUBE, time(118)), 8_000);
    close("giver", fuel(&kernel, SECOURS, time(118)), 12_080, 1);
    resume(&mut kernel, 118, number(AUBE), B1, LIMIT).expect("resumed");
    resume(&mut kernel, 118, number(SECOURS), B1, LIMIT).expect("resumed");
    kernel.advance_to(400).expect("advanced");
    let mut arrivals = facts(&kernel, ARRIVED);
    arrivals.sort_by_key(|(_, fields)| fields["vessel_id"]);
    for ((tick, done), burned) in arrivals.into_iter().zip([6_674, 6_674]) {
        assert_eq!(tick, 210);
        close("duration", done["arrived_at"] - time(118), 5_488_387, 20);
        close("burned", done["burned"], burned, 1);
    }
}

/// AUBE runs dry on its way to P1; SECOURS, full, has joined it at tick 118.
fn dry_and_joined() -> Kernel {
    let mut kernel = world();
    register(&mut kernel, SECOURS, B1, &[DRIVE, HOLD]);
    fill(&mut kernel, 0, AUBE, 1_000).expect("filled");
    fill(&mut kernel, 0, SECOURS, TANK).expect("filled");
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    kernel.advance_to(30).expect("advanced");
    join(&mut kernel, 30, number(SECOURS), number(AUBE), LIMIT).expect("programmed");
    kernel.advance_to(118).expect("advanced");
    kernel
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
    let before = state_hash(kernel, tick);
    let found = match attempt(kernel).expect_err("refused") {
        SubmitError::Flight(error) => error.code(),
        other => panic!("{code}: {other:?}"),
    };
    assert_eq!(found, code);
    assert_eq!(kernel.fact_log(), &log, "{code}");
    assert_eq!(state_hash(kernel, tick), before, "{code}");
}

/// RT-T03: each refusal of section 3.7, and what a towed vessel cannot do.
/// Docs decision `2026-12-24-virage-d-approche.md`: a vessel that resumes too fast to stop goes
/// round its destination, without a jump, and still arrives; a replay gives the same flight.
#[test]
fn a_resumption_too_fast_to_stop_starts_with_a_turn() {
    let mut kernel = pair(TANK);
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    let planned = kernel
        .flight_progress(EntityId(AUBE), time(10))
        .expect("asked")
        .expect("a flight");
    // Ten minutes after the switch: hardly any braking done.
    let at = u64::try_from(planned.switch_at_ms / TICK_MS).expect("a tick") + 5;
    kernel.advance_to(at).expect("advanced");
    cut(&mut kernel, at, number(AUBE)).expect("cut");
    kernel.advance_to(at + 5).expect("advanced");
    let replayed = kernel.clone();
    resume(&mut kernel, at + 5, number(AUBE), P1, LIMIT).expect("resumed");
    let flight = kernel
        .flight_progress(EntityId(AUBE), time(at + 5))
        .expect("asked")
        .expect("a flight");
    let turn = flight.turn.expect("a turn");
    assert!(!flight.runs_dry);
    assert!(flight.departure_ms < turn.end_ms && turn.end_ms < flight.switch_at_ms);
    // Continuous where the turn ends: less than the way of two milliseconds, at 100 km/s at most.
    let before = position(&kernel, AUBE, turn.end_ms - 1);
    let after = position(&kernel, AUBE, turn.end_ms + 1);
    close("x", before.0, after.0, 200);
    close("y", before.1, after.1, 200);

    let mut again = replayed;
    resume(&mut again, at + 5, number(AUBE), P1, LIMIT).expect("resumed");
    for kernel in [&mut kernel, &mut again] {
        kernel.advance_to(at + 400).expect("advanced");
        assert_eq!(only(kernel, ARRIVED).1["arrived_at"], flight.arrival_ms);
        assert!(facts(kernel, EXHAUSTED).is_empty());
    }
    assert_eq!(state_hash(&kernel, at + 400), state_hash(&again, at + 400));
}

#[test]
fn rt_t03_each_refusal_changes_nothing() {
    const MOORED: u64 = 32;
    const ELSEWHERE: u64 = 33;
    const OTHER_STATION: i64 = 5_006;
    let mut kernel = pair(TANK);
    accept(
        &mut kernel,
        vec![
            body("test_other", None),
            place(OTHER_STATION),
            FactPayload::PlaceBodyDeclared {
                place: id(OTHER_STATION),
                body: "test_other".to_string(),
                anchor: None,
                distance_m: None,
                angle_ndeg: None,
            },
        ],
    );
    register(&mut kernel, MOORED, B1, &[DRIVE, HOLD]);
    register(&mut kernel, ELSEWHERE, B1, &[DRIVE, HOLD]);
    fill(&mut kernel, 0, MOORED, TANK).expect("filled");
    fill(&mut kernel, 0, ELSEWHERE, TANK).expect("filled");
    let (aube, secours, moored) = (number(AUBE), number(SECOURS), number(MOORED));
    let other = number(ELSEWHERE);

    // Unknown vessels, whichever side.
    for unknown in [B1, -1, 999_999] {
        assert_refused(&mut kernel, 0, "flight_unknown_vessel", |k| {
            resume(k, 0, unknown, B1, LIMIT)
        });
        for (giver, receiver) in [(unknown, aube), (aube, unknown)] {
            assert_refused(&mut kernel, 0, "flight_unknown_vessel", |k| {
                transfer(k, 0, giver, receiver, 1)
            });
            assert_refused(&mut kernel, 0, "flight_unknown_vessel", |k| {
                tow(k, 0, giver, receiver, B1, LIMIT)
            });
        }
    }
    // Moored, then in flight.
    assert_refused(&mut kernel, 0, "flight_not_adrift", |k| {
        resume(k, 0, aube, P1, LIMIT)
    });
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    assert_refused(&mut kernel, 1, "flight_not_adrift", |k| {
        resume(k, 1, aube, B1, LIMIT)
    });
    kernel.advance_to(10).expect("advanced");
    cut(&mut kernel, 10, aube).expect("cut");

    // A vessel on its way to AUBE: it neither leaves nor is towed.
    join(&mut kernel, 10, secours, aube, LIMIT).expect("programmed");
    assert_refused(&mut kernel, 11, "flight_awaited", |k| {
        resume(k, 11, aube, B1, LIMIT)
    });
    assert_refused(&mut kernel, 11, "flight_not_alongside", |k| {
        tow(k, 11, secours, aube, B1, 7_000)
    });
    assert_refused(&mut kernel, 11, "flight_not_alongside", |k| {
        transfer(k, 11, secours, aube, 1)
    });
    // A second vessel arrives first, from nearby.
    kernel.advance_to(100).expect("advanced");
    join(&mut kernel, 100, other, aube, LIMIT).expect("programmed");
    assert_refused(&mut kernel, 101, "flight_awaited", |k| {
        tow(k, 101, secours, aube, B1, 7_000)
    });
    kernel.advance_to(1_000).expect("advanced");

    // Both alongside AUBE, which is adrift.
    for (giver, receiver) in [(aube, secours), (secours, other), (secours, moored)] {
        // Fuel goes both ways between two vessels alongside, whichever joined the other.
        if giver != aube {
            assert_refused(&mut kernel, 1_000, "flight_not_alongside", |k| {
                transfer(k, 1_000, giver, receiver, 1)
            });
        }
        assert_refused(&mut kernel, 1_000, "flight_not_alongside", |k| {
            tow(k, 1_000, giver, receiver, B1, 7_000)
        });
    }
    let held = fuel(&kernel, SECOURS, time(1_000));
    let room = TANK - fuel(&kernel, AUBE, time(1_000));
    for quantity in [0, -1, held + 1, room + 1] {
        assert_refused(&mut kernel, 1_000, "flight_bad_quantity", |k| {
            transfer(k, 1_000, secours, aube, quantity)
        });
    }
    for (destination, code) in [
        (OTHER_STATION, "travel_different_center"),
        (NOWHERE, "travel_unattached_place"),
        (-1, "space_unknown_place"),
    ] {
        assert_refused(&mut kernel, 1_000, code, |k| {
            resume(k, 1_000, aube, destination, LIMIT)
        });
        assert_refused(&mut kernel, 1_000, code, |k| {
            tow(k, 1_000, secours, aube, destination, 7_000)
        });
    }
    for (acceleration, code) in [
        (0, "flight_bad_acceleration"),
        (LIMIT + 1, "flight_acceleration_too_high"),
    ] {
        assert_refused(&mut kernel, 1_000, code, |k| {
            resume(k, 1_000, aube, B1, acceleration)
        });
        assert_refused(&mut kernel, 1_000, code, |k| {
            tow(k, 1_000, secours, aube, B1, acceleration)
        });
    }
    // A dry vessel neither leaves nor tows, nor does one that has given all its fuel.
    let mut emptied = dry_and_joined();
    let assert_empty = |kernel: &mut Kernel, vessel: u64| {
        assert_refused(kernel, 118, "flight_empty_tank", |k| {
            resume(k, 118, number(vessel), B1, LIMIT)
        });
    };
    assert_empty(&mut emptied, AUBE);
    let held = fuel(&emptied, SECOURS, time(118));
    transfer(&mut emptied, 118, secours, aube, held).expect("all of it");
    assert_empty(&mut emptied, SECOURS);
    assert_refused(&mut emptied, 118, "flight_empty_tank", |k| {
        tow(k, 118, secours, aube, B1, 7_000)
    });

    // In tow: no destination, departure, refuel, transfer, cut or rendezvous.
    tow(&mut kernel, 1_000, secours, aube, B1, 7_000).expect("towed");
    for tick in [1_001, 1_050] {
        assert_refused(&mut kernel, tick, "flight_not_moored", |k| {
            program(k, tick, AUBE, P1, LIMIT)
        });
        assert_refused(&mut kernel, tick, "flight_not_adrift", |k| {
            resume(k, tick, aube, B1, LIMIT)
        });
        assert_refused(&mut kernel, tick, "flight_not_moored_here", |k| {
            let values = [("vessel_id", aube), ("station", B1), ("quantity", 1)];
            send(k, tick, "vessel.refuel.completed", &values)
        });
        assert_refused(&mut kernel, tick, "flight_not_alongside", |k| {
            transfer(k, tick, other, aube, 1)
        });
        assert_refused(&mut kernel, tick, "flight_not_alongside", |k| {
            tow(k, tick, aube, secours, B1, 7_000)
        });
        assert_refused(&mut kernel, tick, "flight_not_flying", |k| {
            cut(k, tick, aube)
        });
        assert_refused(&mut kernel, tick, "flight_not_moored", |k| {
            join(k, tick, aube, secours, LIMIT)
        });
        assert_refused(&mut kernel, tick, "flight_target_not_adrift", |k| {
            join(k, tick, moored, aube, LIMIT)
        });
    }
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// RT-T04 (section 3.5): a tug that runs dry or is cut leaves both vessels drifting
/// together, and only a dry tug calls.
#[test]
fn rt_t04_a_dry_or_cut_tug_leaves_both_adrift_together() {
    // The rendezvous leaves the tug about 230 kg, too little for the tow.
    for (joiner_fuel, cut_at) in [(3_000, None), (TANK, Some(80))] {
        let mut kernel = pair(joiner_fuel);
        kernel
            .record_rules(0, market_support::distress_types(), Vec::new())
            .expect("admitted types");
        accept(
            &mut kernel,
            vec![FactPayload::DistressNatureDefined {
                nature: "fuel_exhaustion".to_string(),
                code: 1,
                designation: "distress.fuel_exhaustion".to_string(),
                transponder_code: 7_700,
                reason: common::reason(),
            }],
        );
        cast_adrift(&mut kernel);
        kernel.advance_to(20).expect("advanced");
        join(&mut kernel, 20, number(SECOURS), number(AUBE), LIMIT).expect("programmed");
        kernel.advance_to(60).expect("advanced");
        tow(&mut kernel, 60, number(SECOURS), number(AUBE), B1, 7_000).expect("towed");
        let towed_fuel = fuel(&kernel, AUBE, time(60));
        if let Some(tick) = cut_at {
            kernel.advance_to(tick).expect("advanced");
            cut(&mut kernel, tick, number(SECOURS)).expect("cut");
        }
        kernel.advance_to(300).expect("advanced");
        assert!(recorded(&kernel, ARRIVED).is_empty());
        for vessel in [AUBE, SECOURS] {
            assert_eq!(state(&kernel, vessel), VesselState::Adrift);
        }
        for time_ms in [time(300), time(900)] {
            assert_eq!(
                position(&kernel, AUBE, time_ms),
                position(&kernel, SECOURS, time_ms)
            );
        }
        assert_eq!(fuel(&kernel, AUBE, time(300)), towed_fuel);
        assert_eq!(kernel.programmed_destination(EntityId(AUBE)), Ok(None));
        assert_eq!(
            kernel.programmed_destination(EntityId(SECOURS)),
            Ok(Some(id(B1)))
        );
        let callers: Vec<_> = kernel
            .distress_calls()
            .iter()
            .map(|call| call.vessel)
            .collect();
        let expected = if cut_at.is_some() {
            assert!(fuel(&kernel, SECOURS, time(300)) > 0);
            Vec::new()
        } else {
            assert_eq!(fuel(&kernel, SECOURS, time(300)), 0);
            vec![EntityId(SECOURS)]
        };
        assert_eq!(callers, expected);
        assert_eq!(kernel.check_live_state(), Ok(()));
    }
}

/// Section 3.2: a departure leaves drifting the other vessels alongside the one that leaves.
#[test]
fn a_departure_leaves_the_other_vessels_alongside_adrift() {
    const THIRD: u64 = 32;
    let mut base = pair(TANK);
    register(&mut base, THIRD, B1, &[DRIVE, HOLD]);
    fill(&mut base, 0, THIRD, TANK).expect("filled");
    cast_adrift(&mut base);
    base.advance_to(20).expect("advanced");
    for vessel in [SECOURS, THIRD] {
        join(&mut base, 20, number(vessel), number(AUBE), LIMIT).expect("programmed");
    }
    base.advance_to(60).expect("advanced");
    let shared = position(&base, AUBE, time(90));

    // The vessel joined leaves, or one of them tows it.
    let mut resumed = base.clone();
    resume(&mut resumed, 60, number(AUBE), B1, LIMIT).expect("resumed");
    let mut towed = base.clone();
    tow(&mut towed, 60, number(SECOURS), number(AUBE), B1, 7_000).expect("towed");
    for (kernel, left) in [(resumed, vec![SECOURS, THIRD]), (towed, vec![THIRD])] {
        for vessel in left {
            assert_eq!(state(&kernel, vessel), VesselState::Adrift);
            assert_eq!(position(&kernel, vessel, time(90)), shared);
            assert!(
                kernel
                    .vessel_position(EntityId(vessel), time(60) - 1)
                    .is_err()
            );
        }
    }
    // One of them leaving moves no other.
    resume(&mut base, 60, number(THIRD), B1, LIMIT).expect("resumed");
    assert_eq!(state(&base, AUBE), VesselState::Adrift);
    assert_eq!(
        state(&base, SECOURS),
        VesselState::Alongside {
            target: EntityId(AUBE)
        }
    );
}

const FLEET: [u64; 8] = [11, 12, 13, 14, 15, 16, 17, 18];

#[derive(Debug, Default)]
struct Tally {
    resumptions: usize,
    transfers: usize,
    tows: usize,
    towed_home: usize,
    dry_tows: usize,
    cut_tows: usize,
}

/// A fleet, then random refuels, programmings, cuts, rendezvous, transfers, resumptions, tows
/// and time passing; refused attempts are part of the draw. Returns the fuel each accepted
/// cut must leave, in order.
fn random_run(seed: u64, check: &mut impl FnMut(&Kernel, u64, &[i64])) -> (Kernel, u64, Vec<i64>) {
    let mut kernel = world_of(SETUP);
    for vessel in FLEET {
        register(&mut kernel, vessel, B1, &[DRIVE]);
    }
    for vessel in FLEET {
        let quantity = between(seed, vessel, 0, TANK);
        fill(&mut kernel, 0, vessel, quantity).expect("filled");
    }
    let mut tick = 0;
    let mut left = Vec::new();
    for i in 0..400 {
        let draw = |k: u64, low, high| between(seed, 100 + 10 * i + k, low, high);
        tick += u64::try_from(draw(0, 0, 25)).unwrap();
        kernel.advance_to(tick).expect("advanced");
        let pick = |k: u64, among: &[u64]| {
            let last = i64::try_from(among.len()).unwrap() - 1;
            among[usize::try_from(draw(k, 0, last)).unwrap()]
        };
        let in_state = |wanted: fn(VesselState) -> bool| -> Vec<u64> {
            FLEET
                .into_iter()
                .filter(|vessel| wanted(state(&kernel, *vessel)))
                .collect()
        };
        let flying = in_state(|s| matches!(s, VesselState::InFlight { .. }));
        let adrift = in_state(|s| s == VesselState::Adrift);
        let joined = in_state(|s| matches!(s, VesselState::Alongside { .. }));
        // Most draws name a vessel the action may suit.
        let suited = |among: &[u64]| {
            if !among.is_empty() && draw(6, 0, 9) > 0 {
                pick(7, among)
            } else {
                pick(7, &FLEET)
            }
        };
        let station = STATIONS[usize::try_from(draw(4, 0, 2)).unwrap()];
        let before = kernel.fact_log().len();
        let outcome = match draw(2, 0, 13) {
            0 => {
                let vessel = pick(1, &FLEET);
                let berth = match kernel.moored_at(EntityId(vessel)) {
                    Some(berth) => number(berth.0),
                    None => B1,
                };
                let values = [
                    ("vessel_id", number(vessel)),
                    ("station", berth),
                    ("quantity", draw(3, 1, 20_000)),
                ];
                send(&mut kernel, tick, "vessel.refuel.completed", &values)
            }
            1 | 2 => program(
                &mut kernel,
                tick,
                pick(1, &FLEET),
                station,
                draw(5, 500, LIMIT),
            ),
            3 => {
                let vessel = suited(&flying);
                let held = fuel(&kernel, vessel, time(tick));
                let outcome = cut(&mut kernel, tick, number(vessel));
                if outcome.is_ok() {
                    left.push(held);
                }
                outcome
            }
            4..=6 => {
                let (vessel, target) = (pick(1, &FLEET), suited(&adrift));
                let acceleration = draw(5, 500, LIMIT);
                join(
                    &mut kernel,
                    tick,
                    number(vessel),
                    number(target),
                    acceleration,
                )
            }
            7 | 8 => {
                let vessel = if draw(8, 0, 1) == 0 {
                    suited(&adrift)
                } else {
                    suited(&joined)
                };
                resume(
                    &mut kernel,
                    tick,
                    number(vessel),
                    station,
                    draw(5, 500, LIMIT),
                )
            }
            action => {
                let vessel = suited(&joined);
                let target = match state(&kernel, vessel) {
                    VesselState::Alongside { target } if draw(8, 0, 9) > 0 => target.0,
                    _ => pick(1, &FLEET),
                };
                if action < 11 {
                    let quantity = draw(3, 1, 6_000);
                    transfer(&mut kernel, tick, number(vessel), number(target), quantity)
                } else {
                    let acceleration = draw(5, 500, 6_000);
                    tow(
                        &mut kernel,
                        tick,
                        number(vessel),
                        number(target),
                        station,
                        acceleration,
                    )
                }
            }
        };
        if outcome.is_err() {
            assert_eq!(kernel.fact_log().len(), before);
        }
        check(&kernel, tick, &left);
    }
    (kernel, tick, left)
}

/// Where the facts put a vessel.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Berth(i64),
    Flying {
        since: i64,
        toward: i64,
        joining: bool,
        towing: Option<i64>,
    },
    Arrived(i64),
    Adrift,
    Alongside(i64),
    Towed(i64),
}

/// Leaves drifting the other vessels alongside one of those that leave.
fn cast_off(fleet: &mut BTreeMap<i64, (Place, i64)>, leaving: &[i64]) {
    for (vessel, (place, _)) in fleet.iter_mut() {
        if matches!(place, Place::Alongside(joined) if leaving.contains(joined))
            && !leaving.contains(vessel)
        {
            *place = Place::Adrift;
        }
    }
}

/// Whether a vessel is on its way to join `target`.
fn awaited(fleet: &BTreeMap<i64, (Place, i64)>, target: i64) -> bool {
    fleet.values().any(|(place, _)| {
        matches!(place, Place::Flying { toward, joining: true, .. } if *toward == target)
    })
}

/// What the log says of each vessel, compared with what the kernel answers (RT-I1 to I3).
fn check_fleet(kernel: &Kernel, tick: u64, cuts: &[i64]) -> Tally {
    let mut tally = Tally::default();
    let mut fleet: BTreeMap<i64, (Place, i64)> = FLEET
        .iter()
        .map(|vessel| (number(*vessel), (Place::Berth(B1), 0)))
        .collect();
    let mut cut_count = 0;
    for fact in kernel.fact_log().iter() {
        let FactPayload::Declared(d) = fact.payload() else {
            continue;
        };
        let Some(&vessel) = d.fields.get("vessel_id") else {
            continue;
        };
        let since = i64::try_from(fact.tick()).unwrap() * TICK_MS;
        let (place, held) = fleet[&vessel];
        let field = |name: &str| d.fields[name];
        let name = d.fact.name.as_str();
        match name {
            "vessel.tank.filled" | "vessel.refuel.completed" => {
                assert!(matches!(place, Place::Berth(_)), "refuel away from a berth");
                fleet.get_mut(&vessel).unwrap().1 += field("quantity");
            }
            "vessel.destination.programmed" => match place {
                Place::Berth(_) if held > 0 => {
                    fleet.get_mut(&vessel).unwrap().0 = Place::Flying {
                        since,
                        toward: field("destination"),
                        joining: false,
                        towing: None,
                    };
                }
                Place::Berth(_) | Place::Adrift => {}
                other => panic!("programmed while {other:?}"),
            },
            RENDEZVOUS => {
                let target = field("target");
                assert!(
                    matches!(place, Place::Berth(_) | Place::Adrift | Place::Alongside(_))
                        && held > 0,
                    "{place:?}"
                );
                assert!(!awaited(&fleet, vessel), "an awaited vessel leaves");
                assert_eq!(fleet[&target].0, Place::Adrift);
                cast_off(&mut fleet, &[vessel]);
                fleet.get_mut(&vessel).unwrap().0 = Place::Flying {
                    since,
                    toward: target,
                    joining: true,
                    towing: None,
                };
            }
            RESUMED => {
                assert!(
                    matches!(place, Place::Adrift | Place::Alongside(_)) && held > 0,
                    "{place:?}"
                );
                assert!(!awaited(&fleet, vessel), "an awaited vessel leaves");
                cast_off(&mut fleet, &[vessel]);
                fleet.get_mut(&vessel).unwrap().0 = Place::Flying {
                    since,
                    toward: field("destination"),
                    joining: false,
                    towing: None,
                };
                tally.resumptions += 1;
            }
            TRANSFERRED => {
                let (receiver, quantity) = (field("receiver"), field("quantity"));
                assert!(
                    place == Place::Alongside(receiver)
                        || fleet[&receiver].0 == Place::Alongside(vessel),
                    "{place:?}"
                );
                assert!(quantity > 0);
                fleet.get_mut(&vessel).unwrap().1 -= quantity;
                fleet.get_mut(&receiver).unwrap().1 += quantity;
                assert!((0..=TANK).contains(&fleet[&receiver].1));
                tally.transfers += 1;
            }
            TOWED => {
                let towed = field("towed");
                assert_eq!(place, Place::Alongside(towed));
                assert!(held > 0 && !awaited(&fleet, towed));
                cast_off(&mut fleet, &[vessel, towed]);
                fleet.get_mut(&towed).unwrap().0 = Place::Towed(vessel);
                fleet.get_mut(&vessel).unwrap().0 = Place::Flying {
                    since,
                    toward: field("destination"),
                    joining: false,
                    towing: Some(towed),
                };
                tally.tows += 1;
            }
            CUT | EXHAUSTED => {
                let Place::Flying { towing, .. } = place else {
                    panic!("{name} while {place:?}");
                };
                let remaining = if name == CUT {
                    cut_count += 1;
                    let remaining = cuts[cut_count - 1];
                    assert!((0..=held).contains(&remaining));
                    remaining
                } else {
                    assert_eq!(held, field("burned"), "an exhaustion leaves nothing");
                    0
                };
                *fleet.get_mut(&vessel).unwrap() = (Place::Adrift, remaining);
                if let Some(towed) = towing {
                    fleet.get_mut(&towed).unwrap().0 = Place::Adrift;
                    if name == CUT {
                        tally.cut_tows += 1;
                    } else {
                        tally.dry_tows += 1;
                    }
                }
            }
            ARRIVED => {
                let Place::Flying {
                    joining: false,
                    towing,
                    ..
                } = place
                else {
                    panic!("an arrival while {place:?}");
                };
                let station = field("station");
                *fleet.get_mut(&vessel).unwrap() =
                    (Place::Arrived(station), held - field("burned"));
                if let Some(towed) = towing {
                    assert_eq!(fleet[&towed].0, Place::Towed(vessel));
                    fleet.get_mut(&towed).unwrap().0 = Place::Arrived(station);
                    tally.towed_home += 1;
                }
            }
            COMPLETED => {
                let Place::Flying {
                    toward,
                    joining: true,
                    ..
                } = place
                else {
                    panic!("a rendezvous ends without departure: {place:?}");
                };
                *fleet.get_mut(&vessel).unwrap() =
                    (Place::Alongside(toward), held - field("burned"));
            }
            "vessel.docking.completed" => {
                assert_eq!(place, Place::Arrived(field("station")));
                fleet.get_mut(&vessel).unwrap().0 = Place::Berth(field("station"));
            }
            other => panic!("{other}"),
        }
        assert!((0..=TANK).contains(&fleet[&vessel].1), "vessel {vessel}");
    }
    let now = time(tick);
    for vessel in FLEET {
        let (place, held) = fleet[&number(vessel)];
        match (state(kernel, vessel), place) {
            (VesselState::Moored { station }, Place::Berth(berth)) => {
                assert_eq!(number(station.0), berth);
                assert_eq!(fuel(kernel, vessel, now), held);
            }
            (VesselState::InFlight { destination, .. }, Place::Flying { since, toward, .. }) => {
                assert_eq!(number(destination.0), toward);
                assert_eq!(fuel(kernel, vessel, since), held);
                assert!((0..=held).contains(&fuel(kernel, vessel, now.max(since))));
            }
            (VesselState::Adrift, Place::Adrift) => {
                assert_eq!(fuel(kernel, vessel, now), held);
            }
            (VesselState::Alongside { target }, Place::Alongside(joined)) => {
                assert_eq!(number(target.0), joined);
                // RT-I2: the vessel joined drifts.
                assert_eq!(state(kernel, target.0), VesselState::Adrift);
                assert_eq!(fuel(kernel, vessel, now), held);
                assert_eq!(
                    position(kernel, vessel, now),
                    position(kernel, target.0, now)
                );
            }
            (VesselState::Towed { tug }, Place::Towed(by)) => {
                assert_eq!(number(tug.0), by);
                assert!(matches!(state(kernel, tug.0), VesselState::InFlight { .. }));
                assert_eq!(fuel(kernel, vessel, now), held);
                assert_eq!(position(kernel, vessel, now), position(kernel, tug.0, now));
            }
            (answered, place) => panic!("vessel {vessel}: {answered:?}, facts say {place:?}"),
        }
    }
    tally
}

/// RT-T02 (RT-I1 to I3): on random runs, the invariants hold after each draw.
#[test]
fn rt_t02_the_invariants_hold_on_random_runs() {
    let mut total = Tally::default();
    for seed in 0..32 {
        let (mut kernel, last, cuts) = random_run(seed, &mut |kernel, tick, cuts| {
            check_fleet(kernel, tick, cuts);
        });
        let end = last + 100_000;
        kernel.advance_to(end).expect("advanced");
        let counted = check_fleet(&kernel, end, &cuts);
        assert_eq!(kernel.check_live_state(), Ok(()), "seed {seed}");
        total.resumptions += counted.resumptions;
        total.transfers += counted.transfers;
        total.tows += counted.tows;
        total.towed_home += counted.towed_home;
        total.dry_tows += counted.dry_tows;
        total.cut_tows += counted.cut_tows;
    }
    // The runs exercise what they check.
    assert!(
        total.resumptions > 50
            && total.transfers > 30
            && total.tows > 30
            && total.towed_home > 10
            && total.dry_tows > 0
            && total.cut_tows > 0,
        "{total:?}"
    );
}

/// RT-T05 (RT-I4): the same draws give the same facts; a replay of the log and a restart from
/// a snapshot taken during a tow give the same facts and states.
#[test]
fn rt_t05_replay_and_snapshot_give_the_same_states() {
    let run = || random_run(3, &mut |_, _, _| {}).0;
    assert_eq!(run().fact_log(), run().fact_log());

    let mut kernel = alongside(TANK, 60);
    tow(&mut kernel, 60, number(SECOURS), number(AUBE), B1, 7_000).expect("towed");
    kernel.advance_to(70).expect("advanced");
    let snapshot = kernel.snapshot(70).expect("taken");
    let log = kernel.fact_log().clone();
    let restored = Kernel::restore(&snapshot, log.clone(), log.head()).expect("restored");
    let mut replayed = kernel.clone();
    replayed.rebuild_live_state();
    let seen = |kernel: &Kernel, tick: u64| {
        [AUBE, SECOURS].map(|vessel| {
            (
                state(kernel, vessel),
                fuel(kernel, vessel, time(tick)),
                position(kernel, vessel, time(tick)),
            )
        })
    };
    assert_eq!(seen(&restored, 70), seen(&kernel, 70));
    assert_eq!(seen(&replayed, 70), seen(&kernel, 70));
    kernel.advance_to(200).expect("advanced");
    for mut other in [restored, replayed] {
        other.advance_to(200).expect("advanced");
        assert_eq!(other.fact_log(), kernel.fact_log());
        assert_eq!(seen(&other, 200), seen(&kernel, 200));
        assert_eq!(state_hash(&other, 200), state_hash(&kernel, 200));
        assert_eq!(other.check_live_state(), Ok(()));
    }
    assert_eq!(recorded(&kernel, ARRIVED).len(), 1);
}

/// RT-T06 (section 3.1): no rule emits these facts.
#[test]
fn rt_t06_no_rule_emits_these_facts() {
    let mut kernel = pair(TANK);
    for emitted in [RESUMED, TRANSFERRED, TOWED] {
        let mut definition = market_support::rules().remove(0);
        definition.key = "test_resumption".to_string();
        definition.emissions[0].fact = TypeRef {
            name: emitted.to_string(),
            version: 1,
        };
        let before = kernel.fact_log().clone();
        let refused = kernel
            .record_rules(0, Vec::new(), vec![definition])
            .expect_err("refused");
        let SubmitError::Admission(error) = refused else {
            panic!("{emitted}: {refused:?}");
        };
        assert_eq!(error.cause, AdmissionCause::UnhandledType, "{emitted}");
        assert_eq!(kernel.fact_log(), &before);
    }
}
