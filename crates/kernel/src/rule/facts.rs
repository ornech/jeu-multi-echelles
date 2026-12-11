//! Fact types declared as data, and the facts of those types
//! (specs/noyau/application-des-regles.md, section 3.1).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Serialize, Serializer};

use super::TypeRef;

/// Content of the `fact_type.defined` fact: one version of a type whose facts have flat integer
/// fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FactTypeDefinition {
    pub name: String,
    pub version: u32,
    /// Who may write a fact of this type.
    pub emitters: Vec<Emitter>,
    pub fields: BTreeMap<String, FieldKind>,
    /// Fields a fact of this type may leave out (`x-optional` in its schema).
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub optional: BTreeSet<String>,
    /// Variables the facts of this type bring to rules, by name.
    pub variables: BTreeMap<String, VariableBinding>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Emitter {
    IntentValidator,
    WorldEngine,
    Bubble,
}

/// Rules handle integers only; any other field makes the type unusable by a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    Integer,
    Other,
}

/// Which field of a fact gives a variable. Without keys the variable is a simple value; with
/// keys it is a table, one entry per sequence of key fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VariableBinding {
    pub value: String,
    pub keys: Vec<String>,
}

/// A fact of a declared type. Its type and version name the fact itself; its payload is the
/// fields alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredFact {
    pub fact: TypeRef,
    pub fields: BTreeMap<String, i64>,
}

impl Serialize for DeclaredFact {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.fields.serialize(serializer)
    }
}
