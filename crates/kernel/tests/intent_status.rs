//! Guarantees of `intent_status` (specs/noyau/intention-statut.md): a pure consultation of the
//! fact log by the intention identifier, which tells unknown, same and different apart.

mod common;

use kernel::{
    Claim, ClaimParams, ClaimValue, EntityId, FactPayload, Intent, IntentBody, IntentStatus,
    Kernel, Owner,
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
            docks: None,
        },
        FactPayload::CharacterCreationCompleted {
            character: OWNER,
            name: "Name".to_string(),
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
            name: "Name".to_string(),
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

fn claim(base: &str) -> Claim {
    let params: ClaimParams = [
        ("vessel", ClaimValue::Entity(VESSEL)),
        ("base", ClaimValue::Text(base.to_string())),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_string(), v))
    .collect();
    Claim {
        claim_type: claimed_type(),
        params,
    }
}

fn intent(id: &str, category: String, claim: Claim) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character: ALMA,
        session_character: ALMA,
        body: IntentBody::LogbookEntryAdd {
            logbook: LOGBOOK,
            category,
            claim,
        },
    }
}

fn standard() -> Intent {
    intent("3:i-1", nav(), claim("B1"))
}

fn accepted() -> Kernel {
    let mut k = world();
    k.submit_intent(5, &standard()).expect("accepted");
    k
}

#[test]
fn an_identifier_absent_from_the_log_is_unknown() {
    assert!(matches!(
        world().intent_status(&standard()),
        IntentStatus::Unknown
    ));
}

#[test]
fn the_same_intention_after_acceptance_is_the_same_and_returns_the_written_fact() {
    let k = accepted();
    let written = k.fact_log().iter().last().expect("a fact").id().to_string();
    match k.intent_status(&standard()) {
        IntentStatus::Same(fact) => assert_eq!(fact.id(), written),
        other => panic!("expected Same, got {other:?}"),
    }
}

#[test]
fn a_change_in_any_field_is_different() {
    let k = accepted();
    let other_claim = intent("3:i-1", nav(), claim("B2"));
    let other_category = intent("3:i-1", "other_category".to_string(), claim("B1"));
    let mut other_logbook = standard();
    other_logbook.body = IntentBody::LogbookEntryAdd {
        logbook: EntityId(999),
        category: nav(),
        claim: claim("B1"),
    };
    let mut other_author = standard();
    other_author.character = EntityId(7);
    other_author.session_character = EntityId(7);
    for changed in [other_claim, other_category, other_logbook, other_author] {
        assert!(
            matches!(k.intent_status(&changed), IntentStatus::Different(_)),
            "{changed:?}"
        );
    }
}

#[test]
fn the_tick_of_the_original_is_not_compared() {
    let mut k = accepted();
    k.record_world_fact(
        9,
        FactPayload::CharacterCreationCompleted {
            character: EntityId(7),
            name: "Name".to_string(),
            place: VESSEL_PLACE,
            reason: common::reason(),
        },
    )
    .expect("accepted");
    assert!(matches!(
        k.intent_status(&standard()),
        IntentStatus::Same(_)
    ));
}

#[test]
fn a_refused_intention_stays_unknown_and_writes_nothing() {
    let mut k = world();
    let before = k.fact_log().len();
    let bad = intent("3:i-2", "no_such_category".to_string(), claim("B1"));
    assert!(k.submit_intent(5, &bad).is_err());
    assert_eq!(k.fact_log().len(), before);
    assert!(matches!(k.intent_status(&bad), IntentStatus::Unknown));
}

#[test]
fn the_consultation_writes_nothing_and_is_reproducible() {
    let k = accepted();
    let before = k.fact_log().len();
    let a = format!("{:?}", k.intent_status(&standard()));
    let b = format!("{:?}", k.intent_status(&standard()));
    assert_eq!(a, b);
    assert_eq!(k.fact_log().len(), before);
}

#[test]
fn a_neighbouring_identifier_is_not_recognised() {
    let k = accepted();
    for id in ["3:i-", "3:i-11", "i-1", "13:i-1", "3:i-1 "] {
        let probe = intent(id, nav(), claim("B1"));
        assert!(
            matches!(k.intent_status(&probe), IntentStatus::Unknown),
            "{id}"
        );
    }
}
