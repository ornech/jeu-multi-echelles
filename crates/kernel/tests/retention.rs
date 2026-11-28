//! Technical guarantees of the deletion of old facts
//! (`specs/noyau/suppression-des-faits.md`): SF-T01 to SF-T11. SF-T12 is the world loader
//! (`crates/world/tests/retention_at_start.rs`) and WD-T01; SF-T13 is the rest of the test
//! suite, `live_state_reference.rs` first. Every name and value here is test data.

mod common;
mod live_world;
mod market_support;
mod population_support;

use std::collections::BTreeSet;

use kernel::{
    BOOTSTRAP_REASON, DefinitionError, EntityId, Fact, FactLogError, FactPayload, GenesisError,
    Intent, IntentRejection, IntentStatus, Kernel, KernelSnapshot, Market, RetentionError,
    SnapshotError, SubmitError, replay,
};
use live_world::{
    COHORTS, CREWS, Draws, intent, leaving, line, now, robot_entry, step, test_type, world,
    world_keeping,
};
use market_support::{TICK_MS, declare, kernel_with, rules};
use population_support::{DEATH, DEPARTURE, good, left, place, record};

const ENTRY: &str = "logbook.entry.recorded";
const LEFT: &str = "cohort.members.left";
const CHILDREN_LEFT: &str = "cohort.children.left";

fn duration(ticks: i64) -> FactPayload {
    FactPayload::RetentionDurationDefined {
        duration_ms: ticks * TICK_MS,
        reason: "test".into(),
    }
}

fn kind(fact_type: &str, ledger_reason: Option<&str>) -> FactPayload {
    FactPayload::RetentionKindDefined {
        fact_type: fact_type.into(),
        ledger_reason: ledger_reason.map(Into::into),
        reason: "test".into(),
    }
}

/// Ordinary facts kept `ticks` ticks; logbook entries and departures for want are kept.
fn keeping(ticks: i64) -> Vec<FactPayload> {
    vec![
        duration(ticks),
        kind(ENTRY, None),
        kind(LEFT, Some(DEPARTURE)),
        kind(CHILDREN_LEFT, Some(DEPARTURE)),
    ]
}

/// Advances to the next tick and takes the snapshot of it.
fn photograph(kernel: &mut Kernel) -> KernelSnapshot {
    let tick = now(kernel) + 1;
    kernel.advance_to(tick).expect("a later tick");
    kernel.snapshot(tick).expect("a snapshot")
}

/// Verifies `snapshot` and deletes; returns the number of facts removed.
fn delete(kernel: &mut Kernel, snapshot: &KernelSnapshot) -> usize {
    let verified = kernel.verify_snapshot(snapshot).expect("verified");
    kernel.delete_old_facts(&verified).expect("deleted").removed
}

fn restored(kernel: &Kernel, snapshot: &KernelSnapshot) -> Kernel {
    let log = kernel.fact_log().clone();
    let head = log.head();
    Kernel::restore(snapshot, log, head).expect("restored")
}

fn code<T>(refused: Result<T, RetentionError>) -> &'static str {
    match refused {
        Err(error) => error.code().expect("a code"),
        Ok(_) => panic!("accepted"),
    }
}

/// Whether a fact of a test world is kept for good, as section 3.1 says: `intents` are the
/// intentions the test submitted.
fn kept(fact: &Fact, intents: &BTreeSet<String>) -> bool {
    if intents.contains(fact.id()) {
        return true;
    }
    match fact.payload() {
        FactPayload::LogbookEntryRecorded { .. } => true,
        FactPayload::CohortMembersLeft { ledger_reason, .. }
        | FactPayload::CohortChildrenLeft { ledger_reason, .. } => ledger_reason == DEPARTURE,
        _ => false,
    }
}

/// Every fact of `part` is in `whole`, unchanged, and the heads are the same.
fn assert_part_of(part: &Kernel, whole: &Kernel) {
    let mut others = whole.fact_log().iter();
    for fact in part.fact_log().iter() {
        assert!(others.any(|other| other == fact), "{}", fact.id());
    }
    assert_eq!(part.fact_log().head(), whole.fact_log().head());
}

#[test]
fn sf_t01_a_kernel_that_deletes_and_restores_answers_as_one_that_does_not() {
    // SF-T01.
    let (mut deletions, mut restores, mut removed) = (0, 0, 0);
    for seed in 0..8 {
        let mut control = Draws {
            seed: seed + 100,
            count: 0,
        };
        let conservation = keeping(control.between(1, 30) as i64);
        let mut subject = world_keeping(2, &conservation);
        let mut witness = subject.clone();
        let [mut drawn, mut same] = [0, 1].map(|_| Draws { seed, count: 0 });
        let mut photo: Option<KernelSnapshot> = None;
        for i in 0..160 {
            match control.between(0, 9) {
                0 => {
                    let tick = now(&witness) + 1;
                    assert_eq!(subject.advance_to(tick), witness.advance_to(tick));
                    let [taken, expected] =
                        [&mut subject, &mut witness].map(|kernel| kernel.snapshot(tick));
                    let seen = |s: &Result<KernelSnapshot, RetentionError>| {
                        s.as_ref()
                            .map(|s| (s.checkpoint_id().to_string(), s.state_hash()))
                            .map_err(Clone::clone)
                    };
                    assert_eq!(seen(&taken), seen(&expected), "{seed}/{i}");
                    photo = Some(taken.expect("a snapshot"));
                }
                1 => {
                    if let Some(photo) = &photo {
                        removed += delete(&mut subject, photo);
                        deletions += 1;
                    }
                }
                2 => {
                    if let Some(photo) = &photo {
                        // Reactions not yet handed over are not facts: they are collected
                        // before the kernel stops.
                        let tick = now(&witness);
                        assert_eq!(subject.advance_to(tick), witness.advance_to(tick));
                        subject = restored(&subject, photo);
                        restores += 1;
                    }
                }
                _ => {
                    let answer = step(&mut subject, &mut drawn);
                    assert_eq!(answer, step(&mut witness, &mut same), "{seed}/{i}");
                }
            }
            let author = control.pick(&CREWS);
            let asked = intent(control.between(0, 40), author, author + 3);
            assert_eq!(
                format!("{:?}", subject.intent_status(&asked)),
                format!("{:?}", witness.intent_status(&asked))
            );
            assert_eq!(
                subject.read_logbook(EntityId(author), None),
                witness.read_logbook(EntityId(author), None)
            );
            assert_part_of(&subject, &witness);
        }
    }
    assert!(deletions > 40 && restores > 40, "{deletions} {restores}");
    assert!(removed > 1_000, "{removed}");
}

/// A world that lived 30 ticks with an act, an entry of the robot, a departure for want and a
/// death at every tick, and the identifiers of the acts.
fn busy(ticks: i64) -> (Kernel, BTreeSet<String>) {
    let mut kernel = world_keeping(2, &keeping(ticks));
    let mut acts = BTreeSet::new();
    for tick in 1..=30 {
        let act = kernel
            .submit_intent(tick, &intent(tick, 10, 13))
            .expect("accepted");
        acts.insert(act.id().to_string());
        kernel
            .record_entry(tick, robot_entry(14, 13))
            .expect("accepted");
        record(&mut kernel, tick, left(COHORTS[0], 1)).expect("accepted");
        let death = FactPayload::CohortMembersLeft {
            cohort: EntityId(COHORTS[1]),
            count: 1,
            ledger_reason: DEATH.into(),
        };
        record(&mut kernel, tick, death).expect("accepted");
    }
    (kernel, acts)
}

#[test]
fn sf_t02_exactly_the_old_ordinary_facts_are_removed() {
    // SF-T02, and the cases of section 6 about a second deletion.
    let (mut kernel, acts) = busy(10);
    let photo = photograph(&mut kernel);
    let tick = photo.region_tick();
    let before = kernel.fact_log().facts().to_vec();
    let checkpoint = before.len() - 1;
    let expected: Vec<Fact> = before
        .iter()
        .enumerate()
        .filter(|(i, fact)| *i >= checkpoint || kept(fact, &acts) || tick - fact.tick() <= 10)
        .map(|(_, fact)| fact.clone())
        .collect();
    let removed = delete(&mut kernel, &photo);
    let after = kernel.fact_log().facts();
    assert_eq!(after, expected);
    assert_eq!(removed, before.len() - after.len());
    assert!(removed > 0);
    // The bounds, to the tick.
    let ordinary = |at: u64| {
        after
            .iter()
            .filter(|fact| fact.tick() == at && !kept(fact, &acts))
            .count()
    };
    assert!(ordinary(tick - 10) > 0);
    assert_eq!(ordinary(tick - 11), 0);
    // Every act, entry and departure for want is there; no old death is.
    let old = |fact: &&Fact| fact.tick() < tick - 10;
    assert_eq!(
        after.iter().filter(|f| acts.contains(f.id())).count(),
        acts.len()
    );
    let departed = |facts: &[Fact], reason: &str| {
        facts
            .iter()
            .filter(old)
            .filter(|f| {
                matches!(f.payload(), FactPayload::CohortMembersLeft { ledger_reason, .. }
                    if ledger_reason == reason)
            })
            .count()
    };
    assert_eq!(departed(after, DEPARTURE), departed(&before, DEPARTURE));
    assert!(departed(&before, DEATH) > 0);
    assert_eq!(departed(after, DEATH), 0);
    assert_eq!(kernel.fact_log().verify(), Ok(()));
    // The same snapshot again removes nothing more.
    assert_eq!(delete(&mut kernel, &photo), 0);
    assert_eq!(kernel.fact_log().facts(), expected);
}

#[test]
fn sf_t02_a_young_world_and_an_older_snapshot_remove_nothing_more() {
    // SF-T02, section 6.
    let (mut young, _) = busy(1_000);
    let photo = photograph(&mut young);
    assert_eq!(delete(&mut young, &photo), 0);

    let (mut kernel, _) = busy(10);
    let first = photograph(&mut kernel);
    kernel.advance_to(now(&kernel) + 3).expect("a later tick");
    let second = photograph(&mut kernel);
    // Its checkpoint is among the recent facts: still verifiable, it removes less.
    assert!(delete(&mut kernel, &first) > 0);
    assert!(delete(&mut kernel, &second) > 0);
    assert_eq!(delete(&mut kernel, &first), 0);
    // Once its checkpoint is gone, it proves nothing.
    kernel.advance_to(now(&kernel) + 40).expect("a later tick");
    let third = photograph(&mut kernel);
    let verified = kernel.verify_snapshot(&first).expect("verified");
    delete(&mut kernel, &third);
    assert_eq!(code(kernel.verify_snapshot(&first)), "checkpoint_missing");
    let log = kernel.fact_log().len();
    assert_eq!(
        code(kernel.delete_old_facts(&verified)),
        "checkpoint_missing"
    );
    assert_eq!(kernel.fact_log().len(), log);
}

#[test]
fn sf_t02_an_entry_of_a_sort_not_kept_leaves_the_logbook() {
    // SF-T02: logbook entries are kept because their sort is listed; the acts always are.
    let mut kernel = world_keeping(2, &[duration(5)]);
    for tick in 1..=20 {
        kernel
            .submit_intent(tick, &intent(tick, 10, 13))
            .expect("accepted");
        kernel
            .record_entry(tick, robot_entry(14, 13))
            .expect("accepted");
    }
    let photo = photograph(&mut kernel);
    delete(&mut kernel, &photo);
    let view = kernel.read_logbook(EntityId(10), None).expect("a logbook");
    // Twenty acts, and the entries of the robot since tick 16.
    assert_eq!(view.entries.len(), 25);
    assert_eq!(
        restored(&kernel, &photo).read_logbook(EntityId(10), None),
        Ok(view)
    );
}

#[test]
fn sf_t03_a_snapshot_that_does_not_match_is_not_verified() {
    // SF-T03.
    let (mut kernel, _) = busy(10);
    let (mut twin, _) = busy(10);
    let photo = photograph(&mut kernel);
    let mut damaged = photo.clone();
    damaged.damage();
    // A world one fact apart, at the same tick: same checkpoint identifier, another state.
    record(&mut twin, 30, left(COHORTS[2], 1)).expect("accepted");
    let other = photograph(&mut twin);
    // The same world, later: a checkpoint this log does not have.
    twin.advance_to(40).expect("a later tick");
    let later = photograph(&mut twin);
    let mut elsewhere = Kernel::new("r2");
    elsewhere.advance_to(31).expect("a later tick");
    let foreign = elsewhere.snapshot(31).expect("a snapshot");
    let before = kernel.fact_log().clone();
    assert_eq!(
        code(kernel.verify_snapshot(&damaged)),
        "snapshot_state_mismatch"
    );
    assert_eq!(
        code(kernel.verify_snapshot(&other)),
        "snapshot_state_mismatch"
    );
    assert_eq!(code(kernel.verify_snapshot(&later)), "checkpoint_missing");
    assert_eq!(code(kernel.verify_snapshot(&foreign)), "checkpoint_missing");
    // Nor is a proof another kernel obtained: it names a state this log does not carry.
    let (mut apart, _) = busy(10);
    record(&mut apart, 30, left(COHORTS[2], 1)).expect("accepted");
    let photo_apart = photograph(&mut apart);
    let proof = apart.verify_snapshot(&photo_apart).expect("verified");
    assert_eq!(
        code(kernel.delete_old_facts(&proof)),
        "snapshot_state_mismatch"
    );
    assert_eq!(kernel.fact_log(), &before);
    assert!(kernel.verify_snapshot(&photo).is_ok());
}

#[test]
fn sf_t04_an_old_intention_is_still_recognised() {
    // SF-T04, and the restore with no fact after the checkpoint (section 6).
    let (mut kernel, _) = busy(5);
    let asked = intent(1, 10, 13);
    let other: Intent = intent(1, 10, 23);
    let status = |kernel: &Kernel| {
        let same = format!("{:?}", kernel.intent_status(&asked));
        assert!(matches!(
            kernel.intent_status(&asked),
            IntentStatus::Same(_)
        ));
        assert!(matches!(
            kernel.intent_status(&other),
            IntentStatus::Different(_)
        ));
        same
    };
    let before = status(&kernel);
    let photo = photograph(&mut kernel);
    assert!(delete(&mut kernel, &photo) > 0);
    assert_eq!(status(&kernel), before);
    let again = restored(&kernel, &photo);
    assert_eq!(status(&again), before);
    assert_eq!(again.fact_log(), kernel.fact_log());
}

#[test]
fn sf_t05_every_damage_to_the_log_is_detected() {
    // SF-T05.
    let (mut kernel, acts) = busy(5);
    let photo = photograph(&mut kernel);
    let removed_fact = kernel
        .fact_log()
        .iter()
        .find(|fact| !kept(fact, &acts))
        .expect("an ordinary fact")
        .clone();
    delete(&mut kernel, &photo);
    kernel.advance_to(now(&kernel) + 4).expect("a later tick");
    let log = kernel.fact_log();
    let head = log.head();
    // The old part holds kept facts only; the continuous part starts with the first ordinary
    // fact of the log.
    let continuous = log
        .iter()
        .position(|fact| !kept(fact, &acts))
        .expect("an ordinary fact");
    assert!(continuous > 10);
    let refused = |damage: &dyn Fn(&mut Vec<Fact>)| {
        let mut altered = kernel.clone();
        damage(altered.fact_log_mut().facts_mut());
        let verified = code(altered.verify_snapshot(&photo));
        let restored = Kernel::restore(&photo, altered.fact_log().clone(), head);
        (verified, code(restored))
    };
    let memory = ("snapshot_memory_mismatch", "snapshot_memory_mismatch");
    let chain = ("chain_broken", "chain_broken");
    // A kept fact removed, added, altered, moved.
    assert_eq!(refused(&|facts| drop(facts.remove(3))), memory);
    assert_eq!(refused(&|facts| facts.insert(3, facts[2].clone())), memory);
    assert_eq!(refused(&|facts| facts[3] = facts[4].clone()), memory);
    assert_eq!(refused(&|facts| facts.swap(3, 4)), memory);
    // An ordinary fact put back among the kept ones.
    let ordinary = removed_fact.clone();
    assert_eq!(refused(&|facts| facts.insert(3, ordinary.clone())), memory);
    // A fact of the continuous part altered, before and after the checkpoint.
    let checkpoint = log
        .iter()
        .position(|fact| fact.id() == photo.checkpoint_id())
        .expect("the checkpoint");
    for target in [continuous + 2, checkpoint + 1] {
        assert_eq!(
            refused(&|facts| facts[target] = facts[target + 1].clone()),
            chain,
            "{target}"
        );
    }
    // Another expected head.
    let elsewhere = busy(6).0.fact_log().head();
    assert_eq!(
        code(Kernel::restore(&photo, log.clone(), elsewhere)),
        "chain_broken"
    );
    assert!(Kernel::restore(&photo, log.clone(), head).is_ok());
    // In a log still whole, an ordinary fact removed before the checkpoint breaks the chain.
    let (mut whole, _) = busy(5);
    let photo = photograph(&mut whole);
    whole.fact_log_mut().facts_mut().remove(2);
    assert_eq!(code(whole.verify_snapshot(&photo)), "chain_broken");
}

/// A rule triggered by every deadline of the market, which always fails.
fn failing_rule() -> kernel::RuleDefinition {
    rule_loader::load(
        r#"key = "test_failing"
version = 1
entry_tick = 0
type = "consequence"
reads = ["due_price"]
writes = ["test_result"]
consumes = ["market.period.due@1"]
trigger = "market.period.due@1"
[source]
key = "test"
status = "DÉCISION DE CONCEPTION"
[[steps]]
name = "test_result"
expr = "floor_div(due_price, due_price - due_price)"
[[emissions]]
fact = "test.result.computed@1"
fields = { k = "due_price", v = "test_result" }
"#,
    )
    .expect("loadable rule")
}

#[test]
fn sf_t06_a_snapshot_waits_for_the_deadlines_and_closes_its_tick() {
    // SF-T06.
    let mut kernel = kernel_with(rules());
    for fact in [place(1), good(1)] {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    declare(&mut kernel, 0, &line(1, 1, 2)).expect("accepted");
    kernel
        .record_rules(
            0,
            vec![test_type("test.result.computed", "")],
            vec![failing_rule()],
        )
        .expect("admitted");
    let before = kernel.fact_log().len();
    assert_eq!(code(kernel.snapshot(2)), "snapshot_deadlines_pending");
    assert_eq!(kernel.fact_log().len(), before);
    // A write runs the deadline: its failure is not yet handed over.
    record(&mut kernel, 2, good(2)).expect("accepted");
    let before = kernel.fact_log().len();
    assert_eq!(code(kernel.snapshot(2)), "snapshot_reactions_pending");
    assert_eq!(kernel.fact_log().len(), before);
    assert_eq!(kernel.advance_to(2).expect("the same tick").errors.len(), 1);
    let photo = kernel.snapshot(2).expect("a snapshot");
    assert_eq!(kernel.fact_log().len(), before + 1);
    assert_eq!(
        photo.checkpoint_id(),
        kernel.fact_log().facts()[before].id()
    );
    // The tick is closed.
    assert!(matches!(
        record(&mut kernel, 2, good(3)),
        Err(SubmitError::Definition(DefinitionError::Log(
            FactLogError::TickClosed
        )))
    ));
    assert!(matches!(
        kernel.snapshot(2),
        Err(RetentionError::Snapshot(SnapshotError::Log(
            FactLogError::TickClosed
        )))
    ));
    assert!(matches!(
        kernel.snapshot(1),
        Err(RetentionError::Snapshot(SnapshotError::Log(_)))
    ));
    record(&mut kernel, 3, good(3)).expect("accepted");
    // An intention at the tick of a snapshot is refused the same way.
    let mut crewed = world(2);
    let photo = photograph(&mut crewed);
    assert!(matches!(
        crewed.submit_intent(photo.region_tick(), &intent(1, 10, 13)),
        Err(IntentRejection::Log(FactLogError::TickClosed))
    ));
}

#[test]
fn sf_t07_each_refused_definition_leaves_everything_unchanged() {
    // SF-T07.
    let mut kernel = world_keeping(2, &keeping(10));
    let log = kernel.fact_log().clone();
    let tick = now(&kernel);
    let reason = |fact| match fact {
        FactPayload::RetentionDurationDefined { duration_ms, .. } => {
            FactPayload::RetentionDurationDefined {
                duration_ms,
                reason: "unknown".into(),
            }
        }
        other => other,
    };
    let cases = [
        (duration(0), DefinitionError::RetentionBadDuration),
        (duration(-1), DefinitionError::RetentionBadDuration),
        (duration(7), DefinitionError::RetentionDurationExists),
        (kind(ENTRY, None), DefinitionError::RetentionKindExists),
        (
            kind(LEFT, Some(DEPARTURE)),
            DefinitionError::RetentionKindExists,
        ),
        (
            kind("test.unknown.recorded", None),
            DefinitionError::RetentionUnknownType,
        ),
        (
            kind(LEFT, Some("test.unknown")),
            DefinitionError::UnknownReason,
        ),
        (reason(duration(5)), DefinitionError::UnknownReason),
    ];
    for (fact, expected) in cases {
        let refused = record(&mut kernel, tick, fact);
        assert!(
            matches!(&refused, Err(SubmitError::Definition(cause)) if *cause == expected),
            "{expected:?}: {refused:?}"
        );
        assert_eq!(kernel.fact_log(), &log);
        assert_eq!(kernel.check_live_state(), Ok(()));
    }
    // The same type under another reason, without reason, and a declared type, are accepted.
    for fact in [
        kind(LEFT, Some(DEATH)),
        kind(LEFT, None),
        kind("market.period.due", None),
    ] {
        record(&mut kernel, tick, fact).expect("a new sort");
    }
    // The codes, at genesis.
    let creation = FactPayload::WorldCreationReasonDefined {
        creation_reason: "test".into(),
        designation: "reason.test".into(),
        genesis_admitted: true,
        reason: BOOTSTRAP_REASON.into(),
    };
    for (facts, expected) in [
        (vec![duration(0)], "retention_bad_duration"),
        (vec![duration(1), duration(1)], "retention_duration_exists"),
        (
            vec![kind(ENTRY, None), kind(ENTRY, None)],
            "retention_kind_exists",
        ),
        (
            vec![kind("test.unknown.recorded", None)],
            "retention_unknown_type",
        ),
        (vec![kind(LEFT, Some("test.unknown"))], "unknown_reason"),
    ] {
        let facts = std::iter::once(creation.clone()).chain(facts).collect();
        let refused: Result<Kernel, GenesisError> = Kernel::from_genesis("r1", facts);
        assert_eq!(refused.expect_err(expected).code(), Some(expected));
    }
    // Without a duration, nothing is deleted.
    let mut forever = world(2);
    record(&mut forever, 1, leaving(11)).expect("accepted");
    forever.advance_to(60).expect("a later tick");
    let photo = photograph(&mut forever);
    let verified = forever.verify_snapshot(&photo).expect("verified");
    let log = forever.fact_log().clone();
    assert_eq!(
        code(forever.delete_old_facts(&verified)),
        "retention_undefined"
    );
    assert_eq!(forever.fact_log(), &log);
}

/// A station that produces and sells every second tick, and nothing else.
fn steady(ticks: u64) -> Kernel {
    let mut kernel = kernel_with(rules());
    for fact in keeping_without_population(20)
        .into_iter()
        .chain([place(1), good(1)])
    {
        record(&mut kernel, 0, fact).expect("accepted");
    }
    declare(&mut kernel, 0, &line(1, 1, 2)).expect("accepted");
    kernel.advance_to(ticks).expect("a later tick");
    kernel
}

fn keeping_without_population(ticks: i64) -> Vec<FactPayload> {
    vec![duration(ticks), kind(ENTRY, None)]
}

#[test]
fn sf_t08_the_ordinary_facts_kept_do_not_grow_with_the_age_of_the_world() {
    // SF-T08.
    let counts = [100, 200, 400].map(|age| {
        let mut kernel = steady(age);
        let photo = photograph(&mut kernel);
        let removed = delete(&mut kernel, &photo);
        (kernel.fact_log().len(), removed)
    });
    assert_eq!(counts.map(|(kept, _)| kept), [counts[0].0; 3]);
    assert!(counts[0].1 < counts[1].1 && counts[1].1 < counts[2].1);
}

#[test]
fn sf_t09_the_retention_changes_no_calculation() {
    // SF-T09: the identifiers and the chain differ, since the definitions themselves are
    // facts; what is recorded after the start does not.
    let run = |conservation: &[FactPayload]| {
        let mut kernel = world_keeping(2, conservation);
        let mut draws = Draws { seed: 5, count: 0 };
        for _ in 0..150 {
            step(&mut kernel, &mut draws);
        }
        kernel
            .fact_log()
            .iter()
            .filter(|fact| fact.tick() > 0)
            .map(|fact| (fact.tick(), fact.payload().clone()))
            .collect::<Vec<_>>()
    };
    let without = run(&[]);
    assert!(without.len() > 200);
    assert_eq!(run(&keeping(3)), without);
    assert_eq!(run(&[duration(500), kind(LEFT, None)]), without);
}

#[test]
fn sf_t10_a_log_that_lost_facts_is_not_replayed_from_its_start() {
    // SF-T10.
    let (mut kernel, _) = busy(5);
    let photo = photograph(&mut kernel);
    assert!(replay(Market::default(), kernel.fact_log()).is_ok());
    delete(&mut kernel, &photo);
    let refused = replay(Market::default(), kernel.fact_log());
    assert_eq!(refused, Err(SnapshotError::ReplayAfterDeletion));
    assert_eq!(
        RetentionError::Snapshot(SnapshotError::ReplayAfterDeletion).code(),
        Some("replay_after_deletion")
    );
}

#[test]
fn sf_t11_the_same_seed_and_calls_give_the_same_snapshot_and_log() {
    // SF-T11.
    let run = |seed| {
        let mut kernel = world_keeping(2, &keeping(8));
        let mut draws = Draws { seed, count: 0 };
        let mut photos = Vec::new();
        for _ in 0..4 {
            for _ in 0..30 {
                step(&mut kernel, &mut draws);
            }
            let photo = photograph(&mut kernel);
            delete(&mut kernel, &photo);
            photos.push((photo.checkpoint_id().to_string(), photo.state_hash()));
        }
        (kernel.fact_log().clone(), photos)
    };
    assert_eq!(run(31), run(31));
    assert_ne!(run(31).0.head(), run(32).0.head());
}
