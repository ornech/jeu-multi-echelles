//! Speech of the crew (`specs/noyau/paroles-de-l-equipage.md`): who says what to whom, as a key,
//! deduced from the presence, the routine and the facts, never written as a fact. No key text,
//! activity nor fact type is written here: the speech definition gives them.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::fact::{CrewOrderEnd, CrewOrderKind, EntityId, Fact, FactPayload, SpeechKey};

/// The speech definition (section 3.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Definition {
    keys: Vec<SpeechKey>,
    reportable_facts: Vec<String>,
    mute_activities: Vec<String>,
    no_greeting_activities: Vec<String>,
}

impl Definition {
    pub(crate) fn from_fact(fact: &Fact) -> Option<Definition> {
        let FactPayload::CrewSpeechDefined {
            keys,
            reportable_facts,
            mute_activities,
            no_greeting_activities,
            ..
        } = fact.payload()
        else {
            return None;
        };
        Some(Definition {
            keys: keys.clone(),
            reportable_facts: reportable_facts.clone(),
            mute_activities: mute_activities.clone(),
            no_greeting_activities: no_greeting_activities.clone(),
        })
    }

    /// The number of variants of `occasion`'s key; none when the data lacks it.
    pub(crate) fn variants(&self, occasion: Occasion) -> Option<u32> {
        let key = occasion.key();
        self.keys
            .iter()
            .find(|k| k.key == key)
            .map(|k| k.variants)
            .filter(|n| *n > 0)
    }

    pub(crate) fn is_mute(&self, activity: Option<&str>) -> bool {
        activity.is_some_and(|a| self.mute_activities.iter().any(|m| m == a))
    }

    pub(crate) fn skips_greeting(&self, activity: Option<&str>) -> bool {
        activity.is_some_and(|a| self.no_greeting_activities.iter().any(|m| m == a))
    }

    pub(crate) fn is_reportable(&self, fact_type: &str) -> bool {
        self.reportable_facts.iter().any(|t| t == fact_type)
    }
}

/// The occasions of speech (section 3.2); each names its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occasion {
    GreetCommander,
    GreetPeer,
    HandoverQuiet,
    HandoverEvents,
    OrderAck,
    OrderReport,
    OrderReleased,
    OrderRefused,
}

impl Occasion {
    pub fn key(self) -> &'static str {
        match self {
            Occasion::GreetCommander => "greet_commander",
            Occasion::GreetPeer => "greet_peer",
            Occasion::HandoverQuiet => "handover_quiet",
            Occasion::HandoverEvents => "handover_events",
            Occasion::OrderAck => "order_ack",
            Occasion::OrderReport => "order_report",
            Occasion::OrderReleased => "order_released",
            Occasion::OrderRefused => "order_refused",
        }
    }

    /// Whether the phrase names its listener by first name (section 3.2, address).
    pub fn names_listener(self) -> bool {
        matches!(
            self,
            Occasion::GreetPeer | Occasion::HandoverQuiet | Occasion::HandoverEvents
        )
    }
}

/// One utterance: its speaker, its listener, the room it is said in, its key and variant (from
/// 1), and its parameters other than the listener's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Utterance {
    pub from: EntityId,
    pub to: EntityId,
    pub room: String,
    pub occasion: Occasion,
    pub variant: u32,
    /// The number of reported facts (`handover_events`).
    pub count: Option<u64>,
    /// The order acknowledged or reported, and its room if any.
    pub order: Option<(CrewOrderKind, Option<String>)>,
}

/// What the server remembers of a vessel's encounters (section 3.4): neither a fact nor a state
/// of the world. A fresh memory hears nothing at its first tick: it only learns who is where.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpeechMemory {
    pub(crate) tick: Option<u64>,
    /// The room of each person standing in one, at the last tick.
    pub(crate) rooms: BTreeMap<EntityId, String>,
    /// Who greeted whom since the speaker's last sleep.
    pub(crate) greeted: BTreeSet<(EntityId, EntityId)>,
    /// The number of facts already heard of.
    pub(crate) seen: usize,
    /// The watchkeeper at the last tick and the tick it took the watch.
    pub(crate) watch: Option<(EntityId, u64)>,
    /// The utterances of the last tick.
    pub(crate) heard: Vec<Utterance>,
}

/// The vessel a fact touches: its `vessel` field, or the `vessel_id` field of a declared fact.
pub(crate) fn vessel_of(fact: &Fact) -> Option<EntityId> {
    match fact.payload() {
        FactPayload::VesselDepartureOccurred { vessel, .. } => Some(*vessel),
        FactPayload::Declared(declared) => declared
            .fields
            .get("vessel_id")
            .and_then(|id| u64::try_from(*id).ok())
            .map(EntityId),
        _ => None,
    }
}

/// The occasion a fact of the orders gives, with its speaker, its listener and its order
/// (section 3.2, 3): `ordered_by` finds who gave the order a fact ends.
pub(crate) fn order_occasion(
    fact: &Fact,
    vessel: EntityId,
    ordered_by: impl Fn(EntityId) -> Option<(EntityId, Option<String>)>,
) -> Option<(Occasion, EntityId, EntityId, CrewOrderKind, Option<String>)> {
    match fact.payload() {
        FactPayload::CrewOrderAccepted {
            vessel: v,
            member,
            ordered_by,
            kind,
            room,
            ..
        } if *v == vessel => Some((
            Occasion::OrderAck,
            *member,
            *ordered_by,
            *kind,
            room.clone(),
        )),
        FactPayload::CrewOrderEnded {
            vessel: v,
            member,
            kind,
            reason,
            ..
        } if *v == vessel => {
            let occasion = match reason {
                CrewOrderEnd::Done => Occasion::OrderReport,
                CrewOrderEnd::Released | CrewOrderEnd::Cancelled => Occasion::OrderReleased,
                CrewOrderEnd::Refused => Occasion::OrderRefused,
                _ => return None,
            };
            let (by, room) = ordered_by(*member)?;
            Some((occasion, *member, by, *kind, room))
        }
        _ => None,
    }
}

/// An utterance before its variant is drawn.
pub(crate) struct Line {
    pub(crate) from: EntityId,
    pub(crate) to: EntityId,
    pub(crate) room: String,
    pub(crate) occasion: Occasion,
    pub(crate) count: Option<u64>,
    pub(crate) order: Option<(CrewOrderKind, Option<String>)>,
}

impl Line {
    pub(crate) fn new(from: EntityId, to: EntityId, room: String, occasion: Occasion) -> Line {
        Line {
            from,
            to,
            room,
            occasion,
            count: None,
            order: None,
        }
    }
}
