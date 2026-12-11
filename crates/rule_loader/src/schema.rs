//! From the text of a fact type schema to the `FactTypeDefinition` the kernel records
//! (specs/noyau/application-des-regles.md, section 3.1).

use std::collections::{BTreeMap, BTreeSet};

use kernel::{Emitter, FactTypeDefinition, FieldKind, VariableBinding};
use serde_json::{Map, Value};

use crate::{LoadCause, LoadError};

/// Loads one schema of `schemas/facts/`: name and version from its identifier, authorized
/// emitters from `x-emitters`, brought variables from `x-variables`.
pub fn load_fact_type(text: &str) -> Result<FactTypeDefinition, LoadError> {
    let schema: Value =
        serde_json::from_str(text).map_err(|_| LoadError::new(LoadCause::InvalidJson))?;
    let schema = object(&schema, "schema")?;
    let (name, version) = name_and_version(string(required(schema, "$id")?, "$id")?)?;
    let emitters = array(required(schema, "x-emitters")?, "x-emitters")?
        .iter()
        .map(emitter)
        .collect::<Result<Vec<_>, _>>()?;
    let fields: BTreeMap<String, FieldKind> =
        object(required(schema, "properties")?, "properties")?
            .iter()
            .map(|(field, property)| (field.clone(), kind(property)))
            .collect();
    let optional: BTreeSet<String> = object(required(schema, "properties")?, "properties")?
        .iter()
        .filter(|(_, property)| property.get("x-optional").and_then(Value::as_bool) == Some(true))
        .map(|(field, _)| field.clone())
        .collect();
    let variables = match schema.get("x-variables") {
        None => BTreeMap::new(),
        Some(declared) => object(declared, "x-variables")?
            .iter()
            .map(|(variable, binding)| Ok((variable.clone(), binding_of(binding, &fields)?)))
            .collect::<Result<_, LoadError>>()?,
    };
    Ok(FactTypeDefinition {
        name,
        version,
        emitters,
        fields,
        optional,
        variables,
    })
}

/// `schemas/facts/<name>.v<version>.schema.json`.
fn name_and_version(id: &str) -> Result<(String, u32), LoadError> {
    id.strip_prefix("schemas/facts/")
        .and_then(|file| file.strip_suffix(".schema.json"))
        .and_then(|stem| stem.rsplit_once(".v"))
        .filter(|(name, _)| !name.is_empty())
        .and_then(|(name, version)| Some((name.to_owned(), version.parse().ok()?)))
        .ok_or_else(|| LoadError::about(LoadCause::InvalidField, "$id"))
}

fn emitter(value: &Value) -> Result<Emitter, LoadError> {
    match string(value, "x-emitters")? {
        "intent-validator" => Ok(Emitter::IntentValidator),
        "world-engine" => Ok(Emitter::WorldEngine),
        "bubble" => Ok(Emitter::Bubble),
        _ => Err(LoadError::about(LoadCause::InvalidField, "x-emitters")),
    }
}

/// Rules compute integers only: any other shape is told apart, never converted.
fn kind(property: &Value) -> FieldKind {
    match property.get("type").and_then(Value::as_str) {
        Some("integer") => FieldKind::Integer,
        _ => FieldKind::Other,
    }
}

/// The field of the fact that gives the value of a variable, and the fields that index it.
fn binding_of(
    declared: &Value,
    fields: &BTreeMap<String, FieldKind>,
) -> Result<VariableBinding, LoadError> {
    let declared = object(declared, "x-variables")?;
    let field_name = |value: &Value| {
        let name = string(value, "x-variables")?;
        if fields.contains_key(name) {
            Ok(name.to_owned())
        } else {
            Err(LoadError::about(LoadCause::InvalidField, name))
        }
    };
    let value = field_name(required(declared, "value")?)?;
    let keys = match declared.get("keys") {
        None => Vec::new(),
        Some(keys) => array(keys, "x-variables")?
            .iter()
            .map(field_name)
            .collect::<Result<_, _>>()?,
    };
    Ok(VariableBinding { value, keys })
}

fn required<'a>(object: &'a Map<String, Value>, field: &str) -> Result<&'a Value, LoadError> {
    object
        .get(field)
        .ok_or_else(|| LoadError::about(LoadCause::MissingField, field))
}

fn object<'a>(value: &'a Value, field: &str) -> Result<&'a Map<String, Value>, LoadError> {
    value
        .as_object()
        .ok_or_else(|| LoadError::about(LoadCause::InvalidField, field))
}

fn array<'a>(value: &'a Value, field: &str) -> Result<&'a Vec<Value>, LoadError> {
    value
        .as_array()
        .ok_or_else(|| LoadError::about(LoadCause::InvalidField, field))
}

fn string<'a>(value: &'a Value, field: &str) -> Result<&'a str, LoadError> {
    value
        .as_str()
        .ok_or_else(|| LoadError::about(LoadCause::InvalidField, field))
}
