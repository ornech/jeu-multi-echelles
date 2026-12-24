//! What the players at hand tell each other between two ticks: relayed, never recorded
//! (`docs/decisions/2026-12-24-equipage-de-joueurs.md`). The world does not depend on it.

use kernel::{EntityId, RoomOf};
use protocol::message::{ServerMessage, SignalBody, SignalKind};

use crate::world_port::WorldPort;

/// The largest payload relayed, as JSON text, in bytes.
pub(crate) const LARGEST_PAYLOAD: usize = 2_048;

/// How many signals a slow connection may be late by before it misses some.
pub(crate) const BACKLOG: usize = 256;

/// Where a signal is perceived: the players of one place hear each other, and those of two
/// vessels by radio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Port(EntityId),
    Vessel(EntityId),
}

#[derive(Clone, Debug)]
pub struct Emitted {
    character: EntityId,
    place: Place,
    message: ServerMessage,
}

fn place_of(port: &dyn WorldPort, character: EntityId) -> Option<Place> {
    if let Some(presence) = port.port_presence(character)
        && port.in_station_port(character, presence.station)
    {
        return Some(Place::Port(presence.station));
    }
    match port.room_of(character) {
        RoomOf::InRoom { vessel, .. } => Some(Place::Vessel(vessel)),
        RoomOf::NotAboard => None,
    }
}

/// The signal of `character` where it stands; nothing off any place.
pub(crate) fn emitted(
    port: &dyn WorldPort,
    character: EntityId,
    body: &SignalBody,
) -> Option<Emitted> {
    Some(Emitted {
        character,
        place: place_of(port, character)?,
        message: ServerMessage::Signal {
            from: port.character_name(character)?,
            kind: body.kind,
            payload: body.payload.clone(),
            vessel: None,
        },
    })
}

/// What `character` perceives of a signal: nothing of its own; what is done in its place; and,
/// from another vessel within reach of the radio, words only.
pub(crate) fn heard(
    port: &dyn WorldPort,
    character: EntityId,
    signal: &Emitted,
) -> Option<ServerMessage> {
    if signal.character == character {
        return None;
    }
    let place = place_of(port, character)?;
    if place == signal.place {
        return Some(signal.message.clone());
    }
    let (Place::Vessel(own), Place::Vessel(other)) = (place, signal.place) else {
        return None;
    };
    let mut message = signal.message.clone();
    let ServerMessage::Signal {
        kind: SignalKind::Say,
        vessel,
        ..
    } = &mut message
    else {
        return None;
    };
    *vessel = Some(port.heard_by_radio(own, other)?);
    Some(message)
}
