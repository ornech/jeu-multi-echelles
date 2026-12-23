//! Credit accounts and purchases of container loads (specs/noyau/credits-et-achats.md), then
//! the accounts of the owners, the bills and the debts
//! (specs/noyau/comptes-des-proprietaires.md). Balances are held by the conservation ledger;
//! opening an account creates credits, a purchase or a bill only moves them. No amount, holder
//! nor good is named here.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::Serialize;

use crate::catalog::Catalog;
use crate::creation::{Entities, EntityKind};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::ledger::{Ledger, LedgerDirection, LedgerRegistry};
use crate::market::{Market, as_pairs};
use crate::population::Population;
use crate::rule::{DeclaredFact, TypeRef};
use crate::snapshot::{ApplyError, RegionState};
use crate::time::TickDuration;

pub(crate) const ACCOUNT_OPENED: &str = "credit.account.opened";
pub(crate) const CONTAINER_PURCHASED: &str = "cargo.container.purchased";
const OWNER_ACCOUNT_OPENED: &str = "credit.owner_account.opened";
pub(crate) const BILL_ISSUED: &str = "credit.bill.issued";
const REFILL_DECLARED: &str = "credit.refill.declared";
const ACCOUNT_REFILLED: &str = "credit.account.refilled";
const VERSION: u32 = 1;

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// Largest number of display decimals a unit may declare.
const MAX_DECIMALS: i64 = 18;

/// Why a definition, a query or a credit fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreditError {
    UnitExists,
    BadUnit,
    /// The catalogue already defines the convention of the credit.
    ConventionExists,
    UnitUndefined,
    UnknownStation,
    UnknownOwner,
    AccountExists,
    /// The station already declares a refill level.
    RefillExists,
    BadAmount,
    UnknownReason,
    UnknownAccount,
    SameStation,
    SameHolder,
    UnknownLine,
    PriceMismatch,
    Unaffordable,
    Overflow,
    /// The type definition of the fact lacks a field the component needs.
    MissingField,
}

impl CreditError {
    /// Refusal code of section 3.6, and of the refusals of the owners' accounts.
    pub fn code(self) -> &'static str {
        match self {
            Self::UnitExists => "ledger_unit_exists",
            Self::BadUnit => "ledger_bad_unit",
            Self::ConventionExists => "credit_convention_exists",
            Self::UnitUndefined => "credit_unit_undefined",
            Self::UnknownStation => "credit_unknown_station",
            Self::UnknownOwner => "credit_unknown_owner",
            Self::AccountExists => "credit_account_exists",
            Self::RefillExists => "credit_refill_exists",
            Self::BadAmount => "credit_bad_amount",
            Self::UnknownReason => "unknown_reason",
            Self::UnknownAccount => "credit_unknown_account",
            Self::SameStation => "purchase_same_station",
            Self::SameHolder => "credit_same_holder",
            Self::UnknownLine => "market_unknown_line",
            Self::PriceMismatch => "purchase_price_mismatch",
            Self::Unaffordable => "purchase_unaffordable",
            Self::Overflow => "depassement",
            Self::MissingField => "champs_non_conformes",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Unit {
    designation: String,
    /// Display scale: how many decimals of the unit its indivisible amount stands for.
    decimals: i64,
}

/// What a debtor still owes of a bill (section 3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Debt {
    pub creditor: EntityId,
    /// In thousandths of a credit.
    pub amount: i64,
    /// World time of the bill.
    pub since_ms: i64,
}

/// The unit of the accounts and the reason that opens them, as the catalogue names them
/// (`credit.convention.defined`): the component names none (CA-I7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct CreditConvention {
    unit: String,
    opening_reason: String,
}

/// The units, accounts, balances and debts of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Credit {
    units: BTreeMap<String, Unit>,
    accounts: BTreeSet<EntityId>,
    /// `None` until the convention of the credit is defined.
    #[serde(skip_serializing_if = "Option::is_none")]
    convention: Option<CreditConvention>,
    /// `None` until the convention, hence the unit of the accounts, is defined.
    ledger: Option<Ledger>,
    /// The debts of each debtor, in the order of their bills.
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    debts: BTreeMap<EntityId, Vec<Debt>>,
    /// The deposits each holder has blocked on accepted parts: held, not spendable
    /// (`specs/noyau/contractualisation.md`, section 3.2).
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    blocked: BTreeMap<EntityId, i64>,
    /// The balance each station is brought back to at its market period, in thousandths of a
    /// credit.
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    refill_levels: BTreeMap<EntityId, i64>,
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, CreditError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(CreditError::MissingField)
}

/// The entity an integer field names; none for a negative number.
fn entity(value: i64) -> Option<EntityId> {
    u64::try_from(value).ok().map(EntityId)
}

impl Credit {
    /// The fact types of the component, which a world with accounts must define.
    pub fn fact_types() -> [TypeRef; 6] {
        [
            ACCOUNT_OPENED,
            CONTAINER_PURCHASED,
            OWNER_ACCOUNT_OPENED,
            BILL_ISSUED,
            REFILL_DECLARED,
            ACCOUNT_REFILLED,
        ]
        .map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    /// The opening of the account of a station, to submit as a source fact.
    pub fn opening(station: i64, initial_balance: i64) -> FactPayload {
        let fields = [("station", station), ("initial_balance", initial_balance)];
        Self::declared(ACCOUNT_OPENED, fields)
    }

    /// The opening of the account of a character or an organisation, to submit as a source
    /// fact.
    pub fn owner_opening(owner: i64, initial_balance: i64) -> FactPayload {
        let fields = [("owner", owner), ("initial_balance", initial_balance)];
        Self::declared(OWNER_ACCOUNT_OPENED, fields)
    }

    /// The level the account of a station is brought back to at each of its market periods,
    /// to submit as a source fact.
    pub fn refill(station: i64, level: i64) -> FactPayload {
        Self::declared(REFILL_DECLARED, [("station", station), ("level", level)])
    }

    fn declared(name: &str, fields: [(&str, i64); 2]) -> FactPayload {
        FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: name.into(),
                version: VERSION,
            },
            fields: fields
                .into_iter()
                .map(|(name, value)| (String::from(name), value))
                .collect(),
        })
    }

    pub(crate) fn is_credit_type(fact: &TypeRef) -> bool {
        Self::fact_types().iter().any(|t| t.name == fact.name)
    }

    /// Whether a fact declares the starting state of an account: its opening or its refill
    /// level.
    pub(crate) fn is_declaration(fact: &TypeRef) -> bool {
        [ACCOUNT_OPENED, OWNER_ACCOUNT_OPENED, REFILL_DECLARED].contains(&fact.name.as_str())
            && fact.version == VERSION
    }

    pub(crate) fn is_purchase(fact: &TypeRef) -> bool {
        fact.name == CONTAINER_PURCHASED && fact.version == VERSION
    }

    pub(crate) fn is_bill(fact: &TypeRef) -> bool {
        fact.name == BILL_ISSUED && fact.version == VERSION
    }

    /// A world that defines no unit holds nothing to hash: its snapshot does not change
    /// (CA-I6).
    pub(crate) fn is_unused(&self) -> bool {
        self.units.is_empty()
    }

    /// Whether the catalogue defines `unit`.
    pub(crate) fn has_unit(&self, unit: &str) -> bool {
        self.units.contains_key(unit)
    }

    /// Whether a unit definition not yet recorded is accepted.
    pub(crate) fn check_definition(&self, payload: &FactPayload) -> Result<(), CreditError> {
        let FactPayload::LedgerUnitDefined { unit, decimals, .. } = payload else {
            return Ok(());
        };
        if self.units.contains_key(unit) {
            return Err(CreditError::UnitExists);
        }
        if !(0..=MAX_DECIMALS).contains(decimals) {
            return Err(CreditError::BadUnit);
        }
        Ok(())
    }

    /// Whether a credit convention not yet recorded is accepted: its unit and its creation
    /// reason are defined.
    pub(crate) fn check_convention(
        &self,
        payload: &FactPayload,
        catalog: &Catalog,
    ) -> Result<(), CreditError> {
        let FactPayload::CreditConventionDefined {
            unit,
            opening_reason,
            ..
        } = payload
        else {
            return Ok(());
        };
        if self.convention.is_some() {
            return Err(CreditError::ConventionExists);
        }
        if !self.units.contains_key(unit) {
            return Err(CreditError::UnitUndefined);
        }
        if catalog.ledger_direction(opening_reason) != Some(LedgerDirection::Creation) {
            return Err(CreditError::UnknownReason);
        }
        Ok(())
    }

    /// The unit of the accounts, once the convention is defined.
    fn unit(&self) -> Result<&str, CreditError> {
        self.convention
            .as_ref()
            .map(|c| c.unit.as_str())
            .ok_or(CreditError::UnitUndefined)
    }

    /// Catalogue key of the designation of the unit the accounts use, and its display scale
    /// (how many decimals its indivisible amount stands for). `None` before the convention.
    pub fn account_unit(&self) -> Option<(&str, i64)> {
        let convention = self.convention.as_ref()?;
        let unit = self.units.get(&convention.unit)?;
        Some((unit.designation.as_str(), unit.decimals))
    }

    /// Whether the refill level of a station is accepted: it has an account and no level yet.
    fn check_refill(&self, fact: &DeclaredFact) -> Result<(), CreditError> {
        let station = entity(field(fact, "station")?)
            .filter(|id| self.accounts.contains(id))
            .ok_or(CreditError::UnknownAccount)?;
        if self.refill_levels.contains_key(&station) {
            return Err(CreditError::RefillExists);
        }
        if field(fact, "level")? < 0 {
            return Err(CreditError::BadAmount);
        }
        Ok(())
    }

    /// What brings the account of a station back to its declared level; `None` when it holds
    /// it already, or declares none.
    pub(crate) fn refill_due(&self, station: EntityId) -> Option<DeclaredFact> {
        let missing = self.refill_levels.get(&station)? - self.raw(station);
        // The sum of all balances stays an integer a balance can hold.
        let room = i64::MAX
            .unsigned_abs()
            .saturating_sub(u64::try_from(self.total()).unwrap_or(u64::MAX));
        let amount = missing.min(i64::try_from(room).unwrap_or(i64::MAX));
        if amount < 1 {
            return None;
        }
        let station = i64::try_from(station.0).ok()?;
        match Self::declared(ACCOUNT_REFILLED, [("station", station), ("amount", amount)]) {
            FactPayload::Declared(fact) => Some(fact),
            _ => None,
        }
    }

    /// Whether the opening of an account not yet recorded is accepted: that of a station, or
    /// that of an owner; or the refill level of a station.
    pub(crate) fn check_declaration(
        &self,
        fact: &DeclaredFact,
        entities: &Entities,
        population: &Population,
    ) -> Result<(), CreditError> {
        self.unit()?;
        if fact.fact.name == REFILL_DECLARED {
            return self.check_refill(fact);
        }
        let kind = |id: &EntityId| entities.known().get(id).copied();
        let holder = if fact.fact.name == ACCOUNT_OPENED {
            entity(field(fact, "station")?)
                .filter(|id| kind(id) == Some(EntityKind::Place))
                .ok_or(CreditError::UnknownStation)?
        } else {
            entity(field(fact, "owner")?)
                .filter(|id| {
                    kind(id) == Some(EntityKind::Character) || population.declares_organization(*id)
                })
                .ok_or(CreditError::UnknownOwner)?
        };
        if self.accounts.contains(&holder) {
            return Err(CreditError::AccountExists);
        }
        let balance = field(fact, "initial_balance")?;
        if balance < 0 {
            return Err(CreditError::BadAmount);
        }
        // The sum of all balances stays an integer a balance can hold.
        let total = self.total().checked_add(u128::from(balance.unsigned_abs()));
        match total {
            Some(total) if total <= u128::from(i64::MAX.unsigned_abs()) => Ok(()),
            _ => Err(CreditError::Overflow),
        }
    }

    /// What a bill does: the debtor, the creditor, what is paid at once and what remains owed
    /// (specs/noyau/comptes-des-proprietaires.md, section 3.2).
    pub(crate) fn check_bill(&self, fact: &DeclaredFact) -> Result<Bill, CreditError> {
        self.unit()?;
        let (debtor, creditor) = (field(fact, "debtor")?, field(fact, "creditor")?);
        if debtor == creditor {
            return Err(CreditError::SameHolder);
        }
        let holder = |value| {
            entity(value)
                .filter(|id| self.accounts.contains(id))
                .ok_or(CreditError::UnknownAccount)
        };
        let (debtor, creditor) = (holder(debtor)?, holder(creditor)?);
        let amount = field(fact, "amount")?;
        if amount < 1 {
            return Err(CreditError::BadAmount);
        }
        let paid = amount.min(self.held(debtor));
        // The sum of all debts stays an integer a debt can hold.
        self.debts
            .values()
            .flatten()
            .try_fold(amount - paid, |total, debt| total.checked_add(debt.amount))
            .ok_or(CreditError::Overflow)?;
        Ok(Bill {
            debtor,
            creditor,
            paid,
            owed: amount - paid,
        })
    }

    /// The parties of a purchase: two different stations, each with an account. Checked before
    /// the loading.
    pub(crate) fn check_parties(&self, fact: &DeclaredFact) -> Result<(), CreditError> {
        let (seller, buyer) = (field(fact, "seller")?, field(fact, "buyer")?);
        if seller == buyer {
            return Err(CreditError::SameStation);
        }
        for station in [buyer, seller] {
            if !entity(station).is_some_and(|id| self.accounts.contains(&id)) {
                return Err(CreditError::UnknownAccount);
            }
        }
        Ok(())
    }

    /// The payment of a purchase whose parties and loading are accepted: the buyer has a line
    /// for the good, the price is the one the seller displays, and the balance covers it.
    pub(crate) fn check_payment(
        &self,
        fact: &DeclaredFact,
        market: &Market,
    ) -> Result<(), CreditError> {
        let good = field(fact, "good")?;
        if market.line(field(fact, "buyer")?, good).is_none() {
            return Err(CreditError::UnknownLine);
        }
        let line = market
            .line(field(fact, "seller")?, good)
            .ok_or(CreditError::UnknownLine)?;
        if field(fact, "unit_price")? != line.price {
            return Err(CreditError::PriceMismatch);
        }
        let amount = amount(fact)?;
        let buyer = entity(field(fact, "buyer")?).ok_or(CreditError::UnknownAccount)?;
        if amount > self.held(buyer) {
            return Err(CreditError::Unaffordable);
        }
        Ok(())
    }

    /// Takes into account a recorded fact.
    pub(crate) fn follow(&mut self, fact: &Fact) {
        match fact.payload() {
            FactPayload::LedgerUnitDefined {
                unit,
                designation,
                decimals,
                ..
            } => {
                let definition = Unit {
                    designation: designation.clone(),
                    decimals: *decimals,
                };
                self.units.insert(unit.clone(), definition);
            }
            FactPayload::CreditConventionDefined {
                unit,
                opening_reason,
                ..
            } => {
                let registry = LedgerRegistry::new().with_reason(opening_reason);
                // A granularity of 1 is never refused.
                self.ledger = registry.with_unit(unit, 1).ok().map(Ledger::new);
                self.convention = Some(CreditConvention {
                    unit: unit.clone(),
                    opening_reason: opening_reason.clone(),
                });
            }
            FactPayload::Declared(declared)
                if declared.fact.version == VERSION
                    || (declared.fact.name == crate::delivery::PART_ACCEPTED
                        && declared.fact.version == crate::delivery::PART_ACCEPTED_V2) =>
            {
                if declared.fact.name == BILL_ISSUED {
                    self.follow_bill(declared, fact.tick());
                } else {
                    self.follow_credit(declared);
                }
            }
            _ => {}
        }
    }

    /// Takes into account a recorded bill, which was accepted: the debtor pays what it holds
    /// and owes the rest.
    fn follow_bill(&mut self, fact: &DeclaredFact, tick: u64) {
        let Ok(bill) = self.check_bill(fact) else {
            return;
        };
        if bill.paid > 0
            && let (Some(ledger), Some(names)) = (self.ledger.as_mut(), self.convention.as_ref())
        {
            ledger
                .transfer(
                    &names.unit,
                    bill.debtor,
                    bill.creditor,
                    bill.paid.unsigned_abs(),
                )
                .expect("only accepted facts are recorded");
        }
        if bill.owed > 0 {
            // A tick whose time no integer holds is never reached.
            let since_ms = i64::try_from(tick)
                .unwrap_or(i64::MAX)
                .saturating_mul(TICK_MS);
            self.debts.entry(bill.debtor).or_default().push(Debt {
                creditor: bill.creditor,
                amount: bill.owed,
                since_ms,
            });
        }
    }

    /// Takes into account a recorded credit fact, which was accepted: it names what it needs,
    /// and the ledger cannot refuse it. An amount of zero moves nothing.
    fn follow_credit(&mut self, fact: &DeclaredFact) {
        let id = |name| field(fact, name).ok().and_then(entity);
        let (Some(ledger), Some(names)) = (self.ledger.as_mut(), self.convention.as_ref()) else {
            return;
        };
        let part = |name| field(fact, name).unwrap_or(0).max(0);
        match fact.fact.name.as_str() {
            crate::delivery::PART_ACCEPTED => {
                if let Some(holder) = id("beneficiary") {
                    *self.blocked.entry(holder).or_default() += part("deposit");
                }
                return;
            }
            crate::delivery::PART_SETTLED | crate::delivery::PART_DEFAULTED => {
                let (Some(holder), Some(destination)) = (id("beneficiary"), id("destination"))
                else {
                    return;
                };
                let deposit = part("deposit");
                if let Some(blocked) = self.blocked.get_mut(&holder) {
                    *blocked = blocked.saturating_sub(deposit).max(0);
                    if *blocked == 0 {
                        self.blocked.remove(&holder);
                    }
                }
                // A defaulted part loses its whole deposit; a settled one only its penalty.
                let lost = if fact.fact.name == crate::delivery::PART_DEFAULTED {
                    deposit
                } else {
                    part("penalty").min(deposit)
                };
                if lost > 0 {
                    let _ = ledger.transfer(&names.unit, holder, destination, lost.unsigned_abs());
                }
                return;
            }
            REFILL_DECLARED => {
                if let (Some(station), Ok(level)) = (id("station"), field(fact, "level")) {
                    self.refill_levels.insert(station, level);
                }
                return;
            }
            ACCOUNT_REFILLED => {
                let amount = part("amount").unsigned_abs();
                if let Some(station) = id("station")
                    && amount > 0
                {
                    ledger
                        .create(&names.unit, station, amount, &names.opening_reason)
                        .expect("only emitted within the room the balances leave");
                }
                return;
            }
            _ => {}
        }
        let opened = match fact.fact.name.as_str() {
            ACCOUNT_OPENED => Some("station"),
            OWNER_ACCOUNT_OPENED => Some("owner"),
            _ => None,
        };
        if let Some(named) = opened {
            let (Some(holder), Ok(balance)) = (id(named), field(fact, "initial_balance")) else {
                return;
            };
            self.accounts.insert(holder);
            let balance = balance.unsigned_abs();
            if balance > 0 {
                ledger
                    .create(&names.unit, holder, balance, &names.opening_reason)
                    .expect("only accepted facts are recorded");
            }
        } else if fact.fact.name == CONTAINER_PURCHASED {
            let (Some(buyer), Some(seller), Ok(amount)) = (id("buyer"), id("seller"), amount(fact))
            else {
                return;
            };
            if amount > 0 {
                ledger
                    .transfer(&names.unit, buyer, seller, amount.unsigned_abs())
                    .expect("only accepted facts are recorded");
            }
        }
    }

    /// What a holder can spend: its balance less its blocked deposits.
    fn held(&self, station: EntityId) -> i64 {
        let blocked = self.blocked.get(&station).copied().unwrap_or(0);
        self.raw(station).saturating_sub(blocked)
    }

    fn raw(&self, station: EntityId) -> i64 {
        let held = match (self.ledger.as_ref(), self.unit()) {
            (Some(ledger), Ok(unit)) => ledger.balance(unit, station),
            _ => 0,
        };
        // No balance exceeds the sum of the openings, which fits.
        i64::try_from(held).unwrap_or(i64::MAX)
    }

    fn total(&self) -> u128 {
        match (self.ledger.as_ref(), self.unit()) {
            (Some(ledger), Ok(unit)) => ledger.total(unit).unwrap_or(0),
            _ => 0,
        }
    }

    /// The balance of a holder, in thousandths of a credit; `None` without an account.
    pub fn balance(&self, holder: EntityId) -> Option<i64> {
        self.accounts.contains(&holder).then(|| self.raw(holder))
    }

    /// The available balance of a holder: its balance less its blocked deposits, in
    /// thousandths of a credit; `None` without an account.
    pub fn available(&self, holder: EntityId) -> Option<i64> {
        self.accounts.contains(&holder).then(|| self.held(holder))
    }

    /// What a holder owes, in the order of the bills.
    pub fn debts(&self, debtor: EntityId) -> &[Debt] {
        self.debts.get(&debtor).map_or(&[], Vec::as_slice)
    }

    /// How much of a good the buyer can pay at the price the seller displays; without limit
    /// when that price is zero.
    pub(crate) fn affordable_quantity(
        &self,
        buyer: EntityId,
        seller: EntityId,
        good: i64,
        market: &Market,
    ) -> Result<i64, CreditError> {
        let balance = self.available(buyer).ok_or(CreditError::UnknownAccount)?;
        let line = i64::try_from(seller.0)
            .ok()
            .and_then(|seller| market.line(seller, good))
            .ok_or(CreditError::UnknownLine)?;
        Ok(balance.checked_div(line.price).unwrap_or(i64::MAX))
    }
}

/// An accepted bill: who pays whom, and what remains owed.
pub(crate) struct Bill {
    debtor: EntityId,
    creditor: EntityId,
    paid: i64,
    owed: i64,
}

/// What a purchase costs: quantity times unit price, exact.
fn amount(fact: &DeclaredFact) -> Result<i64, CreditError> {
    field(fact, "quantity")?
        .checked_mul(field(fact, "unit_price")?)
        .ok_or(CreditError::Overflow)
}

/// The accounts replayed from a FactLog, as an observation tool does
/// (specs/noyau/prehistoire-histoire-et-carte.md, PH-I3).
impl RegionState for Credit {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.follow(fact);
        Ok(())
    }
}
