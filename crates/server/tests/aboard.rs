//! What a character perceives of its vessel, sent at each tick (`specs/noyau/bord-du-vaisseau.md`):
//! BV-T01 and BV-T02, and the crew entries of `specs/noyau/marche-de-l-equipage.md` (MQ-T01), on
//! the starting world. No room, genre nor class is named: all come from the loaded data.

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::{crews, root, starting_room, world};
use common::{ACCOUNT, Probe, open, world_rig_timed};
use kernel::{EntityId, RoomOf};
use protocol::message::{AboardState, ServerMessage};

fn rig_for(character: EntityId) -> common::WorldRig {
    let probe = Probe {
        kernel: Arc::new(Mutex::new(world().kernel.clone())),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(Some(HashMap::from([(
            ACCOUNT.to_string(),
            character.0,
        )])))),
        pause: Duration::ZERO,
    };
    world_rig_timed(probe, world().time)
}

fn schema(path: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(root().join(path)).expect("the schema"))
        .expect("a schema")
}

/// BV-T01 (3.1, 3.2, BV-I4): a crew member gets its room, the plan of its vessel and every other
/// member of its crew in its room, by name, following the schemas, without any identifier.
#[test]
fn bv_t01_a_crew_member_perceives_its_vessel_and_crew() {
    let crews = crews();
    let (character, vessel) = crews.players[0];
    let rig = rig_for(character);
    let client = open(&rig.server, 1);
    let message = client.conn.aboard(5).expect("a message");
    let ServerMessage::Aboard {
        tick,
        state,
        access,
        plan,
        me,
        crew,
        ramp,
        cargo,
        ..
    } = &message
    else {
        panic!("an aboard message");
    };
    assert_eq!((*tick, *state), (5, AboardState::Aboard));
    // B5 (R3): the ramp state of the vessel is the world's own (closed in the starting world).
    assert_eq!(*ramp, world().kernel.ramp_state(vessel));
    // B5 (R12): each container carries the slot and lock state the world holds for it.
    for container in cargo {
        let id = EntityId(container.id);
        assert_eq!(container.slot, world().kernel.container_slot(id).unwrap_or(0));
        assert_eq!(container.locked, world().kernel.container_locked(id));
    }
    assert!(access.is_some());
    let plan_of_class = &crews.plans[&vessel];
    let start = starting_room(plan_of_class, &crews.starting_genre);
    assert_eq!(
        me.as_ref().and_then(|m| m.room.clone()),
        Some(start.clone())
    );
    let plan = plan.as_ref().expect("a plan");
    // The plan of the vessel as its sheet gives it: the rooms of the systems it carries.
    let sheet = world().kernel.vessel_view(character).expect("a sheet");
    assert_eq!(plan.pieces.len(), sheet.plan.pieces.len());
    assert_eq!(plan.doors.len(), sheet.plan.doors.len());
    // PE-T04 (`specs/noyau/porte-exterieure.md`, 2.2): the exterior doors of the view.
    let exits: Vec<(String, [u64; 4])> = sheet
        .plan
        .exterior_doors
        .iter()
        .map(|door| (door.piece.clone(), door.rect))
        .collect();
    let sent: Vec<(String, [u64; 4])> = plan
        .exterior_doors
        .iter()
        .map(|door| (door.piece.clone(), door.rect))
        .collect();
    assert_eq!(sent, exits);
    // The others stand where the kernel puts them at that tick: their routine rooms.
    let mut expected: Vec<Option<String>> = crews
        .members
        .iter()
        .filter(|(c, v)| *v == vessel && *c != character)
        .map(|(c, _)| match world().kernel.room_of(*c) {
            RoomOf::InRoom { room, .. } => Some(room),
            _ => None,
        })
        .collect();
    let mut received: Vec<Option<String>> = crew.iter().map(|m| m.room.clone()).collect();
    expected.sort();
    received.sort();
    assert_eq!(received, expected);
    let value = serde_json::to_value(&message).expect("serialised");
    let aboard = jsonschema::draft202012::new(&schema("schemas/protocol/aboard.schema.json"))
        .expect("a valid schema");
    assert!(aboard.is_valid(&value), "{value}");
    let mut plan_schema = schema("schemas/views/vessel.schema.json");
    plan_schema["$ref"] = serde_json::json!("#/$defs/plan");
    for key in ["properties", "required", "additionalProperties", "type"] {
        plan_schema.as_object_mut().expect("an object").remove(key);
    }
    let plan_check = jsonschema::draft202012::new(&plan_schema).expect("a valid schema");
    assert!(plan_check.is_valid(&value["plan"]), "{}", value["plan"]);
    let text = value.to_string();
    for id in [character.0, vessel.0] {
        assert!(!text.contains(&format!(":{id},")) && !text.contains(&format!(":{id}}}")));
    }
    for member in value["crew"].as_array().expect("a crew") {
        assert!(member.get("id").is_none(), "{member}");
    }
}

/// BV-T02: a character off any vessel gets the state `ashore` and nothing else.
#[test]
fn bv_t02_a_character_ashore_gets_nothing_else() {
    let rig = rig_for(EntityId(u64::MAX));
    let client = open(&rig.server, 1);
    let value = serde_json::to_value(client.conn.aboard(3).expect("a message")).expect("json");
    assert_eq!(
        value,
        serde_json::json!({"type": "aboard", "tick": 3, "state": "ashore"})
    );
}

/// MQ-T01 (`specs/noyau/marche-de-l-equipage.md`, 3.1): on the starting world advanced an hour,
/// each `aboard` follows its schema, and each crew member carries its crew number, its activity,
/// and its room or its walk.
#[test]
fn mq_t01_each_crew_entry_carries_handle_activity_and_place() {
    let crews = crews();
    let (character, vessel) = crews.players[0];
    let probe = Probe {
        kernel: Arc::new(Mutex::new(world().kernel.clone())),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(Some(HashMap::from([(
            ACCOUNT.to_string(),
            character.0,
        )])))),
        pause: Duration::ZERO,
    };
    let rig = world_rig_timed(probe.clone(), world().time);
    let client = open(&rig.server, 1);
    let aboard = jsonschema::draft202012::new(&schema("schemas/protocol/aboard.schema.json"))
        .expect("a valid schema");
    let others = crews
        .members
        .iter()
        .filter(|(c, v)| *v == vessel && *c != character)
        .count();
    let mut rooms = std::collections::HashMap::new();
    let mut moves = 0;
    // An hour of world: a minute is a tick.
    for tick in 1..=60 {
        probe
            .kernel
            .lock()
            .unwrap()
            .advance_to(tick)
            .expect("the world advances");
        let message = client.conn.aboard(tick).expect("a message");
        let value = serde_json::to_value(&message).expect("serialised");
        assert!(aboard.is_valid(&value), "{value}");
        let ServerMessage::Aboard { crew, .. } = message else {
            panic!("an aboard message");
        };
        assert_eq!(crew.len(), others, "{tick}");
        let mut handles: Vec<u64> = crew.iter().map(|m| m.handle).collect();
        handles.dedup();
        assert_eq!(handles.len(), others, "distinct crew numbers");
        for member in &crew {
            assert!(member.activity.is_some(), "{tick} {member:?}");
            assert!(member.room.is_some(), "{tick} {member:?}");
            if let Some(before) = rooms.insert(member.handle, member.room.clone()) {
                moves += usize::from(before != member.room);
            }
        }
    }
    assert!(moves > 0, "someone changes room within the hour");
}
