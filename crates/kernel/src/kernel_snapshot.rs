//! The snapshot of a whole kernel, taken to delete old facts and to start again from it
//! (`specs/noyau/suppression-des-faits.md`, sections 3.5 to 3.8).

use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

use crate::fact::Fact;
use crate::journal::Hash;
use crate::live::LiveState;
use crate::rule::Rulebook;
use crate::snapshot::{ApplyError, RegionState, Snapshot, SnapshotError, state_hash};

/// All the next calls of a kernel depend on, apart from the indexes the kept facts give back.
/// The stations left to check travel with the value but stay out of its hash: they depend on
/// the checks asked, not on the facts alone.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct KernelState {
    pub(crate) state: LiveState,
    pub(crate) rules: Rulebook,
}

impl RegionState for KernelState {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.rules.record(fact);
        self.state.follow(fact);
        Ok(())
    }
}

/// The state of a kernel at a checkpoint of its log. Only a value in memory: its written form
/// belongs to persistence.
#[derive(Clone, Debug)]
pub struct KernelSnapshot(pub(crate) Snapshot<KernelState>);

impl KernelSnapshot {
    pub fn checkpoint_id(&self) -> &str {
        self.0.checkpoint_id()
    }

    pub fn region_tick(&self) -> u64 {
        self.0.region_tick()
    }

    /// SHA-256 of the canonical form of the state, as the checkpoint carries it.
    pub fn state_hash(&self) -> Hash {
        state_hash(self.0.state()).expect("a snapshot was taken of a canonical state")
    }

    /// Test support: damages the state held.
    #[cfg(feature = "test-support")]
    pub fn damage(&mut self) {
        self.0.state_mut().state.damage();
    }
}

/// Proof that a snapshot gives back its state: what a deletion asks for.
#[derive(Clone, Debug)]
pub struct VerifiedSnapshot {
    pub(crate) checkpoint_id: String,
    pub(crate) region_tick: u64,
    pub(crate) state_hash: Hash,
}

/// What a deletion removed (specs/noyau/suppression-des-faits.md, section 3.7).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deletion {
    /// Number of facts removed.
    pub removed: usize,
    /// Those no series keeps, by fact type, in the order of the names.
    pub unstored: Vec<UnstoredFacts>,
}

/// Removed facts of one type that no series keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnstoredFacts {
    pub fact_type: String,
    pub count: usize,
    pub first_tick: u64,
    pub last_tick: u64,
}

/// Why a snapshot, a verification, a deletion or a restore was refused. Nothing changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetentionError {
    /// The world gives no duration for ordinary facts: nothing is deleted.
    Undefined,
    /// A deadline of the tick is still to run.
    DeadlinesPending,
    /// Reactions were not yet handed to the caller.
    ReactionsPending,
    Snapshot(SnapshotError),
}

impl RetentionError {
    /// The refusal code of section 3.9; `None` for a refusal of the log itself.
    pub fn code(&self) -> Option<&'static str> {
        Some(match self {
            Self::Undefined => "retention_undefined",
            Self::DeadlinesPending => "snapshot_deadlines_pending",
            Self::ReactionsPending => "snapshot_reactions_pending",
            Self::Snapshot(error) => match error {
                SnapshotError::CheckpointMissing | SnapshotError::NotTheCheckpoint => {
                    "checkpoint_missing"
                }
                SnapshotError::StateHashMismatch => "snapshot_state_mismatch",
                SnapshotError::MemoryMismatch => "snapshot_memory_mismatch",
                SnapshotError::Chain(_) => "chain_broken",
                SnapshotError::ReplayAfterDeletion => "replay_after_deletion",
                SnapshotError::Canonical | SnapshotError::Log(_) | SnapshotError::Apply(_) => {
                    return None;
                }
            },
        })
    }
}
