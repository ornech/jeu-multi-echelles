//! Conservation ledger: balances per unit and per holder (an entity identifier), in integers only.
//!
//! Laws (specs/noyau/conservation.md): CO-I1 (no float), CO-I2 (for each
//! unit, sum of balances = cumulative creations - cumulative destructions),
//! CO-I6 (no balance below zero), CO-I7 (no silent overflow), CO-I8 and Q4
//! (units and reasons come from data, unknown ones are refused).
//!
//! Not covered here: provenance by affair (CO-I3..I5) and obligations (CO-I9,
//! CO-I10); deferred to phase 3 (gate G3), decided 2026-11-23.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use serde::{Deserialize, Serialize};

use crate::fact::EntityId;

/// Declared units and creation/destruction reasons (data, never code).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LedgerRegistry {
    /// Unit name -> granularity: every amount of the unit is a multiple of it
    /// (1 for a divisible unit; the indivisible unit of the type otherwise).
    units: BTreeMap<String, u64>,
    reasons: BTreeSet<String>,
}

impl LedgerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares a unit; a granularity of 0 is refused.
    pub fn with_unit(mut self, unit: &str, granularity: u64) -> Result<Self, LedgerError> {
        if granularity == 0 {
            return Err(LedgerError::ZeroGranularity);
        }
        self.units.insert(String::from(unit), granularity);
        Ok(self)
    }

    pub fn with_reason(mut self, reason: &str) -> Self {
        self.reasons.insert(String::from(reason));
        self
    }

    /// Whether a creation or destruction reason is declared.
    pub fn has_reason(&self, reason: &str) -> bool {
        self.reasons.contains(reason)
    }
}

/// Whether a ledger reason makes quantities appear or vanish (data).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LedgerDirection {
    Creation,
    Destruction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerError {
    UnknownUnit,
    UnknownReason,
    ZeroAmount,
    ZeroGranularity,
    /// The amount is not a multiple of the unit's declared indivisible quantity.
    NotAMultiple,
    /// The source balance is lower than the amount (CO-I6).
    Insufficient,
    /// An addition would exceed the integer range (CO-I7).
    Overflow,
    /// Two different units cannot be added (CO-T10).
    UnitMismatch,
    /// A unit whose books do not balance (CO-I2); carries the unit.
    Imbalance(String),
}

/// An integer amount of one unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    pub unit: String,
    pub amount: u64,
}

/// Adds two quantities of the same unit; two units are never added (A2).
pub fn add_quantities(a: &Quantity, b: &Quantity) -> Result<Quantity, LedgerError> {
    if a.unit != b.unit {
        return Err(LedgerError::UnitMismatch);
    }
    let amount = a
        .amount
        .checked_add(b.amount)
        .ok_or(LedgerError::Overflow)?;
    Ok(Quantity {
        unit: a.unit.clone(),
        amount,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
struct Account {
    #[serde(with = "crate::entity::pairs")]
    balances: BTreeMap<EntityId, u64>,
    created: u64,
    destroyed: u64,
}

/// The state: serialized in canonical JSON (string keys, integers). The
/// registry is data and is not part of the state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Ledger {
    #[serde(skip)]
    registry: LedgerRegistry,
    accounts: BTreeMap<String, Account>,
}

impl Ledger {
    pub fn new(registry: LedgerRegistry) -> Self {
        let accounts = registry
            .units
            .keys()
            .map(|u| (u.clone(), Account::default()))
            .collect();
        Ledger { registry, accounts }
    }

    fn check_amount(&self, unit: &str, amount: u64) -> Result<(), LedgerError> {
        let granularity = self
            .registry
            .units
            .get(unit)
            .ok_or(LedgerError::UnknownUnit)?;
        if amount == 0 {
            return Err(LedgerError::ZeroAmount);
        }
        if !amount.is_multiple_of(*granularity) {
            return Err(LedgerError::NotAMultiple);
        }
        Ok(())
    }

    pub fn balance(&self, unit: &str, holder: EntityId) -> u64 {
        self.accounts
            .get(unit)
            .and_then(|a| a.balances.get(&holder))
            .copied()
            .unwrap_or(0)
    }

    /// Creates `amount` for `holder` under a named reason. All checks come
    /// before any change: a refusal leaves the state untouched.
    pub fn create(
        &mut self,
        unit: &str,
        holder: EntityId,
        amount: u64,
        reason: &str,
    ) -> Result<(), LedgerError> {
        self.check_amount(unit, amount)?;
        if !self.registry.has_reason(reason) {
            return Err(LedgerError::UnknownReason);
        }
        let account = self
            .accounts
            .get_mut(unit)
            .ok_or(LedgerError::UnknownUnit)?;
        let created = account
            .created
            .checked_add(amount)
            .ok_or(LedgerError::Overflow)?;
        let balance = account
            .balances
            .get(&holder)
            .copied()
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(LedgerError::Overflow)?;
        account.created = created;
        account.balances.insert(holder, balance);
        Ok(())
    }

    /// Destroys `amount` held by `holder` under a named reason.
    pub fn destroy(
        &mut self,
        unit: &str,
        holder: EntityId,
        amount: u64,
        reason: &str,
    ) -> Result<(), LedgerError> {
        self.check_amount(unit, amount)?;
        if !self.registry.has_reason(reason) {
            return Err(LedgerError::UnknownReason);
        }
        let account = self
            .accounts
            .get_mut(unit)
            .ok_or(LedgerError::UnknownUnit)?;
        let destroyed = account
            .destroyed
            .checked_add(amount)
            .ok_or(LedgerError::Overflow)?;
        let balance = account
            .balances
            .get(&holder)
            .copied()
            .unwrap_or(0)
            .checked_sub(amount)
            .ok_or(LedgerError::Insufficient)?;
        account.destroyed = destroyed;
        set_balance(&mut account.balances, holder, balance);
        Ok(())
    }

    /// Moves `amount` from one holder to another; creates and destroys nothing.
    /// A transfer to oneself changes nothing but is still refused if the
    /// holder cannot cover it.
    pub fn transfer(
        &mut self,
        unit: &str,
        from: EntityId,
        to: EntityId,
        amount: u64,
    ) -> Result<(), LedgerError> {
        self.check_amount(unit, amount)?;
        let account = self
            .accounts
            .get_mut(unit)
            .ok_or(LedgerError::UnknownUnit)?;
        let from_after = account
            .balances
            .get(&from)
            .copied()
            .unwrap_or(0)
            .checked_sub(amount)
            .ok_or(LedgerError::Insufficient)?;
        if from == to {
            return Ok(());
        }
        let to_after = account
            .balances
            .get(&to)
            .copied()
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(LedgerError::Overflow)?;
        set_balance(&mut account.balances, from, from_after);
        account.balances.insert(to, to_after);
        Ok(())
    }

    /// Conservation balance of one unit: sum of balances must equal
    /// creations minus destructions (CO-I2).
    pub fn check(&self, unit: &str) -> Result<(), LedgerError> {
        let account = self.accounts.get(unit).ok_or(LedgerError::UnknownUnit)?;
        let sum: u128 = account.balances.values().map(|&b| u128::from(b)).sum();
        let net = u128::from(account.created) - u128::from(account.destroyed.min(account.created));
        if sum == net && account.destroyed <= account.created {
            Ok(())
        } else {
            Err(LedgerError::Imbalance(String::from(unit)))
        }
    }

    /// Conservation balance of every unit.
    pub fn check_all(&self) -> Result<(), LedgerError> {
        for unit in self.accounts.keys() {
            self.check(unit)?;
        }
        Ok(())
    }

    /// Sum of the balances of a unit.
    pub fn total(&self, unit: &str) -> Result<u128, LedgerError> {
        let account = self.accounts.get(unit).ok_or(LedgerError::UnknownUnit)?;
        Ok(account.balances.values().map(|&b| u128::from(b)).sum())
    }
}

/// A holder at zero is removed, so equal states have equal serializations.
fn set_balance(balances: &mut BTreeMap<EntityId, u64>, holder: EntityId, value: u64) {
    if value == 0 {
        balances.remove(&holder);
    } else {
        balances.insert(holder, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::philox4x64_10;
    use crate::snapshot::state_hash;
    use alloc::format;
    use alloc::vec::Vec;

    fn registry() -> LedgerRegistry {
        LedgerRegistry::new()
            .with_unit("credit", 1)
            .unwrap()
            .with_unit("ore", 1)
            .unwrap()
            .with_unit("robot", 1000)
            .unwrap()
            .with_reason("test-mint")
            .with_reason("test-burn")
    }

    fn sample(seed: u64, i: u64) -> u64 {
        philox4x64_10([i, 0, 0, 0], [seed, 11])[0]
    }

    /// Random operations; refusals are expected and must leave no trace.
    fn run(seed: u64, n: u64) -> Ledger {
        let mut ledger = Ledger::new(registry());
        let holders = [EntityId(1), EntityId(2), EntityId(3), EntityId(4)];
        for i in 0..n {
            let r = |k: u64| sample(seed, i * 8 + k);
            let unit = ["credit", "ore"][(r(0) % 2) as usize];
            let from = holders[(r(1) % 4) as usize];
            let to = holders[(r(2) % 4) as usize];
            let amount = 1 + r(3) % 500;
            let before = ledger.clone();
            let result = match r(4) % 5 {
                0 | 1 => ledger.create(unit, from, amount, "test-mint"),
                2 => ledger.destroy(unit, from, amount, "test-burn"),
                _ => ledger.transfer(unit, from, to, amount),
            };
            if result.is_err() {
                assert_eq!(ledger, before, "a refusal must leave the state unchanged");
            }
            ledger.check_all().unwrap();
        }
        ledger
    }

    #[test]
    fn co_t01_the_books_balance_after_every_operation() {
        for seed in 0..20 {
            let ledger = run(seed, 2_000);
            assert!(ledger.total("credit").unwrap() > 0 || ledger.total("ore").unwrap() > 0);
        }
    }

    #[test]
    fn same_seed_same_state_and_fingerprint() {
        let a = run(5, 500);
        let b = run(5, 500);
        assert_eq!(a, b);
        assert_eq!(state_hash(&a).unwrap(), state_hash(&b).unwrap());
        assert_ne!(state_hash(&a).unwrap(), state_hash(&run(6, 500)).unwrap());
    }

    #[test]
    fn co_t07_a_transfer_above_the_balance_is_refused_and_nothing_changes() {
        let mut l = Ledger::new(registry());
        l.create("credit", EntityId(1), 10, "test-mint").unwrap();
        let before = l.clone();
        assert_eq!(
            l.transfer("credit", EntityId(1), EntityId(2), 11),
            Err(LedgerError::Insufficient)
        );
        assert_eq!(
            l.transfer("credit", EntityId(2), EntityId(1), 1),
            Err(LedgerError::Insufficient)
        );
        assert_eq!(
            l.destroy("credit", EntityId(1), 11, "test-burn"),
            Err(LedgerError::Insufficient)
        );
        assert_eq!(l, before);
    }

    #[test]
    fn a_transfer_to_oneself_changes_nothing_but_needs_the_funds() {
        let mut l = Ledger::new(registry());
        l.create("credit", EntityId(1), 10, "test-mint").unwrap();
        let before = l.clone();
        l.transfer("credit", EntityId(1), EntityId(1), 10).unwrap();
        assert_eq!(l, before);
        assert_eq!(
            l.transfer("credit", EntityId(1), EntityId(1), 11),
            Err(LedgerError::Insufficient)
        );
    }

    #[test]
    fn a_holder_at_zero_leaves_no_trace_in_the_state() {
        let mut l = Ledger::new(registry());
        let empty = state_hash(&l).unwrap();
        l.create("credit", EntityId(1), 5, "test-mint").unwrap();
        l.transfer("credit", EntityId(1), EntityId(2), 5).unwrap();
        l.destroy("credit", EntityId(2), 5, "test-burn").unwrap();
        let mut fresh = Ledger::new(registry());
        fresh
            .create("credit", EntityId(26), 5, "test-mint")
            .unwrap();
        fresh
            .destroy("credit", EntityId(26), 5, "test-burn")
            .unwrap();
        assert_eq!(l, fresh);
        assert_ne!(state_hash(&l).unwrap(), empty); // cumulative totals differ
    }

    #[test]
    fn co_t10_two_units_are_never_added() {
        let c = Quantity {
            unit: String::from("credit"),
            amount: 5,
        };
        let o = Quantity {
            unit: String::from("ore"),
            amount: 5,
        };
        assert_eq!(add_quantities(&c, &o), Err(LedgerError::UnitMismatch));
        assert_eq!(add_quantities(&c, &c).unwrap().amount, 10);
    }

    #[test]
    fn overflow_is_refused_not_wrapped() {
        let mut l = Ledger::new(registry());
        l.create("credit", EntityId(1), u64::MAX, "test-mint")
            .unwrap();
        let before = l.clone();
        assert_eq!(
            l.create("credit", EntityId(2), 1, "test-mint"),
            Err(LedgerError::Overflow)
        );
        assert_eq!(l, before);
        l.check_all().unwrap();
        let big = Quantity {
            unit: String::from("credit"),
            amount: u64::MAX,
        };
        assert_eq!(add_quantities(&big, &big), Err(LedgerError::Overflow));
    }

    #[test]
    fn co_t17_an_amount_outside_the_indivisible_unit_is_refused() {
        let mut l = Ledger::new(registry());
        assert_eq!(
            l.create("robot", EntityId(1), 1500, "test-mint"),
            Err(LedgerError::NotAMultiple)
        );
        l.create("robot", EntityId(1), 2000, "test-mint").unwrap();
        assert_eq!(
            l.transfer("robot", EntityId(1), EntityId(2), 500),
            Err(LedgerError::NotAMultiple)
        );
        assert_eq!(l.transfer("robot", EntityId(1), EntityId(2), 1000), Ok(()));
        assert_eq!(
            l.create("credit", EntityId(1), 0, "test-mint"),
            Err(LedgerError::ZeroAmount)
        );
        assert_eq!(
            LedgerRegistry::new().with_unit("x", 0).unwrap_err(),
            LedgerError::ZeroGranularity
        );
    }

    #[test]
    fn co_t18_an_unknown_reason_or_unit_is_refused() {
        let mut l = Ledger::new(registry());
        let before = l.clone();
        assert_eq!(
            l.create("credit", EntityId(1), 1, "made-up"),
            Err(LedgerError::UnknownReason)
        );
        assert_eq!(
            l.destroy("credit", EntityId(1), 1, "made-up"),
            Err(LedgerError::UnknownReason)
        );
        assert_eq!(
            l.create("gold", EntityId(1), 1, "test-mint"),
            Err(LedgerError::UnknownUnit)
        );
        assert_eq!(
            l.transfer("gold", EntityId(1), EntityId(2), 1),
            Err(LedgerError::UnknownUnit)
        );
        assert_eq!(l, before);
    }

    #[test]
    fn zero_sum_transfers_leave_every_total_unchanged() {
        let base = run(3, 300);
        let mut moved = base.clone();
        let holders = [EntityId(1), EntityId(2), EntityId(3), EntityId(4)];
        for i in 0..400u64 {
            let from = holders[(sample(9, i * 3) % 4) as usize];
            let to = holders[(sample(9, i * 3 + 1) % 4) as usize];
            let amount = 1 + sample(9, i * 3 + 2) % 50;
            let _ = moved.transfer("credit", from, to, amount);
        }
        for unit in ["credit", "ore", "robot"] {
            assert_eq!(base.total(unit).unwrap(), moved.total(unit).unwrap());
        }
        moved.check_all().unwrap();
    }

    #[test]
    fn the_state_has_a_canonical_form_without_float_and_with_string_keys() {
        let l = run(1, 100);
        let bytes = crate::canonical::to_canonical_bytes(&l).unwrap();
        let text = core::str::from_utf8(&bytes).unwrap();
        assert!(text.starts_with("{\"accounts\":"));
        let units: Vec<&str> = ["credit", "ore", "robot"].to_vec();
        for u in units {
            assert!(text.contains(&format!("\"{u}\":")));
        }
    }
}
