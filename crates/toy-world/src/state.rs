// PROVISIONAL(toy-world): state of a toy region, built on the kernel ledger ; exit: gate G1 passed (see PROVISIONAL.md).
use crate::payload::ToyPayload;
use kernel::{ApplyError, Fact, Ledger, LedgerError, LedgerRegistry, RegionState};
use serde::Serialize;

/// The two test units: indivisible, never added to one another (CO-T10).
pub const UNITS: [&str; 2] = ["toy-a", "toy-b"];
/// Reason of the initial balances (tick 0).
pub const REASON_GENESIS: &str = "genesis-test";
/// The two reasons of the creations and destructions drawn during the run.
pub const REASONS: [&str; 2] = ["toy-reason-a", "toy-reason-b"];

/// The registry of units and reasons of the toy world (CO-T17, CO-T18).
pub fn registry() -> LedgerRegistry {
    let mut r = LedgerRegistry::new().with_reason(REASON_GENESIS);
    for reason in REASONS {
        r = r.with_reason(reason);
    }
    for unit in UNITS {
        r = r.with_unit(unit, 1).expect("granularity 1 is valid");
    }
    r
}

/// State of a region: the ledger only. Serialized in canonical JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ToyState {
    ledger: Ledger,
}

impl Default for ToyState {
    fn default() -> Self {
        ToyState::new()
    }
}

impl ToyState {
    pub fn new() -> ToyState {
        ToyState {
            ledger: Ledger::new(registry()),
        }
    }

    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    /// Applies a payload to the ledger. Every change of the state goes
    /// through here, in generation and in replay alike (MJ-I5): a refusal
    /// leaves the state untouched.
    pub fn apply_payload(&mut self, payload: &ToyPayload) -> Result<(), LedgerError> {
        match payload {
            ToyPayload::Transferred {
                from,
                to,
                unit,
                amount,
            } => self
                .ledger
                .transfer(unit, &from.to_string(), &to.to_string(), *amount),
            ToyPayload::Created {
                holder,
                unit,
                amount,
                reason,
            } => self
                .ledger
                .create(unit, &holder.to_string(), *amount, reason),
            ToyPayload::Destroyed {
                holder,
                unit,
                amount,
                reason,
            } => self
                .ledger
                .destroy(unit, &holder.to_string(), *amount, reason),
            ToyPayload::Checkpointed { .. } => Ok(()),
        }
    }
}

impl RegionState<ToyPayload> for ToyState {
    fn apply(&mut self, fact: &Fact<ToyPayload>) -> Result<(), ApplyError> {
        self.apply_payload(fact.payload())
            .map_err(|_| ApplyError("the ledger refused the fact"))
    }
}
