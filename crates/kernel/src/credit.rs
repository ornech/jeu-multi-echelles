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
const VERSION: u32 = 1;

/// The unit of the accounts and the reason that opens them: a convention between the data and
/// the code, the only data identifiers the component names (CA-I7).
const UNIT: &str = "credit";
const OPENING_REASON: &str = "credit.initial";

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// Largest number of display decimals a unit may declare.
const MAX_DECIMALS: i64 = 18;

/// Why a definition, a query or a credit fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreditError {
    UnitExists,
    BadUnit,
    UnitUndefined,
    UnknownStation,
    UnknownOwner,
    AccountExists,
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
            Self::UnitUndefined => "credit_unit_undefined",
            Self::UnknownStation => "credit_unknown_station",
            Self::UnknownOwner => "credit_unknown_owner",
            Self::AccountExists => "credit_account_exists",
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

/// The units, accounts, balances and debts of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Credit {
    units: BTreeMap<String, Unit>,
    accounts: BTreeSet<EntityId>,
    /// `None` until the unit of the accounts is defined.
    ledger: Option<Ledger>,
    /// The debts of each debtor, in the order of their bills.
    #[serde(
        serialize_with = "as_pairs",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    debts: BTreeMap<EntityId, Vec<Debt>>,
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
    pub fn fact_types() -> [TypeRef; 4] {
        [
            ACCOUNT_OPENED,
            CONTAINER_PURCHASED,
            OWNER_ACCOUNT_OPENED,
            BILL_ISSUED,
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

    pub(crate) fn is_opening(fact: &TypeRef) -> bool {
        [ACCOUNT_OPENED, OWNER_ACCOUNT_OPENED].contains(&fact.name.as_str())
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

    /// Whether the opening of an account not yet recorded is accepted: that of a station, or
    /// that of an owner.
    pub(crate) fn check_opening(
        &self,
        fact: &DeclaredFact,
        entities: &Entities,
        population: &Population,
        catalog: &Catalog,
    ) -> Result<(), CreditError> {
        if !self.units.contains_key(UNIT) {
            return Err(CreditError::UnitUndefined);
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
        if catalog.ledger_direction(OPENING_REASON) != Some(LedgerDirection::Creation) {
            return Err(CreditError::UnknownReason);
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
        if !self.units.contains_key(UNIT) {
            return Err(CreditError::UnitUndefined);
        }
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
                if unit == UNIT {
                    let registry = LedgerRegistry::new().with_reason(OPENING_REASON);
                    // A granularity of 1 is never refused.
                    self.ledger = registry.with_unit(UNIT, 1).ok().map(Ledger::new);
                }
            }
            FactPayload::Declared(declared) if declared.fact.version == VERSION => {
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
            && let Some(ledger) = self.ledger.as_mut()
        {
            ledger
                .transfer(UNIT, bill.debtor, bill.creditor, bill.paid.unsigned_abs())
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
        let Some(ledger) = self.ledger.as_mut() else {
            return;
        };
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
                    .create(UNIT, holder, balance, OPENING_REASON)
                    .expect("only accepted facts are recorded");
            }
        } else if fact.fact.name == CONTAINER_PURCHASED {
            let (Some(buyer), Some(seller), Ok(amount)) = (id("buyer"), id("seller"), amount(fact))
            else {
                return;
            };
            if amount > 0 {
                ledger
                    .transfer(UNIT, buyer, seller, amount.unsigned_abs())
                    .expect("only accepted facts are recorded");
            }
        }
    }

    fn held(&self, station: EntityId) -> i64 {
        let held = self
            .ledger
            .as_ref()
            .map_or(0, |ledger| ledger.balance(UNIT, station));
        // No balance exceeds the sum of the openings, which fits.
        i64::try_from(held).unwrap_or(i64::MAX)
    }

    fn total(&self) -> u128 {
        self.ledger
            .as_ref()
            .and_then(|ledger| ledger.total(UNIT).ok())
            .unwrap_or(0)
    }

    /// The balance of a holder, in thousandths of a credit; `None` without an account.
    pub fn balance(&self, holder: EntityId) -> Option<i64> {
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
        let balance = self.balance(buyer).ok_or(CreditError::UnknownAccount)?;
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
