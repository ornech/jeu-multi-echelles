//! Which played characters have their player there (`specs/noyau/survie-du-personnage.md`): the
//! first open session of a character wakes it, the last one to close leaves it to itself.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::Ordering;

use kernel::{EntityId, Intent, IntentBody, Rest};

use crate::service::World;
use crate::world_port::WorldPort;

/// The open sessions of each character.
#[derive(Default)]
pub(crate) struct Attendance(Mutex<BTreeMap<EntityId, u32>>);

/// Declares the rest of a character to the world; nothing for a character without needs or
/// already in that rest.
fn declare(port: &mut dyn WorldPort, tick: u64, character: EntityId, rest: Rest) -> bool {
    if port
        .needs_of(character, tick)
        .is_none_or(|needs| (needs.rest == Rest::Away) == (rest == Rest::Away))
    {
        return false;
    }
    // The length of the log makes the name unique: it grows with each accepted intent.
    let facts = port.fact_log().map_or(0, |log| log.facts().len());
    port.submit_intent(
        tick,
        &Intent {
            intent_id: format!("{}:attendance:{tick}:{facts}", character.0),
            character,
            session_character: character,
            body: IntentBody::Rest { rest },
        },
    )
    .is_ok()
}

impl World {
    /// The character played by an account, now counted as there; `None` until the account plays
    /// one.
    pub(crate) fn arrive(&self, account: &str) -> Option<EntityId> {
        let mut port = self.port.lock().expect("world lock");
        let character = port.controlled_character(account)?;
        *self
            .attendance
            .0
            .lock()
            .expect("attendance lock")
            .entry(character)
            .or_default() += 1;
        self.settle_now(&mut **port);
        Some(character)
    }

    /// Called from a destructor: a poisoned lock is left alone rather than panicking again.
    pub(crate) fn leave(&self, character: EntityId) {
        let Ok(mut port) = self.port.lock() else {
            return;
        };
        if let Ok(mut sessions) = self.attendance.0.lock()
            && let Some(count) = sessions.get_mut(&character)
        {
            *count -= 1;
            if *count == 0 {
                sessions.remove(&character);
            }
        }
        self.settle_now(&mut **port);
    }

    /// At the reached tick, never at the clock's: a world catching up must not find a fact ahead
    /// of its next slice.
    fn settle_now(&self, port: &mut dyn WorldPort) {
        if self.settle(port, self.reached.load(Ordering::SeqCst)) {
            // A failure is kept by the store and refuses the next intents.
            let _ = self.persist(port, None);
        }
    }

    /// Brings the world in line with the open sessions; true when a fact was added. Repeated at
    /// each advance: a tick closed by a checkpoint or already passed refuses the declaration, and a server that
    /// crashed left its players there.
    pub(crate) fn settle(&self, port: &mut dyn WorldPort, tick: u64) -> bool {
        let Ok(sessions) = self.attendance.0.lock() else {
            return false;
        };
        let mut changed = false;
        for character in port.present_characters() {
            if !sessions.contains_key(&character) {
                changed |= declare(port, tick, character, Rest::Away);
            }
        }
        for character in sessions.keys() {
            changed |= declare(port, tick, *character, Rest::Awake);
        }
        changed
    }
}
