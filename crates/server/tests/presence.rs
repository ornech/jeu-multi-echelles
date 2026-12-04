//! Presence aboard on the starting world (`specs/noyau/presence-a-bord.md`): PA-T01 and PA-T09.
//! No room, genre nor class is named: all are read from the loaded data.

mod common;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use common::{ACCOUNT, Probe, open, send, world_rig_timed};
use kernel::{DeckPlan, EntityId, FactPayload, RoomOf};
use protocol::message::{IntentBody, Outcome, ServerMessage, Signed, SubmitBody, reason};
use server::advance::period_ms;
use server::starting::{self, StartingWorld};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The starting world, loaded once.
fn world() -> &'static StartingWorld {
    static WORLD: OnceLock<StartingWorld> = OnceLock::new();
    WORLD.get_or_init(|| starting::load(&root()).expect("the starting world loads"))
}

/// What the zero state of the starting world says of its crews: each crew member with its
/// vessel, the plan of each vessel, and the starting genre.
struct Crews {
    members: Vec<(EntityId, EntityId)>,
    plans: BTreeMap<EntityId, DeckPlan>,
    starting_genre: String,
}

fn crews() -> &'static Crews {
    static CREWS: OnceLock<Crews> = OnceLock::new();
    CREWS.get_or_init(|| {
        let files = starting_world::Sources::read(
            &root().join("data/monde-depart"),
            &root().join("data/catalogue"),
        )
        .expect("the starting files");
        let game = starting_world::game_root(&files).expect("the game root");
        let rows = starting_world::load(&files, game).expect("the starting rows");
        let sources = world::read_sources(&world::Layout::under(&root()))
            .expect("the sources")
            .with_world_rows(rows);
        let (definitions, objects) = world::build_zero_state(&sources).expect("the zero state");
        let mut class_plans = HashMap::new();
        let mut starting_genre = None;
        for fact in &definitions {
            match fact {
                FactPayload::VesselClassDefined {
                    vessel_class, plan, ..
                } => {
                    class_plans.insert(vessel_class.clone(), plan.clone());
                }
                FactPayload::PresenceConventionDefined {
                    starting_genre: genre,
                    ..
                } => starting_genre = Some(genre.clone()),
                _ => {}
            }
        }
        let mut plans = BTreeMap::new();
        let mut members = Vec::new();
        for fact in &objects {
            match fact {
                FactPayload::VesselRegistrationCompleted {
                    vessel,
                    vessel_class,
                    ..
                } => {
                    plans.insert(*vessel, class_plans[vessel_class].clone());
                }
                FactPayload::VesselCrewMemberAssigned {
                    vessel, character, ..
                } => members.push((*character, *vessel)),
                _ => {}
            }
        }
        Crews {
            members,
            plans,
            starting_genre: starting_genre.expect("a presence convention"),
        }
    })
}

/// The room of the starting genre in `plan`.
fn starting_room(plan: &DeckPlan, genre: &str) -> String {
    let rooms: Vec<_> = plan.pieces.iter().filter(|p| p.kind == genre).collect();
    assert_eq!(rooms.len(), 1);
    rooms[0].piece.clone()
}

/// PA-T01: every crew member stands in the room of the starting genre, and no fact says so.
#[test]
fn pa_t01_the_crews_start_in_the_room_of_the_starting_genre() {
    let crews = crews();
    assert!(!crews.members.is_empty(), "the starting world has crews");
    let kernel = &world().kernel;
    for &(character, vessel) in &crews.members {
        let room = starting_room(&crews.plans[&vessel], &crews.starting_genre);
        assert_eq!(
            kernel.room_of(character),
            RoomOf::InRoom { vessel, room },
            "{character:?}"
        );
    }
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
    let (character, vessel) = crews.members[0];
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
