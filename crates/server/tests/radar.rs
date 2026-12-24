//! The onboard radar sent by the server (`specs/noyau/radar-de-bord.md`, section 3.3): RD-T06 and
//! RD-T07, on the starting world. No class, genre nor vessel is named: all come from the data.

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::{crews, root, three_hours, underway, world};
use common::{ACCOUNT, Probe, open, world_rig_timed};
use kernel::{EntityId, Kernel};
use protocol::message::{RadarState, ServerMessage};
use server::advance::period_ms;

fn probe_of(kernel: Kernel, character: EntityId) -> Probe {
    Probe {
        kernel: Arc::new(Mutex::new(kernel)),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(Some(HashMap::from([(
            ACCOUNT.to_string(),
            character.0,
        )])))),
        pause: Duration::ZERO,
    }
}

/// RD-T06: once a step reaches a new tick and catches up, an open session gets one image at that
/// tick, one only after a catch-up of several slices; a session not open gets none.
#[test]
fn rd_t06_one_image_per_tick_reached_once_caught_up() {
    let (character, _) = crews().players[0];
    let rig = world_rig_timed(probe_of(world().kernel.clone(), character), world().time);
    let mut ticks = rig.server.subscribe_ticks();
    let client = open(&rig.server, 1);
    let unopened = rig.server.connect();
    rig.clock.advance(200 * period_ms(world().time));
    let first = rig.server.advance_step().expect("a step");
    assert!(!first.caught_up);
    assert!(!ticks.has_changed().expect("the server"), "not caught up");
    while !rig.server.advance_step().expect("a step").caught_up {}
    assert!(ticks.has_changed().expect("the server"));
    let tick = *ticks.borrow_and_update();
    assert_eq!(tick, 200);
    assert!(matches!(
        client.conn.radar(tick),
        Some(ServerMessage::Radar { tick: 200, .. })
    ));
    assert_eq!(unopened.radar(tick), None);
    // The same tick again: nothing new.
    rig.server.advance_step().expect("a step");
    assert!(!ticks.has_changed().expect("the server"));
}

/// RD-T07 (RD-I5): the image of a crew member in flight follows its protocol schema and carries
/// no entity identifier.
#[test]
fn rd_t07_the_radar_message_follows_its_schema() {
    let (kernel, character) = underway();
    let rig = world_rig_timed(probe_of(kernel, character), world().time);
    let client = open(&rig.server, 1);
    let image = client.conn.radar(three_hours()).expect("an image");
    let ServerMessage::Radar { state, blips, .. } = &image else {
        panic!("a radar image");
    };
    assert_eq!(*state, RadarState::On);
    assert!(!blips.is_empty(), "a vessel near the one that left");
    let value = serde_json::to_value(&image).expect("serialised");
    let schema: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("schemas/protocol/radar.schema.json"))
            .expect("the schema"),
    )
    .expect("a schema");
    let validator = jsonschema::draft202012::new(&schema).expect("a valid schema");
    assert!(validator.is_valid(&value), "{value}");
    for blip in value["blips"].as_array().expect("blips") {
        let mut keys: Vec<&str> = blip
            .as_object()
            .expect("a blip")
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        // The name of a band of pirates, only on their vessels.
        keys.retain(|key| *key != "band");
        assert_eq!(keys, ["dx_m", "dy_m", "registration", "vessel_class"]);
    }
}
