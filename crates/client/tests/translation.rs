//! Every refusal reason the client can receive has a French translation (A12): a reason
//! without translation is a test error, never a raw identifier on screen.

use client::catalog::Catalog;
use kernel::{IntentRejection, QueryRefusal};

fn untranslated(ids: impl IntoIterator<Item = &'static str>) -> Vec<&'static str> {
    let catalog = Catalog::french();
    ids.into_iter()
        .filter(|id| catalog.get(id).is_none())
        .collect()
}

#[test]
fn every_protocol_reason_is_translated() {
    assert_eq!(
        untranslated(protocol::message::reason::ALL),
        Vec::<&str>::new()
    );
}

#[test]
fn every_query_refusal_is_translated() {
    let all = [
        QueryRefusal::ReaderNotRightsHolder,
        QueryRefusal::OriginalUnreachable,
        QueryRefusal::UnknownCharacter,
        QueryRefusal::PlaceUnnamed,
        QueryRefusal::EntityUnnamed,
    ];
    assert_eq!(
        untranslated(all.iter().map(|r| r.reason())),
        Vec::<&str>::new()
    );
}

#[test]
fn every_intent_rejection_is_translated() {
    let all = [
        IntentRejection::CharacterSessionMismatch,
        IntentRejection::AuthorNotRightsHolder,
        IntentRejection::OriginalUnreachable,
        IntentRejection::UnknownCategory,
        IntentRejection::ClaimNotClaimable,
        IntentRejection::ClaimMalformed,
    ];
    let mut ids: Vec<&'static str> = all.iter().map(|r| r.reason()).collect();
    ids.push("log.write_refused");
    assert_eq!(untranslated(ids), Vec::<&str>::new());
}

#[test]
fn the_view_templates_are_translated() {
    assert_eq!(
        untranslated([
            "view.position",
            "view.logbook.empty",
            "view.logbook.entry",
            "view.logbook.author.character",
            "view.logbook.author.robot",
            "intent.accepted",
            "intent.rejected",
            "refusal",
        ]),
        Vec::<&str>::new()
    );
}
