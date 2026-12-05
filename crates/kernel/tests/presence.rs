//! Presence aboard (`specs/noyau/presence-a-bord.md`): PA-T02, PA-T03, PA-T05 to PA-T08 on a
//! vessel whose plan the test gives, and PE-T03 (`specs/noyau/porte-exterieure.md`). Genres, speed and rooms are the test's own data.

mod common;

use kernel::{
    DeckDoor, DeckPiece, DeckPlan, EntityId, ExteriorDoor, Fact, FactPayload, Intent, IntentBody,
    Kernel, Owner, RoomOf,
};

const BASE: EntityId = EntityId(1);
const CREW: EntityId = EntityId(2);
const VESSEL: EntityId = EntityId(3);
const VESSEL_PLACE: EntityId = EntityId(4);
const OWNER: EntityId = EntityId(6);
const PASSENGER: EntityId = EntityId(7);

/// The class of the test, with its own plan.
const CLASS: &str = "presence_class";
/// The genres of the test plan.
const HELM: &str = "helm";
const HALL: &str = "hall";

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

/// `a` (helm) - `b` (hall) - `c` (hall) in a row of doors; `e` has none.
fn plan() -> DeckPlan {
    DeckPlan {
        hull: [40, 40],
        pieces: vec![
            room("a", HELM, [0, 0, 10, 10]),
            room("b", HALL, [11, 0, 10, 10]),
            room("c", HALL, [11, 11, 10, 10]),
            room("e", HALL, [30, 30, 10, 10]),
        ],
        doors: vec![
            door("a", "b", [10, 4, 1, 2]),
            door("b", "c", [16, 10, 2, 1]),
        ],
        exterior_doors: Vec::new(),
    }
}

/// From the centre of `a` to the centre of `c` through the two doors, in millimetres:
/// 5.5 + 5.5 m to `b`, then 6.5 + 6.5 m to `c`.
const A_TO_C_MM: u64 = 24_000;

/// The kernel's region tick, in milliseconds of the world.
const TICK_MS: u64 = kernel::TickDuration::REGION_DEFAULT_MS;

/// A world with one vessel of the test class, its crew member and an aboard passenger.
fn world(starting_genre: &str, walking_speed: u64) -> Kernel {
    world_on(plan(), starting_genre, walking_speed)
}

/// The same world on the plan `deck`.
fn world_on(deck: DeckPlan, starting_genre: &str, walking_speed: u64) -> Kernel {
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
                plan: deck.clone(),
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
            starting_genre: starting_genre.to_string(),
            walking_speed,
            crew_only_genres: vec![HELM.to_string()],
            reason: reason(),
        },
    )
    .expect("the presence convention");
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
    let facts = [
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
        character(CREW, VESSEL_PLACE),
        character(PASSENGER, VESSEL_PLACE),
        FactPayload::VesselCrewMemberAssigned {
            vessel: VESSEL,
            character: CREW,
            role: None,
            reason: reason(),
        },
    ];
    for fact in facts {
        k.record_world_fact(2, fact).expect("creation accepted");
    }
    k
}

fn walk(character: EntityId, to: &str, id: &str) -> Intent {
    Intent {
        intent_id: id.to_string(),
        character,
        session_character: character,
        body: IntentBody::RoomMove { room: to.into() },
    }
}

fn in_room(room: &str) -> RoomOf {
    RoomOf::InRoom {
        vessel: VESSEL,
        room: room.into(),
    }
}

/// The arrival a walk of `length` mm at `speed` mm/s started at `tick` gives.
fn arrival(tick: u64, length: u64, speed: u64) -> u64 {
    tick + (length * 1000).div_ceil(speed).div_ceil(TICK_MS).max(1)
}

const SPEED: u64 = 100;

/// PA-T02: a crew member walks two doors away; the arrival is at the computed tick.
#[test]
fn pa_t02_a_walk_reaches_its_room_at_the_computed_tick() {
    let mut k = world(HELM, SPEED);
    assert_eq!(k.room_of(CREW), in_room("a"));
    let started = k
        .submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted")
        .clone();
    let due = arrival(10, A_TO_C_MM, SPEED);
    assert_eq!(
        started.payload(),
        &FactPayload::CharacterWalkStarted {
            character: CREW,
            vessel: VESSEL,
            from: "a".into(),
            to: "c".into(),
            arrival_tick: due,
        }
    );
    assert_eq!(started.produced_by(), Some("w-1"));
    k.advance_to(due - 1).expect("advance");
    assert!(matches!(k.room_of(CREW), RoomOf::Walking { .. }));
    k.advance_to(due).expect("advance");
    let reached = k.fact_log().facts().last().expect("a fact").clone();
    assert_eq!(reached.tick(), due);
    assert_eq!(reached.causation(), Some(started.id()));
    assert_eq!(
        reached.payload(),
        &FactPayload::CharacterRoomReached {
            character: CREW,
            vessel: VESSEL,
            room: "c".into(),
        }
    );
    assert_eq!(k.room_of(CREW), in_room("c"));
}

/// PA-T03: on the way, the character is in no room and a new move is refused.
#[test]
fn pa_t03_a_walking_character_cannot_move_again() {
    let mut k = world(HELM, SPEED);
    k.submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted");
    assert_eq!(
        k.room_of(CREW),
        RoomOf::Walking {
            vessel: VESSEL,
            from: "a".into(),
            to: "c".into(),
            arrival_tick: arrival(10, A_TO_C_MM, SPEED),
        }
    );
    let refused = k
        .submit_intent(10, &walk(CREW, "b", "w-2"))
        .expect_err("refused");
    assert_eq!(refused.reason(), "presence.not_in_room");
}

/// PA-T05: an unknown room, the current room and a room without way are refused; a passenger,
/// who has no room yet (Q1), cannot move.
#[test]
fn pa_t05_impossible_moves_are_refused_with_their_code() {
    let mut k = world(HELM, SPEED);
    let len = k.fact_log().len();
    let reason = |k: &mut Kernel, character, to: &str| {
        k.submit_intent(10, &walk(character, to, "w-x"))
            .expect_err("refused")
            .reason()
    };
    assert_eq!(reason(&mut k, CREW, "z"), "presence.room_unknown");
    assert_eq!(reason(&mut k, CREW, "a"), "presence.same_room");
    assert_eq!(reason(&mut k, CREW, "e"), "presence.room_unreachable");
    assert_eq!(k.room_of(PASSENGER), RoomOf::NotAboard);
    assert_eq!(reason(&mut k, PASSENGER, "b"), "presence.not_in_room");
    assert_eq!(k.fact_log().len(), len, "a refusal writes no fact");
}

/// PE-T03 (`specs/noyau/porte-exterieure.md`, PE1): exterior doors on every piece change no
/// walk: the same arrival from `a` to `c`, and `e` stays out of reach.
#[test]
fn pe_t03_no_walk_goes_through_an_exterior_door() {
    let mut deck = plan();
    deck.exterior_doors = vec![
        ExteriorDoor {
            piece: "a".into(),
            rect: [0, 4, 1, 2],
        },
        ExteriorDoor {
            piece: "c".into(),
            rect: [21, 14, 1, 2],
        },
        ExteriorDoor {
            piece: "e".into(),
            rect: [30, 34, 1, 2],
        },
    ];
    let mut k = world_on(deck.clone(), HELM, SPEED);
    let started = k
        .submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted")
        .clone();
    assert!(matches!(
        started.payload(),
        FactPayload::CharacterWalkStarted { arrival_tick, .. }
            if *arrival_tick == arrival(10, A_TO_C_MM, SPEED)
    ));
    let mut k = world_on(deck, HELM, SPEED);
    assert_eq!(
        k.submit_intent(10, &walk(CREW, "e", "w-2"))
            .expect_err("refused")
            .reason(),
        "presence.room_unreachable"
    );
}

/// A counter-based draw: the same root and index always give the same value.
fn draw(root: u64, index: u64) -> u64 {
    let mut z = root
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn walked() -> Kernel {
    let mut k = world(HELM, SPEED);
    k.submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted");
    k
}

/// PA-T06: one jump, tick by tick or jumps drawn on 5 roots give the same FactLog.
#[test]
fn pa_t06_any_jumps_give_the_same_arrival() {
    let target = arrival(10, A_TO_C_MM, SPEED) + 3;
    let mut once = walked();
    once.advance_to(target).expect("one jump");
    let mut each = walked();
    for tick in 11..=target {
        each.advance_to(tick).expect("one tick");
    }
    assert!(once.fact_log().facts() == each.fact_log().facts());
    for root in 1..=5 {
        let mut jumps = walked();
        let (mut tick, mut index) = (10, 0);
        while tick < target {
            tick = target.min(tick + 1 + draw(root, index) % 3);
            jumps.advance_to(tick).expect("a jump");
            index += 1;
        }
        assert!(
            once.fact_log().facts() == jumps.fact_log().facts(),
            "root {root}"
        );
    }
}

/// PA-T07: speed and starting genre come from the data.
#[test]
fn pa_t07_speed_and_starting_genre_come_from_the_data() {
    let mut slow = world(HELM, SPEED / 2);
    let started = slow
        .submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted")
        .clone();
    let FactPayload::CharacterWalkStarted { arrival_tick, .. } = started.payload() else {
        panic!("a walk");
    };
    assert_eq!(*arrival_tick, arrival(10, A_TO_C_MM, SPEED / 2));
    assert_ne!(*arrival_tick, arrival(10, A_TO_C_MM, SPEED));
    // A genre present twice in the plan gives no starting room.
    assert_eq!(world(HALL, SPEED).room_of(CREW), RoomOf::NotAboard);
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/presence.rs"),
    )
    .expect("the component");
    let code = source.split("#[cfg(test)]").next().expect("the code");
    for genre in [
        "bridge",
        "airlock",
        "corridor",
        "quarters",
        "mess",
        "module_bay",
        "system_room",
    ] {
        assert!(!code.contains(&format!("\"{genre}\"")), "{genre}");
    }
}

/// PA-T08: a live state rebuilt from the FactLog gives the same rooms.
#[test]
fn pa_t08_the_rooms_are_rebuilt_from_the_fact_log() {
    let mut k = walked();
    k.advance_to(arrival(10, A_TO_C_MM, SPEED))
        .expect("advance");
    k.submit_intent(30, &walk(CREW, "b", "w-2"))
        .expect("accepted");
    let rooms = |k: &Kernel| [k.room_of(CREW), k.room_of(PASSENGER)];
    let before = rooms(&k);
    let facts: Vec<Fact> = k.fact_log().facts().to_vec();
    k.rebuild_live_state();
    assert_eq!(rooms(&k), before);
    assert!(k.fact_log().facts() == facts.as_slice());
    k.check_live_state().expect("the same live state");
}
