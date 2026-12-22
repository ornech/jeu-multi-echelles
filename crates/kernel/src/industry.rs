//! Aggregate industrial processes. A process is a data-defined installation:
//! it consumes declared market inputs and exposes its effective production at
//! the next market period. No individual machine or worker is simulated.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Serialize;

use crate::fact::{Fact, FactPayload};
use crate::market::Market;
use crate::rule::{DeclaredFact, TypeRef};
use crate::snapshot::{ApplyError, RegionState};
use crate::time::TickDuration;

pub(crate) const PROCESS_DECLARED: &str = "industry.process.declared";
pub(crate) const INPUT_DECLARED: &str = "industry.input.declared";
pub(crate) const CYCLE_DUE: &str = "industry.cycle.due";
pub(crate) const INPUT_CONSUMED: &str = "industry.input.consumed";
pub(crate) const PRODUCTION_APPLIED: &str = "industry.production.applied";
const VERSION: u32 = 1;
const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndustryError {
    ProcessExists,
    UnknownProcess,
    UnknownLine,
    InvalidValue,
    BadPeriod,
    MissingField,
}

impl IndustryError {
    pub fn code(self) -> &'static str {
        match self {
            Self::ProcessExists => "industry_process_exists",
            Self::UnknownProcess => "industry_unknown_process",
            Self::UnknownLine => "industry_unknown_market_line",
            Self::InvalidValue => "industry_invalid_value",
            Self::BadPeriod => "industry_bad_period",
            Self::MissingField => "industry_missing_field",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IndustrialProcess {
    pub station: i64,
    pub activity: i64,
    pub product: i64,
    pub nominal_capacity: i64,
    pub effective_capacity: i64,
    pub last_produced: i64,
    pub limiting_input: i64,
    pub period_ms: i64,
    pub next_deadline_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PendingCycle {
    effective: i64,
    limiting_input: i64,
    inputs: Vec<(i64, i64)>,
    output_ready: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Industry {
    #[serde(serialize_with = "as_pairs")]
    processes: BTreeMap<i64, IndustrialProcess>,
    #[serde(serialize_with = "as_pairs")]
    inputs: BTreeMap<(i64, i64), i64>,
    #[serde(skip)]
    due: BTreeSet<(i64, i64)>,
    #[serde(skip)]
    pending: BTreeMap<i64, PendingCycle>,
}

pub(crate) struct ComponentFact {
    pub(crate) tick: u64,
    pub(crate) cause: String,
    pub(crate) fact: DeclaredFact,
}

pub(crate) fn as_pairs<K: Serialize, V: Serialize, S: serde::Serializer>(
    map: &BTreeMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(map)
}

fn field(fact: &DeclaredFact, name: &str) -> Result<i64, IndustryError> {
    fact.fields
        .get(name)
        .copied()
        .ok_or(IndustryError::MissingField)
}

fn declared(name: &str, fields: &[(&str, i64)]) -> DeclaredFact {
    DeclaredFact {
        fact: TypeRef {
            name: name.to_string(),
            version: VERSION,
        },
        fields: fields
            .iter()
            .map(|(key, value)| ((*key).to_string(), *value))
            .collect(),
    }
}

impl Industry {
    pub fn fact_types() -> [TypeRef; 5] {
        [
            PROCESS_DECLARED,
            INPUT_DECLARED,
            CYCLE_DUE,
            INPUT_CONSUMED,
            PRODUCTION_APPLIED,
        ]
        .map(|name| TypeRef {
            name: name.to_string(),
            version: VERSION,
        })
    }

    pub(crate) fn is_component_type(fact: &TypeRef) -> bool {
        matches!(
            fact.name.as_str(),
            CYCLE_DUE | INPUT_CONSUMED | PRODUCTION_APPLIED
        ) && fact.version == VERSION
    }

    pub(crate) fn is_declaration(fact: &TypeRef) -> bool {
        matches!(fact.name.as_str(), PROCESS_DECLARED | INPUT_DECLARED) && fact.version == VERSION
    }

    pub fn process(&self, id: i64) -> Option<&IndustrialProcess> {
        self.processes.get(&id)
    }

    pub fn processes(&self) -> impl Iterator<Item = (i64, &IndustrialProcess)> {
        self.processes.iter().map(|(id, process)| (*id, process))
    }

    pub fn inputs_of(&self, process: i64) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.inputs
            .range((process, i64::MIN)..=(process, i64::MAX))
            .map(|((_, good), quantity)| (*good, *quantity))
    }

    /// What the processes of `station` take of `good` each period at nominal capacity.
    pub(crate) fn input_need(&self, station: i64, good: i64) -> i64 {
        self.processes
            .iter()
            .filter(|(_, process)| process.station == station)
            .filter_map(|(&id, _)| self.inputs.get(&(id, good)))
            .fold(0, |sum, &quantity| sum.saturating_add(quantity))
    }

    pub(crate) fn check(&self, fact: &DeclaredFact) -> Result<(), IndustryError> {
        match fact.fact.name.as_str() {
            PROCESS_DECLARED => {
                let id = field(fact, "process")?;
                if self.processes.contains_key(&id) {
                    return Err(IndustryError::ProcessExists);
                }
                for name in [
                    "station",
                    "activity",
                    "product",
                    "nominal_capacity",
                    "period_ms",
                    "first_deadline_ms",
                ] {
                    if field(fact, name)? < 0 {
                        return Err(IndustryError::InvalidValue);
                    }
                }
                if field(fact, "nominal_capacity")? == 0
                    || field(fact, "period_ms")? <= 0
                    || field(fact, "first_deadline_ms")? <= 0
                {
                    return Err(IndustryError::BadPeriod);
                }
                Ok(())
            }
            INPUT_DECLARED => {
                if !self.processes.contains_key(&field(fact, "process")?) {
                    return Err(IndustryError::UnknownProcess);
                }
                if field(fact, "good")? < 0 || field(fact, "quantity")? <= 0 {
                    return Err(IndustryError::InvalidValue);
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub(crate) fn follow(&mut self, fact: &Fact) {
        let FactPayload::Declared(declared) = fact.payload() else {
            return;
        };
        let get = |name: &str| declared.fields.get(name).copied();
        match declared.fact.name.as_str() {
            PROCESS_DECLARED => {
                if let (
                    Some(process),
                    Some(station),
                    Some(activity),
                    Some(product),
                    Some(nominal),
                    Some(period),
                    Some(first),
                ) = (
                    get("process"),
                    get("station"),
                    get("activity"),
                    get("product"),
                    get("nominal_capacity"),
                    get("period_ms"),
                    get("first_deadline_ms"),
                ) {
                    self.processes.insert(
                        process,
                        IndustrialProcess {
                            station,
                            activity,
                            product,
                            nominal_capacity: nominal,
                            effective_capacity: nominal,
                            last_produced: 0,
                            limiting_input: 0,
                            period_ms: period,
                            next_deadline_ms: Some(first),
                        },
                    );
                    self.due.insert((first, process));
                }
            }
            INPUT_DECLARED => {
                if let (Some(process), Some(good), Some(quantity)) =
                    (get("process"), get("good"), get("quantity"))
                {
                    self.inputs.insert((process, good), quantity);
                }
            }
            CYCLE_DUE => {
                let Some(process) = get("process") else {
                    return;
                };
                let effective = get("effective_capacity").unwrap_or(0);
                let limiting = get("limiting_input").unwrap_or(0);
                let inputs = self
                    .inputs_of(process)
                    .filter_map(|(good, quantity)| {
                        let process_state = self.processes.get(&process)?;
                        let consumed = i128::from(quantity)
                            .checked_mul(i128::from(effective))?
                            .checked_div(i128::from(process_state.nominal_capacity))?;
                        Some((good, i64::try_from(consumed).ok()?))
                    })
                    .filter(|(_, quantity)| *quantity > 0)
                    .collect();
                self.pending.insert(
                    process,
                    PendingCycle {
                        effective,
                        limiting_input: limiting,
                        inputs,
                        output_ready: false,
                    },
                );
            }
            INPUT_CONSUMED => {
                let (Some(process), Some(good), Some(quantity)) =
                    (get("process"), get("good"), get("quantity"))
                else {
                    return;
                };
                if let Some(pending) = self.pending.get_mut(&process) {
                    if let Some(index) = pending
                        .inputs
                        .iter()
                        .position(|(input, amount)| *input == good && *amount == quantity)
                    {
                        pending.inputs.remove(index);
                    }
                    pending.output_ready = pending.inputs.is_empty();
                }
            }
            PRODUCTION_APPLIED => {
                let (Some(process), Some(effective), Some(produced), Some(limiting)) = (
                    get("process"),
                    get("effective_capacity"),
                    get("produced"),
                    get("limiting_input"),
                ) else {
                    return;
                };
                if let Some(state) = self.processes.get_mut(&process) {
                    if let Some(deadline) = state.next_deadline_ms {
                        self.due.remove(&(deadline, process));
                        state.next_deadline_ms = deadline.checked_add(state.period_ms);
                        if let Some(next) = state.next_deadline_ms {
                            self.due.insert((next, process));
                        }
                    }
                    state.effective_capacity = effective;
                    state.last_produced = produced;
                    state.limiting_input = limiting;
                }
                self.pending.remove(&process);
            }
            _ => {}
        }
    }

    fn effective_capacity(&self, process: i64, market: &Market) -> Option<(i64, i64)> {
        let state = self.processes.get(&process)?;
        let mut effective = state.nominal_capacity;
        let mut limiting = 0;
        for (good, quantity) in self.inputs_of(process) {
            let line = market.line(state.station, good)?;
            let possible = i128::from(line.stock.max(0))
                .checked_mul(i128::from(state.nominal_capacity))?
                .checked_div(i128::from(quantity))?;
            let possible = i64::try_from(possible).ok()?.min(state.nominal_capacity);
            if possible < effective {
                effective = possible;
                limiting = good;
            }
        }
        Some((effective, limiting))
    }

    pub(crate) fn next_due(&self, tick: u64, market: &Market) -> Option<ComponentFact> {
        if let Some((&process, pending)) = self.pending.iter().next() {
            let state = self.processes.get(&process)?;
            let due_tick = u64::try_from(state.next_deadline_ms? / TICK_MS).ok()?;
            if let Some((good, quantity)) = pending.inputs.first().copied() {
                return Some(ComponentFact {
                    tick: due_tick,
                    cause: format!("industry:{}:cycle", process),
                    fact: declared(
                        INPUT_CONSUMED,
                        &[
                            ("process", process),
                            ("station", state.station),
                            ("good", good),
                            ("quantity", quantity),
                        ],
                    ),
                });
            }
            return Some(ComponentFact {
                tick: due_tick,
                cause: format!("industry:{}:input", process),
                fact: declared(
                    PRODUCTION_APPLIED,
                    &[
                        ("process", process),
                        ("station", state.station),
                        ("product", state.product),
                        ("nominal_capacity", state.nominal_capacity),
                        ("effective_capacity", pending.effective),
                        ("produced", pending.effective),
                        ("limiting_input", pending.limiting_input),
                    ],
                ),
            });
        }
        let &(deadline, process) = self.due.iter().find(|(deadline, _)| {
            i128::from(*deadline) <= i128::from(tick) * i128::from(TICK_MS)
        })?;
        let state = self.processes.get(&process)?;
        let (effective, limiting) = self.effective_capacity(process, market)?;
        Some(ComponentFact {
            tick: u64::try_from(deadline / TICK_MS).ok()?,
            cause: format!("industry:{}", process),
            fact: declared(
                CYCLE_DUE,
                &[
                    ("process", process),
                    ("station", state.station),
                    ("product", state.product),
                    ("nominal_capacity", state.nominal_capacity),
                    ("effective_capacity", effective),
                    ("limiting_input", limiting),
                ],
            ),
        })
    }
}

impl RegionState for Industry {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.follow(fact);
        Ok(())
    }
}
