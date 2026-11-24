//! PROVISIONAL(g1-storage): round-trip comparison between written and read facts, and classification
//! of the jsonb witness (BS-T08, BS-T17, BS-I10) ; exit: accepted decision on the durable FactLog schema.
use sha2::{Digest, Sha256};

/// Storage key of a fact: its region, its local tick and its sequence number in the tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FactKey {
    pub region: u64,
    pub tick: u64,
    pub sequence: u64,
}

/// A fact as written: its canonical bytes and the hash the kernel declares for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub key: FactKey,
    pub bytes: Vec<u8>,
    pub hash: [u8; 32],
}

/// A fact as read back from the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    pub key: FactKey,
    pub bytes: Vec<u8>,
}

/// Why a read fact differs from the written one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Missing,
    Unexpected,
    KeyDiffers,
    BytesDiffer,
    HashDiffers,
}

/// Result of the byte-for-byte comparison of one execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed { first: FactKey, reason: Reason },
}

/// What an execution is: a grid combination, or the jsonb witness outside the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Grid,
    JsonbWitness,
}

/// Verdict kept in the report: a witness difference is an expected gap, never a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Passed,
    Failed { first: FactKey, reason: Reason },
    ExpectedGap { first: FactKey },
    ExpectedGapAbsent,
}

impl Verdict {
    /// Only a passed grid combination enters a median (BS-I10).
    pub fn counts_in_medians(&self) -> bool {
        matches!(self, Verdict::Passed)
    }

    /// Only a grid combination can fail the round trip.
    pub fn is_round_trip_failure(&self) -> bool {
        matches!(self, Verdict::Failed { .. })
    }
}

/// SHA-256 of the given bytes.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Compares the facts read, in key order, with the facts written: the first difference is named.
pub fn compare(written: &[Written], read: &[Read]) -> Outcome {
    for index in 0..written.len().max(read.len()) {
        let (w, r) = match (written.get(index), read.get(index)) {
            (Some(w), Some(r)) => (w, r),
            (Some(w), None) => return failed(w.key, Reason::Missing),
            (None, Some(r)) => return failed(r.key, Reason::Unexpected),
            (None, None) => unreachable!("index below the longer length"),
        };
        if w.key != r.key {
            return failed(w.key, Reason::KeyDiffers);
        }
        if w.bytes != r.bytes {
            return failed(w.key, Reason::BytesDiffer);
        }
        if sha256(&r.bytes) != w.hash {
            return failed(w.key, Reason::HashDiffers);
        }
    }
    Outcome::Passed
}

fn failed(first: FactKey, reason: Reason) -> Outcome {
    Outcome::Failed { first, reason }
}

/// Classifies an outcome: the jsonb witness is expected to differ (BS-T17).
pub fn classify(kind: Kind, outcome: Outcome) -> Verdict {
    match (kind, outcome) {
        (Kind::Grid, Outcome::Passed) => Verdict::Passed,
        (Kind::Grid, Outcome::Failed { first, reason }) => Verdict::Failed { first, reason },
        (Kind::JsonbWitness, Outcome::Passed) => Verdict::ExpectedGapAbsent,
        (Kind::JsonbWitness, Outcome::Failed { first, .. }) => Verdict::ExpectedGap { first },
    }
}
