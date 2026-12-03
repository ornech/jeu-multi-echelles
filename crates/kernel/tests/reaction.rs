//! Reaction of the robot to a departure (moved out of the kernel unit tests:
//! they need the catalogue of the test data, read by `common`).

mod common;

use kernel::{
    EntityId, EntryContent, Fact, FactLogError, FactPayload, Kernel, MessageParams, Owner,
    SubmitError,
};

const STATION: EntityId = EntityId(1);
const VESSEL: EntityId = EntityId(3);
const LOGBOOK: EntityId = EntityId(5);
const OTHER_LOGBOOK: EntityId = EntityId(15);
const OTHER_VESSEL: EntityId = EntityId(13);
const ROBOT: EntityId = EntityId(6);
const OTHER_ROBOT: EntityId = EntityId(16);

fn departure(vessel: EntityId) -> FactPayload {
    FactPayload::VesselDepartureOccurred {
        vessel,
        base: String::from("B1"),
    }
}

/// Creation facts of one vessel: character `character`, vessel `vessel`
/// (its place `vessel + 1`, systems from `vessel * 100`), logbook
/// `logbook` placed in it; the robot `robot` serves `served` if given.
fn add_vessel(
    kernel: &mut Kernel,
    character: u64,
    vessel: EntityId,
    logbook: u64,
    robot: Option<(EntityId, EntityId)>,
) {
    let reason = common::reason;
    let mut next = vessel.0 * 100;
    let systems = common::systems(|| {
        next += 1;
        EntityId(next)
    });
    let facts = [
        FactPayload::CharacterCreationCompleted {
            character: EntityId(character),
            name: "Name".to_string(),
            place: STATION,
            reason: reason(),
        },
        FactPayload::PlaceCreationCompleted {
            place: EntityId(vessel.0 + 1),
            enclosing_place: None,
            name: None,
            reason: reason(),
            docks: None,
        },
        FactPayload::VesselRegistrationCompleted {
            vessel,
            owner: Owner::Character(EntityId(character)),
            vessel_class: common::vessel_class().0,
            place: EntityId(vessel.0 + 1),
            moored_at: STATION,
            permanent_identity: format!("PI-{}", vessel.0),
            name: String::from("Aube"),
            flag: String::from("reference_flag"),
            systems,
            categories: common::vessel_class().1,
            modules: Vec::new(),
            reason: reason(),
            dock: None,
        },
        FactPayload::LogbookCreationCompleted {
            logbook: EntityId(logbook),
            rights_holder: EntityId(character),
            original_vessel: vessel,
            reason: reason(),
        },
    ];
    for fact in facts {
        kernel.record_world_fact(1, fact).unwrap();
    }
    if let Some((robot, served)) = robot {
        kernel
            .record_world_fact(
                1,
                FactPayload::RobotCreationCompleted {
                    robot,
                    logbook: served,
                    place: EntityId(vessel.0 + 1),
                    interface_port: EntityId(robot.0 + 1000),
                    interface_type: common::interface_type(),
                    model_version: common::model_version().0,
                    reason: reason(),
                },
            )
            .unwrap();
    }
}

/// Catalogue, station, then vessel `VESSEL` (logbook 5) served by `ROBOT`.
fn kernel_with_robot() -> Kernel {
    let mut kernel = common::kernel_with_catalog();
    kernel
        .record_world_fact(
            1,
            FactPayload::PlaceCreationCompleted {
                place: STATION,
                enclosing_place: None,
                name: None,
                reason: common::reason(),
                docks: None,
            },
        )
        .unwrap();
    add_vessel(&mut kernel, 2, VESSEL, 5, Some((ROBOT, EntityId(5))));
    kernel
}

#[test]
fn the_world_engine_records_a_departure_without_executor() {
    let mut kernel = Kernel::new("r1");
    let fact = kernel.record_world_fact(100, departure(VESSEL)).unwrap();
    assert_eq!(fact.fact_type(), "vessel.departure.occurred");
    assert_eq!(fact.executor(), None);
}

// MM-4: the kernel refuses a fact whose emitter is not the one its type declares.
#[test]
fn a_world_fact_call_cannot_write_a_fact_of_another_emitter() {
    let mut kernel = Kernel::new("r1");
    let line = common::model_version().1.remove(0);
    let payload = FactPayload::LogbookEntryRecorded {
        logbook: EntityId(5),
        category: line.category,
        author: ROBOT,
        content: EntryContent::Robot {
            message_id: line.message_id,
            params: MessageParams::new(),
        },
    };
    assert_eq!(
        kernel.record_world_fact(100, payload),
        Err(SubmitError::EmitterNotAllowed)
    );
    assert!(kernel.fact_log().is_empty());
}

#[test]
fn the_robot_records_a_departure_with_its_identity_parameters_and_cause() {
    let mut kernel = kernel_with_robot();
    let line = common::model_version().1.remove(0);
    let departure_id = kernel
        .record_world_fact(100, departure(VESSEL))
        .unwrap()
        .id()
        .to_string();
    let entries: Vec<&Fact> = kernel.logbook_entries(LOGBOOK).collect();
    assert_eq!(entries.len(), 1);
    let entry = entries[0];
    assert_eq!(entry.fact_type(), "logbook.entry.recorded");
    assert_eq!(entry.executor(), Some(ROBOT));
    assert_eq!(entry.causation(), Some(departure_id.as_str()));
    let FactPayload::LogbookEntryRecorded {
        logbook,
        category,
        author,
        content,
    } = entry.payload()
    else {
        panic!("not a logbook entry");
    };
    assert_eq!(*logbook, LOGBOOK);
    assert_eq!(*category, line.category);
    assert_eq!(*author, ROBOT);
    let EntryContent::Robot { message_id, params } = content else {
        panic!("a robot writes the robot form");
    };
    assert_eq!(*message_id, line.message_id);
    assert_eq!(params.get("base").map(String::as_str), Some("B1"));
    assert_eq!(params.get("tick").map(String::as_str), Some("100"));
}

#[test]
fn a_vessel_whose_logbook_has_no_robot_records_nothing() {
    let mut kernel = kernel_with_robot();
    add_vessel(&mut kernel, 12, OTHER_VESSEL, 15, None);
    kernel
        .record_world_fact(100, departure(OTHER_VESSEL))
        .unwrap();
    assert_eq!(kernel.logbook_entries(OTHER_LOGBOOK).count(), 0);
    assert_eq!(kernel.logbook_entries(LOGBOOK).count(), 0);
}

#[test]
fn a_robot_serving_another_logbook_does_not_record() {
    let mut kernel = kernel_with_robot();
    // OTHER_VESSEL holds logbook 15; its robot serves logbook 5 (not 15).
    add_vessel(
        &mut kernel,
        12,
        OTHER_VESSEL,
        15,
        Some((OTHER_ROBOT, EntityId(5))),
    );
    kernel
        .record_world_fact(100, departure(OTHER_VESSEL))
        .unwrap();
    assert_eq!(kernel.logbook_entries(OTHER_LOGBOOK).count(), 0);
}

#[test]
fn the_logbook_is_per_vessel() {
    let mut kernel = kernel_with_robot();
    add_vessel(
        &mut kernel,
        12,
        OTHER_VESSEL,
        15,
        Some((OTHER_ROBOT, EntityId(15))),
    );
    kernel.record_world_fact(1, departure(VESSEL)).unwrap();
    kernel
        .record_world_fact(1, departure(OTHER_VESSEL))
        .unwrap();
    kernel.record_world_fact(2, departure(VESSEL)).unwrap();
    assert_eq!(kernel.logbook_entries(LOGBOOK).count(), 2);
    assert_eq!(kernel.logbook_entries(OTHER_LOGBOOK).count(), 1);
}

#[test]
fn a_tick_going_backwards_surfaces_the_log_error() {
    let mut kernel = kernel_with_robot();
    kernel.record_world_fact(5, departure(VESSEL)).unwrap();
    let before = kernel.fact_log().len();
    let result = kernel.record_world_fact(4, departure(VESSEL));
    assert_eq!(
        result,
        Err(SubmitError::Log(FactLogError::TickWentBackwards {
            last: 5,
            given: 4
        }))
    );
    assert_eq!(kernel.fact_log().len(), before);
}

#[test]
fn same_facts_give_the_same_log() {
    let run = || {
        let mut kernel = kernel_with_robot();
        kernel.record_world_fact(1, departure(VESSEL)).unwrap();
        kernel.record_world_fact(1, departure(VESSEL)).unwrap();
        kernel
    };
    assert_eq!(run().fact_log(), run().fact_log());
}
