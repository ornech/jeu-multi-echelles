//! Queries: pure reads of the fact log that write no fact and return views, never raw facts
//! (`specs/noyau/squelette-protocole.md`; A15). They take `&Kernel`, so they cannot write.

use alloc::string::String;
use alloc::vec::Vec;

use crate::creation::{self, EntityKind};
use crate::entry;
use crate::fact::{Claim, EntityId, EntryContent, FactPayload, MessageParams};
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
}

impl QueryRefusal {
    pub fn reason(&self) -> &'static str {
        match self {
            QueryRefusal::ReaderNotRightsHolder => "logbook.reader_not_rights_holder",
            QueryRefusal::OriginalUnreachable => "logbook.original_unreachable",
            QueryRefusal::UnknownCharacter => "character.unknown",
            QueryRefusal::PlaceUnnamed => "place.unnamed",
        }
    }
}

/// Author of an entry as the reader sees it: a character, or "a robot" without identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthorView {
    Character(EntityId),
    Robot,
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
    Claim(Claim),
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
fn logbook_held_by(log: &FactLog, reader: EntityId) -> Option<EntityId> {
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
    let entries = entry::entries_of(log, logbook)
        .enumerate()
        .filter_map(|(index, fact)| match fact.payload() {
            FactPayload::LogbookEntryRecorded {
                category,
                author,
                content,
                ..
            } => Some(EntryView {
                index: index as u64,
                category: category.clone(),
                tick: fact.tick(),
                author: match content {
                    EntryContent::Character { .. } => AuthorView::Character(*author),
                    EntryContent::Robot { .. } => AuthorView::Robot,
                },
                content: match content {
                    EntryContent::Character { claim } => ContentView::Claim(claim.clone()),
                    EntryContent::Robot { message_id, params } => ContentView::Message {
                        message_id: message_id.clone(),
                        params: params.clone(),
                    },
                },
            }),
            _ => None,
        })
        .collect();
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
