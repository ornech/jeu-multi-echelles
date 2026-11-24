//! PROVISIONAL(g1-storage): the storage profile, read from data and validated (BS-T09) ;
//! exit: accepted decision on the durable FactLog schema.
use crate::grid::{GridSpec, MIN_REPETITIONS};
use serde_json::Value;
use std::fmt;
use toy_world::Params;

const MARK: &str = "PROVISIONAL(g1-storage)";
/// Fewest regions of the toy world: the grid goes up to 16 parallel regions.
const MIN_REGIONS: u64 = 16;
/// The facts table has 4 columns: a multi-row INSERT needs at least 4 parameters.
const MIN_PARAMETER_LIMIT: u64 = 4;
/// Limit of the protocol (16 bits).
const MAX_PARAMETER_LIMIT: u64 = 65_535;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileError(pub String);

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "profile: {}", self.0)
    }
}

/// Storage of the Docker volume as declared in the profile (plan section 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageDeclared {
    pub disk_type: String,
    pub filesystem: String,
    pub docker_mode: String,
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub name: String,
    pub params: Params,
    pub repetitions: u64,
    pub facts_target: u64,
    pub grid: GridSpec,
    pub copy_format: String,
    pub insert_parameter_limit: u64,
    pub docker_volume: String,
    pub storage_declared: StorageDeclared,
    /// The profile as read, kept for the report.
    pub raw: Value,
}

fn err(text: impl Into<String>) -> ProfileError {
    ProfileError(text.into())
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value, ProfileError> {
    value
        .get(key)
        .ok_or_else(|| err(format!("`{key}` is missing")))
}

fn text(value: &Value, key: &str) -> Result<String, ProfileError> {
    field(value, key)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| err(format!("`{key}` must be a text")))
}

fn number(value: &Value, key: &str) -> Result<u64, ProfileError> {
    field(value, key)?
        .as_u64()
        .ok_or_else(|| err(format!("`{key}` must be a non-negative integer")))
}

impl Profile {
    pub fn from_json(source: &str) -> Result<Profile, ProfileError> {
        let raw: Value = serde_json::from_str(source).map_err(|e| err(format!("not JSON: {e}")))?;
        if !text(&raw, "_provisional")?.contains(MARK) {
            return Err(err(format!("`_provisional` must carry {MARK}")));
        }
        let params = Params::from_json(&field(&raw, "params")?.to_string())
            .map_err(|e| err(format!("`params` refused: {e:?}")))?;
        if params.regions < MIN_REGIONS {
            return Err(err(format!(
                "`params.regions` is {}, {MIN_REGIONS} at least required",
                params.regions
            )));
        }
        let repetitions = number(&raw, "repetitions")?;
        if repetitions < MIN_REPETITIONS as u64 {
            return Err(err(format!(
                "`repetitions` is {repetitions}, {MIN_REPETITIONS} at least required"
            )));
        }
        let facts_target = number(&raw, "facts_target")?;
        if facts_target == 0 {
            return Err(err("`facts_target` must be above zero"));
        }
        let grid = GridSpec::from_json(field(&raw, "grid")?).map_err(|e| err(e.to_string()))?;
        if grid.parallel_regions.iter().any(|n| *n > params.regions) {
            return Err(err(
                "`grid.parallel_regions` holds more regions than `params.regions`",
            ));
        }
        let copy_format = text(&raw, "copy_format")?;
        if copy_format != "binary" {
            return Err(err("`copy_format` must be `binary`"));
        }
        let insert_parameter_limit = number(&raw, "insert_parameter_limit")?;
        if !(MIN_PARAMETER_LIMIT..=MAX_PARAMETER_LIMIT).contains(&insert_parameter_limit) {
            return Err(err(format!(
                "`insert_parameter_limit` must be between {MIN_PARAMETER_LIMIT} and {MAX_PARAMETER_LIMIT}"
            )));
        }
        let declared = field(&raw, "storage_declared")?;
        Ok(Profile {
            name: text(&raw, "name")?,
            params,
            repetitions,
            facts_target,
            grid,
            copy_format,
            insert_parameter_limit,
            docker_volume: text(&raw, "docker_volume")?,
            storage_declared: StorageDeclared {
                disk_type: text(declared, "disk_type")?,
                filesystem: text(declared, "filesystem")?,
                docker_mode: text(declared, "docker_mode")?,
            },
            raw,
        })
    }
}
