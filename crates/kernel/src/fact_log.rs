//! Minimal fact log: append-only, ordered, deterministic identifiers.
//! No hash chain, snapshot or persistence yet (`specs/noyau/journal-et-instantanes.md`,
//! JI-I2, JI-I8, JI-I9: later modules).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::fact::{EntityId, Fact, FactPayload};

/// Why an append was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactLogError {
    /// The tick is lower than the tick of the last recorded fact.
    TickWentBackwards { last: u64, given: u64 },
    /// More than `u32::MAX` facts in one tick (refused, never truncated).
    SequenceOverflow,
}

/// Fact log of one region.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactLog {
    region: String,
    facts: Vec<Fact>,
}

impl FactLog {
    /// `region` must match `^[a-z0-9-]+$` (envelope schema); this is the
    /// caller's responsibility for now.
    pub fn new(region: &str) -> Self {
        FactLog {
            region: String::from(region),
            facts: Vec::new(),
        }
    }

    /// Appends a fact at `tick` and returns it. The identifier is
    /// `<region>-t<tick:015>-<sequence:08>`; the sequence restarts at 0 on
    /// each new tick.
    pub fn append(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.append_caused_by(tick, executor, None, payload)
    }

    /// Like `append`, with the identifier of the fact that caused this one
    /// (`causation_id` of the envelope).
    pub fn append_caused_by(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.append_full(tick, executor, causation, None, payload)
    }

    /// Like `append`, for a fact produced by an intention: `intent_id` is
    /// the identifier of the intention (`produced_by` of the envelope).
    pub fn append_produced_by(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        intent_id: String,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.append_full(tick, executor, None, Some(intent_id), payload)
    }

    fn append_full(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        produced_by: Option<String>,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        let sequence = match self.facts.last() {
            Some(last) if tick < last.tick => {
                return Err(FactLogError::TickWentBackwards {
                    last: last.tick,
                    given: tick,
                });
            }
            Some(last) if tick == last.tick => last
                .sequence
                .checked_add(1)
                .ok_or(FactLogError::SequenceOverflow)?,
            _ => 0,
        };
        let id = format!("{}-t{:015}-{:08}", self.region, tick, sequence);
        self.facts.push(Fact {
            id,
            tick,
            sequence,
            executor,
            causation,
            produced_by,
            payload,
        });
        Ok(self.facts.last().expect("a fact was just pushed"))
    }

    pub fn len(&self) -> usize {
        self.facts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    /// Facts in recording order.
    pub fn iter(&self) -> core::slice::Iter<'_, Fact> {
        self.facts.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fact::MessageParams;

    fn entry(logbook: u64) -> FactPayload {
        FactPayload::LogbookEntryRecorded {
            logbook: EntityId(logbook),
            category: String::from("navigation"),
            author: EntityId(10),
            content: crate::fact::EntryContent::Robot {
                message_id: String::from("takeoff"),
                params: MessageParams::new(),
            },
        }
    }

    #[test]
    fn new_log_is_empty() {
        let log = FactLog::new("r1");
        assert!(log.is_empty());
        assert_eq!(log.len(), 0);
    }

    #[test]
    fn identifier_follows_the_envelope_format() {
        let mut log = FactLog::new("r1");
        let fact = log.append(100, None, entry(1)).unwrap();
        assert_eq!(fact.id(), "r1-t000000000000100-00000000");
        assert_eq!(fact.fact_type(), "logbook.entry.recorded");
    }

    #[test]
    fn sequence_increases_within_a_tick_and_restarts_on_a_new_tick() {
        let mut log = FactLog::new("r1");
        log.append(5, None, entry(1)).unwrap();
        log.append(5, None, entry(1)).unwrap();
        log.append(6, None, entry(1)).unwrap();
        let ids: Vec<&str> = log.iter().map(|f| f.id()).collect();
        assert_eq!(
            ids,
            [
                "r1-t000000000000005-00000000",
                "r1-t000000000000005-00000001",
                "r1-t000000000000006-00000000",
            ]
        );
    }

    #[test]
    fn identifiers_are_strictly_increasing() {
        let mut log = FactLog::new("r1");
        for tick in [0, 0, 3, 3, 3, 10] {
            log.append(tick, None, entry(1)).unwrap();
        }
        let ids: Vec<&str> = log.iter().map(|f| f.id()).collect();
        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn a_tick_going_backwards_is_refused_and_the_log_is_unchanged() {
        let mut log = FactLog::new("r1");
        log.append(10, None, entry(1)).unwrap();
        let before = log.clone();
        let result = log.append(9, None, entry(1));
        assert_eq!(
            result,
            Err(FactLogError::TickWentBackwards { last: 10, given: 9 })
        );
        assert_eq!(log, before);
    }

    #[test]
    fn a_recorded_fact_never_changes_when_others_are_appended() {
        let mut log = FactLog::new("r1");
        let first = log.append(1, Some(EntityId(7)), entry(1)).unwrap().clone();
        log.append(1, None, entry(2)).unwrap();
        log.append(2, None, entry(3)).unwrap();
        assert_eq!(log.iter().next(), Some(&first));
        assert_eq!(log.len(), 3);
    }

    #[test]
    fn same_appends_give_the_same_log() {
        let build = || {
            let mut log = FactLog::new("r1");
            log.append(1, Some(EntityId(7)), entry(1)).unwrap();
            log.append(1, None, entry(2)).unwrap();
            log.append(4, None, entry(1)).unwrap();
            log
        };
        assert_eq!(build(), build());
    }

    #[test]
    fn executor_is_recorded() {
        let mut log = FactLog::new("r1");
        let fact = log.append(1, Some(EntityId(7)), entry(1)).unwrap();
        assert_eq!(fact.executor(), Some(EntityId(7)));
    }

    /// JI-I2 (`specs/noyau/journal-et-instantanes.md`; `docs/decisions/2026-11-20-format-des-faits.md`):
    /// `prev_hash` of a fact is the SHA-256 of the canonical JSON of the previous fact
    /// of the same region (the first one: the hash of the journal header). Not implemented: the gap shows at every `cargo test`
    /// (`ignored` line); `cargo test -- --ignored` shows it failing.
    #[test]
    #[ignore = "JI-I2 : chaînage non implémenté"]
    fn each_fact_carries_the_hash_of_the_previous_one() {
        let mut log = FactLog::new("r1");
        log.append(1, None, entry(1)).unwrap();
        log.append(1, None, entry(2)).unwrap();
        // Expected once implemented: facts[1].prev_hash() == sha256(canonical_json(facts[0])),
        // and the first fact of the region has no predecessor.
        unimplemented!("JI-I2: Fact has no prev_hash yet");
    }
}
