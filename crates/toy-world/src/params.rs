// PROVISIONAL(toy-world): test parameters read from data ; exit: gate G1 passed (see PROVISIONAL.md).
use serde::Deserialize;

/// Parameters of a toy-world run, read from JSON data under `tests/toy-world/`
/// (decision D6): never hard-coded in the engine.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Params {
    pub seed: u64,
    /// Number of regions, identified 1..=regions.
    pub regions: u64,
    pub holders_per_region: u64,
    /// Initial balance of each holder, for each unit.
    pub initial_balance: u64,
    /// Probability (ppm) that a holder is active in a tick.
    pub activity_ppm: u64,
    /// Probabilities (ppm) of the actions of an active holder; the rest does nothing.
    pub transfer_ppm: u64,
    pub create_ppm: u64,
    pub destroy_ppm: u64,
    /// Largest amount of a creation.
    pub max_create: u64,
    pub tick_duration_ms: u64,
    /// Ticks run after the genesis tick (tick 0).
    pub ticks: u64,
    /// A snapshot is taken every this many ticks, and at the last tick.
    pub checkpoint_every: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamsError {
    Json(String),
    Invalid(&'static str),
}

impl Params {
    pub fn from_json(text: &str) -> Result<Params, ParamsError> {
        let params: Params =
            serde_json::from_str(text).map_err(|e| ParamsError::Json(e.to_string()))?;
        params.validate()?;
        Ok(params)
    }

    pub fn validate(&self) -> Result<(), ParamsError> {
        let ppm = 1_000_000;
        if self.regions == 0 || self.regions >= 1 << 31 {
            return Err(ParamsError::Invalid("regions out of range"));
        }
        if self.holders_per_region == 0 || self.holders_per_region >= 1 << 31 {
            return Err(ParamsError::Invalid("holders_per_region out of range"));
        }
        if self.activity_ppm > ppm {
            return Err(ParamsError::Invalid("activity_ppm above 1000000"));
        }
        let total = self
            .transfer_ppm
            .checked_add(self.create_ppm)
            .and_then(|t| t.checked_add(self.destroy_ppm));
        if total.is_none_or(|t| t > ppm) {
            return Err(ParamsError::Invalid("action probabilities above 1000000"));
        }
        if self.max_create == 0 {
            return Err(ParamsError::Invalid("max_create is zero"));
        }
        if self.tick_duration_ms == 0 {
            return Err(ParamsError::Invalid("tick_duration_ms is zero"));
        }
        if self.checkpoint_every == 0 {
            return Err(ParamsError::Invalid("checkpoint_every is zero"));
        }
        Ok(())
    }
}
