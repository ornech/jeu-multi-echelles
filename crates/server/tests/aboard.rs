//! What a character perceives of its vessel, sent at each tick (`specs/noyau/bord-du-vaisseau.md`):
//! BV-T01 and BV-T02, and the crew entries of `specs/noyau/marche-de-l-equipage.md` (MQ-T01), on
//! the starting world. No room, genre nor class is named: all come from the loaded data.

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::{crews, root, starting_room, world};
use common::{ACCOUNT, Probe, open, send, world_rig_timed};
use kernel::{EntityId, RoomOf};
use protocol::message::{AboardState, IntentBody, Outcome, ServerMessage, Signed, SubmitBody};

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
        assert_eq!(
            container.slot,
            world().kernel.container_slot(id).unwrap_or(0)
        );
        assert_eq!(container.locked, world().kernel.container_locked(id));
    }
    assert!(access.is_some());
    let plan_of_class = &crews.plans[&vessel];
    let start = starting_room(plan_of_class, &crews.starting_genre);
    assert_eq!(
        me.as_ref().and_then(|m| m.room.clone()),
        Some(start.clone())
    );
    let expected_affiliation = world()
        .kernel
        .initial_affiliation_display_of(character)
        .expect("the commander belongs to an organization");
    assert_eq!(
        me.as_ref().and_then(|m| m.affiliation.as_deref()),
        Some(expected_affiliation.0.as_str())
    );
    assert_eq!(
        me.as_ref().and_then(|m| m.affiliation_type.as_deref()),
        Some(expected_affiliation.1.as_str())
    );
    let plan = plan.as_ref().expect("a plan");
    // The plan of the vessel as its sheet gives it: the rooms of the systems it carries.
    let sheet = world().kernel.vessel_view(character).expect("a sheet");
    assert_eq!(plan.pieces.len(), sheet.plan.pieces.len());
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
    // PG-T01: the plan of the message carries pieces and nothing of their geometry.
    let keys: Vec<&String> = value["plan"].as_object().expect("a plan").keys().collect();
    assert_eq!(keys, ["pieces"]);
    for piece in value["plan"]["pieces"].as_array().expect("pieces") {
        for key in ["rect", "hull", "doors", "exterior_doors"] {
            assert!(piece.get(key).is_none(), "{key} in {piece}");
        }
    }
    let text = value.to_string();
    assert!(value["me"].get("id").is_none());
    for id in [character.0, vessel.0] {
        assert!(
            !text.contains(&format!(":{id},")) && !text.contains(&format!(":{id}}}")),
            "unexpected id {id} in aboard message: {value}"
        );
    }
    for member in value["crew"].as_array().expect("a crew") {
        assert!(member.get("id").is_none(), "{member}");
    }
}

#[test]
fn a_reconnected_client_sees_the_clerk_dead_while_the_counter_remains() {
    let (character, _) = crews().players[0];
    let rig = rig_for(character);
    let mut first = open(&rig.server, 1);
    let ServerMessage::Aboard {
        clerk: Some(before),
        ..
    } = first.conn.aboard(1).unwrap()
    else {
        panic!("clerk at the berth")
    };
    assert_eq!(before.hp, 3);
    for number in 1..=3 {
        rig.clock
            .advance(world().time.region_tick_ms.div_ceil(world().time.k));
        let reply = send(
            &mut first,
            &Signed::IntentSubmit(SubmitBody {
                request: number,
                intent_id: format!("seller-{number}"),
                intent: IntentBody {
                    kind: "commerce.clerk.hit.report".into(),
                    type_version: 1,
                    payload: serde_json::json!({"counter": before.counter}),
                },
            }),
        );
        assert!(
            matches!(
                reply.send,
                Some(ServerMessage::IntentResult {
                    outcome: Outcome::Accepted,
                    ..
                })
            ),
            "{reply:?}"
        );
    }
    drop(first);
    let second = open(&rig.server, 1);
    let ServerMessage::Aboard {
        clerk: Some(after), ..
    } = second.conn.aboard(4).unwrap()
    else {
        panic!("counter remains at the berth")
    };
    assert_eq!(after.counter, before.counter);
    assert_eq!(after.hp, 0);
    assert!(after.corpse_visible);
    let expires_at = 3 + 120_000u64.div_ceil(world().time.region_tick_ms);
    let ServerMessage::Aboard {
        clerk: Some(expired),
        ..
    } = second.conn.aboard(expires_at).unwrap()
    else {
        panic!("counter remains after the corpse disappeared")
    };
    assert_eq!(expired.hp, 0);
    assert!(!expired.corpse_visible);
}

#[test]
fn the_aboard_message_carries_the_world_time_of_its_tick() {
    let (character, _) = crews().players[0];
    let rig = rig_for(character);
    let client = open(&rig.server, 1);
    let ServerMessage::Aboard { world_time_ms, .. } = client.conn.aboard(7).unwrap() else {
        panic!("aboard message expected")
    };
    assert_eq!(world_time_ms, 7 * world().time.region_tick_ms);
}

#[test]
fn a_reconnected_client_sees_crew_death_and_taken_uniform() {
    let (character, _) = crews().players[0];
    let rig = rig_for(character);
    let mut first = open(&rig.server, 1);
    let ServerMessage::Aboard {
        crew, me: Some(me), ..
    } = first.conn.aboard(0).unwrap()
    else {
        panic!("aboard");
    };
    let room = me.room.expect("room");
    let target = crew
        .into_iter()
        .find(|member| member.room.as_deref() == Some(&room))
        .expect("member in room");
    assert_eq!(target.hp, Some(3));
    // The starting pistol deals 2 damage: two hits kill a 3 HP crew member.
    for number in 1..=2 {
        rig.clock
            .advance(world().time.region_tick_ms.div_ceil(world().time.k));
        let reply = send(
            &mut first,
            &Signed::IntentSubmit(SubmitBody {
                request: number,
                intent_id: format!("crew-{number}"),
                intent: IntentBody {
                    kind: "character.projectile.hit.report".into(),
                    type_version: 1,
                    payload: serde_json::json!({"member": target.handle}),
                },
            }),
        );
        assert!(
            matches!(
                reply.send,
                Some(ServerMessage::IntentResult {
                    outcome: Outcome::Accepted,
                    ..
                })
            ),
            "{reply:?}"
        );
    }
    drop(first);
    let mut second = open(&rig.server, 1);
    let ServerMessage::Aboard { crew, .. } = second.conn.aboard(3).unwrap() else {
        panic!("aboard");
    };
    let dead = crew
        .iter()
        .find(|member| member.handle == target.handle)
        .expect("dead crew");
    assert_eq!(
        (dead.hp, dead.corpse_visible, dead.uniform_available),
        (Some(0), Some(true), Some(true))
    );
    let reply = send(
        &mut second,
        &Signed::IntentSubmit(SubmitBody {
            request: 4,
            intent_id: "take-dead-uniform".into(),
            intent: IntentBody {
                kind: "personal_item.transfer".into(),
                type_version: 1,
                payload: serde_json::json!({"corpse": target.handle, "target": "carried"}),
            },
        }),
    );
    assert!(
        matches!(
            reply.send,
            Some(ServerMessage::IntentResult {
                outcome: Outcome::Accepted,
                ..
            })
        ),
        "{reply:?}"
    );
    let ServerMessage::Aboard {
        crew, me: Some(me), ..
    } = second.conn.aboard(3).unwrap()
    else {
        panic!("aboard");
    };
    assert_eq!(
        crew.iter()
            .find(|member| member.handle == target.handle)
            .and_then(|member| member.uniform_available),
        Some(false)
    );
    assert!(!me.uniforms.is_empty());
    let true_affiliation = me.affiliation.clone();
    let worn_number = me.uniforms[0].handle;
    for (request, number) in [(5, 0), (6, worn_number)] {
        let reply = send(
            &mut second,
            &Signed::IntentSubmit(SubmitBody {
                request,
                intent_id: format!("outfit-{request}"),
                intent: IntentBody {
                    kind: "personal_item.equip".into(),
                    type_version: 1,
                    payload: serde_json::json!({"uniform": number}),
                },
            }),
        );
        assert!(
            matches!(
                reply.send,
                Some(ServerMessage::IntentResult {
                    outcome: Outcome::Accepted,
                    ..
                })
            ),
            "{reply:?}"
        );
        let ServerMessage::Aboard { me: Some(worn), .. } = second.conn.aboard(3).unwrap() else {
            panic!("aboard");
        };
        assert_eq!(worn.affiliation, true_affiliation);
        assert_eq!(
            worn.outfit.as_deref(),
            Some(if number == 0 {
                ""
            } else {
                me.uniforms[0].name.as_str()
            })
        );
    }
    let ServerMessage::Aboard { crew, .. } = second.conn.aboard(5).unwrap() else {
        panic!("aboard");
    };
    let expired = crew
        .iter()
        .find(|member| member.handle == target.handle)
        .expect("dead crew");
    assert_eq!((expired.hp, expired.corpse_visible), (Some(0), Some(false)));
}

/// BV-T02: a character off any vessel gets the state `ashore`, the world time its watch would
/// read, and nothing else.
#[test]
fn bv_t02_a_character_ashore_gets_nothing_else() {
    let rig = rig_for(EntityId(u64::MAX));
    let client = open(&rig.server, 1);
    let value = serde_json::to_value(client.conn.aboard(3).expect("a message")).expect("json");
    assert_eq!(
        value,
        serde_json::json!({"type": "aboard", "tick": 3,
            "world_time_ms": 3 * world().time.region_tick_ms, "state": "ashore"})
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
    // Up to the next change of watch: a minute is a tick, a small crew moves little before it.
    for tick in 1..=720 {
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
    assert!(moves > 0, "someone changes room within half a day");
}

/// The view lists the carried items that can be taken in hand with their primitives
/// (`specs/noyau/capacites-des-objets.md`): no capability, nothing to take in hand.
#[test]
fn the_view_lists_carried_items_with_their_hand_actions() {
    let (character, _) = crews().players[0];
    let seen = |kernel: kernel::Kernel| {
        let probe = Probe {
            kernel: Arc::new(Mutex::new(kernel)),
            calls: Arc::default(),
            control: Arc::new(Mutex::new(Some(HashMap::from([(
                ACCOUNT.to_string(),
                character.0,
            )])))),
            pause: Duration::ZERO,
        };
        let rig = world_rig_timed(probe, world().time);
        let client = open(&rig.server, 1);
        let ServerMessage::Aboard { me: Some(me), .. } = client.conn.aboard(0).unwrap() else {
            panic!("aboard");
        };
        me.items
    };
    let mut kernel = world().kernel.clone();
    let before: Vec<u64> = seen(kernel.clone()).iter().map(|held| held.item).collect();
    let carried = kernel
        .personal_items()
        .instances()
        .find(|item| {
            item.location == kernel::ItemLocation::Carried(character)
                && !before.contains(&item.id.0)
        })
        .cloned()
        .expect("a carried item without capability");
    kernel
        .record_world_fact(
            1,
            kernel::FactPayload::PersonalItemCapabilityDefined {
                item_type: carried.item_type,
                capability: kernel::ItemCapability::Shoot { damage: 2 },
            },
        )
        .expect("capability defined");
    let after = seen(kernel);
    let held = after
        .iter()
        .find(|held| held.item == carried.id.0)
        .expect("the item can be taken in hand");
    assert_eq!(held.actions, ["shoot"]);
}

/// CO-R4 (`specs/noyau/capacites-des-objets.md`): the view lists the services
/// a carried item opens, and nothing when none does.
#[test]
fn the_view_lists_the_services_a_carried_item_opens() {
    let (character, _) = crews().players[0];
    let services_seen = |kernel: kernel::Kernel| {
        let probe = Probe {
            kernel: Arc::new(Mutex::new(kernel)),
            calls: Arc::default(),
            control: Arc::new(Mutex::new(Some(HashMap::from([(
                ACCOUNT.to_string(),
                character.0,
            )])))),
            pause: Duration::ZERO,
        };
        let rig = world_rig_timed(probe, world().time);
        let client = open(&rig.server, 1);
        let ServerMessage::Aboard { me: Some(me), .. } = client.conn.aboard(0).unwrap() else {
            panic!("aboard");
        };
        me.services
    };
    let mut kernel = world().kernel.clone();
    assert!(services_seen(kernel.clone()).is_empty());
    let carried = kernel
        .personal_items()
        .instances()
        .find(|item| item.location == kernel::ItemLocation::Carried(character))
        .map(|item| item.item_type)
        .expect("a carried item");
    kernel
        .record_world_fact(
            1,
            kernel::FactPayload::PersonalItemCapabilityDefined {
                item_type: carried,
                capability: kernel::ItemCapability::Open {
                    services: vec!["test.service".into()],
                },
            },
        )
        .expect("capability defined");
    assert_eq!(services_seen(kernel), ["test.service"]);
}
