//! Intent validator: the only path by which an actor acts. An intention is
//! not a fact; its result is a fact (accepted) or a rejection with a reason
//! (`docs/decisions/2026-11-20-format-des-faits.md`). First path:
//! `logbook.entry.add` v1 (`specs/noyau/intention-ajout-entree.md`).

use alloc::string::String;

use crate::creation::{self, EntityKind};
use crate::fact::{Claim, ClaimValue, EntityId};
use crate::fact_log::{FactLog, FactLogError};
use crate::registry::{CLAIM_PARAMS, ENTRY_CATEGORIES, ParamKind};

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
}

/// Why an intention produced no fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntentRejection {
    CharacterSessionMismatch,
    UnknownLogbook,
    AuthorNotRightsHolder,
    OriginalUnreachable,
    UnknownCategory,
    ClaimNotClaimable,
    ClaimMalformed,
    /// The fact log refused the write (for example a tick going backwards).
    Log(FactLogError),
}

impl IntentRejection {
    /// Reason identifier (`domain.cause`), never a text (A12).
    pub fn reason(&self) -> &'static str {
        match self {
            IntentRejection::CharacterSessionMismatch => "intent.character_session_mismatch",
            IntentRejection::UnknownLogbook => "logbook.unknown_logbook",
            IntentRejection::AuthorNotRightsHolder => "logbook.author_not_rights_holder",
            IntentRejection::OriginalUnreachable => "logbook.original_unreachable",
            IntentRejection::UnknownCategory => "logbook.unknown_category",
            IntentRejection::ClaimNotClaimable => "logbook.claim_not_claimable",
            IntentRejection::ClaimMalformed => "logbook.claim_malformed",
            IntentRejection::Log(_) => "log.write_refused",
        }
    }
}

/// Validates `logbook.entry.add`, in the decided order. The truth of the
/// claim is never checked (last step of the order).
pub(crate) fn validate(
    log: &FactLog,
    intent: &Intent,
    logbook: EntityId,
    category: &str,
    claim: &Claim,
) -> Result<(), IntentRejection> {
    // 1. The character is the one bound to the session.
    if intent.character != intent.session_character {
        return Err(IntentRejection::CharacterSessionMismatch);
    }
    // 2. The logbook exists.
    if creation::known(log).get(&logbook) != Some(&EntityKind::Logbook) {
        return Err(IntentRejection::UnknownLogbook);
    }
    // 3. Rights before place: the refusal reveals nothing of the location.
    if creation::rights_holder_of(log, logbook) != Some(intent.character) {
        return Err(IntentRejection::AuthorNotRightsHolder);
    }
    // 4. The author is where the original is (interface of its vessel).
    let here = creation::location_of(log, intent.character);
    if here.is_none() || here != creation::original_place(log, logbook) {
        return Err(IntentRejection::OriginalUnreachable);
    }
    // 5. Known category, claimable type.
    let category = ENTRY_CATEGORIES
        .iter()
        .find(|c| c.id == category)
        .ok_or(IntentRejection::UnknownCategory)?;
    if !category.claimable.contains(&claim.claim_type.as_str()) {
        return Err(IntentRejection::ClaimNotClaimable);
    }
    // 6. Parameters conform to the type claimed: exactly the names listed,
    // each value of the nature the schema states.
    let expected = CLAIM_PARAMS
        .iter()
        .find(|(claimed, _)| *claimed == claim.claim_type)
        .map(|(_, params)| *params)
        .ok_or(IntentRejection::ClaimMalformed)?;
    if claim.params.len() != expected.len() {
        return Err(IntentRejection::ClaimMalformed);
    }
    let known = creation::known(log);
    for (name, kind) in expected {
        let well_typed = match (claim.params.get(*name), kind) {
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
    // 7. Nothing else: the claim may be false.
    Ok(())
}
