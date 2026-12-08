//! Technical guarantees of the two queries (`read_logbook`, `where_am_i`): they write no fact,
//! return views (no fact identifier), check rights before place, give no existence oracle,
//! and are reproducible. Scenarios: `tests/features/lecture_et_position.feature`.

mod common;
mod market_support;

use kernel::{
    AuthorView, Claim, ClaimParams, ClaimValue, ContentView, EntityId, FactPayload, Intent,
    IntentBody, Kernel, NamedEntity, Owner, ParamView, QueryRefusal,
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
            name: Some("Quai".to_string()),
            reason: reason(),
            docks: None,
        },
        FactPayload::CharacterCreationCompleted {
            character: OWNER,
            name: "Owner".to_string(),
            place: BASE,
            reason: reason(),
        },
        FactPayload::PlaceCreationCompleted {
            place: VESSEL_PLACE,
            enclosing_place: None,
            name: None,
            reason: reason(),
            docks: None,
        },
        FactPayload::VesselRegistrationCompleted {
            vessel: VESSEL,
            owner: Owner::Character(OWNER),
            vessel_class: common::vessel_class().0,
            place: VESSEL_PLACE,
            moored_at: BASE,
            permanent_identity: "PI-3".to_string(),
            name: "Aube".to_string(),
            flag: "reference_flag".to_string(),
            systems,
            categories: common::vessel_class().1,
            modules: Vec::new(),
            reason: reason(),
            dock: None,
        },
        FactPayload::CharacterCreationCompleted {
            character: ALMA,
            name: "Alma".to_string(),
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

const GABRIEL: EntityId = EntityId(7);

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

fn with_gabriel_aboard(k: &mut Kernel) {
    k.record_world_fact(
        6,
        FactPayload::CharacterCreationCompleted {
            character: GABRIEL,
            name: "Gabriel".to_string(),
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
    assert!(matches!(e.content, ContentView::Claim(_)));
}

fn named(id: EntityId, name: &str) -> NamedEntity {
    NamedEntity {
        id,
        name: name.to_string(),
    }
}

// The view carries the name next to each identifier (A12: a name is world data, not translated).
#[test]
fn the_author_of_an_entry_carries_its_name() {
    let k = world_with_entry();
    let view = k.read_logbook(ALMA, None).unwrap();
    assert_eq!(
        view.entries[0].author,
        AuthorView::Character(named(ALMA, "Alma"))
    );
}

#[test]
fn an_entity_parameter_of_a_claim_carries_its_id_and_its_name_a_text_stays_text() {
    let k = world_with_entry();
    let view = k.read_logbook(ALMA, None).unwrap();
    let ContentView::Claim(claim) = &view.entries[0].content else {
        panic!("a claim");
    };
    assert_eq!(claim.claim_type, claimed_type());
    assert_eq!(
        claim.params["vessel"],
        ParamView::Entity(named(VESSEL, "Aube"))
    );
    assert_eq!(claim.params["base"], ParamView::Text("B1".to_string()));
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
    with_gabriel_aboard(&mut k);
    assert_eq!(
        k.read_logbook(GABRIEL, Some(LOGBOOK)),
        Err(QueryRefusal::ReaderNotRightsHolder)
    );
}

#[test]
fn a_nonexistent_logbook_gets_the_refusal_of_a_foreign_one() {
    let k = world_with_entry();
    assert_eq!(
        k.read_logbook(GABRIEL, Some(LOGBOOK)),
        k.read_logbook(GABRIEL, Some(EntityId(999)))
    );
    assert_eq!(
        k.read_logbook(ALMA, Some(EntityId(999))),
        Err(QueryRefusal::ReaderNotRightsHolder)
    );
}

#[test]
fn a_holder_without_a_logbook_of_his_own_gets_the_same_refusal() {
    let mut k = world_with_entry();
    with_gabriel_aboard(&mut k);
    assert_eq!(
        k.read_logbook(GABRIEL, None),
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
    assert_eq!(k.where_am_i(ALMA).unwrap().name, "Aube");
}

// A named place bears its own proper noun; the view always has a name, so a place without one
// (neither named nor constituted by a vessel) gets a refusal, never an empty view.
#[test]
fn where_am_i_names_a_named_place_and_refuses_an_unnamed_one() {
    let named = world_at(BASE);
    assert_eq!(named.where_am_i(ALMA).unwrap().name, "Quai");
    let mut k = common::kernel_with_catalog();
    k.record_world_fact(
        1,
        FactPayload::PlaceCreationCompleted {
            place: BASE,
            enclosing_place: None,
            name: None,
            reason: common::reason(),
            docks: None,
        },
    )
    .unwrap();
    k.record_world_fact(
        1,
        FactPayload::CharacterCreationCompleted {
            character: ALMA,
            name: "Alma".to_string(),
            place: BASE,
            reason: common::reason(),
        },
    )
    .unwrap();
    let refusal = k.where_am_i(ALMA).unwrap_err();
    assert_eq!(refusal, QueryRefusal::PlaceUnnamed);
    assert_eq!(refusal.reason(), "place.unnamed");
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
// PM-T01
fn pm_t01_projection_contains_tick_and_place() {
    let k = world();
    let projection = k.macroscopic_projection(ALMA).expect("projection");
    assert_eq!(projection.tick, 2);
    assert_eq!(projection.place, VESSEL_PLACE);
}

#[test]
// PM-T02
fn pm_t02_projection_does_not_change_the_log_or_state() {
    let k = world();
    let facts = k.fact_log().len();
    let before = k.clone().snapshot(2).expect("taken").state_hash();
    let _ = k.macroscopic_projection(ALMA);
    assert_eq!(k.fact_log().len(), facts);
    let after = k.clone().snapshot(2).expect("taken").state_hash();
    assert_eq!(before, after);
}

#[test]
// PM-T03
fn pm_t03_projection_is_reproducible() {
    let k = world();
    assert_eq!(
        k.macroscopic_projection(ALMA),
        k.macroscopic_projection(ALMA)
    );
}

#[test]
// PM-T04
fn pm_t04_market_projection_is_empty_when_no_market_line_exists() {
    let k = world();
    assert!(k.macroscopic_projection(ALMA).unwrap().market.is_empty());
}

#[test]
// PM-T05
fn pm_t05_population_projection_is_empty_when_no_cohort_exists() {
    let k = world();
    let projection = k.macroscopic_projection(ALMA).unwrap();
    assert!(projection.population.is_empty());
    assert_eq!(projection.residents, 0);
}

#[test]
// PM-T06
fn pm_t06_projection_is_bounded_by_the_character_place() {
    let k = world();
    let projection = k.macroscopic_projection(ALMA).unwrap();
    assert_eq!(projection.place, k.location_of(ALMA).unwrap());
    assert!(projection.delivery.is_empty());
}

#[test]
// PM-T07
fn pm_t07_projection_has_no_display_string_or_derived_crisis() {
    let k = world();
    let projection = k.macroscopic_projection(ALMA).unwrap();
    assert!(projection.authority.is_none());
    assert!(projection.delivery.is_empty());
}

#[test]
// PM-T08
fn pm_t08_projection_does_not_consume_a_deterministic_draw() {
    let k = world();
    let before = k.clone().snapshot(2).expect("taken").state_hash();
    for _ in 0..100 {
        let _ = k.macroscopic_projection(ALMA);
    }
    let after = k.clone().snapshot(2).expect("taken").state_hash();
    assert_eq!(before, after);
}

#[test]
// PM-T03
fn projection_is_identical_after_snapshot_restore() {
    let k = world();
    let expected = k.macroscopic_projection(ALMA).expect("projection");
    let mut checkpointed = k.clone();
    let snapshot = checkpointed.snapshot(2).expect("taken");
    let restored = Kernel::restore(
        &snapshot,
        checkpointed.fact_log().clone(),
        checkpointed.fact_log().head(),
    )
    .expect("restored");
    assert_eq!(
        expected,
        restored.macroscopic_projection(ALMA).expect("projection")
    );
}

/// VV-T03 (`specs/noyau/vue-du-vaisseau.md`): the vessel query writes no fact, leaves the
/// state hash unchanged, and gives the same view twice.
#[test]
fn vv_t03_a_vessel_query_changes_nothing_and_is_reproducible() {
    let k = world();
    let facts = k.fact_log().len();
    let before = k.clone().snapshot(2).expect("taken").state_hash();
    let a = k.vessel_view(ALMA);
    let b = k.vessel_view(ALMA);
    assert!(a.is_ok(), "{a:?}");
    assert_eq!(a, b);
    assert_eq!(k.fact_log().len(), facts);
    let after = k.clone().snapshot(2).expect("taken").state_hash();
    assert_eq!(before, after);
}

/// The query shows the vessel whose place is the character's: a character who is somewhere
/// else is not aboard, whatever vessel exists.
#[test]
fn a_character_elsewhere_is_not_aboard() {
    let k = world();
    assert_eq!(k.vessel_view(OWNER), Err(QueryRefusal::NotAboard));
    assert_eq!(QueryRefusal::NotAboard.reason(), "vessel.not_aboard");
    assert_eq!(
        k.vessel_view(EntityId(999)),
        Err(QueryRefusal::UnknownCharacter)
    );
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
