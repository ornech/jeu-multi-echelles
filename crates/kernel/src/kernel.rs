//! Entry point of the kernel: records facts of the world; a robot reacts to
//! them by its protocol (`docs/decisions/2026-11-22-consignation-reactive-du-robot.md`).

use alloc::string::{String, ToString};

use crate::creation::{self, CreationError};
use crate::entry::{self, EntryError};
use crate::fact::{EntityId, EntryContent, Fact, FactPayload, MessageParams};
use crate::fact_log::{FactLog, FactLogError};
use crate::intent::{self, Intent, IntentBody, IntentRejection};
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
    /// A logbook entry was refused by the validator (MCD-19).
    Entry(EntryError),
}

/// Fact log of one region, and the robots that react to its facts.
#[derive(Clone, Debug)]
pub struct Kernel {
    log: FactLog,
    protocol: &'static [ProtocolRule],
}

impl Kernel {
    pub fn new(region: &str) -> Self {
        Kernel {
            log: FactLog::new(region),
            protocol: DEFAULT_PROTOCOL,
        }
    }

    pub fn fact_log(&self) -> &FactLog {
        &self.log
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

    /// Logbook whose original is placed in `vessel`, deduced from the
    /// creation facts.
    pub fn logbook_of_vessel(&self, vessel: EntityId) -> Option<EntityId> {
        creation::logbook_of_vessel(&self.log, vessel)
    }

    /// Records an entry written by a character or a robot. Test support only:
    /// the intention validator does not exist yet, so no production path.
    /// The entry enters the log only if it respects MCD-19; the log offers no
    /// way to modify or delete it afterwards (MCD-20).
    #[cfg(feature = "test-support")]
    pub fn record_entry(&mut self, tick: u64, payload: FactPayload) -> Result<&Fact, SubmitError> {
        entry::validate(&self.log, &payload).map_err(SubmitError::Entry)?;
        let author = match &payload {
            FactPayload::LogbookEntryRecorded { author, .. } => Some(*author),
            _ => None,
        };
        self.log
            .append(tick, author, payload)
            .map_err(SubmitError::Log)
    }

    /// Submits an authenticated intention at `tick`. Accepted, it produces a
    /// fact emitted by the intent validator, whose author is the character
    /// and whose `produced_by` is the intention; refused, it produces no
    /// fact and returns the reason.
    pub fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<&Fact, IntentRejection> {
        let IntentBody::LogbookEntryAdd {
            logbook,
            category,
            claim,
        } = &intent.body;
        intent::validate(&self.log, intent, *logbook, category, claim)?;
        let payload = FactPayload::LogbookEntryRecorded {
            logbook: *logbook,
            category: category.clone(),
            author: intent.character,
            content: EntryContent::Character {
                claim: claim.clone(),
            },
        };
        debug_assert!(payload.is_emitted_by_intent_validator());
        self.log
            .append_produced_by(
                tick,
                Some(intent.character),
                intent.intent_id.clone(),
                payload,
            )
            .map_err(IntentRejection::Log)
    }

    /// Robot serving the logbook whose original is in `vessel`, deduced from
    /// the creation facts.
    pub fn serving_robot(&self, vessel: EntityId) -> Option<EntityId> {
        creation::serving_robot(&self.log, vessel)
    }

    /// Rights holder to whom `robot` is loyal, deduced (MCD-21).
    pub fn loyal_to(&self, robot: EntityId) -> Option<EntityId> {
        creation::loyal_to(&self.log, robot)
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
        // Every world fact goes through the protocol of the robot, creation
        // facts included: `react` decides, by its exhaustive match.
        let id = if payload.is_creation() {
            self.record_creation(tick, payload)
                .map_err(SubmitError::Creation)?
                .id()
                .to_string()
        } else {
            if !payload.is_emitted_by_world_engine() {
                return Err(SubmitError::EmitterNotAllowed);
            }
            self.log
                .append(tick, None, payload)
                .map_err(SubmitError::Log)?
                .id()
                .to_string()
        };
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
        let (Some(rule), Some(robot), Some(logbook)) = (
            self.protocol.iter().find(|r| r.fact_type == fact_type),
            creation::serving_robot(&self.log, vessel),
            creation::logbook_of_vessel(&self.log, vessel),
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
        let payload = FactPayload::LogbookEntryRecorded {
            logbook,
            category: String::from(rule.category),
            author: robot,
            content: EntryContent::Robot {
                message_id: String::from(rule.message_id),
                params,
            },
        };
        entry::validate(&self.log, &payload).map_err(SubmitError::Entry)?;
        self.log
            .append_caused_by(tick, Some(robot), Some(String::from(fact_id)), payload)
            .map_err(SubmitError::Log)?;
        Ok(())
    }

    /// Entries of `logbook`, in recording order. A query: it writes no fact.
    /// The logbook is a view of the fact log.
    pub fn logbook_entries(&self, logbook: EntityId) -> impl Iterator<Item = &Fact> {
        entry::entries_of(&self.log, logbook)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATION: EntityId = EntityId(1);
    const VESSEL: EntityId = EntityId(3);
    const LOGBOOK: EntityId = EntityId(5);
    const OTHER_LOGBOOK: EntityId = EntityId(15);
    const OTHER_VESSEL: EntityId = EntityId(13);
    const ROBOT: EntityId = EntityId(6);
    const OTHER_ROBOT: EntityId = EntityId(16);

    fn departure(vessel: EntityId) -> FactPayload {
        FactPayload::VesselDepartureOccurred {
            vessel,
            base: String::from("B1"),
        }
    }

    /// Creation facts of one vessel: character `character`, vessel `vessel`
    /// (its place `vessel + 1`, systems from `vessel * 100`), logbook
    /// `logbook` placed in it; the robot `robot` serves `served` if given.
    #[cfg(feature = "test-support")]
    fn add_vessel(
        kernel: &mut Kernel,
        character: u64,
        vessel: EntityId,
        logbook: u64,
        robot: Option<(EntityId, EntityId)>,
    ) {
        use crate::fact::{ComponentSpec, Owner, SystemSpec};
        use crate::registry::VESSEL_RECIPES;
        let reason = || String::from("reference_world");
        let mut next = vessel.0 * 100;
        let systems = VESSEL_RECIPES[0]
            .systems
            .iter()
            .map(|s| {
                next += 1;
                let system = EntityId(next);
                let components = s
                    .components
                    .iter()
                    .map(|c| {
                        next += 1;
                        ComponentSpec {
                            component: EntityId(next),
                            state: String::from(c.initial_state),
                        }
                    })
                    .collect();
                SystemSpec {
                    system,
                    category: s.category,
                    components,
                }
            })
            .collect();
        let facts = [
            FactPayload::CharacterCreationCompleted {
                character: EntityId(character),
                place: STATION,
                reason: reason(),
            },
            FactPayload::VesselRegistrationCompleted {
                vessel,
                owner: Owner::Character(EntityId(character)),
                vessel_type: String::from(VESSEL_RECIPES[0].vessel_type),
                place: EntityId(vessel.0 + 1),
                moored_at: STATION,
                permanent_identity: alloc::format!("PI-{}", vessel.0),
                name: String::from("Aube"),
                flag: String::from("reference_flag"),
                systems,
                reason: reason(),
            },
            FactPayload::LogbookCreationCompleted {
                logbook: EntityId(logbook),
                rights_holder: EntityId(character),
                original_vessel: vessel,
                reason: reason(),
            },
        ];
        for fact in facts {
            kernel.record_world_fact(1, fact).unwrap();
        }
        if let Some((robot, served)) = robot {
            kernel
                .record_world_fact(
                    1,
                    FactPayload::RobotCreationCompleted {
                        robot,
                        logbook: served,
                        place: EntityId(vessel.0 + 1),
                        interface_port: EntityId(robot.0 + 1000),
                        interface_type: String::from("vessel"),
                        reason: reason(),
                    },
                )
                .unwrap();
        }
    }

    /// Station, then vessel `VESSEL` (logbook 5) served by `ROBOT`.
    #[cfg(feature = "test-support")]
    fn kernel_with_robot() -> Kernel {
        let mut kernel = Kernel::new("r1");
        kernel
            .record_world_fact(
                1,
                FactPayload::PlaceCreationCompleted {
                    place: STATION,
                    enclosing_place: None,
                    reason: String::from("reference_world"),
                },
            )
            .unwrap();
        add_vessel(&mut kernel, 2, VESSEL, 5, Some((ROBOT, EntityId(5))));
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
            logbook: EntityId(5),
            category: String::from("navigation"),
            author: ROBOT,
            content: EntryContent::Robot {
                message_id: String::from("decollage"),
                params: MessageParams::new(),
            },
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
        let entries: alloc::vec::Vec<&Fact> = kernel.logbook_entries(LOGBOOK).collect();
        assert_eq!(entries.len(), 1);
        let entry = entries[0];
        assert_eq!(entry.fact_type(), "logbook.entry.recorded");
        assert_eq!(entry.executor(), Some(ROBOT));
        assert_eq!(entry.causation(), Some(departure_id.as_str()));
        let FactPayload::LogbookEntryRecorded {
            logbook,
            category,
            author,
            content,
        } = entry.payload()
        else {
            panic!("not a logbook entry");
        };
        assert_eq!(*logbook, LOGBOOK);
        assert_eq!(category, "navigation");
        assert_eq!(*author, ROBOT);
        let EntryContent::Robot { message_id, params } = content else {
            panic!("a robot writes the robot form");
        };
        assert_eq!(message_id, "decollage");
        assert_eq!(params.get("base").map(String::as_str), Some("B1"));
        assert_eq!(params.get("tick").map(String::as_str), Some("100"));
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn a_vessel_whose_logbook_has_no_robot_records_nothing() {
        let mut kernel = kernel_with_robot();
        add_vessel(&mut kernel, 12, OTHER_VESSEL, 15, None);
        kernel
            .record_world_fact(100, departure(OTHER_VESSEL))
            .unwrap();
        assert_eq!(kernel.logbook_entries(OTHER_LOGBOOK).count(), 0);
        assert_eq!(kernel.logbook_entries(LOGBOOK).count(), 0);
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn a_robot_serving_another_logbook_does_not_record() {
        let mut kernel = kernel_with_robot();
        // OTHER_VESSEL holds logbook 15; its robot serves logbook 5 (not 15).
        add_vessel(
            &mut kernel,
            12,
            OTHER_VESSEL,
            15,
            Some((OTHER_ROBOT, EntityId(5))),
        );
        kernel
            .record_world_fact(100, departure(OTHER_VESSEL))
            .unwrap();
        assert_eq!(kernel.logbook_entries(OTHER_LOGBOOK).count(), 0);
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn the_logbook_is_per_vessel() {
        let mut kernel = kernel_with_robot();
        add_vessel(
            &mut kernel,
            12,
            OTHER_VESSEL,
            15,
            Some((OTHER_ROBOT, EntityId(15))),
        );
        kernel.record_world_fact(1, departure(VESSEL)).unwrap();
        kernel
            .record_world_fact(1, departure(OTHER_VESSEL))
            .unwrap();
        kernel.record_world_fact(2, departure(VESSEL)).unwrap();
        assert_eq!(kernel.logbook_entries(LOGBOOK).count(), 2);
        assert_eq!(kernel.logbook_entries(OTHER_LOGBOOK).count(), 1);
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn a_tick_going_backwards_surfaces_the_log_error() {
        let mut kernel = kernel_with_robot();
        kernel.record_world_fact(5, departure(VESSEL)).unwrap();
        let before = kernel.fact_log().len();
        let result = kernel.record_world_fact(4, departure(VESSEL));
        assert_eq!(
            result,
            Err(SubmitError::Log(FactLogError::TickWentBackwards {
                last: 5,
                given: 4
            }))
        );
        assert_eq!(kernel.fact_log().len(), before);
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
