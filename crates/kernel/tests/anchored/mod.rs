//! Steps of `chargement_ancre.feature` (`specs/noyau/chargement-ancre.md`).
//! They only call the public API of the kernel; the journals are built from
//! plain appends.
//!
//! MM-13 (docs/revue-litterature-mondes-massifs.md): the loaded chain head is checked against an
//! expected value; Merkle consistency proofs are deferred by decision of JF.

use std::collections::BTreeMap;

use cucumber::{given, then, when};
use kernel::{
    AnchoredLoad, ApplyError, ChainBreak, EntityId, EntryContent, Fact, FactLog, FactPayload, Hash,
    JournalHeader, MessageParams, PrefixStatus, RegionState, Snapshot, SnapshotError, WorldTime,
    replay, state_hash, verify_prefix,
};
use serde::Serialize;

use crate::KernelWorld;

/// Minimal region state: entries counted by logbook.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Tally {
    entries: BTreeMap<String, u64>,
}

impl RegionState for Tally {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        match fact.payload() {
            FactPayload::LogbookEntryRecorded { logbook, .. } => {
                *self.entries.entry(logbook.0.to_string()).or_insert(0) += 1;
                Ok(())
            }
            _ => Err(ApplyError("unexpected fact")),
        }
    }
}

fn entry(logbook: u64) -> FactPayload {
    FactPayload::LogbookEntryRecorded {
        logbook: EntityId(logbook),
        category: String::from("navigation"),
        author: EntityId(1),
        content: EntryContent::Robot {
            message_id: String::from("m"),
            params: MessageParams::new(),
        },
    }
}

/// A region log of `prefix` facts, one checkpoint, then `suffix` facts, one
/// fact per tick, with the snapshot taken at the checkpoint.
#[derive(Debug)]
pub struct Anchored {
    log: FactLog,
    snapshot: Snapshot<Tally>,
    prefix: usize,
    suffix: usize,
    /// Head of the log as it was before any alteration.
    origin_head: Hash,
    /// Index in the log of the fact altered by the scenario.
    altered: Option<usize>,
    /// A second journal with a longer prefix and the same suffix.
    longer: Option<Box<Anchored>>,
    /// Multi-tick journals: the snapshot of each tick, and the loads of the
    /// first, an intermediate and the last of them.
    per_tick: Vec<Snapshot<Tally>>,
    many: Vec<Result<AnchoredLoad<Tally>, SnapshotError>>,
    outcome: Option<Result<AnchoredLoad<Tally>, SnapshotError>>,
    second_outcome: Option<Result<AnchoredLoad<Tally>, SnapshotError>>,
    prefix_check: Option<Result<(), SnapshotError>>,
}

impl Anchored {
    fn build(prefix: usize, suffix: usize) -> Anchored {
        let header = JournalHeader {
            seed: 1,
            ..JournalHeader::UNSEEDED
        };
        let mut log = FactLog::with_header("r1", header);
        let mut state = Tally::default();
        let mut tick = 0;
        for i in 0..prefix {
            tick += 1;
            let fact = log.append(tick, None, entry(i as u64 % 5)).unwrap().clone();
            state.apply(&fact).unwrap();
        }
        tick += 1;
        let snapshot =
            Snapshot::take(&mut log, tick, WorldTime(tick as i64 * 60_000), &state).unwrap();
        for i in 0..suffix {
            tick += 1;
            log.append(tick, None, entry(i as u64 % 5)).unwrap();
        }
        Anchored {
            origin_head: log.head(),
            log,
            snapshot,
            prefix,
            suffix,
            altered: None,
            longer: None,
            per_tick: Vec::new(),
            many: Vec::new(),
            outcome: None,
            second_outcome: None,
            prefix_check: None,
        }
    }

    /// `ticks` ticks of `per_tick` facts, a checkpoint closing each tick.
    fn every_tick(per_tick: usize, ticks: u64) -> Anchored {
        let header = JournalHeader {
            seed: 1,
            ..JournalHeader::UNSEEDED
        };
        let mut log = FactLog::with_header("r1", header);
        let mut state = Tally::default();
        let mut snapshots = Vec::new();
        for tick in 1..=ticks {
            for i in 0..per_tick {
                let fact = log.append(tick, None, entry(i as u64)).unwrap().clone();
                state.apply(&fact).unwrap();
            }
            snapshots.push(Snapshot::take(&mut log, tick, WorldTime(tick as i64), &state).unwrap());
        }
        Anchored {
            origin_head: log.head(),
            snapshot: snapshots.last().unwrap().clone(),
            log,
            prefix: 0,
            suffix: 0,
            altered: None,
            longer: None,
            per_tick: snapshots,
            many: Vec::new(),
            outcome: None,
            second_outcome: None,
            prefix_check: None,
        }
    }

    fn load(&mut self, head: Hash) {
        self.outcome = Some(kernel::load_anchored(&self.snapshot, &self.log, head));
    }

    /// Alters the fact at `index` of the log: the fact recorded in its place
    /// comes from a log identical up to it, so it points to the same
    /// predecessor but has another content.
    fn alter(&mut self, index: usize) {
        let header = JournalHeader {
            seed: 1,
            ..JournalHeader::UNSEEDED
        };
        let mut other = FactLog::with_header("r1", header);
        for fact in &self.log.facts()[..index] {
            other
                .append(fact.tick(), None, fact.payload().clone())
                .unwrap();
        }
        let original = &self.log.facts()[index];
        other.append(original.tick(), None, entry(99)).unwrap();
        self.log.facts_mut()[index] = other.facts()[index].clone();
        self.altered = Some(index);
    }

    /// A snapshot taken on a parallel log of `region` that holds `appended`
    /// facts of the prefix, then a checkpoint at the tick that follows them.
    /// Its identifiers match those of this log when the region is the same.
    fn parallel_snapshot(
        &self,
        region: &str,
        appended: usize,
        altered_state: bool,
        time_shift: i64,
    ) -> Snapshot<Tally> {
        let header = JournalHeader {
            seed: 1,
            ..JournalHeader::UNSEEDED
        };
        let mut log = FactLog::with_header(region, header);
        let mut state = Tally::default();
        for fact in &self.log.facts()[..appended] {
            let recorded = log
                .append(fact.tick(), None, fact.payload().clone())
                .unwrap()
                .clone();
            state.apply(&recorded).unwrap();
        }
        if altered_state {
            state.entries.insert(String::from("altered"), 1);
        }
        let tick = appended as u64 + 1;
        Snapshot::take(
            &mut log,
            tick,
            WorldTime(tick as i64 * 60_000 + time_shift),
            &state,
        )
        .unwrap()
    }

    fn loaded(&self) -> &AnchoredLoad<Tally> {
        self.outcome
            .as_ref()
            .expect("a load was attempted")
            .as_ref()
            .expect("the load succeeded")
    }
}

fn scenario(world: &mut KernelWorld) -> &mut Anchored {
    world.anchored.as_mut().expect("a log was given")
}

/// Reads a number written with thousands separators ("5 000").
fn count(text: &str) -> usize {
    text.chars()
        .filter(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .expect("a number")
}

#[given(
    regex = r"^un journal de faits de région avec ([\d\s\u{a0}\u{202f}]+) faits avant le point de contrôle et ([\d\s\u{a0}\u{202f}]+) faits après$"
)]
fn log_with(world: &mut KernelWorld, prefix: String, suffix: String) {
    world.anchored = Some(Anchored::build(count(&prefix), count(&suffix)));
}

#[given("un journal de faits de région dont le dernier fait est le point de contrôle")]
fn checkpoint_is_last(world: &mut KernelWorld) {
    world.anchored = Some(Anchored::build(50, 0));
}

#[given(
    "un journal de faits de région dont le point de contrôle est le premier fait après l'en-tête"
)]
fn checkpoint_follows_header(world: &mut KernelWorld) {
    world.anchored = Some(Anchored::build(0, 5));
}

#[when("l'instantané est chargé avec la tête attendue")]
fn load_with_head(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let head = anchored.log.head();
    anchored.load(head);
}

#[when("l'instantané est chargé avec la tête attendue, puis la suite est appliquée")]
fn load_with_head_then_suffix(world: &mut KernelWorld) {
    // The load applies the suffix itself.
    load_with_head(world);
}

#[then("le chargement réussit")]
fn load_succeeds(world: &mut KernelWorld) {
    scenario(world).loaded();
}

#[then("la suite est vide")]
fn suffix_is_empty(world: &mut KernelWorld) {
    let anchored = scenario(world);
    assert_eq!(anchored.suffix, 0);
    let last = anchored.log.facts().last().unwrap();
    assert_eq!(last.id(), anchored.snapshot.checkpoint_id());
}

#[then("l'empreinte d'état obtenue égale celle du rejeu complet du journal")]
fn state_hash_equals_full_replay(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let full = replay(Tally::default(), &anchored.log).unwrap();
    assert_eq!(
        state_hash(&anchored.loaded().state).unwrap(),
        state_hash(&full).unwrap()
    );
}

#[given("le quatrième fait de la suite dont un octet est altéré")]
fn fourth_fact_of_the_suffix_altered(world: &mut KernelWorld) {
    let anchored = scenario(world);
    // Checkpoint index = prefix; the suffix follows it.
    let index = anchored.prefix + 4;
    anchored.alter(index);
}

#[given("le dernier fait de la suite retiré")]
fn last_fact_of_the_suffix_removed(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let head = anchored.origin_head;
    *anchored = Anchored::build(anchored.prefix, anchored.suffix - 1);
    anchored.origin_head = head;
}

#[when("l'instantané est chargé avec la tête attendue du journal d'origine")]
fn load_with_origin_head(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let head = anchored.origin_head;
    anchored.load(head);
}

#[when("l'instantané est chargé avec une tête attendue qui n'est pas celle du journal")]
fn load_with_another_head(world: &mut KernelWorld) {
    scenario(world).load(Hash::of(b"another head"));
}

#[when("l'instantané est chargé deux fois avec la tête attendue du journal d'origine")]
fn load_twice_with_origin_head(world: &mut KernelWorld) {
    load_with_origin_head(world);
    let anchored = scenario(world);
    anchored.second_outcome = Some(kernel::load_anchored(
        &anchored.snapshot,
        &anchored.log,
        anchored.origin_head,
    ));
}

/// The same sentence closes a snapshot load and a rule load.
#[then("le chargement est refusé")]
fn load_is_refused(world: &mut KernelWorld) {
    if let Some(loading) = world.rules.loading() {
        assert!(
            !matches!(loading, crate::rules::Loading::Accepted(_)),
            "{loading:?}"
        );
        return;
    }
    assert!(scenario(world).outcome.as_ref().unwrap().is_err());
}

#[then("le refus désigne le quatrième fait de la suite")]
fn refusal_designates_fourth_fact(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let altered = anchored.altered.unwrap();
    match anchored.outcome.as_ref().unwrap() {
        Err(SnapshotError::Chain(ChainBreak::Fact { index, id })) => {
            assert_eq!(*index, altered);
            assert_eq!(id, anchored.log.facts()[altered].id());
        }
        other => panic!("unexpected outcome: {other:?}"),
    }
}

#[then("les deux refus sont identiques et désignent le même fait")]
fn both_refusals_are_identical(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let first = anchored.outcome.as_ref().unwrap();
    assert!(first.is_err());
    assert_eq!(Some(first), anchored.second_outcome.as_ref());
}

#[given("un instantané dont un octet de l'état est altéré")]
fn snapshot_with_altered_state(world: &mut KernelWorld) {
    let anchored = scenario(world);
    anchored.snapshot = anchored.parallel_snapshot("r1", anchored.prefix, true, 0);
}

#[given("un instantané pris sur une autre région")]
fn snapshot_of_another_region(world: &mut KernelWorld) {
    let anchored = scenario(world);
    anchored.snapshot = anchored.parallel_snapshot("r2", anchored.prefix, false, 0);
}

#[given(
    "un instantané dont l'identifiant de point de contrôle désigne un fait qui n'est pas un point de contrôle"
)]
fn snapshot_designating_an_ordinary_fact(world: &mut KernelWorld) {
    let anchored = scenario(world);
    // The parallel log's checkpoint takes the identifier of the last fact of
    // the prefix, which is an ordinary fact of this log.
    anchored.snapshot = anchored.parallel_snapshot("r1", anchored.prefix - 1, false, 0);
}

#[given("un instantané dont le temps du monde diffère de celui du point de contrôle")]
fn snapshot_with_another_world_time(world: &mut KernelWorld) {
    let anchored = scenario(world);
    anchored.snapshot = anchored.parallel_snapshot("r1", anchored.prefix, false, 1);
}

#[when("l'instantané est chargé avec la tête attendue du journal")]
fn load_with_the_log_head(world: &mut KernelWorld) {
    load_with_head(world);
}

#[given(
    regex = r"^un journal de faits de région avec ([\d\s\u{a0}\u{202f}]+) faits avant le point de contrôle et les mêmes ([\d\s\u{a0}\u{202f}]+) faits après$"
)]
fn longer_log_with_same_suffix(world: &mut KernelWorld, prefix: String, suffix: String) {
    let (prefix, suffix) = (count(&prefix), count(&suffix));
    let anchored = scenario(world);
    assert_eq!(anchored.suffix, suffix, "the suffix must be the same");
    anchored.longer = Some(Box::new(Anchored::build(prefix, suffix)));
}

#[when("l'instantané de chacun est chargé avec sa tête attendue")]
fn load_both_with_their_head(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let head = anchored.log.head();
    anchored.load(head);
    let longer = anchored.longer.as_mut().expect("a second log was given");
    let head = longer.log.head();
    longer.load(head);
}

#[then("le nombre de faits lus est le même pour les deux journaux")]
fn same_number_of_facts_read(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let longer = anchored.longer.as_ref().unwrap();
    assert_eq!(anchored.loaded().facts_read, longer.loaded().facts_read);
}

#[then("ce nombre ne dépasse pas la suite augmentée du point de contrôle")]
fn number_read_is_bounded_by_the_suffix(world: &mut KernelWorld) {
    let anchored = scenario(world);
    assert!(anchored.loaded().facts_read <= anchored.suffix + 1);
}

#[given("un fait de la suite dont un octet est altéré")]
fn a_fact_of_the_suffix_altered(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let index = anchored.prefix + 3;
    anchored.alter(index);
}

#[then("aucun fait du préfixe n'a été lu")]
fn no_prefix_fact_was_read(world: &mut KernelWorld) {
    // Altering the prefix as well changes nothing to the refusal: it is
    // reached from the suffix alone, designating a fact of the suffix.
    let anchored = scenario(world);
    let first = anchored.outcome.clone().expect("a load was attempted");
    assert!(matches!(
        first,
        Err(SnapshotError::Chain(ChainBreak::Fact { index, .. })) if index > anchored.prefix
    ));
    anchored.alter(anchored.prefix / 2);
    let head = anchored.origin_head;
    anchored.load(head);
    assert_eq!(anchored.outcome.as_ref(), Some(&first));
}

#[given(
    "un journal de faits de région de plusieurs ticks, avec un point de contrôle à chaque tick"
)]
fn log_with_a_checkpoint_every_tick(world: &mut KernelWorld) {
    world.anchored = Some(Anchored::every_tick(3, 6));
}

#[when(
    "l'instantané du premier, d'un tick intermédiaire et du dernier tick est chargé avec la tête attendue"
)]
fn load_first_intermediate_and_last(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let head = anchored.log.head();
    anchored.many = [0, 2, 5]
        .iter()
        .map(|&i| kernel::load_anchored(&anchored.per_tick[i], &anchored.log, head))
        .collect();
}

#[then("chacun des trois chargements réussit")]
fn the_three_loads_succeed(world: &mut KernelWorld) {
    let anchored = scenario(world);
    assert_eq!(anchored.many.len(), 3);
    assert!(anchored.many.iter().all(Result::is_ok));
}

#[then("le point de contrôle utilisé est celui désigné par l'instantané")]
fn the_checkpoint_used_is_the_designated_one(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let full = state_hash(&replay(Tally::default(), &anchored.log).unwrap()).unwrap();
    for (load, &i) in anchored.many.iter().zip(&[0, 2, 5]) {
        let id = anchored.per_tick[i].checkpoint_id();
        let index = anchored
            .log
            .facts()
            .iter()
            .position(|f| f.id() == id)
            .unwrap();
        let load = load.as_ref().unwrap();
        // The load starts at the designated checkpoint and ends at the same state.
        assert_eq!(load.facts_read, anchored.log.len() - index);
        assert_eq!(state_hash(&load.state).unwrap(), full);
    }
}

#[given("un instantané qui désigne un point de contrôle absent du journal")]
fn snapshot_of_an_absent_checkpoint(world: &mut KernelWorld) {
    let anchored = scenario(world);
    // Same ticks, other number of facts per tick: other identifiers.
    anchored.snapshot = Anchored::every_tick(2, 6).per_tick[2].clone();
}

#[then("le résultat indique que le préfixe n'est pas vérifié")]
fn result_says_the_prefix_is_not_verified(world: &mut KernelWorld) {
    assert_eq!(
        scenario(world).loaded().prefix,
        PrefixStatus::EngagedNotVerified
    );
}

#[then("ce résultat ne se confond pas avec celui d'une vérification complète")]
fn result_is_not_a_full_verification(world: &mut KernelWorld) {
    let anchored = scenario(world);
    // The status is a type of its own, not the result of `FactLog::verify`.
    fn type_of<T>(_: &T) -> &'static str {
        std::any::type_name::<T>()
    }
    assert_ne!(
        type_of(&anchored.loaded().prefix),
        type_of(&anchored.log.verify())
    );
}

#[given("le dixième fait du préfixe dont un octet est altéré")]
fn tenth_fact_of_the_prefix_altered(world: &mut KernelWorld) {
    // The checkpoint is at index `prefix`; the prefix is before it.
    scenario(world).alter(9);
}

#[then("l'état chargé est identique à celui du journal d'origine")]
fn loaded_state_is_the_origin_one(world: &mut KernelWorld) {
    let anchored = scenario(world);
    let mut origin = Anchored::build(anchored.prefix, anchored.suffix);
    let head = origin.log.head();
    origin.load(head);
    assert_eq!(anchored.loaded().state, origin.loaded().state);
}

#[then("la vérification du préfixe est refusée en désignant le dixième fait du préfixe")]
fn prefix_verification_designates_the_tenth_fact(world: &mut KernelWorld) {
    let anchored = scenario(world);
    match verify_prefix(&anchored.snapshot, &anchored.log) {
        Err(SnapshotError::Chain(ChainBreak::Fact { index, id })) => {
            assert_eq!(index, 9);
            assert_eq!(id, anchored.log.facts()[9].id());
        }
        other => panic!("unexpected outcome: {other:?}"),
    }
}

#[when("l'instantané est chargé avec la tête attendue, puis le préfixe est vérifié")]
fn load_then_verify_the_prefix(world: &mut KernelWorld) {
    load_with_head(world);
    let anchored = scenario(world);
    anchored.prefix_check = Some(verify_prefix(&anchored.snapshot, &anchored.log));
}

#[then("les deux opérations réussissent")]
fn both_operations_succeed(world: &mut KernelWorld) {
    let anchored = scenario(world);
    anchored.loaded();
    assert_eq!(anchored.prefix_check, Some(Ok(())));
}

#[then("la vérification complète de la chaîne du journal réussit aussi")]
fn the_full_verification_succeeds_too(world: &mut KernelWorld) {
    assert_eq!(scenario(world).log.verify(), Ok(()));
}
