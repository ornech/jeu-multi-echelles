// PROVISIONAL(toy-world): re-does the x-emitters / x-kinds check the toy journal bypasses ; exit: the world returns to the kernel journal (see PROVISIONAL.md).
use crate::payload::ToyPayload;
use kernel::Payload;

const SCHEMAS: [(&str, &str); 3] = [
    (
        "toy.transferred",
        include_str!("../../../schemas/toy/toy.transferred.v1.schema.json"),
    ),
    (
        "toy.created",
        include_str!("../../../schemas/toy/toy.created.v1.schema.json"),
    ),
    (
        "toy.destroyed",
        include_str!("../../../schemas/toy/toy.destroyed.v1.schema.json"),
    ),
];
const CHECKPOINT_SCHEMA: &str =
    include_str!("../../../schemas/facts/region.checkpointed.v1.schema.json");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthorizationError {
    /// No schema for this fact type.
    UnknownType,
    /// The emitter is not in the `x-emitters` of the schema.
    EmitterNotAllowed,
    /// The kind of the payload is not in the `x-kinds` of the schema.
    KindNotAllowed,
}

struct Rule {
    fact_type: &'static str,
    emitters: Vec<String>,
    kinds: Vec<String>,
}

/// The authorizations read from the schemas (`x-emitters`, `x-kinds`).
pub struct Authorization {
    rules: Vec<Rule>,
}

fn strings(value: &serde_json::Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

impl Default for Authorization {
    fn default() -> Self {
        Authorization::from_schemas()
    }
}

impl Authorization {
    pub fn from_schemas() -> Authorization {
        let mut rules = Vec::new();
        let all = SCHEMAS
            .iter()
            .copied()
            .chain([("region.checkpointed", CHECKPOINT_SCHEMA)]);
        for (fact_type, text) in all {
            let value: serde_json::Value =
                serde_json::from_str(text).expect("embedded schema is valid JSON");
            rules.push(Rule {
                fact_type,
                emitters: strings(&value, "x-emitters"),
                kinds: strings(&value, "x-kinds"),
            });
        }
        Authorization { rules }
    }

    /// Checks that `emitter` may write this payload, with its kind.
    pub fn check(&self, payload: &ToyPayload, emitter: &str) -> Result<(), AuthorizationError> {
        let rule = self
            .rules
            .iter()
            .find(|r| r.fact_type == payload.fact_type())
            .ok_or(AuthorizationError::UnknownType)?;
        if !rule.emitters.iter().any(|e| e == emitter) {
            return Err(AuthorizationError::EmitterNotAllowed);
        }
        if !rule.kinds.iter().any(|k| k == payload.kind().as_str()) {
            return Err(AuthorizationError::KindNotAllowed);
        }
        Ok(())
    }
}
