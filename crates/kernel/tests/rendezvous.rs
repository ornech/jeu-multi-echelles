//! Technical guarantees of `specs/noyau/rendez-vous.md`, section 6, RV-T01 to RV-T07, RV-T09, RV-T10, RV-T13.
//! RV-T08 is carried by the frozen reference hashes (`live_state_reference.rs`,
//! `canonical_reference.rs`), which this component leaves unchanged. The world is that of the
//! flight tests.

mod common;
mod flight_support;
mod market_support;

use std::collections::BTreeMap;

use flight_support::*;
use kernel::{
    AdmissionCause, EntityId, Fact, FactPayload, Kernel, PlaceAnchor, SubmitError, TypeRef,
    VesselState, philox4x64_10,
};
use market_support::TICK_MS;

const CUT: &str = "vessel.engine.cut";
const PROGRAMMED: &str = "vessel.rendezvous.programmed";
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
    send(kernel, tick, PROGRAMMED, &values)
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

/// RV-T01: the control values of section 3.7.
#[test]
fn rv_t01_the_control_values_are_found_again() {
    let mut kernel = pair(TANK);
    cast_adrift(&mut kernel);
    close(
        "burned at the cut",
        TANK - fuel(&kernel, AUBE, time(10)),
        367,
        1,
    );
    let start = position(&kernel, AUBE, time(10));
    close("x at the cut", start.0, -21_843_123, 500);
    close("y at the cut", start.1, -7_355_120, 500);
    // Over a thousand seconds, the metres travelled are the speed in mm/s.
    let later = position(&kernel, AUBE, time(10) + 1_000_000);
    close("velocity x", later.0 - start.0, 2_617_938, 1_000);
    close("velocity y", later.1 - start.1, 658_124, 1_000);

    kernel.advance_to(20).expect("advanced");
    join(&mut kernel, 20, number(SECOURS), number(AUBE), LIMIT).expect("programmed");
    kernel.advance_to(118).expect("advanced");
    let (tick, done) = only(&kernel, COMPLETED);
    assert_eq!(tick, 48);
    close("duration", done["arrived_at"] - time(20), 1_646_052, 20);
    close("burned", done["burned"], 1_660, 1);
    for vessel in [AUBE, SECOURS] {
        let at = position(&kernel, vessel, 7_080_000);
        close("x alongside", at.0, -4_878_885, 500);
        close("y alongside", at.1, -3_090_476, 500);
    }

    let mut kernel = pair(1_000);
    cast_adrift(&mut kernel);
    kernel.advance_to(20).expect("advanced");
    join(&mut kernel, 20, number(SECOURS), number(AUBE), LIMIT).expect("programmed");
    kernel.advance_to(36).expect("advanced");
    let (tick, dry) = only(&kernel, EXHAUSTED);
    assert_eq!(tick, 36);
    close("dry", dry["dry_at"], 2_101_026, 20);
    assert_eq!(dry["burned"], 1_000);
}

fn only(kernel: &Kernel, name: &str) -> (u64, BTreeMap<String, i64>) {
    let mut found = facts(kernel, name);
    assert_eq!(found.len(), 1, "{name}: {found:?}");
    found.remove(0)
}

/// RV-T02 (RV-I2): after random cuts and departures, the vessel reaches its target at its
/// velocity: just before the end, a full braking covers at least the gap between them.
#[test]
fn rv_t02_a_rendezvous_ends_at_the_position_and_velocity_of_the_target() {
    // Long enough for a velocity left of 1 m/s to show, short enough to stay in the braking.
    const BEFORE_MS: i64 = 20_000;
    let (mut joined, mut dry) = (0, 0);
    for seed in 0..60 {
        let mut kernel = pair(TANK);
        let destination = if seed % 3 == 0 { R1 } else { P1 };
        let pushed = between(seed, 0, 981, LIMIT);
        program(&mut kernel, 0, AUBE, destination, pushed).expect("programmed");
        let cut_at = u64::try_from(between(seed, 1, 1, 50)).unwrap();
        kernel.advance_to(cut_at).expect("advanced");
        cut(&mut kernel, cut_at, number(AUBE)).expect("cut");
        let departure = cut_at + u64::try_from(between(seed, 2, 0, 600)).unwrap();
        kernel.advance_to(departure).expect("advanced");
        let acceleration = between(seed, 3, 981, LIMIT);
        join(
            &mut kernel,
            departure,
            number(SECOURS),
            number(AUBE),
            acceleration,
        )
        .expect("programmed");
        let mut ahead = kernel.clone();
        ahead.advance_to(departure + 100_000).expect("advanced");
        let Some((_, done)) = facts(&ahead, COMPLETED).pop() else {
            assert_eq!(recorded(&ahead, EXHAUSTED).len(), 1, "seed {seed}");
            dry += 1;
            continue;
        };
        joined += 1;
        assert_eq!(
            state(&ahead, SECOURS),
            VesselState::Alongside {
                target: EntityId(AUBE)
            }
        );
        // Still in flight in `kernel`: its position comes from the trajectory, not the target.
        let end = done["arrived_at"];
        // A target barely out of its berth is joined in less than that.
        for before in [0, BEFORE_MS.min(end - time(departure))] {
            let found = position(&kernel, SECOURS, end - before);
            let target = position(&kernel, AUBE, end - before);
            let (x, y) = (found.0 - target.0, found.1 - target.1);
            let gap = (x * x + y * y).isqrt();
            let braking = acceleration * before.pow(2) / 2_000_000_000;
            assert!(gap <= braking + 2, "seed {seed}, {before} ms before: {gap}");
        }
    }
    assert!(joined > 40, "{joined} joined, {dry} dry");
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

/// RV-T03: each refusal of section 3.6, and what neither a vessel in flight to another nor a
/// vessel alongside can do.
#[test]
fn rv_t03_each_refusal_changes_nothing() {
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
    register(&mut kernel, ELSEWHERE, OTHER_STATION, &[DRIVE, HOLD]);
    fill(&mut kernel, 0, ELSEWHERE, TANK).expect("filled");
    let (aube, secours, moored) = (number(AUBE), number(SECOURS), number(MOORED));

    // The target is moored, then in flight.
    assert_refused(&mut kernel, 0, "flight_target_not_adrift", |k| {
        join(k, 0, secours, aube, LIMIT)
    });
    assert_refused(&mut kernel, 0, "flight_target_not_adrift", |k| {
        join(k, 0, secours, secours, LIMIT)
    });
    assert_refused(&mut kernel, 0, "flight_not_flying", |k| cut(k, 0, aube));
    program(&mut kernel, 0, AUBE, P1, LIMIT).expect("programmed");
    assert_refused(&mut kernel, 1, "flight_target_not_adrift", |k| {
        join(k, 1, secours, aube, LIMIT)
    });
    assert_refused(&mut kernel, 1, "flight_not_moored", |k| {
        join(k, 1, aube, secours, LIMIT)
    });
    kernel.advance_to(10).expect("advanced");
    cut(&mut kernel, 10, aube).expect("cut");

    // The target is adrift.
    assert_refused(&mut kernel, 10, "flight_not_flying", |k| cut(k, 10, aube));
    assert_refused(&mut kernel, 10, "flight_not_moored", |k| {
        join(k, 10, aube, aube, LIMIT)
    });
    for unknown in [B1, -1, 999_999] {
        assert_refused(&mut kernel, 10, "flight_unknown_vessel", |k| {
            cut(k, 10, unknown)
        });
        assert_refused(&mut kernel, 10, "flight_unknown_vessel", |k| {
            join(k, 10, unknown, aube, LIMIT)
        });
        assert_refused(&mut kernel, 10, "flight_unknown_vessel", |k| {
            join(k, 10, secours, unknown, LIMIT)
        });
    }
    assert_refused(&mut kernel, 10, "flight_empty_tank", |k| {
        join(k, 10, moored, aube, LIMIT)
    });
    assert_refused(&mut kernel, 10, "travel_different_center", |k| {
        join(k, 10, number(ELSEWHERE), aube, LIMIT)
    });
    assert_refused(&mut kernel, 10, "flight_bad_acceleration", |k| {
        join(k, 10, secours, aube, 0)
    });
    assert_refused(&mut kernel, 10, "flight_acceleration_too_high", |k| {
        join(k, 10, secours, aube, LIMIT + 1)
    });

    // In flight to a vessel, then alongside: no destination, rendezvous, refuel or cut.
    join(&mut kernel, 10, secours, aube, LIMIT).expect("programmed");
    for tick in [11, 100] {
        assert_refused(&mut kernel, tick, "flight_not_moored", |k| {
            program(k, tick, SECOURS, P1, LIMIT)
        });
        assert_refused(&mut kernel, tick, "flight_not_moored", |k| {
            join(k, tick, secours, aube, LIMIT)
        });
        assert_refused(&mut kernel, tick, "flight_not_moored_here", |k| {
            let values = [("vessel_id", secours), ("station", B1), ("quantity", 1)];
            send(k, tick, "vessel.refuel.completed", &values)
        });
    }
    assert_eq!(
        state(&kernel, SECOURS),
        VesselState::Alongside {
            target: EntityId(AUBE)
        }
    );
    assert_refused(&mut kernel, 100, "flight_not_flying", |k| {
        cut(k, 100, secours)
    });
    // A vessel alongside is not adrift; the one it joined may be joined again.
    fill(&mut kernel, 100, MOORED, TANK).expect("filled");
    assert_refused(&mut kernel, 100, "flight_target_not_adrift", |k| {
        join(k, 100, moored, secours, LIMIT)
    });
    join(&mut kernel, 100, moored, aube, LIMIT).expect("a second vessel");
    kernel.advance_to(1_000).expect("advanced");
    for vessel in [SECOURS, MOORED] {
        assert_eq!(
            state(&kernel, vessel),
            VesselState::Alongside {
                target: EntityId(AUBE)
            }
        );
    }
    assert_eq!(kernel.check_live_state(), Ok(()));
}

const FLEET: [u64; 10] = [11, 12, 13, 14, 15, 16, 17, 18, 19, 20];

#[derive(Debug, Default)]
struct Tally {
    departures: usize,
    arrivals: usize,
    joined: usize,
    exhaustions: usize,
    cuts: usize,
}

/// A fleet, then random refuels, programmings, cuts, rendezvous and time passing; refused
/// attempts are part of the draw. Returns the fuel each accepted cut must leave, in order.
fn random_run(seed: u64, check: &mut impl FnMut(&Kernel, u64, &[i64])) -> (Kernel, u64, Vec<i64>) {
    let mut kernel = world_of(SETUP);
    for vessel in FLEET {
        register(&mut kernel, vessel, B1, &[DRIVE]);
    }
    for vessel in FLEET {
        let quantity = between(seed, vessel, 0, 12_000);
        fill(&mut kernel, 0, vessel, quantity).expect("filled");
    }
    let mut tick = 0;
    let mut left = Vec::new();
    for i in 0..250 {
        let draw = |k: u64, low, high| between(seed, 100 + 10 * i + k, low, high);
        tick += u64::try_from(draw(0, 0, 15)).unwrap();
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
        let mut vessel = pick(1, &FLEET);
        let before = kernel.fact_log().len();
        let outcome = match draw(2, 0, 9) {
            0 => {
                let station = match kernel.moored_at(EntityId(vessel)) {
                    Some(berth) => number(berth.0),
                    None => B1,
                };
                let values = [
                    ("vessel_id", number(vessel)),
                    ("station", station),
                    ("quantity", draw(3, 1, 9_000)),
                ];
                send(&mut kernel, tick, "vessel.refuel.completed", &values)
            }
            1..=4 => {
                let destination = STATIONS[usize::try_from(draw(4, 0, 2)).unwrap()];
                program(&mut kernel, tick, vessel, destination, draw(5, 500, LIMIT))
            }
            5 => {
                if !flying.is_empty() && draw(6, 0, 9) > 0 {
                    vessel = pick(7, &flying);
                }
                let held = fuel(&kernel, vessel, time(tick));
                let outcome = cut(&mut kernel, tick, number(vessel));
                if outcome.is_ok() {
                    left.push(held);
                }
                outcome
            }
            _ => {
                let target = if !adrift.is_empty() && draw(6, 0, 9) > 0 {
                    pick(7, &adrift)
                } else {
                    pick(7, &FLEET)
                };
                join(
                    &mut kernel,
                    tick,
                    number(vessel),
                    number(target),
                    draw(5, 500, LIMIT),
                )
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
    },
    Arrived(i64),
    Adrift,
    Alongside(i64),
}

/// What the log says of each vessel, compared with what the kernel answers: the fuel
/// balances, a vessel stands in one state and each departure has one end at most.
fn check_fleet(kernel: &Kernel, tick: u64, cuts: &[i64]) -> Tally {
    let mut tally = Tally::default();
    let mut fleet: BTreeMap<i64, (Place, i64)> = FLEET
        .iter()
        .map(|vessel| (number(*vessel), (Place::Berth(B1), 0)))
        .collect();
    for fact in kernel.fact_log().iter() {
        let FactPayload::Declared(d) = fact.payload() else {
            continue;
        };
        let Some(&vessel) = d.fields.get("vessel_id") else {
            continue;
        };
        let target = d.fields.get("target").copied();
        let target_adrift = target.is_some_and(|id| fleet[&id].0 == Place::Adrift);
        if d.fact.name == PROGRAMMED {
            // Those alongside the vessel that leaves drift on.
            for (place, _) in fleet.values_mut() {
                if *place == Place::Alongside(vessel) {
                    *place = Place::Adrift;
                }
            }
        }
        let (place, held) = fleet.get_mut(&vessel).expect("a vessel of the fleet");
        let since = i64::try_from(fact.tick()).unwrap() * TICK_MS;
        match d.fact.name.as_str() {
            "vessel.tank.filled" | "vessel.refuel.completed" => {
                assert!(matches!(place, Place::Berth(_)), "refuel away from a berth");
                *held += d.fields["quantity"];
            }
            "vessel.destination.programmed" => match place {
                Place::Berth(_) if *held > 0 => {
                    let toward = d.fields["destination"];
                    *place = Place::Flying {
                        since,
                        toward,
                        joining: false,
                    };
                    tally.departures += 1;
                }
                Place::Berth(_) | Place::Adrift => {}
                other => panic!("programmed while {other:?}"),
            },
            PROGRAMMED => {
                assert!(
                    matches!(place, Place::Berth(_) | Place::Adrift | Place::Alongside(_))
                        && *held > 0,
                    "{place:?}"
                );
                assert!(target_adrift, "joins a vessel that is not adrift");
                *place = Place::Flying {
                    since,
                    toward: target.unwrap(),
                    joining: true,
                };
                tally.departures += 1;
            }
            CUT => {
                assert!(matches!(place, Place::Flying { .. }), "{place:?}");
                let remaining = cuts[tally.cuts];
                assert!((0..=*held).contains(&remaining));
                *held = remaining;
                *place = Place::Adrift;
                tally.cuts += 1;
            }
            "vessel.flight.arrived" => {
                assert!(matches!(place, Place::Flying { joining: false, .. }));
                *held -= d.fields["burned"];
                *place = Place::Arrived(d.fields["station"]);
                tally.arrivals += 1;
            }
            COMPLETED => {
                let Place::Flying {
                    toward,
                    joining: true,
                    ..
                } = *place
                else {
                    panic!("a rendezvous ends without departure: {place:?}");
                };
                assert_eq!(target, Some(toward));
                *held -= d.fields["burned"];
                *place = Place::Alongside(toward);
                tally.joined += 1;
            }
            EXHAUSTED => {
                assert!(matches!(place, Place::Flying { .. }), "{place:?}");
                *held -= d.fields["burned"];
                assert_eq!(*held, 0, "an exhaustion leaves nothing");
                *place = Place::Adrift;
                tally.exhaustions += 1;
            }
            "vessel.docking.completed" => {
                assert_eq!(*place, Place::Arrived(d.fields["station"]));
                *place = Place::Berth(d.fields["station"]);
            }
            other => panic!("{other}"),
        }
        assert!((0..=TANK).contains(held), "vessel {vessel}: {held}");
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
                assert_eq!(fuel(kernel, vessel, now), held);
                assert_eq!(
                    position(kernel, vessel, now),
                    position(kernel, target.0, now)
                );
            }
            (answered, place) => panic!("vessel {vessel}: {answered:?}, facts say {place:?}"),
        }
    }
    tally
}

/// RV-T04 (RV-I1, RV-I3): on random runs, the fuel balances and each departure has one end.
#[test]
fn rv_t04_fuel_balances_and_each_departure_has_one_end() {
    let mut total = Tally::default();
    for seed in 0..12 {
        let (mut kernel, last, cuts) = random_run(seed, &mut |kernel, tick, cuts| {
            check_fleet(kernel, tick, cuts);
        });
        let end = last + 100_000;
        kernel.advance_to(end).expect("advanced");
        let counted = check_fleet(&kernel, end, &cuts);
        // Long after the last departure, nothing is still flying.
        assert_eq!(
            counted.departures,
            counted.arrivals + counted.joined + counted.exhaustions + counted.cuts,
            "seed {seed}"
        );
        assert_eq!(kernel.check_live_state(), Ok(()), "seed {seed}");
        total.departures += counted.departures;
        total.arrivals += counted.arrivals;
        total.joined += counted.joined;
        total.exhaustions += counted.exhaustions;
        total.cuts += counted.cuts;
    }
    // The runs exercise what they check.
    assert!(
        total.arrivals > 30 && total.joined > 20 && total.exhaustions > 10 && total.cuts > 20,
        "{total:?}"
    );
}

/// RV-T05 (RV-I4): a replay of the log and a restart from a snapshot taken during a
/// rendezvous or alongside give the same facts and states.
#[test]
fn rv_t05_replay_and_snapshot_give_the_same_states() {
    // On the way to the target, then alongside it.
    for tick in [30, 70] {
        let mut kernel = pair(TANK);
        cast_adrift(&mut kernel);
        kernel.advance_to(20).expect("advanced");
        join(&mut kernel, 20, number(SECOURS), number(AUBE), LIMIT).expect("programmed");
        kernel.advance_to(tick).expect("advanced");
        let snapshot = kernel.snapshot(tick).expect("taken");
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
        assert_eq!(seen(&restored, tick), seen(&kernel, tick));
        assert_eq!(seen(&replayed, tick), seen(&kernel, tick));
        kernel.advance_to(200).expect("advanced");
        for mut other in [restored, replayed] {
            other.advance_to(200).expect("advanced");
            assert_eq!(other.fact_log(), kernel.fact_log(), "snapshot at {tick}");
            assert_eq!(seen(&other, 200), seen(&kernel, 200));
            assert_eq!(state_hash(&other, 200), state_hash(&kernel, 200));
            assert_eq!(other.check_live_state(), Ok(()));
        }
        assert_eq!(recorded(&kernel, COMPLETED).len(), 1);
    }
}

/// RV-T06 (section 3.1): no rule emits these facts, and that of the engine is not injected.
#[test]
fn rv_t06_no_rule_emits_these_facts_and_the_completion_is_not_injected() {
    let mut kernel = pair(TANK);
    for emitted in [CUT, PROGRAMMED, COMPLETED] {
        let mut definition = market_support::rules().remove(0);
        definition.key = "test_rendezvous".to_string();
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
    let before = kernel.fact_log().clone();
    let values = [
        ("vessel_id", number(SECOURS)),
        ("target", number(AUBE)),
        ("arrived_at", 0),
        ("burned", 0),
    ];
    assert_eq!(
        send(&mut kernel, 0, COMPLETED, &values),
        Err(SubmitError::EmitterNotAllowed)
    );
    assert_eq!(kernel.fact_log(), &before);
}

/// RV-T07 (section 3.4): a rendezvous short of fuel ends dry, and the vessel calls.
#[test]
fn rv_t07_a_rendezvous_short_of_fuel_ends_with_a_distress_call() {
    let mut kernel = pair(1_000);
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
    kernel.advance_to(100).expect("advanced");
    assert!(recorded(&kernel, COMPLETED).is_empty());
    assert_eq!(state(&kernel, SECOURS), VesselState::Adrift);
    assert_eq!(fuel(&kernel, SECOURS, time(100)), 0);
    // A cut engine calls nobody: the only call is that of the dry vessel.
    let calls: Vec<_> = kernel
        .distress_calls()
        .iter()
        .map(|call| (call.vessel, call.since_ms))
        .collect();
    assert_eq!(calls, [(EntityId(SECOURS), time(36))]);
}

/// Section 3.4: leaving for a rendezvous erases the destination programmed at the berth.
#[test]
fn a_departure_for_a_rendezvous_erases_the_programmed_destination() {
    let mut kernel = pair(0);
    cast_adrift(&mut kernel);
    // Programmed with an empty tank: recorded, without departure.
    program(&mut kernel, 10, SECOURS, P1, LIMIT).expect("programmed");
    let values = [
        ("vessel_id", number(SECOURS)),
        ("station", B1),
        ("quantity", TANK),
    ];
    send(&mut kernel, 10, "vessel.refuel.completed", &values).expect("refuelled");
    let destination = |kernel: &Kernel| kernel.programmed_destination(EntityId(SECOURS));
    assert_eq!(destination(&kernel), Ok(Some(id(P1))));
    join(&mut kernel, 10, number(SECOURS), number(AUBE), LIMIT).expect("programmed");
    assert_eq!(destination(&kernel), Ok(None));
    // The cut keeps that of the vessel adrift.
    assert_eq!(
        kernel.programmed_destination(EntityId(AUBE)),
        Ok(Some(id(P1)))
    );
}

fn pursue(kernel: &mut Kernel, tick: u64, vessel: u64, target: u64) -> Result<(), SubmitError> {
    let values = [
        ("vessel_id", number(vessel)),
        ("target", number(target)),
        ("acceleration", LIMIT),
        ("pursuit", 1),
    ];
    send(kernel, tick, PROGRAMMED, &values)
}

/// RV-T09 (section 3.4 bis): a vessel under thrust is joined where it is at that moment, and at
/// its velocity; the one that joins it is left adrift there.
#[test]
fn rv_t09_a_vessel_under_thrust_is_joined_on_its_way() {
    for departure in [1, 5] {
        let mut kernel = pair(TANK);
        program(&mut kernel, 0, AUBE, P1, LIMIT / 10).expect("programmed");
        kernel.advance_to(departure).expect("advanced");
        pursue(&mut kernel, departure, SECOURS, AUBE).expect("programmed");
        let under_way = kernel.clone();
        kernel.advance_to(2_000).expect("advanced");
        let (_, done) = only(&kernel, COMPLETED);
        let (_, arrived) = only(&kernel, "vessel.flight.arrived");
        let end = done["arrived_at"];
        assert!(end < arrived["arrived_at"], "joined on its way");
        assert_eq!(state(&kernel, SECOURS), VesselState::Adrift);
        let found = position(&under_way, SECOURS, end);
        let target = position(&under_way, AUBE, end);
        close("x", found.0, target.0, 2);
        close("y", found.1, target.1, 2);
        // A second later, one gap of the thrust that goes on at most.
        let (found, target) = (
            position(&kernel, SECOURS, end + 1_000),
            position(&under_way, AUBE, end + 1_000),
        );
        close("x after", found.0, target.0, 5);
        close("y after", found.1, target.1, 5);
        assert_eq!(kernel.check_live_state(), Ok(()));
    }
}

/// RV-T10 (section 3.4 bis): a vessel already in flight turns to the one it joins; one at a berth
/// cannot be joined.
#[test]
fn rv_t10_a_vessel_in_flight_turns_to_the_one_it_joins() {
    let mut kernel = pair(TANK);
    cast_adrift(&mut kernel);
    assert_refused(&mut kernel, 10, "flight_target_not_adrift", |k| {
        pursue(k, 10, AUBE, SECOURS)
    });
    program(&mut kernel, 10, SECOURS, P1, LIMIT).expect("programmed");
    kernel.advance_to(15).expect("advanced");
    pursue(&mut kernel, 15, SECOURS, AUBE).expect("programmed");
    kernel.advance_to(2_000).expect("advanced");
    assert_eq!(
        state(&kernel, SECOURS),
        VesselState::Alongside {
            target: EntityId(AUBE)
        }
    );
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// A base on the ground of a moon, the centre of that moon, and a vessel too large for docks.
const GROUND: i64 = 5_010;
const CENTRE: i64 = 5_011;
const GIANT: u64 = 32;
const MOON_RADIUS_M: i64 = 1_000_000;

/// SECOURS at B1, and GIANT on its way from B1 to the base, where it waits without a dock.
fn towards_the_ground() -> Kernel {
    let mut kernel = pair(TANK);
    let mut moon = body("test_moon", Some((30_000_000, 100_000_000_000, 0)));
    if let FactPayload::SpaceBodyDefined {
        rotation_initial_ndeg,
        rotation_ndeg_per_day,
        ..
    } = &mut moon
    {
        *rotation_initial_ndeg = Some(0);
        *rotation_ndeg_per_day = Some(360_000_000_000);
    }
    let attached = |station, anchor, distance_m, angle_ndeg| FactPayload::PlaceBodyDeclared {
        place: id(station),
        body: "test_moon".to_string(),
        anchor,
        distance_m,
        angle_ndeg,
    };
    let mut facts = vec![moon, place(GROUND), place(CENTRE)];
    let turning = Some(PlaceAnchor::Rotation);
    facts.push(attached(GROUND, turning, Some(MOON_RADIUS_M), Some(0)));
    facts.push(attached(CENTRE, None, None, None));
    facts.extend(class_facts(GIANT, &[DRIVE, HOLD], Some(false)));
    facts.extend(registration(GIANT, B1, &[DRIVE, HOLD]));
    accept(&mut kernel, facts);
    fill(&mut kernel, 0, GIANT, TANK).expect("filled");
    program(&mut kernel, 0, GIANT, GROUND, LIMIT / 10).expect("programmed");
    kernel
}

/// Metres between `vessel` and the ground of the moon.
fn height(kernel: &Kernel, vessel: u64, time_ms: i64) -> i64 {
    let (x, y) = position(kernel, vessel, time_ms);
    let centre = kernel
        .place_position(id(CENTRE), time_ms)
        .expect("a centre");
    let (dx, dy) = (i128::from(x - centre.x_m), i128::from(y - centre.y_m));
    i64::try_from((dx * dx + dy * dy).isqrt()).unwrap() - MOON_RADIUS_M
}

/// RV-T13 (section 3.4 bis): joining a vessel that waits at a base of the ground, or lands there,
/// ends above the base and stays there: never on the ground, nor on a way that meets it.
#[test]
fn rv_t13_a_vessel_at_a_base_of_the_ground_is_joined_above_it() {
    let landed = {
        let mut kernel = towards_the_ground();
        kernel.advance_to(2_000).expect("advanced");
        let (tick, _) = only(&kernel, "vessel.flight.arrived");
        tick
    };
    for leaving in [landed - 40, landed - 10, landed - 2, landed + 5] {
        let mut kernel = towards_the_ground();
        kernel.advance_to(leaving).expect("advanced");
        pursue(&mut kernel, leaving, SECOURS, GIANT).expect("programmed");
        let under_way = kernel.clone();
        kernel.advance_to(landed + 2_000).expect("advanced");
        let (_, done) = only(&kernel, COMPLETED);
        let end = done["arrived_at"];
        for step in 0..=100 {
            let at = time(leaving) + (end - time(leaving)) * step / 100;
            assert!(height(&under_way, SECOURS, at) > 0, "{step} % of the way");
        }
        assert_eq!(state(&kernel, SECOURS), VesselState::Adrift);
        for later in [landed + 2_000, landed + 5_000] {
            close("height", height(&kernel, SECOURS, time(later)), 12_000, 5);
        }
        assert_eq!(kernel.check_live_state(), Ok(()));

        // It leaves from there, and can be cut loose.
        let mut leaves = kernel.clone();
        let now = landed + 2_000;
        pursue(&mut leaves, now, SECOURS, AUBE).expect_err("AUBE is moored");
        cut(&mut leaves, now, number(SECOURS)).expect("cut");
        assert_eq!(state(&leaves, SECOURS), VesselState::Adrift);
        close("cut", height(&leaves, SECOURS, time(now)), 12_000, 5);
    }
}
