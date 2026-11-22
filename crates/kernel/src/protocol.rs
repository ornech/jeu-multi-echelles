//! Logbook protocol of a robot, as data: for each fact type, whether the robot
//! records it, with which message identifier and which parameters
//! (`docs/decisions/2026-11-22-consignation-reactive-du-robot.md`, point 2).
//! A robot model or an update changes this table, not the code.

/// Where the value of a message parameter comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamSource {
    /// The `base` field of the fact payload.
    Base,
    /// The tick of the fact.
    Tick,
}

/// One line of the protocol: a fact type recorded by the robot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProtocolRule {
    pub fact_type: &'static str,
    /// Entry category of the recorded entry (identifier of `ENTRY_CATEGORIES`).
    pub category: &'static str,
    pub message_id: &'static str,
    /// Parameters of the message: (name, source).
    pub params: &'static [(&'static str, ParamSource)],
}

/// Protocol of the base robot. A fact type absent from the table is not recorded.
pub const DEFAULT_PROTOCOL: &[ProtocolRule] = &[ProtocolRule {
    fact_type: "vessel.departure.occurred",
    category: "navigation",
    message_id: "decollage",
    params: &[("base", ParamSource::Base), ("tick", ParamSource::Tick)],
}];
