//! World time parameters: `k` and the duration of a region tick are world data
//! (`data/monde-reference/parametres/temps.json`), checked by a schema, never
//! command-line options and never constants of the code.

use serde_json::Value;

use crate::error::{Cause, LoadError};
use crate::sources::{Layout, read_json};

/// How server clock time becomes world time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeParameters {
    /// World time runs `k` times faster than server time.
    pub k: u64,
    /// Duration of a region tick, in milliseconds of server clock.
    pub region_tick_ms: u64,
}

/// Reads and checks `temps.json` of `layout`. Both files must exist: there is no default.
pub fn read_time(layout: &Layout) -> Result<TimeParameters, LoadError> {
    let file = layout.parameters.join("temps.json");
    let data = read_json(&file)?;
    check_time(layout, &data, &file.display().to_string())
}

/// Checks time parameters already read against the schema of `layout`; `file` names their
/// origin in errors.
pub fn check_time(layout: &Layout, data: &Value, file: &str) -> Result<TimeParameters, LoadError> {
    let schema = read_json(&layout.parameter_schemas.join("temps.schema.json"))?;
    let validator =
        jsonschema::draft202012::new(&schema).map_err(|_| LoadError::new(Cause::SchemaInvalid))?;
    if let Some(e) = validator.iter_errors(data).next() {
        let path = e.instance_path().to_string();
        let col = path.trim_start_matches('/');
        return Err(LoadError::at(
            Cause::SchemaViolation,
            file,
            None,
            (!col.is_empty()).then_some(col),
        ));
    }
    for key in ["statut", "source"] {
        if data.get(key).is_none() {
            return Err(LoadError::at(
                Cause::ValueWithoutStatusOrSource,
                file,
                None,
                Some(key),
            ));
        }
    }
    let number = |key: &str| {
        data[key]
            .as_u64()
            .ok_or_else(|| LoadError::at(Cause::FactMalformed, file, None, Some(key)))
    };
    Ok(TimeParameters {
        k: number("k")?,
        region_tick_ms: number("duree_tick_region_ms")?,
    })
}
