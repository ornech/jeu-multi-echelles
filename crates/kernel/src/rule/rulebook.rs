//! What the rules need from the FactLog, derived from its facts alone
//! (specs/noyau/application-des-regles.md, sections 3.3, 3.4 and 3.6).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::ops::Range;
use serde::{Serialize, Serializer};

use super::series::{self, SeriesStore, Total};
use super::{
    DeclaredFact, EvalError, FactTypeDefinition, Inputs, RuleDefinition, SeriesDeclaration,
    TypeRef, evaluate_with,
};
use crate::fact::{Fact, FactPayload};
use crate::snapshot::{ApplyError, RegionState};

/// Recorded fact types, rule versions, source tables and series.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Rulebook {
    /// By name, then version.
    #[serde(serialize_with = "as_pairs")]
    pub(super) types: BTreeMap<(String, u32), FactTypeDefinition>,
    /// By key, then entry tick.
    #[serde(serialize_with = "as_pairs")]
    pub(super) rules: BTreeMap<(String, u64), RuleDefinition>,
    /// By variable, then key sequence: the last recorded value.
    #[serde(serialize_with = "as_pairs")]
    tables: BTreeMap<(String, Vec<i64>), i64>,
    /// Absent from the canonical bytes when empty: a world without series keeps its hash.
    #[serde(skip_serializing_if = "SeriesStore::is_empty")]
    series: SeriesStore,
    /// Types of the facts recorded at tick 0: a series opened after one of them misses it. Only
    /// a record at tick 0 reads this, and a snapshot closes its tick: it changes nothing after a
    /// snapshot, so it stays out of the canonical bytes.
    #[serde(skip)]
    opening: BTreeSet<TypeRef>,
}

/// Canonical bytes accept text keys only: a map with composite keys is written as pairs.
pub(super) fn as_pairs<K: Serialize, V: Serialize, S: Serializer>(
    map: &BTreeMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(map)
}

/// The facts one rule produces for one trigger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleProduction {
    pub rule: String,
    pub version: u64,
    pub facts: Vec<DeclaredFact>,
}

/// How a rule gets a variable it reads (section 3.3).
pub(super) enum Reading<'a> {
    /// A field of the trigger fact.
    Field(&'a str),
    /// A table kept from source facts, with its number of keys.
    Table(usize),
}

impl Rulebook {
    /// The book a sequence of recorded facts gives: what the live rules are compared with.
    #[cfg(feature = "test-support")]
    pub(crate) fn from_facts<'a>(facts: impl Iterator<Item = &'a Fact>) -> Self {
        let mut book = Self::default();
        for fact in facts {
            book.record(fact);
        }
        book
    }

    /// Applies to `trigger` each rule in force that expects it, in key order.
    pub fn react(&self, trigger: &Fact) -> Vec<Result<RuleProduction, EvalError>> {
        let FactPayload::Declared(declared) = trigger.payload() else {
            return Vec::new();
        };
        let keys: BTreeSet<&str> = self.rules.keys().map(|(key, _)| key.as_str()).collect();
        keys.into_iter()
            .filter_map(|key| self.in_force(key, trigger.tick()))
            .filter(|rule| rule.trigger == declared.fact)
            .filter_map(|rule| self.run(rule, declared, trigger.tick()))
            .collect()
    }

    /// For each series held: its window and the most periods any of its keys holds.
    #[cfg(feature = "test-support")]
    pub fn series_sizes(&self) -> Vec<(i64, usize)> {
        self.series.sizes()
    }

    /// Whether a series keeps this recorded fact.
    pub(crate) fn stores(&self, fact: &Fact) -> bool {
        match fact.payload() {
            FactPayload::Declared(declared) => self.series.keeps(&declared.fact, fact.tick()),
            _ => false,
        }
    }

    /// For each series of a rule recorded at `tick`: the ticks it asks for and none holds.
    pub(crate) fn missing_past<'a>(
        &'a self,
        rule: &'a RuleDefinition,
        tick: u64,
    ) -> impl Iterator<Item = (&'a SeriesDeclaration, Range<u64>)> {
        rule.series
            .iter()
            .filter(move |declaration| !self.asked_before(rule, declaration))
            .filter_map(move |declaration| {
                let ticks = self.series.missing(rule, declaration, tick)?;
                Some((declaration, ticks))
            })
    }

    /// Whether a recorded version of the rule, entering no later, declares the same series with
    /// as long a window: this one then asks for nothing more.
    fn asked_before(&self, rule: &RuleDefinition, declaration: &SeriesDeclaration) -> bool {
        let Some((id, window)) = series::identity(rule, declaration) else {
            return false;
        };
        let versions = (rule.key.clone(), 0)..=(rule.key.clone(), rule.entry_tick);
        self.rules.range(versions).any(|(_, earlier)| {
            earlier.series.iter().any(|declared| {
                series::identity(earlier, declared)
                    .is_some_and(|(other, longest)| other == id && longest >= window)
            })
        })
    }

    /// Whether a fact type of this name is recorded, in any version.
    pub(crate) fn declares(&self, name: &str) -> bool {
        self.types.keys().any(|(declared, _)| declared == name)
    }

    pub(crate) fn definition(&self, fact: &TypeRef) -> Option<&FactTypeDefinition> {
        self.types.get(&(fact.name.clone(), fact.version))
    }

    pub(super) fn insert_type(&mut self, definition: FactTypeDefinition) {
        let id = (definition.name.clone(), definition.version);
        self.types.insert(id, definition);
    }

    pub(super) fn insert_rule(&mut self, rule: RuleDefinition) {
        let id = (rule.key.clone(), rule.entry_tick);
        self.rules.insert(id, rule);
    }

    /// `None`: the variable falls in no case the specification allows.
    pub(super) fn reading<'a>(
        &'a self,
        rule: &RuleDefinition,
        variable: &str,
    ) -> Option<Reading<'a>> {
        if self
            .types
            .values()
            .any(|t| t.variables.contains_key(variable))
        {
            // Brought by a source type: a value of the trigger, else a table.
            let mut table = None;
            for consumed in &rule.consumes {
                let Some(binding) = self
                    .definition(consumed)
                    .and_then(|d| d.variables.get(variable))
                else {
                    continue;
                };
                if !binding.keys.is_empty() {
                    table = Some(Reading::Table(binding.keys.len()));
                } else if *consumed == rule.trigger {
                    return Some(Reading::Field(&binding.value));
                }
            }
            return table;
        }
        // Transmitted: every emission of the trigger type comes from the owner rule and carries
        // the variable in the same field.
        let mut field: Option<&'a str> = None;
        for emitter in self.rules.values() {
            for emission in &emitter.emissions {
                if emission.fact.name != rule.trigger.name {
                    continue;
                }
                if !emitter.writes.iter().any(|written| written == variable) {
                    return None;
                }
                let (carried, _) = emission
                    .fields
                    .iter()
                    .find(|(_, value)| *value == variable)?;
                if field.is_some_and(|other| other != carried) {
                    return None;
                }
                field = Some(carried);
            }
        }
        field.map(Reading::Field)
    }

    /// The version of `key` with the latest entry tick reached at `tick`.
    fn in_force(&self, key: &str, tick: u64) -> Option<&RuleDefinition> {
        self.rules
            .range((key.to_string(), 0)..=(key.to_string(), tick))
            .next_back()
            .map(|(_, rule)| rule)
    }

    /// `None`: a series of the rule does not cover enough of its window, so the rule yields
    /// nothing for this trigger.
    fn run(
        &self,
        rule: &RuleDefinition,
        trigger: &DeclaredFact,
        tick: u64,
    ) -> Option<Result<RuleProduction, EvalError>> {
        let mut inputs = Inputs::default();
        let mut totals = BTreeMap::new();
        for declaration in &rule.series {
            let view = self.series.view(rule, declaration, tick)?;
            if !view.serves(declaration.incomplete) {
                return None;
            }
            inputs
                .properties
                .insert(declaration.periods_name(), view.covered());
            totals.insert(declaration.amount_name(), (view.clone(), Total::Amount));
            totals.insert(declaration.quantity_name(), (view, Total::Quantity));
        }
        for variable in &rule.reads {
            match self.reading(rule, variable) {
                Some(Reading::Table(_)) => {
                    inputs.tables.insert(variable.clone(), self.table(variable));
                }
                Some(Reading::Field(field)) => {
                    if let Some(value) = trigger.fields.get(field) {
                        inputs.properties.insert(variable.clone(), *value);
                    }
                }
                // The evaluation reports the missing property.
                None => {}
            }
        }
        // Totals are computed for the keys the rule asks for, and no other.
        let computed = |table: &str, key: &[i64]| {
            totals
                .get(table)
                .map(|(view, total)| view.total(key, *total))
        };
        let production = evaluate_with(rule, &inputs, &computed).map(|evaluation| RuleProduction {
            rule: rule.key.clone(),
            version: rule.version,
            facts: evaluation
                .facts
                .into_iter()
                .map(|produced| DeclaredFact {
                    fact: produced.fact,
                    fields: produced.fields,
                })
                .collect(),
        });
        Some(production)
    }

    fn table(&self, variable: &str) -> BTreeMap<Vec<i64>, i64> {
        self.tables
            .range((variable.to_string(), Vec::new())..)
            .take_while(|((name, _), _)| name == variable)
            .map(|((_, keys), value)| (keys.clone(), *value))
            .collect()
    }

    pub(crate) fn record(&mut self, fact: &Fact) {
        match fact.payload() {
            FactPayload::RuleDefined(rule) => {
                // Not in `insert_rule`, which admission also uses: a series opens with a record.
                self.series.declare(rule, fact.tick(), &self.opening);
                self.insert_rule((**rule).clone());
            }
            FactPayload::FactTypeDefined(definition) => self.insert_type((**definition).clone()),
            FactPayload::Declared(declared) => {
                self.keep_entries(declared);
                self.series.add(declared, fact.tick());
                if fact.tick() == 0 {
                    self.opening.insert(declared.fact.clone());
                }
            }
            _ => {}
        }
    }

    /// Keeps the table entries a source fact brings.
    fn keep_entries(&mut self, fact: &DeclaredFact) {
        let Some(definition) = self.types.get(&(fact.fact.name.clone(), fact.fact.version)) else {
            return;
        };
        for (variable, binding) in &definition.variables {
            if binding.keys.is_empty() {
                continue;
            }
            let keys: Option<Vec<i64>> = binding
                .keys
                .iter()
                .map(|key| fact.fields.get(key).copied())
                .collect();
            if let (Some(keys), Some(value)) = (keys, fact.fields.get(&binding.value)) {
                self.tables.insert((variable.clone(), keys), *value);
            }
        }
    }
}

impl RegionState for Rulebook {
    fn apply(&mut self, fact: &Fact) -> Result<(), ApplyError> {
        self.record(fact);
        Ok(())
    }
}
