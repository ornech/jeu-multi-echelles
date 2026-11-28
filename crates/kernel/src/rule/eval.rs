//! Pure evaluation of a rule on 64-bit signed integers (specs/noyau/chargeur-de-regles.md,
//! section 4).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::{Condition, Emission, Expr, RuleDefinition, TypeRef};

/// Values read from the world for one evaluation.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub properties: BTreeMap<String, i64>,
    /// Table name, then key, then value.
    pub tables: BTreeMap<String, BTreeMap<Vec<i64>, i64>>,
}

/// What a successful evaluation yields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    /// Each step with its value, in file order.
    pub steps: Vec<(String, i64)>,
    /// The facts the rule produces, in file order.
    pub facts: Vec<ProducedFact>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProducedFact {
    pub fact: TypeRef,
    pub fields: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalCause {
    DivisionByZero,
    Overflow,
    MissingKey,
    MissingProperty,
    NonBooleanCondition,
}

impl EvalCause {
    /// Error code of the specification, section 4.
    pub fn code(self) -> &'static str {
        match self {
            Self::DivisionByZero => "division_par_zero",
            Self::Overflow => "depassement",
            Self::MissingKey => "cle_absente",
            Self::MissingProperty => "propriete_absente",
            Self::NonBooleanCondition => "condition_non_booleenne",
        }
    }
}

/// Where an evaluation stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvalSite {
    Step(String),
    /// An emission, with the name cited by the field or condition at fault.
    Emission {
        fact: TypeRef,
        name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalError {
    pub rule: String,
    pub version: u64,
    pub site: EvalSite,
    pub cause: EvalCause,
}

type Values<'a> = BTreeMap<&'a str, i64>;

/// A table computed key by key; `None` for a table it does not know.
type Computed<'a> = dyn Fn(&str, &[i64]) -> Option<Result<i64, EvalCause>> + 'a;

/// Evaluates every step, then every emission. The first error stops all: no partial result.
pub fn evaluate(rule: &RuleDefinition, inputs: &Inputs) -> Result<Evaluation, EvalError> {
    evaluate_with(rule, inputs, &|_, _| None)
}

/// `evaluate`, where some tables are computed instead of given.
pub(super) fn evaluate_with(
    rule: &RuleDefinition,
    inputs: &Inputs,
    computed: &Computed,
) -> Result<Evaluation, EvalError> {
    let failed = |site, cause| EvalError {
        rule: rule.key.clone(),
        version: rule.version,
        site,
        cause,
    };
    // Names are disjoint (checked at load): one map holds properties, parameters and steps.
    let mut values: Values = rule
        .reads
        .iter()
        .filter_map(|name| Some((name.as_str(), *inputs.properties.get(name)?)))
        .collect();
    values.extend(rule.series.iter().filter_map(|series| {
        let (name, value) = inputs.properties.get_key_value(&series.periods_name())?;
        Some((name.as_str(), *value))
    }));
    values.extend(
        rule.parameters
            .iter()
            .map(|parameter| (parameter.name.as_str(), parameter.value)),
    );
    let mut steps = Vec::with_capacity(rule.steps.len());
    for step in &rule.steps {
        let value = value_of(&step.expr, &values, inputs, computed)
            .map_err(|cause| failed(EvalSite::Step(step.name.clone()), cause))?;
        values.insert(&step.name, value);
        steps.push((step.name.clone(), value));
    }
    let mut facts = Vec::new();
    for emission in &rule.emissions {
        let produced = produce(emission, &values).map_err(|(name, cause)| {
            let site = EvalSite::Emission {
                fact: emission.fact.clone(),
                name,
            };
            failed(site, cause)
        })?;
        facts.extend(produced);
    }
    Ok(Evaluation { steps, facts })
}

/// The fact of one emission, none when its condition excludes it. An error names what was cited.
fn produce(
    emission: &Emission,
    values: &Values,
) -> Result<Option<ProducedFact>, (String, EvalCause)> {
    let value = |name: &String| {
        values
            .get(name.as_str())
            .copied()
            .ok_or_else(|| (name.clone(), EvalCause::MissingProperty))
    };
    if let Some(condition) = &emission.condition {
        let (name, expected) = match condition {
            Condition::When(name) => (name, 1),
            Condition::Unless(name) => (name, 0),
        };
        let actual = value(name)?;
        if !matches!(actual, 0 | 1) {
            return Err((name.clone(), EvalCause::NonBooleanCondition));
        }
        if actual != expected {
            return Ok(None);
        }
    }
    let fields = emission
        .fields
        .iter()
        .map(|(field, name)| Ok((field.clone(), value(name)?)))
        .collect::<Result<_, _>>()?;
    Ok(Some(ProducedFact {
        fact: emission.fact.clone(),
        fields,
    }))
}

fn value_of(
    expr: &Expr,
    values: &Values,
    inputs: &Inputs,
    computed: &Computed,
) -> Result<i64, EvalCause> {
    let of = |expr: &Expr| value_of(expr, values, inputs, computed);
    match expr {
        Expr::Name(name) => values
            .get(name.as_str())
            .copied()
            .ok_or(EvalCause::MissingProperty),
        Expr::Add(a, b) => of(a)?.checked_add(of(b)?).ok_or(EvalCause::Overflow),
        Expr::Sub(a, b) => of(a)?.checked_sub(of(b)?).ok_or(EvalCause::Overflow),
        Expr::Mul(a, b) => of(a)?.checked_mul(of(b)?).ok_or(EvalCause::Overflow),
        Expr::FloorDiv(a, b) => floor_div(of(a)?, of(b)?),
        Expr::Max(a, b) => Ok(of(a)?.max(of(b)?)),
        Expr::Lookup { table, keys } => {
            let key = keys.iter().map(of).collect::<Result<Vec<_>, _>>()?;
            if let Some(value) = computed(table, &key) {
                return value;
            }
            inputs
                .tables
                .get(table)
                .ok_or(EvalCause::MissingProperty)?
                .get(&key)
                .copied()
                .ok_or(EvalCause::MissingKey)
        }
    }
}

/// Quotient rounded towards minus infinity.
fn floor_div(dividend: i64, divisor: i64) -> Result<i64, EvalCause> {
    if divisor == 0 {
        return Err(EvalCause::DivisionByZero);
    }
    let quotient = dividend.checked_div(divisor).ok_or(EvalCause::Overflow)?;
    if dividend % divisor != 0 && (dividend < 0) != (divisor < 0) {
        Ok(quotient - 1)
    } else {
        Ok(quotient)
    }
}
