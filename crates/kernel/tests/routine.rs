//! Routine of the crew (`specs/noyau/routine-de-l-equipage.md`): RU-T01 to RU-T09, RU-T11 and RU-T13 on
//! a vessel whose plan the test gives. Activities, genres, professions and lengths are the
//! test's own data.

mod common;
mod crew_world;

use crew_world::*;
use kernel::{Kernel, RoomOf};

/// Where the routine puts member `n` at `tick`: its activity and its room, or `None` while it
/// walks.
fn at(k: &Kernel, n: u64, tick: u64) -> (String, Option<String>) {
    let at = k.routine_of(member(n), tick).expect("a routine");
    let room = at.walking.is_none().then_some(at.room);
    (at.activity, room)
}

fn keeps_watch(k: &Kernel, n: u64, tick: u64) -> bool {
    at(k, n, tick) == (KEEP.into(), Some("h".into()))
}

/// RU-T01 (RU-I2): with six watchkeepers, exactly one keeps the watch at each tick of a day,
/// for 240 consecutive ticks each.
#[test]
fn ru_t01_one_watchkeeper_at_each_tick() {
    let k = standard(6);
    let mut length = [0u64; 6];
    for tick in DAY..2 * DAY {
        let keepers: Vec<u64> = (0..6).filter(|n| keeps_watch(&k, *n, tick)).collect();
        assert_eq!(keepers.len(), 1, "tick {tick}");
        assert_eq!(k.watchkeeper(VESSEL, tick), Some(member(keepers[0])));
        length[keepers[0] as usize] += 1;
    }
    assert_eq!(length, [240; 6]);
    // Consecutive: member 2 keeps it from 480 to 720.
    assert!(keeps_watch(&k, 2, DAY + 480) && keeps_watch(&k, 2, DAY + 719));
    assert!(!keeps_watch(&k, 2, DAY + 720));
}

/// RU-T02: two watchkeepers under a ceiling of 420 minutes leave the bridge without a
/// watchkeeper 600 minutes a day.
#[test]
fn ru_t02_a_small_crew_leaves_the_watch_uncovered() {
    let k = standard(2);
    let uncovered = (DAY..2 * DAY)
        .filter(|tick| k.watchkeeper(VESSEL, *tick).is_none())
        .count();
    assert_eq!(uncovered, 600);
}

/// RU-T03: a lone watchkeeper goes through the day of the test, each segment in its room; the
/// rest fills the day (here, nothing is left of it).
#[test]
fn ru_t03_the_day_goes_through_its_segments() {
    let k = standard(1);
    let day = DAY;
    // Watch 420, meal at 420, work at 450, meal at 930, sleep at 960; the rest is 0 minutes.
    assert_eq!(at(&k, 0, day + 10), (KEEP.into(), Some("h".into())));
    assert_eq!(at(&k, 0, day + 425), (EAT.into(), Some("m".into())));
    assert_eq!(at(&k, 0, day + 600), (LABOUR.into(), Some("w1".into())));
    assert_eq!(at(&k, 0, day + 935), (EAT.into(), Some("m".into())));
    assert_eq!(at(&k, 0, day + 1_000), (REST.into(), Some("q".into())));
    // With a shorter work, the rest takes what is left: 60 minutes idle.
    let k = world(definition(day_plan(420), 420), &crew(1), &[]);
    assert_eq!(at(&k, 0, day + 935), (IDLE.into(), Some("m".into())));
    assert_eq!(at(&k, 0, day + 885), (EAT.into(), Some("m".into())));
}

/// RU-T04: a profession with two rooms shares its work in two equal parts; a profession absent
/// from the table works in the room of the fallback genre.
#[test]
fn ru_t04_workplaces_and_fallback() {
    let k = world(definition(day_plan(480), 420), &[TWO_ROOMS, NOWHERE], &[]);
    // Member 0: watch 0-420, meal, work 450-930: w1 until 690, then w2.
    assert_eq!(at(&k, 0, DAY + 600).1.as_deref(), Some("w1"));
    assert_eq!(at(&k, 0, DAY + 800).1.as_deref(), Some("w2"));
    // Member 1: watch 420-840, meal, work 870-1350 at the helm.
    assert_eq!(at(&k, 1, DAY + 1_000), (LABOUR.into(), Some("h".into())));
}

/// RU-T05 (RU-I1): at a change of segment, the member walks until the arrival the presence
/// computes, then stands in the new room.
#[test]
fn ru_t05_the_member_walks_between_segments() {
    let k = world(definition(day_plan(480), 420), &[TWO_ROOMS], &[]);
    // From w1 to w2 at 690, through c and m: 10 + 10 + 10 + 10 + 10 + 95 m … long enough to
    // take several ticks at 1.4 m/s.
    let leave = DAY + 690;
    let at_leave = k.routine_of(member(0), leave).expect("a routine");
    let (from, arrival) = at_leave.walking.clone().expect("walking");
    assert_eq!((from.as_str(), at_leave.room.as_str()), ("w1", "w2"));
    assert!(arrival > leave + 1, "a walk of several ticks");
    assert_eq!(
        k.room_at(member(0), arrival - 1),
        RoomOf::Walking {
            vessel: VESSEL,
            from: "w1".into(),
            to: "w2".into(),
            arrival_tick: arrival
        }
    );
    assert_eq!(
        k.room_at(member(0), arrival),
        RoomOf::InRoom {
            vessel: VESSEL,
            room: "w2".into()
        }
    );
    // At the zero state, nobody walks.
    let k = standard(6);
    assert!((0..6).all(|n| k.routine_of(member(n), 0).unwrap().walking.is_none()));
}

/// RU-T06: a member an account controls follows no routine and starts in the room of the
/// starting genre; the others share the watch without it.
#[test]
fn ru_t06_a_controlled_member_has_no_routine() {
    let k = world(definition(day_plan(480), 420), &crew(3), &[1]);
    assert_eq!(k.routine_of(member(1), DAY), None);
    assert_eq!(
        k.room_at(member(1), DAY + 500),
        RoomOf::InRoom {
            vessel: VESSEL,
            room: "c".into()
        }
    );
    // Two watchkeepers: watches of 420 minutes.
    assert_eq!(k.watchkeeper(VESSEL, DAY + 419), Some(member(0)));
    assert_eq!(k.watchkeeper(VESSEL, DAY + 420), Some(member(2)));
}

/// RU-T07 (RU-I3): advancing a day writes no fact for the routine.
#[test]
fn ru_t07_the_routine_writes_no_fact() {
    let mut k = standard(6);
    let before = k.fact_log().facts().len();
    k.advance_to(2 * DAY).expect("a day");
    assert_eq!(k.fact_log().facts().len(), before);
}

fn draw(root: u64, index: u64) -> u64 {
    let mut z = root
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// RU-T08 (RU-I4): the readings after a day are the same whether the world went there in one
/// jump, tick by tick or by jumps drawn on five roots.
#[test]
fn ru_t08_any_jumps_give_the_same_routine() {
    let target = DAY + 777;
    let readings = |k: &Kernel| {
        let rooms: Vec<RoomOf> = (0..6).map(|n| k.room_of(member(n))).collect();
        (rooms, k.watchkeeper(VESSEL, target))
    };
    let mut once = standard(6);
    once.advance_to(target).expect("one jump");
    let mut each = standard(6);
    for tick in 3..=target {
        each.advance_to(tick).expect("one tick");
    }
    assert_eq!(readings(&once), readings(&each));
    assert!(once.fact_log().facts() == each.fact_log().facts());
    for root in 1..=5 {
        let mut jumps = standard(6);
        let (mut tick, mut index) = (2, 0);
        while tick < target {
            tick = target.min(tick + 1 + draw(root, index) % 97);
            jumps.advance_to(tick).expect("a jump");
            index += 1;
        }
        assert_eq!(readings(&once), readings(&jumps), "root {root}");
    }
}

/// RU-T09 (RU-I5): rooms and hours follow the data; the routine's code names no activity,
/// genre nor profession.
#[test]
fn ru_t09_rooms_and_hours_come_from_the_data() {
    let short = world(definition(day_plan(480), 300), &crew(1), &[]);
    // A ceiling of 300 minutes ends the watch at 300.
    assert_eq!(at(&short, 0, DAY + 305).0, EAT);
    let mut moved = day_plan(480);
    moved[1].genre = Some(WORKSHOP.into());
    // Two rooms of that genre: the lone member takes the first one.
    let k = world(definition(moved, 420), &crew(1), &[]);
    assert_eq!(at(&k, 0, DAY + 425), (EAT.into(), Some("w1".into())));
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routine.rs"),
    )
    .expect("the source");
    let code: String = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    assert!(!code.contains('"'), "no string literal in the routine");
}

/// RU-T13: with several rooms of a genre, each member has its own, by crew rank and room
/// identifier; beyond the number of rooms, members share them in turn.
#[test]
fn ru_t13_each_member_has_its_own_room_of_a_genre() {
    let mut moved = day_plan(480);
    moved[1].genre = Some(WORKSHOP.into());
    let k = world(definition(moved, 420), &crew(3), &[]);
    // Three watches of 420 minutes; member n eats from n × 420 + 420.
    let rooms: Vec<Option<String>> = (0..3).map(|n| at(&k, n, DAY + n * 420 + 425).1).collect();
    let expected = ["w1", "w2", "w1"].map(|r| Some(r.to_string()));
    assert_eq!(rooms, expected);
}

/// RU-T11: in routine, the incoming watchkeeper reaches the bridge at the first tick of its
/// watch, having left early; the watchkeeper changes at that tick.
#[test]
fn ru_t11_the_relief_arrives_on_time() {
    let k = standard(6);
    // Member 1 sleeps in `q` before its watch at 240; it leaves early and arrives at 240.
    let start = DAY + 240;
    let before = k.routine_of(member(1), start - 1).expect("a routine");
    assert_eq!(before.activity, KEEP);
    assert_eq!(before.walking, Some(("q".into(), start)));
    assert!(keeps_watch(&k, 1, start));
    assert!(keeps_watch(&k, 0, start - 1));
    assert_eq!(k.watchkeeper(VESSEL, start - 1), Some(member(0)));
    assert_eq!(k.watchkeeper(VESSEL, start), Some(member(1)));
    // Without a following watchkeeper, the outgoing one leaves at the end of its watch.
    let k = standard(2);
    assert!(keeps_watch(&k, 1, DAY + 839));
    assert!(!keeps_watch(&k, 1, DAY + 840));
    assert_eq!(k.watchkeeper(VESSEL, DAY + 840), None);
}
