//! The fact log of a kernel with its live state (`specs/noyau/etat-en-memoire.md`): all the
//! kernel deduces from the facts, brought up to date at each fact recorded, without reading
//! the log again.
//!
//! The log is private to this module: the only way to write is to append through [`LiveLog`],
//! which follows each new fact (EM-I3). Nothing here is stored or sent: the log stays the only
//! source (EM-I4), and following its facts from the first one gives the same state (EM-I2).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::catalog::Catalog;
use crate::creation::Entities;
use crate::fact::{EntityId, Fact, FactPayload, Producer};
use crate::fact_log::{FactLog, FactLogError};
use crate::market::Market;
use crate::population::{Population, PopulationError, Surroundings};
use crate::rule::Rulebook;

/// What the facts of a log give. The rules are kept apart, in [`LiveLog`]: a fact enters them
/// only once its own rules have read the tables.
#[derive(Clone, Debug, Default)]
pub(crate) struct LiveState {
    pub(crate) catalog: Catalog,
    pub(crate) entities: Entities,
    pub(crate) market: Market,
    pub(crate) population: Population,
    /// Position of the first fact each intention produced.
    intents: BTreeMap<String, usize>,
    /// Positions of the entries of each logbook, in recording order.
    logbooks: BTreeMap<EntityId, Vec<usize>>,
    /// Stations changed since their population checks last passed (section 3.4). A cache of
    /// what is left to check: every other station passes them.
    unsettled: BTreeSet<EntityId>,
}

impl LiveState {
    /// Takes into account the fact recorded at `position`.
    fn follow(&mut self, position: usize, fact: &Fact) {
        if let Some(intent) = fact.produced_by() {
            self.intents.entry(intent.to_string()).or_insert(position);
        }
        self.catalog.apply(fact.payload());
        self.entities.apply(position, fact.payload());
        if let FactPayload::LogbookEntryRecorded { logbook, .. } = fact.payload() {
            self.logbooks.entry(*logbook).or_default().push(position);
        }
        self.market.follow(fact);
        self.population.follow(fact);
        self.unsettled
            .extend(self.population.stations_changed_by(fact.payload()));
        // A line that opens or moves its deadline changes what its station must satisfy.
        if let FactPayload::Declared(declared) = fact.payload()
            && let Some(station) = Market::station_rescheduled(declared)
        {
            self.unsettled.insert(station);
        }
    }

    pub(crate) fn intent(&self, id: &str) -> Option<usize> {
        self.intents.get(id).copied()
    }

    pub(crate) fn entries_of(&self, logbook: EntityId) -> &[usize] {
        self.logbooks.get(&logbook).map_or(&[], Vec::as_slice)
    }

    /// Whether the population component accepts a fact not yet recorded.
    pub(crate) fn check_population(
        &mut self,
        payload: &FactPayload,
    ) -> Result<(), PopulationError> {
        let around = Surroundings {
            market: &self.market,
            catalog: &self.catalog,
            entities: self.entities.known(),
        };
        self.population.check(payload, &around, &mut self.unsettled)
    }
}

/// The fact log of one region and what it gives.
#[derive(Clone, Debug)]
pub(crate) struct LiveLog {
    facts: FactLog,
    state: LiveState,
    /// Number of facts the state holds.
    followed: usize,
    rules: Rulebook,
    /// Number of facts the rules hold.
    booked: usize,
    #[cfg(feature = "test-support")]
    probe: probe::Probe,
}

impl LiveLog {
    pub(crate) fn new(region: &str) -> Self {
        LiveLog {
            facts: FactLog::new(region),
            state: LiveState::default(),
            followed: 0,
            rules: Rulebook::default(),
            booked: 0,
            #[cfg(feature = "test-support")]
            probe: probe::Probe::default(),
        }
    }

    /// The log itself, for callers outside the kernel. The kernel does not read it back.
    pub(crate) fn as_fact_log(&self) -> &FactLog {
        &self.facts
    }

    pub(crate) fn state(&self) -> &LiveState {
        &self.state
    }

    pub(crate) fn len(&self) -> usize {
        self.facts.len()
    }

    pub(crate) fn last_tick(&self) -> Option<u64> {
        self.facts.facts().last().map(Fact::tick)
    }

    /// A recorded fact the kernel hands to its caller.
    pub(crate) fn fact(&self, position: usize) -> &Fact {
        #[cfg(feature = "test-support")]
        self.probe.count_read();
        &self.facts.facts()[position]
    }

    /// The rules recorded by the facts before `position`, which never goes backwards.
    pub(crate) fn rules_before(&mut self, position: usize) -> &Rulebook {
        debug_assert!(position >= self.booked, "the rules only move forward");
        for fact in &self.facts.facts()[self.booked..position] {
            self.rules.record(fact);
        }
        self.booked = position;
        &self.rules
    }

    pub(crate) fn check_population(
        &mut self,
        payload: &FactPayload,
    ) -> Result<(), PopulationError> {
        self.state.check_population(payload)
    }

    pub(crate) fn append(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.write(|facts| facts.append(tick, executor, payload).map(drop))?;
        Ok(self.last())
    }

    pub(crate) fn append_caused_by(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        causation: Option<String>,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.write(|facts| {
            facts
                .append_caused_by(tick, executor, causation, payload)
                .map(drop)
        })?;
        Ok(self.last())
    }

    pub(crate) fn append_produced_by(
        &mut self,
        tick: u64,
        executor: Option<EntityId>,
        intent: String,
        payload: FactPayload,
    ) -> Result<&Fact, FactLogError> {
        self.write(|facts| {
            facts
                .append_produced_by(tick, executor, intent, payload)
                .map(drop)
        })?;
        Ok(self.last())
    }

    /// Appends all the facts or none, and returns them.
    pub(crate) fn append_all(
        &mut self,
        tick: u64,
        causation: Option<String>,
        produced_by: Option<Producer>,
        payloads: Vec<FactPayload>,
    ) -> Result<Vec<Fact>, FactLogError> {
        let before = self.len();
        self.write(|facts| {
            facts
                .append_all(tick, causation, produced_by, payloads)
                .map(drop)
        })?;
        Ok(self.facts.facts()[before..].to_vec())
    }

    /// The last fact, which the kernel has just recorded.
    pub(crate) fn last(&self) -> &Fact {
        self.facts.facts().last().expect("a fact was just recorded")
    }

    /// The single way to write: the state follows what the log accepted.
    fn write(
        &mut self,
        append: impl FnOnce(&mut FactLog) -> Result<(), FactLogError>,
    ) -> Result<(), FactLogError> {
        #[cfg(feature = "test-support")]
        self.probe.allow_write()?;
        let written = append(&mut self.facts);
        for position in self.followed..self.facts.len() {
            self.state.follow(position, &self.facts.facts()[position]);
        }
        self.followed = self.facts.len();
        written
    }
}

/// Test support of section 5 of the specification: counts the facts read back, compares the
/// live state with a replay and makes a write fail.
#[cfg(feature = "test-support")]
mod probe {
    use core::sync::atomic::{AtomicUsize, Ordering};

    use super::{LiveLog, LiveState};
    use crate::fact_log::FactLogError;
    use crate::rule::Rulebook;

    #[derive(Debug, Default)]
    pub(super) struct Probe {
        reads: AtomicUsize,
        /// Writes still allowed; `None`: all of them.
        writes_left: Option<usize>,
    }

    impl Clone for Probe {
        fn clone(&self) -> Self {
            Probe {
                reads: AtomicUsize::new(self.reads.load(Ordering::Relaxed)),
                writes_left: self.writes_left,
            }
        }
    }

    impl Probe {
        pub(super) fn count_read(&self) {
            self.reads.fetch_add(1, Ordering::Relaxed);
        }

        pub(super) fn allow_write(&mut self) -> Result<(), FactLogError> {
            match &mut self.writes_left {
                Some(0) => Err(FactLogError::SequenceOverflow),
                Some(left) => {
                    *left -= 1;
                    Ok(())
                }
                None => Ok(()),
            }
        }
    }

    impl LiveLog {
        pub(crate) fn reread_facts(&self) -> usize {
            self.probe.reads.load(Ordering::Relaxed)
        }

        pub(crate) fn fail_writes_after(&mut self, writes: Option<usize>) {
            self.probe.writes_left = writes;
        }

        /// Replaces the state and the rules by those a replay of the log gives.
        pub(crate) fn rebuild_live_state(&mut self) {
            self.state = self.replayed();
            self.rules = Rulebook::from_facts(self.facts.iter());
            self.booked = self.len();
        }

        fn replayed(&self) -> LiveState {
            let mut state = LiveState::default();
            for (position, fact) in self.facts.iter().enumerate() {
                state.follow(position, fact);
            }
            state
        }

        /// The first part of the live state that differs from a replay of the log, or from
        /// what it indexes.
        pub(crate) fn check_live_state(&self) -> Result<(), &'static str> {
            let replayed = self.replayed();
            let live = &self.state;
            // The rules lag behind until a rule reads them: brought up to date on a copy.
            let mut rules = self.rules.clone();
            for fact in &self.facts.facts()[self.booked..] {
                rules.record(fact);
            }
            let checks = [
                ("followed", self.followed == self.len()),
                ("catalog", live.catalog == replayed.catalog),
                ("entities", live.entities == replayed.entities),
                ("market", live.market == replayed.market),
                ("population", live.population == replayed.population),
                ("intents", live.intents == replayed.intents),
                ("logbooks", live.logbooks == replayed.logbooks),
                ("rules", rules == Rulebook::from_facts(self.facts.iter())),
                ("market indexes", live.market.indexes_hold()),
                ("population indexes", live.population.indexes_hold()),
                (
                    "settled stations",
                    live.population
                        .settled_stations_pass(&live.market, &live.unsettled),
                ),
            ];
            match checks.iter().find(|(_, holds)| !holds) {
                Some((part, _)) => Err(part),
                None => Ok(()),
            }
        }
    }
}
