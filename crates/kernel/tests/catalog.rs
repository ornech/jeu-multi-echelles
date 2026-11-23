//! The catalogue read from the fact log: rejection rules of the definition
//! facts (C2, C10), creation facts that cite what is not defined (C4),
//! robot versions (C8), replay (C1) and reproducibility.

mod common;

use kernel::{
    DefinitionError, EntityId, EntryContent, FactPayload, Kernel, Owner, PlannedEquipment,
    PlannedSystem, SubmitError,
};

const STATION: EntityId = EntityId(1);
const CHARACTER: EntityId = EntityId(2);
const VESSEL: EntityId = EntityId(3);
const VESSEL_PLACE: EntityId = EntityId(4);
const LOGBOOK: EntityId = EntityId(5);
const ROBOT: EntityId = EntityId(6);
const PORT: EntityId = EntityId(7);
const TICK: u64 = 10;

fn robot_model() -> String {
    common::definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::RobotModelDefined { robot_model, .. } => Some(robot_model),
            _ => None,
        })
        .expect("the catalogue defines a robot model")
}

fn vessel_with(vessel_type: String, systems: Vec<kernel::SystemSpec>) -> FactPayload {
    FactPayload::VesselRegistrationCompleted {
        vessel: VESSEL,
        owner: Owner::Character(CHARACTER),
        vessel_type,
        place: VESSEL_PLACE,
        moored_at: STATION,
        permanent_identity: "PI-0001".into(),
        name: "Aube".into(),
        flag: "reference_flag".into(),
        systems,
        reason: common::reason(),
    }
}

fn systems() -> Vec<kernel::SystemSpec> {
    let mut next = 100;
    common::systems(|| {
        next += 1;
        EntityId(next)
    })
}

fn robot_with(model_version: String) -> FactPayload {
    FactPayload::RobotCreationCompleted {
        robot: ROBOT,
        logbook: LOGBOOK,
        place: VESSEL_PLACE,
        interface_port: PORT,
        interface_type: common::interface_type(),
        model_version,
        reason: common::reason(),
    }
}

/// The creation facts, in the order of the decision, each with its payload.
fn world_facts() -> Vec<FactPayload> {
    vec![
        FactPayload::PlaceCreationCompleted {
            place: STATION,
            enclosing_place: None,
            name: None,
            reason: common::reason(),
        },
        FactPayload::CharacterCreationCompleted {
            character: CHARACTER,
            name: "Name".to_string(),
            place: STATION,
            reason: common::reason(),
        },
        FactPayload::PlaceCreationCompleted {
            place: VESSEL_PLACE,
            enclosing_place: None,
            name: None,
            reason: common::reason(),
        },
        vessel_with(common::vessel_type().0, systems()),
        FactPayload::LogbookCreationCompleted {
            logbook: LOGBOOK,
            rights_holder: CHARACTER,
            original_vessel: VESSEL,
            reason: common::reason(),
        },
        robot_with(common::model_version().0),
    ]
}

fn world() -> Kernel {
    let mut k = common::kernel_with_catalog();
    for p in world_facts() {
        k.record_world_fact(TICK, p).expect("creation accepted");
    }
    k
}

fn define(k: &mut Kernel, p: FactPayload) -> Result<(), SubmitError> {
    k.record_world_fact(TICK, p).map(|_| ())
}

fn departure() -> FactPayload {
    FactPayload::VesselDepartureOccurred {
        vessel: VESSEL,
        base: "B1".into(),
    }
}

fn robot_entries(k: &Kernel) -> usize {
    k.logbook_entries(LOGBOOK)
        .filter(|f| {
            matches!(
                f.payload(),
                FactPayload::LogbookEntryRecorded {
                    content: EntryContent::Robot { .. },
                    ..
                }
            )
        })
        .count()
}

fn version_defined(model: String, id: &str, protocol: Vec<kernel::ProtocolLine>) -> FactPayload {
    FactPayload::RobotModelVersionDefined {
        robot_model: model,
        model_version: id.into(),
        version_number: 2,
        protocol,
        reason: common::reason(),
    }
}

// ---------- C1: replay and reproducibility ----------

#[test]
fn c1_replaying_the_log_gives_the_same_catalogue_and_ids() {
    let first = world();
    let mut second = Kernel::new("r1");
    for fact in first.fact_log().iter() {
        second
            .record_world_fact(fact.tick(), fact.payload().clone())
            .expect("replay accepted");
    }
    let ids =
        |k: &Kernel| -> Vec<String> { k.fact_log().iter().map(|f| f.id().to_string()).collect() };
    assert_eq!(ids(&first), ids(&second));
    // The rebuilt catalogue behaves the same: the robot reacts alike.
    let (mut a, mut b) = (first, second);
    a.record_world_fact(TICK + 1, departure()).unwrap();
    b.record_world_fact(TICK + 1, departure()).unwrap();
    assert_eq!(robot_entries(&a), 1);
    assert_eq!(robot_entries(&a), robot_entries(&b));
}

#[test]
fn c1_same_input_same_log() {
    let ids =
        |k: &Kernel| -> Vec<String> { k.fact_log().iter().map(|f| f.id().to_string()).collect() };
    assert_eq!(ids(&world()), ids(&world()));
}

// ---------- C2: a definition is made once ----------

#[test]
fn c2_defining_twice_is_refused_for_every_definition() {
    for payload in common::definitions() {
        let mut k = common::kernel_with_catalog();
        let before = k.fact_log().len();
        let result = define(&mut k, payload);
        assert_eq!(
            result,
            Err(SubmitError::Definition(DefinitionError::AlreadyDefined))
        );
        assert_eq!(k.fact_log().len(), before);
    }
}

#[test]
fn definition_citing_an_undefined_reason_is_refused() {
    let mut k = common::kernel_with_catalog();
    let p = FactPayload::InterfaceTypeDefined {
        interface_type: "new_type".into(),
        designation: "new_type".into(),
        reason: "undefined_reason".into(),
    };
    assert_eq!(
        define(&mut k, p),
        Err(SubmitError::Definition(DefinitionError::UnknownReason))
    );
}

#[test]
fn a_mine_model_citing_an_undefined_drill_model_is_refused() {
    let mut k = common::kernel_with_catalog();
    let p = FactPayload::MineModelDefined {
        mine_model: "new_mine".into(),
        designation: "new_mine".into(),
        drill_model: "undefined_drill".into(),
        stock_days: 1,
        reason: common::reason(),
    };
    assert_eq!(
        define(&mut k, p),
        Err(SubmitError::Definition(DefinitionError::UnknownDrillModel))
    );
}

// ---------- C4 and creation facts that cite what is not defined ----------

fn assert_creation_refused(k: &mut Kernel, p: FactPayload) {
    let before = k.fact_log().len();
    let result = k.record_world_fact(TICK, p);
    assert!(
        matches!(result, Err(SubmitError::Creation(_))),
        "expected a creation rejection, got {result:?}"
    );
    assert_eq!(k.fact_log().len(), before);
}

fn with_places() -> Kernel {
    let mut k = common::kernel_with_catalog();
    for p in world_facts().into_iter().take(2) {
        k.record_world_fact(TICK, p).unwrap();
    }
    k
}

#[test]
fn c4_creation_citing_an_undefined_vessel_type_is_refused() {
    let mut k = with_places();
    assert_creation_refused(&mut k, vessel_with("undefined_type".into(), systems()));
}

#[test]
fn creation_citing_an_undefined_equipment_model_is_refused() {
    let mut k = with_places();
    let mut systems = systems();
    systems[0].components[0].equipment_model = "undefined_model".into();
    assert_creation_refused(&mut k, vessel_with(common::vessel_type().0, systems));
}

#[test]
fn creation_citing_an_undefined_model_version_is_refused() {
    let mut k = common::kernel_with_catalog();
    for p in world_facts().into_iter().take(4) {
        k.record_world_fact(TICK, p).unwrap();
    }
    assert_creation_refused(&mut k, robot_with("undefined_version".into()));
}

#[test]
fn creation_before_the_catalogue_is_refused() {
    let mut k = Kernel::new("r1");
    assert_creation_refused(&mut k, world_facts().remove(0));
}

// ---------- C10: category of the model and of the planned system ----------

#[test]
fn c10_equipment_in_a_system_of_another_category_is_refused() {
    let mut k = common::kernel_with_catalog();
    let (_, planned) = common::vessel_type();
    let other = planned
        .iter()
        .map(|s| s.category.clone())
        .find(|c| *c != planned[0].category)
        .expect("two categories of system");
    let p = FactPayload::VesselTypeDefined {
        vessel_type: "other_type".into(),
        designation: "other_type".into(),
        planned_systems: vec![PlannedSystem {
            category: other,
            equipment: planned[0].equipment.clone(),
        }],
        reason: common::reason(),
    };
    assert_eq!(
        define(&mut k, p),
        Err(SubmitError::Definition(DefinitionError::CategoryMismatch))
    );
}

#[test]
fn vessel_type_with_an_undefined_equipment_model_is_refused() {
    let mut k = common::kernel_with_catalog();
    let (_, planned) = common::vessel_type();
    let p = FactPayload::VesselTypeDefined {
        vessel_type: "other_type".into(),
        designation: "other_type".into(),
        planned_systems: vec![PlannedSystem {
            category: planned[0].category.clone(),
            equipment: vec![PlannedEquipment {
                equipment_model: "undefined_model".into(),
                quantity: 1,
            }],
        }],
        reason: common::reason(),
    };
    assert_eq!(
        define(&mut k, p),
        Err(SubmitError::Definition(
            DefinitionError::UnknownEquipmentModel
        ))
    );
}

// ---------- C8: a new version changes nothing until it is installed ----------

#[test]
fn c8_a_new_version_applies_only_once_installed() {
    let mut k = world();
    // Version 2: an empty protocol (the robot would no longer react).
    define(&mut k, version_defined(robot_model(), "v2", Vec::new())).unwrap();
    k.record_world_fact(TICK + 1, departure()).unwrap();
    assert_eq!(
        robot_entries(&k),
        1,
        "the robot keeps its installed version"
    );

    k.record_world_fact(
        TICK + 2,
        FactPayload::RobotModelVersionInstalled {
            robot: ROBOT,
            model_version: "v2".into(),
        },
    )
    .unwrap();
    k.record_world_fact(TICK + 3, departure()).unwrap();
    assert_eq!(robot_entries(&k), 1, "the installed version has no rule");
}

#[test]
fn installing_a_version_of_another_model_is_refused() {
    let mut k = world();
    define(
        &mut k,
        FactPayload::RobotModelDefined {
            robot_model: "other_model".into(),
            designation: "other_model".into(),
            reason: common::reason(),
        },
    )
    .unwrap();
    define(
        &mut k,
        version_defined("other_model".into(), "o1", Vec::new()),
    )
    .unwrap();
    let result = define(
        &mut k,
        FactPayload::RobotModelVersionInstalled {
            robot: ROBOT,
            model_version: "o1".into(),
        },
    );
    assert_eq!(
        result,
        Err(SubmitError::Definition(DefinitionError::ModelMismatch))
    );
}

#[test]
fn installing_an_undefined_version_or_on_a_non_robot_is_refused() {
    let mut k = world();
    let undefined = FactPayload::RobotModelVersionInstalled {
        robot: ROBOT,
        model_version: "undefined_version".into(),
    };
    assert_eq!(
        define(&mut k, undefined),
        Err(SubmitError::Definition(
            DefinitionError::UnknownModelVersion
        ))
    );
    let not_a_robot = FactPayload::RobotModelVersionInstalled {
        robot: VESSEL,
        model_version: common::model_version().0,
    };
    assert_eq!(
        define(&mut k, not_a_robot),
        Err(SubmitError::Definition(DefinitionError::UnknownRobot))
    );
}

#[test]
fn a_version_of_an_undefined_robot_model_is_refused() {
    let mut k = common::kernel_with_catalog();
    let p = version_defined("undefined_model".into(), "v9", Vec::new());
    assert_eq!(
        define(&mut k, p),
        Err(SubmitError::Definition(DefinitionError::UnknownRobotModel))
    );
}
