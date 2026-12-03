//! Attachment of an account to a character (`specs/noyau/squelette.md`, section 4):
//! the fact `character.control.assigned`, its constraints, and `controlled_character`.

mod common;

use kernel::{CreationError, EntityId, FactPayload, Kernel, SubmitError};

const BASE: EntityId = EntityId(1);
const ALMA: EntityId = EntityId(2);
const GABRIEL: EntityId = EntityId(3);

fn world() -> Kernel {
    let mut k = common::kernel_with_catalog();
    let place = FactPayload::PlaceCreationCompleted {
        place: BASE,
        enclosing_place: None,
        name: None,
        reason: common::reason(),
        docks: None,
    };
    k.record_world_fact(2, place).expect("place");
    for c in [ALMA, GABRIEL] {
        let p = FactPayload::CharacterCreationCompleted {
            character: c,
            name: "Name".to_string(),
            place: BASE,
            reason: common::reason(),
        };
        k.record_world_fact(2, p).expect("character");
    }
    k
}

fn assign(character: EntityId, account: &str) -> FactPayload {
    FactPayload::CharacterControlAssigned {
        character,
        account: account.to_string(),
        reason: common::reason(),
    }
}

#[test]
fn an_account_controls_the_character_it_was_assigned() {
    let mut k = world();
    k.record_world_fact(3, assign(ALMA, "a-1"))
        .expect("assigned");
    assert_eq!(k.controlled_character("a-1"), Some(ALMA));
}

#[test]
fn an_unassigned_account_controls_nobody() {
    let mut k = world();
    k.record_world_fact(3, assign(ALMA, "a-1"))
        .expect("assigned");
    assert_eq!(k.controlled_character("a-2"), None);
    assert_eq!(k.controlled_character(""), None);
}

#[test]
fn two_accounts_control_two_characters() {
    let mut k = world();
    k.record_world_fact(3, assign(ALMA, "a-1")).expect("first");
    k.record_world_fact(3, assign(GABRIEL, "a-2"))
        .expect("second");
    assert_eq!(k.controlled_character("a-1"), Some(ALMA));
    assert_eq!(k.controlled_character("a-2"), Some(GABRIEL));
}

#[test]
fn an_account_cannot_control_two_characters() {
    let mut k = world();
    k.record_world_fact(3, assign(ALMA, "a-1")).expect("first");
    let r = k.record_world_fact(3, assign(GABRIEL, "a-1"));
    assert_eq!(
        r.unwrap_err(),
        SubmitError::Creation(CreationError::AccountAlreadyControls)
    );
    assert_eq!(k.controlled_character("a-1"), Some(ALMA));
}

#[test]
fn a_character_cannot_be_controlled_by_two_accounts() {
    let mut k = world();
    k.record_world_fact(3, assign(ALMA, "a-1")).expect("first");
    let r = k.record_world_fact(3, assign(ALMA, "a-2"));
    assert_eq!(
        r.unwrap_err(),
        SubmitError::Creation(CreationError::CharacterAlreadyControlled)
    );
    assert_eq!(k.controlled_character("a-2"), None);
}

#[test]
fn the_character_must_exist_and_be_a_character() {
    let mut k = world();
    let unknown = k.record_world_fact(3, assign(EntityId(999), "a-1"));
    assert_eq!(
        unknown.unwrap_err(),
        SubmitError::Creation(CreationError::UnknownEntity { link: "character" })
    );
    // BASE is a place.
    assert!(matches!(
        k.record_world_fact(3, assign(BASE, "a-1")),
        Err(SubmitError::Creation(CreationError::WrongKind {
            link: "character",
            ..
        }))
    ));
    assert_eq!(k.controlled_character("a-1"), None);
}

#[test]
fn the_reason_must_be_defined() {
    let mut k = world();
    let p = FactPayload::CharacterControlAssigned {
        character: ALMA,
        account: "a-1".to_string(),
        reason: "no_such_reason".to_string(),
    };
    assert_eq!(
        k.record_world_fact(3, p).unwrap_err(),
        SubmitError::Creation(CreationError::UnknownReason)
    );
}

#[test]
fn an_empty_account_is_refused() {
    let mut k = world();
    assert_eq!(
        k.record_world_fact(3, assign(ALMA, "")).unwrap_err(),
        SubmitError::Creation(CreationError::EmptyAccount)
    );
}

#[test]
fn genesis_admits_the_assignment_and_the_query_writes_nothing() {
    let mut facts = common::definitions();
    facts.push(FactPayload::PlaceCreationCompleted {
        place: BASE,
        enclosing_place: None,
        name: None,
        reason: common::genesis_reason(),
        docks: None,
    });
    facts.push(FactPayload::CharacterCreationCompleted {
        character: ALMA,
        name: "Name".to_string(),
        place: BASE,
        reason: common::genesis_reason(),
    });
    facts.push(FactPayload::CharacterControlAssigned {
        character: ALMA,
        account: "a-1".to_string(),
        reason: common::genesis_reason(),
    });
    let k = Kernel::from_genesis("r1", facts).expect("genesis");
    let before = k.fact_log().len();
    assert_eq!(k.controlled_character("a-1"), Some(ALMA));
    assert_eq!(k.controlled_character("a-1"), Some(ALMA));
    assert_eq!(k.fact_log().len(), before);
}

#[test]
fn the_fact_type_and_payload_are_the_schema_ones() {
    let p = assign(ALMA, "a-1");
    assert_eq!(p.fact_type(), "character.control.assigned");
    let json = serde_json::json!({"character": 2, "account": "a-1", "reason": common::reason()});
    assert_eq!(
        FactPayload::deserialize_typed("character.control.assigned", 1, &json).unwrap(),
        p
    );
    let extra =
        serde_json::json!({"character": 2, "account": "a-1", "reason": common::reason(), "x": 1});
    assert!(FactPayload::deserialize_typed("character.control.assigned", 1, &extra).is_err());
}
