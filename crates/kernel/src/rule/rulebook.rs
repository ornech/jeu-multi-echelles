//! What the rules need from the FactLog, derived from its facts alone
//! (specs/noyau/application-des-regles.md, sections 3.3, 3.4 and 3.6).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Serialize, Serializer};

use super::{
    DeclaredFact, EvalError, FactTypeDefinition, Inputs, RuleDefinition, TypeRef, evaluate,
};
use crate::fact::{Fact, FactPayload};
use crate::snapshot::{ApplyError, RegionState};

/// Recorded fact types, rule versions and source tables.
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
}

/// Canonical bytes accept text keys only: a map with composite keys is written as pairs.
fn as_pairs<K: Serialize, V: Serialize, S: Serializer>(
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
            .map(|rule| self.run(rule, declared))
            .collect()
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

    fn run(
        &self,
        rule: &RuleDefinition,
        trigger: &DeclaredFact,
    ) -> Result<RuleProduction, EvalError> {
        let mut inputs = Inputs::default();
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
        let evaluation = evaluate(rule, &inputs)?;
        Ok(RuleProduction {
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
        })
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
            FactPayload::RuleDefined(rule) => self.insert_rule((**rule).clone()),
            FactPayload::FactTypeDefined(definition) => self.insert_type((**definition).clone()),
            FactPayload::Declared(declared) => self.keep_entries(declared),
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
