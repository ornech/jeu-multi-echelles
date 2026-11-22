//! Deterministic simulation kernel (`no_std`, `alloc` only).
//!
//! Actors emit intentions; the kernel validates them and writes facts to the
//! fact log. A companion robot reacts to facts by its protocol (data) (`.claude/rules/noyau.md`). No clock, no global randomness: the
//! caller provides the tick.

#![no_std]

extern crate alloc;

mod fact;
mod fact_log;
mod kernel;
mod protocol;

pub use fact::{EntityId, Fact, FactKind, FactPayload, MessageParams};
pub use fact_log::{FactLog, FactLogError};
pub use kernel::{Kernel, SubmitError};
pub use protocol::{ParamSource, ProtocolRule, DEFAULT_PROTOCOL};
