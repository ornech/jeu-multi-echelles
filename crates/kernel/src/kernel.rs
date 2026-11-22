//! Entry point of the kernel: validates intentions, writes facts.

use crate::fact::{EntityId, Fact, FactPayload};
use crate::fact_log::{FactLog, FactLogError};
use crate::intent::{EntryContent, Intent, RejectionReason};

/// Why `Kernel::submit` produced no fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitError {
    /// The intention is invalid: no fact is written.
    Rejected(RejectionReason),
    /// This fact type is not emitted by the world engine (`x-emitters`).
    EmitterNotAllowed,
    /// The fact log refused the write (for example a tick going backwards).
    Log(FactLogError),
}

/// Intent validator and fact log of one region.
#[derive(Clone, Debug)]
pub struct Kernel {
    log: FactLog,
}

impl Kernel {
    pub fn new(region: &str) -> Self {
        Kernel {
            log: FactLog::new(region),
        }
    }

    pub fn fact_log(&self) -> &FactLog {
        &self.log
    }

    /// Validates `intent` at `tick` (provided by the caller: no clock here).
    /// On success returns the fact written; on rejection writes nothing.
    pub fn submit(&mut self, tick: u64, intent: Intent) -> Result<&Fact, SubmitError> {
        match intent {
            Intent::RecordRobotEntry {
                robot,
                vessel,
                content,
            } => match content {
                EntryContent::FreeText(_) => {
                    Err(SubmitError::Rejected(RejectionReason::LogbookFreeTextEntry))
                }
                EntryContent::Message { id, params } => self
                    .log
                    .append(
                        tick,
                        Some(robot),
                        FactPayload::LogbookEntryRecorded {
                            logbook: vessel,
                            author: robot,
                            message_id: id,
                            params,
                        },
                    )
                    .map_err(SubmitError::Log),
            },
        }
    }

    /// Records a fact of the world at `tick`, as the world engine does (no
    /// actor, no intention). Refused for a type whose `x-emitters` does not
    /// list the world engine. Test support only: not part of the production API.
    #[cfg(feature = "test-support")]
    pub fn record_world_fact(
        &mut self,
        tick: u64,
        payload: FactPayload,
    ) -> Result<&Fact, SubmitError> {
        if !payload.is_emitted_by_world_engine() {
            return Err(SubmitError::EmitterNotAllowed);
        }
        self.log
            .append(tick, None, payload)
            .map_err(SubmitError::Log)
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
    use crate::fact::MessageParams;
    use alloc::string::String;

    const VESSEL: EntityId = EntityId(1);
    const OTHER_VESSEL: EntityId = EntityId(2);
    const ROBOT: EntityId = EntityId(10);

    fn message(id: &str) -> EntryContent {
        let mut params = MessageParams::new();
        params.insert(String::from("base"), String::from("B1"));
        EntryContent::Message {
            id: String::from(id),
            params,
        }
    }

    fn robot_entry(vessel: EntityId, content: EntryContent) -> Intent {
        Intent::RecordRobotEntry {
            robot: ROBOT,
            vessel,
            content,
        }
    }

    #[test]
    fn robot_message_is_recorded_with_the_robot_identity_as_author_and_parameters() {
        let mut kernel = Kernel::new("r1");
        let fact = kernel
            .submit(100, robot_entry(VESSEL, message("takeoff")))
            .unwrap();
        assert_eq!(fact.fact_type(), "logbook.entry.recorded");
        assert_eq!(fact.executor(), Some(ROBOT));
        let FactPayload::LogbookEntryRecorded {
            logbook,
            author,
            message_id,
            params,
        } = fact.payload()
        else {
            panic!("not a logbook entry");
        };
        assert_eq!(*logbook, VESSEL);
        assert_eq!(*author, ROBOT);
        assert_eq!(message_id, "takeoff");
        assert_eq!(params.get("base").map(String::as_str), Some("B1"));
    }

    #[cfg(feature = "test-support")]
    #[test]
    fn the_world_engine_records_a_departure_without_executor() {
        let mut kernel = Kernel::new("r1");
        let payload = FactPayload::VesselDepartureOccurred {
            vessel: VESSEL,
            base: String::from("B1"),
        };
        let fact = kernel.record_world_fact(100, payload).unwrap();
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
            message_id: String::from("takeoff"),
            params: MessageParams::new(),
        };
        assert_eq!(
            kernel.record_world_fact(100, payload),
            Err(SubmitError::EmitterNotAllowed)
        );
        assert!(kernel.fact_log().is_empty());
    }

    #[test]
    fn robot_free_text_is_rejected_and_nothing_is_written() {
        let mut kernel = Kernel::new("r1");
        let result = kernel.submit(
            100,
            robot_entry(VESSEL, EntryContent::FreeText("text".into())),
        );
        assert_eq!(
            result,
            Err(SubmitError::Rejected(RejectionReason::LogbookFreeTextEntry))
        );
        assert!(kernel.fact_log().is_empty());
        assert_eq!(kernel.logbook_entries(VESSEL).count(), 0);
    }

    #[test]
    fn rejection_code_matches_the_glossary() {
        assert_eq!(
            RejectionReason::LogbookFreeTextEntry.as_code(),
            "logbook.free_text_entry"
        );
    }

    #[test]
    fn logbook_is_per_vessel() {
        let mut kernel = Kernel::new("r1");
        kernel.submit(1, robot_entry(VESSEL, message("a"))).unwrap();
        kernel
            .submit(1, robot_entry(OTHER_VESSEL, message("b")))
            .unwrap();
        kernel.submit(2, robot_entry(VESSEL, message("c"))).unwrap();
        assert_eq!(kernel.logbook_entries(VESSEL).count(), 2);
        assert_eq!(kernel.logbook_entries(OTHER_VESSEL).count(), 1);
    }

    #[test]
    fn a_tick_going_backwards_surfaces_the_log_error() {
        let mut kernel = Kernel::new("r1");
        kernel.submit(5, robot_entry(VESSEL, message("a"))).unwrap();
        let result = kernel.submit(4, robot_entry(VESSEL, message("b")));
        assert_eq!(
            result,
            Err(SubmitError::Log(FactLogError::TickWentBackwards {
                last: 5,
                given: 4
            }))
        );
        assert_eq!(kernel.fact_log().len(), 1);
    }

    #[test]
    fn same_intentions_give_the_same_log() {
        let run = || {
            let mut kernel = Kernel::new("r1");
            kernel.submit(1, robot_entry(VESSEL, message("a"))).unwrap();
            kernel.submit(1, robot_entry(VESSEL, message("b"))).unwrap();
            kernel
        };
        assert_eq!(run().fact_log(), run().fact_log());
    }
}
