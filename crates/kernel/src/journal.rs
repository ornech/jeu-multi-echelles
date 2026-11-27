//! Journal header and hash chain (`specs/noyau/journal-et-instantanes.md`,
//! JI-I2, JI-I3, JI-I8).
//!
//! The header is not a fact: its SHA-256 is the `prev_hash` of the first fact
//! of the region. Each next fact carries the SHA-256 of the canonical JSON of
//! the previous one, so any alteration breaks the chain from there on.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::canonical::{self, CanonicalError};
use crate::fact::{Fact, Payload};

/// A SHA-256 digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hash(pub [u8; 32]);

impl Hash {
    /// SHA-256 of `bytes`.
    pub fn of(bytes: &[u8]) -> Hash {
        Hash(Sha256::digest(bytes).into())
    }

    /// 64 lowercase hexadecimal digits (the form of the envelope `prev_hash`).
    pub fn to_hex(&self) -> String {
        let mut out = String::with_capacity(64);
        for byte in self.0 {
            for nibble in [byte >> 4, byte & 0xf] {
                out.push(char::from_digit(u32::from(nibble), 16).expect("a nibble is a hex digit"));
            }
        }
        out
    }
}

/// Header of a region journal, created with the region (JI-I8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct JournalHeader {
    /// World seed (`Context` of the counter-based draws).
    pub seed: u64,
    /// Version of the fact schemas.
    pub schema_version: u32,
    /// Hash of the rules data the journal was produced with.
    pub rules_hash: [u8; 32],
    /// Version of the draw algorithm (Philox 4x64-10 is 1).
    pub draw_algorithm_version: u32,
}

impl JournalHeader {
    /// Provisional header for a kernel built without a seed: the seed enters
    /// with the toy world (roadmap step 11).
    pub const UNSEEDED: JournalHeader = JournalHeader {
        seed: 0,
        schema_version: 1,
        rules_hash: [0; 32],
        draw_algorithm_version: 1,
    };

    /// Canonical bytes of the header.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        canonical::to_canonical_bytes(self).expect("a header only holds integers")
    }

    /// Hash of the header: `prev_hash` of the first fact.
    pub fn hash(&self) -> Hash {
        Hash::of(&self.canonical_bytes())
    }
}

/// Where a chain verification found the break.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChainBreak {
    /// The first fact does not point to the hash of the header.
    Header,
    /// This fact was altered (or removed after it): its hash is not the one
    /// recorded by its successor, or by the head of the log for the last one.
    Fact { index: usize, id: String },
    /// A fact has no canonical form.
    NotCanonical(CanonicalError),
}

impl ChainBreak {
    /// The same break, in a log that holds the verified stretch from `offset`.
    pub(crate) fn shifted(self, offset: usize) -> ChainBreak {
        match self {
            ChainBreak::Fact { index, id } => ChainBreak::Fact {
                index: offset + index,
                id,
            },
            other => other,
        }
    }
}

/// Verifies a chain: the header, then every fact, then the recorded head.
/// `head` is the hash of the last fact (the hash of the header when there is none).
pub fn verify_chain<P: Payload>(
    header: &JournalHeader,
    facts: &[Fact<P>],
    head: Hash,
) -> Result<(), ChainBreak> {
    verify_chain_from(header.hash(), facts, head)
}

/// Verifies a stretch of a chain: the first fact must point to `start`, then
/// every fact to the previous one, and the last hash must be `head`. A break at
/// the first fact is reported as `ChainBreak::Header`, whatever `start` is.
pub fn verify_chain_from<P: Payload>(
    start: Hash,
    facts: &[Fact<P>],
    head: Hash,
) -> Result<(), ChainBreak> {
    let mut expected = start;
    for (index, fact) in facts.iter().enumerate() {
        if fact.prev_hash != expected {
            return Err(if index == 0 {
                ChainBreak::Header
            } else {
                broken(index - 1, &facts[index - 1])
            });
        }
        expected = fact.hash().map_err(ChainBreak::NotCanonical)?;
    }
    if expected != head {
        return Err(match facts.last() {
            Some(last) => broken(facts.len() - 1, last),
            None => ChainBreak::Header,
        });
    }
    Ok(())
}

fn broken<P: Payload>(index: usize, fact: &Fact<P>) -> ChainBreak {
    ChainBreak::Fact {
        index,
        id: String::from(fact.id()),
    }
}
