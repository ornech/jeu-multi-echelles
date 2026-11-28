//! Credit accounts of the stations and purchases of container loads
//! (specs/noyau/credits-et-achats.md). Balances are held by the conservation ledger; opening an
//! account creates credits, a purchase only moves them. No amount, station nor good is named
//! here.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;

use serde::Serialize;

use crate::catalog::Catalog;
use crate::creation::{Entities, EntityKind};
use crate::fact::{EntityId, Fact, FactPayload};
use crate::ledger::{Ledger, LedgerDirection, LedgerRegistry};
use crate::market::Market;
use crate::rule::{DeclaredFact, TypeRef};
use crate::snapshot::{ApplyError, RegionState};

pub(crate) const ACCOUNT_OPENED: &str = "credit.account.opened";
pub(crate) const CONTAINER_PURCHASED: &str = "cargo.container.purchased";
const VERSION: u32 = 1;

/// The unit of the accounts and the reason that opens them: a convention between the data and
/// the code, the only data identifiers the component names (CA-I7).
const UNIT: &str = "credit";
const OPENING_REASON: &str = "credit.initial";

/// Largest number of display decimals a unit may declare.
const MAX_DECIMALS: i64 = 18;

/// Why a definition, a query or a credit fact was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreditError {
    UnitExists,
    BadUnit,
    UnitUndefined,
    UnknownStation,
    AccountExists,
    BadAmount,
    UnknownReason,
    UnknownAccount,
    SameStation,
    UnknownLine,
    PriceMismatch,
    Unaffordable,
    Overflow,
    /// The type definition of the fact lacks a field the component needs.
    MissingField,
}

impl CreditError {
    /// Refusal code of section 3.6.
    pub fn code(self) -> &'static str {
        match self {
            Self::UnitExists => "ledger_unit_exists",
            Self::BadUnit => "ledger_bad_unit",
            Self::UnitUndefined => "credit_unit_undefined",
            Self::UnknownStation => "credit_unknown_station",
            Self::AccountExists => "credit_account_exists",
            Self::BadAmount => "credit_bad_amount",
            Self::UnknownReason => "unknown_reason",
            Self::UnknownAccount => "credit_unknown_account",
            Self::SameStation => "purchase_same_station",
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

/// The units, accounts and balances of a region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Credit {
    units: BTreeMap<String, Unit>,
    accounts: BTreeSet<EntityId>,
    /// `None` until the unit of the accounts is defined.
    ledger: Option<Ledger>,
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
    pub fn fact_types() -> [TypeRef; 2] {
        [ACCOUNT_OPENED, CONTAINER_PURCHASED].map(|name| TypeRef {
            name: name.into(),
            version: VERSION,
        })
    }

    /// The opening of the account of a station, to submit as a source fact.
    pub fn opening(station: i64, initial_balance: i64) -> FactPayload {
        let fields = [("station", station), ("initial_balance", initial_balance)];
        FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: ACCOUNT_OPENED.into(),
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
        fact.name == ACCOUNT_OPENED && fact.version == VERSION
    }

    pub(crate) fn is_purchase(fact: &TypeRef) -> bool {
        fact.name == CONTAINER_PURCHASED && fact.version == VERSION
    }

    /// A world that defines no unit holds nothing to hash: its snapshot does not change
    /// (CA-I6).
    pub(crate) fn is_unused(&self) -> bool {
        self.units.is_empty()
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

    /// Whether the opening of an account not yet recorded is accepted.
    pub(crate) fn check_opening(
        &self,
        fact: &DeclaredFact,
        entities: &Entities,
        catalog: &Catalog,
    ) -> Result<(), CreditError> {
        if !self.units.contains_key(UNIT) {
            return Err(CreditError::UnitUndefined);
        }
        let station = entity(field(fact, "station")?)
            .filter(|id| entities.known().get(id) == Some(&EntityKind::Place))
            .ok_or(CreditError::UnknownStation)?;
        if self.accounts.contains(&station) {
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
    pub(crate) fn follow(&mut self, payload: &FactPayload) {
        match payload {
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
                self.follow_credit(declared);
            }
            _ => {}
        }
    }

    /// Takes into account a recorded credit fact, which was accepted: it names what it needs,
    /// and the ledger cannot refuse it. An amount of zero moves nothing.
    fn follow_credit(&mut self, fact: &DeclaredFact) {
        let id = |name| field(fact, name).ok().and_then(entity);
        let Some(ledger) = self.ledger.as_mut() else {
            return;
        };
        if fact.fact.name == ACCOUNT_OPENED {
            let (Some(station), Ok(balance)) = (id("station"), field(fact, "initial_balance"))
            else {
                return;
            };
            self.accounts.insert(station);
            let balance = balance.unsigned_abs();
            if balance > 0 {
                ledger
                    .create(UNIT, station, balance, OPENING_REASON)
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

    /// The balance of a station, in thousandths of a credit; `None` without an account.
    pub fn balance(&self, station: EntityId) -> Option<i64> {
        self.accounts.contains(&station).then(|| self.held(station))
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
        self.follow(fact.payload());
        Ok(())
    }
}
