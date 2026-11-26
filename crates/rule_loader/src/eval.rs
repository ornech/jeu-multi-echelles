//! Pure evaluation of a rule on 64-bit signed integers (specification, section 4).

use std::collections::BTreeMap;

use crate::expr::Expr;
use crate::load::RuleDefinition;

/// Values read from the world for one evaluation.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub properties: BTreeMap<String, i64>,
    /// Table name, then key, then value.
    pub tables: BTreeMap<String, BTreeMap<Vec<i64>, i64>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalCause {
    DivisionByZero,
    Overflow,
    MissingKey,
    MissingProperty,
}

impl EvalCause {
    /// Error code of the specification, section 4.
    pub fn code(self) -> &'static str {
        match self {
            Self::DivisionByZero => "division_par_zero",
            Self::Overflow => "depassement",
            Self::MissingKey => "cle_absente",
            Self::MissingProperty => "propriete_absente",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalError {
    pub rule: String,
    pub version: u64,
    pub step: String,
    pub cause: EvalCause,
}

/// Evaluates every step in order. Returns each step with its value; the first error stops all.
pub fn evaluate(rule: &RuleDefinition, inputs: &Inputs) -> Result<Vec<(String, i64)>, EvalError> {
    // Names are disjoint (checked at load): one map holds properties, parameters and steps.
    let mut values: BTreeMap<&str, i64> = rule
        .reads
        .iter()
        .filter_map(|name| Some((name.as_str(), *inputs.properties.get(name)?)))
        .collect();
    values.extend(
        rule.parameters
            .iter()
            .map(|parameter| (parameter.name.as_str(), parameter.value)),
    );
    let mut results = Vec::with_capacity(rule.steps.len());
    for step in &rule.steps {
        let value = value_of(&step.expr, &values, inputs).map_err(|cause| EvalError {
            rule: rule.key.clone(),
            version: rule.version,
            step: step.name.clone(),
            cause,
        })?;
        values.insert(&step.name, value);
        results.push((step.name.clone(), value));
    }
    Ok(results)
}

fn value_of(expr: &Expr, values: &BTreeMap<&str, i64>, inputs: &Inputs) -> Result<i64, EvalCause> {
    let of = |expr: &Expr| value_of(expr, values, inputs);
    match expr {
        Expr::Name(name) => values
            .get(name.as_str())
            .copied()
            .ok_or(EvalCause::MissingProperty),
        Expr::Add(a, b) => of(a)?.checked_add(of(b)?).ok_or(EvalCause::Overflow),
        Expr::Sub(a, b) => of(a)?.checked_sub(of(b)?).ok_or(EvalCause::Overflow),
        Expr::Mul(a, b) => of(a)?.checked_mul(of(b)?).ok_or(EvalCause::Overflow),
        Expr::FloorDiv(a, b) => floor_div(of(a)?, of(b)?),
        Expr::Lookup { table, keys } => {
            let key = keys.iter().map(of).collect::<Result<Vec<_>, _>>()?;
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
