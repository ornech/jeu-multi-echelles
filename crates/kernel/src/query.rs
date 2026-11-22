//! Queries: pure reads of the fact log that write no fact and return views, never raw facts
//! (`specs/noyau/squelette-protocole.md`; A15). They take `&Kernel`, so they cannot write.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::creation::{self, EntityKind};
use crate::entry;
use crate::fact::{ClaimValue, EntityId, EntryContent, FactPayload, MessageParams};
use crate::fact_log::FactLog;

/// Why a query returned no view. An identifier (`domain.cause`), never a text (A12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryRefusal {
    /// The reader does not hold the rights of the logbook, or the logbook does not exist
    /// (the same refusal for both: no existence oracle).
    ReaderNotRightsHolder,
    /// The reader holds the rights but is not where the original is.
    OriginalUnreachable,
    /// The character does not exist.
    UnknownCharacter,
    /// The place has no name (neither its own nor a vessel's): the data loader forbids it, so
    /// this only answers a log written by other means.
    PlaceUnnamed,
    /// An entity cited by an entry has no name: the data loader forbids it, so this only
    /// answers a log written by other means.
    EntityUnnamed,
}

impl QueryRefusal {
    pub fn reason(&self) -> &'static str {
        match self {
            QueryRefusal::ReaderNotRightsHolder => "logbook.reader_not_rights_holder",
            QueryRefusal::OriginalUnreachable => "logbook.original_unreachable",
            QueryRefusal::UnknownCharacter => "character.unknown",
            QueryRefusal::PlaceUnnamed => "place.unnamed",
            QueryRefusal::EntityUnnamed => "entity.unnamed",
        }
    }
}

/// An entity as the reader sees it: its identifier and its proper noun (world data, not
/// translated: A12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedEntity {
    pub id: EntityId,
    pub name: String,
}

/// Author of an entry as the reader sees it: a named character, or "a robot" without identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthorView {
    Character(NamedEntity),
    Robot,
}

/// A parameter of a claim in a view: an entity with its name, or a text left as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamView {
    Entity(NamedEntity),
    Text(String),
}

/// A claim as the reader sees it: its type and its parameters by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimView {
    pub claim_type: String,
    pub params: BTreeMap<String, ParamView>,
}

/// Answer to "where am I": the place identifier and its proper noun, nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PositionView {
    pub place: EntityId,
    /// Proper noun of the place (world data, not translated); every place has one.
    pub name: String,
}

/// Content of an entry as the reader sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentView {
    Claim(ClaimView),
    Message {
        message_id: String,
        params: MessageParams,
    },
}

/// One entry: its rank in the logbook (from 0), not a fact identifier; no cause, no producer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryView {
    pub index: u64,
    pub category: String,
    pub tick: u64,
    pub author: AuthorView,
    pub content: ContentView,
}

/// The entries of a logbook, in recording order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogbookView {
    pub entries: Vec<EntryView>,
}

/// Logbook of which `reader` holds the rights, if any (first one created).
pub(crate) fn logbook_held_by(log: &FactLog, reader: EntityId) -> Option<EntityId> {
    log.iter().find_map(|fact| match fact.payload() {
        FactPayload::LogbookCreationCompleted {
            logbook,
            rights_holder,
            ..
        } if *rights_holder == reader => Some(*logbook),
        _ => None,
    })
}

/// Reads a logbook: rights first, then place. Without `logbook`, the one `reader` holds.
/// Without rights holder status, the refusal is the same whether the logbook exists or not.
pub(crate) fn read_logbook(
    log: &FactLog,
    reader: EntityId,
    logbook: Option<EntityId>,
) -> Result<LogbookView, QueryRefusal> {
    let Some(logbook) = logbook.or_else(|| logbook_held_by(log, reader)) else {
        return Err(QueryRefusal::ReaderNotRightsHolder);
    };
    if creation::rights_holder_of(log, logbook) != Some(reader) {
        return Err(QueryRefusal::ReaderNotRightsHolder);
    }
    let here = creation::location_of(log, reader);
    if here.is_none() || here != creation::original_place(log, logbook) {
        return Err(QueryRefusal::OriginalUnreachable);
    }
    let named = |id: EntityId| {
        creation::name_of(log, id)
            .map(|name| NamedEntity { id, name })
            .ok_or(QueryRefusal::EntityUnnamed)
    };
    let mut entries = Vec::new();
    for (index, fact) in entry::entries_of(log, logbook).enumerate() {
        let FactPayload::LogbookEntryRecorded {
            category,
            author,
            content,
            ..
        } = fact.payload()
        else {
            continue;
        };
        let (author, content) = match content {
            EntryContent::Character { claim } => {
                let mut params = BTreeMap::new();
                for (key, value) in &claim.params {
                    let view = match value {
                        ClaimValue::Entity(id) => ParamView::Entity(named(*id)?),
                        ClaimValue::Text(t) => ParamView::Text(t.clone()),
                    };
                    params.insert(key.clone(), view);
                }
                (
                    AuthorView::Character(named(*author)?),
                    ContentView::Claim(ClaimView {
                        claim_type: claim.claim_type.clone(),
                        params,
                    }),
                )
            }
            EntryContent::Robot { message_id, params } => (
                AuthorView::Robot,
                ContentView::Message {
                    message_id: message_id.clone(),
                    params: params.clone(),
                },
            ),
        };
        entries.push(EntryView {
            index: index as u64,
            category: category.clone(),
            tick: fact.tick(),
            author,
            content,
        });
    }
    Ok(LogbookView { entries })
}

/// Place of a character, from its creation fact (no movement fact exists yet).
pub(crate) fn where_am_i(log: &FactLog, character: EntityId) -> Result<PositionView, QueryRefusal> {
    if creation::known(log).get(&character) != Some(&EntityKind::Character) {
        return Err(QueryRefusal::UnknownCharacter);
    }
    let place = creation::location_of(log, character).ok_or(QueryRefusal::UnknownCharacter)?;
    let name = creation::place_name(log, place).ok_or(QueryRefusal::PlaceUnnamed)?;
    Ok(PositionView { place, name })
}
