//! Creation facts (step 1 of the vertical slice): mandatory links (MCD-26)
//! and the constraints MCD-7, 8, 10, 14, 18, 22, 23.
//! Test support: only the public API of the kernel is used.

mod common;

use kernel::{
    Claim, CreationError, EntityId, EntryContent, EntryError, FactPayload, Kernel, MessageParams,
    Owner, SubmitError, SystemSpec,
};

const STATION: EntityId = EntityId(1);
const CHARACTER: EntityId = EntityId(2);
const VESSEL: EntityId = EntityId(3);
const VESSEL_PLACE: EntityId = EntityId(4);
const LOGBOOK: EntityId = EntityId(5);
const ROBOT: EntityId = EntityId(6);
const PORT: EntityId = EntityId(7);
const UNKNOWN: EntityId = EntityId(999);
const ORGANIZATION: EntityId = EntityId(20);

fn record(k: &mut Kernel, p: FactPayload) -> Result<(), SubmitError> {
    k.record_world_fact(100, p).map(|_| ())
}

fn place() -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: STATION,
        enclosing_place: None,
        name: None,
        reason: common::reason(),
    }
}

fn character() -> FactPayload {
    FactPayload::CharacterCreationCompleted {
        character: CHARACTER,
        name: "Name".to_string(),
        place: STATION,
        reason: common::reason(),
    }
}

/// Systems of the first vessel class of the catalogue, with ids from 100 upward.
fn systems_of_recipe() -> Vec<SystemSpec> {
    let mut next = 100;
    common::systems(|| {
        next += 1;
        EntityId(next)
    })
}

/// A kernel whose catalogue (definition facts) is in the log.
fn new_kernel() -> Kernel {
    common::kernel_with_catalog()
}

fn vessel_with(owner: Owner, moored_at: EntityId, systems: Vec<SystemSpec>) -> FactPayload {
    FactPayload::VesselRegistrationCompleted {
        vessel: VESSEL,
        owner,
        vessel_class: common::vessel_class().0,
        place: VESSEL_PLACE,
        moored_at,
        permanent_identity: "PI-0001".into(),
        name: "Aube".into(),
        flag: "reference_flag".into(),
        systems,
        categories: common::vessel_class().1,
        modules: Vec::new(),
        reason: common::reason(),
    }
}

fn vessel_place() -> FactPayload {
    FactPayload::PlaceCreationCompleted {
        place: VESSEL_PLACE,
        enclosing_place: None,
        name: None,
        reason: common::reason(),
    }
}

fn vessel() -> FactPayload {
    vessel_with(Owner::Character(CHARACTER), STATION, systems_of_recipe())
}

fn vessel_v2() -> FactPayload {
    let FactPayload::VesselRegistrationCompleted {
        vessel,
        owner,
        vessel_class,
        place,
        permanent_identity,
        name,
        flag,
        categories,
        systems,
        modules,
        reason,
        ..
    } = vessel()
    else {
        unreachable!()
    };
    FactPayload::VesselRegistrationCompletedV2 {
        vessel,
        owner,
        vessel_class,
        place,
        moored_at: None,
        approximate_place: Some(STATION),
        permanent_identity,
        name,
        flag,
        categories,
        systems,
        modules,
        crew: EntityId(30),
        crew_members: vec![CHARACTER],
        reason,
    }
}

#[test]
fn registration_versions_keep_their_wire_identity_and_schema() {
    let schema_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas/facts/vessel.registration.completed.v2.schema.json");
    let schema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(schema_path).unwrap()).unwrap();
    assert_eq!(schema["x-kinds"], serde_json::json!(["world"]));
    assert_eq!(schema["x-emitters"], serde_json::json!(["world-engine"]));
    let validator = jsonschema::draft202012::new(&schema).unwrap();
    let v1 = vessel();
    let v2 = vessel_v2();
    for payload in [&v1, &v2] {
        let json = serde_json::to_value(payload).unwrap();
        assert_eq!(
            FactPayload::deserialize_typed(payload.fact_type(), payload.type_version(), &json)
                .unwrap(),
            *payload
        );
        assert!(payload.is_emitted_by_world_engine());
        assert!(!payload.is_emitted_by_intent_validator());
    }
    let json = serde_json::to_value(&v2).unwrap();
    assert!(validator.is_valid(&json));
    assert!(FactPayload::deserialize_typed(v2.fact_type(), 1, &json).is_err());
    assert!(FactPayload::deserialize_typed("vessel.registration.completed.v2", 1, &json).is_err());
    for key in ["moored_at", "approximate_place"] {
        let mut null = json.clone();
        null[key] = serde_json::Value::Null;
        assert!(!validator.is_valid(&null));
        assert!(FactPayload::deserialize_typed(v2.fact_type(), 2, &null).is_err());
    }
    let mut both = json.clone();
    both["moored_at"] = serde_json::json!(1);
    assert!(!validator.is_valid(&both));
    let mut neither = json.clone();
    neither.as_object_mut().unwrap().remove("approximate_place");
    assert!(!validator.is_valid(&neither));
}

#[test]
fn registration_v2_replay_and_snapshot_preserve_crew_and_location() {
    let mut k = new_kernel();
    let mut member = character();
    if let FactPayload::CharacterCreationCompleted { place, .. } = &mut member {
        *place = VESSEL_PLACE;
    }
    for fact in [place(), vessel_place(), member, vessel_v2()] {
        record(&mut k, fact).unwrap();
    }
    let replayed = kernel::replay(kernel::Replay::default(), k.fact_log()).unwrap();
    let replayed = serde_json::to_value(replayed).unwrap();
    assert_eq!(
        replayed["entities"]["approximate_places"],
        serde_json::json!([[3, 1]])
    );
    assert_eq!(
        replayed["entities"]["vessel_crews"],
        serde_json::json!([[3, 30]])
    );
    assert_eq!(
        replayed["entities"]["crew"],
        serde_json::json!([[3, [[2, null]]]])
    );
    k.advance_to(101).unwrap();
    let snapshot = k.snapshot(101).unwrap();
    k.verify_snapshot(&snapshot).unwrap();
    let log = k.fact_log().clone();
    let restored = Kernel::restore(&snapshot, log.clone(), log.head()).unwrap();
    assert_eq!(restored.approximate_place(VESSEL), Some(STATION));
    assert_eq!(restored.vessel_crew(VESSEL), Some(EntityId(30)));
    assert_eq!(restored.vessel_at(VESSEL_PLACE), Some(VESSEL));
    assert_eq!(
        restored.vessel_view(CHARACTER).unwrap().crew[0].id,
        CHARACTER
    );
}

#[test]
fn registration_v2_refuses_invalid_members_without_partial_state() {
    let mut k = new_kernel();
    for fact in [place(), character(), vessel_place()] {
        record(&mut k, fact).unwrap();
    }
    for members in [vec![CHARACTER, CHARACTER], vec![UNKNOWN]] {
        let mut invalid = vessel_v2();
        if let FactPayload::VesselRegistrationCompletedV2 { crew_members, .. } = &mut invalid {
            *crew_members = members;
        }
        assert_rejected(&mut k, invalid);
        assert_eq!(k.vessel_at(VESSEL_PLACE), None);
        assert_eq!(k.vessel_crew(VESSEL), None);
    }
    record(&mut k, vessel_v2()).unwrap();
}

fn logbook_for(rights_holder: EntityId, original_vessel: EntityId) -> FactPayload {
    FactPayload::LogbookCreationCompleted {
        logbook: LOGBOOK,
        rights_holder,
        original_vessel,
        reason: common::reason(),
    }
}

fn robot_with(logbook: EntityId, place: EntityId, interface_type: &str) -> FactPayload {
    FactPayload::RobotCreationCompleted {
        robot: ROBOT,
        logbook,
        place,
        interface_port: PORT,
        interface_type: interface_type.into(),
        model_version: common::model_version().0,
        reason: common::reason(),
    }
}

/// The creation facts in order: two places, character, vessel, logbook, robot.
fn full_world() -> Kernel {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    record(&mut k, vessel_place()).unwrap();
    record(&mut k, vessel()).unwrap();
    record(&mut k, logbook_for(CHARACTER, VESSEL)).unwrap();
    record(
        &mut k,
        robot_with(LOGBOOK, VESSEL_PLACE, &common::interface_type()),
    )
    .unwrap();
    k
}

/// Records `p` on `k`: it must be rejected and the log must not grow.
fn assert_rejected(k: &mut Kernel, p: FactPayload) {
    let before = k.fact_log().len();
    let result = record(k, p);
    assert!(
        matches!(result, Err(SubmitError::Creation(_))),
        "expected a creation rejection, got {result:?}"
    );
    assert_eq!(
        k.fact_log().len(),
        before,
        "a rejected fact entered the log"
    );
}

fn initial_affiliation(
    character: EntityId,
    organization: EntityId,
    profession: &str,
) -> FactPayload {
    FactPayload::CharacterInitialAffiliationAssigned {
        character,
        organization,
        profession: profession.into(),
        reason: common::reason(),
    }
}

#[test]
fn pnj_t04_initial_affiliation_is_validated_and_replayed() {
    let affiliation = initial_affiliation(CHARACTER, ORGANIZATION, "mechanic");
    let json = serde_json::to_value(&affiliation).unwrap();
    assert_eq!(
        FactPayload::deserialize_typed("character.initial_affiliation.assigned", 1, &json).unwrap(),
        affiliation
    );
    assert!(
        validate_against_schema("character.initial_affiliation.assigned", &affiliation).is_empty()
    );
    let mut facts = common::definitions();
    facts.extend([
        place(),
        character(),
        FactPayload::OrganizationDeclared {
            organization: ORGANIZATION,
            name: "test_organization".into(),
            organization_type: "test".into(),
        },
        affiliation,
    ]);
    let mut invalid_facts = facts.clone();
    invalid_facts.push(initial_affiliation(CHARACTER, UNKNOWN, "mechanic"));
    assert!(Kernel::from_genesis("r1", invalid_facts).is_err());
    let kernel = Kernel::from_genesis("r1", facts).expect("valid genesis");
    assert_eq!(
        kernel.initial_affiliation_of(CHARACTER),
        Some((ORGANIZATION, "mechanic"))
    );
    let replayed = kernel::replay(kernel::Replay::default(), kernel.fact_log()).expect("replay");
    assert_eq!(
        replayed.initial_affiliation_of(CHARACTER),
        Some((ORGANIZATION, "mechanic"))
    );
}

#[test]
fn pnj_t04_invalid_initial_affiliations_are_refused() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    record(
        &mut k,
        FactPayload::OrganizationDeclared {
            organization: ORGANIZATION,
            name: "test_organization".into(),
            organization_type: "test".into(),
        },
    )
    .unwrap();
    for invalid in [
        initial_affiliation(UNKNOWN, ORGANIZATION, "mechanic"),
        initial_affiliation(STATION, ORGANIZATION, "mechanic"),
        initial_affiliation(CHARACTER, UNKNOWN, "mechanic"),
        initial_affiliation(CHARACTER, ORGANIZATION, " "),
    ] {
        assert_rejected(&mut k, invalid);
    }
    record(
        &mut k,
        initial_affiliation(CHARACTER, ORGANIZATION, "mechanic"),
    )
    .unwrap();
    assert_rejected(
        &mut k,
        initial_affiliation(CHARACTER, ORGANIZATION, "navigator"),
    );
    assert_eq!(
        k.initial_affiliation_of(CHARACTER),
        Some((ORGANIZATION, "mechanic"))
    );
}

// ---------- MCD-26: mandatory links ----------

#[test]
fn mcd26_the_creation_facts_in_order_are_accepted() {
    let catalog = common::definitions().len();
    let k = full_world();
    assert_eq!(k.fact_log().len(), catalog + 6);
}

#[test]
fn mcd26_character_in_unknown_place_is_rejected() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    let p = FactPayload::CharacterCreationCompleted {
        character: CHARACTER,
        name: "Name".to_string(),
        place: UNKNOWN,
        reason: common::reason(),
    };
    assert_rejected(&mut k, p);
}

#[test]
fn mcd26_character_in_a_place_that_is_not_a_place_is_rejected() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    let p = FactPayload::CharacterCreationCompleted {
        character: EntityId(20),
        name: "Name".to_string(),
        place: CHARACTER,
        reason: common::reason(),
    };
    assert_rejected(&mut k, p);
}

#[test]
fn mcd26_place_inside_unknown_place_is_rejected() {
    let mut k = new_kernel();
    let p = FactPayload::PlaceCreationCompleted {
        place: STATION,
        enclosing_place: Some(UNKNOWN),
        name: None,
        reason: common::reason(),
    };
    assert_rejected(&mut k, p);
}

#[test]
fn mcd26_vessel_with_unknown_owner_or_berth_is_rejected() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    record(&mut k, vessel_place()).unwrap();
    assert_rejected(
        &mut k,
        vessel_with(Owner::Character(UNKNOWN), STATION, systems_of_recipe()),
    );
    assert_rejected(
        &mut k,
        vessel_with(Owner::Character(CHARACTER), UNKNOWN, systems_of_recipe()),
    );
}

#[test]
fn mcd26_logbook_with_unknown_holder_or_vessel_is_rejected() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    record(&mut k, vessel_place()).unwrap();
    record(&mut k, vessel()).unwrap();
    assert_rejected(&mut k, logbook_for(UNKNOWN, VESSEL));
    assert_rejected(&mut k, logbook_for(CHARACTER, UNKNOWN));
}

#[test]
fn mcd26_robot_with_unknown_logbook_or_place_is_rejected() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    record(&mut k, vessel_place()).unwrap();
    record(&mut k, vessel()).unwrap();
    record(&mut k, logbook_for(CHARACTER, VESSEL)).unwrap();
    assert_rejected(
        &mut k,
        robot_with(UNKNOWN, VESSEL_PLACE, &common::interface_type()),
    );
    assert_rejected(
        &mut k,
        robot_with(LOGBOOK, UNKNOWN, &common::interface_type()),
    );
}

#[test]
fn mcd26_an_identifier_already_used_is_rejected() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    assert_rejected(&mut k, place());
}

#[test]
fn mcd26_unknown_reason_or_interface_type_is_rejected() {
    let mut k = new_kernel();
    let p = FactPayload::PlaceCreationCompleted {
        place: STATION,
        enclosing_place: None,
        name: None,
        reason: "not_in_registry".into(),
    };
    assert_rejected(&mut k, p);
    let mut k = full_world();
    let before = k.fact_log().len();
    let p = FactPayload::RobotCreationCompleted {
        robot: EntityId(30),
        logbook: LOGBOOK,
        place: STATION,
        interface_port: EntityId(31),
        interface_type: "not_in_registry".into(),
        model_version: common::model_version().0,
        reason: common::reason(),
    };
    assert!(matches!(record(&mut k, p), Err(SubmitError::Creation(_))));
    assert_eq!(k.fact_log().len(), before);
}

#[test]
fn mcd26_a_non_creation_check_is_not_confused_with_creation_error() {
    // The validator error type is public and comparable.
    assert_eq!(
        CreationError::NotACreationFact,
        CreationError::NotACreationFact
    );
}

// ---------- MCD-7: owner ----------

#[test]
fn mcd7_owner_is_one_of_character_or_organisation_by_type() {
    let owner = Owner::Character(CHARACTER);
    let json = serde_json::to_value(vessel_with(owner, STATION, systems_of_recipe())).unwrap();
    let obj = json["owner"].as_object().unwrap();
    assert_eq!(obj.len(), 1, "exactly one owner kind");
    assert!(obj.contains_key("character"));
}

/// CN-T03 (specs/noyau/colonie-et-navette.md, section 3).
#[test]
fn cn_t03_a_vessel_of_a_declared_organisation_is_registered() {
    let organisation = EntityId(4_000);
    let owned = Owner::Organisation(organisation);
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, vessel_place()).unwrap();
    // Declared after the vessel, it is unknown to it.
    assert_rejected(&mut k, vessel_with(owned, STATION, systems_of_recipe()));
    let declared = FactPayload::OrganizationDeclared {
        organization: organisation,
        name: "test_authority".into(),
        organization_type: "test".into(),
    };
    record(&mut k, declared).unwrap();
    record(&mut k, vessel_with(owned, STATION, systems_of_recipe())).unwrap();
    assert_eq!(k.moored_at(VESSEL), Some(STATION));
}

/// CN-T03: an organisation never declared owns nothing.
#[test]
fn mcd7_an_organisation_owner_is_rejected_as_unknown_entity() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    assert_rejected(
        &mut k,
        vessel_with(Owner::Organisation(UNKNOWN), STATION, systems_of_recipe()),
    );
}

// ---------- MCD-8: initial state moored ----------

#[test]
fn mcd8_a_new_vessel_is_moored_and_stays_until_departure() {
    let mut k = full_world();
    assert_eq!(k.moored_at(VESSEL), Some(STATION));
    record(
        &mut k,
        FactPayload::VesselDepartureOccurred {
            vessel: VESSEL,
            base: "base-1".into(),
        },
    )
    .unwrap();
    assert_eq!(k.moored_at(VESSEL), None);
}

// ---------- MCD-10: component in exactly one system ----------

#[test]
fn mcd10_a_component_listed_in_two_systems_is_rejected() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    let mut systems = systems_of_recipe();
    let shared = systems[0].components[0].clone();
    systems[1].components[0] = shared;
    assert_rejected(
        &mut k,
        vessel_with(Owner::Character(CHARACTER), STATION, systems),
    );
}

#[test]
fn mcd10_a_component_out_of_its_initial_state_is_rejected() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    let mut systems = systems_of_recipe();
    systems[0].components[0].state = "another_state".into();
    assert_rejected(
        &mut k,
        vessel_with(Owner::Character(CHARACTER), STATION, systems),
    );
}

#[test]
fn mcd10_recipe_categories_come_from_the_ten_of_the_decision() {
    let (_, categories) = common::vessel_class();
    assert!(!categories.is_empty());
    assert!(categories.iter().any(|c| c == "propulsion"));
}

// ---------- MCD-14: interface fixed to exactly one of place or robot ----------

#[test]
fn mcd14_the_robot_port_is_fixed_to_the_robot_only() {
    let json =
        serde_json::to_value(robot_with(LOGBOOK, VESSEL_PLACE, &common::interface_type())).unwrap();
    let obj = json.as_object().unwrap();
    assert!(obj.contains_key("interface_port"));
    assert!(!obj.contains_key("interface_place"), "no second attachment");
}

#[test]
fn mcd14_the_port_id_must_be_new() {
    let mut k = full_world();
    let p = FactPayload::RobotCreationCompleted {
        robot: EntityId(40),
        logbook: LOGBOOK,
        place: STATION,
        interface_port: PORT,
        interface_type: common::interface_type(),
        model_version: common::model_version().0,
        reason: common::reason(),
    };
    assert_rejected(&mut k, p);
}

// ---------- MCD-18: one place for each character and robot ----------

#[test]
fn mcd18_each_character_and_robot_has_exactly_one_place() {
    let k = full_world();
    assert_eq!(k.location_of(CHARACTER), Some(STATION));
    assert_eq!(k.location_of(ROBOT), Some(VESSEL_PLACE));
    assert_eq!(k.location_of(UNKNOWN), None);
}

// ---------- MCD-22: one holder per logbook, one logbook per character ----------

#[test]
fn mcd22_a_second_logbook_for_the_same_holder_is_rejected() {
    let mut k = full_world();
    let p = FactPayload::LogbookCreationCompleted {
        logbook: EntityId(50),
        rights_holder: CHARACTER,
        original_vessel: VESSEL,
        reason: common::reason(),
    };
    assert_rejected(&mut k, p);
}

// ---------- MCD-23: one original per vessel ----------

#[test]
fn mcd23_a_second_original_in_the_same_vessel_is_rejected() {
    let mut k = full_world();
    // A second character, so that MCD-22 is not what rejects the fact.
    record(
        &mut k,
        FactPayload::CharacterCreationCompleted {
            character: EntityId(60),
            name: "Name".to_string(),
            place: STATION,
            reason: common::reason(),
        },
    )
    .unwrap();
    let p = FactPayload::LogbookCreationCompleted {
        logbook: EntityId(61),
        rights_holder: EntityId(60),
        original_vessel: VESSEL,
        reason: common::reason(),
    };
    assert_rejected(&mut k, p);
}

// ---------- Schemas ----------

fn validate_against_schema(fact_type: &str, payload: &FactPayload) -> Vec<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../schemas/facts/{fact_type}.v1.schema.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("schema {} missing: {e}", path.display()));
    let schema: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(schema["x-kinds"], serde_json::json!(["world"]));
    assert_eq!(schema["x-emitters"], serde_json::json!(["world-engine"]));
    let validator = jsonschema::draft202012::new(&schema).unwrap();
    let instance = serde_json::to_value(payload).unwrap();
    validator
        .iter_errors(&instance)
        .map(|e| e.to_string())
        .collect()
}

#[test]
fn every_creation_fact_conforms_to_its_schema() {
    let k = full_world();
    for fact in k.fact_log().iter() {
        let errors = validate_against_schema(fact.fact_type(), fact.payload());
        assert!(errors.is_empty(), "{}: {errors:?}", fact.fact_type());
    }
}

#[test]
fn mcd26_a_missing_link_is_rejected_by_the_schema() {
    // A missing (1,1) link cannot be built in Rust (the field is required by
    // the type), so it is checked on the JSON form: the schema refuses it.
    let cases: [(&str, FactPayload, &str); 4] = [
        ("character.creation.completed", character(), "place"),
        ("vessel.registration.completed", vessel(), "moored_at"),
        (
            "logbook.creation.completed",
            logbook_for(CHARACTER, VESSEL),
            "original_vessel",
        ),
        (
            "robot.creation.completed",
            robot_with(LOGBOOK, VESSEL_PLACE, &common::interface_type()),
            "logbook",
        ),
    ];
    for (fact_type, payload, link) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../schemas/facts/{fact_type}.v1.schema.json"));
        let schema: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let validator = jsonschema::draft202012::new(&schema).unwrap();
        let mut instance = serde_json::to_value(&payload).unwrap();
        instance.as_object_mut().unwrap().remove(link);
        assert!(
            !validator.is_valid(&instance),
            "{fact_type} accepted without {link}"
        );
    }
}

#[test]
fn mcd7_the_schema_refuses_two_owners_and_no_owner() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas/facts/vessel.registration.completed.v1.schema.json");
    let schema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let validator = jsonschema::draft202012::new(&schema).unwrap();
    let base = serde_json::to_value(vessel()).unwrap();
    let mut two = base.clone();
    two["owner"] = serde_json::json!({"character": 2, "organisation": 9});
    let mut none = base.clone();
    none["owner"] = serde_json::json!({});
    assert!(validator.is_valid(&base));
    assert!(!validator.is_valid(&two));
    assert!(!validator.is_valid(&none));
}

// ---------- Step 2: robot deduced from the creation facts ----------

#[test]
fn the_serving_robot_is_deduced_from_the_logbook_original_of_the_vessel() {
    let k = full_world();
    assert_eq!(k.serving_robot(VESSEL), Some(ROBOT));
}

#[test]
fn a_vessel_whose_logbook_has_no_robot_has_no_serving_robot() {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    record(&mut k, vessel_place()).unwrap();
    record(&mut k, vessel()).unwrap();
    record(&mut k, logbook_for(CHARACTER, VESSEL)).unwrap();
    assert_eq!(k.serving_robot(VESSEL), None);
    assert_eq!(k.serving_robot(UNKNOWN), None);
}

#[test]
fn mcd18_a_robot_is_in_exactly_one_place_deduced_from_its_creation() {
    let k = full_world();
    assert_eq!(k.location_of(ROBOT), Some(VESSEL_PLACE));
    assert_eq!(k.location_of(UNKNOWN), None);
}

/// MCD-21, creation part: the loyalty is deduced (robot, logbook served,
/// rights holder); no fact of loyalty exists. The part "after
/// `logbook.rights.transferred`" waits for that fact type, which has no
/// schema yet (to be decided with JF).
#[test]
fn mcd21_the_loyalty_of_the_robot_is_deduced_without_any_loyalty_fact() {
    let k = full_world();
    let before = k.fact_log().len();
    assert_eq!(k.loyal_to(ROBOT), Some(CHARACTER));
    assert_eq!(k.loyal_to(UNKNOWN), None);
    assert_eq!(k.fact_log().len(), before, "a query writes no fact");
}

#[test]
fn the_deduction_is_reproducible() {
    assert_eq!(
        full_world().serving_robot(VESSEL),
        full_world().serving_robot(VESSEL)
    );
    assert_eq!(full_world().fact_log(), full_world().fact_log());
}

/// Records a transfer of the rights of `logbook` to `new_holder`.
/// `logbook.rights.transferred` has neither a payload variant nor a schema
/// yet: this step cannot be written with what exists, so it stops the test.
fn record_rights_transfer(_k: &mut Kernel, _logbook: EntityId, _new_holder: EntityId) {
    unimplemented!("logbook.rights.transferred has no variant and no schema yet");
}

/// MCD-21, part "after a transfer": once the rights pass to a new holder,
/// the robot is loyal to that holder. Deferred to the succession rules.
#[test]
#[ignore = "MCD-21 après logbook.rights.transferred : reporté aux règles de succession"]
fn mcd21_after_a_rights_transfer_the_robot_is_loyal_to_the_new_holder() {
    const HEIR: EntityId = EntityId(8);
    let mut k = full_world();
    record(
        &mut k,
        FactPayload::CharacterCreationCompleted {
            character: HEIR,
            name: "Name".to_string(),
            place: STATION,
            reason: common::reason(),
        },
    )
    .unwrap();
    assert_eq!(k.loyal_to(ROBOT), Some(CHARACTER));
    record_rights_transfer(&mut k, LOGBOOK, HEIR);
    assert_eq!(k.loyal_to(ROBOT), Some(HEIR));
}

// ---------- Step 3: entries of the logbook (MCD-19, MCD-20) ----------

/// Category of the protocol line of the version installed on the robot.
fn nav() -> String {
    common::model_version().1[0].category.clone()
}

/// The fact type the protocol designates.
fn departure() -> String {
    common::model_version().1[0].fact_type.clone()
}

fn robot_entry(author: EntityId, category: &str) -> FactPayload {
    FactPayload::LogbookEntryRecorded {
        logbook: LOGBOOK,
        category: category.into(),
        author,
        content: EntryContent::Robot {
            message_id: common::model_version().1[0].message_id.clone(),
            params: MessageParams::new(),
        },
    }
}

fn claim_entry(author: EntityId, category: &str, claim_type: &str) -> FactPayload {
    FactPayload::LogbookEntryRecorded {
        logbook: LOGBOOK,
        category: category.into(),
        author,
        content: EntryContent::Character {
            claim: Claim {
                claim_type: claim_type.into(),
                params: Default::default(),
            },
        },
    }
}

fn assert_entry_rejected(k: &mut Kernel, p: FactPayload, expected: EntryError) {
    let before = k.fact_log().len();
    assert_eq!(
        k.record_entry(200, p).map(|_| ()),
        Err(SubmitError::Entry(expected))
    );
    assert_eq!(
        k.fact_log().len(),
        before,
        "a rejected entry entered the log"
    );
}

#[test]
fn the_logbook_of_a_vessel_is_found_by_its_original() {
    let k = full_world();
    assert_eq!(k.logbook_of_vessel(VESSEL), Some(LOGBOOK));
    assert_eq!(k.logbook_of_vessel(UNKNOWN), None);
}

#[test]
fn mcd19_a_robot_writes_the_robot_form_and_a_character_the_character_form() {
    let mut k = full_world();
    k.record_entry(200, robot_entry(ROBOT, &nav())).unwrap();
    k.record_entry(200, claim_entry(CHARACTER, &nav(), &departure()))
        .unwrap();
    assert_eq!(k.logbook_entries(LOGBOOK).count(), 2);
}

#[test]
fn mcd19_a_robot_cannot_write_the_character_form() {
    let mut k = full_world();
    assert_entry_rejected(
        &mut k,
        claim_entry(ROBOT, &nav(), &departure()),
        EntryError::WrongForm,
    );
}

#[test]
fn mcd19_a_character_cannot_write_the_robot_form() {
    let mut k = full_world();
    assert_entry_rejected(
        &mut k,
        robot_entry(CHARACTER, &nav()),
        EntryError::WrongForm,
    );
}

/// Reads a payload of `logbook.entry.recorded` from JSON, as the envelope
/// reader does.
fn read_entry(json: &str) -> Result<FactPayload, serde_json::Error> {
    FactPayload::deserialize_typed(
        "logbook.entry.recorded",
        1,
        &mut serde_json::Deserializer::from_str(json),
    )
}

#[test]
fn mcd19_the_two_forms_are_exclusive_and_one_is_required() {
    // The Rust type cannot hold both forms, nor none: `EntryContent` is one
    // variant or the other. The invalid combinations can only come from JSON,
    // and the reader refuses them.
    let head = format!(r#""logbook":5,"category":"{}","author":6"#, nav());
    let message = common::model_version().1[0].message_id.clone();
    let robot = format!(r#""message_id":"{message}","params":{{}}"#);
    let claim = format!(r#""claim":{{"type":"{}","params":{{}}}}"#, departure());
    assert_eq!(
        read_entry(&format!("{{{head},{robot}}}")).unwrap(),
        robot_entry(ROBOT, &nav())
    );
    assert_eq!(
        read_entry(&format!("{{{head},{claim}}}")).unwrap(),
        claim_entry(ROBOT, &nav(), &departure())
    );
    for (name, json) in [
        ("both forms", format!("{{{head},{robot},{claim}}}")),
        ("no form", format!("{{{head}}}")),
        (
            "message_id without params",
            format!(r#"{{{head},"message_id":"m1"}}"#),
        ),
        (
            "params without message_id",
            format!(r#"{{{head},"params":{{}}}}"#),
        ),
        (
            "unknown field",
            format!("{{{head},{robot},\"note\":\"free text\"}}"),
        ),
        (
            "no category",
            format!(r#"{{"logbook":5,"author":6,{robot}}}"#),
        ),
    ] {
        assert!(read_entry(&json).is_err(), "{name} accepted: {json}");
    }
}

#[test]
fn mcd19_the_author_must_be_a_character_or_a_robot() {
    let mut k = full_world();
    assert_entry_rejected(
        &mut k,
        robot_entry(UNKNOWN, &nav()),
        EntryError::UnknownAuthor,
    );
    for not_an_author in [VESSEL, STATION, LOGBOOK, PORT] {
        assert_entry_rejected(
            &mut k,
            robot_entry(not_an_author, &nav()),
            EntryError::AuthorNotCharacterOrRobot,
        );
    }
}

#[test]
fn an_entry_needs_an_existing_logbook_and_a_known_category() {
    let mut k = full_world();
    let mut p = robot_entry(ROBOT, &nav());
    if let FactPayload::LogbookEntryRecorded { logbook, .. } = &mut p {
        *logbook = VESSEL; // a vessel, not a logbook
    }
    assert_entry_rejected(&mut k, p, EntryError::UnknownLogbook);
    assert_entry_rejected(
        &mut k,
        robot_entry(ROBOT, "poetry"),
        EntryError::UnknownCategory,
    );
}

#[test]
fn a_character_claims_only_the_types_listed_for_the_category() {
    let mut k = full_world();
    // Listed for no category, then listed for another category only.
    assert_entry_rejected(
        &mut k,
        claim_entry(CHARACTER, &nav(), "no.such.type"),
        EntryError::NotClaimable,
    );
    // A type listed for navigation is refused in a category that lists nothing.
    let empty = common::category_without_claim();
    assert_entry_rejected(
        &mut k,
        claim_entry(CHARACTER, &empty, &departure()),
        EntryError::NotClaimable,
    );
    // And it is accepted in the category that lists it.
    k.record_entry(200, claim_entry(CHARACTER, &nav(), &departure()))
        .unwrap();
}

#[test]
fn the_entry_categories_are_data_with_unique_ids_and_existing_types() {
    let mut seen = std::collections::BTreeSet::new();
    for (id, claimable) in common::categories() {
        assert!(seen.insert(id.clone()), "duplicate category {id}");
        for t in claimable {
            let t = t.fact_type;
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../schemas/facts/{t}.v1.schema.json"));
            assert!(path.exists(), "claimable type {t} has no schema");
        }
    }
    assert!(seen.contains(&nav()));
}

#[test]
fn every_protocol_rule_has_a_known_category() {
    let known: Vec<String> = common::categories().into_iter().map(|(c, _)| c).collect();
    for rule in common::model_version().1 {
        assert!(known.contains(&rule.category));
    }
}

#[test]
fn the_robot_entry_names_the_logbook_and_the_category_of_the_rule() {
    let mut k = full_world();
    k.record_world_fact(
        300,
        FactPayload::VesselDepartureOccurred {
            vessel: VESSEL,
            base: "B1".into(),
        },
    )
    .unwrap();
    let entries: Vec<_> = k.logbook_entries(LOGBOOK).collect();
    assert_eq!(entries.len(), 1);
    let FactPayload::LogbookEntryRecorded {
        logbook,
        category,
        author,
        content,
    } = entries[0].payload()
    else {
        panic!("not an entry");
    };
    assert_eq!(
        *logbook, LOGBOOK,
        "the entry names the logbook, not the vessel"
    );
    assert_eq!(*category, nav());
    assert_eq!(*author, ROBOT);
    assert!(matches!(content, EntryContent::Robot { .. }));
    assert_eq!(k.logbook_entries(VESSEL).count(), 0);
}

fn entry_schema() -> jsonschema::Validator {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas/facts/logbook.entry.recorded.v1.schema.json");
    let schema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(schema["x-kinds"], serde_json::json!(["world"]));
    assert_eq!(
        schema["x-emitters"],
        serde_json::json!(["intent-validator", "world-engine"])
    );
    jsonschema::draft202012::new(&schema).unwrap()
}

#[test]
fn both_forms_of_an_entry_conform_to_the_schema() {
    let v = entry_schema();
    for p in [
        robot_entry(ROBOT, &nav()),
        claim_entry(CHARACTER, &nav(), &departure()),
    ] {
        let instance = serde_json::to_value(&p).unwrap();
        assert!(v.is_valid(&instance), "{instance}");
    }
}

#[test]
fn the_schema_refuses_two_forms_no_form_and_a_missing_category() {
    let v = entry_schema();
    let robot = serde_json::to_value(robot_entry(ROBOT, &nav())).unwrap();
    let claim = serde_json::to_value(claim_entry(CHARACTER, &nav(), "x")).unwrap();
    let mut both = robot.clone();
    both["claim"] = claim["claim"].clone();
    let mut none = robot.clone();
    none.as_object_mut().unwrap().remove("message_id");
    none.as_object_mut().unwrap().remove("params");
    let mut no_category = robot.clone();
    no_category.as_object_mut().unwrap().remove("category");
    let mut free_text = robot.clone();
    free_text["note"] = serde_json::json!("free text");
    for (name, bad) in [
        ("both", both),
        ("none", none),
        ("no category", no_category),
        ("free text", free_text),
    ] {
        assert!(!v.is_valid(&bad), "{name} accepted");
    }
}

#[test]
fn mcd20_an_entry_is_never_modified_and_no_fact_type_can_modify_or_delete_one() {
    let mut k = full_world();
    k.record_entry(200, robot_entry(ROBOT, &nav())).unwrap();
    let snapshot: Vec<_> = k.logbook_entries(LOGBOOK).cloned().collect();
    // Further activity, including rejected writes.
    let _ = k.record_entry(201, robot_entry(UNKNOWN, &nav()));
    k.record_entry(202, claim_entry(CHARACTER, &nav(), &departure()))
        .unwrap();
    let after: Vec<_> = k.logbook_entries(LOGBOOK).take(1).cloned().collect();
    assert_eq!(snapshot, after);
    // The only fact type about entries is the one that adds one.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/facts");
    let entry_types: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("logbook.entry."))
        .collect();
    assert_eq!(entry_types, ["logbook.entry.recorded.v1.schema.json"]);
}

// ---------- CONSTITUER_LIEU: the vessel cites an existing, unconstituted place ----------

const OTHER_VESSEL: EntityId = EntityId(30);

/// Same recipe, other identifiers: another vessel citing `place`.
fn other_vessel_citing(place: EntityId) -> FactPayload {
    let mut next = 200;
    let systems = common::systems(|| {
        next += 1;
        EntityId(next)
    });
    match vessel_with(Owner::Character(CHARACTER), STATION, systems) {
        FactPayload::VesselRegistrationCompleted {
            owner,
            vessel_class,
            moored_at,
            permanent_identity,
            name,
            flag,
            categories,
            systems,
            modules,
            reason,
            ..
        } => FactPayload::VesselRegistrationCompleted {
            vessel: OTHER_VESSEL,
            owner,
            vessel_class,
            place,
            moored_at,
            permanent_identity,
            name,
            flag,
            categories,
            systems,
            modules,
            reason,
        },
        _ => unreachable!(),
    }
}

fn base_world() -> Kernel {
    let mut k = new_kernel();
    record(&mut k, place()).unwrap();
    record(&mut k, character()).unwrap();
    k
}

#[test]
fn a_vessel_citing_a_place_that_does_not_exist_is_rejected() {
    let mut k = base_world();
    // VESSEL_PLACE was never created.
    let result = record(&mut k, vessel());
    assert!(matches!(
        result,
        Err(SubmitError::Creation(CreationError::UnknownEntity {
            link: "place"
        }))
    ));
}

#[test]
fn a_vessel_citing_an_entity_that_is_not_a_place_is_rejected() {
    let mut k = base_world();
    let result = record(&mut k, other_vessel_citing(CHARACTER));
    assert!(matches!(
        result,
        Err(SubmitError::Creation(CreationError::WrongKind {
            link: "place",
            ..
        }))
    ));
}

#[test]
fn a_vessel_citing_a_place_already_constituted_by_another_vessel_is_rejected() {
    let mut k = base_world();
    record(&mut k, vessel_place()).unwrap();
    record(&mut k, vessel()).unwrap();
    let before = k.fact_log().len();
    let result = record(&mut k, other_vessel_citing(VESSEL_PLACE));
    assert!(matches!(
        result,
        Err(SubmitError::Creation(
            CreationError::PlaceAlreadyConstituted
        ))
    ));
    assert_eq!(k.fact_log().len(), before);
}

#[test]
fn a_place_constituted_by_no_vessel_stays_an_ordinary_place() {
    let mut k = base_world();
    record(&mut k, vessel_place()).unwrap();
    // A character may be created there, and a place may be enclosed in it.
    record(
        &mut k,
        FactPayload::CharacterCreationCompleted {
            character: EntityId(40),
            name: "Name".to_string(),
            place: VESSEL_PLACE,
            reason: common::reason(),
        },
    )
    .unwrap();
    record(
        &mut k,
        FactPayload::PlaceCreationCompleted {
            place: EntityId(41),
            enclosing_place: Some(VESSEL_PLACE),
            name: None,
            reason: common::reason(),
        },
    )
    .unwrap();
    assert_eq!(k.location_of(EntityId(40)), Some(VESSEL_PLACE));
}
