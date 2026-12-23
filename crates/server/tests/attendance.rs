//! The player being there, seen by the world (`specs/noyau/survie-du-personnage.md`): sessions
//! wake the character and leave it, and `aboard` tells how it feels without any figure.

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::world;
use common::{ACCOUNT, Client, Probe, WorldRig, open, send, world_rig_timed};
use kernel::{EntityId, Kernel, NeedBand, Rest};
use protocol::message::{
    IntentBody, Need, Outcome, ServerMessage, Signed, SubmitBody, Whereabouts,
};
use server::advance::period_ms;

/// The starting tick is closed by its checkpoint: each server first takes one step.
fn rig_on(kernel: Arc<Mutex<Kernel>>) -> (WorldRig, EntityId) {
    let character = kernel
        .lock()
        .unwrap()
        .controlled_character(&world().accounts[0])
        .expect("the starting world has a played character");
    let rig = rig_unstarted(&kernel, character);
    advance(&rig, 1);
    (rig, character)
}

fn rig_unstarted(kernel: &Arc<Mutex<Kernel>>, character: EntityId) -> WorldRig {
    let probe = Probe {
        kernel: Arc::clone(kernel),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(Some(HashMap::from([(
            ACCOUNT.to_string(),
            character.0,
        )])))),
        pause: Duration::ZERO,
    };
    world_rig_timed(probe, world().time)
}

fn starting_kernel() -> Arc<Mutex<Kernel>> {
    Arc::new(Mutex::new(world().kernel.clone()))
}

fn advance(rig: &WorldRig, ticks: u64) {
    rig.clock.advance(period_ms(world().time) * ticks);
    while !rig.server.advance_step().unwrap().caught_up {}
}

fn me(client: &Client, tick: u64) -> Whereabouts {
    match client.conn.aboard(tick) {
        Some(ServerMessage::Aboard { me: Some(me), .. }) => me,
        other => panic!("aboard with whereabouts, got {other:?}"),
    }
}

fn act(client: &mut Client, request: u64, kind: &str, payload: serde_json::Value) -> Outcome {
    let reply = send(
        client,
        &Signed::IntentSubmit(SubmitBody {
            request,
            intent_id: format!("needs-{request}"),
            intent: IntentBody {
                kind: kind.into(),
                type_version: 1,
                payload,
            },
        }),
    );
    match reply.send {
        Some(ServerMessage::IntentResult { outcome, .. }) => outcome,
        other => panic!("a result, got {other:?}"),
    }
}

#[test]
fn the_first_session_wakes_the_character_and_the_last_one_leaves_it() {
    let kernel = starting_kernel();
    let (rig, character) = rig_on(Arc::clone(&kernel));
    let rest = |tick| {
        kernel
            .lock()
            .unwrap()
            .needs_of(character, tick)
            .unwrap()
            .rest
    };
    assert_eq!(rest(1), Rest::Away);
    let first = open(&rig.server, 1);
    assert_eq!(rest(1), Rest::Awake);
    let second = open(&rig.server, 1);
    advance(&rig, 1);
    drop(first);
    assert_eq!(rest(2), Rest::Awake, "another session is still open");
    drop(second);
    assert_eq!(rest(2), Rest::Away);
    let facts = kernel.lock().unwrap().fact_log().facts().len();
    drop(rig.server.connect());
    assert_eq!(kernel.lock().unwrap().fact_log().facts().len(), facts);
}

#[test]
fn a_player_arriving_on_a_closed_tick_is_there_at_the_next_one() {
    let kernel = starting_kernel();
    let character = kernel
        .lock()
        .unwrap()
        .controlled_character(&world().accounts[0])
        .unwrap();
    let rig = rig_unstarted(&kernel, character);
    let _client = open(&rig.server, 1);
    assert!(kernel.lock().unwrap().present_characters().is_empty());
    advance(&rig, 1);
    assert_eq!(kernel.lock().unwrap().present_characters(), [character]);
}

#[test]
fn a_server_starting_after_a_crash_finds_nobody_there() {
    let kernel = starting_kernel();
    let (rig, character) = rig_on(Arc::clone(&kernel));
    let client = open(&rig.server, 1);
    std::mem::forget(client);
    assert_eq!(kernel.lock().unwrap().present_characters(), [character]);
    let restarted = rig_unstarted(&kernel, character);
    advance(&restarted, 2);
    assert!(kernel.lock().unwrap().present_characters().is_empty());
}

#[test]
fn aboard_tells_how_the_character_feels_and_a_meal_and_sleep_answer_it() {
    let kernel = starting_kernel();
    let (rig, character) = rig_on(Arc::clone(&kernel));
    let mut client = open(&rig.server, 1);
    let fresh = serde_json::to_value(me(&client, 1)).unwrap();
    for hidden in ["hunger", "tiredness", "asleep", "can_recover"] {
        assert!(fresh.get(hidden).is_none(), "{hidden} says nothing yet");
    }
    assert_eq!(
        fresh["gauges"],
        serde_json::json!({"health": 100, "satiety": 100, "vigour": 100})
    );
    let hungry = (1..)
        .find(|&tick| {
            let needs = kernel.lock().unwrap().needs_of(character, tick).unwrap();
            needs.hunger != NeedBand::Fine
        })
        .unwrap();
    let felt = me(&client, hungry);
    assert_eq!(felt.hunger, Need::Uneasy);
    let gauges = felt.gauges.unwrap();
    assert!((1..100).contains(&gauges.satiety) && gauges.health == 100);
    advance(&rig, hungry - 1);
    assert_eq!(
        act(
            &mut client,
            1,
            "character.meal.eat",
            serde_json::json!({"coffee": false})
        ),
        Outcome::Accepted
    );
    assert_eq!(me(&client, hungry).hunger, Need::Fine);
    assert_eq!(
        act(
            &mut client,
            2,
            "character.rest.change",
            serde_json::json!({"asleep": true})
        ),
        Outcome::Accepted
    );
    let asleep = me(&client, hungry);
    assert!(asleep.asleep && !asleep.rested);
    assert!(me(&client, hungry * 2).rested);
}
