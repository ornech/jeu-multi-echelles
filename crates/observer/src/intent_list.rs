//! The intention list (specification section 3.1): a tool input, not a world data format.

use std::collections::BTreeSet;

use kernel::{Claim, EntityId};
use serde::Deserialize;
use serde_json::Value;

/// The only intention type the list admits.
pub(crate) const INTENT_TYPE: &str = "logbook.entry.add";
const INTENT_TYPE_VERSION: u32 = 1;

/// One intention to submit, with the tick and the character the server would provide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedIntent {
    pub tick: u64,
    pub character: EntityId,
    pub intent_id: String,
    pub logbook: EntityId,
    pub category: String,
    pub claim: Claim,
}

/// Why a list is refused as a whole. `index` is the 1-based rank of the faulty element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListError {
    /// The file cannot be read or is not JSON.
    Unreadable,
    NotAnArray,
    /// A field is absent, unknown or of the wrong shape.
    Malformed {
        index: usize,
    },
    /// Intention type or version not admitted.
    UnknownType {
        index: usize,
    },
    /// The tick is lower than the previous one.
    DecreasingTick {
        index: usize,
    },
    /// The couple (`character`, `intent_id`) is already used.
    RepeatedId {
        index: usize,
    },
    /// The tick is after the end of the requested duration.
    AfterHorizon {
        index: usize,
    },
}

impl ListError {
    /// Identifier of the message, never a text (A12).
    pub fn id(self) -> &'static str {
        match self {
            ListError::Unreadable => "observer.error.intents_unreadable",
            ListError::NotAnArray => "observer.error.intents_not_array",
            ListError::Malformed { .. } => "observer.error.intent_malformed",
            ListError::UnknownType { .. } => "observer.error.intent_type",
            ListError::DecreasingTick { .. } => "observer.error.intent_tick",
            ListError::RepeatedId { .. } => "observer.error.intent_repeated",
            ListError::AfterHorizon { .. } => "observer.error.intent_after_end",
        }
    }

    pub fn index(self) -> Option<usize> {
        match self {
            ListError::Unreadable | ListError::NotAnArray => None,
            ListError::Malformed { index }
            | ListError::UnknownType { index }
            | ListError::DecreasingTick { index }
            | ListError::RepeatedId { index }
            | ListError::AfterHorizon { index } => Some(index),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    tick: u64,
    character: u64,
    intent_id: String,
    intent: Envelope,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    #[serde(rename = "type")]
    intent_type: String,
    type_version: u32,
    payload: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LogbookEntryAdd {
    logbook: u64,
    category: String,
    claim: Claim,
}

/// Reads a whole list: the first fault refuses it entirely.
pub fn parse(text: &str) -> Result<Vec<ListedIntent>, ListError> {
    let value: Value = serde_json::from_str(text).map_err(|_| ListError::Unreadable)?;
    let Value::Array(elements) = value else {
        return Err(ListError::NotAnArray);
    };
    let mut intentions: Vec<ListedIntent> = Vec::with_capacity(elements.len());
    let mut used = BTreeSet::new();
    for (position, element) in elements.into_iter().enumerate() {
        let index = position + 1;
        let malformed = |_| ListError::Malformed { index };
        let line: Line = serde_json::from_value(element).map_err(malformed)?;
        if line.intent.intent_type != INTENT_TYPE || line.intent.type_version != INTENT_TYPE_VERSION
        {
            return Err(ListError::UnknownType { index });
        }
        let payload: LogbookEntryAdd =
            serde_json::from_value(line.intent.payload).map_err(malformed)?;
        if intentions.last().is_some_and(|last| line.tick < last.tick) {
            return Err(ListError::DecreasingTick { index });
        }
        if !used.insert((line.character, line.intent_id.clone())) {
            return Err(ListError::RepeatedId { index });
        }
        intentions.push(ListedIntent {
            tick: line.tick,
            character: EntityId(line.character),
            intent_id: line.intent_id,
            logbook: EntityId(payload.logbook),
            category: payload.category,
            claim: payload.claim,
        });
    }
    Ok(intentions)
}
