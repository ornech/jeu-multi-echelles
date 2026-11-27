//! Validator of logbook entries (MCD-19): who writes which form, in which
//! category, claiming which type. Reads the entities and the catalogue.

use crate::catalog::Catalog;
use crate::creation::{Entities, EntityKind};
use crate::fact::{EntryContent, FactPayload};
use crate::fact_log::FactLogError;

/// Why an entry was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryError {
    /// The payload is not a `logbook.entry.recorded`.
    NotAnEntry,
    /// The logbook designates no logbook.
    UnknownLogbook,
    /// The author designates no entity.
    UnknownAuthor,
    /// The author exists but is neither a character nor a robot (MCD-19).
    AuthorNotCharacterOrRobot,
    UnknownCategory,
    /// A robot must write the robot form, a character the character form. The
    /// exclusivity of the two forms is no longer checked here: the type
    /// `EntryContent` carries it.
    WrongForm,
    /// The type claimed is not in the list of the category.
    NotClaimable,
    Log(FactLogError),
}

/// Accepts the entry only if it respects MCD-19.
pub(crate) fn validate(
    entities: &Entities,
    catalog: &Catalog,
    payload: &FactPayload,
) -> Result<(), EntryError> {
    let FactPayload::LogbookEntryRecorded {
        logbook,
        category,
        author,
        content,
    } = payload
    else {
        return Err(EntryError::NotAnEntry);
    };
    let kinds = entities.known();
    if kinds.get(logbook) != Some(&EntityKind::Logbook) {
        return Err(EntryError::UnknownLogbook);
    }
    let author_kind = kinds.get(author).ok_or(EntryError::UnknownAuthor)?;
    if !catalog.has_category(category) {
        return Err(EntryError::UnknownCategory);
    }
    // Business rules only: the form must suit the kind of the author, and a
    // character may claim only the types listed for the category.
    match (author_kind, content) {
        (EntityKind::Robot, EntryContent::Robot { .. }) => Ok(()),
        (EntityKind::Character, EntryContent::Character { claim }) => {
            if catalog.claimable(category, &claim.claim_type).is_some() {
                Ok(())
            } else {
                Err(EntryError::NotClaimable)
            }
        }
        (EntityKind::Robot | EntityKind::Character, _) => Err(EntryError::WrongForm),
        _ => Err(EntryError::AuthorNotCharacterOrRobot),
    }
}
