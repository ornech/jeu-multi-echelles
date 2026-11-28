//! Which facts are kept for good and for how long the others are
//! (`specs/noyau/suppression-des-faits.md`).
//!
//! A fact an intention produced is always kept. The other kept sorts come from definition
//! facts. The fingerprint of the kept facts proves that none was removed, added, altered or
//! moved once the facts around them are gone.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use core::ops::Range;
use serde::Serialize;

use crate::catalog::{Catalog, DefinitionError};
use crate::fact::{Fact, FactPayload, OWN_SHAPE_TYPES, Payload};
use crate::journal::Hash;
use crate::market::as_pairs;
use crate::rule::{Rulebook, TypeRef};
use crate::time::TickDuration;

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// A fact type, with the ledger reason it is restricted to, if any.
type Sort = (String, Option<String>);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Retention {
    /// World time an ordinary fact is kept; `None`: nothing is ever deleted.
    duration_ms: Option<i64>,
    /// Kept sorts, with the tick and order number of their definition: a sort holds for the
    /// facts recorded after it.
    #[serde(serialize_with = "as_pairs")]
    kinds: BTreeMap<Sort, (u64, u32)>,
    /// Fingerprint of the kept facts, chained in recording order.
    memory: [u8; 32],
    /// The tick of the first ordinary declared fact of each type, in a world that deletes
    /// (specs/noyau/series-des-regles.md, section 3.8).
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    first_ordinary: BTreeMap<TypeRef, u64>,
}

impl Retention {
    pub(crate) fn duration_ms(&self) -> Option<i64> {
        self.duration_ms
    }

    /// Whether the duration allows an ordinary fact of `tick` to be deleted at `now`.
    pub(crate) fn outlived(&self, tick: u64, now: u64) -> bool {
        self.duration_ms.is_some_and(|duration| {
            let age = i128::from(now) - i128::from(tick);
            age * i128::from(TICK_MS) > i128::from(duration)
        })
    }

    /// Whether, among `ticks`, facts of the type may have been deleted at `now`: whether they
    /// were or not changes nothing.
    pub(crate) fn may_have_destroyed(&self, fact: &TypeRef, ticks: &Range<u64>, now: u64) -> bool {
        self.outlived(ticks.start, now)
            && self
                .first_ordinary
                .get(fact)
                .is_some_and(|&first| first < ticks.end && self.outlived(first, now))
    }

    pub(crate) fn keeps(&self, fact: &Fact) -> bool {
        // A checkpoint carries no change of state: an old one is of no use.
        if fact.payload().as_checkpoint().is_some() {
            return false;
        }
        if fact.produced_by().is_some() {
            return true;
        }
        let at = (fact.tick(), fact.sequence());
        let name = fact.payload().fact_type();
        let defined = |reason: Option<&str>| {
            let sort = (name.to_string(), reason.map(ToString::to_string));
            self.kinds.get(&sort).is_some_and(|since| *since < at)
        };
        !self.kinds.is_empty()
            && (defined(None)
                || fact
                    .payload()
                    .ledger_reason()
                    .is_some_and(|r| defined(Some(r))))
    }

    /// The fingerprint the kept facts among `facts` give, in their order.
    pub(crate) fn memory_of<'a>(&self, facts: impl Iterator<Item = &'a Fact>) -> [u8; 32] {
        facts.filter(|fact| self.keeps(fact)).fold([0; 32], chained)
    }

    pub(crate) fn memory(&self) -> [u8; 32] {
        self.memory
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        if self.keeps(fact) {
            self.memory = chained(self.memory, fact);
        } else if self.duration_ms.is_some()
            && let FactPayload::Declared(declared) = fact.payload()
        {
            self.first_ordinary
                .entry(declared.fact.clone())
                .or_insert(fact.tick());
        }
        match fact.payload() {
            FactPayload::RetentionDurationDefined { duration_ms, .. } => {
                self.duration_ms.get_or_insert(*duration_ms);
            }
            FactPayload::RetentionKindDefined {
                fact_type,
                ledger_reason,
                ..
            } => {
                let sort = (fact_type.clone(), ledger_reason.clone());
                self.kinds
                    .entry(sort)
                    .or_insert((fact.tick(), fact.sequence()));
            }
            _ => {}
        }
    }

    /// Whether a retention definition not yet recorded is accepted (section 3.9).
    pub(crate) fn validate(
        &self,
        catalog: &Catalog,
        rules: &Rulebook,
        payload: &FactPayload,
    ) -> Result<(), DefinitionError> {
        if !payload
            .creation_reason()
            .is_some_and(|reason| catalog.has_reason(reason))
        {
            return Err(DefinitionError::UnknownReason);
        }
        match payload {
            FactPayload::RetentionDurationDefined { duration_ms, .. } => {
                if *duration_ms <= 0 {
                    return Err(DefinitionError::RetentionBadDuration);
                }
                if self.duration_ms.is_some() {
                    return Err(DefinitionError::RetentionDurationExists);
                }
            }
            FactPayload::RetentionKindDefined {
                fact_type,
                ledger_reason,
                ..
            } => {
                if !OWN_SHAPE_TYPES.contains(&fact_type.as_str()) && !rules.declares(fact_type) {
                    return Err(DefinitionError::RetentionUnknownType);
                }
                if let Some(reason) = ledger_reason
                    && catalog.ledger_direction(reason).is_none()
                {
                    return Err(DefinitionError::UnknownReason);
                }
                let sort = (fact_type.clone(), ledger_reason.clone());
                if self.kinds.contains_key(&sort) {
                    return Err(DefinitionError::RetentionKindExists);
                }
            }
            _ => return Err(DefinitionError::NotADefinitionFact),
        }
        Ok(())
    }
}

/// The fingerprint after one more kept fact.
fn chained(memory: [u8; 32], fact: &Fact) -> [u8; 32] {
    let hash = fact.hash().expect("a recorded fact has a canonical form");
    let mut bytes = [0; 64];
    bytes[..32].copy_from_slice(&memory);
    bytes[32..].copy_from_slice(&hash.0);
    Hash::of(&bytes).0
}
