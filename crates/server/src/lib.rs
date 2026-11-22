//! Game server. S1: connection and authentication, no call to the kernel.
//!
//! The logic is a state machine over text messages with no input/output of its own, so that it
//! runs in tests without a network, without the real clock and without a random generator.
//! The TLS/WebSocket stack is exercised by `tests/tls.rs`; S2 will plug it onto this machine.

pub mod clock;
pub mod connection;
pub mod enrollment;
pub mod entropy;
