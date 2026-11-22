//! Entry point of the kernel: records facts of the world; a robot reacts to
//! them by its protocol (`docs/decisions/2026-11-22-consignation-reactive-du-robot.md`).

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};

use crate::creation::{self, CreationError};
use crate::fact::{EntityId, Fact, FactPayload, MessageParams};
use crate::fact_log::{FactLog, FactLogError};
use crate::protocol::{DEFAULT_PROTOCOL, ParamSource, ProtocolRule};

/// Why a write produced no fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubmitError {
    /// This fact type is not emitted by the world engine (`x-emitters`).
    EmitterNotAllowed,
    /// The fact log refused the write (for example a tick going backwards).
    Log(FactLogError),
    /// A creation fact was refused by the validator.
    Creation(CreationError),
}

/// Fact log of one region, and the robots that react to its facts.
#[derive(Clone, Debug)]
pub struct Kernel {
    log: FactLog,
    /// Robot of each vessel (provisional: no fact yet records the assignment).
    robots: BTreeMap<EntityId, EntityId>,
    protocol: &'static [ProtocolRule],
}

impl Kernel {
    pub fn new(region: &str) -> Self {
        Kernel {
            log: FactLog::new(region),
            robots: BTreeMap::new(),
            protocol: DEFAULT_PROTOCOL,
        }
    }

    pub fn fact_log(&self) -> &FactLog {
        &self.log
    }

    /// Declares `robot` as the companion robot of `vessel`. Provisional
    /// set-up: the assignment is not yet a fact.
    pub fn assign_robot(&mut self, vessel: EntityId, robot: EntityId) {
        self.robots.insert(vessel, robot);
    }

    /// Records a creation fact at `tick`, emitted by the world engine. The
    /// fact enters the log only if it carries all its mandatory links and
    /// they designate existing entities of the right kind (MCD-26).
    pub fn record_creation(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, CreationError> {
        creation::validate(&self.log, &payload)?;
        self.log
            .append(tick, None, payload)
            .map_err(CreationError::Log)
    }

    /// Place where a character or a robot is, from the creation facts.
    pub fn location_of(&self, entity: EntityId) -> Option<EntityId> {
        creation::location_of(&self.log, entity)
    }

    /// Berth of a vessel that has not left it yet, from the creation facts.
    pub fn moored_at(&self, vessel: EntityId) -> Option<EntityId> {
        creation::moored_at(&self.log, vessel)
    }

    /// Records a fact of the world at `tick`, as the world engine does (no
    /// actor, no intention), then lets the robot of the vessel react to it.
    /// Refused for a type whose `x-emitters` does not list the world engine.
    /// Test support only: not part of the production API.
    #[cfg(feature = "test-support")]
    pub fn record_world_fact(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, SubmitError> {
        if payload.is_creation() {
            return self
                .record_creation(tick, payload)
                .map_err(SubmitError::Creation);
        }
        if !payload.is_emitted_by_world_engine() {
            return Err(SubmitError::EmitterNotAllowed);
        }
        let id = self
            .log
            .append(tick, None, payload)
            .map_err(SubmitError::Log)?
            .id()
            .to_string();
        self.react(&id)?;
        Ok(self
            .log
            .iter()
            .find(|f| f.id() == id)
            .expect("just recorded"))
    }

    /// The robot of the vessel concerned records the fact if its protocol says
    /// so: an entry with the robot as author and the fact as cause. No delay,
    /// no text: a message identifier with parameters.
    #[cfg_attr(not(feature = "test-support"), allow(dead_code))]
    fn react(&mut self, fact_id: &str) -> Result<(), SubmitError> {
        let fact = self
            .log
            .iter()
            .find(|f| f.id() == fact_id)
            .expect("recorded");
        let tick = fact.tick();
        // No wildcard arm: a new variant does not compile until it is decided
        // here whether it triggers a reaction.
        let (vessel, base) = match fact.payload() {
            FactPayload::VesselDepartureOccurred { vessel, base } => (*vessel, base.clone()),
            FactPayload::LogbookEntryRecorded { .. }
            | FactPayload::PlaceCreationCompleted { .. }
            | FactPayload::CharacterCreationCompleted { .. }
            | FactPayload::VesselRegistrationCompleted { .. }
            | FactPayload::LogbookCreationCompleted { .. }
            | FactPayload::RobotCreationCompleted { .. } => return Ok(()),
        };
        let fact_type = fact.fact_type();
        let (Some(rule), Some(robot)) = (
            self.protocol.iter().find(|r| r.fact_type == fact_type),
            self.robots.get(&vessel).copied(),
        ) else {
            return Ok(());
        };
        let params: MessageParams = rule
            .params
            .iter()
            .map(|(name, source)| {
                let value = match source {
                    ParamSource::Base => base.clone(),
                    ParamSource::Tick => tick.to_string(),
                };
                (String::from(*name), value)
            })
            .collect();
        self.log
            .append_caused_by(
                tick,
                Some(robot),
                Some(String::from(fact_id)),
                FactPayload::LogbookEntryRecorded {
                    logbook: vessel,
                    author: robot,
                    message_id: String::from(rule.message_id),
                    params,
                },
            )
            .map_err(SubmitError::Log)?;
        Ok(())
    }

    /// Entries of the logbook of `vessel`, in recording order. A query:
    /// it writes no fact. The logbook is a view of the fact log.
    pub fn logbook_entries(&self, vessel: EntityId) -> impl Iterator<Item = &Fact> {
        self.log.iter().filter(move |fact| {
            matches!(fact.payload(),
                FactPayload::LogbookEntryRecorded { logbook, .. } if *logbook == vessel)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VESSEL: EntityId = EntityId(1);
    const OTHER_VESSEL: EntityId = EntityId(2);
    const ROBOT: EntityId = EntityId(10);

    fn departure(vessel: EntityId) -> FactPayload {
        FactPayload::VesselDepartureOccurred {
            vessel,
            base: String::from("B1"),
        }
    }

    #[cfg(feature = "test-support")]
    fn kernel_with_robot() -> Kernel {
        let mut kernel = Kernel::new("r1");
        kernel.assign_robot(VESSEL, ROBOT);
        kernel
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn the_world_engine_records_a_departure_without_executor() {
        let mut kernel = Kernel::new("r1");
        let fact = kernel.record_world_fact(100, departure(VESSEL)).unwrap();
        assert_eq!(fact.fact_type(), "vessel.departure.occurred");
        assert_eq!(fact.executor(), None);
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn a_world_fact_call_cannot_write_a_fact_of_another_emitter() {
        let mut kernel = Kernel::new("r1");
        let payload = FactPayload::LogbookEntryRecorded {
            logbook: VESSEL,
            author: ROBOT,
            message_id: String::from("decollage"),
            params: MessageParams::new(),
        };
        assert_eq!(
            kernel.record_world_fact(100, payload),
            Err(SubmitError::EmitterNotAllowed)
        );
        assert!(kernel.fact_log().is_empty());
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn the_robot_records_a_departure_with_its_identity_parameters_and_cause() {
        let mut kernel = kernel_with_robot();
        let departure_id = kernel
            .record_world_fact(100, departure(VESSEL))
            .unwrap()
            .id()
            .to_string();
        let entries: alloc::vec::Vec<&Fact> = kernel.logbook_entries(VESSEL).collect();
        assert_eq!(entries.len(), 1);
        let entry = entries[0];
        assert_eq!(entry.fact_type(), "logbook.entry.recorded");
        assert_eq!(entry.executor(), Some(ROBOT));
        assert_eq!(entry.causation(), Some(departure_id.as_str()));
        let FactPayload::LogbookEntryRecorded {
            logbook,
            author,
            message_id,
            params,
        } = entry.payload()
        else {
            panic!("not a logbook entry");
        };
        assert_eq!(*logbook, VESSEL);
        assert_eq!(*author, ROBOT);
        assert_eq!(message_id, "decollage");
        assert_eq!(params.get("base").map(String::as_str), Some("B1"));
        assert_eq!(params.get("tick").map(String::as_str), Some("100"));
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn a_vessel_without_robot_records_nothing() {
        let mut kernel = kernel_with_robot();
        kernel
            .record_world_fact(100, departure(OTHER_VESSEL))
            .unwrap();
        assert_eq!(kernel.logbook_entries(OTHER_VESSEL).count(), 0);
        assert_eq!(kernel.logbook_entries(VESSEL).count(), 0);
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn the_logbook_is_per_vessel() {
        let mut kernel = kernel_with_robot();
        kernel.assign_robot(OTHER_VESSEL, EntityId(11));
        kernel.record_world_fact(1, departure(VESSEL)).unwrap();
        kernel
            .record_world_fact(1, departure(OTHER_VESSEL))
            .unwrap();
        kernel.record_world_fact(2, departure(VESSEL)).unwrap();
        assert_eq!(kernel.logbook_entries(VESSEL).count(), 2);
        assert_eq!(kernel.logbook_entries(OTHER_VESSEL).count(), 1);
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn a_tick_going_backwards_surfaces_the_log_error() {
        let mut kernel = kernel_with_robot();
        kernel.record_world_fact(5, departure(VESSEL)).unwrap();
        let result = kernel.record_world_fact(4, departure(VESSEL));
        assert_eq!(
            result,
            Err(SubmitError::Log(FactLogError::TickWentBackwards {
                last: 5,
                given: 4
            }))
        );
        assert_eq!(kernel.fact_log().len(), 2);
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn same_facts_give_the_same_log() {
        let run = || {
            let mut kernel = kernel_with_robot();
            kernel.record_world_fact(1, departure(VESSEL)).unwrap();
            kernel.record_world_fact(1, departure(VESSEL)).unwrap();
            kernel
        };
        assert_eq!(run().fact_log(), run().fact_log());
    }
}
