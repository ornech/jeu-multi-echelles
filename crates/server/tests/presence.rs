//! Presence aboard on the starting world (`specs/noyau/presence-a-bord.md`): PA-T01 and PA-T09;
//! the orders of `specs/noyau/ordres-a-l-equipage.md`: OQ-T10.
//! No room, genre nor class is named: all are read from the loaded data.

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::{crews, starting_room, world};
use common::{ACCOUNT, Probe, open, send, world_rig_timed};
use kernel::{FactPayload, RoomOf};
use protocol::message::{IntentBody, Outcome, ServerMessage, Signed, SubmitBody, reason};
use server::advance::period_ms;

/// PA-T01, as the routine modifies it (`specs/noyau/routine-de-l-equipage.md`, 3.5): a crew
/// member in routine stands in the room of its routine at tick 0, without walking; a member an
/// account controls, in the room of the starting genre; no fact says so.
#[test]
fn pa_t01_the_crews_start_in_their_routine_or_starting_room() {
    let crews = crews();
    assert!(!crews.members.is_empty(), "the starting world has crews");
    let kernel = &world().kernel;
    let mut in_routine = 0;
    for &(character, vessel) in &crews.members {
        let room = match kernel.routine_of(character, 0) {
            Some(at) => {
                assert_eq!(at.walking, None, "{character:?}");
                in_routine += 1;
                at.room
            }
            None => starting_room(&crews.plans[&vessel], &crews.starting_genre),
        };
        assert_eq!(
            kernel.room_at(character, 0),
            RoomOf::InRoom { vessel, room },
            "{character:?}"
        );
    }
    assert!(in_routine > 0, "the crews follow their routine");
    assert!(kernel.fact_log().iter().all(|f| !matches!(
        f.payload(),
        FactPayload::CharacterWalkStarted { .. } | FactPayload::CharacterRoomReached { .. }
    )));
}

fn move_to(request: u64, id: &str, payload: serde_json::Value) -> Signed {
    Signed::IntentSubmit(SubmitBody {
        request,
        intent_id: id.to_owned(),
        intent: IntentBody {
            kind: "character.room.move".into(),
            type_version: 1,
            payload,
        },
    })
}

fn result(outcome: Outcome, request: u64, why: Option<&str>) -> Option<ServerMessage> {
    Some(ServerMessage::IntentResult {
        request,
        outcome,
        reason: why.map(str::to_owned),
    })
}

/// PA-T09: the server hands `character.room.move` v1 to the kernel for the character of the
/// session, refuses a malformed payload and gives the code of a refusal of the kernel.
#[test]
fn pa_t09_the_server_hands_a_move_to_the_kernel() {
    let crews = crews();
    let (character, vessel) = crews.players[0];
    let plan = &crews.plans[&vessel];
    let start = starting_room(plan, &crews.starting_genre);
    // A room one door away from the starting room.
    let next = plan
        .doors
        .iter()
        .find_map(|d| match &d.between {
            [a, b] if *a == start => Some(b.clone()),
            [a, b] if *b == start => Some(a.clone()),
            _ => None,
        })
        .expect("a door from the starting room");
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
    // Tick 0 is sealed by the checkpoint of the zero state.
    rig.clock.advance(period_ms(world().time));
    let mut client = open(&rig.server, 1);
    let malformed = send(
        &mut client,
        &move_to(1, "m-1", serde_json::json!({"to": next})),
    );
    assert_eq!(
        malformed.send,
        Some(ServerMessage::Refusal {
            request: Some(1),
            reason: reason::MALFORMED.to_owned(),
        })
    );
    let same = send(
        &mut client,
        &move_to(2, "m-2", serde_json::json!({"room": start})),
    );
    assert_eq!(
        same.send,
        result(Outcome::Rejected, 2, Some("presence.same_room"))
    );
    let accepted = send(
        &mut client,
        &move_to(3, "m-3", serde_json::json!({"room": next})),
    );
    assert_eq!(accepted.send, result(Outcome::Accepted, 3, None));
    let kernel = probe.kernel.lock().unwrap();
    assert!(matches!(
        kernel.room_of(character),
        RoomOf::Walking { to, .. } if to == next
    ));
}

fn order(request: u64, id: &str, payload: serde_json::Value) -> Signed {
    Signed::IntentSubmit(SubmitBody {
        request,
        intent_id: id.to_owned(),
        intent: IntentBody {
            kind: "crew.order.give".into(),
            type_version: 1,
            payload,
        },
    })
}

/// OQ-T10 (`specs/noyau/ordres-a-l-equipage.md`, 3.7): the server hands `crew.order.give` v1 to
/// the kernel for the character of the session, refuses a malformed payload and gives the code
/// of a refusal of the kernel. The code expected is read from the data: whether the profession
/// of the session's character commands.
#[test]
fn oq_t10_the_server_hands_an_order_to_the_kernel() {
    let crews = crews();
    let (character, _) = crews.players[0];
    let kernel = &world().kernel;
    let profession = kernel.fact_log().iter().find_map(|f| match f.payload() {
        FactPayload::CharacterInitialAffiliationAssigned {
            character: c,
            profession,
            ..
        } if *c == character => Some(profession.clone()),
        _ => None,
    });
    let commands = kernel.fact_log().iter().any(|f| match f.payload() {
        FactPayload::CrewRoutineDefined {
            commanding_professions,
            ..
        } => profession
            .as_ref()
            .is_some_and(|p| commanding_professions.contains(p)),
        _ => false,
    });
    let expected = if commands {
        "crew.unknown_member"
    } else {
        "crew.not_in_command"
    };
    let probe = Probe {
        kernel: Arc::new(Mutex::new(kernel.clone())),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(Some(HashMap::from([(
            ACCOUNT.to_string(),
            character.0,
        )])))),
        pause: Duration::ZERO,
    };
    let rig = world_rig_timed(probe.clone(), world().time);
    rig.clock.advance(period_ms(world().time));
    let mut client = open(&rig.server, 1);
    for (request, payload) in [
        (1, serde_json::json!({"member": 1, "kind": "work"})),
        (
            2,
            serde_json::json!({"member": 1, "kind": "pause", "room": "x"}),
        ),
        (3, serde_json::json!({"member": 0, "kind": "pause"})),
        (4, serde_json::json!({"member": 1, "kind": "rest"})),
    ] {
        let malformed = send(
            &mut client,
            &order(request, &format!("o-{request}"), payload),
        );
        assert_eq!(
            malformed.send,
            Some(ServerMessage::Refusal {
                request: Some(request),
                reason: reason::MALFORMED.to_owned(),
            }),
            "{request}"
        );
    }
    // No crew has a thousand members.
    let refused = send(
        &mut client,
        &order(
            5,
            "o-5",
            serde_json::json!({"member": 1000, "kind": "pause"}),
        ),
    );
    assert_eq!(refused.send, result(Outcome::Rejected, 5, Some(expected)));
}
