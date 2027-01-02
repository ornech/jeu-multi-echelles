//! The server on the starting world (`specs/noyau/serveur-sur-le-monde-de-depart.md`): SM-T01,
//! SM-T05 for the option of the server, SM-T07. The attribution of the characters (SM-T02 to
//! SM-T05) is checked by the scenarios of `comptes_du_monde_de_depart.feature`.

mod common;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use common::{
    ACCOUNT, CountingEntropy, ManualClock, Probe, enrolments_of, open, position, send,
    world_rig_timed,
};
use kernel::{EntityId, FactPayload, Intent, IntentBody, Kernel, Payload, PilotView, Rest};
use protocol::message::{
    IntentBody as ProtocolIntentBody, Outcome, ServerMessage, Signed, SubmitBody, ViewContent,
};
use server::connection::Server;
use server::starting::{self, StartingWorld};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The starting world, loaded once.
fn world() -> &'static StartingWorld {
    static WORLD: OnceLock<StartingWorld> = OnceLock::new();
    WORLD.get_or_init(|| starting::load(&root()).expect("the starting world loads"))
}

/// The starting world with the player among a crew.
fn crewed_world() -> Result<StartingWorld, String> {
    starting::load_files(&root(), &common::crews::crewed::sources(&root()))
}

/// The first account of the game file: test data, read from the file.
fn first_account() -> String {
    let game = std::fs::read_to_string(root().join("data/monde-depart/partie.toml"))
        .expect("the game file");
    let line = game
        .lines()
        .find_map(|l| l.trim().strip_prefix("compte = \""))
        .expect("an account");
    line.trim_end_matches('"').to_string()
}

fn controlled(kernel: &Kernel) -> EntityId {
    kernel
        .controlled_character(&first_account())
        .expect("the account controls a character")
}

fn public_hall_room(station: EntityId) -> String {
    format!("port_{}_room", world().kernel.port_public_hall(station))
}

#[test]
fn fists_count_to_five_and_a_counter_can_knock_out_the_player_without_police() {
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let vessel = kernel.vessel_view(character).unwrap().vessel;
    let station = kernel.moored_at(vessel).unwrap();
    let module = kernel.port_public_hall(station);
    let room = format!("port_{module}_room");
    let slot = kernel
        .port_passer_slots(station)
        .into_iter()
        .find(|(_, home)| *home == module)
        .unwrap()
        .0;
    kernel
        .advance_port_police(1, loaded.time.k, loaded.time.region_tick_ms)
        .unwrap();
    let submit = |kernel: &mut Kernel, tick, name: String, body| {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: name,
                    character,
                    session_character: character,
                    body,
                },
            )
            .unwrap();
    };
    submit(
        &mut kernel,
        1,
        "presence-for-fists".into(),
        IntentBody::StationPresence {
            module,
            x_mm: 1000,
            y_mm: 1000,
            armed: false,
            present: true,
        },
    );
    let punch = |counter| IntentBody::Contact {
        kind: 3,
        target: u64::from(slot),
        aux: 0,
        station: true,
        room: room.clone(),
        shot: false,
        counter,
    };
    for hit in 1..=4 {
        submit(
            &mut kernel,
            hit,
            format!("passer-punch-{hit}"),
            punch(false),
        );
        let state = kernel
            .contact_states(character, hit)
            .into_iter()
            .find(|state| state.kind == 3 && state.target == u64::from(slot))
            .unwrap();
        assert_eq!(state.hits, hit as u32);
        assert_eq!(state.until, 0);
        assert!(kernel.port_police(station).is_none());
    }
    submit(&mut kernel, 5, "passer-counter-1".into(), punch(true));
    assert_eq!(
        kernel
            .contact_states(character, 5)
            .into_iter()
            .find(|state| state.kind == 8)
            .unwrap()
            .hits,
        1
    );
    for hit in 2..=5 {
        submit(
            &mut kernel,
            hit as u64 + 4,
            format!("passer-counter-{hit}"),
            punch(true),
        );
    }
    let player = kernel
        .contact_states(character, 9)
        .into_iter()
        .find(|state| state.kind == 8)
        .unwrap();
    assert_eq!(player.hits, 5);
    let layout: serde_json::Value =
        serde_json::from_str(kernel.place_layout(station).unwrap().1).unwrap();
    let expected_ticks = layout["knockout_real_ms"]
        .as_u64()
        .unwrap()
        .saturating_mul(loaded.time.k)
        .div_ceil(loaded.time.region_tick_ms);
    assert_eq!(player.until, 9 + expected_ticks);
    assert!(kernel.port_police(station).is_none());
    let log = kernel.fact_log().clone();
    let mut restored = Kernel::restore(&loaded.zero_snapshot, log.clone(), log.head()).unwrap();
    assert_eq!(
        restored
            .contact_states(character, 9)
            .into_iter()
            .find(|state| state.kind == 8)
            .unwrap(),
        player
    );
    assert!(
        restored
            .submit_intent(
                9,
                &Intent {
                    intent_id: "cannot-punch-while-ko".into(),
                    character,
                    session_character: character,
                    body: punch(false)
                }
            )
            .is_err()
    );
    assert!(
        restored
            .submit_intent(
                9,
                &Intent {
                    intent_id: "cannot-move-while-ko".into(),
                    character,
                    session_character: character,
                    body: IntentBody::RoomMove { room: room.clone() }
                }
            )
            .is_err()
    );
    restored
        .advance_port_police(player.until, loaded.time.k, loaded.time.region_tick_ms)
        .unwrap();
    submit(
        &mut restored,
        player.until,
        "fifth-punch-knocks-passer-out".into(),
        punch(false),
    );
    let fallen = restored
        .contact_states(character, player.until)
        .into_iter()
        .find(|state| state.kind == 3 && state.target == u64::from(slot))
        .unwrap();
    assert_eq!(fallen.hits, 5);
    assert!(fallen.until > player.until);
    assert!(
        restored
            .submit_intent(
                player.until,
                &Intent {
                    intent_id: "cannot-hit-ko".into(),
                    character,
                    session_character: character,
                    body: punch(false)
                }
            )
            .is_err()
    );
    restored
        .advance_port_police(fallen.until, loaded.time.k, loaded.time.region_tick_ms)
        .unwrap();
    submit(
        &mut restored,
        fallen.until,
        "passer-recovers".into(),
        punch(false),
    );
    assert_eq!(
        restored
            .contact_states(character, fallen.until)
            .into_iter()
            .find(|state| state.kind == 3 && state.target == u64::from(slot))
            .unwrap()
            .hits,
        1
    );
}

#[test]
fn furniture_breaks_after_five_fists_or_one_shot() {
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let room = match kernel.room_of(character) {
        kernel::RoomOf::InRoom { room, .. } => room,
        _ => panic!("a room is required"),
    };
    kernel
        .advance_port_police(1, loaded.time.k, loaded.time.region_tick_ms)
        .unwrap();
    for hit in 1..=5 {
        kernel
            .submit_intent(
                hit,
                &Intent {
                    intent_id: format!("furniture-punch-{hit}"),
                    character,
                    session_character: character,
                    body: IntentBody::Contact {
                        kind: 7,
                        target: 101,
                        aux: 0,
                        station: false,
                        room: room.clone(),
                        shot: false,
                        counter: false,
                    },
                },
            )
            .unwrap();
    }
    assert_eq!(
        kernel
            .contact_states(character, 5)
            .into_iter()
            .find(|state| state.kind == 7 && state.target == 101)
            .unwrap()
            .hits,
        5
    );
    assert!(
        kernel
            .contact_states(character, 5)
            .into_iter()
            .find(|state| state.kind == 7 && state.target == 101)
            .unwrap()
            .broken
    );
    kernel
        .submit_intent(
            6,
            &Intent {
                intent_id: "furniture-shot".into(),
                character,
                session_character: character,
                body: IntentBody::Contact {
                    kind: 7,
                    target: 102,
                    aux: 0,
                    station: false,
                    room,
                    shot: true,
                    counter: false,
                },
            },
        )
        .unwrap();
    assert_eq!(
        kernel
            .contact_states(character, 6)
            .into_iter()
            .find(|state| state.kind == 7 && state.target == 102)
            .unwrap()
            .hits,
        5
    );
}

#[test]
fn accepted_contact_is_projected_to_the_player() {
    let mut loaded = starting::load(&root()).unwrap();
    let character = controlled(&loaded.kernel);
    let room = match loaded.kernel.room_of(character) {
        kernel::RoomOf::InRoom { room, .. } => room,
        _ => panic!("a room is required"),
    };
    loaded
        .kernel
        .advance_port_police(1, loaded.time.k, loaded.time.region_tick_ms)
        .unwrap();
    let clock = Arc::new(ManualClock::default());
    let step = loaded.time.region_tick_ms.div_ceil(loaded.time.k);
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
        Box::new(loaded.kernel),
        loaded.time,
        None,
        0,
        Some(loaded.layouts),
        loaded.items,
    );
    let mut client = open(&server, 1);
    clock.advance(step);
    let reply = send(
        &mut client,
        &Signed::IntentSubmit(SubmitBody {
            request: 1,
            intent_id: "protocol-contact".into(),
            intent: ProtocolIntentBody {
                kind: "contact.report".into(),
                type_version: 1,
                payload: serde_json::json!({"kind":7,"target":101,"aux":0,
                "station":false,"room":room,"shot":false,"counter":false}),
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
        me: Some(me),
        contacts,
        ..
    } = client.conn.aboard(1).unwrap()
    else {
        panic!("contact projection expected")
    };
    assert!(serde_json::to_value(&me).unwrap().get("id").is_none());
    let contact = contacts
        .iter()
        .find(|state| state.kind == 7 && state.target == Some(101))
        .expect("the object contact");
    assert_eq!(contact.hits, 1);
    assert!(contact.attacker_is_me && !contact.target_is_me);
    let value = serde_json::to_value(&contacts).unwrap();
    let schema: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("schemas/protocol/aboard.schema.json")).unwrap(),
    )
    .unwrap();
    assert!(
        jsonschema::draft202012::new(&schema["properties"]["contacts"])
            .unwrap()
            .is_valid(&value),
        "{value}"
    );
    for state in value.as_array().unwrap() {
        assert!(state.get("attacker").is_none() && state.get("place").is_none());
    }
}

#[test]
fn police_is_alerted_and_followers_wake_before_the_next_tick_after_a_lift_crossing() {
    let loaded = starting::load(&root()).unwrap();
    let character = controlled(&loaded.kernel);
    let vessel = loaded.kernel.vessel_view(character).unwrap().vessel;
    let station = loaded.kernel.moored_at(vessel).unwrap();
    let layout: serde_json::Value =
        serde_json::from_str(loaded.kernel.place_layout(station).unwrap().1).unwrap();
    let lift = layout["lift"][0].as_u64().unwrap();
    let reception = loaded.kernel.port_public_hall(station);
    let clock = Arc::new(ManualClock::default());
    let step = loaded.time.region_tick_ms.div_ceil(loaded.time.k);
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
        Box::new(loaded.kernel),
        loaded.time,
        None,
        0,
        Some(loaded.layouts),
        loaded.items,
    );
    let mut observer = server.subscribe_ticks();
    observer.mark_unchanged();
    let mut client = open(&server, 1);
    clock.advance(step);
    for (number, module) in [(1, lift), (2, u64::from(reception))] {
        let reply = send(
            &mut client,
            &Signed::IntentSubmit(SubmitBody {
                request: number,
                intent_id: format!("lift-presence-{number}"),
                intent: ProtocolIntentBody {
                    kind: "station.presence.report".into(),
                    type_version: 1,
                    payload: serde_json::json!({"module": module,"x_mm": 1000,"y_mm":1000,"armed":true,"present":true}),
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
    observer.mark_unchanged();
    let reply = send(
        &mut client,
        &Signed::IntentSubmit(SubmitBody {
            request: 3,
            intent_id: "immediate-shot".into(),
            intent: ProtocolIntentBody {
                kind: "station.shot.fire".into(),
                type_version: 1,
                payload: serde_json::json!({"module":reception,"x_mm":1000,"y_mm":1000}),
            },
        }),
    );
    assert!(matches!(
        reply.send,
        Some(ServerMessage::IntentResult {
            outcome: Outcome::Accepted,
            ..
        })
    ));
    assert!(
        observer.has_changed().unwrap(),
        "accepted shot immediately wakes port observers"
    );
    let ServerMessage::Aboard {
        port_police: Some(police),
        station_npcs,
        ..
    } = client.conn.aboard(0).unwrap()
    else {
        panic!("police projection expected")
    };
    assert_eq!(police.warnings, 1);
    assert_eq!(police.observed, None);
    assert!(
        station_npcs
            .iter()
            .all(|officer| officer.room == format!("port_{reception}_room"))
    );
}

#[test]
fn faction_vendors_have_independent_persistent_health() {
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let vessel = kernel.vessel_view(character).unwrap().vessel;
    let station = kernel.moored_at(vessel).unwrap();
    let counter = kernel.station_counter(station).unwrap();
    let represented_before = kernel.trade_factions_at(station, 0);
    assert_eq!(represented_before.len(), 2);
    assert!(
        represented_before
            .iter()
            .all(|faction| faction.contracts == represented_before[0].contracts)
    );
    let first = represented_before[0].clone();
    assert_eq!(first.name, "Consortium de Kourou");
    let source_world = world::starting::load(&root()).unwrap();
    assert_eq!(kernel.trade_factions_at(station, 1).len(), 2);
    let objects = source_world.objects;
    let definitions = source_world
        .kernel
        .fact_log()
        .facts()
        .iter()
        .filter(|f| f.payload().is_definition())
        .map(|f| f.payload().clone())
        .collect();
    kernel = Kernel::from_genesis("r1", definitions).unwrap();
    let layouts = source_world
        .layouts
        .places()
        .map(|place| {
            (
                place,
                places::GENERATOR_VERSION.to_owned(),
                source_world.layouts.layout(place).unwrap().unwrap(),
            )
        })
        .collect();
    let snapshot = kernel
        .import_zero_state_with_layouts(objects, source_world.sources.policies(), layouts)
        .unwrap();
    let represented = kernel.trade_factions_at(station, 1);
    assert!(!represented.is_empty());
    assert!(
        represented
            .iter()
            .all(|faction| faction.contracts == represented[0].contracts)
    );
    for hit in 1..=3 {
        kernel
            .submit_intent(
                hit,
                &Intent {
                    intent_id: format!("faction-vendor-{hit}"),
                    character,
                    session_character: character,
                    body: IntentBody::FactionClerkHit {
                        counter,
                        issuer: first.issuer,
                    },
                },
            )
            .unwrap();
    }
    assert_eq!(
        kernel.faction_clerk(counter, first.issuer),
        Some((0, Some(3)))
    );
    assert_eq!(
        kernel.clerk_hp(counter),
        Some(3),
        "the shared terminal's old vendor is unaffected"
    );
    let log = kernel.fact_log().clone();
    kernel = Kernel::restore(&snapshot, log.clone(), log.head()).expect("replayed faction health");
    assert_eq!(
        kernel.faction_clerk(counter, first.issuer),
        Some((0, Some(3)))
    );
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(kernel),
        loaded.time,
        None,
        3,
        Some(loaded.layouts),
        loaded.items,
    );
    for _ in 0..2 {
        let client = open(&server, 1);
        let ServerMessage::Aboard { trade_counters, .. } = client.conn.aboard(3).unwrap() else {
            panic!("aboard expected")
        };
        assert_eq!(
            trade_counters
                .iter()
                .find(|f| f.issuer == first.issuer.0)
                .unwrap()
                .hp,
            0
        );
        assert!(!trade_counters.is_empty());
    }
}

/// SM-T01: the FactLog holds the definitions of the catalogue then one checkpoint, and the account of the game
/// file controls a character.
#[test]
fn sm_t01_the_server_starts_on_the_starting_world() {
    let kernel = &world().kernel;
    let facts = kernel.fact_log().facts();
    let (last, definitions) = facts.split_last().expect("facts");
    assert!(last.payload().as_checkpoint().is_some());
    // Before it, the catalogue only: no fact creates an object of the world.
    assert!(!definitions.is_empty());
    assert!(definitions.iter().all(|f| !f.payload().is_creation()));
    assert!(
        definitions
            .iter()
            .all(|f| f.payload().as_checkpoint().is_none())
    );
    controlled(kernel);
}

#[test]
fn every_establishment_has_a_port_generator_entry() {
    let loaded = world();
    assert_eq!(loaded.layouts.known_places(), 59);
    // The latitude of the bases on the ground reaches the client, for the globe under the vessel.
    let latitude = |name| loaded.layouts.latitude_ndeg(name);
    assert_eq!(latitude("Base de Baïkonour"), Some(45_965_000_000));
    assert_eq!(latitude("Station capitale de Kourou"), None);
    let first = loaded
        .layouts
        .layout(EntityId(1))
        .expect("the port can be assembled")
        .expect("the first place is an establishment");
    let port: serde_json::Value = serde_json::from_str(&first).unwrap();
    assert_eq!(port["id"], "kourou");
    assert!(!port["modules"].as_array().unwrap().is_empty());
    assert_eq!(port["dock_footprints"].as_array().unwrap().len(), 20);
    assert_eq!(port["hall_passers"], 18);
    let active = loaded
        .kernel
        .place_layout(EntityId(1))
        .expect("the zero-state plan");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(active.1).unwrap(),
        port
    );
}

#[test]
fn anonymous_hall_death_is_shared_and_subtracted_once_from_the_cohort() {
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let ship = kernel.vessel_view(character).unwrap().vessel;
    let station = kernel.moored_at(ship).unwrap();
    assert_eq!(kernel.port_hall_passer_count(station), 18);
    let presence = Intent {
        intent_id: "hall-presence".into(),
        character,
        session_character: character,
        body: IntentBody::StationPresence {
            module: 0,
            x_mm: 1000,
            y_mm: 1000,
            armed: true,
            present: true,
        },
    };
    let shot = Intent {
        intent_id: "hall-shot".into(),
        character,
        session_character: character,
        body: IntentBody::StationShotFired {
            module: 0,
            x_mm: 1000,
            y_mm: 1000,
        },
    };
    let hit = Intent {
        intent_id: "hall-passer-hit".into(),
        character,
        session_character: character,
        body: IntentBody::StationPasserHit {
            slot: 0,
            x_mm: 1500,
            y_mm: 1000,
        },
    };
    assert!(kernel.submit_intent(1, &hit).is_err());
    assert!(kernel.submit_intent(1, &shot).is_err());
    kernel.submit_intent(1, &presence).unwrap();
    kernel.submit_intent(1, &shot).unwrap();
    assert_eq!(kernel.port_latest_shot(station).unwrap().module, 0);
    kernel.submit_intent(1, &hit).unwrap();
    assert_eq!(kernel.port_victims(station).len(), 1);
    assert_eq!(kernel.port_victims(station)[0].slot, 0);
    // The slot started at reception; the reported hit happened after walking to module zero.
    assert_eq!(
        kernel.port_passer_slots(station)[0].1,
        kernel.port_public_hall(station)
    );
    assert_eq!(kernel.port_victims(station)[0].module, 0);
    assert!(
        kernel
            .submit_intent(
                2,
                &Intent {
                    intent_id: "second-hit".into(),
                    ..hit
                }
            )
            .is_err()
    );
    assert_eq!(kernel.port_victims(station).len(), 1);
    assert_eq!(
        kernel
            .fact_log()
            .facts()
            .iter()
            .filter(|fact| matches!(
                fact.payload(), FactPayload::CohortMembersLeft { ledger_reason, count: 1, .. }
                    if ledger_reason == "population.death"
            ))
            .count(),
        1
    );
}

#[test]
fn hall_police_reports_after_arrival_and_fires_after_three_unheeded_warnings() {
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let ship = kernel.vessel_view(character).unwrap().vessel;
    let station = kernel.moored_at(ship).unwrap();
    let intent = |name: &str, body| Intent {
        intent_id: name.into(),
        character,
        session_character: character,
        body,
    };
    kernel
        .submit_intent(
            1,
            &intent(
                "presence",
                IntentBody::StationPresence {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                    armed: true,
                    present: true,
                },
            ),
        )
        .unwrap();
    kernel
        .submit_intent(
            1,
            &intent(
                "shot",
                IntentBody::StationShotFired {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                },
            ),
        )
        .unwrap();
    kernel.advance_port_police(1, 24, 60_000).unwrap();
    assert_eq!(kernel.port_police(station).unwrap().warnings, 1);
    assert_eq!(kernel.port_police(station).unwrap().observed, None);
    kernel
        .submit_intent(
            1,
            &intent(
                "passer",
                IntentBody::StationPasserHit {
                    slot: 0,
                    x_mm: 1500,
                    y_mm: 1000,
                },
            ),
        )
        .unwrap();
    kernel.advance_port_police(3, 24, 60_000).unwrap();
    assert_eq!(kernel.port_police(station).unwrap().observed, Some(1));
    assert_eq!(kernel.port_police(station).unwrap().warnings, 2);
    kernel.advance_port_police(5, 24, 60_000).unwrap();
    assert_eq!(kernel.port_police(station).unwrap().warnings, 3);
    assert_eq!(kernel.crew_hp(character), Some(3));
    kernel.advance_port_police(7, 24, 60_000).unwrap();
    assert!(kernel.port_police(station).unwrap().fired);
    assert_eq!(kernel.crew_hp(character), Some(2));
    kernel
        .submit_intent(
            8,
            &intent(
                "stow-after-police-shot",
                IntentBody::StationPresence {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                    armed: false,
                    present: true,
                },
            ),
        )
        .unwrap();
    kernel.advance_port_police(9, 24, 60_000).unwrap();
    assert!(
        !kernel.port_police(station).unwrap().closed,
        "holstering after a shot leaves the shooter under arrest"
    );
}

#[test]
fn stowing_the_weapon_stops_fire_but_keeps_the_shooter_targeted() {
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let ship = kernel.vessel_view(character).unwrap().vessel;
    let station = kernel.moored_at(ship).unwrap();
    let intent = |name: &str, body| Intent {
        intent_id: name.into(),
        character,
        session_character: character,
        body,
    };
    kernel
        .submit_intent(
            1,
            &intent(
                "presence",
                IntentBody::StationPresence {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                    armed: true,
                    present: true,
                },
            ),
        )
        .unwrap();
    kernel
        .submit_intent(
            1,
            &intent(
                "shot",
                IntentBody::StationShotFired {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                },
            ),
        )
        .unwrap();
    // A death: putting the weapon away stops the fire, not the arrest.
    kill_a_passer(&mut kernel, character, station, 1);
    kernel.advance_port_police(1, 24, 60_000).unwrap();
    kernel
        .submit_intent(
            2,
            &intent(
                "stowed",
                IntentBody::StationPresence {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                    armed: false,
                    present: true,
                },
            ),
        )
        .unwrap();
    kernel.advance_port_police(7, 24, 60_000).unwrap();
    assert!(!kernel.port_police(station).unwrap().closed);
    assert_eq!(kernel.port_police(station).unwrap().target, Some(character));
    assert!(!kernel.port_police(station).unwrap().fired);
    assert_eq!(kernel.crew_hp(character), Some(3));
}

#[test]
fn a_vessel_waits_for_the_player_who_walks_in_the_station() {
    let mut kernel = crewed_world().unwrap().kernel;
    let walker = controlled(&kernel);
    let view = kernel.vessel_view(walker).unwrap();
    let here = kernel.moored_at(view.vessel).unwrap();
    let pilot = view
        .crew
        .iter()
        .map(|member| member.id)
        .find(|id| *id != walker)
        .unwrap();
    let mut sent = 0;
    let mut submit = |kernel: &mut Kernel, character, body| {
        sent += 1;
        kernel
            .submit_intent(
                1,
                &Intent {
                    intent_id: format!("ashore-{sent}"),
                    character,
                    session_character: character,
                    body,
                },
            )
            .map(|_| ())
            .map_err(|refusal| refusal.reason())
    };
    let walks = |present| IntentBody::StationPresence {
        module: 0,
        x_mm: 1000,
        y_mm: 1000,
        armed: false,
        present,
    };
    // A null acceleration: the check that follows the one of the crew refuses it.
    let destination = kernel
        .docks()
        .into_iter()
        .find(|(station, _, _)| *station != here)
        .unwrap()
        .1;
    let order = || IntentBody::DepartureOrder {
        destination: destination.clone(),
        acceleration_mm_s2: 0,
    };
    // Non-regression: the clearance towards a jump left the player ashore behind.
    let clearance = |acceleration_mm_s2| IntentBody::ClearanceOrder {
        destination: destination.clone(),
        acceleration_mm_s2,
        distance_m: 100_000,
    };
    // Presence is reported from anywhere: the pilot's own stale step ashore never blocks.
    submit(&mut kernel, pilot, walks(true)).unwrap();
    for piece in &view.plan.pieces {
        if kernel.pilot_view(pilot, 60_000) != PilotView::Unavailable {
            break;
        }
        let _ = submit(
            &mut kernel,
            pilot,
            IntentBody::RoomMove {
                room: piece.piece.clone(),
            },
        );
    }
    let ashore = "departure.player_ashore";
    let after = submit(&mut kernel, pilot, order()).unwrap_err();
    assert!(
        after != ashore && after != "departure.not_at_console",
        "{after}"
    );

    submit(&mut kernel, walker, walks(true)).unwrap();
    assert_eq!(submit(&mut kernel, pilot, order()).unwrap_err(), ashore);
    assert_eq!(
        submit(&mut kernel, pilot, clearance(0)).unwrap_err(),
        ashore
    );
    submit(&mut kernel, walker, walks(false)).unwrap();
    assert_eq!(submit(&mut kernel, pilot, order()).unwrap_err(), after);

    // A player who leaves the game no longer holds the vessel.
    submit(&mut kernel, walker, walks(true)).unwrap();
    assert_eq!(submit(&mut kernel, pilot, order()).unwrap_err(), ashore);
    submit(&mut kernel, walker, IntentBody::Rest { rest: Rest::Away }).unwrap();
    assert_eq!(submit(&mut kernel, pilot, order()).unwrap_err(), after);

    // Non-regression: an open ramp held the clearance back without saying so.
    submit(&mut kernel, pilot, IntentBody::RampCommand { open: true }).unwrap();
    assert_eq!(
        submit(&mut kernel, pilot, clearance(1)).unwrap_err(),
        "departure.ramp_open"
    );
}

#[test]
fn police_targets_the_shooter_then_persists_cuffs_and_rejects_actions_after_reconnect() {
    let loaded = crewed_world().unwrap();
    let mut kernel = loaded.kernel;
    let shooter = controlled(&kernel);
    let vessel = kernel.vessel_view(shooter).unwrap().vessel;
    let station = kernel.moored_at(vessel).unwrap();
    let bystander = kernel
        .vessel_view(shooter)
        .unwrap()
        .crew
        .iter()
        .map(|member| member.id)
        .find(|id| *id != shooter)
        .unwrap();
    let intent = |who, name: &str, body| Intent {
        intent_id: name.into(),
        character: who,
        session_character: who,
        body,
    };
    let presence = |armed| IntentBody::StationPresence {
        module: 0,
        x_mm: 1000,
        y_mm: 1000,
        armed,
        present: true,
    };
    kernel
        .submit_intent(1, &intent(bystander, "armed-bystander", presence(true)))
        .unwrap();
    kernel
        .submit_intent(1, &intent(shooter, "armed-shooter", presence(true)))
        .unwrap();
    kernel.advance_port_police(1, 24, 60_000).unwrap();
    let unsolicited_punch = intent(
        shooter,
        "unsolicited-police-punch",
        IntentBody::Contact {
            kind: 2,
            target: 1,
            aux: 0,
            station: true,
            room: "port_0_room".into(),
            shot: false,
            counter: true,
        },
    );
    assert_eq!(
        kernel
            .submit_intent(1, &unsolicited_punch)
            .unwrap_err()
            .reason(),
        "contact.no_fight"
    );
    kernel
        .submit_intent(
            1,
            &intent(
                shooter,
                "known-shot",
                IntentBody::StationShotFired {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                },
            ),
        )
        .unwrap();
    kill_a_passer(&mut kernel, shooter, station, 1);
    kernel.advance_port_police(1, 24, 60_000).unwrap();
    assert_eq!(kernel.port_police(station).unwrap().target, Some(shooter));
    let contact = intent(
        shooter,
        &format!("{}:cuff-contact", shooter.0),
        IntentBody::StationPoliceContact { officer: 1 },
    );
    assert_eq!(
        kernel.submit_intent(2, &contact).unwrap_err().reason(),
        "police.target_not_mastered"
    );
    kernel
        .submit_intent(2, &intent(shooter, "holster", presence(false)))
        .unwrap();
    kernel.advance_port_police(7, 24, 60_000).unwrap();
    assert!(!kernel.port_police(station).unwrap().closed);
    assert_eq!(kernel.port_police(station).unwrap().target, Some(shooter));
    assert!(!kernel.port_police(station).unwrap().fired);
    assert_eq!(
        kernel.submit_intent(7, &contact).unwrap_err().reason(),
        "police.target_not_mastered",
        "holstering alone does not master the player"
    );
    assert!(
        kernel
            .submit_intent(
                8,
                &intent(
                    bystander,
                    "bystander-contact",
                    IntentBody::StationPoliceContact { officer: 1 }
                )
            )
            .is_err()
    );
    assert!(
        kernel
            .submit_intent(
                8,
                &intent(
                    shooter,
                    "unknown-officer",
                    IntentBody::StationPoliceContact { officer: 999 }
                )
            )
            .is_err()
    );
    kernel
        .submit_intent(8, &intent(shooter, "rearm", presence(true)))
        .unwrap();
    let mastered_at = police_master_player(&mut kernel, shooter, station, 1, 8);
    kernel.submit_intent(mastered_at, &contact).unwrap();
    assert!(matches!(
        kernel.intent_status(&contact),
        kernel::IntentStatus::Same(_)
    ));
    assert!(kernel.character_cuffed(shooter));
    assert!(kernel.port_police(station).unwrap().cuffed);
    assert!(!kernel.port_presence(shooter).unwrap().armed);
    let wake = kernel
        .contact_states(shooter, mastered_at)
        .into_iter()
        .find(|state| state.kind == 8 && state.target == shooter.0)
        .unwrap()
        .until;
    assert_eq!(
        kernel
            .submit_intent(wake, &intent(shooter, "redraw", presence(true)))
            .unwrap_err()
            .reason(),
        "police.handcuffed"
    );
    assert_eq!(
        kernel
            .submit_intent(
                wake,
                &intent(
                    shooter,
                    "cuffed-shot",
                    IntentBody::StationShotFired {
                        module: 0,
                        x_mm: 1000,
                        y_mm: 1000,
                    }
                )
            )
            .unwrap_err()
            .reason(),
        "police.handcuffed"
    );
    let log = kernel.fact_log().clone();
    kernel = Kernel::restore(&loaded.zero_snapshot, log.clone(), log.head()).unwrap();
    assert!(
        kernel.character_cuffed(shooter),
        "replay preserves restraint"
    );
    assert!(!kernel.port_presence(shooter).unwrap().armed);
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(kernel),
        loaded.time,
        None,
        wake,
        Some(loaded.layouts),
        loaded.items,
    );
    for _ in 0..2 {
        let mut client = open(&server, 1);
        let ServerMessage::Aboard {
            me: Some(me),
            port_police: Some(police),
            ..
        } = client.conn.aboard(wake).unwrap()
        else {
            panic!("aboard");
        };
        assert!(me.cuffed && police.cuffed && police.addressed_to_me && !police.closed);
        assert!(police.escort_post.is_some());
        assert!(police.bail_amount.is_some_and(|price| price > 0));
        assert!(!police.detained);
        let answer = send(
            &mut client,
            &Signed::IntentSubmit(SubmitBody {
                request: 1,
                intent_id: "cuff-contact".into(),
                intent: ProtocolIntentBody {
                    kind: "station.police.contact.report".into(),
                    type_version: 1,
                    payload: serde_json::json!({"handle": 1}),
                },
            }),
        );
        assert!(
            matches!(
                answer.send,
                Some(ServerMessage::IntentResult {
                    outcome: Outcome::Accepted,
                    ..
                })
            ),
            "contact retry is idempotent over the network: {answer:?}"
        );
    }
}

#[test]
fn leaving_the_port_room_cancels_the_police_shot() {
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let ship = kernel.vessel_view(character).unwrap().vessel;
    let station = kernel.moored_at(ship).unwrap();
    let report = |name: &str, present: bool| Intent {
        intent_id: name.into(),
        character,
        session_character: character,
        body: IntentBody::StationPresence {
            module: 0,
            x_mm: 1000,
            y_mm: 1000,
            armed: true,
            present,
        },
    };
    kernel.submit_intent(1, &report("in-hall", true)).unwrap();
    kernel
        .submit_intent(
            1,
            &Intent {
                intent_id: "shot".into(),
                character,
                session_character: character,
                body: IntentBody::StationShotFired {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                },
            },
        )
        .unwrap();
    kernel.advance_port_police(1, 24, 60_000).unwrap();
    kernel
        .submit_intent(2, &report("out-of-hall", false))
        .unwrap();
    kernel.advance_port_police(7, 24, 60_000).unwrap();
    assert!(kernel.port_police(station).unwrap().closed);
    assert!(!kernel.port_police(station).unwrap().fired);
    assert_eq!(kernel.crew_hp(character), Some(3));
}

#[test]
fn port_officers_are_world_characters_drawn_from_the_local_population() {
    let loaded = world();
    let rows = world::starting::load(&root()).unwrap().sources;
    for place in loaded.layouts.places() {
        let layout: serde_json::Value =
            serde_json::from_str(&loaded.layouts.layout(place).unwrap().unwrap()).unwrap();
        let has_police = layout["hall_services"]
            .as_array()
            .unwrap()
            .iter()
            .any(|service| service == "police");
        let officers = loaded.kernel.characters_at(place);
        assert_eq!(
            officers.len(),
            if has_police { 2 } else { 0 },
            "place {}",
            place.0
        );
        let cohort = rows.world["cohorte"]
            .rows
            .iter()
            .find(|row| row["habiter"].as_u64() == Some(place.0))
            .unwrap();
        assert_eq!(
            cohort["effectif"].as_u64().unwrap(),
            layout["population"].as_u64().unwrap() - officers.len() as u64
        );
        for (officer, _) in officers {
            assert_eq!(loaded.kernel.crew_hp(officer), Some(3));
            assert!(loaded.kernel.initial_affiliation_of(officer).is_some());
        }
    }
}

#[test]
fn a_hit_on_a_port_officer_persists_and_the_view_keeps_the_same_identity() {
    let loaded = starting::load(&root()).unwrap();
    let attacker = controlled(&loaded.kernel);
    let ship = loaded.kernel.vessel_view(attacker).unwrap().vessel;
    let station = loaded.kernel.moored_at(ship).unwrap();
    let officers = loaded.kernel.characters_at(station);
    assert_eq!(officers.len(), 2);
    let target = officers[0].0;
    let mut kernel = loaded.kernel.clone();
    // The first tick may materialize quest inhabitants after the two officers.
    // Do not mistake handle 3 for an out-of-range target in that larger list.
    kernel.advance_to(1).unwrap();
    let before_invalid = kernel.fact_log().len();
    for handle in [0, u64::MAX] {
        assert!(matches!(
            kernel.submit_intent(
                1,
                &Intent {
                    intent_id: format!("invalid-police-handle-{handle}"),
                    character: attacker,
                    session_character: attacker,
                    body: IntentBody::StationCharacterHit { handle },
                }
            ),
            Err(kernel::IntentRejection::Projectile(
                "projectile.unknown_target"
            ))
        ));
    }
    assert_eq!(kernel.fact_log().len(), before_invalid);
    assert_eq!(kernel.crew_hp(target), Some(3));
    // The starting pistol removes 2 health points per hit.
    for hit in 1..=2 {
        kernel
            .submit_intent(
                hit,
                &Intent {
                    intent_id: format!("police-hit-{hit}"),
                    character: attacker,
                    session_character: attacker,
                    body: IntentBody::StationCharacterHit { handle: 1 },
                },
            )
            .unwrap();
        assert_eq!(
            kernel.crew_hp(target),
            Some(3u32.saturating_sub(2 * hit as u32))
        );
    }
    assert_eq!(kernel.crew_dead_at(target), Some(2));
    assert!(kernel.uniform_available(target));
    let uniform = kernel
        .station_uniform_item(attacker, 1)
        .expect("the officer's uniform is reachable");
    kernel
        .submit_intent(
            3,
            &Intent {
                intent_id: "police-uniform".into(),
                character: attacker,
                session_character: attacker,
                body: IntentBody::PersonalItemTransfer {
                    item: uniform,
                    destination: kernel::ItemLocation::Carried(attacker),
                },
            },
        )
        .unwrap();
    assert!(!kernel.uniform_available(target));
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(kernel),
        loaded.time,
        None,
        3,
        Some(loaded.layouts),
        loaded.items,
    );
    let client = open(&server, 1);
    let ServerMessage::Aboard { station_npcs, .. } = client.conn.aboard(3).unwrap() else {
        panic!("aboard view expected");
    };
    assert_eq!(station_npcs.len(), 2);
    assert_eq!(station_npcs[0].handle, 1);
    assert_eq!(station_npcs[0].room, public_hall_room(station));
    assert_eq!(station_npcs[0].hp, 0);
    assert!(station_npcs[0].corpse_visible);
    assert!(!station_npcs[0].uniform_available);
    assert!(
        station_npcs[1].room.starts_with("port_")
            && station_npcs[1].room != public_hall_room(station)
    );
    let expiry = 2 + 120_000u64.div_ceil(world().time.region_tick_ms.max(1));
    let ServerMessage::Aboard {
        station_npcs: expired,
        ..
    } = client.conn.aboard(expiry).unwrap()
    else {
        panic!("aboard view expected");
    };
    assert!(!expired[0].corpse_visible);
}

#[test]
fn the_station_hit_intent_uses_the_local_rank_from_the_aboard_view() {
    let loaded = starting::load(&root()).unwrap();
    let character = controlled(&loaded.kernel);
    let ship = loaded.kernel.vessel_view(character).unwrap().vessel;
    let station = loaded.kernel.moored_at(ship).unwrap();
    let expected_passers = loaded.kernel.port_passer_slots(station).len();
    let clock = Arc::new(ManualClock::default());
    let step = loaded.time.region_tick_ms.div_ceil(loaded.time.k);
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
        Box::new(loaded.kernel),
        loaded.time,
        None,
        0,
        Some(loaded.layouts),
        loaded.items,
    );
    let mut client = open(&server, 1);
    let ServerMessage::Aboard {
        station_npcs,
        passers,
        ..
    } = client.conn.aboard(0).unwrap()
    else {
        panic!("aboard view expected");
    };
    assert_eq!(station_npcs.len(), 2);
    assert_eq!(passers.len(), expected_passers);
    assert_eq!(
        passers
            .iter()
            .filter(|passer| passer.room == public_hall_room(station))
            .count(),
        18
    );
    assert!(
        passers
            .iter()
            .all(|passer| passer.alive && !passer.corpse_visible)
    );
    assert_eq!(station_npcs[0].handle, 1);
    clock.advance(step);
    let reply = send(
        &mut client,
        &Signed::IntentSubmit(SubmitBody {
            request: 1,
            intent_id: "station-local-rank-hit".into(),
            intent: ProtocolIntentBody {
                kind: "station.character.hit.report".into(),
                type_version: 1,
                payload: serde_json::json!({"handle": station_npcs[0].handle}),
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
        station_npcs: updated,
        ..
    } = client.conn.aboard(1).unwrap()
    else {
        panic!("aboard view expected");
    };
    assert_eq!(updated[0].hp, 1);
}

#[test]
fn a_moored_player_receives_the_recorded_port_plan() {
    let loaded = starting::load(&root()).expect("the starting world");
    let character = controlled(&loaded.kernel);
    let own = loaded.kernel.vessel_view(character).unwrap().vessel;
    let station = loaded.kernel.moored_at(own).expect("moored at the port");
    let expected: Vec<_> = loaded
        .kernel
        .docked_vessels_at(station)
        .into_iter()
        .collect();
    assert!(!expected.is_empty());
    assert!(
        expected
            .iter()
            .all(|vessel| !vessel.registration.is_empty())
    );
    let leaving = expected
        .iter()
        .find(|vessel| vessel.vessel != own)
        .unwrap()
        .vessel;
    let mut departed = loaded.kernel.clone();
    departed
        .record_world_fact(
            1,
            FactPayload::VesselDepartureOccurred {
                vessel: leaving,
                base: "test-departure".into(),
            },
        )
        .unwrap();
    assert!(
        !departed
            .docked_vessels_at(station)
            .iter()
            .any(|vessel| vessel.vessel == leaving)
    );
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(loaded.kernel),
        loaded.time,
        None,
        0,
        Some(loaded.layouts),
        loaded.items,
    );
    let client = open(&server, 1);
    let ServerMessage::Aboard {
        docked_vessels,
        passers,
        station_npcs,
        ..
    } = client.conn.aboard(1).unwrap()
    else {
        panic!("an aboard view was expected");
    };
    assert!(passers.len() > 6);
    assert_eq!(
        passers
            .iter()
            .filter(|passer| passer.room == public_hall_room(station))
            .count(),
        18
    );
    assert_eq!(station_npcs.len(), 2);
    assert_eq!(docked_vessels.len(), expected.len());
    for (actual, source) in docked_vessels.iter().zip(expected.iter()) {
        assert_eq!(
            (
                actual.dock,
                &actual.name,
                &actual.registration,
                &actual.vessel_class,
                actual.hull
            ),
            (
                source.dock,
                &source.name,
                &source.registration,
                &source.vessel_class,
                source.hull
            )
        );
    }
    assert!(
        docked_vessels
            .windows(2)
            .all(|pair| pair[0].dock < pair[1].dock)
    );
    assert!(client.conn.port_key().is_some());
    // Let the Godot integration test consume the actual server projection and recorded layout.
    if let Some(path) = std::env::var_os("PORT_SCENE_FIXTURE") {
        std::fs::write(
            path,
            serde_json::to_vec(&serde_json::json!({
                "aboard": client.conn.aboard(1).unwrap(),
                "port": client.conn.port_layout(1).unwrap().unwrap(),
            }))
            .unwrap(),
        )
        .unwrap();
    }
    let ServerMessage::PortLayout { dock, layout, .. } = client
        .conn
        .port_layout(1)
        .expect("the plan is generated")
        .expect("a moored vessel has a port")
    else {
        panic!("a port layout was expected");
    };
    assert!(dock > 0);
    assert_eq!(layout["id"], "kourou");
    assert_eq!(
        passers.len(),
        18 + 3 * layout["docks"].as_u64().unwrap() as usize
    );
    let footprints = layout["dock_footprints"].as_array().unwrap();
    for vessel in &docked_vessels {
        let capacity = footprints[(vessel.dock - 1) as usize].as_array().unwrap();
        assert!(vessel.hull[0] <= capacity[0].as_u64().unwrap());
        assert!(vessel.hull[1] <= capacity[1].as_u64().unwrap());
    }
    let ServerMessage::PortLayout { layout: again, .. } = client
        .conn
        .port_layout(2)
        .expect("the plan is read")
        .expect("the plan remains available")
    else {
        panic!("a port layout was expected");
    };
    assert_eq!(again, layout);
}

/// SM-T07: a client connected with that account obtains its position: the place of its
/// character, aboard its vessel.
#[test]
fn sm_t07_the_account_obtains_its_position() {
    let kernel = world().kernel.clone();
    let character = controlled(&kernel);
    let place = kernel.location_of(character).expect("a place");
    let probe = Probe {
        kernel: Arc::new(Mutex::new(kernel)),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(None::<HashMap<String, u64>>)),
        pause: Duration::ZERO,
    };
    let rig = world_rig_timed(probe, world().time);
    let mut client = open(&rig.server, 1);
    let reply = position(&mut client, 1);
    match reply.send {
        Some(ServerMessage::View {
            content: ViewContent::Position {
                place: answered, ..
            },
            ..
        }) => assert_eq!(answered, place.0),
        other => panic!("{other:?}"),
    }
}

/// SM-T05, option of the server: the database is refused before any listening.
#[test]
fn sm_t05_the_server_refuses_the_database() {
    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join("starting");
    std::fs::create_dir_all(&work).expect("a directory");
    let output = Command::new(env!("CARGO_BIN_EXE_server"))
        .args(["run", "--pg-config"])
        .arg(work.join("absent.json"))
        .arg("--data")
        .arg(root())
        .arg("--enrolments")
        .arg(work.join("enrolments.json"))
        .arg("--cert-out")
        .arg(work.join("cert.der"))
        .output()
        .expect("the server starts");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert_eq!(stderr.trim(), "world.database_not_supported");
    assert!(
        !work.join("cert.der").exists(),
        "nothing written before the refusal"
    );
}

/// The last shot at the station kills one of its anonymous passers.
fn kill_a_passer(kernel: &mut Kernel, character: EntityId, station: EntityId, tick: u64) {
    let (slot, _) = kernel.port_passer_slots(station)[0];
    kernel
        .submit_intent(
            tick,
            &Intent {
                intent_id: format!("{}:kill-{tick}", character.0),
                character,
                session_character: character,
                body: IntentBody::StationPasserHit {
                    slot,
                    x_mm: 1000,
                    y_mm: 1000,
                },
            },
        )
        .unwrap();
}

/// Apply the existing melee primitive until the configured knockout threshold.
fn police_master_player(
    kernel: &mut Kernel,
    character: EntityId,
    station: EntityId,
    officer: u64,
    start: u64,
) -> u64 {
    let layout: serde_json::Value =
        serde_json::from_str(kernel.place_layout(station).unwrap().1).unwrap();
    let punches = layout["knockout_punches"].as_u64().unwrap();
    let module = kernel.port_presence(character).unwrap().module;
    let hp = kernel.crew_hp(character);
    for hit in 0..punches {
        let tick = start + hit;
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("police-punch-{hit}"),
                    character,
                    session_character: character,
                    body: IntentBody::Contact {
                        kind: 2,
                        target: officer,
                        aux: 0,
                        station: true,
                        room: format!("port_{module}_room"),
                        shot: false,
                        counter: true,
                    },
                },
            )
            .unwrap();
        let state = kernel
            .contact_states(character, tick)
            .into_iter()
            .find(|state| state.kind == 8 && state.target == character.0)
            .unwrap();
        assert_eq!(state.hits, (hit + 1) as u32);
        assert_eq!(state.until > tick, hit + 1 == punches);
        assert!(!kernel.character_cuffed(character));
        assert_eq!(
            kernel.crew_hp(character),
            hp,
            "melee mastery does not remove hit points"
        );
        if hit + 1 < punches {
            let premature = Intent {
                intent_id: format!("premature-cuff-{hit}"),
                character,
                session_character: character,
                body: IntentBody::StationPoliceContact { officer },
            };
            assert_eq!(
                kernel.submit_intent(tick, &premature).unwrap_err().reason(),
                "police.target_not_mastered"
            );
        }
    }
    start + punches - 1
}

/// Test setup uses the ring hall to exercise a real door to its police post.
fn cuffed_port_world() -> (StartingWorld, EntityId, EntityId, u64) {
    let mut loaded = crewed_world().unwrap();
    let character = controlled(&loaded.kernel);
    let station = loaded
        .kernel
        .moored_at(loaded.kernel.vessel_view(character).unwrap().vessel)
        .unwrap();
    for (name, body) in [
        (
            "present",
            IntentBody::StationPresence {
                module: 0,
                x_mm: 1000,
                y_mm: 1000,
                armed: true,
                present: true,
            },
        ),
        (
            "shot",
            IntentBody::StationShotFired {
                module: 0,
                x_mm: 1000,
                y_mm: 1000,
            },
        ),
        (
            "holster",
            IntentBody::StationPresence {
                module: 0,
                x_mm: 1000,
                y_mm: 1000,
                armed: false,
                present: true,
            },
        ),
    ] {
        loaded
            .kernel
            .submit_intent(
                1,
                &Intent {
                    intent_id: name.into(),
                    character,
                    session_character: character,
                    body,
                },
            )
            .unwrap();
        if name == "shot" {
            kill_a_passer(&mut loaded.kernel, character, station, 1);
        }
    }
    loaded
        .kernel
        .advance_port_police(1, loaded.time.k, loaded.time.region_tick_ms)
        .unwrap();
    // The starting credits do not cover the bail: the station pays this character beforehand.
    let price = loaded.kernel.police_bail_amount(station).unwrap();
    loaded
        .kernel
        .inject_source_fact(
            1,
            kernel::Emitter::WorldEngine,
            kernel::TypeRef {
                name: "credit.bill.issued".into(),
                version: 1,
            },
            [
                ("debtor".into(), station.0 as i64),
                ("creditor".into(), character.0 as i64),
                ("amount".into(), 2 * price),
            ]
            .into_iter()
            .collect(),
        )
        .unwrap();
    let mastered_at = police_master_player(&mut loaded.kernel, character, station, 1, 1);
    loaded
        .kernel
        .submit_intent(
            mastered_at,
            &Intent {
                intent_id: "contact".into(),
                character,
                session_character: character,
                body: IntentBody::StationPoliceContact { officer: 1 },
            },
        )
        .unwrap();
    let wake = loaded
        .kernel
        .contact_states(character, mastered_at)
        .into_iter()
        .find(|state| state.kind == 8 && state.target == character.0)
        .unwrap()
        .until;
    (loaded, character, station, wake)
}

#[test]
fn a_player_knockout_is_projected_only_to_that_player() {
    let (loaded, character, _, wake) = cuffed_port_world();
    let other = loaded
        .kernel
        .vessel_view(character)
        .unwrap()
        .crew
        .into_iter()
        .find(|member| member.id != character)
        .expect("another crew member")
        .id;
    let control = Arc::new(Mutex::new(Some(HashMap::from([(
        ACCOUNT.into(),
        character.0,
    )]))));
    let probe = Probe {
        kernel: Arc::new(Mutex::new(loaded.kernel)),
        calls: Arc::default(),
        control: control.clone(),
        pause: Duration::ZERO,
    };
    let rig = world_rig_timed(probe, loaded.time);
    let client = open(&rig.server, 1);
    let own = client.conn.aboard(wake - 1).unwrap();
    let ServerMessage::Aboard { contacts, .. } = own else {
        panic!("aboard expected")
    };
    let knockout = contacts
        .iter()
        .find(|state| state.kind == 8)
        .expect("own knockout");
    assert!(knockout.target_is_me && !knockout.attacker_is_me);
    assert_eq!(knockout.target, None);
    assert_eq!(knockout.until, wake);
    let value = serde_json::to_value(knockout).unwrap();
    assert!(value.get("target").is_none() && value.get("attacker").is_none());
    *control.lock().unwrap() = Some(HashMap::from([(ACCOUNT.into(), other.0)]));
    let ServerMessage::Aboard { contacts, .. } = client.conn.aboard(wake - 1).unwrap() else {
        panic!("aboard expected")
    };
    assert!(
        contacts.iter().all(|state| state.kind != 8),
        "other player's knockout was exposed"
    );
}

#[test]
fn police_escort_and_bail_persist_conserve_credits_and_release_only_once() {
    let (mut loaded, character, station, wake) = cuffed_port_world();
    let intent = |name: &str, body| Intent {
        intent_id: format!("{}:{name}", character.0),
        character,
        session_character: character,
        body,
    };
    let post = loaded
        .kernel
        .port_police(station)
        .unwrap()
        .escort_post
        .unwrap();
    assert_ne!(post, 0, "ring hall has a separate local police room");
    let price = loaded.kernel.police_bail_amount(station).unwrap();
    assert_eq!(
        price,
        2_500 * 10_i64.pow(loaded.kernel.credit_unit().unwrap().1 as u32)
    );
    let before = loaded.kernel.credit_balance(character).unwrap();
    let port_before = loaded.kernel.credit_balance(station).unwrap();
    let pay = intent("bail", IntentBody::StationPoliceBail);
    assert_eq!(
        loaded
            .kernel
            .submit_intent(wake, &pay)
            .unwrap_err()
            .reason(),
        "police.not_at_post"
    );
    // Ring-to-hub lift is not a physical escort door, even when reception is in the ring.
    let (_, text) = loaded.kernel.place_layout(station).unwrap();
    let layout: serde_json::Value = serde_json::from_str(text).unwrap();
    let hub = u32::try_from(layout["lift"][1].as_u64().unwrap()).unwrap();
    let invalid = intent(
        "invalid-escort",
        IntentBody::StationPoliceEscort {
            module: hub,
            x_mm: 1000,
            y_mm: 1000,
            arrived: false,
        },
    );
    assert!(loaded.kernel.submit_intent(wake, &invalid).is_err());
    let early = intent(
        "early-arrival",
        IntentBody::StationPoliceEscort {
            module: 0,
            x_mm: 1000,
            y_mm: 1000,
            arrived: true,
        },
    );
    assert_eq!(
        loaded
            .kernel
            .submit_intent(wake, &early)
            .unwrap_err()
            .reason(),
        "police.not_at_post"
    );
    let progress = intent(
        "progress",
        IntentBody::StationPoliceEscort {
            module: post,
            x_mm: 1000,
            y_mm: 1000,
            arrived: false,
        },
    );
    loaded.kernel.submit_intent(wake, &progress).unwrap();
    assert!(matches!(
        loaded.kernel.intent_status(&progress),
        kernel::IntentStatus::Same(_)
    ));
    let log = loaded.kernel.fact_log().clone();
    loaded.kernel = Kernel::restore(&loaded.zero_snapshot, log.clone(), log.head()).unwrap();
    assert_eq!(loaded.kernel.port_presence(character).unwrap().module, post);
    assert!(loaded.kernel.character_cuffed(character));
    assert!(!loaded.kernel.port_police(station).unwrap().detained);
    assert!(loaded.kernel.submit_intent(wake + 1, &pay).is_err());
    let arrival = intent(
        "arrival",
        IntentBody::StationPoliceEscort {
            module: post,
            x_mm: 1500,
            y_mm: 1500,
            arrived: true,
        },
    );
    loaded.kernel.submit_intent(wake + 1, &arrival).unwrap();
    let log = loaded.kernel.fact_log().clone();
    loaded.kernel = Kernel::restore(&loaded.zero_snapshot, log.clone(), log.head()).unwrap();
    assert!(loaded.kernel.port_police(station).unwrap().detained);
    loaded.kernel.submit_intent(wake + 2, &pay).unwrap();
    assert!(matches!(
        loaded.kernel.intent_status(&pay),
        kernel::IntentStatus::Same(_)
    ));
    assert_eq!(
        loaded.kernel.credit_balance(character),
        Some(before - price)
    );
    assert_eq!(
        loaded.kernel.credit_balance(station),
        Some(port_before + price)
    );
    assert!(!loaded.kernel.character_cuffed(character));
    assert!(loaded.kernel.port_police(station).unwrap().closed);
    assert!(
        loaded
            .kernel
            .submit_intent(
                wake + 2,
                &intent("second-bail", IntentBody::StationPoliceBail)
            )
            .is_err()
    );
    assert_eq!(
        loaded.kernel.credit_balance(character),
        Some(before - price)
    );
    loaded
        .kernel
        .submit_intent(
            wake + 2,
            &intent(
                "released-controls",
                IntentBody::StationPresence {
                    module: post,
                    x_mm: 2000,
                    y_mm: 2000,
                    armed: true,
                    present: true,
                },
            ),
        )
        .unwrap();
    let log = loaded.kernel.fact_log().clone();
    loaded.kernel = Kernel::restore(&loaded.zero_snapshot, log.clone(), log.head()).unwrap();
    assert!(!loaded.kernel.character_cuffed(character));
    assert_eq!(
        loaded.kernel.credit_balance(character),
        Some(before - price)
    );
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(loaded.kernel),
        loaded.time,
        None,
        wake + 2,
        Some(loaded.layouts),
        loaded.items,
    );
    for _ in 0..2 {
        let mut client = open(&server, 1);
        let reply = send(
            &mut client,
            &Signed::IntentSubmit(SubmitBody {
                request: 1,
                intent_id: "bail".into(),
                intent: ProtocolIntentBody {
                    kind: "station.police.bail.pay".into(),
                    type_version: 1,
                    payload: serde_json::json!({}),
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
            "payment retry after reconnect: {reply:?}"
        );
        let ServerMessage::Aboard {
            me: Some(me),
            port_police: Some(police),
            ..
        } = client.conn.aboard(wake + 2).unwrap()
        else {
            panic!("aboard")
        };
        assert!(!me.cuffed && police.closed && !police.cuffed);
    }
}

#[test]
fn police_bail_without_available_funds_becomes_a_debt_and_an_expulsion() {
    let (mut loaded, character, station, wake) = cuffed_port_world();
    let post = loaded
        .kernel
        .port_police(station)
        .unwrap()
        .escort_post
        .unwrap();
    loaded
        .kernel
        .submit_intent(
            wake,
            &Intent {
                intent_id: "arrive".into(),
                character,
                session_character: character,
                body: IntentBody::StationPoliceEscort {
                    module: post,
                    x_mm: 1000,
                    y_mm: 1000,
                    arrived: true,
                },
            },
        )
        .unwrap();
    let price = loaded.kernel.police_bail_amount(station).unwrap();
    let balance = loaded.kernel.credit_balance(character).unwrap();
    loaded
        .kernel
        .inject_source_fact(
            wake,
            kernel::Emitter::WorldEngine,
            kernel::TypeRef {
                name: "credit.bill.issued".into(),
                version: 1,
            },
            [
                ("debtor".into(), character.0 as i64),
                ("creditor".into(), station.0 as i64),
                ("amount".into(), balance - price + 1),
            ]
            .into_iter()
            .collect(),
        )
        .unwrap();
    let held = loaded.kernel.credit_available(character).unwrap();
    assert!(held > 0 && held < price);
    let pay = |name: &str, body| Intent {
        intent_id: name.into(),
        character,
        session_character: character,
        body,
    };
    let kernel = &mut loaded.kernel;
    let bail = pay("poor-bail", IntentBody::StationPoliceBail);
    kernel.submit_intent(wake, &bail).unwrap();
    assert!(matches!(
        kernel.intent_status(&bail),
        kernel::IntentStatus::Same(_)
    ));
    assert_eq!(kernel.credit_available(character), Some(0));
    assert_eq!(kernel.fines_owed(character), price - held);
    let police = kernel.port_police(station).unwrap();
    assert!(police.cuffed && !police.detained && police.escort_post.is_none());
    walk_to_vessel(kernel, character, station, wake);
    assert!(!kernel.character_cuffed(character));
    assert!(kernel.port_closed_until(station, character).is_some());

    // The debt is taken whole, as soon as the character can pay it.
    let owed = price - held;
    kernel.advance_port_police(wake, 24, 60_000).unwrap();
    assert_eq!(kernel.fines_owed(character), owed);
    let bill = kernel::TypeRef {
        name: "credit.bill.issued".into(),
        version: 1,
    };
    let fields = [
        ("debtor".into(), i64::try_from(station.0).unwrap()),
        ("creditor".into(), i64::try_from(character.0).unwrap()),
        ("amount".into(), owed + 1),
    ];
    let engine = kernel::Emitter::WorldEngine;
    let fields = fields.into_iter().collect();
    kernel
        .inject_source_fact(wake, engine, bill, fields)
        .unwrap();
    kernel.advance_port_police(wake, 24, 60_000).unwrap();
    assert_eq!(kernel.fines_owed(character), 0);
    assert_eq!(kernel.credit_available(character), Some(1));
}

/// The officers walk the character to a dock, one module at a time.
fn walk_to_vessel(kernel: &mut Kernel, character: EntityId, station: EntityId, tick: u64) {
    let layout: serde_json::Value =
        serde_json::from_str(kernel.place_layout(station).unwrap().1).unwrap();
    let modules = layout["modules"].as_array().unwrap();
    let find = |id: u64| {
        modules
            .iter()
            .find(|module| module["id"].as_u64() == Some(id))
            .unwrap()
    };
    let start = u64::from(kernel.port_presence(character).unwrap().module);
    let mut pending = std::collections::VecDeque::from([vec![start]]);
    let mut seen = vec![start];
    let path = loop {
        let path = pending.pop_front().expect("a way to a dock");
        let last = *path.last().unwrap();
        if find(last)["role"] == "berth" {
            break path;
        }
        let mut next: Vec<u64> = find(last)["joints"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|joint| joint["peer"].as_u64())
            .collect();
        if let Some(pair) = layout["lift"].as_array() {
            let pair: Vec<u64> = pair.iter().filter_map(|id| id.as_u64()).collect();
            if pair.contains(&last) {
                next.extend(pair);
            }
        }
        for id in next {
            if !seen.contains(&id) {
                seen.push(id);
                pending.push_back([path.clone(), vec![id]].concat());
            }
        }
    };
    for (rank, module) in path.iter().enumerate() {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("{}:walk-{tick}-{rank}", character.0),
                    character,
                    session_character: character,
                    body: IntentBody::StationPoliceEscort {
                        module: u32::try_from(*module).unwrap(),
                        x_mm: 1000,
                        y_mm: 1000,
                        arrived: rank + 1 == path.len(),
                    },
                },
            )
            .unwrap();
    }
}

/// IP-T10 to IP-T13: what the officers do follows what the shots did.
#[test]
fn the_police_reminds_then_fines_then_expels() {
    let loaded = crewed_world().unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let station = kernel
        .moored_at(kernel.vessel_view(character).unwrap().vessel)
        .unwrap();
    let scale = 10_i64.pow(u32::try_from(kernel.credit_unit().unwrap().1).unwrap());
    let act = |kernel: &mut Kernel, tick: u64, name: &str, body: IntentBody| {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("{name}-{tick}"),
                    character,
                    session_character: character,
                    body,
                },
            )
            .map(|_| ())
            .map_err(|refusal| refusal.reason())
    };
    let presence = |armed, present| IntentBody::StationPresence {
        module: 0,
        x_mm: 1000,
        y_mm: 1000,
        armed,
        present,
    };
    let shot = || IntentBody::StationShotFired {
        module: 0,
        x_mm: 1000,
        y_mm: 1000,
    };
    let before = kernel.credit_balance(character).unwrap();

    // A shot in a wall, the weapon put away: a reminder of the law, nothing to pay.
    act(&mut kernel, 1, "draw", presence(true, true)).unwrap();
    act(&mut kernel, 1, "shot", shot()).unwrap();
    act(&mut kernel, 2, "holster", presence(false, true)).unwrap();
    kernel.advance_port_police(2, 24, 60_000).unwrap();
    assert!(!kernel.port_police(station).unwrap().closed);
    let contact = IntentBody::StationPoliceContact { officer: 1 };
    assert_eq!(
        kernel.police_gravity(station),
        Some(kernel::Gravity::Harmless)
    );
    kernel.advance_port_police(6, 24, 60_000).unwrap();
    let police = kernel.port_police(station).unwrap();
    assert!(police.closed && !police.cuffed, "{police:?}");
    let sanction = |amount, owed| Some(kernel::PortSanction { amount, owed });
    assert_eq!(police.sanction, sanction(0, 0));
    assert_eq!(kernel.credit_balance(character), Some(before));

    // Again: a fine, still without handcuffs.
    act(&mut kernel, 10, "draw", presence(true, true)).unwrap();
    act(&mut kernel, 10, "shot", shot()).unwrap();
    act(&mut kernel, 11, "holster", presence(false, true)).unwrap();
    kernel.advance_port_police(15, 24, 60_000).unwrap();
    let police = kernel.port_police(station).unwrap();
    let fine = 300 * scale;
    let paid = fine.min(before);
    assert!(police.closed && !police.cuffed, "{police:?}");
    assert_eq!(police.sanction, sanction(fine, fine - paid));
    assert_eq!(kernel.credit_balance(character), Some(before - paid));

    // The weapon kept out after the warnings: handcuffs, a heavier fine and expulsion.
    act(&mut kernel, 20, "draw", presence(true, true)).unwrap();
    act(&mut kernel, 20, "shot", shot()).unwrap();
    kernel.advance_port_police(40, 24, 60_000).unwrap();
    assert!(kernel.port_police(station).unwrap().fired);
    assert_eq!(
        kernel.police_gravity(station),
        Some(kernel::Gravity::Serious)
    );
    let mastered = police_master_player(&mut kernel, character, station, 1, 41);
    let held = kernel.credit_available(character).unwrap();
    act(&mut kernel, mastered, "cuff", contact).unwrap();
    let fine = 1_000 * scale;
    let owed = fine - fine.min(held);
    let police = kernel.port_police(station).unwrap();
    assert!(police.cuffed && police.escort_post.is_none());
    assert_eq!(police.sanction, sanction(fine, owed));
    assert_eq!(
        kernel.credit_available(character),
        Some(held - (fine - owed))
    );
    assert_eq!(kernel.fines_owed(character), owed);
    let wake = kernel
        .contact_states(character, mastered)
        .into_iter()
        .find(|state| state.kind == 8 && state.target == character.0)
        .unwrap()
        .until;
    walk_to_vessel(&mut kernel, character, station, wake);
    let police = kernel.port_police(station).unwrap();
    assert!(police.closed && !police.cuffed);
    assert!(!kernel.port_presence(character).unwrap().present);
    let until = kernel.port_closed_until(station, character).unwrap();
    assert_eq!(until, wake + 24 * 60, "a day of world time");
    assert_eq!(
        act(&mut kernel, until - 1, "back", presence(false, true)),
        Err("police.expelled")
    );
    act(&mut kernel, until, "back", presence(false, true)).unwrap();

    let log = kernel.fact_log().clone();
    let head = log.head();
    let replayed = Kernel::restore(&loaded.zero_snapshot, log, head).unwrap();
    assert_eq!(
        replayed.port_closed_until(station, character),
        Some(until),
        "a replay keeps the expulsion"
    );
}

#[test]
fn the_police_sends_reinforcements_then_wants_the_killer() {
    let loaded = crewed_world().unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let station = kernel
        .moored_at(kernel.vessel_view(character).unwrap().vessel)
        .unwrap();
    let inhabitants = |kernel: &Kernel| -> i64 {
        kernel
            .population()
            .cohorts()
            .filter(|(_, cohort)| cohort.station == station)
            .map(|(_, cohort)| cohort.headcount)
            .sum()
    };
    let layout: serde_json::Value =
        serde_json::from_str(kernel.place_layout(station).unwrap().1).unwrap();
    let share = layout["police_inhabitants_per_officer"].as_i64().unwrap();
    let people = inhabitants(&kernel);
    let strength = usize::try_from(people / share).unwrap().max(2);
    let scale = 10_i64.pow(u32::try_from(kernel.credit_unit().unwrap().1).unwrap());
    let act = |kernel: &mut Kernel, tick: u64, name: &str, body: IntentBody| {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("{name}-{tick}"),
                    character,
                    session_character: character,
                    body,
                },
            )
            .map(|_| ())
            .map_err(|refusal| refusal.reason())
    };
    let presence = |armed, present| IntentBody::StationPresence {
        module: 0,
        x_mm: 1000,
        y_mm: 1000,
        armed,
        present,
    };
    let living = |kernel: &Kernel| -> Vec<u64> {
        kernel
            .police_seen(station)
            .into_iter()
            .filter(|(_, id, _)| kernel.crew_hp(*id) != Some(0))
            .map(|(handle, _, _)| handle)
            .collect()
    };

    let mut tick = 1;
    let mut waves = Vec::new();
    let mut killed = 0;
    loop {
        let officers = living(&kernel);
        waves.push(officers.len());
        for handle in &officers {
            while living(&kernel).contains(handle) {
                act(
                    &mut kernel,
                    tick,
                    &format!("draw-{handle}"),
                    presence(true, true),
                )
                .unwrap();
                act(
                    &mut kernel,
                    tick,
                    &format!("shot-{handle}"),
                    IntentBody::StationShotFired {
                        module: 0,
                        x_mm: 1000,
                        y_mm: 1000,
                    },
                )
                .unwrap();
                let hit = IntentBody::StationCharacterHit { handle: *handle };
                act(&mut kernel, tick, &format!("hit-{handle}"), hit).unwrap();
                tick += 1;
            }
            killed += 1;
        }
        assert!(
            living(&kernel).is_empty(),
            "{:?}",
            kernel.police_seen(station)
        );
        kernel.advance_port_police(tick, 24, 60_000).unwrap();
        kernel.advance_port_police(tick + 2, 24, 60_000).unwrap();
        tick += 3;
        if living(&kernel).is_empty() {
            break;
        }
    }
    assert_eq!(killed, strength, "{waves:?}");

    // Nobody left: the counters close and the authority wants the killer, one bail per death.
    let bail = 2_500 * scale * i64::try_from(killed).unwrap();
    assert!(kernel.port_police(station).unwrap().closed);
    assert_eq!(kernel.wanted_at(station, character), Some(bail));
    assert_eq!(
        act(&mut kernel, tick, "terminal", IntentBody::TerminalOpen),
        Err("police.wanted")
    );

    // A day later two inhabitants took the post, and they go and stop the killer.
    act(&mut kernel, tick, "holster", presence(false, true)).unwrap();
    let day = 24 * 60;
    kernel.advance_port_police(tick + 10, 24, 60_000).unwrap();
    assert!(living(&kernel).is_empty());
    let relief = tick + day;
    kernel.advance_to(relief).unwrap();
    kernel.advance_port_police(relief, 24, 60_000).unwrap();
    assert_eq!(living(&kernel).len(), 2);
    let police = kernel.port_police(station).unwrap();
    assert!(!police.closed && police.wanted, "{police:?}");
    assert_eq!(kernel.police_gravity(station), Some(kernel::Gravity::Fatal));
    assert_eq!(kernel.police_bail_amount(station), Some(bail));

    let log = kernel.fact_log().clone();
    let head = log.head();
    let replayed = Kernel::restore(&loaded.zero_snapshot, log, head).unwrap();
    assert_eq!(replayed.police_seen(station), kernel.police_seen(station));
    assert_eq!(replayed.wanted_at(station, character), Some(bail));

    // The notice holds in the places of the same authority only.
    let authority = kernel.police_authority(station);
    let places: Vec<EntityId> = kernel
        .population()
        .cohorts()
        .map(|(_, cohort)| cohort.station)
        .collect();
    assert!(
        places
            .iter()
            .any(|place| kernel.police_authority(*place) != authority)
    );
    for place in places {
        let same = kernel.police_authority(place) == authority;
        assert_eq!(kernel.wanted_at(place, character), same.then_some(bail));
    }

    // Beyond the means of the killer, the bail becomes a debt and settles the notice.
    let officer = living(&kernel)[0];
    let mastered = police_master_player(&mut kernel, character, station, officer, relief + 1);
    act(
        &mut kernel,
        mastered,
        "cuff",
        IntentBody::StationPoliceContact { officer },
    )
    .unwrap();
    let wake = kernel
        .contact_states(character, mastered)
        .into_iter()
        .find(|state| state.kind == 8 && state.target == character.0)
        .unwrap()
        .until;
    let post = kernel.port_police(station).unwrap().escort_post.unwrap();
    let arrival = IntentBody::StationPoliceEscort {
        module: post,
        x_mm: 1000,
        y_mm: 1000,
        arrived: true,
    };
    act(&mut kernel, wake, "arrive", arrival).unwrap();
    act(&mut kernel, wake, "bail", IntentBody::StationPoliceBail).unwrap();
    assert!(kernel.fines_owed(character) > 0);
    assert_eq!(kernel.wanted_at(station, character), None);
    assert!(kernel.wanted_notices(character).is_empty());
    walk_to_vessel(&mut kernel, character, station, wake);
    assert!(kernel.port_closed_until(station, character).is_some());
}

#[test]
fn reinforcements_warn_once_then_fire_until_the_weapon_is_put_away() {
    let mut kernel = crewed_world().unwrap().kernel;
    let character = controlled(&kernel);
    let station = kernel
        .moored_at(kernel.vessel_view(character).unwrap().vessel)
        .unwrap();
    let act = |kernel: &mut Kernel, tick: u64, name: &str, body: IntentBody| {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("{name}-{tick}"),
                    character,
                    session_character: character,
                    body,
                },
            )
            .unwrap();
    };
    let presence = |armed| IntentBody::StationPresence {
        module: 0,
        x_mm: 1000,
        y_mm: 1000,
        armed,
        present: true,
    };
    let mut tick = 1;
    for (handle, id, _) in kernel.police_seen(station) {
        while kernel.crew_hp(id) != Some(0) {
            act(&mut kernel, tick, "draw", presence(true));
            act(
                &mut kernel,
                tick,
                "shot",
                IntentBody::StationShotFired {
                    module: 0,
                    x_mm: 1000,
                    y_mm: 1000,
                },
            );
            act(
                &mut kernel,
                tick,
                "hit",
                IntentBody::StationCharacterHit { handle },
            );
            tick += 1;
        }
    }
    let hp = kernel.crew_hp(character).unwrap();
    let mut seen = Vec::new();
    while kernel.port_police(station).unwrap().wave_shots < 2 {
        kernel.advance_port_police(tick, 24, 60_000).unwrap();
        let police = kernel.port_police(station).unwrap();
        seen.push((police.wave, police.warnings, police.wave_shots));
        tick += 1;
        assert!(tick < 100, "{seen:?}");
    }
    assert!(seen.contains(&(1, 1, 0)), "{seen:?}");
    assert!(
        seen.iter()
            .all(|(wave, warnings, _)| *wave == 0 || *warnings <= 1)
    );
    assert!(kernel.crew_hp(character).unwrap() < hp);

    act(&mut kernel, tick, "holster", presence(false));
    let hp = kernel.crew_hp(character);
    kernel.advance_port_police(tick + 20, 24, 60_000).unwrap();
    assert_eq!(kernel.crew_hp(character), hp);
    assert_eq!(kernel.port_police(station).unwrap().wave, 1);
}

#[test]
fn fleeing_after_defying_the_police_brings_the_fine_and_the_expulsion() {
    let mut kernel = crewed_world().unwrap().kernel;
    let character = controlled(&kernel);
    let station = kernel
        .moored_at(kernel.vessel_view(character).unwrap().vessel)
        .unwrap();
    let act = |kernel: &mut Kernel, tick: u64, name: &str, body: IntentBody| {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("{name}-{tick}"),
                    character,
                    session_character: character,
                    body,
                },
            )
            .map(|_| ())
            .map_err(|refusal| refusal.reason())
    };
    let presence = |armed, present| IntentBody::StationPresence {
        module: 0,
        x_mm: 1000,
        y_mm: 1000,
        armed,
        present,
    };
    act(&mut kernel, 1, "draw", presence(true, true)).unwrap();
    act(
        &mut kernel,
        1,
        "shot",
        IntentBody::StationShotFired {
            module: 0,
            x_mm: 1000,
            y_mm: 1000,
        },
    )
    .unwrap();
    let mut tick = 1;
    while !kernel.port_police(station).unwrap().fired {
        tick += 1;
        assert!(tick < 100, "the police fires on a weapon kept out");
        kernel.advance_port_police(tick, 24, 60_000).unwrap();
    }
    assert_eq!(
        kernel.police_gravity(station),
        Some(kernel::Gravity::Serious)
    );
    let scale = 10_i64.pow(u32::try_from(kernel.credit_unit().unwrap().1).unwrap());
    let before = kernel.credit_balance(character).unwrap() - kernel.fines_owed(character);
    act(&mut kernel, tick, "leave", presence(false, false)).unwrap();
    let left = tick + 20;
    kernel.advance_port_police(left, 24, 60_000).unwrap();
    let after = kernel.credit_balance(character).unwrap() - kernel.fines_owed(character);
    assert_eq!(before - after, 1_000 * scale);
    assert_eq!(kernel.wanted_at(station, character), None);
    assert_eq!(
        kernel.port_closed_until(station, character),
        Some(left + 24 * 60)
    );
    assert_eq!(
        act(&mut kernel, left + 1, "back", presence(false, true)),
        Err("police.expelled")
    );
}

#[test]
fn door_fault_is_repaired_by_the_player_and_survives_replay() {
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let intent = |name: &str, generation: u32, action: kernel::DoorAction| Intent {
        intent_id: name.into(),
        character,
        session_character: character,
        body: IntentBody::Door {
            station: true,
            first: "hall".into(),
            second: "dock-1".into(),
            side: 0,
            generation,
            action,
        },
    };
    kernel.advance_port_police(1, 24, 60_000).unwrap();
    kernel
        .submit_intent(1, &intent("hit", 0, kernel::DoorAction::Hit))
        .unwrap();
    let doors = kernel.door_conditions(character, true);
    assert_eq!(
        (doors.len(), doors[0].broken, doors[0].generation),
        (1, 1, 1)
    );
    // A stale generation and a second shot on the same box are refused.
    assert!(
        kernel
            .submit_intent(1, &intent("stale", 0, kernel::DoorAction::Repair))
            .is_err()
    );
    assert!(
        kernel
            .submit_intent(1, &intent("again", 1, kernel::DoorAction::Hit))
            .is_err()
    );
    kernel
        .submit_intent(2, &intent("repair", 1, kernel::DoorAction::Repair))
        .unwrap();
    assert!(
        kernel
            .submit_intent(2, &intent("twice", 1, kernel::DoorAction::Repair))
            .is_err()
    );
    let due = kernel.door_conditions(character, true)[0].repair_due;
    assert!(
        (4..=6).contains(&due),
        "5 to 10 s at 24 ticks per minute: {due}"
    );
    kernel.advance_port_police(due - 1, 24, 60_000).unwrap();
    assert_eq!(kernel.door_conditions(character, true)[0].broken, 1);
    kernel.advance_port_police(due, 24, 60_000).unwrap();
    let door = &kernel.door_conditions(character, true)[0];
    assert_eq!((door.broken, door.repair_due, door.generation), (0, 0, 1));
}

#[test]
fn door_repair_needs_a_carried_toolkit() {
    let loaded = crewed_world().unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let vessel = kernel.location_of(character).expect("the player is aboard");
    let crewmate = kernel
        .characters_at(vessel)
        .into_iter()
        .map(|(id, _)| id)
        .find(|id| *id != character)
        .expect("a crewmate aboard");
    assert!(kernel.personal_items().can_repair(character));
    assert!(!kernel.personal_items().can_repair(crewmate));
    let door = |actor: EntityId, name: &str, generation: u32, action: kernel::DoorAction| Intent {
        intent_id: name.into(),
        character: actor,
        session_character: actor,
        body: IntentBody::Door {
            station: true,
            first: "hall".into(),
            second: "dock-1".into(),
            side: 0,
            generation,
            action,
        },
    };
    kernel.advance_port_police(1, 24, 60_000).unwrap();
    kernel
        .submit_intent(1, &door(character, "hit", 0, kernel::DoorAction::Hit))
        .unwrap();
    let before = kernel.fact_log().len();
    assert_eq!(
        kernel
            .submit_intent(2, &door(crewmate, "repair", 1, kernel::DoorAction::Repair))
            .map(|_| ()),
        Err(kernel::IntentRejection::Projectile(
            "door.repair_needs_tool"
        ))
    );
    assert_eq!(kernel.fact_log().len(), before);
    assert_eq!(kernel.door_conditions(character, true)[0].broken, 1);
}

#[test]
fn door_worker_flees_resumes_after_the_delay_and_can_die() {
    use kernel::DoorAction::*;
    let loaded = starting::load(&root()).unwrap();
    let mut kernel = loaded.kernel;
    let character = controlled(&kernel);
    let act = |kernel: &mut Kernel, tick: u64, name: &str, generation: u32, action| {
        kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: format!("{name}-{tick}"),
                    character,
                    session_character: character,
                    body: IntentBody::Door {
                        station: true,
                        first: "hall".into(),
                        second: "dock-1".into(),
                        side: 1,
                        generation,
                        action,
                    },
                },
            )
            .is_ok()
    };
    kernel.advance_port_police(1, 24, 60_000).unwrap();
    assert!(act(&mut kernel, 1, "hit", 0, Hit));
    assert!(kernel.door_conditions(character, true)[0].worker_active);
    assert!(act(&mut kernel, 1, "arrive", 1, WorkerArrived));
    assert!(kernel.door_conditions(character, true)[0].repair_worker);
    assert!(act(&mut kernel, 2, "flee", 1, WorkerFlee));
    let door = &kernel.door_conditions(character, true)[0];
    assert!(!door.repairing);
    // 15 s at 24 ticks per minute is 6 ticks.
    assert_eq!(door.resume_due, 8);
    assert!(!act(&mut kernel, 7, "early", 1, WorkerArrived));
    assert!(act(&mut kernel, 8, "arrive", 1, WorkerArrived));
    assert!(act(&mut kernel, 9, "hit", 1, WorkerHit));
    assert!(act(&mut kernel, 9, "hit-2", 1, WorkerHit));
    assert!(act(&mut kernel, 9, "hit-3", 1, WorkerHit));
    let door = &kernel.door_conditions(character, true)[0];
    assert_eq!(
        (door.worker_hp, door.worker_active, door.repairing),
        (0, false, false)
    );
    assert!(!act(&mut kernel, 10, "arrive", 1, WorkerArrived));
    kernel.advance_port_police(100, 24, 60_000).unwrap();
    assert_eq!(kernel.door_conditions(character, true)[0].broken, 2);
}

#[test]
fn the_personal_items_view_carries_the_catalogue_description_of_each_item() {
    let loaded = crewed_world().unwrap();
    let catalogue: Vec<serde_json::Value> = serde_json::from_str(
        &std::fs::read_to_string(root().join("data/catalogue/objet.json")).unwrap(),
    )
    .unwrap();
    let clock = Arc::new(ManualClock::default());
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
        Box::new(loaded.kernel),
        loaded.time,
        None,
        0,
        Some(loaded.layouts),
        loaded.items,
    );
    let mut client = open(&server, 1);
    // One tick of world time before the order: 60 s at k = 1.
    clock.advance(60_000);
    send(
        &mut client,
        &Signed::IntentSubmit(SubmitBody {
            request: 1,
            intent_id: "enter-private-cabin".into(),
            intent: ProtocolIntentBody {
                kind: "character.room.move".into(),
                type_version: 1,
                payload: serde_json::json!({"room": "cabin_2"}),
            },
        }),
    );
    let reply = send(
        &mut client,
        &Signed::Query(protocol::message::QueryBody::PersonalItems { request: 2 }),
    );
    let Some(ServerMessage::View {
        content: ViewContent::PersonalItems { items, .. },
        ..
    }) = reply.send
    else {
        panic!("personal items view expected: {:?}", reply.send);
    };
    assert!(!items.is_empty(), "the starting character carries items");
    for item in items {
        let row = catalogue
            .iter()
            .find(|row| {
                row["id"].as_str().and_then(|id| id.parse::<u64>().ok()) == Some(item.item_type)
            })
            .expect("the item type is in the catalogue");
        assert_eq!(item.designation, row["designation"].as_str().unwrap());
        assert_eq!(item.sprite, row["sprite"].as_str().unwrap_or_default());
        let client_functions: Vec<String> = row["fonctions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|f| f.as_object().unwrap().keys().next().cloned())
            .filter(|name| world::CLIENT_FUNCTIONS.contains(&name.as_str()))
            .collect();
        assert_eq!(item.functions, client_functions);
        let uses: Vec<(String, serde_json::Value)> = row["fonctions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|f| f.as_object().unwrap().iter().next())
            .map(|(name, params)| (name.clone(), params.clone()))
            .collect();
        let sent: Vec<(String, serde_json::Value)> = item
            .uses
            .iter()
            .map(|u| (u.name.clone(), serde_json::to_value(&u.params).unwrap()))
            .collect();
        assert_eq!(sent, uses, "every catalogue function, with its parameters");
        assert!(item.owned, "the starting character owns what it carries");
    }
}

/// The aboard message names the client functions of the carried items, such as reading the
/// time on a watch, from the catalogue entries of their types.
#[test]
fn the_aboard_message_names_the_client_functions_of_the_carried_items() {
    let loaded = starting::load(&root()).unwrap();
    let character = controlled(&loaded.kernel);
    let (item_id, item_type) = loaded
        .kernel
        .personal_items()
        .instances()
        .find_map(|item| match item.location {
            kernel::ItemLocation::Carried(owner) if owner == character => {
                Some((item.id.0, item.item_type.0))
            }
            _ => None,
        })
        .expect("the starting character carries an item");
    let mut sources = world::starting::load(&root()).unwrap().sources;
    let row = sources
        .catalogue
        .get_mut("objet")
        .unwrap()
        .rows
        .iter_mut()
        .find(|row| row["id"].as_str().and_then(|id| id.parse::<u64>().ok()) == Some(item_type))
        .expect("the carried type is in the catalogue");
    row["fonctions"] = serde_json::json!([{"lire_heure": {}}, {"porter": {}}]);
    let clock = Arc::new(ManualClock::default());
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        clock.clone(),
        Box::new(CountingEntropy::default()),
        Box::new(loaded.kernel),
        loaded.time,
        None,
        0,
        Some(loaded.layouts),
        world::item_looks::ItemLooks::load(&sources),
    );
    let client = open(&server, 1);
    let Some(ServerMessage::Aboard { me: Some(me), .. }) = client.conn.aboard(0) else {
        panic!("aboard with whereabouts");
    };
    assert!(serde_json::to_value(&me).unwrap().get("id").is_none());
    assert!(me.carried.iter().any(|item| item.item == item_id));
    assert_eq!(me.functions, ["lire_heure"]);
}

/// Test setup puts the real controlled character in a generated canteen, without a walk fixture.
fn canteen_customer() -> (Kernel, EntityId, EntityId, u32) {
    customer_in("cantine")
}

/// The function of a port module, and the kiosks it gathers when it is a market place.
fn rooms_of(module: &serde_json::Value) -> impl Iterator<Item = &str> {
    let kiosks = module["places"].as_array().into_iter().flatten();
    std::iter::once(&module["function"])
        .chain(kiosks)
        .filter_map(|room| room.as_str())
}

/// The same for any room function of the port where the character's vessel is moored.
fn customer_in(function: &str) -> (Kernel, EntityId, EntityId, u32) {
    let mut kernel = world().kernel.clone();
    let character = controlled(&kernel);
    let vessel = kernel.vessel_view(character).unwrap().vessel;
    let station = kernel.moored_at(vessel).unwrap();
    let layout: serde_json::Value =
        serde_json::from_str(kernel.place_layout(station).unwrap().1).unwrap();
    let module = layout["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| rooms_of(module).any(|room| room == function))
        .unwrap()["id"]
        .as_u64()
        .unwrap() as u32;
    kernel
        .submit_intent(
            1,
            &Intent {
                intent_id: "canteen-arrival".into(),
                character,
                session_character: character,
                body: IntentBody::StationPresence {
                    module,
                    x_mm: 1000,
                    y_mm: 1000,
                    armed: false,
                    present: true,
                },
            },
        )
        .unwrap();
    kernel.advance_to(1).unwrap();
    (kernel, character, station, module)
}

#[test]
fn canteen_meal_pays_the_station_once_and_never_takes_individual_food_stock() {
    let (mut kernel, character, station, module) = canteen_customer();
    let player_before = kernel.credit_balance(character).unwrap();
    let port_before = kernel.credit_balance(station).unwrap();
    let stock: Vec<_> = (0..100)
        .map(|good| kernel.station_stock(station, good))
        .collect();
    let layout: serde_json::Value =
        serde_json::from_str(kernel.place_layout(station).unwrap().1).unwrap();
    let price = layout["canteen_price_credits"].as_i64().unwrap()
        * 10_i64.pow(kernel.credit_unit().unwrap().1 as u32);
    let id = format!("{}:canteen-payment", character.0);
    let order = Intent {
        intent_id: id,
        character,
        session_character: character,
        body: IntentBody::CanteenMealOrder { module },
    };
    let snapshot = kernel.snapshot(1).unwrap();
    let start = kernel.fact_log().facts().len();
    kernel.submit_intent(2, &order).unwrap();
    assert_eq!(
        kernel.credit_balance(character),
        Some(player_before - price)
    );
    assert_eq!(kernel.credit_balance(station), Some(port_before + price));
    assert_eq!(
        stock,
        (0..100)
            .map(|good| kernel.station_stock(station, good))
            .collect::<Vec<_>>()
    );
    let added = &kernel.fact_log().facts()[start..];
    assert_eq!(
        added[added.len() - 2].fact_type(),
        "station.canteen.meal.purchased"
    );
    assert_eq!(added[added.len() - 1].fact_type(), "credit.bill.issued");
    assert!(added.iter().all(|fact| matches!(
        fact.fact_type(),
        "station.canteen.meal.purchased" | "credit.bill.issued"
    )));
    assert!(matches!(
        kernel.intent_status(&order),
        kernel::IntentStatus::Same(_)
    ));
    let mut changed = order.clone();
    changed.body = IntentBody::CanteenMealOrder { module: module + 1 };
    assert!(matches!(
        kernel.intent_status(&changed),
        kernel::IntentStatus::Different(_)
    ));
    let log = kernel.fact_log().clone();
    let restored = Kernel::restore(&snapshot, log.clone(), log.head()).unwrap();
    assert_eq!(
        restored.credit_balance(character),
        kernel.credit_balance(character)
    );
    assert_eq!(
        restored.credit_balance(station),
        kernel.credit_balance(station)
    );
    assert!(matches!(
        restored.intent_status(&order),
        kernel::IntentStatus::Same(_)
    ));
    // Reconnected wire clients resend the same intention; the server must not submit it twice.
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(restored),
        world().time,
        None,
        1,
        None,
        world().items.clone(),
    );
    for _ in 0..2 {
        let mut client = open(&server, 1);
        let reply = send(
            &mut client,
            &Signed::IntentSubmit(SubmitBody {
                request: 1,
                intent_id: "canteen-payment".into(),
                intent: ProtocolIntentBody {
                    kind: "station.canteen.meal.order".into(),
                    type_version: 1,
                    payload: serde_json::json!({"module": module}),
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
        let reply = send(
            &mut client,
            &Signed::Query(protocol::message::QueryBody::Balance { request: 2 }),
        );
        assert!(
            matches!(reply.send, Some(ServerMessage::View { content: ViewContent::Balance { balance, .. }, .. }) if balance == player_before - price),
            "{reply:?}"
        );
    }
}

/// CO-T07 through the wire: a client that resends its order pays once.
#[test]
fn a_shop_order_resent_by_the_client_is_paid_once() {
    let start = &world().kernel;
    let vessel = start.vessel_view(controlled(start)).unwrap().vessel;
    let port: serde_json::Value = serde_json::from_str(
        start
            .place_layout(start.moored_at(vessel).unwrap())
            .unwrap()
            .1,
    )
    .unwrap();
    let functions: Vec<_> = port["modules"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(rooms_of)
        .collect();
    let (offer, shop, price) = start
        .personal_items()
        .offers()
        .find(|(_, offer)| functions.contains(&offer.shop.as_str()))
        .map(|(id, offer)| (id, offer.shop.clone(), offer.price_credits))
        .expect("a shop of this port sells something");
    let (kernel, character, _, module) = customer_in(&shop);
    let before = kernel.credit_balance(character).unwrap();
    let unit = 10_i64.pow(kernel.credit_unit().unwrap().1 as u32);
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(kernel),
        world().time,
        None,
        1,
        None,
        world().items.clone(),
    );
    for _ in 0..2 {
        let mut client = open(&server, 1);
        let reply = send(
            &mut client,
            &Signed::IntentSubmit(SubmitBody {
                request: 1,
                intent_id: "shop-payment".into(),
                intent: ProtocolIntentBody {
                    kind: "station.shop.item.order".into(),
                    type_version: 1,
                    payload: serde_json::json!({"module": module, "offer": offer}),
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
        let reply = send(
            &mut client,
            &Signed::Query(protocol::message::QueryBody::Balance { request: 2 }),
        );
        assert!(
            matches!(reply.send, Some(ServerMessage::View { content: ViewContent::Balance { balance, .. }, .. }) if balance == before - price as i64 * unit),
            "{reply:?}"
        );
    }
}

/// The port tells the player what its shipyard sells and which vessels it owns there; the
/// counter's two orders reach the kernel, which answers with its own refusals.
#[test]
fn the_shipyard_counter_shows_its_vessels_and_takes_orders_through_the_wire() {
    let shop = world()
        .kernel
        .vessel_offers()
        .next()
        .unwrap()
        .1
        .shop
        .clone();
    let (kernel, character, station, module) = customer_in(&shop);
    let vessel = kernel.vessel_view(character).unwrap().vessel;
    let server = Server::with_restored_world_and_layouts(
        enrolments_of(&[(ACCOUNT, 1)]),
        Arc::new(ManualClock::default()),
        Box::new(CountingEntropy::default()),
        Box::new(kernel),
        world().time,
        None,
        1,
        None,
        world().items.clone(),
    );
    let mut client = open(&server, 1);
    let key = client.conn.port_key().unwrap();
    assert_eq!(key.station, station);
    let ServerMessage::PortLayout {
        vessel_offers,
        equipment_offers,
        owned_vessels,
        ..
    } = client.conn.port_layout(1).unwrap().unwrap()
    else {
        panic!("a port layout was expected");
    };
    assert_eq!(vessel_offers.len(), world().kernel.vessel_offers().count());
    assert!(vessel_offers.iter().all(|sold| sold.shop == shop));
    assert_eq!(owned_vessels, key.owned_vessels);
    assert_eq!(equipment_offers, key.equipment_offers);
    assert!(!equipment_offers.is_empty());
    assert!(
        equipment_offers
            .iter()
            .all(|sold| sold.shop == shop && sold.fitting_ms > 0 && !sold.changes.is_empty())
    );
    let part = equipment_offers
        .iter()
        .max_by_key(|sold| sold.price_credits)
        .unwrap()
        .offer;
    let [own] = owned_vessels.as_slice() else {
        panic!("the player starts with one vessel: {owned_vessels:?}");
    };
    assert!(own.commanded && own.vessel == vessel.0 && own.dock == key.dock);
    let dearest = vessel_offers
        .iter()
        .max_by_key(|sold| sold.price_credits)
        .unwrap()
        .offer;
    for (request, kind, payload, expected) in [
        (
            1,
            "station.shop.vessel.order",
            serde_json::json!({"module": module, "offer": dearest, "trade_in": false}),
            "shipyard.insufficient_funds",
        ),
        (
            2,
            "station.shop.vessel.command",
            serde_json::json!({"module": module, "vessel": vessel.0}),
            "shipyard.already_commanded",
        ),
        (
            3,
            "station.shop.equipment.order",
            serde_json::json!({"module": module, "offer": part}),
            "shipyard.insufficient_funds",
        ),
    ] {
        let reply = send(
            &mut client,
            &Signed::IntentSubmit(SubmitBody {
                request,
                intent_id: kind.replace('.', "-"),
                intent: ProtocolIntentBody {
                    kind: kind.into(),
                    type_version: 1,
                    payload,
                },
            }),
        );
        assert!(format!("{reply:?}").contains(expected), "{reply:?}");
    }
}

#[test]
fn canteen_refuses_remote_mismatched_and_unaffordable_orders_without_a_charge() {
    let (mut kernel, character, station, module) = canteen_customer();
    let order = |module, session_character| Intent {
        intent_id: format!("meal-{module}"),
        character,
        session_character,
        body: IntentBody::CanteenMealOrder { module },
    };
    let balance = kernel.credit_balance(character);
    assert_eq!(
        kernel
            .submit_intent(1, &order(module, EntityId(character.0 + 1)))
            .unwrap_err()
            .reason(),
        "intent.character_session_mismatch"
    );
    assert_eq!(
        kernel
            .submit_intent(1, &order(module + 1, character))
            .unwrap_err()
            .reason(),
        "canteen.not_present"
    );
    assert_eq!(kernel.credit_balance(character), balance);
    kernel
        .inject_source_fact(
            1,
            kernel::Emitter::WorldEngine,
            kernel::TypeRef {
                name: "credit.bill.issued".into(),
                version: 1,
            },
            [
                ("debtor".into(), character.0 as i64),
                ("creditor".into(), station.0 as i64),
                ("amount".into(), balance.unwrap()),
            ]
            .into_iter()
            .collect(),
        )
        .unwrap();
    let before = kernel.fact_log().facts().len();
    assert_eq!(
        kernel
            .submit_intent(1, &order(module, character))
            .unwrap_err()
            .reason(),
        "canteen.insufficient_funds"
    );
    assert_eq!(kernel.credit_balance(character), Some(0));
    assert_eq!(kernel.fact_log().facts().len(), before);
}

/// A counter without offers names the nearest stations that have some; one with offers, none.
#[test]
fn a_counter_without_offers_names_the_nearest_stations_with_some() {
    let kernel = &world().kernel;
    let offering = kernel.stations_with_offers();
    let from = *offering.first().expect("the starting world has an offer");
    assert!(server::world_port::nearest_offers(kernel, from, 0).is_empty());

    let mut world = starting::load(&root()).expect("the starting world loads");
    world
        .kernel
        .advance_to(60)
        .expect("the first market period");
    let offering = world.kernel.stations_with_offers();
    let empty = world
        .kernel
        .stations()
        .into_iter()
        .map(|(station, _)| station)
        .find(|station| !offering.contains(station))
        .expect("a station without offers");
    let named = server::world_port::nearest_offers(&world.kernel, empty, 0);
    assert_eq!(named.len(), 3);
    assert!(named.is_sorted_by_key(|other| other.distance));
    assert!(
        named
            .iter()
            .all(|other| offering.contains(&EntityId(other.station)))
    );
    let farthest = named[2].distance;
    let nearer = offering
        .iter()
        .filter(|other| {
            world
                .kernel
                .distance_between(empty, **other, 0)
                .is_ok_and(|distance| distance < farthest)
        })
        .count();
    assert!(
        nearer <= 2,
        "{nearer} stations are nearer than the third one named"
    );
}
