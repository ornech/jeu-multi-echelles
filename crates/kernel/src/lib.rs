//! Deterministic simulation kernel (`no_std`, `alloc` only).
//!
//! Actors emit intentions; the kernel validates them and writes facts to the
//! fact log. A companion robot reacts to facts by its protocol (data) (`.claude/rules/noyau.md`). No clock, no global randomness: the
//! caller provides the tick.

#![no_std]

extern crate alloc;

mod creation;
mod entry;
mod fact;
mod fact_log;
mod intent;
mod kernel;
mod protocol;
mod registry;

pub use creation::{CreationError, EntityKind};
pub use entry::EntryError;
pub use fact::{
    Claim, ClaimParams, ClaimValue, ComponentSpec, EntityId, EntryContent, Fact, FactKind,
    FactPayload, MessageParams, Owner, SystemSpec,
};
pub use fact_log::{FactLog, FactLogError};
pub use intent::{Intent, IntentBody, IntentRejection};
pub use kernel::{Kernel, SubmitError};
pub use protocol::{DEFAULT_PROTOCOL, ParamSource, ProtocolRule};
pub use registry::{
    CLAIM_PARAMS, CREATION_REASONS, ENTRY_CATEGORIES, EntryCategory, INTERFACE_TYPES, ParamKind,
    RecipeComponent, RecipeSystem, SystemCategory, VESSEL_RECIPES, VesselRecipe,
};
