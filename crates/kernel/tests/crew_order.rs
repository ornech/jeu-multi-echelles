//! Orders of the commander to a crew member (`specs/noyau/ordres-a-l-equipage.md`): OQ-T01 to
//! OQ-T09, and the late relief of `specs/noyau/routine-de-l-equipage.md` (RU-T12).
//!
//! The crew of the test: member 0 commands and an account controls it; members 1 to 3 work in
//! `w1`. Three watchkeepers keep watches of 420 minutes: member 1 from 0, member 2 from 420,
//! member 3 from 840. Member 1's day: watch in `h` until 420, meal in `m` until 450, work in
//! `w1` until 930, meal in `m` until 960, sleep in `q` until the next day.

mod common;
mod crew_world;

use crew_world::*;
use kernel::{
    CrewCommand, CrewOrderEnd, CrewOrderKind, CrewState, EntityId, Fact, FactPayload, Intent,
    IntentBody, Kernel, RoomOf,
};

const COMMANDER_N: u64 = 0;

fn crew_of(commander: &'static str) -> Kernel {
    world(
        definition(day_plan(480), 420),
        &[commander, ONE_ROOM, ONE_ROOM, ONE_ROOM],
        &[COMMANDER_N],
    )
}

fn ship() -> Kernel {
    crew_of(COMMANDER)
}

/// The crew number of member `n`: its rank from 1 by entity identifier.
fn number(n: u64) -> u64 {
    n + 1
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

fn order(k: &mut Kernel, tick: u64, n: u64, command: CrewCommand) -> Result<Fact, &'static str> {
    let id = format!("o-{tick}-{n}-{command:?}");
    let body = IntentBody::CrewOrder {
        member: number(n),
        command,
        by_intercom: false,
    };
    k.submit_intent(tick, &intent(&id, body))
        .cloned()
        .map_err(|e| e.reason())
}

/// The commander goes to `room` at `tick`; the change of room takes effect at once (TS1).
fn go(k: &mut Kernel, tick: u64, room: &str) {
    let body = IntentBody::RoomMove { room: room.into() };
    k.submit_intent(tick, &intent(&format!("m-{tick}-{room}"), body))
        .expect("the commander goes");
}

fn in_room(room: &str) -> RoomOf {
    RoomOf::InRoom {
        vessel: VESSEL,
        room: room.into(),
    }
}

fn work(room: &str) -> CrewCommand {
    CrewCommand::Work { room: room.into() }
}

/// The facts after position `from`, with their tick.
fn since(k: &Kernel, from: usize) -> Vec<(u64, FactPayload)> {
    k.fact_log().facts()[from..]
        .iter()
        .map(|f| (f.tick(), f.payload().clone()))
        .collect()
}

fn reached(facts: &[(u64, FactPayload)], who: EntityId, room: &str) -> Option<u64> {
    facts.iter().find_map(|(tick, p)| match p {
        FactPayload::CharacterRoomChanged { character, to, .. }
            if *character == who && to == room =>
        {
            Some(*tick)
        }
        _ => None,
    })
}

fn ended(facts: &[(u64, FactPayload)], who: EntityId) -> Option<(u64, CrewOrderEnd)> {
    facts.iter().find_map(|(tick, p)| match p {
        FactPayload::CrewOrderEnded { member, reason, .. } if *member == who => {
            Some((*tick, *reason))
        }
        _ => None,
    })
}

/// OQ-T01 and OQ-T02: ordered to work in `w2` while it eats, member 1 is there at the tick of
/// the order, works the length of the data, reports, then is back at once in the room of its
/// routine and keeps to it.
#[test]
fn oq_t01_t02_an_ordered_work_ends_and_the_routine_resumes() {
    let mut k = ship();
    let t = DAY + 430;
    go(&mut k, t - 5, "m");
    let from = k.fact_log().facts().len();
    let accepted = order(&mut k, t, 1, work("w2")).expect("accepted");
    assert_eq!(
        accepted.payload(),
        &FactPayload::CrewOrderAccepted {
            vessel: VESSEL,
            member: member(1),
            ordered_by: member(COMMANDER_N),
            kind: CrewOrderKind::Work,
            room: Some("w2".into()),
            until_tick: None,
            direction: None,
            container: None,
        }
    );
    k.advance_to(t + 400).expect("advance");
    let facts = since(&k, from);
    let arrived = reached(&facts, member(1), "w2").expect("reaches w2");
    assert_eq!(arrived, t);
    let (end, reason) = ended(&facts, member(1)).expect("ends");
    assert_eq!((end, reason), (arrived + 120, CrewOrderEnd::Done));
    // Back to `w1`, where its routine has it work, and in its routine again.
    let back = reached(&facts, member(1), "w1").expect("back to w1");
    assert_eq!(back, end);
    assert_eq!(k.crew_state(member(1)), CrewState::Routine);
    assert_eq!(k.room_of(member(1)), in_room("w1"));
}

/// OQ-T02: back in the room of its routine at the end of the order, the member follows the
/// routine when it changes room.
#[test]
fn oq_t02_the_member_follows_its_routine_when_it_moved_on() {
    let mut k = ship();
    // Ordered at 807 from `w1`, it is in `w2` at once and ends at 927; back in `w1` at once,
    // its routine has it go to `m` for its meal at 930.
    let t = DAY + 807;
    go(&mut k, t - 5, "w1");
    let from = k.fact_log().facts().len();
    order(&mut k, t, 1, work("w2")).expect("accepted");
    k.advance_to(DAY + 940).expect("advance");
    let facts = since(&k, from);
    let (end, _) = ended(&facts, member(1)).expect("ends");
    let back = reached(&facts, member(1), "w1").expect("back to w1");
    assert_eq!(back, end);
    assert!(end < DAY + 930, "{end}");
    // The routine changes room without a fact (RU-T05).
    assert_eq!(k.room_at(member(1), DAY + 929), in_room("w1"));
    assert_eq!(k.room_at(member(1), DAY + 930), in_room("m"));
    assert_eq!(k.crew_state(member(1)), CrewState::Routine);
    assert_eq!(k.room_of(member(1)), in_room("m"));
}

/// OQ-T03: given the watch while member 2 keeps it, member 1 holds the bridge, member 2 goes to
/// the room of the rest, and both keep to their routine at the end of the watch.
#[test]
fn oq_t03_an_ordered_watch_relieves_the_watchkeeper() {
    let mut k = ship();
    let t = DAY + 430;
    go(&mut k, t - 5, "m");
    let from = k.fact_log().facts().len();
    order(&mut k, t, 1, CrewCommand::Watch).expect("accepted");
    let facts = since(&k, from);
    assert!(facts.iter().any(|(_, p)| *p
        == FactPayload::CrewWatchHandedOver {
            vessel: VESSEL,
            from: member(2),
            to: member(1),
            until_tick: DAY + 840,
        }));
    assert_eq!(k.watchkeeper(VESSEL, t), Some(member(1)));
    k.advance_to(t + 10).expect("advance");
    assert_eq!(k.room_of(member(1)), in_room("h"));
    assert_eq!(k.room_of(member(2)), in_room("m"));
    assert_eq!(k.watchkeeper(VESSEL, t + 10), Some(member(1)));
    k.advance_to(DAY + 845).expect("the end of the watch");
    let facts = since(&k, from);
    assert_eq!(
        ended(&facts, member(1)),
        Some((DAY + 840, CrewOrderEnd::Done))
    );
    assert_eq!(k.watchkeeper(VESSEL, DAY + 845), Some(member(3)));
    assert_eq!(k.crew_state(member(1)), CrewState::Routine);
    assert_eq!(k.crew_state(member(2)), CrewState::Routine);
    assert_eq!(k.room_of(member(1)), in_room("w1"));
    assert_eq!(k.room_of(member(2)), in_room("m"));
}

/// OQ-T04: a follower reaches each room the commander reaches; released, it reports and goes
/// back to its routine.
#[test]
fn oq_t04_follow_and_release() {
    let mut k = ship();
    let t = DAY + 430;
    go(&mut k, t - 5, "m");
    order(&mut k, t, 1, CrewCommand::Follow).expect("accepted");
    go(&mut k, t + 2, "c");
    k.advance_to(t + 6).expect("advance");
    assert_eq!(k.room_of(member(1)), in_room("c"));
    go(&mut k, t + 8, "q");
    k.advance_to(t + 12).expect("advance");
    assert_eq!(k.room_of(member(1)), in_room("q"));
    assert!(matches!(
        k.crew_state(member(1)),
        CrewState::Order {
            kind: CrewOrderKind::Follow,
            ..
        }
    ));
    let from = k.fact_log().facts().len();
    let released = order(&mut k, t + 14, 1, CrewCommand::Release).expect("released");
    assert_eq!(
        released.payload(),
        &FactPayload::CrewOrderEnded {
            vessel: VESSEL,
            member: member(1),
            kind: CrewOrderKind::Follow,
            reason: CrewOrderEnd::Released,
            code: None,
        }
    );
    // Its routine has it eat in `m` until 450.
    k.advance_to(t + 18).expect("advance");
    assert!(reached(&since(&k, from), member(1), "m").is_some());
    assert_eq!(k.crew_state(member(1)), CrewState::Routine);
    assert_eq!(
        order(&mut k, t + 25, 1, CrewCommand::Release),
        Err("crew.out_of_earshot")
    );
}

/// OQ-T05: an order to a sleeping member or to one in another room is refused.
#[test]
fn oq_t05_asleep_or_elsewhere_is_refused() {
    let mut k = ship();
    go(&mut k, DAY + 410, "m");
    // Member 1 works in `w1` while the commander stays in `m`.
    assert_eq!(
        order(&mut k, DAY + 600, 1, CrewCommand::Pause),
        Err("crew.out_of_earshot")
    );
    // Member 1 sleeps in `q` from 960.
    go(&mut k, DAY + 1_000, "q");
    assert_eq!(
        order(&mut k, DAY + 1_010, 1, CrewCommand::Pause),
        Err("crew.asleep")
    );
}

/// OQ-T11 (3.10): by the intercom, the commander reaches a member of its vessel in another room;
/// by voice the same order is refused.
#[test]
fn oq_t11_intercom_reaches_another_room() {
    let mut k = ship();
    go(&mut k, DAY + 410, "m");
    // Member 1 works in `w1` while the commander stays in `m`.
    let t = DAY + 600;
    assert_eq!(order(&mut k, t, 1, work("w2")), Err("crew.out_of_earshot"));
    let body = IntentBody::CrewOrder {
        member: number(1),
        command: work("w2"),
        by_intercom: true,
    };
    let fact = k
        .submit_intent(t + 1, &intent("o-intercom", body))
        .expect("accepted by the intercom");
    assert!(matches!(
        fact.payload(),
        FactPayload::CrewOrderAccepted {
            kind: CrewOrderKind::Work,
            ..
        }
    ));
}

/// OQ-T06: a commander whose profession does not command, and numbers outside the crew.
#[test]
fn oq_t06_command_and_crew_numbers() {
    let mut k = crew_of(ONE_ROOM);
    go(&mut k, DAY + 425, "m");
    assert_eq!(
        order(&mut k, DAY + 430, 1, CrewCommand::Pause),
        Err("crew.not_in_command")
    );
    let mut k = ship();
    go(&mut k, DAY + 425, "m");
    for n in [COMMANDER_N, 9] {
        assert_eq!(
            order(&mut k, DAY + 430, n, CrewCommand::Pause),
            Err("crew.unknown_member")
        );
    }
    assert_eq!(
        order(&mut k, DAY + 430, 1, work("nowhere_room")),
        Err("presence.room_unknown")
    );
    assert_eq!(
        order(&mut k, DAY + 430, 1, CrewCommand::Release),
        Err("crew.not_following")
    );
}

/// OQ-T07: a second order supersedes the first: its end precedes the new acceptance.
#[test]
fn oq_t07_a_second_order_supersedes_the_first() {
    let mut k = ship();
    let t = DAY + 430;
    go(&mut k, t - 5, "m");
    order(&mut k, t, 1, CrewCommand::Follow).expect("first");
    let from = k.fact_log().facts().len();
    order(&mut k, t + 1, 1, CrewCommand::Pause).expect("second");
    let after = since(&k, from);
    let kinds: Vec<&str> = after
        .iter()
        .map(|(_, p)| p.fact_type())
        .map(|t| match t {
            "crew.order.ended" | "crew.order.accepted" => t,
            _ => "other",
        })
        .collect();
    assert_eq!(&kinds[..2], ["crew.order.ended", "crew.order.accepted"]);
    assert_eq!(
        ended(&since(&k, from), member(1)),
        Some((t + 1, CrewOrderEnd::Superseded))
    );
}

/// The readings OQ-T08 compares.
fn readings(k: &Kernel) -> Vec<(CrewState, RoomOf)> {
    (0..4)
        .map(|n| (k.crew_state(member(n)), k.room_of(member(n))))
        .collect()
}

fn lived(jumps: &[u64]) -> Kernel {
    let mut k = ship();
    let t = DAY + 430;
    go(&mut k, t - 5, "m");
    order(&mut k, t, 1, work("w2")).expect("work");
    go(&mut k, t + 3, "c");
    go(&mut k, t + 6, "h");
    order(&mut k, t + 10, 2, CrewCommand::Pause).expect("pause");
    for tick in jumps {
        k.advance_to(*tick).expect("a jump");
    }
    k
}

/// OQ-T08 (OQ-I4): a kernel rebuilt from the zero state and the fact log reads the same states
/// and rooms as the one that lived the orders, whatever its jumps.
#[test]
fn oq_t08_the_orders_are_rebuilt_from_the_fact_log() {
    let target = DAY + 1_000;
    let mut once = lived(&[target]);
    let each = lived(&(DAY + 441..=target).collect::<Vec<_>>());
    assert_eq!(readings(&once), readings(&each));
    assert!(once.fact_log().facts() == each.fact_log().facts());
    let before = readings(&once);
    once.rebuild_live_state();
    assert_eq!(readings(&once), before);
    once.check_live_state().expect("the same live state");
}

/// OQ-T09 (OQ-I5): the length of an ordered work and the room of a pause come from the data;
/// the code of the orders names no profession, genre nor length.
#[test]
fn oq_t09_lengths_and_rooms_come_from_the_data() {
    let FactPayload::CrewRoutineDefined {
        segments,
        workplaces,
        watch_cap_minutes,
        fallback_genre,
        relief_wait_minutes,
        ship_time_offset_minutes,
        commanding_professions,
        no_order_activities,
        breaks,
        break_every_minutes,
        break_activities,
        reason,
        ..
    } = definition(day_plan(480), 420)
    else {
        panic!("a routine");
    };
    let changed = FactPayload::CrewRoutineDefined {
        segments,
        workplaces,
        watch_cap_minutes,
        fallback_genre,
        relief_wait_minutes,
        ship_time_offset_minutes,
        ordered_work_minutes: 45,
        pause_minutes: 30,
        pause_genre: BUNK.into(),
        commanding_professions,
        no_order_activities,
        breaks,
        break_every_minutes,
        break_activities,
        reason,
    };
    let mut k = world(
        changed,
        &[COMMANDER, ONE_ROOM, ONE_ROOM, ONE_ROOM],
        &[COMMANDER_N],
    );
    let t = DAY + 430;
    go(&mut k, t - 5, "m");
    let from = k.fact_log().facts().len();
    order(&mut k, t, 1, work("m")).expect("work here");
    k.advance_to(t + 50).expect("advance");
    assert_eq!(
        ended(&since(&k, from), member(1)),
        Some((t + 45, CrewOrderEnd::Done))
    );
    go(&mut k, t + 60, "w1");
    let from = k.fact_log().facts().len();
    order(&mut k, t + 62, 1, CrewCommand::Pause).expect("pause");
    k.advance_to(t + 66).expect("advance");
    assert!(reached(&since(&k, from), member(1), "q").is_some());
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/crew_order.rs"),
    )
    .expect("the source");
    let code: String = source
        .lines()
        .map(str::trim_start)
        .filter(|line| !line.starts_with("//") && !line.starts_with("#["))
        .collect();
    assert!(!code.contains('"'), "no string literal in the orders");
}

/// RU-T12: member 2, held by an order, makes member 1 wait at the start of its watch: at most
/// the wait of the data, then the late relief carries the time waited; arrived earlier, it
/// relieves member 1 at its arrival and the fact carries the real wait.
#[test]
fn ru_t12_a_late_relief_makes_the_outgoing_watchkeeper_wait() {
    // Member 2 works in `w1` on day 0; it follows the commander there from 900.
    let held = || {
        let mut k = ship();
        go(&mut k, 890, "w1");
        order(&mut k, 900, 2, CrewCommand::Follow).expect("follow");
        k
    };
    let start = DAY + 420;
    let mut k = held();
    k.advance_to(start + 30).expect("advance");
    assert_eq!(k.watchkeeper(VESSEL, start + 30), Some(member(1)));
    assert_eq!(k.room_of(member(1)), in_room("h"));
    let from = k.fact_log().facts().len();
    k.advance_to(start + 70).expect("advance");
    let facts = since(&k, from);
    assert!(facts.contains(&(
        start + 60,
        FactPayload::CrewWatchReliefLate {
            vessel: VESSEL,
            waiting: member(1),
            late: member(2),
            waited_ticks: 60,
        }
    )));
    assert_eq!(k.watchkeeper(VESSEL, start + 70), None);
    assert_ne!(k.room_of(member(1)), in_room("h"));
    // Released 20 minutes into the watch, it reaches the bridge and relieves member 1.
    let mut k = held();
    order(&mut k, start + 20, 2, CrewCommand::Release).expect("release");
    let from = k.fact_log().facts().len();
    k.advance_to(start + 40).expect("advance");
    let facts = since(&k, from);
    let arrival = reached(&facts, member(2), "h").expect("reaches the bridge");
    assert!(facts.contains(&(
        arrival,
        FactPayload::CrewWatchReliefLate {
            vessel: VESSEL,
            waiting: member(1),
            late: member(2),
            waited_ticks: arrival - start,
        }
    )));
    assert_eq!(k.watchkeeper(VESSEL, start + 40), Some(member(2)));
    assert_ne!(k.room_of(member(1)), in_room("h"));
}
