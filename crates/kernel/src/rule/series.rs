//! The series the rules declare and the kernel holds: integer totals by key and period, fed by
//! the recorded facts alone (specs/noyau/series-des-regles.md).

use alloc::collections::btree_map::Entry;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;
use serde::Serialize;

use super::rulebook::as_pairs;
use super::{DeclaredFact, EvalCause, Incomplete, RuleDefinition, SeriesDeclaration, TypeRef};
use crate::time::TickDuration;

const TICK_MS: i64 = TickDuration::REGION_DEFAULT_MS as i64;

/// What makes a series: the declarations that share it read the same totals (section 3.2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(super) struct SeriesId {
    fact: TypeRef,
    keys: Vec<String>,
    value: String,
    weight: Option<String>,
    period_ms: i64,
}

/// Amount and quantity of one key in one period; `None` once one of them left 64 bits.
type Totals = Option<(i64, i64)>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
struct Periods(#[serde(serialize_with = "as_pairs")] BTreeMap<i64, Totals>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Held {
    /// The longest window declared, in periods.
    window: i64,
    /// The first period known to be whole.
    first: i64,
    #[serde(serialize_with = "as_pairs")]
    keys: BTreeMap<Vec<i64>, Periods>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(super) struct SeriesStore(#[serde(serialize_with = "as_pairs")] BTreeMap<SeriesId, Held>);

/// The identity and window of a declaration. `None`: its period or window is no parameter of the
/// rule, the period is not a positive number of ticks, or the window is shorter than one period.
pub(super) fn identity(
    rule: &RuleDefinition,
    declaration: &SeriesDeclaration,
) -> Option<(SeriesId, i64)> {
    let parameter = |name: &String| {
        rule.parameters
            .iter()
            .find(|parameter| &parameter.name == name)
            .map(|parameter| parameter.value)
    };
    let period_ms = parameter(&declaration.period)?;
    let window = parameter(&declaration.window)?;
    if period_ms <= 0 || period_ms % TICK_MS != 0 || window < 1 {
        return None;
    }
    let id = SeriesId {
        fact: declaration.fact.clone(),
        keys: declaration.keys.clone(),
        value: declaration.value.clone(),
        weight: declaration.weight.clone(),
        period_ms,
    };
    Some((id, window))
}

/// The period of a tick, counted from the instant zero of the world.
fn period_of(tick: u64, period_ms: i64) -> i64 {
    let period = i128::from(tick) * i128::from(TICK_MS) / i128::from(period_ms);
    i64::try_from(period).unwrap_or(i64::MAX)
}

/// The first tick of a period that is not negative.
fn start_of(period: i64, period_ms: i64) -> u64 {
    let ticks = (period_ms / TICK_MS).unsigned_abs();
    period.unsigned_abs().saturating_mul(ticks)
}

impl SeriesStore {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Opens or lengthens the series a rule recorded at `tick` declares (section 3.3).
    /// `opening`: the types of the facts recorded at tick 0.
    pub(super) fn declare(
        &mut self,
        rule: &RuleDefinition,
        tick: u64,
        opening: &BTreeSet<TypeRef>,
    ) {
        for declaration in &rule.series {
            let Some((id, window)) = identity(rule, declaration) else {
                continue;
            };
            let current = period_of(tick, id.period_ms);
            match self.0.entry(id) {
                Entry::Vacant(vacant) => {
                    // The current period is whole only at the origin of the world, while no
                    // fact of the type has been recorded.
                    let whole = tick == 0 && !opening.contains(&vacant.key().fact);
                    let first = if whole { 0 } else { current.saturating_add(1) };
                    vacant.insert(Held {
                        window,
                        first,
                        keys: BTreeMap::new(),
                    });
                }
                Entry::Occupied(occupied) => {
                    let held = occupied.into_mut();
                    if window > held.window {
                        // Older periods may be dropped already.
                        held.first = held.first.max(current.saturating_sub(held.window));
                        held.window = window;
                    }
                }
            }
        }
    }

    /// Adds a recorded fact to each series of its type, and drops the periods of its key that no
    /// window can read any more (section 3.4).
    pub(super) fn add(&mut self, fact: &DeclaredFact, tick: u64) {
        for (id, held) in &mut self.0 {
            if id.fact != fact.fact {
                continue;
            }
            let field = |name: &String| fact.fields.get(name).copied();
            let key: Option<Vec<i64>> = id.keys.iter().map(field).collect();
            let weight = match &id.weight {
                Some(name) => field(name),
                None => Some(1),
            };
            let (Some(key), Some(value), Some(weight)) = (key, field(&id.value), weight) else {
                continue;
            };
            let period = period_of(tick, id.period_ms);
            let periods = &mut held.keys.entry(key).or_default().0;
            let totals = periods.entry(period).or_insert(Some((0, 0)));
            *totals = totals.and_then(|(amount, quantity)| {
                let amount = amount.checked_add(value.checked_mul(weight)?)?;
                Some((amount, quantity.checked_add(weight)?))
            });
            let oldest = period.saturating_sub(held.window);
            while periods
                .first_key_value()
                .is_some_and(|(period, _)| *period < oldest)
            {
                periods.pop_first();
            }
        }
    }

    /// What a declaration of a rule reads at `tick`.
    pub(super) fn view(
        &self,
        rule: &RuleDefinition,
        declaration: &SeriesDeclaration,
        tick: u64,
    ) -> Option<View<'_>> {
        let (id, window) = identity(rule, declaration)?;
        let held = self.0.get(&id)?;
        // The current period is never read.
        let current = period_of(tick, id.period_ms);
        let oldest = current.saturating_sub(window).max(held.first);
        Some(View {
            held,
            window,
            periods: oldest..current.max(oldest),
        })
    }

    /// Whether a series of its type keeps a fact of this tick: one of a period it may read.
    pub(super) fn keeps(&self, fact: &TypeRef, tick: u64) -> bool {
        self.0
            .iter()
            .any(|(id, held)| id.fact == *fact && period_of(tick, id.period_ms) >= held.first)
    }

    /// The ticks a declaration of a rule recorded at `tick` asks for and no series holds: from
    /// the oldest period it reads once in force to the first period held (section 3.8).
    pub(super) fn missing(
        &self,
        rule: &RuleDefinition,
        declaration: &SeriesDeclaration,
        tick: u64,
    ) -> Option<Range<u64>> {
        let (id, window) = identity(rule, declaration)?;
        let current = period_of(tick, id.period_ms);
        let first = match self.0.get(&id) {
            Some(held) if held.window >= window => held.first,
            Some(held) => held.first.max(current.saturating_sub(held.window)),
            None => current.saturating_add(1),
        };
        let entry = period_of(rule.entry_tick.max(tick), id.period_ms);
        let oldest = entry.saturating_sub(window).max(0);
        (oldest < first).then(|| start_of(oldest, id.period_ms)..start_of(first, id.period_ms))
    }

    /// For each series: its window and the most periods any of its keys holds.
    #[cfg(feature = "test-support")]
    pub(super) fn sizes(&self) -> Vec<(i64, usize)> {
        self.0
            .values()
            .map(|held| {
                let most = held.keys.values().map(|periods| periods.0.len()).max();
                (held.window, most.unwrap_or(0))
            })
            .collect()
    }
}

/// The whole periods one declaration reads at one instant.
#[derive(Clone)]
pub(super) struct View<'a> {
    held: &'a Held,
    window: i64,
    periods: Range<i64>,
}

/// Which of the two totals of a series is read.
#[derive(Clone, Copy)]
pub(super) enum Total {
    Amount,
    Quantity,
}

impl View<'_> {
    pub(super) fn covered(&self) -> i64 {
        self.periods.end - self.periods.start
    }

    /// Whether the rule applies with this much of its window (section 3.5).
    pub(super) fn serves(&self, incomplete: Incomplete) -> bool {
        match incomplete {
            Incomplete::Wait => self.covered() == self.window,
            Incomplete::Partial => self.covered() > 0,
        }
    }

    /// The total of `key` over the periods read; a key with no fact in them is absent.
    pub(super) fn total(&self, key: &[i64], total: Total) -> Result<i64, EvalCause> {
        let periods = self.held.keys.get(key).ok_or(EvalCause::MissingKey)?;
        let mut sum: Option<i128> = None;
        for totals in periods.0.range(self.periods.clone()).map(|(_, t)| t) {
            let (amount, quantity) = totals.ok_or(EvalCause::Overflow)?;
            let value = match total {
                Total::Amount => amount,
                Total::Quantity => quantity,
            };
            // At most one 64-bit value per period: the 128-bit sum cannot overflow.
            sum = Some(sum.unwrap_or(0) + i128::from(value));
        }
        let sum = sum.ok_or(EvalCause::MissingKey)?;
        i64::try_from(sum).map_err(|_| EvalCause::Overflow)
    }
}
