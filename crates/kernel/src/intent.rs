//! Intentions: what an actor asks. An actor never writes a fact itself.

use alloc::string::String;

use crate::fact::{EntityId, MessageParams};

/// Content of a logbook entry as submitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryContent {
    /// Message identifier with parameters (internationalisation, A12).
    Message { id: String, params: MessageParams },
    /// Displayable text. Never accepted from a robot.
    FreeText(String),
}

/// Intentions handled so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Intent {
    /// A companion robot adds an entry to the logbook of a vessel.
    RecordRobotEntry {
        robot: EntityId,
        vessel: EntityId,
        content: EntryContent,
    },
}

/// Why an intention is rejected. Identifiers, not displayable text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectionReason {
    /// `logbook.free_text_entry`: a robot entry must be a message identifier.
    LogbookFreeTextEntry,
}

impl RejectionReason {
    /// Code of the glossary (`domain.cause`).
    pub fn as_code(self) -> &'static str {
        match self {
            RejectionReason::LogbookFreeTextEntry => "logbook.free_text_entry",
        }
    }
}
