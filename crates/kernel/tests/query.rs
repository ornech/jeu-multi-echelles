//! Technical guarantees of the two queries (`read_logbook`, `where_am_i`): they write no fact,
//! return views (no fact identifier), check rights before place, give no existence oracle,
//! and are reproducible. Scenarios: `tests/features/lecture_et_position.feature`.

mod common;

use kernel::{
    AuthorView, Claim, ClaimParams, ClaimValue, ContentView, EntityId, FactPayload, Intent,
    IntentBody, Kernel, Owner, QueryRefusal,
};

fn nav() -> String {
    common::category_with_claim().0
}

fn claimed_type() -> String {
    common::category_with_claim().1.fact_type
}

const BASE: EntityId = EntityId(1);
const ALMA: EntityId = EntityId(2);
const VESSEL: EntityId = EntityId(3);
const VESSEL_PLACE: EntityId = EntityId(4);
const LOGBOOK: EntityId = EntityId(5);
const OWNER: EntityId = EntityId(6);

/// Alma aboard a vessel owned by someone else, holding the logbook whose original is there.
fn world() -> Kernel {
    world_at(VESSEL_PLACE)
}

fn world_at(alma_place: EntityId) -> Kernel {
    let mut k = common::kernel_with_catalog();
    let reason = common::reason;
    let mut next = 100;
    let systems = common::systems(|| {
        next += 1;
        EntityId(next)
    });
    let facts = [
        FactPayload::PlaceCreationCompleted {
            place: BASE,
            enclosing_place: None,
            name: None,
            reason: reason(),
        },
        FactPayload::CharacterCreationCompleted {
            character: OWNER,
            place: BASE,
            reason: reason(),
        },
        FactPayload::PlaceCreationCompleted {
            place: VESSEL_PLACE,
            enclosing_place: None,
            name: None,
            reason: reason(),
        },
        FactPayload::VesselRegistrationCompleted {
            vessel: VESSEL,
            owner: Owner::Character(OWNER),
            vessel_type: common::vessel_type().0,
            place: VESSEL_PLACE,
            moored_at: BASE,
            permanent_identity: "PI-3".to_string(),
            name: "Aube".to_string(),
            flag: "reference_flag".to_string(),
            systems,
            reason: reason(),
        },
        FactPayload::CharacterCreationCompleted {
            character: ALMA,
            place: alma_place,
            reason: reason(),
        },
        FactPayload::LogbookCreationCompleted {
            logbook: LOGBOOK,
            rights_holder: ALMA,
            original_vessel: VESSEL,
            reason: reason(),
        },
    ];
    for fact in facts {
        k.record_world_fact(2, fact).expect("creation accepted");
    }
    k
}

const BORIS: EntityId = EntityId(7);

/// Alma writes one entry, so that the logbook is not empty.
fn world_with_entry() -> Kernel {
    let mut k = world();
    let params: ClaimParams = [
        ("vessel", ClaimValue::Entity(VESSEL)),
        ("base", ClaimValue::Text("B1".to_string())),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_string(), v))
    .collect();
    let intent = Intent {
        intent_id: "i-1".to_string(),
        character: ALMA,
        session_character: ALMA,
        body: IntentBody::LogbookEntryAdd {
            logbook: LOGBOOK,
            category: nav(),
            claim: Claim {
                claim_type: claimed_type(),
                params,
            },
        },
    };
    k.submit_intent(5, &intent).expect("accepted");
    k
}

fn with_boris_aboard(k: &mut Kernel) {
    k.record_world_fact(
        6,
        FactPayload::CharacterCreationCompleted {
            character: BORIS,
            place: VESSEL_PLACE,
            reason: common::reason(),
        },
    )
    .expect("accepted");
}

#[test]
fn the_holder_aboard_reads_all_entries_as_a_view() {
    let k = world_with_entry();
    let view = k.read_logbook(ALMA, None).expect("allowed");
    assert_eq!(view.entries.len(), 1);
    let e = &view.entries[0];
    assert_eq!(
        (e.index, e.tick, e.category.as_str()),
        (0, 5, nav().as_str())
    );
    assert_eq!(e.author, AuthorView::Character(ALMA));
    assert!(matches!(e.content, ContentView::Claim(_)));
}

#[test]
fn naming_the_logbook_of_the_holder_is_the_same_as_not_naming_one() {
    let k = world_with_entry();
    assert_eq!(
        k.read_logbook(ALMA, Some(LOGBOOK)),
        k.read_logbook(ALMA, None)
    );
}

#[test]
fn rights_come_before_place_for_a_character_who_is_not_the_holder() {
    let mut k = world_with_entry();
    with_boris_aboard(&mut k);
    assert_eq!(
        k.read_logbook(BORIS, Some(LOGBOOK)),
        Err(QueryRefusal::ReaderNotRightsHolder)
    );
}

#[test]
fn a_nonexistent_logbook_gets_the_refusal_of_a_foreign_one() {
    let k = world_with_entry();
    assert_eq!(
        k.read_logbook(BORIS, Some(LOGBOOK)),
        k.read_logbook(BORIS, Some(EntityId(999)))
    );
    assert_eq!(
        k.read_logbook(ALMA, Some(EntityId(999))),
        Err(QueryRefusal::ReaderNotRightsHolder)
    );
}

#[test]
fn a_holder_without_a_logbook_of_his_own_gets_the_same_refusal() {
    let mut k = world_with_entry();
    with_boris_aboard(&mut k);
    assert_eq!(
        k.read_logbook(BORIS, None),
        Err(QueryRefusal::ReaderNotRightsHolder)
    );
}

#[test]
fn the_holder_away_from_the_original_gets_the_place_refusal() {
    let k = world_at(BASE);
    assert_eq!(
        k.read_logbook(ALMA, None),
        Err(QueryRefusal::OriginalUnreachable)
    );
    assert_eq!(
        k.read_logbook(ALMA, Some(LOGBOOK)),
        Err(QueryRefusal::OriginalUnreachable)
    );
}

#[test]
fn where_am_i_returns_the_creation_place() {
    let k = world();
    let view = k.where_am_i(ALMA).unwrap();
    assert_eq!(view.place, VESSEL_PLACE);
}

// The view carries the place's name: a vessel's place bears the vessel's name.
#[test]
fn where_am_i_names_a_vessel_place_after_its_vessel() {
    let k = world();
    assert_eq!(k.where_am_i(ALMA).unwrap().name.as_deref(), Some("Aube"));
}

// A named place bears its own proper noun; an unnamed one has no name.
#[test]
fn where_am_i_names_a_named_place_and_leaves_an_unnamed_one_blank() {
    let named = world_at(BASE);
    // BASE is created unnamed in this world.
    assert_eq!(named.where_am_i(ALMA).unwrap().name, None);
    let mut k = common::kernel_with_catalog();
    let reason = common::reason;
    for (place, name) in [(BASE, Some("Quai")), (EntityId(50), None)] {
        k.record_world_fact(
            1,
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place: None,
                name: name.map(str::to_string),
                reason: reason(),
            },
        )
        .unwrap();
    }
    k.record_world_fact(
        1,
        FactPayload::CharacterCreationCompleted {
            character: ALMA,
            place: BASE,
            reason: reason(),
        },
    )
    .unwrap();
    let view = k.where_am_i(ALMA).unwrap();
    assert_eq!((view.place, view.name.as_deref()), (BASE, Some("Quai")));
}

#[test]
fn where_am_i_refuses_an_unknown_character() {
    let k = world();
    assert_eq!(
        k.where_am_i(EntityId(999)),
        Err(QueryRefusal::UnknownCharacter)
    );
}

#[test]
fn where_am_i_refuses_a_robot_although_it_has_a_place() {
    // A robot has a creation place like a character: only the kind check refuses it.
    let mut k = world();
    let robot = EntityId(8);
    k.record_world_fact(
        6,
        FactPayload::RobotCreationCompleted {
            robot,
            logbook: LOGBOOK,
            place: VESSEL_PLACE,
            interface_port: EntityId(9),
            interface_type: common::interface_type(),
            model_version: common::model_version().0,
            reason: common::reason(),
        },
    )
    .expect("accepted");
    assert_eq!(k.where_am_i(robot), Err(QueryRefusal::UnknownCharacter));
}

#[test]
fn queries_write_no_fact_and_are_reproducible() {
    let k = world_with_entry();
    let before = k.fact_log().len();
    let a = (k.read_logbook(ALMA, None), k.where_am_i(ALMA));
    let b = (k.read_logbook(ALMA, None), k.where_am_i(ALMA));
    assert_eq!(a, b);
    assert_eq!(k.fact_log().len(), before);
}

#[test]
fn reasons_are_identifiers_never_texts() {
    assert_eq!(
        QueryRefusal::ReaderNotRightsHolder.reason(),
        "logbook.reader_not_rights_holder"
    );
    assert_eq!(
        QueryRefusal::OriginalUnreachable.reason(),
        "logbook.original_unreachable"
    );
    assert_eq!(QueryRefusal::UnknownCharacter.reason(), "character.unknown");
}
