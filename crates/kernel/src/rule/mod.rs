//! A rule as data, and its pure evaluation (specs/noyau/chargeur-de-regles.md, sections 3, 4
//! and 6). Reading rule files belongs to the `rule_loader` crate, outside the kernel.

mod admission;
mod eval;
mod expr;
mod facts;
mod rulebook;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

pub use admission::{AdmissionCause, AdmissionError, AdmissionNotice, admit};
pub use eval::{EvalCause, EvalError, EvalSite, Evaluation, Inputs, ProducedFact, evaluate};
pub use expr::{Expr, ExprError, is_name, parse_expr};
pub use facts::{DeclaredFact, Emitter, FactTypeDefinition, FieldKind, VariableBinding};
pub use rulebook::{RuleProduction, Rulebook};

/// A fact type cited with its version, written `name@version` in a rule file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TypeRef {
    pub name: String,
    pub version: u32,
}

/// Content of the `rule.defined` fact. Lists keep the order of the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleDefinition {
    pub key: String,
    pub version: u64,
    pub entry_tick: u64,
    pub rule_type: RuleType,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    pub consumes: Vec<TypeRef>,
    /// The consumed type whose recording applies the rule.
    pub trigger: TypeRef,
    pub source: Source,
    pub parameters: Vec<Parameter>,
    pub steps: Vec<Step>,
    pub emissions: Vec<Emission>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleType {
    Dynamic,
    Consequence,
    Information,
    ActorDecision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    pub key: String,
    pub page: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parameter {
    pub name: String,
    pub value: i64,
    pub unit: String,
    pub status: String,
    pub provisional: bool,
    pub replaced_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step {
    pub name: String,
    pub expr: Expr,
}

/// One fact the rule may produce.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Emission {
    pub fact: TypeRef,
    /// Field of the fact, then the step or read property that gives its value.
    pub fields: BTreeMap<String, String>,
    /// Absent: the fact is always produced.
    pub condition: Option<Condition>,
}

/// The named value must be 0 or 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    When(String),
    Unless(String),
}
