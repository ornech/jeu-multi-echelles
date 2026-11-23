//! The fact log, the hash chain and the snapshots work for any payload type
//! (`Payload` trait), not only for `FactPayload`. A second payload type proves
//! it; the real world keeps `FactPayload` by default.

use kernel::{
    ApplyError, ChainBreak, CheckpointData, Fact, FactKind, FactLog, FactLogError, JournalHeader,
    Payload, RegionState, Snapshot, SnapshotError, WorldTime, replay, replay_from_snapshot,
    state_hash, verify_chain,
};
use serde::Serialize;

/// Test payload: a counter that can be added to, and a checkpoint.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
enum Other {
    Added {
        amount: u64,
    },
    Checkpointed {
        world_time_ms: i64,
        region_tick: u64,
        state_hash: String,
    },
}

impl Payload for Other {
    fn fact_type(&self) -> &'static str {
        match self {
            Other::Added { .. } => "other.counter.added",
            Other::Checkpointed { .. } => "region.checkpointed",
        }
    }
    fn type_version(&self) -> u32 {
        1
    }
    fn kind(&self) -> FactKind {
        match self {
            Other::Added { .. } => FactKind::World,
            Other::Checkpointed { .. } => FactKind::System,
        }
    }
    fn as_checkpoint(&self) -> Option<CheckpointData> {
        match self {
            Other::Checkpointed {
                world_time_ms,
                region_tick,
                state_hash,
            } => Some(CheckpointData {
                world_time_ms: *world_time_ms,
                region_tick: *region_tick,
                state_hash: state_hash.clone(),
            }),
            _ => None,
        }
    }
    fn checkpoint(data: CheckpointData) -> Self {
        Other::Checkpointed {
            world_time_ms: data.world_time_ms,
            region_tick: data.region_tick,
            state_hash: data.state_hash,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
struct Counter {
    total: u64,
}

impl RegionState<Other> for Counter {
    fn apply(&mut self, fact: &Fact<Other>) -> Result<(), ApplyError> {
        match fact.payload() {
            Other::Added { amount } => {
                self.total += amount;
                Ok(())
            }
            Other::Checkpointed { .. } => Err(ApplyError("checkpoint is not applied")),
        }
    }
}

fn header(seed: u64) -> JournalHeader {
    JournalHeader {
        seed,
        ..JournalHeader::UNSEEDED
    }
}

fn build(seed: u64) -> (FactLog<Other>, Counter) {
    let mut log = FactLog::<Other>::with_header("r1", header(seed));
    let mut state = Counter::default();
    for tick in 1..=6u64 {
        let fact = log
            .append(
                tick,
                None,
                Other::Added {
                    amount: tick * seed,
                },
            )
            .unwrap()
            .clone();
        state.apply(&fact).unwrap();
    }
    (log, state)
}

#[test]
fn another_payload_type_is_chained_and_verified() {
    let (log, _) = build(3);
    assert_eq!(log.len(), 6);
    assert_eq!(log.verify(), Ok(()));
    assert_eq!(log.facts()[0].fact_type(), "other.counter.added");
    assert_eq!(log.facts()[0].id(), "r1-t000000000000001-00000000");
}

#[test]
fn same_appends_same_chain_and_the_seed_changes_it() {
    for seed in 0..20 {
        assert_eq!(build(seed).0, build(seed).0);
        assert_eq!(build(seed).0.head(), build(seed).0.head());
    }
    assert_ne!(build(1).0.head(), build(2).0.head());
}

#[test]
fn altering_a_fact_of_another_payload_type_is_detected() {
    let (log, _) = build(5);
    let mut facts: Vec<Fact<Other>> = log.iter().cloned().collect();
    // Rebuild a forged fact through a second log with a different content.
    let mut forged = FactLog::<Other>::with_header("r1", header(5));
    forged
        .append(1, None, Other::Added { amount: 999 })
        .unwrap();
    facts[0] = forged.facts()[0].clone();
    assert!(matches!(
        verify_chain(&header(5), &facts, log.head()),
        Err(ChainBreak::Fact { index: 0, .. })
    ));
}

#[test]
fn the_checkpoint_closes_its_tick_for_any_payload_type() {
    let (mut log, state) = build(3);
    let snapshot = Snapshot::take(&mut log, 6, WorldTime(360_000), &state).unwrap();
    assert_eq!(
        log.facts().last().unwrap().payload().kind(),
        FactKind::System
    );
    assert_eq!(
        log.append(6, None, Other::Added { amount: 1 }).unwrap_err(),
        FactLogError::TickClosed
    );
    assert!(log.append(7, None, Other::Added { amount: 1 }).is_ok());
    assert_eq!(snapshot.region_tick(), 6);
}

#[test]
fn replay_and_snapshot_replay_agree_for_any_payload_type() {
    for seed in 0..20 {
        let (mut log, mut state) = build(seed);
        let snapshot = Snapshot::take(&mut log, 6, WorldTime(360_000), &state).unwrap();
        for tick in 7..=9u64 {
            let fact = log
                .append(tick, None, Other::Added { amount: tick })
                .unwrap()
                .clone();
            state.apply(&fact).unwrap();
        }
        let full: Counter = replay(Counter::default(), &log).unwrap_or_else(|e| {
            // The checkpoint is skipped, never applied.
            panic!("seed {seed}: {e:?}")
        });
        assert_eq!(full, state);
        assert_eq!(replay_from_snapshot(&snapshot, &log).unwrap(), state);
        assert_eq!(state_hash(&full).unwrap(), state_hash(&state).unwrap());
    }
}

#[test]
fn a_wrong_snapshot_is_refused_for_any_payload_type() {
    let (mut log, state) = build(4);
    Snapshot::take(&mut log, 6, WorldTime(360_000), &state).unwrap();
    // A snapshot taken in another log whose checkpoint has the same
    // identifier but another fingerprint: the state does not match.
    let mut elsewhere = FactLog::<Other>::with_header("r1", header(4));
    for tick in 1..=6u64 {
        elsewhere
            .append(tick, None, Other::Added { amount: 1 })
            .unwrap();
    }
    let wrong =
        Snapshot::take(&mut elsewhere, 6, WorldTime(360_000), &Counter { total: 1 }).unwrap();
    assert_eq!(
        replay_from_snapshot(&wrong, &log),
        Err(SnapshotError::StateHashMismatch)
    );
}
