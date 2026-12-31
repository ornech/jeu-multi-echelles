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
use server::world_port::WorldTime;

fn rig_for(character: EntityId) -> common::WorldRig {
    rig_for_at_rate(character, world().time)
}

fn rig_for_at_rate(character: EntityId, time: WorldTime) -> common::WorldRig {
    let probe = Probe {
        kernel: Arc::new(Mutex::new(world().kernel.clone())),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(Some(HashMap::from([(
            ACCOUNT.to_string(),
            character.0,
        )])))),
        pause: Duration::ZERO,
    };
    world_rig_timed(probe, time)
}

#[test]
fn physical_pilot_projection_is_identical_at_the_same_simulated_time() {
    let character = crews().players[0].0;
    let current = rig_for_at_rate(character, world().time);
    let historical = rig_for_at_rate(
        character,
        WorldTime {
            k: 24,
            ..world().time
        },
    );
    let now = open(&current.server, 1);
    let before = open(&historical.server, 1);
    let simulated_ms = 31_250;
    assert_eq!(
        serde_json::to_value(now.conn.pilot_at(0, simulated_ms)).unwrap(),
        serde_json::to_value(before.conn.pilot_at(0, simulated_ms)).unwrap(),
    );
}

#[test]
fn pilot_projection_moves_between_business_ticks_without_advancing_the_economy() {
    let rig = rig_for(crews().players[0].0);
    let client = open(&rig.server, 1);
    let before = rig.server.current_tick().unwrap();
    rig.clock.advance(2_500);
    let (tick, world_ms) = rig.server.projection_time().unwrap();
    assert_eq!((tick, world_ms), (before, 2_500));
    let ServerMessage::Pilot {
        tick: projected_tick,
        time_ms: Some(projected_ms),
        ..
    } = client
        .conn
        .pilot_at(tick, world_ms)
        .expect("pilot projection")
    else {
        panic!("a timed pilot projection");
    };
    assert_eq!(projected_tick, before);
    assert_eq!(projected_ms, 2_500);
    assert_eq!(rig.server.current_tick(), Some(before));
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

/// VP-T17 (3.2): the sky tells where each station stands, so that a client places it where the
/// kernel does: around its body, with its ground or on the line from its central body.
#[test]
fn vp_t17_the_sky_places_the_stations_where_the_kernel_does() {
    let rig = rig_for(crews().players[0].0);
    let client = open(&rig.server, 1);
    let Some(ServerMessage::Sky { bodies, docks, .. }) = client.conn.sky() else {
        panic!("a sky");
    };
    let turned = |initial: Option<i64>, per_day: Option<i64>, time_ms: i64| {
        let turn = i128::from(per_day.unwrap_or(0)) * i128::from(time_ms) / 86_400_000;
        to_radians(i128::from(initial.unwrap_or(0)) + turn)
    };
    let kernel = &world().kernel;
    let (mut around, mut off) = (0, 0);
    for (place, name, _) in kernel.docks() {
        let dock = docks
            .iter()
            .find(|dock| dock.name == name)
            .expect("each station");
        let body = bodies
            .iter()
            .find(|body| body.body == dock.body)
            .expect("its body");
        // A body right around the root is the origin of its own frame.
        let satellite = bodies
            .iter()
            .any(|one| Some(&one.body) == body.centre.as_ref() && one.centre.is_some());
        for time_ms in [0, 7_777_000, 400_000_000] {
            let orbit = turned(
                body.initial_phase_ndeg,
                body.mean_motion_ndeg_per_day,
                time_ms,
            );
            let mut at = (0.0, 0.0);
            if satellite {
                around += 1;
                add(&mut at, orbit, body.orbit_radius_m.unwrap_or(0));
            }
            if let Some(stand) = &dock.stand {
                off += 1;
                let facing = if stand.aligned {
                    orbit
                } else {
                    turned(
                        body.rotation_initial_ndeg,
                        body.rotation_ndeg_per_day,
                        time_ms,
                    )
                };
                add(
                    &mut at,
                    facing + to_radians(i128::from(stand.angle_ndeg)),
                    stand.distance_m,
                );
            }
            let truth = kernel.place_position(place, time_ms).expect("a place");
            let away = (at.0 - metres(truth.x_m)).hypot(at.1 - metres(truth.y_m));
            assert!(away < 1000.0, "{name}: {away} m off at {time_ms}");
        }
    }
    assert!(around > 0 && off > 0);
}

/// The angle as the client reckons it, in floats.
#[allow(clippy::float_arithmetic)]
fn to_radians(ndeg: i128) -> f64 {
    let turn = i64::try_from(ndeg.rem_euclid(360_000_000_000)).expect("less than a turn");
    (metres(turn) / 1.0e9).to_radians()
}

/// A whole number as a float, for the display.
#[allow(clippy::cast_precision_loss)]
fn metres(whole: i64) -> f64 {
    whole as f64
}

#[allow(clippy::float_arithmetic)]
fn add(at: &mut (f64, f64), angle: f64, far_m: i64) {
    at.0 += angle.cos() * metres(far_m);
    at.1 += angle.sin() * metres(far_m);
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
