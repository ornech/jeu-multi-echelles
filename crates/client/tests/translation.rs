//! Every refusal reason the client can receive has a French translation (A12): a reason
//! without translation is a test error, never a raw identifier on screen.

use kernel::{IntentRejection, QueryRefusal};
use po_catalog::Catalog;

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
        QueryRefusal::NotAboard,
        QueryRefusal::VesselIncomplete,
        QueryRefusal::NoAccount,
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
fn every_delivery_error_is_translated() {
    assert_eq!(
        untranslated(kernel::DeliveryError::ALL.iter().map(|error| error.code())),
        Vec::<&str>::new()
    );
}

#[test]
fn the_view_templates_are_translated() {
    assert_eq!(
        untranslated([
            "view.position",
            "view.vessel",
            "view.logbook.empty",
            "view.logbook.entry",
            "view.logbook.author.character",
            "view.logbook.author.robot",
            "view.delivery_contracts.empty",
            "view.delivery_contract",
            "intent.accepted",
            "intent.rejected",
            "refusal",
        ]),
        Vec::<&str>::new()
    );
}

use std::path::Path;

/// The label keys the catalogue sheets of the classes, onboard systems, modules and presets
/// cite, and the screen keys among them.
fn catalogue_labels() -> (Vec<String>, Vec<String>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/catalogue");
    let mut files = vec![root.join("sortes.json"), root.join("systemes.json")];
    for directory in ["modules", "equipements", "vaisseaux", "prereglages"] {
        for entry in std::fs::read_dir(root.join(directory)).expect("a directory") {
            files.push(entry.expect("an entry").path());
        }
    }
    let mut labels = Vec::new();
    let mut screens = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a sheet");
        let value: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        let mut pending: Vec<(bool, &serde_json::Value)> = vec![(false, &value)];
        while let Some((screen, value)) = pending.pop() {
            match value {
                serde_json::Value::Object(map) => {
                    for (name, child) in map {
                        let is_screen = name == "ecran";
                        if is_screen && let Some(designation) = child["designation"].as_str() {
                            screens.push(designation.to_string());
                        }
                        if matches!(name.as_str(), "designation" | "description" | "role")
                            && let Some(key) = child.as_str()
                        {
                            labels.push(key.to_string());
                        }
                        pending.push((screen || is_screen, child));
                    }
                }
                serde_json::Value::Array(items) => {
                    pending.extend(items.iter().map(|item| (screen, item)));
                }
                _ => {}
            }
        }
    }
    labels.sort_unstable();
    labels.dedup();
    screens.sort_unstable();
    screens.dedup();
    (labels, screens)
}

/// CP-T08 (PR8): every label key a catalogue sheet cites has its translation.
#[test]
fn cp_t08_every_catalogue_label_is_translated() {
    let (labels, _) = catalogue_labels();
    assert!(labels.len() > 30, "{}", labels.len());
    let untranslated: Vec<&String> = labels
        .iter()
        .filter(|id| Catalog::french().get(id).is_none())
        .collect();
    assert_eq!(untranslated, Vec::<&String>::new());
}

/// CP-T12 (MS6): every declared screen has its label key.
#[test]
fn cp_t12_every_declared_screen_is_translated() {
    let (_, screens) = catalogue_labels();
    assert_eq!(
        screens,
        [
            "screen.cargo",
            "screen.communications",
            "screen.navigation",
            "screen.propulsion"
        ]
    );
    let untranslated: Vec<&String> = screens
        .iter()
        .filter(|id| Catalog::french().get(id).is_none())
        .collect();
    assert_eq!(untranslated, Vec::<&String>::new());
}
