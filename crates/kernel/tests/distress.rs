//! Technical guarantees of `specs/noyau/appels-de-detresse.md`, section 6, DS-T03 to DS-T08
//! and DS-T10. DS-T01 and DS-T02 belong to the loader, and DS-T09 is carried by the frozen
//! reference hashes (`live_state_reference.rs`, `canonical_reference.rs`), which this
//! component leaves unchanged. The world is that of the flight tests.

mod common;
mod flight_support;
mod market_support;

use std::collections::BTreeMap;

use flight_support::*;
use kernel::{
    AdmissionCause, DefinitionError, DistressCall, DistressError, EntityId, Fact, FactPayload,
    Kernel, SubmitError, TypeRef, philox4x64_10,
};
use market_support::TICK_MS;

/// Name, code and transponder code of the natures of the tests.
const NATURES: [(&str, i64, i64); 3] = [
    ("fuel_exhaustion", 1, 7_700),
    ("test_leak", 2, 7_700),
    ("test_boarding", 3, 7_500),
];
const DRY: i64 = 1;
const LEAK: i64 = 2;
const BOARDING: i64 = 3;
const FLEET: [u64; 3] = [AUBE, 31, 32];
const DECLARED: &str = "vessel.distress.declared";
const CANCELLED: &str = "vessel.distress.cancelled";
const EXHAUSTED: &str = "vessel.flight.exhausted";
/// Little enough fuel to run dry on the way from B1 to P1, during tick 29.
const SHORT: i64 = 1_000;

fn nature(name: &str, code: i64, transponder_code: i64) -> FactPayload {
    FactPayload::DistressNatureDefined {
        nature: name.to_string(),
        code,
        designation: format!("distress.{name}"),
        transponder_code,
        reason: common::reason(),
    }
}

/// The flight world with its fleet at B1, and the distress natures given.
fn world_with(natures: &[(&str, i64, i64)]) -> Kernel {
    let mut kernel = world_of(SETUP);
    for vessel in FLEET {
        register(&mut kernel, vessel, B1, &[DRIVE, HOLD]);
    }
    if !natures.is_empty() {
        kernel
            .record_rules(0, market_support::distress_types(), Vec::new())
            .expect("admitted types");
    }
    for &(name, code, transponder_code) in natures {
        kernel
            .record_world_fact(0, nature(name, code, transponder_code))
            .expect("an accepted nature");
    }
    kernel
}

fn declare_call(
    kernel: &mut Kernel,
    tick: u64,
    vessel: i64,
    nature: i64,
) -> Result<(), SubmitError> {
    send(
        kernel,
        tick,
        DECLARED,
        &[("vessel_id", vessel), ("nature", nature)],
    )
}

fn cancel(kernel: &mut Kernel, tick: u64, vessel: i64) -> Result<(), SubmitError> {
    send(kernel, tick, CANCELLED, &[("vessel_id", vessel)])
}

fn number(vessel: u64) -> i64 {
    i64::try_from(vessel).unwrap()
}

fn time(tick: u64) -> i64 {
    i64::try_from(tick).unwrap() * TICK_MS
}

fn call(vessel: u64, nature: i64, since_tick: u64) -> DistressCall {
    let transponder_code = NATURES[usize::try_from(nature - 1).unwrap()].2;
    DistressCall {
        vessel: EntityId(vessel),
        nature,
        transponder_code,
        since_ms: time(since_tick),
    }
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
        SubmitError::Distress(error) => error.code(),
        other => panic!("{code}: {other:?}"),
    };
    assert_eq!(found, code);
    assert_eq!(kernel.fact_log(), &log, "{code}");
    assert_eq!(state_hash(kernel, tick), before, "{code}");
}

/// DS-T03: a definition refused.
#[test]
fn ds_t03_each_refused_definition_changes_nothing() {
    let mut kernel = world_with(&NATURES);
    let mut unknown_reason = nature("test_other", 9, 7_700);
    if let FactPayload::DistressNatureDefined { reason, .. } = &mut unknown_reason {
        *reason = "test_no_such_reason".to_string();
    }
    for (payload, expected) in [
        (unknown_reason, DefinitionError::UnknownReason),
        (
            nature("test_leak", 9, 7_700),
            DefinitionError::Distress(DistressError::NatureExists),
        ),
        (
            nature("test_other", LEAK, 7_700),
            DefinitionError::Distress(DistressError::NatureExists),
        ),
        (
            nature("test_other", 0, 7_700),
            DefinitionError::Distress(DistressError::BadDefinition),
        ),
        (
            nature("test_other", -1, 7_700),
            DefinitionError::Distress(DistressError::BadDefinition),
        ),
        (
            nature("test_other", 9, 0),
            DefinitionError::Distress(DistressError::BadDefinition),
        ),
    ] {
        let log = kernel.fact_log().clone();
        let before = state_hash(&kernel, 0);
        let refused = kernel.record_world_fact(0, payload).map(drop);
        assert_eq!(refused, Err(SubmitError::Definition(expected)));
        assert_eq!(kernel.fact_log(), &log);
        assert_eq!(state_hash(&kernel, 0), before);
    }
    assert_eq!(DistressError::NatureExists.code(), "distress_nature_exists");
    assert_eq!(
        DistressError::BadDefinition.code(),
        "distress_bad_definition"
    );
}

/// DS-T03: a declaration or a cancellation refused.
#[test]
fn ds_t03_each_refused_call_changes_nothing() {
    let mut kernel = world_with(&NATURES);
    declare_call(&mut kernel, 0, number(AUBE), LEAK).expect("declared");
    for vessel in [B1, -1, 999_999] {
        assert_refused(&mut kernel, 1, "distress_unknown_vessel", |k| {
            declare_call(k, 1, vessel, LEAK)
        });
        assert_refused(&mut kernel, 1, "distress_unknown_vessel", |k| {
            cancel(k, 1, vessel)
        });
    }
    assert_refused(&mut kernel, 1, "distress_unknown_nature", |k| {
        declare_call(k, 1, number(AUBE), 4)
    });
    assert_refused(&mut kernel, 1, "distress_already_declared", |k| {
        declare_call(k, 1, number(AUBE), LEAK)
    });
    assert_refused(&mut kernel, 1, "distress_none", |k| cancel(k, 1, 31));
    assert_eq!(kernel.distress_calls(), [call(AUBE, LEAK, 0)]);
}

fn between(seed: u64, i: u64, low: i64, high: i64) -> i64 {
    let sample = philox4x64_10([i, 0, 0, 0], [seed, 16])[0];
    low + i64::try_from(sample % u64::try_from(high - low + 1).unwrap()).unwrap()
}

/// DS-T04 (DS-I1): after random declarations and cancellations, the calls answered are those
/// of a model the test holds.
#[test]
fn ds_t04_the_calls_are_those_of_a_model() {
    let (mut replaced, mut refused, mut cancelled) = (0, 0, 0);
    for seed in 0..8 {
        let mut kernel = world_with(&NATURES);
        // Vessel -> nature and tick of its call.
        let mut model: BTreeMap<u64, (i64, u64)> = BTreeMap::new();
        let mut tick = 0;
        for i in 0..200 {
            let draw = |k: u64, low, high| between(seed, 8 * i + k, low, high);
            let vessel = FLEET[usize::try_from(draw(0, 0, 2)).unwrap()];
            tick += u64::try_from(draw(1, 0, 3)).unwrap();
            if draw(2, 0, 2) == 0 {
                let outcome = cancel(&mut kernel, tick, number(vessel));
                assert_eq!(outcome.is_ok(), model.remove(&vessel).is_some());
                cancelled += u64::from(outcome.is_ok());
            } else {
                let nature = draw(3, DRY, BOARDING);
                let before = model.get(&vessel).map(|call| call.0);
                let outcome = declare_call(&mut kernel, tick, number(vessel), nature);
                assert_eq!(outcome.is_ok(), before != Some(nature));
                if outcome.is_ok() {
                    model.insert(vessel, (nature, tick));
                    replaced += u64::from(before.is_some());
                } else {
                    refused += 1;
                }
            }
            let expected: Vec<_> = model
                .iter()
                .map(|(&vessel, &(nature, since))| call(vessel, nature, since))
                .collect();
            assert_eq!(kernel.distress_calls(), expected, "seed {seed}, draw {i}");
        }
        assert_eq!(kernel.check_live_state(), Ok(()));
    }
    // The runs exercise what they check.
    assert!(replaced > 100 && refused > 50 && cancelled > 100);
}

/// A vessel leaves B1 for P1 with too little fuel.
fn leave_short(kernel: &mut Kernel, vessel: u64) {
    fill(kernel, 0, vessel, SHORT).expect("filled");
    program(kernel, 0, vessel, P1, LIMIT).expect("programmed");
}

/// DS-T05: the exhaustion makes the vessel call at the same tick, right after it and caused by
/// it.
#[test]
fn ds_t05_a_vessel_that_runs_dry_calls_at_once() {
    let mut kernel = world_with(&NATURES);
    leave_short(&mut kernel, AUBE);
    leave_short(&mut kernel, 31);
    kernel.advance_to(100).expect("advanced");
    let log: Vec<_> = kernel.fact_log().iter().collect();
    let mut dried = 0;
    for (position, fact) in log.iter().enumerate() {
        if fact.fact_type() != EXHAUSTED {
            continue;
        }
        dried += 1;
        let next = log[position + 1];
        assert_eq!(next.fact_type(), DECLARED);
        assert_eq!(next.causation(), Some(fact.id()));
        assert_eq!(next.tick(), fact.tick());
    }
    assert_eq!(dried, 2);
    let tick = recorded(&kernel, EXHAUSTED)[0].tick();
    assert_eq!(
        kernel.distress_calls(),
        [call(AUBE, DRY, tick), call(31, DRY, tick)]
    );
    assert_eq!(kernel.check_live_state(), Ok(()));
}

/// DS-T05: a call under way is not replaced; without the nature, nothing is written.
#[test]
fn ds_t05_the_exhaustion_replaces_no_call_and_needs_its_nature() {
    let mut kernel = world_with(&NATURES);
    declare_call(&mut kernel, 0, number(AUBE), LEAK).expect("declared");
    leave_short(&mut kernel, AUBE);
    kernel.advance_to(100).expect("advanced");
    assert_eq!(recorded(&kernel, EXHAUSTED).len(), 1);
    assert_eq!(recorded(&kernel, DECLARED).len(), 1);
    assert_eq!(kernel.distress_calls(), [call(AUBE, LEAK, 0)]);

    for natures in [&NATURES[1..], &[]] {
        let mut kernel = world_with(natures);
        leave_short(&mut kernel, AUBE);
        kernel.advance_to(100).expect("advanced");
        assert_eq!(recorded(&kernel, EXHAUSTED).len(), 1);
        assert_eq!(recorded(&kernel, DECLARED).len(), 0);
        assert_eq!(kernel.distress_calls(), []);
    }
}

/// What the flight says of the fleet at a tick.
fn flights(kernel: &Kernel, tick: u64) -> Vec<String> {
    FLEET
        .iter()
        .map(|vessel| {
            let id = EntityId(*vessel);
            format!(
                "{:?} {:?} {:?} {:?}",
                kernel.vessel_state(id),
                kernel.programmed_destination(id),
                kernel.fuel_on_board(id, time(tick)),
                kernel.vessel_position(id, time(tick)),
            )
        })
        .collect()
}

/// Type, tick and fields of the facts that are not calls.
fn other_facts(kernel: &Kernel) -> Vec<(u64, String, BTreeMap<String, i64>)> {
    kernel
        .fact_log()
        .iter()
        .filter_map(|fact| match fact.payload() {
            FactPayload::Declared(d) if ![DECLARED, CANCELLED].contains(&fact.fact_type()) => {
                Some((fact.tick(), d.fact.name.clone(), d.fields.clone()))
            }
            _ => None,
        })
        .collect()
}

/// DS-T06 (DS-I2): the same world with and without calls flies the same way.
#[test]
fn ds_t06_calls_change_nothing_else() {
    let run = |calls: bool| {
        let mut kernel = world_with(&NATURES);
        leave_short(&mut kernel, AUBE);
        fill(&mut kernel, 0, 31, TANK).expect("filled");
        program(&mut kernel, 0, 31, P1, LIMIT).expect("programmed");
        let mut seen = Vec::new();
        for tick in [5, 20, 40, 61, 62, 200] {
            kernel.advance_to(tick).expect("advanced");
            if calls {
                // A call from a vessel in flight, adrift or moored, and its end.
                for vessel in FLEET {
                    let nature = if tick % 2 == 0 { LEAK } else { BOARDING };
                    // Refused when the vessel already calls so.
                    let _ = declare_call(&mut kernel, tick, number(vessel), nature);
                }
                cancel(&mut kernel, tick, 32).expect("cancelled");
            }
            seen.push(flights(&kernel, tick));
        }
        (other_facts(&kernel), seen)
    };
    let (silent, calling) = (run(false), run(true));
    assert!(silent.0.iter().any(|fact| fact.1 == EXHAUSTED));
    assert_eq!(calling, silent);
}

/// DS-T07 (DS-I3): a replay of the log and a restart from a snapshot taken during calls give
/// the same facts and calls.
#[test]
fn ds_t07_replay_and_snapshot_give_the_same_calls() {
    // Before the exhaustion, during tick 29, and after it.
    for tick in [20, 40] {
        let mut kernel = world_with(&NATURES);
        leave_short(&mut kernel, AUBE);
        declare_call(&mut kernel, 0, 31, BOARDING).expect("declared");
        kernel.advance_to(tick).expect("advanced");
        let snapshot = kernel.snapshot(tick).expect("taken");
        let log = kernel.fact_log().clone();
        let restored = Kernel::restore(&snapshot, log.clone(), log.head()).expect("restored");
        let mut replayed = kernel.clone();
        replayed.rebuild_live_state();
        assert_eq!(restored.distress_calls(), kernel.distress_calls());
        assert_eq!(replayed.distress_calls(), kernel.distress_calls());
        kernel.advance_to(200).expect("advanced");
        for mut other in [restored, replayed] {
            other.advance_to(200).expect("advanced");
            assert_eq!(other.fact_log(), kernel.fact_log(), "snapshot at {tick}");
            assert_eq!(other.distress_calls(), kernel.distress_calls());
            assert_eq!(state_hash(&other, 200), state_hash(&kernel, 200));
            assert_eq!(other.check_live_state(), Ok(()));
        }
        assert_eq!(kernel.distress_calls().len(), 2);
    }
}

/// DS-T08 (section 3.2): no rule emits a distress fact.
#[test]
fn ds_t08_a_rule_that_emits_a_distress_fact_is_refused() {
    let mut kernel = world_with(&NATURES);
    for emitted in [DECLARED, CANCELLED] {
        let mut definition = market_support::rules().remove(0);
        definition.key = "test_distress".to_string();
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

/// DS-T10 (DS-I5): the component names no nature beyond the convention, and no transponder
/// code.
#[test]
fn ds_t10_the_component_names_no_nature_beyond_the_convention() {
    const CONVENTION: &str = "fuel_exhaustion";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("../../data/catalogue/nature_de_detresse.json");
    let text = std::fs::read_to_string(path).expect("readable catalogue file");
    let rows: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON rows");
    let ids: Vec<&str> = rows
        .iter()
        .map(|row| row["id"].as_str().expect("an identifier"))
        .collect();
    assert!(ids.contains(&CONVENTION), "the convention is in the data");
    let mut literals = 0;
    for entry in std::fs::read_dir(root.join("src")).expect("sources") {
        let path = entry.expect("an entry").path();
        let component = path.ends_with("distress.rs");
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("readable source");
        for line in source.lines() {
            let line = line.split("//").next().unwrap_or("");
            for literal in line.split('"').skip(1).step_by(2) {
                literals += usize::from(component);
                assert!(
                    literal == CONVENTION || !ids.contains(&literal),
                    "{}: {literal}",
                    path.display()
                );
            }
            if component {
                let digits: String = line.chars().filter(|c| *c != '_').collect();
                for row in &rows {
                    let code = row["code_de_transpondeur"].as_i64().expect("a code");
                    assert!(!digits.contains(&code.to_string()), "{line}");
                }
            }
        }
    }
    assert!(literals >= 4, "the guard must read the component");
}
