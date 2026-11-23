// PROVISIONAL(toy-world): technical fixture exercising the kernel, no game rule ; exit: gate G1 passed (see PROVISIONAL.md).
//! The toy world: the smallest world that exercises counter-based draws,
//! logical time, the chained journal, snapshots, replay and conservation
//! (`specs/noyau/monde-jouet.md`). Nothing here is a game rule.

mod authorization;
mod engine;
mod params;
mod payload;
mod state;

pub use authorization::{Authorization, AuthorizationError};
pub use engine::{
    DrawRecord, EMITTER, Region, RegionRun, ToyError, holder_id, run_all, run_region,
};
pub use params::{Params, ParamsError};
pub use payload::ToyPayload;
pub use state::{REASON_GENESIS, REASONS, ToyState, UNITS, registry};
