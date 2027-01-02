//! Game server. S1: connection and authentication. S2: intents and queries over the kernel.
//! Specification: `specs/noyau/squelette.md`.
//!
//! The logic is a state machine over text messages with no input/output of its own, so that it
//! runs in tests without a network, without the real clock and without a random generator.
//! The TLS/WebSocket stack is exercised by `tests/tls.rs`; `server run` plugs it onto this machine.

pub mod advance;
pub mod arrivals;
mod attendance;
pub mod clock;
pub mod connection;
pub mod enrollment;
pub mod entropy;
pub mod identity;
pub mod logging;
pub mod manager;
pub mod navigation;
pub mod net;
pub mod observatory;
pub mod persistence;
pub mod place_layouts;
mod release;
pub(crate) mod service;
pub mod signals;
pub(crate) mod speech;
pub mod starting;
pub mod users;
pub mod world_port;
