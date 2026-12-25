//! The sky and the pilot's image (`specs/noyau/vue-pilote.md`): VP-T02 and VP-T05, on the
//! starting world. No body, class nor genre is named: all come from the loaded data.

mod common;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::{crews, root, world};
use common::{ACCOUNT, Probe, open, world_rig_timed};
use kernel::{EntityId, FactPayload};
use protocol::message::{PilotState, ServerMessage};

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

fn validator(path: &str) -> jsonschema::Validator {
    let schema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root().join(path)).expect("the schema"))
            .expect("a schema");
    jsonschema::draft202012::new(&schema).expect("a valid schema")
}

/// VP-T02 (3.2, VP-I5): an open session gets the sky, following its schema, with every body of
/// the catalogue and its orbit, and the pace of world time; nothing before the session is open.
#[test]
fn vp_t02_an_open_session_gets_the_sky() {
    let rig = rig_for(crews().players[0].0);
    assert!(
        rig.server.connect().sky().is_none(),
        "no sky before the session is open"
    );
    let client = open(&rig.server, 1);
    let message = client.conn.sky().expect("a sky");
    let ServerMessage::Sky {
        time_rate, bodies, ..
    } = &message
    else {
        panic!("a sky message");
    };
    assert_eq!(*time_rate, world().time.k);
    type DefinedBody = (String, i64, bool, Option<i64>, Option<i64>);
    let defined: Vec<DefinedBody> = world()
        .kernel
        .fact_log()
        .iter()
        .filter_map(|f| match f.payload() {
            FactPayload::SpaceBodyDefined {
                designation,
                mean_radius_m,
                central_body,
                rotation_initial_ndeg,
                rotation_ndeg_per_day,
                ..
            } => Some((
                designation.clone(),
                *mean_radius_m,
                central_body.is_some(),
                *rotation_initial_ndeg,
                *rotation_ndeg_per_day,
            )),
            _ => None,
        })
        .collect();
    assert!(!defined.is_empty());
    assert_eq!(bodies.len(), defined.len());
    let names: HashSet<&str> = bodies.iter().map(|b| b.body.as_str()).collect();
    for (designation, radius, satellite, rotation_initial, rotation_rate) in &defined {
        let body = bodies
            .iter()
            .find(|b| &b.body == designation)
            .expect("each body of the catalogue");
        assert_eq!(body.radius_m, *radius);
        assert_eq!(body.centre.is_some(), *satellite, "{designation}");
        assert_eq!(
            body.rotation_initial_ndeg, *rotation_initial,
            "{designation}"
        );
        assert_eq!(body.rotation_ndeg_per_day, *rotation_rate, "{designation}");
        if let Some(centre) = &body.centre {
            assert!(names.contains(centre.as_str()), "{centre}");
            assert!(body.orbit_radius_m.is_some() && body.mean_motion_ndeg_per_day.is_some());
        }
    }
    let value = serde_json::to_value(&message).expect("serialised");
    assert!(
        validator("schemas/protocol/sky.schema.json").is_valid(&value),
        "{value}"
    );
}

/// VP-T05 (3.3) and MP-T03 (`specs/noyau/mfd-pilote.md`, 3.1): on the starting world, a crew
/// member on the bridge gets a pilot's image at each tick, following its schema, with its
/// vessel; the world time is the tick's.
#[test]
fn vp_t05_a_session_gets_the_pilot_image_at_each_tick() {
    let rig = rig_for(crews().players[0].0);
    let client = open(&rig.server, 1);
    let schema = validator("schemas/protocol/pilot.schema.json");
    for tick in [1, 2] {
        let message = client.conn.pilot(tick).expect("a pilot message");
        let ServerMessage::Pilot {
            tick: at,
            state,
            time_ms,
            vessel,
            ..
        } = &message
        else {
            panic!("a pilot message");
        };
        assert_eq!((*at, *state), (tick, PilotState::On));
        let expected = i64::try_from(tick * world().time.region_tick_ms).expect("a time");
        assert_eq!(*time_ms, Some(expected));
        let vessel = vessel.as_ref().expect("the vessel");
        assert!(vessel.tank_capacity_kg > 0 && !vessel.modules.is_empty());
        let value = serde_json::to_value(&message).expect("serialised");
        assert!(schema.is_valid(&value), "{value}");
    }
}

/// VP-T15 (3.3): the image names the establishment the vessel is at, with its inhabitants and what it
/// holds in store, for the windshield to show it.
#[test]
fn vp_t15_the_image_shows_the_establishment_and_its_stocks() {
    let rig = rig_for(crews().players[0].0);
    let client = open(&rig.server, 1);
    let Some(ServerMessage::Pilot {
        vessel: Some(vessel),
        establishments,
        ..
    }) = client.conn.pilot(1)
    else {
        panic!("a pilot message with a vessel");
    };
    let [shown] = establishments.as_slice() else {
        panic!("one establishment, moored: {establishments:?}");
    };
    assert_eq!(Some(&shown.name), vessel.berth.as_ref());
    assert!(shown.inhabitants > 0 && shown.docks > 0 && !shown.stocks.is_empty());
    let kernel = &world().kernel;
    let (station, ..) = kernel
        .docks()
        .into_iter()
        .find(|(_, name, _)| name == &shown.name)
        .expect("a station with docks");
    let held: i64 = (0..100)
        .map(|good| kernel.station_stock(station, good))
        .sum();
    assert_eq!(
        shown.stocks.iter().map(|one| one.stock_kg).sum::<i64>(),
        held
    );
}

/// VP-T05, negative: a character off any vessel gets the state `unavailable` and nothing else.
#[test]
fn vp_t05_a_character_ashore_gets_unavailable() {
    let rig = rig_for(EntityId(u64::MAX));
    let client = open(&rig.server, 1);
    let value = serde_json::to_value(client.conn.pilot(3).expect("a message")).expect("json");
    assert_eq!(
        value,
        serde_json::json!({"type": "pilot", "tick": 3, "state": "unavailable"})
    );
}
