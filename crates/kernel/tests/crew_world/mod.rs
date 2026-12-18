//! The vessel of the crew tests (`specs/noyau/routine-de-l-equipage.md`,
//! `specs/noyau/ordres-a-l-equipage.md`): a plan, a routine and a crew the tests give. The
//! activities, genres, professions and lengths are the tests' own data.
#![allow(dead_code)]

use super::common;
use kernel::{
    BreakKind, DaySegment, DeckDoor, DeckPiece, DeckPlan, EntityId, FactPayload, JournalHeader,
    Kernel, Owner, SegmentPart, Workplace,
};

pub const BASE: EntityId = EntityId(1);
pub const VESSEL: EntityId = EntityId(3);
pub const VESSEL_PLACE: EntityId = EntityId(4);
pub const OWNER: EntityId = EntityId(6);
pub const ORGANIZATION: EntityId = EntityId(8);
/// The crew members are 10, 11, …
pub const FIRST: u64 = 10;

pub const CLASS: &str = "routine_class";
pub const HELM: &str = "helm";
pub const GALLEY: &str = "galley";
pub const BUNK: &str = "bunk";
pub const HALL: &str = "hall";
pub const WORKSHOP: &str = "workshop";

pub const KEEP: &str = "keep";
pub const EAT: &str = "eat";
pub const LABOUR: &str = "labour";
pub const IDLE: &str = "idle";
pub const REST: &str = "rest";

/// One profession works in `w1`; another in `w1` then `w2`; a third is absent from the table.
pub const ONE_ROOM: &str = "one_room";
pub const TWO_ROOMS: &str = "two_rooms";
pub const NOWHERE: &str = "nowhere";
pub const COMMANDER: &str = "in_command";

/// A minute is a tick: the kernel's region tick is 60 s of the world.
pub const DAY: u64 = 1_440;
/// The window of the breaks, in minutes, and the kinds of break of the tests.
pub const BREAK_EVERY: u64 = 120;
pub const DRINK: &str = "drink";
pub const STRETCH: &str = "stretch";
pub const BREAK_LENGTH: u64 = 10;
/// A genre no room of the plan has.
pub const ABSENT: &str = "absent";

pub fn room(id: &str, kind: &str, rect: [u64; 4]) -> DeckPiece {
    DeckPiece {
        piece: id.into(),
        kind: kind.into(),
        rect,
        category: None,
        private_to_captain: false,
    }
}

pub fn door(a: &str, b: &str, rect: [u64; 4], cost_mm: u64) -> DeckDoor {
    DeckDoor {
        between: [a.into(), b.into()],
        rect,
        cost_mm,
    }
}

/// A hall `c` with the helm `h`, the galley `m`, the bunks `q` and two workshops around it.
pub fn plan() -> DeckPlan {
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
            door("h", "c", [9, 14, 1, 2], 10_000),
            door("c", "m", [19, 14, 1, 2], 10_000),
            door("c", "q", [14, 9, 2, 1], 10_000),
            door("c", "w1", [14, 19, 2, 1], 10_000),
            door("m", "w2", [29, 14, 1, 2], 100_000),
        ],
        exterior_doors: Vec::new(),
    }
}

pub fn segment(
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
pub fn day_plan(work: u64) -> Vec<DaySegment> {
    vec![
        segment(KEEP, None, Some(SegmentPart::Watch), Some(HELM)),
        segment(EAT, Some(30), None, Some(GALLEY)),
        segment(LABOUR, Some(work), None, None),
        segment(EAT, Some(30), None, Some(GALLEY)),
        segment(IDLE, None, Some(SegmentPart::Rest), Some(GALLEY)),
        segment(REST, Some(480), None, Some(BUNK)),
    ]
}

pub fn definition(segments: Vec<DaySegment>, cap: u64) -> FactPayload {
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
        ordered_work_minutes: 120,
        pause_minutes: 30,
        pause_genre: GALLEY.into(),
        commanding_professions: vec![COMMANDER.into()],
        no_order_activities: vec![REST.into()],
        breaks: vec![],
        break_every_minutes: BREAK_EVERY,
        break_activities: vec![],
        reason: common::reason(),
    }
}

pub fn member(n: u64) -> EntityId {
    EntityId(FIRST + n)
}

/// A world with one vessel of the test class and its crew, the professions given in order;
/// `controlled` members are controlled by an account.
/// `routine` with the kinds of break `kinds`, as (activity, genre), taken during `activities`.
pub fn with_breaks(
    mut routine: FactPayload,
    kinds: &[(&str, &str)],
    activities: &[&str],
) -> FactPayload {
    if let FactPayload::CrewRoutineDefined {
        breaks,
        break_activities,
        ..
    } = &mut routine
    {
        *breaks = kinds
            .iter()
            .map(|(activity, genre)| BreakKind {
                activity: (*activity).into(),
                genre: (*genre).into(),
                minutes: BREAK_LENGTH,
            })
            .collect();
        *break_activities = activities.iter().map(|a| (*a).into()).collect();
    }
    routine
}

pub fn world(routine: FactPayload, professions: &[&str], controlled: &[u64]) -> Kernel {
    seeded_world(
        JournalHeader::UNSEEDED.seed,
        routine,
        professions,
        controlled,
    )
}

/// The world of the tests on a log whose header carries `seed`.
pub fn seeded_world(
    seed: u64,
    routine: FactPayload,
    professions: &[&str],
    controlled: &[u64],
) -> Kernel {
    let mut k = Kernel::with_header(
        "r1",
        JournalHeader {
            seed,
            ..JournalHeader::UNSEEDED
        },
    );
    common::record_catalog(&mut k, 1);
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

pub fn crew(n: usize) -> Vec<&'static str> {
    vec![ONE_ROOM; n]
}

pub fn standard(n: usize) -> Kernel {
    world(definition(day_plan(480), 420), &crew(n), &[])
}
