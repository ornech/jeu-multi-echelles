//! The server's view of the world: a narrow port, implemented by the kernel.
//!
//! The port exists so that a test can put a spy or a double behind the server (S8, S11 f, S11 g)
//! without changing the server. `PortStatus` owns its data: unlike the kernel's `IntentStatus`,
//! it borrows nothing, so it can cross the trait object.

use kernel::{
    EntityId, Intent, IntentRejection, IntentStatus, Kernel, LogbookView, PositionView,
    QueryRefusal, RadarImage, RoomOf, VesselView,
};

/// What the log says about an intent identifier (specs/noyau/intention-statut.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortStatus {
    Unknown,
    Same,
    Different,
}

/// The world the server talks to. `Send` because the server is shared between tasks.
pub trait WorldPort: Send {
    fn fact_log(&self) -> Option<&kernel::FactLog> {
        None
    }
    fn controlled_character(&self, account: &str) -> Option<EntityId>;
    fn intent_status(&self, intent: &Intent) -> PortStatus;
    fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<(), IntentRejection>;
    /// Advances the world to `tick` (`specs/noyau/avance-du-monde.md`): the stable codes of the
    /// failures reported on the deadlines, or the reason the world cannot advance.
    fn advance_to(&mut self, tick: u64) -> Result<Vec<&'static str>, String>;
    fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal>;
    fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal>;
    /// The sheet of the vessel whose place is the character's place.
    fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal>;
    /// The logbook the character holds the rights of: the default of an intent without logbook.
    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId>;
    /// The image of the onboard radar of the character (`specs/noyau/radar-de-bord.md`). A world
    /// without radar shows none.
    fn radar(&self, _character: EntityId, _time_ms: i64) -> RadarImage {
        RadarImage::Unavailable
    }
    /// Where a character stands aboard (`specs/noyau/presence-a-bord.md`). A world without
    /// presence has nobody aboard.
    fn room_of(&self, _character: EntityId) -> RoomOf {
        RoomOf::NotAboard
    }
}

/// Server time to world time: one region tick lasts `region_tick_ms` of server clock, and world
/// time runs `k` times faster (decision `valeur-de-k`).
/// Both values come from the world data (`world::read_time`), never from the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldTime {
    pub k: u64,
    pub region_tick_ms: u64,
}

impl From<world::TimeParameters> for WorldTime {
    fn from(p: world::TimeParameters) -> Self {
        WorldTime {
            k: p.k,
            region_tick_ms: p.region_tick_ms,
        }
    }
}

impl WorldTime {
    /// Local tick for a server clock reading. The clock is read here, at the server boundary,
    /// never in the kernel: the real duration is converted with `k` (`real_to_world_ms`), then the
    /// tick is the integer division by the tick duration (`region_tick`). A reading beyond the
    /// 64-bit world time saturates at `u64::MAX`.
    pub fn tick_at(&self, now_ms: u64) -> u64 {
        let Ok(duration) = kernel::TickDuration::new(self.region_tick_ms) else {
            return u64::MAX;
        };
        kernel::real_to_world_ms(now_ms, self.k)
            .and_then(|ms| kernel::region_tick(kernel::WorldTime(ms), duration))
            .unwrap_or(u64::MAX)
    }
}

impl WorldPort for Kernel {
    fn fact_log(&self) -> Option<&kernel::FactLog> {
        Some(Kernel::fact_log(self))
    }

    fn controlled_character(&self, account: &str) -> Option<EntityId> {
        Kernel::controlled_character(self, account)
    }

    fn intent_status(&self, intent: &Intent) -> PortStatus {
        match Kernel::intent_status(self, intent) {
            IntentStatus::Unknown => PortStatus::Unknown,
            IntentStatus::Same(_) => PortStatus::Same,
            IntentStatus::Different(_) => PortStatus::Different,
        }
    }

    fn submit_intent(&mut self, tick: u64, intent: &Intent) -> Result<(), IntentRejection> {
        Kernel::submit_intent(self, tick, intent).map(|_| ())
    }

    fn advance_to(&mut self, tick: u64) -> Result<Vec<&'static str>, String> {
        let reactions =
            Kernel::advance_to(self, tick).map_err(|e| format!("world.advance_failed {e:?}"))?;
        Ok(reactions
            .errors
            .iter()
            .map(|e| e.cause.code())
            .chain(reactions.refusals.iter().map(|r| r.code()))
            .collect())
    }

    fn read_logbook(
        &self,
        reader: EntityId,
        logbook: Option<EntityId>,
    ) -> Result<LogbookView, QueryRefusal> {
        Kernel::read_logbook(self, reader, logbook)
    }

    fn where_am_i(&self, character: EntityId) -> Result<PositionView, QueryRefusal> {
        Kernel::where_am_i(self, character)
    }

    fn vessel_view(&self, character: EntityId) -> Result<VesselView, QueryRefusal> {
        Kernel::vessel_view(self, character)
    }

    fn logbook_held_by(&self, character: EntityId) -> Option<EntityId> {
        Kernel::logbook_held_by(self, character)
    }

    fn radar(&self, character: EntityId, time_ms: i64) -> RadarImage {
        Kernel::radar(self, character, time_ms)
    }

    fn room_of(&self, character: EntityId) -> RoomOf {
        Kernel::room_of(self, character)
    }
}
