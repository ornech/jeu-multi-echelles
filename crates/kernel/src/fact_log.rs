//! Fact log: append-only, ordered, deterministic identifiers, hash chain.
//! No snapshot or persistence yet (`specs/noyau/journal-et-instantanes.md`,
//! JI-I9: later modules).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::fact::{CheckpointData, EntityId, Fact, FactPayload, Payload, Producer};
use crate::journal::{ChainBreak, Hash, JournalHeader, verify_chain, verify_chain_from};
use crate::time::WorldTime;

/// Why an append was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactLogError {
    /// The tick is lower than the tick of the last recorded fact.
    TickWentBackwards { last: u64, given: u64 },
    /// More than 10^8 facts in one tick: the order number no longer fits the
    /// 8 digits of the identifier (refused, never truncated).
    SequenceOverflow,
    /// The fact has no canonical form (a float, for example): it cannot be chained.
    NotCanonical,
    /// The last fact of this tick is a checkpoint: it closes the tick (JI-I10).
    TickClosed,
}

/// Largest order number of a tick: 8 digits in the identifier.
const MAX_SEQUENCE: u32 = 99_999_999;

/// Fact log of one region.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactLog<P = FactPayload> {
    region: String,
    header: JournalHeader,
    facts: Vec<Fact<P>>,
    /// Hash of the last fact (of the header while the log is empty).
    head: Hash,
    /// `None` while no fact was removed. Otherwise the tick and order number of the first
    /// fact of the continuous part: the facts before it are kept ones, chained to nothing.
    continuous_from: Option<(u64, u32)>,
}

impl<P: Payload> FactLog<P> {
    /// `region` must match `^[a-z0-9-]+$` (envelope schema); this is the
    /// caller's responsibility for now.
    pub fn new(region: &str) -> Self {
        FactLog::with_header(region, JournalHeader::UNSEEDED)
    }

    /// A log created with its region and its header (JI-I8).
    pub fn with_header(region: &str, header: JournalHeader) -> Self {
        FactLog {
            region: String::from(region),
            header,
            facts: Vec::new(),
            head: header.hash(),
            continuous_from: None,
        }
    }

    pub fn header(&self) -> &JournalHeader {
        &self.header
    }

    /// Hash of the last fact (of the header while the log is empty).
    pub fn head(&self) -> Hash {
        self.head
    }

    /// Verifies the whole chain; on a break, designates the altered fact. After a deletion,
    /// the chain of the continuous part only: the kept facts before it are proven by the
    /// memory fingerprint of a snapshot.
    pub fn verify(&self) -> Result<(), ChainBreak> {
        let Some(from) = self.continuous_part()? else {
            return verify_chain(&self.header, &self.facts, self.head);
        };
        let part = &self.facts[from..];
        verify_chain_from(part[0].prev_hash(), part, self.head).map_err(|brk| brk.shifted(from))
    }

    /// Whether facts were removed.
    pub(crate) fn has_lost_facts(&self) -> bool {
        self.continuous_from.is_some()
    }

    /// Index of the first fact of the continuous part; `None` while no fact was removed. A
    /// break when that fact is no longer there.
    pub(crate) fn continuous_part(&self) -> Result<Option<usize>, ChainBreak> {
        let Some(first) = self.continuous_from else {
            return Ok(None);
        };
        let from = self.facts.partition_point(|f| (f.tick, f.sequence) < first);
        let key = |fact: &Fact<P>| (fact.tick, fact.sequence);
        if self.facts.get(from).is_some_and(|fact| key(fact) == first) {
            return Ok(Some(from));
        }
        // Designates the fact found in its place; the last one if the log stops before it.
        let index = from.min(self.facts.len().saturating_sub(1));
        Err(self
            .facts
            .get(index)
            .map_or(ChainBreak::Header, |fact| ChainBreak::Fact {
                index,
                id: fact.id.clone(),
            }))
    }

    /// The fact of a tick and order number, if the log still has it.
    pub(crate) fn find(&self, tick: u64, sequence: u32) -> Option<&Fact<P>> {
        self.facts
            .binary_search_by_key(&(tick, sequence), |f| (f.tick, f.sequence))
            .ok()
            .map(|index| &self.facts[index])
    }

    /// Removes, among the facts before `boundary`, those `keep` refuses, and returns how many.
    pub(crate) fn remove_before(
        &mut self,
        boundary: usize,
        keep: impl Fn(&Fact<P>) -> bool,
    ) -> usize {
        // The fact at the boundary starts the continuous part.
        let Some(first) = self.facts.get(boundary).map(|f| (f.tick, f.sequence)) else {
            return 0;
        };
        let rest = self.facts.split_off(boundary);
        self.facts.retain(keep);
        let kept = self.facts.len();
        self.facts.extend(rest);
        let removed = boundary - kept;
        if removed > 0 {
            self.continuous_from = Some(first);
        }
        removed
    }

    /// Appends a fact at `tick` and returns it. The identifier is
    /// `<region>-t<tick:015>-<sequence:08>`; the sequence restarts at 0 on
    /// each new tick.
    pub fn append(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        payload: P,
    ) -> Result<&Fact<P>, FactLogError> {
        self.append_caused_by(tick, executor, None, payload)
    }

    /// Like `append`, with the identifier of the fact that caused this one
    /// (`causation_id` of the envelope).
    pub fn append_caused_by(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        payload: P,
    ) -> Result<&Fact<P>, FactLogError> {
        self.append_full(tick, executor, causation, None, payload)
    }

    /// Like `append`, for a fact produced by an intention: `intent_id` is
    /// the identifier of the intention (`produced_by` of the envelope).
    pub fn append_produced_by(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        intent_id: String,
        payload: P,
    ) -> Result<&Fact<P>, FactLogError> {
        self.append_full(
            tick,
            executor,
            None,
            Some(Producer::Intent(intent_id)),
            payload,
        )
    }

    /// Rebuilds one recorded fact from its envelope. The caller must compare the returned
    /// canonical bytes with the persisted envelope; this method checks the log ordering and
    /// links the fact to the current chain head.
    pub fn append_recorded(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        intent_id: Option<String>,
        rule: Option<(String, u64)>,
        payload: P,
    ) -> Result<&Fact<P>, FactLogError> {
        if intent_id.is_some() && rule.is_some() {
            return Err(FactLogError::NotCanonical);
        }
        let producer = match (intent_id, rule) {
            (Some(id), None) => Some(Producer::Intent(id)),
            (None, Some((key, version))) => Some(Producer::Rule { key, version }),
            _ => None,
        };
        self.append_full(tick, executor, causation, producer, payload)
    }

    /// Appends at `tick` the facts of one operation, in order, and returns their identifiers:
    /// all of them, or none. They share their executor, cause and producer.
    pub(crate) fn append_all(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        produced_by: Option<Producer>,
        payloads: Vec<P>,
    ) -> Result<Vec<String>, FactLogError> {
        let (len, head) = (self.facts.len(), self.head);
        let mut ids = Vec::with_capacity(payloads.len());
        for payload in payloads {
            match self.append_full(
                tick,
                executor,
                causation.clone(),
                produced_by.clone(),
                payload,
            ) {
                Ok(fact) => ids.push(String::from(fact.id())),
                Err(error) => {
                    self.facts.truncate(len);
                    self.head = head;
                    return Err(error);
                }
            }
        }
        Ok(ids)
    }

    fn append_full(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        produced_by: Option<Producer>,
        payload: P,
    ) -> Result<&Fact<P>, FactLogError> {
        if let Some(last) = self.facts.last()
            && tick == last.tick
            && last.payload.as_checkpoint().is_some()
        {
            return Err(FactLogError::TickClosed);
        }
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
                .filter(|n| *n <= MAX_SEQUENCE)
                .ok_or(FactLogError::SequenceOverflow)?,
            _ => 0,
        };
        let id = format!("{}-t{:015}-{:08}", self.region, tick, sequence);
        let fact = Fact {
            id,
            tick,
            sequence,
            executor,
            causation,
            produced_by,
            payload,
            prev_hash: self.head,
        };
        // The hash is computed before the push: a fact without canonical form
        // leaves the log unchanged.
        let hash = fact.hash().map_err(|_| FactLogError::NotCanonical)?;
        self.facts.push(fact);
        self.head = hash;
        Ok(self.facts.last().expect("a fact was just pushed"))
    }

    /// Records the checkpoint of the region at `tick`: the last fact of the
    /// tick (JI-I10). Any later append in the same tick is refused.
    pub fn checkpoint(
        &mut self,
        tick: u64,
        world_time: WorldTime,
        state_hash: Hash,
    ) -> Result<&Fact<P>, FactLogError> {
        self.append(
            tick,
            None,
            P::checkpoint(CheckpointData {
                world_time_ms: world_time.0,
                region_tick: tick,
                state_hash: state_hash.to_hex(),
            }),
        )
    }

    /// Tests only (unit tests and the `test-support` feature): lets a test
    /// forge an altered log. Never part of a normal build.
    #[cfg(any(test, feature = "test-support"))]
    pub fn facts_mut(&mut self) -> &mut Vec<Fact<P>> {
        &mut self.facts
    }

    /// Facts in recording order.
    pub fn facts(&self) -> &[Fact<P>] {
        &self.facts
    }

    pub fn len(&self) -> usize {
        self.facts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    /// Facts in recording order.
    pub fn iter(&self) -> core::slice::Iter<'_, Fact<P>> {
        self.facts.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fact::MessageParams;
    use crate::journal::{ChainBreak, verify_chain};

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
        let log = FactLog::<FactPayload>::new("r1");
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

    fn header(seed: u64) -> JournalHeader {
        JournalHeader {
            seed,
            ..JournalHeader::UNSEEDED
        }
    }

    fn log_of(n: u64, seed: u64) -> FactLog {
        let mut log = FactLog::with_header("r1", header(seed));
        for i in 0..n {
            log.append(1 + i / 3, None, entry(i)).unwrap();
        }
        log
    }

    /// JI-I2: each fact carries the hash of the previous one.
    #[test]
    fn each_fact_carries_the_hash_of_the_previous_one() {
        let log = log_of(5, 7);
        let facts: Vec<&Fact> = log.iter().collect();
        for pair in facts.windows(2) {
            assert_eq!(pair[1].prev_hash(), pair[0].hash().unwrap());
        }
        assert_eq!(log.head(), facts[4].hash().unwrap());
        assert_eq!(log.verify(), Ok(()));
    }

    // JI-T14
    #[test]
    fn first_fact_points_to_the_header() {
        let log = log_of(3, 7);
        let first = log.iter().next().unwrap();
        assert_eq!(first.prev_hash(), header(7).hash());
        // An empty log has the header hash as its head.
        assert_eq!(
            FactLog::<FactPayload>::with_header("r1", header(7)).head(),
            header(7).hash()
        );
        // Another seed, another header, another chain.
        assert_ne!(header(7).hash(), header(8).hash());
        assert_ne!(log.head(), log_of(3, 8).head());
    }

    // JI-T14
    #[test]
    fn altering_the_header_seed_breaks_the_chain() {
        let log = log_of(4, 7);
        let facts: Vec<Fact> = log.iter().cloned().collect();
        assert_eq!(
            verify_chain(&header(8), &facts, log.head()),
            Err(ChainBreak::Header)
        );
    }

    // JI-T02
    #[test]
    fn altering_any_fact_is_detected_and_designated() {
        for seed in 0..20u64 {
            let n = 2 + seed % 7;
            let log = log_of(n, seed);
            let facts: Vec<Fact> = log.iter().cloned().collect();
            for target in 0..facts.len() {
                let mut altered = facts.clone();
                altered[target].payload = entry(1_000 + seed);
                let expected = ChainBreak::Fact {
                    index: target,
                    id: String::from(facts[target].id()),
                };
                assert_eq!(
                    verify_chain(&header(seed), &altered, log.head()),
                    Err(expected),
                    "seed {seed}, fact {target}"
                );
            }
        }
    }

    // JI-T02
    #[test]
    fn removing_the_last_fact_is_detected() {
        let log = log_of(4, 1);
        let mut facts: Vec<Fact> = log.iter().cloned().collect();
        facts.pop();
        assert!(matches!(
            verify_chain(&header(1), &facts, log.head()),
            Err(ChainBreak::Fact { index: 2, .. })
        ));
    }

    // JI-I3, reproducibility: same inputs, same bytes and same head.
    #[test]
    fn same_appends_give_the_same_chain() {
        assert_eq!(log_of(50, 3), log_of(50, 3));
        assert_eq!(log_of(50, 3).head(), log_of(50, 3).head());
    }

    // JI-T03 (the log has no modifying API: refusals leave it identical).
    #[test]
    fn a_refused_append_leaves_the_log_identical() {
        let mut log = log_of(4, 1);
        let before = log.clone();
        assert!(matches!(
            log.append(0, None, entry(9)),
            Err(FactLogError::TickWentBackwards { .. })
        ));
        assert_eq!(log, before);
    }

    #[test]
    fn order_number_beyond_eight_digits_is_refused() {
        let mut log = FactLog::new("r1");
        log.append(5, None, entry(1)).unwrap();
        log.facts[0].sequence = MAX_SEQUENCE;
        let before = log.clone();
        assert_eq!(
            log.append(5, None, entry(2)).unwrap_err(),
            FactLogError::SequenceOverflow
        );
        assert_eq!(log, before);
        // A new tick restarts at 0.
        assert_eq!(log.append(6, None, entry(2)).unwrap().sequence(), 0);
    }

    #[test]
    fn a_batch_is_recorded_whole_or_not_at_all() {
        let mut log = FactLog::new("r1");
        log.append(5, None, entry(1)).unwrap();
        log.facts[0].sequence = MAX_SEQUENCE - 1;
        let before = log.clone();
        // The first fact of the batch fits, the second one does not.
        assert_eq!(
            log.append_all(5, None, None, None, alloc::vec![entry(2), entry(3)]),
            Err(FactLogError::SequenceOverflow)
        );
        assert_eq!(log, before);
        let ids = log
            .append_all(
                6,
                Some(EntityId(7)),
                None,
                Some(Producer::Intent("bail".into())),
                alloc::vec![entry(2), entry(3)],
            )
            .unwrap();
        assert_eq!(ids, [log.facts[1].id(), log.facts[2].id()]);
        for fact in &log.facts[1..] {
            assert_eq!(fact.executor(), Some(EntityId(7)));
            assert_eq!(fact.produced_by(), Some("bail"));
        }
    }
}
