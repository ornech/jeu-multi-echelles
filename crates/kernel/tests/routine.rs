//! Routine of the crew (`specs/noyau/routine-de-l-equipage.md`): RU-T01 to RU-T09 and RU-T11 on
//! a vessel whose plan the test gives. Activities, genres, professions and lengths are the
//! test's own data.

mod common;

use kernel::{
    DaySegment, DeckDoor, DeckPiece, DeckPlan, EntityId, FactPayload, Kernel, Owner, RoomOf,
    SegmentPart, Workplace,
};

const BASE: EntityId = EntityId(1);
const VESSEL: EntityId = EntityId(3);
const VESSEL_PLACE: EntityId = EntityId(4);
const OWNER: EntityId = EntityId(6);
const ORGANIZATION: EntityId = EntityId(8);
/// The crew members are 10, 11, …
const FIRST: u64 = 10;

const CLASS: &str = "routine_class";
const HELM: &str = "helm";
const GALLEY: &str = "galley";
const BUNK: &str = "bunk";
const HALL: &str = "hall";
const WORKSHOP: &str = "workshop";

const KEEP: &str = "keep";
const EAT: &str = "eat";
const LABOUR: &str = "labour";
const IDLE: &str = "idle";
const REST: &str = "rest";

/// One profession works in `w1`; another in `w1` then `w2`; a third is absent from the table.
const ONE_ROOM: &str = "one_room";
const TWO_ROOMS: &str = "two_rooms";
const NOWHERE: &str = "nowhere";

const SPEED: u64 = 1_400;
/// A minute is a tick: the kernel's region tick is 60 s of the world.
const DAY: u64 = 1_440;

fn room(id: &str, kind: &str, rect: [u64; 4]) -> DeckPiece {
    DeckPiece {
        piece: id.into(),
        kind: kind.into(),
        rect,
        category: None,
    }
}

fn door(a: &str, b: &str, rect: [u64; 4]) -> DeckDoor {
    DeckDoor {
        between: [a.into(), b.into()],
        rect,
    }
}

/// A hall `c` with the helm `h`, the galley `m`, the bunks `q` and two workshops around it.
fn plan() -> DeckPlan {
    DeckPlan {
        hull: [200, 200],
        pieces: vec![
            room("c", HALL, [10, 10, 10, 10]),
            room("h", HELM, [0, 10, 10, 10]),
            room("m", GALLEY, [20, 10, 10, 10]),
            room("q", BUNK, [10, 0, 10, 10]),
            room("w1", WORKSHOP, [10, 20, 10, 10]),
            room("w2", WORKSHOP, [120, 10, 10, 10]),
        ],
        doors: vec![
            door("h", "c", [9, 14, 1, 2]),
            door("c", "m", [19, 14, 1, 2]),
            door("c", "q", [14, 9, 2, 1]),
            door("c", "w1", [14, 19, 2, 1]),
            door("m", "w2", [29, 14, 1, 2]),
        ],
    }
}

fn segment(
    activity: &str,
    minutes: Option<u64>,
    part: Option<SegmentPart>,
    genre: Option<&str>,
) -> DaySegment {
    DaySegment {
        activity: activity.into(),
        minutes,
        part,
        genre: genre.map(Into::into),
    }
}

/// The day of the test: watch, meal 30, work 480, meal 30, the rest idle, sleep 480.
fn day_plan(work: u64) -> Vec<DaySegment> {
    vec![
        segment(KEEP, None, Some(SegmentPart::Watch), Some(HELM)),
        segment(EAT, Some(30), None, Some(GALLEY)),
        segment(LABOUR, Some(work), None, None),
        segment(EAT, Some(30), None, Some(GALLEY)),
        segment(IDLE, None, Some(SegmentPart::Rest), Some(GALLEY)),
        segment(REST, Some(480), None, Some(BUNK)),
    ]
}

fn definition(segments: Vec<DaySegment>, cap: u64) -> FactPayload {
    FactPayload::CrewRoutineDefined {
        segments,
        workplaces: vec![
            Workplace {
                profession: ONE_ROOM.into(),
                rooms: vec!["w1".into()],
            },
            Workplace {
                profession: TWO_ROOMS.into(),
                rooms: vec!["w1".into(), "w2".into()],
            },
        ],
        watch_cap_minutes: cap,
        fallback_genre: HELM.into(),
        relief_wait_minutes: 60,
        ship_time_offset_minutes: 0,
        reason: common::reason(),
    }
}

fn member(n: u64) -> EntityId {
    EntityId(FIRST + n)
}

/// A world with one vessel of the test class and its crew, the professions given in order;
/// `controlled` members are controlled by an account.
fn world(routine: FactPayload, professions: &[&str], controlled: &[u64]) -> Kernel {
    let mut k = common::kernel_with_catalog();
    let reason = common::reason;
    let class = common::definitions()
        .into_iter()
        .find_map(|p| match p {
            FactPayload::VesselClassDefined {
                designation,
                categories,
                slots,
                module_places,
                dockable,
                ..
            } => Some(FactPayload::VesselClassDefined {
                vessel_class: CLASS.to_string(),
                designation,
                categories,
                slots,
                module_places,
                plan: plan(),
                dockable,
                reason: reason(),
            }),
            _ => None,
        })
        .expect("a class");
    k.record_world_fact(1, class).expect("the test class");
    k.record_world_fact(
        1,
        FactPayload::PresenceConventionDefined {
            starting_genre: HALL.to_string(),
            walking_speed: SPEED,
            crew_only_genres: vec![HELM.to_string()],
            reason: reason(),
        },
    )
    .expect("the presence convention");
    k.record_world_fact(1, routine).expect("the routine");
    let mut next = 100;
    let systems = common::systems(|| {
        next += 1;
        EntityId(next)
    });
    let place = |place| FactPayload::PlaceCreationCompleted {
        place,
        enclosing_place: None,
        name: None,
        reason: reason(),
        docks: None,
    };
    let character = |character, place| FactPayload::CharacterCreationCompleted {
        character,
        name: "Name".to_string(),
        place,
        reason: reason(),
    };
    let mut facts = vec![
        place(BASE),
        character(OWNER, BASE),
        place(VESSEL_PLACE),
        FactPayload::VesselRegistrationCompleted {
            vessel: VESSEL,
            owner: Owner::Character(OWNER),
            vessel_class: CLASS.to_string(),
            place: VESSEL_PLACE,
            moored_at: BASE,
            permanent_identity: "PI-3".to_string(),
            name: "Aube".to_string(),
            flag: "reference_flag".to_string(),
            systems,
            categories: common::vessel_class().1,
            modules: Vec::new(),
            reason: reason(),
            dock: None,
        },
        FactPayload::OrganizationDeclared {
            organization: ORGANIZATION,
            name: "crew_organization".into(),
            organization_type: "test".into(),
        },
    ];
    for (n, profession) in professions.iter().enumerate() {
        let id = member(n as u64);
        facts.push(character(id, VESSEL_PLACE));
        facts.push(FactPayload::CharacterInitialAffiliationAssigned {
            character: id,
            organization: ORGANIZATION,
            profession: (*profession).into(),
            reason: reason(),
        });
        facts.push(FactPayload::VesselCrewMemberAssigned {
            vessel: VESSEL,
            character: id,
            role: None,
            reason: reason(),
        });
        if controlled.contains(&(n as u64)) {
            facts.push(FactPayload::CharacterControlAssigned {
                character: id,
                account: format!("account-{n}"),
                reason: reason(),
            });
        }
    }
    for fact in facts {
        k.record_world_fact(2, fact).expect("creation accepted");
    }
    k
}

fn crew(n: usize) -> Vec<&'static str> {
    vec![ONE_ROOM; n]
}

fn standard(n: usize) -> Kernel {
    world(definition(day_plan(480), 420), &crew(n), &[])
}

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
    // Two rooms of that genre: the fallback genre.
    let k = world(definition(moved, 420), &crew(1), &[]);
    assert_eq!(at(&k, 0, DAY + 425), (EAT.into(), Some("h".into())));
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
