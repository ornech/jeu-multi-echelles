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
        private_to_captain: false,
    }
}

fn door(a: &str, b: &str, rect: [u64; 4], cost_mm: u64) -> DeckDoor {
    DeckDoor {
        between: [a.into(), b.into()],
        rect,
        cost_mm,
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
            door("a", "b", [10, 4, 1, 2], 11_000),
            door("b", "c", [16, 10, 2, 1], 13_000),
        ],
        exterior_doors: Vec::new(),
    }
}

/// A world with one vessel of the test class, its crew member and an aboard passenger.
fn world(starting_genre: &str) -> Kernel {
    world_on(plan(), starting_genre)
}

/// The same world on the plan `deck`.
fn world_on(deck: DeckPlan, starting_genre: &str) -> Kernel {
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

fn changed(from: &str, to: &str) -> FactPayload {
    FactPayload::CharacterRoomChanged {
        character: CREW,
        vessel: VESSEL,
        from: from.into(),
        to: to.into(),
    }
}

/// PA-T02: a crew member goes two doors away; the change is written at the tick of the intent.
#[test]
fn pa_t02_a_move_takes_effect_at_the_tick_of_the_intent() {
    let mut k = world(HELM);
    assert_eq!(k.room_of(CREW), in_room("a"));
    let fact = k
        .submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted")
        .clone();
    assert_eq!(fact.tick(), 10);
    assert_eq!(fact.payload(), &changed("a", "c"));
    assert_eq!(fact.produced_by(), Some("w-1"));
    assert_eq!(k.room_of(CREW), in_room("c"));
}

/// PA-T03: two intents at the same tick are accepted one after the other; the second starts
/// from the room the first reached.
#[test]
fn pa_t03_two_moves_at_the_same_tick_follow_each_other() {
    let mut k = world(HELM);
    k.submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted");
    let second = k
        .submit_intent(10, &walk(CREW, "b", "w-2"))
        .expect("accepted")
        .clone();
    assert_eq!(second.payload(), &changed("c", "b"));
    assert_eq!(k.room_of(CREW), in_room("b"));
}

/// PA-T05: an unknown room, the current room and a room without way are refused; a passenger,
/// who has no room yet (Q1), cannot move.
#[test]
fn pa_t05_impossible_moves_are_refused_with_their_code() {
    let mut k = world(HELM);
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
/// move: `c` is reached from `a`, and `e` stays out of reach.
#[test]
fn pe_t03_no_move_goes_through_an_exterior_door() {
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
    let mut k = world_on(deck.clone(), HELM);
    let fact = k
        .submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted")
        .clone();
    assert_eq!(fact.payload(), &changed("a", "c"));
    let mut k = world_on(deck, HELM);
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

/// A world where the crew member went to `c`, then to `b`.
fn walked() -> Kernel {
    let mut k = world(HELM);
    k.submit_intent(10, &walk(CREW, "c", "w-1"))
        .expect("accepted");
    k.submit_intent(10, &walk(CREW, "b", "w-2"))
        .expect("accepted");
    k
}

/// PA-T06: one jump, tick by tick or jumps drawn on 5 roots give the same FactLog.
#[test]
fn pa_t06_any_jumps_give_the_same_fact_log() {
    let target = 10 + 20;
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

/// PA-T07: the starting genre comes from the data.
#[test]
fn pa_t07_the_starting_genre_comes_from_the_data() {
    // A genre present twice in the plan gives no starting room.
    assert_eq!(world(HALL).room_of(CREW), RoomOf::NotAboard);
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
    k.advance_to(30).expect("advance");
    k.submit_intent(30, &walk(CREW, "a", "w-3"))
        .expect("accepted");
    let rooms = |k: &Kernel| [k.room_of(CREW), k.room_of(PASSENGER)];
    let before = rooms(&k);
    let facts: Vec<Fact> = k.fact_log().facts().to_vec();
    k.rebuild_live_state();
    assert_eq!(rooms(&k), before);
    assert!(k.fact_log().facts() == facts.as_slice());
    k.check_live_state().expect("the same live state");
}
