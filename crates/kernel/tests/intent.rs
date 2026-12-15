//! Technical guarantees of the intent path `logbook.entry.add` v1:
//! the rejections the scenarios do not show, reproducibility, the registry.

mod common;

use kernel::{
    Claim, ClaimParams, ClaimValue, EntityId, EntryContent, FactPayload, Intent, IntentBody,
    IntentRejection, Kernel, Owner, ParamKind,
};

/// The category of the test catalogue that lists a claimable type.
fn nav() -> String {
    common::category_with_claim().0
}

/// The claimable type of that category.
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
            place: VESSEL_PLACE,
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

fn intent(character: EntityId, session: EntityId, logbook: EntityId, category: &str) -> Intent {
    let params: ClaimParams = [
        ("vessel", ClaimValue::Entity(VESSEL)),
        ("base", ClaimValue::Text("B1".to_string())),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_string(), v))
    .collect();
    Intent {
        intent_id: "i-1".to_string(),
        character,
        session_character: session,
        body: IntentBody::LogbookEntryAdd {
            logbook,
            category: category.to_string(),
            claim: Claim {
                claim_type: claimed_type(),
                params,
            },
        },
    }
}

fn reason_of(k: &mut Kernel, i: &Intent) -> &'static str {
    k.submit_intent(10, i)
        .expect_err("must be rejected")
        .reason()
}

#[test]
fn a_character_that_is_not_the_one_of_the_session_is_rejected_first() {
    let mut k = world();
    // Also an unknown logbook: the mismatch comes first.
    let i = intent(ALMA, EntityId(99), EntityId(98), &nav());
    assert_eq!(reason_of(&mut k, &i), "intent.character_session_mismatch");
}

#[test]
fn a_nonexistent_logbook_gives_the_same_refusal_as_one_of_someone_else() {
    let mut k = world();
    let i = intent(ALMA, ALMA, EntityId(98), &nav());
    assert_eq!(reason_of(&mut k, &i), "logbook.author_not_rights_holder");
}

#[test]
fn an_unknown_category_is_rejected() {
    let mut k = world();
    let i = intent(ALMA, ALMA, LOGBOOK, "gossip");
    assert_eq!(reason_of(&mut k, &i), "logbook.unknown_category");
}

#[test]
fn an_unknown_character_is_not_the_rights_holder() {
    let mut k = world();
    let i = intent(EntityId(77), EntityId(77), LOGBOOK, &nav());
    assert_eq!(reason_of(&mut k, &i), "logbook.author_not_rights_holder");
}

#[test]
fn extra_parameters_are_malformed() {
    let mut k = world();
    let mut i = intent(ALMA, ALMA, LOGBOOK, &nav());
    let IntentBody::LogbookEntryAdd { claim, .. } = &mut i.body else {
        unreachable!("a logbook intent")
    };
    claim
        .params
        .insert("extra".to_string(), ClaimValue::Text("x".to_string()));
    assert_eq!(reason_of(&mut k, &i), "logbook.claim_malformed");
}

/// Replaces the value of a claim parameter, then returns the reason of the rejection.
fn reason_with_value(name: &str, value: ClaimValue) -> &'static str {
    let mut k = world();
    let mut i = intent(ALMA, ALMA, LOGBOOK, &nav());
    let IntentBody::LogbookEntryAdd { claim, .. } = &mut i.body else {
        unreachable!("a logbook intent")
    };
    claim.params.insert(name.to_string(), value);
    reason_of(&mut k, &i)
}

#[test]
fn a_value_of_the_wrong_nature_is_malformed() {
    // An entity of another kind (a place, a character), an unknown entity,
    // a text where an entity is wanted, an entity or an empty text where a
    // text is wanted.
    for (name, value) in [
        ("vessel", ClaimValue::Entity(BASE)),
        ("vessel", ClaimValue::Entity(ALMA)),
        ("vessel", ClaimValue::Entity(EntityId(999))),
        ("vessel", ClaimValue::Text("3".to_string())),
        ("base", ClaimValue::Entity(BASE)),
        ("base", ClaimValue::Text(String::new())),
    ] {
        assert_eq!(
            reason_with_value(name, value.clone()),
            "logbook.claim_malformed",
            "{name} = {value:?}"
        );
    }
}

#[test]
fn well_typed_values_are_accepted() {
    let mut k = world();
    let i = intent(ALMA, ALMA, LOGBOOK, &nav());
    assert!(k.submit_intent(10, &i).is_ok());
}

#[test]
fn claim_values_serialize_by_their_json_type() {
    let claim = match intent(ALMA, ALMA, LOGBOOK, &nav()).body {
        IntentBody::LogbookEntryAdd { claim, .. } => claim,
        IntentBody::RoomMove { .. }
        | IntentBody::DepartureOrder { .. }
        | IntentBody::CrewOrder { .. }
        | IntentBody::CargoLoad { .. }
        | IntentBody::CargoUnload { .. }
        | IntentBody::DeliveryContractAccept { .. }
        | IntentBody::CounterEnter { .. }
        | IntentBody::CounterLeave
        | IntentBody::TerminalOpen
        | IntentBody::ContainersRestage
        | IntentBody::BasketSubmit { .. }
        | IntentBody::DeliveryDocumentsPresent { .. }
        | IntentBody::DeliveryInspectionRequest { .. }
        | IntentBody::DeliveryCargoSeize { .. }
        | IntentBody::DeliveryContractClosePartial { .. }
        | IntentBody::HandlingBegin { .. }
        | IntentBody::HandlingTransfer { .. }
        | IntentBody::HandlingPlace { .. }
        | IntentBody::HandlingComplete { .. }
        | IntentBody::HandlingCancel { .. }
        | IntentBody::RampCommand { .. }
        | IntentBody::ContainerUnlock { .. } => {
            unreachable!("a logbook intent")
        }
        IntentBody::SystemControlSet { .. } | IntentBody::SystemControlActivate { .. } => {
            unreachable!("a logbook intent")
        }
        _ => unreachable!("a logbook intent"),
    };
    let json = serde_json::to_string(&claim).unwrap();
    assert_eq!(
        json,
        format!(
            r#"{{"type":"{}","params":{{"base":"B1","vessel":3}}}}"#,
            claimed_type()
        )
    );
    assert_eq!(serde_json::from_str::<Claim>(&json).unwrap(), claim);
}

/// The claimable parameters of the catalogue and the schema of each claimable type tell the same:
/// the required property names, their JSON types, the kind of entity.
/// The schema is the truth; the catalogue is its copy for the `no_std` kernel.
#[test]
fn claim_params_coincide_with_the_schemas() {
    for (_, types) in common::categories() {
        for claimable in types {
            let claim_type = &claimable.fact_type;
            let path = format!(
                "{}/../../schemas/facts/{claim_type}.v1.schema.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let schema: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let required: std::collections::BTreeSet<&str> = schema["required"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_str().unwrap())
                .collect();
            let listed: std::collections::BTreeSet<&str> =
                claimable.params.iter().map(|p| p.name.as_str()).collect();
            assert_eq!(listed, required, "{claim_type}: required names");
            assert_eq!(
                schema["properties"].as_object().unwrap().len(),
                required.len(),
                "{claim_type}: every property is required"
            );
            for param in &claimable.params {
                let name = &param.name;
                let property = &schema["properties"][name.as_str()];
                match &param.kind {
                    ParamKind::Entity(entity_kind) => {
                        assert_eq!(property["type"], "integer", "{claim_type}.{name}");
                        assert_eq!(
                            property["x-entity-kind"],
                            format!("{entity_kind:?}").to_lowercase(),
                            "{claim_type}.{name}: entity kind"
                        );
                    }
                    ParamKind::Text => {
                        assert_eq!(property["type"], "string", "{claim_type}.{name}");
                        assert!(
                            property.get("x-entity-kind").is_none(),
                            "{claim_type}.{name}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_rejection_writes_nothing_and_an_acceptance_names_the_intent() {
    let mut k = world();
    let before = k.fact_log().len();
    let bad = intent(ALMA, EntityId(99), LOGBOOK, &nav());
    assert!(k.submit_intent(10, &bad).is_err());
    assert_eq!(k.fact_log().len(), before);
    let good = intent(ALMA, ALMA, LOGBOOK, &nav());
    let fact = k.submit_intent(10, &good).expect("accepted");
    assert_eq!(fact.produced_by(), Some("i-1"));
    assert_eq!(fact.executor(), Some(ALMA));
    assert!(matches!(
        fact.payload(),
        FactPayload::LogbookEntryRecorded {
            content: EntryContent::Character { .. },
            ..
        }
    ));
}

#[test]
fn a_tick_going_backwards_is_a_rejection_with_the_log_reason() {
    let mut k = world();
    let good = intent(ALMA, ALMA, LOGBOOK, &nav());
    let rejection = k.submit_intent(0, &good).expect_err("tick 0 < tick 1");
    assert!(matches!(rejection, IntentRejection::Log(_)));
    assert_eq!(rejection.reason(), "log.write_refused");
}

#[test]
fn the_same_intents_give_the_same_log() {
    let run = || {
        let mut k = world();
        let _ = k.submit_intent(10, &intent(ALMA, ALMA, LOGBOOK, &nav()));
        let _ = k.submit_intent(10, &intent(ALMA, ALMA, LOGBOOK, "gossip"));
        let _ = k.submit_intent(11, &intent(ALMA, ALMA, LOGBOOK, &nav()));
        k.fact_log().clone()
    };
    assert_eq!(
        run().iter().collect::<Vec<_>>(),
        run().iter().collect::<Vec<_>>()
    );
}
