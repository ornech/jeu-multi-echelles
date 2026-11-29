//! Nature of a claim parameter. The registries themselves (categories,
//! claimable types, vessel classes, reasons...) are not here: they are world
//! data, read from definition facts by `catalog.rs`
//! (`docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md`).

use crate::creation::EntityKind;
use serde::{Deserialize, Serialize};

/// Nature of a claim parameter, as the schema of the type claimed states it.
/// Serialized externally tagged: `"text"` or `{"entity": "vessel"}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParamKind {
    /// Entity identifier (JSON integer) of an entity of this kind
    /// (`x-entity-kind` in the schema).
    Entity(EntityKind),
    /// Non-empty text (JSON string, `minLength` 1).
    Text,
}
