//! Speech of the crew (`specs/noyau/paroles-de-l-equipage.md`): PL-T01 to PL-T04 and PL-T07.
//!
//! The crew of the test: member 0 commands and an account controls it; members 1 to 3 keep
//! watches of 420 minutes in `h`: member 1 from 0, member 2 from 420, member 3 from 840. Member
//! 1's day: watch in `h` until 420, meal in `m` until 450, work in `w1` until 930, meal in `m`
//! until 960, sleep in `q` until the next day.

mod common;
mod crew_world;

use crew_world::*;
use kernel::{
    CrewCommand, CrewOrderKind, EntityId, FactPayload, Intent, IntentBody, Kernel, Occasion,
    RoomOf, SpeechKey, SpeechMemory, Utterance,
};

const COMMANDER_N: u64 = 0;
const REPORTED: &str = "vessel.departure.occurred";

fn speech_definition() -> FactPayload {
    let key = |key: Occasion, variants| SpeechKey {
        key: key.key().into(),
        variants,
    };
    FactPayload::CrewSpeechDefined {
        keys: vec![
            key(Occasion::GreetCommander, 2),
            key(Occasion::GreetPeer, 2),
            key(Occasion::Nod, 1),
            key(Occasion::HandoverQuiet, 3),
            key(Occasion::HandoverEvents, 1),
            key(Occasion::OrderAck, 2),
            key(Occasion::OrderReport, 1),
            key(Occasion::OrderReleased, 1),
        ],
        reportable_facts: vec![REPORTED.into()],
        mute_activities: vec![REST.into()],
        no_greeting_activities: vec![EAT.into()],
        reason: common::reason(),
    }
}

fn ship() -> Kernel {
    let mut k = world(
        definition(day_plan(480), 420),
        &[COMMANDER, ONE_ROOM, ONE_ROOM, ONE_ROOM],
        &[COMMANDER_N],
    );
    k.record_world_fact(2, speech_definition())
        .expect("the speech definition");
    k
}

fn intent(id: &str, body: IntentBody) -> Intent {
    let commander = member(COMMANDER_N);
    Intent {
        intent_id: id.to_string(),
        character: commander,
        session_character: commander,
        body,
    }
}

/// The commander walks to `room` at `tick` and the world advances to its arrival, returned.
fn go(k: &mut Kernel, tick: u64, room: &str) -> u64 {
    let body = IntentBody::RoomMove { room: room.into() };
    k.submit_intent(tick, &intent(&format!("m-{tick}-{room}"), body))
        .expect("the commander walks");
    let RoomOf::Walking { arrival_tick, .. } = k.room_at(member(COMMANDER_N), tick) else {
        panic!("walking");
    };
    k.advance_to(arrival_tick).expect("arrival");
    arrival_tick
}

fn hear(k: &Kernel, tick: u64, memory: &mut SpeechMemory) -> Vec<Utterance> {
    k.speech(VESSEL, tick, k.fact_log().facts(), memory)
}

/// The utterances of `heard` as (speaker, listener, occasion).
fn lines(heard: &[Utterance]) -> Vec<(EntityId, EntityId, Occasion)> {
    heard.iter().map(|u| (u.from, u.to, u.occasion)).collect()
}

/// A memory that has learnt who is where at `tick`.
fn listening(k: &mut Kernel, tick: u64) -> SpeechMemory {
    k.advance_to(tick).expect("advance");
    let mut memory = SpeechMemory::default();
    assert!(
        hear(k, tick, &mut memory).is_empty(),
        "a fresh memory hears nothing"
    );
    memory
}

/// PL-T01: the commander enters the room of an awake member: `greet_commander`; it leaves and
/// comes back: `nod`.
#[test]
fn pl_t01_a_first_greeting_then_a_nod() {
    let mut k = ship();
    let commander = member(COMMANDER_N);
    let t = DAY + 100;
    let mut memory = listening(&mut k, t);
    let there = go(&mut k, t, "h");
    let heard = hear(&k, there, &mut memory);
    assert_eq!(
        lines(&heard),
        [(member(1), commander, Occasion::GreetCommander)]
    );
    assert_eq!(heard[0].room, "h");
    assert!((1..=2).contains(&heard[0].variant));
    let back = go(&mut k, there + 1, "c");
    assert!(hear(&k, back, &mut memory).is_empty());
    let again = go(&mut k, back + 1, "h");
    assert_eq!(
        lines(&hear(&k, again, &mut memory)),
        [(member(1), commander, Occasion::Nod)]
    );
}

/// PL-T02: in the room of a sleeping member nothing is said; of a member who eats, `nod`.
#[test]
fn pl_t02_a_sleeper_is_silent_and_an_eater_nods() {
    let mut k = ship();
    let t = DAY + 1_000;
    let mut memory = listening(&mut k, t);
    let there = go(&mut k, t, "q");
    assert_eq!(k.room_of(member(1)), in_room("q"));
    assert!(hear(&k, there, &mut memory).is_empty());
    let mut k = ship();
    let t = DAY + 425;
    let mut memory = listening(&mut k, t);
    let there = go(&mut k, t, "m");
    assert_eq!(k.room_of(member(1)), in_room("m"));
    assert_eq!(
        lines(&hear(&k, there, &mut memory)),
        [(member(1), member(COMMANDER_N), Occasion::Nod)]
    );
}

fn in_room(room: &str) -> RoomOf {
    RoomOf::InRoom {
        vessel: VESSEL,
        room: room.into(),
    }
}

/// The relief of member 1 by member 2 at `DAY + 420`, heard from `DAY + 400`.
fn relief(departure: bool) -> Vec<Utterance> {
    let mut k = ship();
    let mut memory = listening(&mut k, DAY + 400);
    if departure {
        k.record_world_fact(
            DAY + 410,
            FactPayload::VesselDepartureOccurred {
                vessel: VESSEL,
                base: "Base".into(),
            },
        )
        .expect("a departure");
    }
    k.advance_to(DAY + 420).expect("advance");
    hear(&k, DAY + 420, &mut memory)
        .into_iter()
        .filter(|u| u.from == member(1) && u.to == member(2))
        .collect()
}

/// PL-T03: at the relief with no reportable fact: `handover_quiet`; with a departure of the
/// vessel during the watch: `handover_events` with a count of 1.
#[test]
fn pl_t03_the_relief_reports_the_watch() {
    let quiet = relief(false);
    let handover: Vec<_> = quiet
        .iter()
        .filter(|u| u.occasion == Occasion::HandoverQuiet)
        .collect();
    assert_eq!(handover.len(), 1);
    assert_eq!((handover[0].room.as_str(), handover[0].count), ("h", None));
    let events = relief(true);
    let handover: Vec<_> = events
        .iter()
        .filter(|u| u.occasion == Occasion::HandoverEvents)
        .collect();
    assert_eq!(handover.len(), 1);
    assert_eq!(handover[0].count, Some(1));
    assert!(events.iter().all(|u| u.occasion != Occasion::HandoverQuiet));
}

/// PL-T04: an accepted order makes the member say `order_ack`; its end `done`, `order_report`
/// in the room where it ends.
#[test]
fn pl_t04_an_order_is_acknowledged_then_reported() {
    let mut k = ship();
    let commander = member(COMMANDER_N);
    let t = DAY + 600;
    let mut memory = listening(&mut k, t - 30);
    let there = go(&mut k, t - 30, "w1");
    hear(&k, there, &mut memory);
    let body = IntentBody::CrewOrder {
        member: 2,
        command: CrewCommand::Work { room: "w2".into() },
    };
    k.submit_intent(t, &intent("o-1", body)).expect("accepted");
    let ack: Vec<_> = hear(&k, t, &mut memory)
        .into_iter()
        .filter(|u| u.occasion == Occasion::OrderAck)
        .collect();
    assert_eq!(ack.len(), 1);
    assert_eq!((ack[0].from, ack[0].to), (member(1), commander));
    assert_eq!(ack[0].room, "w1");
    assert_eq!(ack[0].order, Some((CrewOrderKind::Work, Some("w2".into()))));
    let mut report = Vec::new();
    for tick in t + 1..t + 400 {
        k.advance_to(tick).expect("advance");
        report.extend(
            hear(&k, tick, &mut memory)
                .into_iter()
                .filter(|u| u.occasion == Occasion::OrderReport),
        );
    }
    assert_eq!(report.len(), 1);
    assert_eq!((report[0].from, report[0].to), (member(1), commander));
    assert_eq!(report[0].room, "w2");
}

/// The speech of a day lived by one kernel, heard tick by tick.
fn day_heard() -> Vec<Utterance> {
    let mut k = ship();
    let mut memory = listening(&mut k, DAY);
    let mut heard = Vec::new();
    for tick in DAY + 1..2 * DAY {
        k.advance_to(tick).expect("advance");
        heard.extend(hear(&k, tick, &mut memory));
    }
    heard
}

/// PL-T07 (PL-I4): the same advance of the world gives the same speech, variants included.
#[test]
fn pl_t07_the_same_day_says_the_same_words() {
    let first = day_heard();
    assert!(first.iter().any(|u| u.occasion == Occasion::HandoverQuiet));
    assert_eq!(first, day_heard());
}
