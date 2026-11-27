//! Snapshots and replay (`specs/noyau/journal-et-instantanes.md`, JI-I9,
//! JI-I10).
//!
//! The state of a region is any serializable value that knows how to apply a
//! fact (`RegionState`). Its fingerprint is the SHA-256 of its canonical JSON
//! alone, without the chain head (D4: no circularity). A snapshot is only
//! valid together with the `region.checkpointed` fact that carries the same
//! fingerprint, recorded last in its tick. Durable code: it knows nothing of
//! any particular world.

use alloc::string::String;
use serde::Serialize;

use crate::canonical::{CanonicalError, to_canonical_bytes};
use crate::fact::{Fact, FactPayload, Payload};
use crate::fact_log::{FactLog, FactLogError};
use crate::journal::{ChainBreak, Hash, verify_chain_from};
use crate::time::WorldTime;

/// Why a state refused a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApplyError(pub &'static str);

/// A state rebuilt by applying facts in recording order. Checkpoints are not
/// passed to `apply`: they carry no change of state.
pub trait RegionState<P: Payload = FactPayload>: Serialize {
    fn apply(&mut self, fact: &Fact<P>) -> Result<(), ApplyError>;
}

/// Why a snapshot could not be taken, loaded or replayed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    /// The state has no canonical form (a float, for example).
    Canonical,
    /// The checkpoint could not be recorded.
    Log(FactLogError),
    /// The log has no fact with the identifier of the snapshot's checkpoint.
    CheckpointMissing,
    /// That fact is not a `region.checkpointed`, or its time or tick differs.
    NotTheCheckpoint,
    /// The state does not match the fingerprint of the checkpoint (JI-T18).
    StateHashMismatch,
    /// The chain of the log is broken (JI-T17).
    Chain(ChainBreak),
    /// A fact was refused by the state.
    Apply(ApplyError),
    /// The kept facts of the log do not match the memory fingerprint of the snapshot.
    MemoryMismatch,
    /// The log lost facts: it cannot be replayed from its first one.
    ReplayAfterDeletion,
}

/// SHA-256 of the canonical JSON of the state alone.
pub fn state_hash<S: Serialize + ?Sized>(state: &S) -> Result<Hash, CanonicalError> {
    Ok(Hash::of(&to_canonical_bytes(state)?))
}

/// The complete state of a region at a checkpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot<S> {
    checkpoint_id: String,
    world_time: WorldTime,
    region_tick: u64,
    state: S,
}

impl<S: Clone + Serialize> Snapshot<S> {
    /// Records the checkpoint of the region in `log` (last fact of `tick`)
    /// and returns the snapshot bound to it.
    pub fn take<P: Payload>(
        log: &mut FactLog<P>,
        tick: u64,
        world_time: WorldTime,
        state: &S,
    ) -> Result<Snapshot<S>, SnapshotError>
    where
        S: RegionState<P>,
    {
        let hash = state_hash(state).map_err(|_| SnapshotError::Canonical)?;
        let id = String::from(
            log.checkpoint(tick, world_time, hash)
                .map_err(SnapshotError::Log)?
                .id(),
        );
        Ok(Snapshot {
            checkpoint_id: id,
            world_time,
            region_tick: tick,
            state: state.clone(),
        })
    }

    pub fn state(&self) -> &S {
        &self.state
    }

    /// Test support: lets a test damage the state held.
    #[cfg(feature = "test-support")]
    pub(crate) fn state_mut(&mut self) -> &mut S {
        &mut self.state
    }

    pub fn checkpoint_id(&self) -> &str {
        &self.checkpoint_id
    }

    pub fn world_time(&self) -> WorldTime {
        self.world_time
    }

    pub fn region_tick(&self) -> u64 {
        self.region_tick
    }

    /// Index in `log` of the checkpoint this snapshot is bound to, after
    /// checking the chain, the checkpoint and the state fingerprint (JI-I9).
    fn checked_index<P: Payload>(&self, log: &FactLog<P>) -> Result<usize, SnapshotError> {
        log.verify().map_err(SnapshotError::Chain)?;
        let index = log
            .facts()
            .iter()
            .position(|f| f.id() == self.checkpoint_id)
            .ok_or(SnapshotError::CheckpointMissing)?;
        let checkpoint = log.facts()[index]
            .payload()
            .as_checkpoint()
            .ok_or(SnapshotError::NotTheCheckpoint)?;
        if checkpoint.world_time_ms != self.world_time.0
            || checkpoint.region_tick != self.region_tick
        {
            return Err(SnapshotError::NotTheCheckpoint);
        }
        let own = state_hash(&self.state).map_err(|_| SnapshotError::Canonical)?;
        if checkpoint.state_hash != own.to_hex() {
            return Err(SnapshotError::StateHashMismatch);
        }
        Ok(index)
    }
}

fn apply_all<P: Payload, S: RegionState<P>>(
    state: &mut S,
    facts: &[Fact<P>],
) -> Result<(), SnapshotError> {
    for fact in facts {
        if fact.payload().as_checkpoint().is_some() {
            continue;
        }
        state.apply(fact).map_err(SnapshotError::Apply)?;
    }
    Ok(())
}

/// Full replay: the state obtained by applying every fact of the log, in
/// order, to the initial state of the region.
pub fn replay<P: Payload, S: RegionState<P>>(
    initial: S,
    log: &FactLog<P>,
) -> Result<S, SnapshotError> {
    if log.has_lost_facts() {
        return Err(SnapshotError::ReplayAfterDeletion);
    }
    log.verify().map_err(SnapshotError::Chain)?;
    let mut state = initial;
    apply_all(&mut state, log.facts())?;
    Ok(state)
}

/// Replay from a snapshot: loads the snapshot (refused if it does not match
/// its checkpoint), then applies the facts that follow it.
pub fn replay_from_snapshot<P: Payload, S: RegionState<P> + Clone>(
    snapshot: &Snapshot<S>,
    log: &FactLog<P>,
) -> Result<S, SnapshotError> {
    let index = snapshot.checked_index(log)?;
    let mut state = snapshot.state.clone();
    apply_all(&mut state, &log.facts()[index + 1..])?;
    Ok(state)
}

/// Result of an anchored load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchoredLoad<S> {
    pub state: S,
    /// Facts read by the load: the checkpoint and the suffix (CA-I1).
    pub facts_read: usize,
    /// What the load says about the prefix (CA-I5).
    pub prefix: PrefixStatus,
}

/// What an anchored load establishes about the prefix. A distinct type, so
/// that a load result cannot be taken for a full verification (CA-I5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixStatus {
    /// The prefix is committed to by the checkpoint's `prev_hash` but was not
    /// read; `verify_prefix` checks it.
    EngagedNotVerified,
}

/// Position of the checkpoint designated by the snapshot, found by tick.
pub(crate) fn checkpoint_position<P: Payload>(
    snapshot_tick: u64,
    checkpoint_id: &str,
    facts: &[Fact<P>],
) -> Result<usize, SnapshotError> {
    let end = facts.partition_point(|f| f.tick() <= snapshot_tick);
    let index = end.checked_sub(1).ok_or(SnapshotError::CheckpointMissing)?;
    if facts[index].id() != checkpoint_id {
        return Err(SnapshotError::CheckpointMissing);
    }
    Ok(index)
}

/// Verifies the prefix: the chain from the header to the `prev_hash` of the
/// snapshot's checkpoint. A break designates the fact, by its index in the
/// log. It reads the log only; it cannot change a loaded state (CA-I6).
pub fn verify_prefix<P: Payload, S>(
    snapshot: &Snapshot<S>,
    log: &FactLog<P>,
) -> Result<(), SnapshotError> {
    let facts = log.facts();
    let index = checkpoint_position(snapshot.region_tick, &snapshot.checkpoint_id, facts)?;
    verify_chain_from(
        log.header().hash(),
        &facts[..index],
        facts[index].prev_hash(),
    )
    .map_err(SnapshotError::Chain)
}

/// Loads a snapshot anchored at its checkpoint: the state is the snapshot's
/// state with the suffix (the facts after the checkpoint) applied. The
/// checkpoint is found by its tick, without scanning the log.
pub fn load_anchored<P: Payload, S: RegionState<P> + Clone>(
    snapshot: &Snapshot<S>,
    log: &FactLog<P>,
    expected_head: Hash,
) -> Result<AnchoredLoad<S>, SnapshotError> {
    let facts = log.facts();
    let index = checkpoint_position(snapshot.region_tick, &snapshot.checkpoint_id, facts)?;
    // The state is authenticated by the checkpoint (CA-I3).
    let checkpoint = facts[index]
        .payload()
        .as_checkpoint()
        .ok_or(SnapshotError::NotTheCheckpoint)?;
    if checkpoint.world_time_ms != snapshot.world_time.0
        || checkpoint.region_tick != snapshot.region_tick
    {
        return Err(SnapshotError::NotTheCheckpoint);
    }
    let own = state_hash(&snapshot.state).map_err(|_| SnapshotError::Canonical)?;
    if checkpoint.state_hash != own.to_hex() {
        return Err(SnapshotError::StateHashMismatch);
    }
    // The suffix, from the checkpoint to the expected head (CA-I2). A break is
    // reported with its index in the log, not in the verified stretch.
    verify_chain_from(facts[index].prev_hash(), &facts[index..], expected_head)
        .map_err(|brk| SnapshotError::Chain(brk.shifted(index)))?;
    let mut state = snapshot.state.clone();
    apply_all(&mut state, &facts[index + 1..])?;
    Ok(AnchoredLoad {
        state,
        facts_read: facts[index..].len(),
        prefix: PrefixStatus::EngagedNotVerified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fact::EntityId;
    use crate::journal::JournalHeader;
    use crate::rng::philox4x64_10;
    use alloc::collections::BTreeMap;
    use alloc::vec::Vec;
    use serde::Serialize;

    /// A lazy variable: a value and the instant it was computed (Q2).
    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    struct Lazy {
        value: i64,
        instant_ms: i64,
    }

    /// Minimal state: entries counted by logbook, a lazy variable, bubble
    /// tick counters. No random generator state (JI-T15).
    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
    struct Tally {
        entries: BTreeMap<String, u64>,
        lazy: BTreeMap<String, Lazy>,
        bubble_ticks: BTreeMap<String, u64>,
    }

    impl RegionState for Tally {
        fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
            match fact.payload() {
                FactPayload::LogbookEntryRecorded { logbook, .. } => {
                    let key = alloc::format!("{}", logbook.0);
                    *self.entries.entry(key.clone()).or_insert(0) += 1;
                    self.lazy.insert(
                        key.clone(),
                        Lazy {
                            value: self.entries[&key] as i64,
                            instant_ms: fact.tick() as i64 * 60_000,
                        },
                    );
                    *self.bubble_ticks.entry(key).or_insert(0) += 1;
                    Ok(())
                }
                _ => Err(ApplyError("unexpected fact")),
            }
        }
    }

    fn sample(seed: u64, i: u64) -> u64 {
        philox4x64_10([i, 0, 0, 0], [seed, 7])[0]
    }

    fn entry(logbook: u64) -> FactPayload {
        use crate::fact::{EntryContent, MessageParams};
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

    fn header(seed: u64) -> JournalHeader {
        JournalHeader {
            seed,
            ..JournalHeader::UNSEEDED
        }
    }

    /// A log of `n` ticks with 0 to 3 facts each; checkpoints at the ticks
    /// chosen by the generator. Returns the log, the snapshots taken and the
    /// final state.
    fn run(seed: u64, n: u64) -> (FactLog, Vec<Snapshot<Tally>>, Tally) {
        let mut log = FactLog::with_header("r1", header(seed));
        let mut state = Tally::default();
        let mut snapshots = Vec::new();
        let mut draw = 0;
        for tick in 1..=n {
            for _ in 0..sample(seed, tick) % 4 {
                draw += 1;
                let payload = entry(sample(seed, 1_000 + draw) % 5);
                let fact = log.append(tick, None, payload).unwrap().clone();
                state.apply(&fact).unwrap();
            }
            if sample(seed, 5_000 + tick).is_multiple_of(3) {
                let time = WorldTime(tick as i64 * 60_000);
                snapshots.push(Snapshot::take(&mut log, tick, time, &state).unwrap());
            }
        }
        (log, snapshots, state)
    }

    // JI-T05 (full replay) and JI-T06 (replay from a snapshot)
    #[test]
    fn replay_from_a_snapshot_equals_full_replay() {
        for seed in 0..20 {
            let (log, snapshots, state) = run(seed, 40);
            let full = replay(Tally::default(), &log).unwrap();
            assert_eq!(full, state, "seed {seed}");
            assert_eq!(
                state_hash(&full).unwrap(),
                state_hash(&state).unwrap(),
                "seed {seed}"
            );
            for snapshot in &snapshots {
                let from = replay_from_snapshot(snapshot, &log).unwrap();
                assert_eq!(from, full, "seed {seed}, {}", snapshot.checkpoint_id());
            }
        }
    }

    // CA-T01
    #[test]
    fn anchored_load_equals_full_replay_and_old_load() {
        for seed in 0..20 {
            let (log, snapshots, _) = run(seed, 40);
            let full = replay(Tally::default(), &log).unwrap();
            for snapshot in &snapshots {
                let loaded = load_anchored(snapshot, &log, log.head()).unwrap();
                let old = replay_from_snapshot(snapshot, &log).unwrap();
                assert_eq!(loaded.state, old, "seed {seed}");
                assert_eq!(loaded.state, full, "seed {seed}");
                assert_eq!(
                    state_hash(&loaded.state).unwrap(),
                    state_hash(&full).unwrap()
                );
            }
        }
    }

    /// A log, the snapshot with the longest suffix, its checkpoint index.
    fn with_long_suffix(seed: u64) -> (FactLog, Snapshot<Tally>, usize) {
        let (log, snapshots, _) = run(seed, 40);
        let snapshot = snapshots.first().unwrap().clone();
        let index = log
            .facts()
            .iter()
            .position(|f| f.id() == snapshot.checkpoint_id())
            .unwrap();
        assert!(log.len() - index > 5, "seed {seed}: suffix too short");
        (log, snapshot, index)
    }

    // CA-T03: an altered fact of the suffix is refused and designated.
    #[test]
    fn an_altered_fact_of_the_suffix_is_refused_and_designated() {
        for seed in 0..20 {
            let (mut log, snapshot, index) = with_long_suffix(seed);
            let head = log.head();
            let target = index + 3;
            let id = String::from(log.facts()[target].id());
            log.facts_mut()[target].payload = entry(99);
            assert_eq!(
                load_anchored(&snapshot, &log, head),
                Err(SnapshotError::Chain(ChainBreak::Fact { index: target, id })),
                "seed {seed}"
            );
        }
    }

    // CA-T04: another expected head is refused.
    #[test]
    fn an_other_expected_head_is_refused() {
        for seed in 0..20 {
            let (log, snapshot, _) = with_long_suffix(seed);
            let last = log.facts().last().unwrap();
            assert_eq!(
                load_anchored(&snapshot, &log, Hash::of(b"elsewhere")),
                Err(SnapshotError::Chain(ChainBreak::Fact {
                    index: log.len() - 1,
                    id: String::from(last.id())
                })),
                "seed {seed}"
            );
            assert!(load_anchored(&snapshot, &log, log.head()).is_ok());
        }
    }

    // CA-T11: the same altered log gives the same refusal, every time.
    #[test]
    fn the_same_altered_log_gives_the_same_refusal() {
        for seed in 0..20 {
            let (mut log, snapshot, index) = with_long_suffix(seed);
            let head = log.head();
            log.facts_mut()[index + 2].payload = entry(99);
            let first = load_anchored(&snapshot, &log, head);
            assert!(first.is_err());
            assert_eq!(first, load_anchored(&snapshot, &log, head), "seed {seed}");
        }
    }

    // CA-T07: the load says the prefix is engaged, not verified.
    #[test]
    fn the_load_states_that_the_prefix_is_not_verified() {
        let (log, snapshot, _) = with_long_suffix(1);
        let loaded = load_anchored(&snapshot, &log, log.head()).unwrap();
        assert_eq!(loaded.prefix, PrefixStatus::EngagedNotVerified);
    }

    // CA-T08: a prefix alteration is not seen by the load, does not change the
    // loaded state, and is detected by the prefix verification.
    #[test]
    fn an_altered_prefix_fact_is_seen_by_the_prefix_verification_only() {
        let mut exercised = 0;
        for seed in 0..20 {
            let (mut log, snapshot, index) = with_long_suffix(seed);
            if index < 2 {
                continue;
            }
            exercised += 1;
            let head = log.head();
            let before = load_anchored(&snapshot, &log, head).unwrap();
            for target in [0, index / 2, index - 1] {
                let original = log.facts()[target].payload.clone();
                let id = String::from(log.facts()[target].id());
                log.facts_mut()[target].payload = entry(99);
                let after = load_anchored(&snapshot, &log, head).unwrap();
                assert_eq!(after.state, before.state, "seed {seed}");
                assert_eq!(
                    verify_prefix(&snapshot, &log),
                    Err(SnapshotError::Chain(ChainBreak::Fact { index: target, id })),
                    "seed {seed}, fact {target}"
                );
                log.facts_mut()[target].payload = original;
            }
            assert_eq!(verify_prefix(&snapshot, &log), Ok(()), "seed {seed}");
        }
        assert!(exercised >= 10, "too few seeds with a prefix");
    }

    // CA-T09: load plus prefix verification equal the old full verification.
    #[test]
    fn load_and_prefix_verification_equal_the_full_verification() {
        for seed in 0..20 {
            let (mut log, snapshot, index) = with_long_suffix(seed);
            let head = log.head();
            for target in [None, Some(1), Some(index + 2)] {
                if let Some(t) = target {
                    log.facts_mut()[t].payload = entry(99);
                }
                let both = load_anchored(&snapshot, &log, head).is_ok()
                    && verify_prefix(&snapshot, &log).is_ok();
                assert_eq!(both, log.verify().is_ok(), "seed {seed}, {target:?}");
                if target.is_some() {
                    log = with_long_suffix(seed).0;
                }
            }
        }
    }

    // CA-T02: the number of facts read does not depend on the prefix.
    #[test]
    fn anchored_load_reads_the_checkpoint_and_the_suffix_only() {
        let suffix = 10;
        let mut reads = alloc::vec::Vec::new();
        for prefix in [3, 50, 500] {
            let mut log = FactLog::with_header("r1", header(1));
            let mut state = Tally::default();
            for i in 0..prefix {
                let fact = log
                    .append(i as u64 + 1, None, entry(i as u64 % 5))
                    .unwrap()
                    .clone();
                state.apply(&fact).unwrap();
            }
            let tick = prefix as u64 + 1;
            let snapshot = Snapshot::take(&mut log, tick, WorldTime(tick as i64), &state).unwrap();
            for i in 0..suffix {
                log.append(tick + 1 + i as u64, None, entry(i as u64 % 5))
                    .unwrap();
            }
            let loaded = load_anchored(&snapshot, &log, log.head()).unwrap();
            reads.push(loaded.facts_read);
        }
        assert_eq!(reads, [suffix + 1; 3]);
    }

    /// A log of `ticks` ticks of `per_tick` facts each, with a checkpoint
    /// closing every tick, and the snapshot of each of them.
    fn checkpoint_every_tick(per_tick: usize, ticks: u64) -> (FactLog, Vec<Snapshot<Tally>>) {
        let mut log = FactLog::with_header("r1", header(1));
        let mut state = Tally::default();
        let mut snapshots = Vec::new();
        for tick in 1..=ticks {
            for i in 0..per_tick {
                let fact = log.append(tick, None, entry(i as u64)).unwrap().clone();
                state.apply(&fact).unwrap();
            }
            snapshots.push(Snapshot::take(&mut log, tick, WorldTime(tick as i64), &state).unwrap());
        }
        (log, snapshots)
    }

    // CA-T10: the checkpoint is found at the first, an intermediate and the
    // last tick, and is the one the snapshot designates.
    #[test]
    fn anchored_load_finds_the_checkpoint_at_any_tick() {
        let (log, snapshots) = checkpoint_every_tick(3, 6);
        let full = state_hash(&replay(Tally::default(), &log).unwrap()).unwrap();
        for snapshot in [&snapshots[0], &snapshots[2], &snapshots[5]] {
            let index = log
                .facts()
                .iter()
                .position(|f| f.id() == snapshot.checkpoint_id())
                .unwrap();
            let loaded = load_anchored(snapshot, &log, log.head()).unwrap();
            assert_eq!(loaded.facts_read, log.len() - index);
            assert_eq!(state_hash(&loaded.state).unwrap(), full);
        }
    }

    // CA-T10: a snapshot whose checkpoint is not in the log is refused.
    #[test]
    fn anchored_load_refuses_an_absent_checkpoint() {
        let (log, _) = checkpoint_every_tick(3, 6);
        // Same ticks, other number of facts: other identifiers.
        let (_, others) = checkpoint_every_tick(2, 9);
        for snapshot in [&others[2], &others[8]] {
            assert_eq!(
                load_anchored(snapshot, &log, log.head()),
                Err(SnapshotError::CheckpointMissing)
            );
        }
        // Before the first fact of the log.
        let mut early = FactLog::with_header("r1", header(1));
        let snapshot = Snapshot::take(&mut early, 0, WorldTime(0), &Tally::default()).unwrap();
        assert_eq!(
            load_anchored(&snapshot, &log, log.head()),
            Err(SnapshotError::CheckpointMissing)
        );
    }

    // CA-T05: an altered byte of the state of the snapshot is refused.
    #[test]
    fn anchored_load_refuses_an_altered_state() {
        for seed in 0..20 {
            let (log, snapshot, _) = with_long_suffix(seed);
            let mut altered = snapshot.clone();
            altered.state.entries.insert(String::from("zz"), 1);
            assert_eq!(
                load_anchored(&altered, &log, log.head()),
                Err(SnapshotError::StateHashMismatch),
                "seed {seed}"
            );
        }
    }

    // CA-T06: a snapshot against another region's log, against an ordinary
    // fact, or with another world time is refused.
    #[test]
    fn anchored_load_refuses_a_snapshot_that_does_not_match_its_checkpoint() {
        for seed in 0..20 {
            let (log, snapshot, _) = with_long_suffix(seed);

            let mut elsewhere = FactLog::with_header("r2", header(seed));
            for fact in log.facts() {
                elsewhere
                    .append(fact.tick(), None, fact.payload().clone())
                    .unwrap();
            }
            assert_eq!(
                load_anchored(&snapshot, &elsewhere, elsewhere.head()),
                Err(SnapshotError::CheckpointMissing),
                "seed {seed}"
            );

            let ordinary = log
                .facts()
                .windows(2)
                .find(|w| w[0].payload().as_checkpoint().is_none() && w[0].tick() != w[1].tick())
                .map(|w| w[0].clone())
                .expect("an ordinary fact closes a tick");
            let mut on_ordinary = snapshot.clone();
            on_ordinary.checkpoint_id = String::from(ordinary.id());
            on_ordinary.region_tick = ordinary.tick();
            assert_eq!(
                load_anchored(&on_ordinary, &log, log.head()),
                Err(SnapshotError::NotTheCheckpoint),
                "seed {seed}"
            );

            let mut other_time = snapshot.clone();
            other_time.world_time = WorldTime(snapshot.world_time.0 + 1);
            assert_eq!(
                load_anchored(&other_time, &log, log.head()),
                Err(SnapshotError::NotTheCheckpoint),
                "seed {seed}"
            );
        }
    }

    // Reproducibility: same seed, same journal and same fingerprints.
    #[test]
    fn same_seed_gives_the_same_journal_and_checkpoints() {
        for seed in 0..20 {
            let (a, sa, _) = run(seed, 30);
            let (b, sb, _) = run(seed, 30);
            assert_eq!(a, b);
            assert_eq!(a.head(), b.head());
            assert_eq!(sa, sb);
        }
        assert_ne!(run(1, 30).0.head(), run(2, 30).0.head());
    }

    // JI-T15
    #[test]
    fn same_state_same_fingerprint_whatever_the_chain_head() {
        let mut state = Tally::default();
        state.entries.insert(String::from("3"), 2);
        state.lazy.insert(
            String::from("3"),
            Lazy {
                value: 2,
                instant_ms: 120_000,
            },
        );
        state.bubble_ticks.insert(String::from("9"), 14);
        let mut other_order = Tally::default();
        other_order.bubble_ticks.insert(String::from("9"), 14);
        other_order.lazy = state.lazy.clone();
        other_order.entries.insert(String::from("3"), 2);
        assert_eq!(
            state_hash(&state).unwrap(),
            state_hash(&other_order).unwrap()
        );
        // The lazy variables and the bubble counters are in the canonical form.
        let text = alloc::string::String::from_utf8(to_canonical_bytes(&state).unwrap()).unwrap();
        assert!(text.contains("\"instant_ms\":120000"));
        assert!(text.contains("\"bubble_ticks\":{\"9\":14}"));
        assert!(!text.contains("rng"));
        // Two logs with different heads, same state: same fingerprint.
        let mut a = FactLog::with_header("r1", header(1));
        let mut b = FactLog::with_header("r1", header(2));
        let sa = Snapshot::take(&mut a, 1, WorldTime(60_000), &state).unwrap();
        let sb = Snapshot::take(&mut b, 1, WorldTime(60_000), &state).unwrap();
        assert_ne!(a.head(), b.head());
        assert_eq!(
            state_hash(sa.state()).unwrap(),
            state_hash(sb.state()).unwrap()
        );
    }

    // JI-T17
    #[test]
    fn a_snapshot_without_its_checkpoint_is_refused() {
        let (log, snapshots, _) = run(3, 40);
        let snapshot = snapshots.first().expect("a checkpoint was drawn").clone();
        // Another log (other seed): no such checkpoint.
        let (other, _, _) = run(4, 3);
        assert!(matches!(
            replay_from_snapshot(&snapshot, &other),
            Err(SnapshotError::CheckpointMissing) | Err(SnapshotError::NotTheCheckpoint)
        ));
        // A snapshot naming an ordinary fact is refused.
        let mut wrong = snapshot.clone();
        wrong.checkpoint_id = String::from(
            log.facts()
                .iter()
                .find(|f| !matches!(f.payload(), FactPayload::RegionCheckpointed { .. }))
                .unwrap()
                .id(),
        );
        assert_eq!(
            replay_from_snapshot(&wrong, &log),
            Err(SnapshotError::NotTheCheckpoint)
        );
        // A different recorded time or tick is refused.
        let mut shifted = snapshot.clone();
        shifted.world_time = WorldTime(shifted.world_time.0 + 1);
        assert_eq!(
            replay_from_snapshot(&shifted, &log),
            Err(SnapshotError::NotTheCheckpoint)
        );
    }

    // JI-T17: a checkpoint whose prev_hash does not designate the previous fact.
    #[test]
    fn a_checkpoint_with_a_wrong_prev_hash_is_refused() {
        let (log, snapshots, _) = run(5, 40);
        let snapshot = snapshots.last().unwrap().clone();
        let mut forged = log.clone();
        let index = forged
            .facts()
            .iter()
            .position(|f| f.id() == snapshot.checkpoint_id())
            .unwrap();
        forged.facts_mut()[index].prev_hash = Hash::of(b"elsewhere");
        assert!(matches!(
            replay_from_snapshot(&snapshot, &forged),
            Err(SnapshotError::Chain(ChainBreak::Fact { .. }))
        ));
    }

    // JI-T18
    #[test]
    fn altering_the_state_of_a_snapshot_is_detected() {
        for seed in 0..20 {
            let (log, snapshots, _) = run(seed, 30);
            for snapshot in snapshots {
                let mut altered = snapshot.clone();
                altered.state.entries.insert(String::from("99"), 1);
                assert_eq!(
                    replay_from_snapshot(&altered, &log),
                    Err(SnapshotError::StateHashMismatch),
                    "seed {seed}"
                );
                let mut lazy = snapshot.clone();
                lazy.state.lazy.insert(
                    String::from("0"),
                    Lazy {
                        value: 0,
                        instant_ms: 0,
                    },
                );
                assert_eq!(
                    replay_from_snapshot(&lazy, &log),
                    Err(SnapshotError::StateHashMismatch)
                );
            }
        }
    }

    // JI-T20
    #[test]
    fn the_checkpoint_is_the_last_fact_of_its_tick() {
        for seed in 0..20 {
            let (mut log, snapshots, state) = run(seed, 30);
            for (i, fact) in log.facts().iter().enumerate() {
                if matches!(fact.payload(), FactPayload::RegionCheckpointed { .. }) {
                    let next = log.facts().get(i + 1);
                    assert!(next.is_none_or(|n| n.tick() > fact.tick()));
                }
            }
            // Close the current tick with a checkpoint, whatever it holds.
            let tick = log.facts().last().map_or(1, Fact::tick);
            let _ = snapshots;
            let mut closed = log.clone();
            let already = matches!(
                closed.facts().last().map(Fact::payload),
                Some(FactPayload::RegionCheckpointed { .. })
            );
            if !already {
                Snapshot::take(&mut closed, tick, WorldTime(0), &state).unwrap();
            }
            let before = closed.clone();
            assert_eq!(
                closed.append(tick, None, entry(1)).unwrap_err(),
                FactLogError::TickClosed
            );
            assert_eq!(
                Snapshot::take(&mut closed, tick, WorldTime(0), &state).unwrap_err(),
                SnapshotError::Log(FactLogError::TickClosed)
            );
            assert_eq!(closed, before);
            // The next tick is open.
            assert!(closed.append(tick + 1, None, entry(1)).is_ok());
            let _ = &mut log;
        }
    }

    #[test]
    fn the_checkpoint_has_kind_system_and_carries_time_and_tick() {
        let mut log = FactLog::with_header("r1", header(1));
        let state = Tally::default();
        Snapshot::take(&mut log, 7, WorldTime(420_000), &state).unwrap();
        let fact = &log.facts()[0];
        assert_eq!(fact.fact_type(), "region.checkpointed");
        assert_eq!(fact.payload().kind(), crate::fact::FactKind::System);
        assert!(
            alloc::string::String::from_utf8(fact.canonical_bytes().unwrap())
                .unwrap()
                .contains("\"kind\":\"system\"")
        );
        assert!(
            alloc::string::String::from_utf8(fact.canonical_bytes().unwrap())
                .unwrap()
                .contains("\"world_time_ms\":420000")
        );
    }

    #[test]
    fn a_state_with_a_float_has_no_snapshot() {
        #[derive(Clone, Debug, Serialize)]
        struct Bad(f64);
        impl RegionState for Bad {
            fn apply(&mut self, _: &Fact) -> Result<(), ApplyError> {
                Ok(())
            }
        }
        let mut log = FactLog::new("r1");
        assert_eq!(
            Snapshot::take(&mut log, 1, WorldTime(0), &Bad(1.5)).unwrap_err(),
            SnapshotError::Canonical
        );
        assert!(log.is_empty());
    }
}

#[cfg(test)]
mod schema_tests {
    extern crate std;
    use std::string::String;
    /// The checkpoint schema declares the system kind and the world engine as sole emitter.
    #[test]
    fn the_checkpoint_schema_declares_kind_system_and_the_world_engine() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../schemas/facts/region.checkpointed.v1.schema.json"
        );
        let text: String = std::fs::read_to_string(path).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["x-kinds"], serde_json::json!(["system"]));
        assert_eq!(v["x-emitters"], serde_json::json!(["world-engine"]));
        assert_eq!(v["properties"]["state_hash"]["pattern"], "^[0-9a-f]{64}$");
    }
}
