//! Intent validator: the only path by which an actor acts. An intention is
//! not a fact; its result is a fact (accepted) or a rejection with a reason
//! (`docs/decisions/2026-11-20-format-des-faits.md`). First path:
//! `logbook.entry.add` v1 (`specs/noyau/intention-ajout-entree.md`).

use alloc::string::String;

use crate::catalog::Catalog;
use crate::creation::Entities;
use crate::fact::{Claim, ClaimValue, EntityId};
use crate::fact_log::FactLogError;
use crate::presence::MoveRefusal;
use crate::registry::ParamKind;

/// An authenticated intention. Authentication (session and proof) is done by
/// the server, outside the kernel: the kernel receives the character bound
/// to the session and checks only that it matches `character`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intent {
    /// Unique identifier of the intention (`intent_id` of the envelope).
    pub intent_id: String,
    /// Character on whose behalf the intention is made.
    pub character: EntityId,
    /// Character bound to the authenticated session, given by the server.
    pub session_character: EntityId,
    pub body: IntentBody,
}

/// What the intention asks, by type (`type` and `payload` of the envelope).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntentBody {
    /// `logbook.entry.add` v1.
    LogbookEntryAdd {
        logbook: EntityId,
        category: String,
        claim: Claim,
    },
    /// `character.room.move` v1 (`specs/noyau/presence-a-bord.md`, section 3.3).
    RoomMove { room: String },
    /// `vessel.departure.order` v1 (`specs/noyau/ordre-de-depart.md`, section 3.1).
    DepartureOrder {
        /// Name of a station with a dock.
        destination: String,
        acceleration_mm_s2: i64,
    },
}

/// Why a departure order was refused (`specs/noyau/ordre-de-depart.md`, section 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureRefusal {
    NotAtConsole,
    UnknownDestination,
    SamePlace,
    InFlight,
    BadAcceleration,
    /// The destination stands around another central body: the flight cannot be computed.
    OutOfReach,
    Refused,
}

impl DepartureRefusal {
    pub fn reason(self) -> &'static str {
        match self {
            DepartureRefusal::NotAtConsole => "departure.not_at_console",
            DepartureRefusal::UnknownDestination => "departure.unknown_destination",
            DepartureRefusal::SamePlace => "departure.same_place",
            DepartureRefusal::InFlight => "departure.in_flight",
            DepartureRefusal::BadAcceleration => "departure.bad_acceleration",
            DepartureRefusal::OutOfReach => "departure.out_of_reach",
            DepartureRefusal::Refused => "departure.refused",
        }
    }
}

/// Why an intention produced no fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntentRejection {
    CharacterSessionMismatch,
    AuthorNotRightsHolder,
    OriginalUnreachable,
    UnknownCategory,
    ClaimNotClaimable,
    ClaimMalformed,
    /// A move aboard was refused (`specs/noyau/presence-a-bord.md`, section 3.3).
    Move(MoveRefusal),
    /// A departure order was refused (`specs/noyau/ordre-de-depart.md`, section 3.2).
    Departure(DepartureRefusal),
    /// The fact log refused the write (for example a tick going backwards).
    Log(FactLogError),
}

impl IntentRejection {
    /// Reason identifier (`domain.cause`), never a text (A12).
    pub fn reason(&self) -> &'static str {
        match self {
            IntentRejection::CharacterSessionMismatch => "intent.character_session_mismatch",
            IntentRejection::AuthorNotRightsHolder => "logbook.author_not_rights_holder",
            IntentRejection::OriginalUnreachable => "logbook.original_unreachable",
            IntentRejection::UnknownCategory => "logbook.unknown_category",
            IntentRejection::ClaimNotClaimable => "logbook.claim_not_claimable",
            IntentRejection::ClaimMalformed => "logbook.claim_malformed",
            IntentRejection::Move(refusal) => refusal.reason(),
            IntentRejection::Departure(refusal) => refusal.reason(),
            IntentRejection::Log(_) => "log.write_refused",
        }
    }
}

/// Validates `logbook.entry.add`, in the decided order. The truth of the
/// claim is never checked (last step of the order).
pub(crate) fn validate(
    entities: &Entities,
    catalog: &Catalog,
    intent: &Intent,
    logbook: EntityId,
    category: &str,
    claim: &Claim,
) -> Result<(), IntentRejection> {
    // 1. The character is the one bound to the session.
    if intent.character != intent.session_character {
        return Err(IntentRejection::CharacterSessionMismatch);
    }
    // 2. Rights before place: the refusal reveals nothing of the location, and a nonexistent
    // logbook has no rights holder, so it gets the very same refusal (no existence oracle).
    if entities.rights_holder_of(logbook) != Some(intent.character) {
        return Err(IntentRejection::AuthorNotRightsHolder);
    }
    // 3. The author is where the original is (interface of its vessel).
    let here = entities.location_of(intent.character);
    if here.is_none() || here != entities.original_place(logbook) {
        return Err(IntentRejection::OriginalUnreachable);
    }
    // 4. Known category, claimable type.
    if !catalog.has_category(category) {
        return Err(IntentRejection::UnknownCategory);
    }
    let claimable = catalog
        .claimable(category, &claim.claim_type)
        .ok_or(IntentRejection::ClaimNotClaimable)?;
    // 5. Parameters conform to the type claimed: exactly the names listed,
    // each value of the nature the catalogue states.
    let expected = &claimable.params;
    if claim.params.len() != expected.len() {
        return Err(IntentRejection::ClaimMalformed);
    }
    let known = entities.known();
    for param in expected {
        let well_typed = match (claim.params.get(param.name.as_str()), &param.kind) {
            (Some(ClaimValue::Entity(id)), ParamKind::Entity(entity_kind)) => {
                known.get(id) == Some(entity_kind)
            }
            (Some(ClaimValue::Text(text)), ParamKind::Text) => !text.is_empty(),
            _ => false,
        };
        if !well_typed {
            return Err(IntentRejection::ClaimMalformed);
        }
    }
    // 6. Nothing else: the claim may be false.
    Ok(())
}
