//! The speech a session hears (`specs/noyau/paroles-de-l-equipage.md`): PL-T05 to PL-T07, on the
//! starting world for a day. No key, room nor name is written here: all come from the data.

mod common;

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::crews::{crews, root, world};
use common::{ACCOUNT, Probe, open, world_rig_timed};
use kernel::{EntityId, RoomOf, SpeechMemory};
use protocol::message::{ServerMessage, Utterance};

/// A world rig whose session controls `character`, with its own copy of the starting world.
fn rig_for(character: EntityId) -> (common::WorldRig, Probe) {
    let probe = Probe {
        kernel: Arc::new(Mutex::new(world().kernel.clone())),
        calls: Arc::default(),
        control: Arc::new(Mutex::new(Some(HashMap::from([(
            ACCOUNT.to_string(),
            character.0,
        )])))),
        pause: Duration::ZERO,
    };
    (world_rig_timed(probe.clone(), world().time), probe)
}

/// An utterance of the whole vessel: its room, its key and its variant.
type Said = (String, String, u32);

/// A minute is a tick: a day of world.
const DAY: u64 = 1_440;

/// The speech of each message `aboard` of a day, what the whole vessel said each tick, as
/// (room, key, variant), and the room where `character` stood.
fn a_day(character: EntityId, vessel: EntityId) -> Vec<(Vec<Utterance>, Vec<Said>, String)> {
    let (rig, probe) = rig_for(character);
    let client = open(&rig.server, 1);
    let mut memory = SpeechMemory::default();
    let mut day = Vec::new();
    for tick in 1..=DAY {
        let (all, room) = {
            let mut k = probe.kernel.lock().unwrap();
            k.advance_to(tick).expect("the world advances");
            let RoomOf::InRoom { room, .. } = k.room_of(character) else {
                panic!("the character stands in a room");
            };
            (
                k.speech(vessel, tick, k.fact_log().facts(), &mut memory),
                room,
            )
        };
        let ServerMessage::Aboard { speech, .. } = client.conn.aboard(tick).expect("a message")
        else {
            panic!("an aboard message");
        };
        let all = all
            .into_iter()
            .map(|u| (u.room, u.occasion.key().to_string(), u.variant))
            .collect();
        day.push((speech, all, room));
    }
    day
}

/// PL-T05: a session gets only the speech of the room where its character stands. The character
/// is a crew member following its routine, so that it stands in several rooms during the day and
/// something is said away from it.
#[test]
fn pl_t05_a_session_hears_only_its_room() {
    let players: Vec<EntityId> = crews().players.iter().map(|p| p.0).collect();
    let (character, vessel) = *crews()
        .members
        .iter()
        .find(|(m, _)| !players.contains(m))
        .expect("a crew member following its routine");
    let day = a_day(character, vessel);
    let (mut heard, mut elsewhere) = (0, 0);
    for (tick, (speech, all, room)) in day.iter().enumerate() {
        let here: Vec<(&str, u32)> = all
            .iter()
            .filter(|(r, _, _)| r == room)
            .map(|(_, key, variant)| (key.as_str(), *variant))
            .collect();
        let got: Vec<(&str, u32)> = speech.iter().map(|u| (u.key.as_str(), u.variant)).collect();
        assert_eq!(got, here, "tick {}", tick + 1);
        heard += speech.len();
        elsewhere += all.iter().filter(|(r, _, _)| r != room).count();
    }
    assert!(heard > 0, "something is said in the character's room");
    assert!(elsewhere > 0, "something is said elsewhere");
}

fn data(table: &str) -> Vec<serde_json::Value> {
    let path = root().join("data/catalogue").join(format!("{table}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("the table")).expect("rows")
}

/// The msgstr of the speech keys in the client catalogue.
fn speech_texts() -> Vec<String> {
    let po = std::fs::read_to_string(root().join("client/locale/fr.po")).expect("the catalogue");
    let mut texts = Vec::new();
    let mut lines = po.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("msgid \"speech.") {
            let text = lines.next().expect("a msgstr");
            texts.push(
                text.trim_start_matches("msgstr \"")
                    .trim_end_matches('"')
                    .to_string(),
            );
        }
    }
    texts
}

fn sources(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("a directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(std::fs::read_to_string(&path).expect("a source"));
        }
    }
}

/// PL-T06 (PL-I1): the messages of a day hold only keys of the data, crew numbers, room
/// identifiers and first names; no displayable sentence is in `crates/`.
#[test]
fn pl_t06_only_keys_numbers_and_rooms() {
    let (character, vessel) = crews().players[0];
    let keys: BTreeSet<String> = data("parole")
        .iter()
        .map(|row| row["id"].as_str().expect("an id").to_string())
        .collect();
    let k = world().kernel.clone();
    let view = k.vessel_view(character).expect("a vessel view");
    let rooms: BTreeSet<String> = view.plan.pieces.iter().map(|p| p.piece.clone()).collect();
    let names: BTreeSet<String> = view
        .crew
        .iter()
        .filter_map(|m| m.name.split_whitespace().next().map(str::to_string))
        .collect();
    let mut count = 0;
    for (speech, _, _) in a_day(character, vessel) {
        for u in speech {
            count += 1;
            assert!(keys.contains(&u.key), "{u:?}");
            assert!(
                u.params.room.as_ref().is_none_or(|r| rooms.contains(r)),
                "{u:?}"
            );
            assert!(
                u.params.name.as_ref().is_none_or(|n| names.contains(n)),
                "{u:?}"
            );
        }
    }
    assert!(count > 0);
    let mut code = Vec::new();
    sources(&root().join("crates"), &mut code);
    let texts = speech_texts();
    assert!(!texts.is_empty(), "the speech has translations");
    for text in texts {
        let sentence = text.split('{').next().unwrap_or_default().trim();
        if sentence.len() < 8 {
            continue;
        }
        assert!(
            code.iter().all(|source| !source.contains(sentence)),
            "a displayable sentence in crates/: {sentence}"
        );
    }
}

/// PL-T07 (PL-I4): two servers on the same root, advanced alike, send the same speech and the
/// same variants.
#[test]
fn pl_t07_two_servers_say_the_same() {
    let (character, vessel) = crews().players[0];
    let first: Vec<Vec<Utterance>> = a_day(character, vessel).into_iter().map(|d| d.0).collect();
    let second: Vec<Vec<Utterance>> = a_day(character, vessel).into_iter().map(|d| d.0).collect();
    assert!(first.iter().any(|s| !s.is_empty()));
    assert_eq!(first, second);
}
