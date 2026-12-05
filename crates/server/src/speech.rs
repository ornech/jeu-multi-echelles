//! The speech a session hears (specs/noyau/paroles-de-l-equipage.md, section 3.4): the memory
//! of the encounters of each vessel where a player stands, and the speech of the character's
//! room, written with crew numbers.

use std::collections::BTreeMap;
use std::sync::Mutex;

use protocol::message::{Listener, Me, SpeechParams, Utterance};

use crate::world_port::WorldPort;

/// The encounters each vessel remembers: neither a fact nor a state of the world, lost when the
/// server stops.
pub(crate) type Memories = Mutex<BTreeMap<kernel::EntityId, kernel::SpeechMemory>>;

/// What the character hears at `tick` in its room (specs/noyau/paroles-de-l-equipage.md, section
/// 3.4): the vessel's speech, of its room only, with crew numbers and first names.
pub(crate) fn heard(
    memories: &Memories,
    port: &dyn WorldPort,
    character: kernel::EntityId,
    tick: u64,
    members: &[kernel::CrewMemberView],
) -> Vec<protocol::message::Utterance> {
    let kernel::RoomOf::InRoom { vessel, room } = port.room_of(character) else {
        return Vec::new();
    };
    let utterances = {
        let mut memories = memories.lock().expect("speech lock");
        port.speech(vessel, tick, memories.entry(vessel).or_default())
    };
    let handle = |id| {
        members
            .iter()
            .position(|m| m.id == id)
            .map(|at| at as u64 + 1)
    };
    // The first name: the first word of the name, until the data has one (section 3.2).
    let first_name = |id| {
        members
            .iter()
            .find(|m| m.id == id)
            .and_then(|m| m.name.split_whitespace().next().map(str::to_owned))
    };
    utterances
        .into_iter()
        .filter(|u| u.room == room)
        .filter_map(|u| {
            let to = if u.to == character {
                Listener::Me(Me::Me)
            } else {
                Listener::Crew(handle(u.to)?)
            };
            let (kind, order_room) = match &u.order {
                Some((kind, order_room)) => (
                    serde_json::to_value(kind)
                        .ok()
                        .and_then(|k| k.as_str().map(str::to_owned)),
                    order_room.clone(),
                ),
                None => (None, None),
            };
            Some(Utterance {
                from: handle(u.from)?,
                to,
                key: u.occasion.key().to_owned(),
                variant: u.variant,
                params: SpeechParams {
                    name: u
                        .occasion
                        .names_listener()
                        .then(|| first_name(u.to))
                        .flatten(),
                    count: u.count,
                    kind,
                    room: order_room,
                },
            })
        })
        .collect()
}
