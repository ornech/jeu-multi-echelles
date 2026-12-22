//! Station market: one line per station and good, with an integer stock and a displayed price
//! that advance at each deadline (specs/noyau/marche-de-station.md). It holds no world value and
//! no demand or price formula: demand and price come from rules.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use serde::{Serialize, Serializer};

use crate::cargo::{CONTAINER_LOADED, CONTAINER_PACKED, CONTAINER_UNLOADED};
use crate::credit::CONTAINER_PURCHASED;
use crate::delivery::CONTRACT_COMPLETED;
use crate::fact::{Fact, FactPayload};
use crate::industry::{INPUT_CONSUMED, PRODUCTION_APPLIED};
use crate::ledger::LedgerRegistry;
use crate::population::Population;
use crate::rule::{DeclaredFact, TypeRef};
use crate::snapshot::{ApplyError, RegionState};
use crate::time::TickDuration;

const LINE_DECLARED: &str = "market.line.declared";
const PRODUCTION_SET: &str = "market.production.set";
pub(crate) const PERIOD_DUE: &str = "market.period.due";
const DEMAND_ASSESSED: &str = "market.demand.assessed";
const FLOWS_APPLIED: &str = "market.flows.applied";
const PRICE_ASSESSED: &str = "market.price.assessed";
const VERSION: u32 = 1;

/// Creation and destruction reasons a line needs in the reason registry.
const REASONS: [&str; 3] = [
    "market.initial_stock",
    "market.production",
    "market.consumption",
];

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// Why the market refused a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarketError {
    LineExists,
    NegativeQuantity,
    BadPeriod,
    DeadlinePast,
    BadReference,
    UnknownReason,
    UnknownLine,
    UnexpectedDemand,
    UnexpectedPrice,
    Overflow,
    /// The type definition of the fact lacks a field the market needs.
    MissingField,
    /// A starting line names a good that is not defined.
    UnknownGood,
    /// A starting line names a station that is not a created place.
    UnknownStation,
}

impl MarketError {
    /// Error code of the specification, sections 3.1 and 3.4.
    pub fn code(self) -> &'static str {
        match self {
            Self::LineExists => "market_line_exists",
            Self::NegativeQuantity => "market_negative_quantity",
            Self::BadPeriod => "market_bad_period",
            Self::DeadlinePast => "market_deadline_past",
            Self::BadReference => "market_bad_reference",
            Self::UnknownReason => "unknown_reason",
            Self::UnknownLine => "market_unknown_line",
            Self::UnexpectedDemand => "market_unexpected_demand",
            Self::UnexpectedPrice => "market_unexpected_price",
            Self::Overflow => "depassement",
            Self::MissingField => "champs_non_conformes",
            Self::UnknownGood => "market_unknown_good",
            Self::UnknownStation => "market_unknown_station",
        }
    }
}

/// What a line waits for in the chain of its current deadline.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Awaiting {
    Nothing,
    /// The demand answering this `market.period.due` fact.
    Demand(String),
    /// The flows answering this demand fact.
    Flows {
        demand: String,
        quantity: i64,
    },
    /// The price answering this `market.flows.applied` fact.
    Price(String),
}

impl Awaiting {
    /// Identifier of the fact whose answer is awaited.
    fn answered_by(&self) -> Option<&str> {
        match self {
            Self::Demand(id) | Self::Price(id) | Self::Flows { demand: id, .. } => Some(id),
            Self::Nothing => None,
        }
    }
}

/// State of one line, derived from the recorded facts alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MarketLine {
    pub stock: i64,
    /// Displayed price.
    pub price: i64,
    pub production: i64,
    pub reference_demand: i64,
    pub reference_price: i64,
    pub demand_sensitivity: i64,
    pub coverage: i64,
    pub price_sensitivity: i64,
    /// Quantities of the last flow assessment, if one has occurred.
    pub last_produced: i64,
    pub last_consumed: i64,
    pub period_ms: i64,
    /// `None` once the next deadline no longer fits world time.
    pub next_deadline_ms: Option<i64>,
    /// Identifier of the declaration fact, cause of each deadline.
    declaration: String,
    awaiting: Awaiting,
}

/// The lines of a region, by station then good.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Market {
    #[serde(serialize_with = "as_pairs")]
    lines: BTreeMap<(i64, i64), MarketLine>,
    /// Index: the next deadline of each line that has one, then station and good.
    #[serde(skip)]
    due: BTreeSet<(i64, (i64, i64))>,
    /// Index: the line awaiting the answer to a fact, by the identifier of that fact.
    #[serde(skip)]
    waiting: BTreeMap<String, (i64, i64)>,
}

/// Canonical bytes accept text keys only: a map with other keys is written as pairs.
pub(crate) fn as_pairs<K: Serialize, V: Serialize, S: Serializer>(
    map: &BTreeMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(map)
}

/// A fact the market component records itself.
pub(crate) struct ComponentFact {
    pub(crate) tick: u64,
    pub(crate) cause: String,
    pub(crate) fact: DeclaredFact,
}

fn declared(name: &str, fields: &[(&str, i64)]) -> DeclaredFact {
    DeclaredFact {
        fact: TypeRef {
            name: name.to_string(),
            version: VERSION,
        },
        fields: fields
            .iter()
            .map(|(field, value)| (field.to_string(), *value))
            .collect(),
    }
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, MarketError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(MarketError::MissingField)
}

/// Station and good of a fact that names a line.
fn line_key(fact: &DeclaredFact) -> Result<(i64, i64), MarketError> {
    Ok((field(fact, "station")?, field(fact, "good")?))
}

impl Market {
    #[cfg(test)]
    pub(crate) fn test_line(stock: i64, price: i64, reference_demand: i64) -> MarketLine {
        MarketLine {
            stock,
            price,
            production: 0,
            reference_demand,
            reference_price: price,
            demand_sensitivity: 0,
            coverage: 0,
            price_sensitivity: 0,
            last_produced: 0,
            last_consumed: 0,
            period_ms: TICK_MS,
            next_deadline_ms: None,
            declaration: String::new(),
            awaiting: Awaiting::Nothing,
        }
    }

    /// The fact types of the component, which a world with a market must define.
    pub fn fact_types() -> [TypeRef; 6] {
        [
            LINE_DECLARED,
            PRODUCTION_SET,
            PERIOD_DUE,
            DEMAND_ASSESSED,
            FLOWS_APPLIED,
            PRICE_ASSESSED,
        ]
        .map(|name| TypeRef {
            name: name.to_string(),
            version: VERSION,
        })
    }

    /// The fact that opens a line, from its fields.
    pub fn declaration(fields: BTreeMap<String, i64>) -> FactPayload {
        FactPayload::Declared(DeclaredFact {
            fact: TypeRef {
                name: LINE_DECLARED.to_string(),
                version: VERSION,
            },
            fields,
        })
    }

    pub(crate) fn is_declaration(fact: &TypeRef) -> bool {
        fact.name == LINE_DECLARED && fact.version == VERSION
    }

    /// Station and good a declaration names.
    pub(crate) fn declared_line(fact: &DeclaredFact) -> Result<(i64, i64), MarketError> {
        line_key(fact)
    }

    /// The line of a good in a station.
    pub fn line(&self, station: i64, good: i64) -> Option<&MarketLine> {
        self.lines.get(&(station, good))
    }

    /// The lines of a station, by ascending good.
    pub fn lines_of(&self, station: i64) -> impl Iterator<Item = (i64, &MarketLine)> {
        self.lines
            .range((station, i64::MIN)..=(station, i64::MAX))
            .map(|((_, good), line)| (*good, line))
    }

    /// Takes into account a fact recorded after those the market was built from.
    pub(crate) fn follow(&mut self, fact: &Fact) {
        self.record_fact(fact)
            .expect("only accepted facts are recorded");
    }

    fn record_fact(&mut self, fact: &Fact) -> Result<(), MarketError> {
        match fact.payload() {
            FactPayload::Declared(declared) => self.record(declared, fact.causation(), fact.id()),
            _ => Ok(()),
        }
    }

    /// Whether only the component records facts of this type.
    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        fact.name == PERIOD_DUE
            || fact.name == FLOWS_APPLIED
            || fact.name == INPUT_CONSUMED
            || fact.name == PRODUCTION_APPLIED
    }

    /// Whether the market accepts a fact not yet recorded, written at `tick` with `cause`.
    pub(crate) fn check(
        &self,
        fact: &DeclaredFact,
        cause: Option<&str>,
        tick: u64,
        registry: &LedgerRegistry,
    ) -> Result<(), MarketError> {
        if fact.fact.version != VERSION {
            return Ok(());
        }
        match fact.fact.name.as_str() {
            LINE_DECLARED => self.check_declaration(fact, tick, registry),
            PRODUCTION_SET => {
                if !self.lines.contains_key(&line_key(fact)?) {
                    return Err(MarketError::UnknownLine);
                }
                not_negative(fact, &["production"])
            }
            DEMAND_ASSESSED => {
                let line = self
                    .awaiting_demand(cause)
                    .and_then(|key| self.lines.get(&key))
                    .ok_or(MarketError::UnexpectedDemand)?;
                not_negative(fact, &["quantity"])?;
                line.stock
                    .checked_add(line.production)
                    .map(drop)
                    .ok_or(MarketError::Overflow)
            }
            PRICE_ASSESSED => {
                self.awaiting_price(cause)
                    .ok_or(MarketError::UnexpectedPrice)?;
                not_negative(fact, &["price"])
            }
            INPUT_CONSUMED => {
                let station = field(fact, "station")?;
                let good = field(fact, "good")?;
                let quantity = field(fact, "quantity")?;
                let line = self.line(station, good).ok_or(MarketError::UnknownLine)?;
                if quantity < 0 || quantity > line.stock {
                    return Err(MarketError::NegativeQuantity);
                }
                Ok(())
            }
            PRODUCTION_APPLIED => {
                let station = field(fact, "station")?;
                let product = field(fact, "product")?;
                if field(fact, "effective_capacity")? < 0 || self.line(station, product).is_none() {
                    return Err(MarketError::UnknownLine);
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn check_declaration(
        &self,
        fact: &DeclaredFact,
        tick: u64,
        registry: &LedgerRegistry,
    ) -> Result<(), MarketError> {
        if self.lines.contains_key(&line_key(fact)?) {
            return Err(MarketError::LineExists);
        }
        not_negative(
            fact,
            &[
                "initial_stock",
                "initial_price",
                "production",
                "reference_demand",
                "demand_sensitivity",
                "price_sensitivity",
            ],
        )?;
        let period = field(fact, "period_ms")?;
        let first = field(fact, "first_deadline_ms")?;
        if period <= 0 || period % TICK_MS != 0 || first % TICK_MS != 0 {
            return Err(MarketError::BadPeriod);
        }
        if i128::from(first) <= i128::from(tick) * i128::from(TICK_MS) {
            return Err(MarketError::DeadlinePast);
        }
        if field(fact, "reference_price")? <= 0 || field(fact, "coverage")? <= 0 {
            return Err(MarketError::BadReference);
        }
        if !REASONS.iter().all(|reason| registry.has_reason(reason)) {
            return Err(MarketError::UnknownReason);
        }
        Ok(())
    }

    /// Applies an accepted fact: `cause` and `id` are those of its envelope.
    pub(crate) fn record(
        &mut self,
        fact: &DeclaredFact,
        cause: Option<&str>,
        id: &str,
    ) -> Result<(), MarketError> {
        if fact.fact.version != VERSION {
            return Ok(());
        }
        match fact.fact.name.as_str() {
            LINE_DECLARED => {
                let line = MarketLine {
                    stock: field(fact, "initial_stock")?,
                    price: field(fact, "initial_price")?,
                    production: field(fact, "production")?,
                    reference_demand: field(fact, "reference_demand")?,
                    reference_price: field(fact, "reference_price")?,
                    demand_sensitivity: field(fact, "demand_sensitivity")?,
                    coverage: field(fact, "coverage")?,
                    price_sensitivity: field(fact, "price_sensitivity")?,
                    last_produced: 0,
                    last_consumed: 0,
                    period_ms: field(fact, "period_ms")?,
                    next_deadline_ms: Some(field(fact, "first_deadline_ms")?),
                    declaration: id.to_string(),
                    awaiting: Awaiting::Nothing,
                };
                self.put(line_key(fact)?, line);
            }
            PRODUCTION_SET => {
                let key = line_key(fact)?;
                self.change(key, |line| {
                    line.production = field(fact, "production")?;
                    Ok(())
                })?;
            }
            PERIOD_DUE => {
                self.change(line_key(fact)?, |line| {
                    line.next_deadline_ms = line
                        .next_deadline_ms
                        .and_then(|deadline| deadline.checked_add(line.period_ms));
                    line.awaiting = Awaiting::Demand(id.to_string());
                    Ok(())
                })?;
            }
            DEMAND_ASSESSED => {
                let key = self
                    .awaiting_demand(cause)
                    .ok_or(MarketError::UnexpectedDemand)?;
                let quantity = field(fact, "quantity")?;
                self.change(key, |line| {
                    line.awaiting = Awaiting::Flows {
                        demand: id.to_string(),
                        quantity,
                    };
                    Ok(())
                })?;
            }
            FLOWS_APPLIED => {
                let produced = field(fact, "produced")?;
                let consumed = field(fact, "consumed")?;
                let opening = field(fact, "opening_stock")?;
                self.change(line_key(fact)?, |line| {
                    line.stock = opening
                        .checked_add(produced)
                        .and_then(|available| available.checked_sub(consumed))
                        .ok_or(MarketError::Overflow)?;
                    line.last_produced = produced;
                    line.last_consumed = consumed;
                    line.awaiting = Awaiting::Price(id.to_string());
                    Ok(())
                })?;
            }
            // A transfer between the line and a container: it creates and destroys nothing.
            moved @ (CONTAINER_LOADED | CONTAINER_UNLOADED | CONTAINER_PURCHASED
            | CONTRACT_COMPLETED | CONTAINER_PACKED) => {
                let quantity = field(fact, "quantity")?;
                // The goods of a purchase leave the line of the seller.
                let key = if moved == CONTAINER_PURCHASED {
                    (field(fact, "seller")?, field(fact, "good")?)
                } else if moved == CONTRACT_COMPLETED {
                    (field(fact, "destination")?, field(fact, "good")?)
                } else {
                    line_key(fact)?
                };
                self.change(key, |line| {
                    let stock = if moved == CONTAINER_UNLOADED || moved == CONTRACT_COMPLETED {
                        line.stock.checked_add(quantity)
                    } else {
                        line.stock.checked_sub(quantity)
                    };
                    line.stock = stock.ok_or(MarketError::Overflow)?;
                    Ok(())
                })?;
            }
            PRICE_ASSESSED => {
                let key = self
                    .awaiting_price(cause)
                    .ok_or(MarketError::UnexpectedPrice)?;
                let price = field(fact, "price")?;
                self.change(key, |line| {
                    line.price = price;
                    line.awaiting = Awaiting::Nothing;
                    Ok(())
                })?;
            }
            INPUT_CONSUMED => {
                let key = (field(fact, "station")?, field(fact, "good")?);
                let quantity = field(fact, "quantity")?;
                self.change(key, |line| {
                    line.stock = line
                        .stock
                        .checked_sub(quantity)
                        .ok_or(MarketError::Overflow)?;
                    Ok(())
                })?;
            }
            PRODUCTION_APPLIED => {
                let key = (field(fact, "station")?, field(fact, "product")?);
                let effective = field(fact, "effective_capacity")?;
                self.change(key, |line| {
                    line.production = effective;
                    Ok(())
                })?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Adds or replaces a line, and indexes it.
    fn put(&mut self, key: (i64, i64), line: MarketLine) {
        if let Some(old) = self.lines.remove(&key) {
            self.unindex(key, &old);
        }
        self.index(key, &line);
        self.lines.insert(key, line);
    }

    /// Changes a line, keeping the indexes in step; a refused change leaves the line as it was.
    fn change(
        &mut self,
        key: (i64, i64),
        apply: impl FnOnce(&mut MarketLine) -> Result<(), MarketError>,
    ) -> Result<(), MarketError> {
        let old = self.lines.get(&key).ok_or(MarketError::UnknownLine)?;
        let mut line = old.clone();
        apply(&mut line)?;
        self.put(key, line);
        Ok(())
    }

    fn index(&mut self, key: (i64, i64), line: &MarketLine) {
        if let Some(deadline) = line.next_deadline_ms {
            self.due.insert((deadline, key));
        }
        if let Some(id) = line.awaiting.answered_by() {
            self.waiting.insert(id.to_string(), key);
        }
    }

    fn unindex(&mut self, key: (i64, i64), line: &MarketLine) {
        if let Some(deadline) = line.next_deadline_ms {
            self.due.remove(&(deadline, key));
        }
        if let Some(id) = line.awaiting.answered_by() {
            self.waiting.remove(id);
        }
    }

    /// Whether the indexes are those the lines give.
    #[cfg(feature = "test-support")]
    pub(crate) fn indexes_hold(&self) -> bool {
        let mut rebuilt = Market::default();
        for (key, line) in &self.lines {
            rebuilt.put(*key, line.clone());
        }
        rebuilt == *self
    }

    /// A market holding only the lines these facts and the answer to `cause` touch: enough to
    /// judge them one after the other.
    pub(crate) fn excerpt(&self, facts: &[DeclaredFact], cause: Option<&str>) -> Market {
        let mut keys: BTreeSet<(i64, i64)> = facts
            .iter()
            .filter_map(|fact| line_key(fact).ok())
            .collect();
        keys.extend(cause.and_then(|id| self.waiting.get(id)));
        let mut part = Market::default();
        for key in keys {
            if let Some(line) = self.lines.get(&key) {
                part.put(key, line.clone());
            }
        }
        part
    }

    /// The line awaiting an answer to `cause`, with what it holds.
    fn answering(&self, cause: &str) -> Option<((i64, i64), &MarketLine)> {
        let key = *self.waiting.get(cause)?;
        Some((key, self.lines.get(&key)?))
    }

    fn awaiting_demand(&self, cause: Option<&str>) -> Option<(i64, i64)> {
        let (key, line) = self.answering(cause?)?;
        matches!(line.awaiting, Awaiting::Demand(_)).then_some(key)
    }

    fn awaiting_price(&self, cause: Option<&str>) -> Option<(i64, i64)> {
        let (key, line) = self.answering(cause?)?;
        matches!(line.awaiting, Awaiting::Price(_)).then_some(key)
    }

    /// The earliest deadline reached at `tick`; at the same instant, the lowest station then
    /// good. Its reference demand is the one the consuming cohorts give, or the one of the
    /// line when the station has none.
    pub(crate) fn next_due(&self, tick: u64, population: &Population) -> Option<ComponentFact> {
        let &(deadline, (station, good)) = self.due.first()?;
        let line = self.lines.get(&(station, good))?;
        // A declared deadline is positive: it is after the declaration.
        let due_tick = u64::try_from(deadline / TICK_MS).ok()?;
        (due_tick <= tick).then(|| ComponentFact {
            tick: due_tick,
            cause: line.declaration.clone(),
            fact: declared(
                PERIOD_DUE,
                &[
                    ("station", station),
                    ("good", good),
                    ("price", line.price),
                    (
                        "reference_demand",
                        population
                            .reference_demand(station, good)
                            .unwrap_or(line.reference_demand),
                    ),
                    ("reference_price", line.reference_price),
                    ("demand_sensitivity", line.demand_sensitivity),
                ],
            ),
        })
    }

    /// The flows answering the demand fact `id`, recorded at `tick`: what is available is
    /// consumed up to the demand, the rest of the demand is lost.
    /// `industrial_need` gives what the industry of a station takes of a good each period.
    pub(crate) fn flows(
        &self,
        id: &str,
        tick: u64,
        industrial_need: impl Fn(i64, i64) -> i64,
    ) -> Option<ComponentFact> {
        let ((station, good), line) = self.answering(id)?;
        let Awaiting::Flows { quantity, .. } = line.awaiting else {
            return None;
        };
        // The demand was accepted only if this sum fits.
        let available = line.stock.checked_add(line.production)?;
        let consumed = quantity.min(available);
        Some(ComponentFact {
            tick,
            cause: id.to_string(),
            fact: declared(
                FLOWS_APPLIED,
                &[
                    ("station", station),
                    ("good", good),
                    ("opening_stock", line.stock),
                    ("produced", line.production),
                    ("demanded", quantity),
                    ("consumed", consumed),
                    ("unmet", quantity - consumed),
                    ("price", line.price),
                    ("coverage", line.coverage),
                    ("price_sensitivity", line.price_sensitivity),
                    ("reference_price", line.reference_price),
                    ("industrial_need", industrial_need(station, good)),
                ],
            ),
        })
    }
}

fn not_negative(fact: &DeclaredFact, names: &[&str]) -> Result<(), MarketError> {
    for name in names {
        if field(fact, name)? < 0 {
            return Err(MarketError::NegativeQuantity);
        }
    }
    Ok(())
}

impl RegionState for Market {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.record_fact(fact)
            .map_err(|error| ApplyError(error.code()))
    }
}
