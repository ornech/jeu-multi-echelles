//! Raw-ore production of a mine on an asteroid (`production_mine.feature`).
//!
//! Pure and deterministic: integers only (grams, milliseconds, lots), no
//! clock, no randomness. Every value comes from the definition facts of the
//! log, through [`MineSpec`]; nothing of the world is written here. Failures
//! (the draw of a breakdown) are not in this module yet: a breakdown is
//! entered by the caller with [`MineState::break_down`].

use crate::catalog::Catalog;
use crate::kernel::Kernel;

const MS_PER_HOUR: u128 = 3_600_000;
const HOURS_PER_DAY: u64 = 24;

/// What the catalogue says about one mine on one asteroid, in integers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MineSpec {
    pub reserve_g: u64,
    pub yield_g_per_h: u64,
    pub base_mtbf_ms: u64,
    pub reliability_factor: u64,
    pub repair_ms: u64,
    pub parts_per_repair: u64,
    pub stock_days: u64,
    pub initial_parts_lots: u64,
}

impl MineSpec {
    /// Maximal stock: `stock_days` of production at full yield, in grams.
    pub fn stock_capacity_g(&self) -> u64 {
        self.stock_days * HOURS_PER_DAY * self.yield_g_per_h
    }

    /// Mean time between failures of the drill, in ms: the base value
    /// multiplied by the reliability factor.
    pub fn mtbf_ms(&self) -> u64 {
        self.base_mtbf_ms * self.reliability_factor
    }
}

/// State of the drill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrillStatus {
    Working,
    /// Stopped because the stock is full.
    StoppedStockFull,
    /// Stopped because the asteroid reserve is exhausted.
    StoppedReserveExhausted,
    /// Broken; `repair_elapsed_ms` of repair time have gone by.
    Broken {
        repair_elapsed_ms: u64,
    },
}

/// Why a step of the simulation was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MineError {
    NegativeDuration,
}

/// State of one mine. Conservation: the initial reserve equals
/// `reserve_g + stock_g + shipped_g` at all times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MineState {
    pub reserve_g: u64,
    pub stock_g: u64,
    pub shipped_g: u64,
    pub parts_lots: u64,
    pub drill: DrillStatus,
    /// Grams·ms not yet converted to whole grams (yield × time / 3 600 000).
    remainder: u128,
}

impl MineState {
    /// A mine at start: full reserve, empty stock, working drill, parts of the
    /// provisional source.
    pub fn new(spec: &MineSpec) -> MineState {
        MineState {
            reserve_g: spec.reserve_g,
            stock_g: 0,
            shipped_g: 0,
            parts_lots: spec.initial_parts_lots,
            drill: DrillStatus::Working,
            remainder: 0,
        }
    }

    /// The drill breaks down (the breakdown itself is decided elsewhere).
    pub fn break_down(&mut self) {
        self.drill = DrillStatus::Broken {
            repair_elapsed_ms: 0,
        };
    }

    /// Lets `duration_ms` of world time go by.
    pub fn advance(&mut self, spec: &MineSpec, duration_ms: i64) -> Result<(), MineError> {
        let mut left = u64::try_from(duration_ms).map_err(|_| MineError::NegativeDuration)?;
        if let DrillStatus::Broken { repair_elapsed_ms } = self.drill {
            let needed = spec.repair_ms - repair_elapsed_ms.min(spec.repair_ms);
            let step = left.min(needed);
            let elapsed = repair_elapsed_ms + step;
            left -= step;
            if elapsed < spec.repair_ms || self.parts_lots < spec.parts_per_repair {
                // No part, no repair: the drill waits, however long.
                self.drill = DrillStatus::Broken {
                    repair_elapsed_ms: elapsed,
                };
                return Ok(());
            }
            self.parts_lots -= spec.parts_per_repair;
            self.drill = DrillStatus::Working;
        }
        self.produce(spec, left);
        Ok(())
    }

    fn produce(&mut self, spec: &MineSpec, duration_ms: u64) {
        if !matches!(
            self.drill,
            DrillStatus::Working | DrillStatus::StoppedStockFull
        ) {
            return;
        }
        let room = spec.stock_capacity_g().saturating_sub(self.stock_g);
        let possible = u128::from(spec.yield_g_per_h) * u128::from(duration_ms) + self.remainder;
        let whole = u64::try_from(possible / MS_PER_HOUR).unwrap_or(u64::MAX);
        let added = whole.min(room).min(self.reserve_g);
        self.stock_g += added;
        self.reserve_g -= added;
        if added < whole || (duration_ms > 0 && room == 0) {
            // Capped: the unproduced part is not carried over.
            self.remainder = 0;
            self.drill = if self.reserve_g == 0 {
                DrillStatus::StoppedReserveExhausted
            } else {
                DrillStatus::StoppedStockFull
            };
        } else {
            self.remainder = possible % MS_PER_HOUR;
            self.drill = DrillStatus::Working;
        }
    }
}

impl Kernel {
    /// The specification of a mine model on an asteroid, with a parts source,
    /// read from the definition facts of the log.
    pub fn mine_spec(
        &self,
        mine_model: &str,
        asteroid: &str,
        parts_source: &str,
    ) -> Option<MineSpec> {
        let catalog = Catalog::from_log(self.fact_log());
        let mine = catalog.mine_model(mine_model)?;
        let drill = catalog.drill_model(&mine.drill_model)?;
        Some(MineSpec {
            reserve_g: catalog.asteroid(asteroid)?.reserve_g,
            yield_g_per_h: drill.yield_g_per_h,
            base_mtbf_ms: drill.base_mtbf_ms,
            reliability_factor: drill.reliability_factor,
            repair_ms: drill.repair_ms,
            parts_per_repair: drill.parts_per_repair,
            stock_days: mine.stock_days,
            initial_parts_lots: catalog.parts_source(parts_source)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Arbitrary round numbers for the arithmetic only; the world values are
    // in the catalogue, not here.
    fn spec() -> MineSpec {
        MineSpec {
            reserve_g: 1_000_000,
            yield_g_per_h: 100,
            base_mtbf_ms: 10,
            reliability_factor: 3,
            repair_ms: 1_000,
            parts_per_repair: 2,
            stock_days: 1,
            initial_parts_lots: 4,
        }
    }

    fn conserved(spec: &MineSpec, s: &MineState) -> bool {
        s.reserve_g + s.stock_g + s.shipped_g == spec.reserve_g
    }

    #[test]
    fn production_follows_the_yield_and_conserves_the_reserve() {
        let spec = spec();
        let mut s = MineState::new(&spec);
        s.advance(&spec, 3_600_000).unwrap();
        assert_eq!(s.stock_g, 100);
        assert!(conserved(&spec, &s));
    }

    #[test]
    fn splitting_the_time_changes_nothing() {
        let spec = spec();
        let mut whole = MineState::new(&spec);
        whole.advance(&spec, 10_000_000).unwrap();
        let mut parts = MineState::new(&spec);
        for _ in 0..1000 {
            parts.advance(&spec, 10_000).unwrap();
        }
        assert_eq!(whole.stock_g, parts.stock_g);
    }

    #[test]
    fn full_stock_stops_the_drill_and_adds_nothing() {
        let spec = spec();
        let mut s = MineState::new(&spec);
        s.advance(&spec, 48 * 3_600_000).unwrap();
        assert_eq!(s.stock_g, spec.stock_capacity_g());
        assert_eq!(s.drill, DrillStatus::StoppedStockFull);
        s.advance(&spec, 3_600_000).unwrap();
        assert_eq!(s.stock_g, spec.stock_capacity_g());
        assert!(conserved(&spec, &s));
    }

    #[test]
    fn repair_takes_its_time_and_consumes_parts() {
        let spec = spec();
        let mut s = MineState::new(&spec);
        s.break_down();
        s.advance(&spec, 999).unwrap();
        assert!(matches!(s.drill, DrillStatus::Broken { .. }));
        s.advance(&spec, 1).unwrap();
        assert_eq!(s.drill, DrillStatus::Working);
        assert_eq!(s.parts_lots, 2);
    }

    #[test]
    fn no_part_no_repair() {
        let mut spec = spec();
        spec.initial_parts_lots = 1;
        let mut s = MineState::new(&spec);
        s.break_down();
        s.advance(&spec, 10_000_000).unwrap();
        assert!(matches!(s.drill, DrillStatus::Broken { .. }));
        assert_eq!(s.parts_lots, 1);
        assert_eq!(s.stock_g, 0);
    }

    #[test]
    fn the_reserve_is_finite() {
        let mut spec = spec();
        spec.reserve_g = 50;
        spec.stock_days = 10;
        let mut s = MineState::new(&spec);
        s.advance(&spec, 24 * 3_600_000).unwrap();
        assert_eq!(s.stock_g, 50);
        assert_eq!(s.drill, DrillStatus::StoppedReserveExhausted);
        assert!(conserved(&spec, &s));
    }

    #[test]
    fn negative_duration_is_refused() {
        let spec = spec();
        let mut s = MineState::new(&spec);
        assert_eq!(s.advance(&spec, -1), Err(MineError::NegativeDuration));
    }

    #[test]
    fn mtbf_is_base_times_factor() {
        assert_eq!(spec().mtbf_ms(), 30);
    }

    #[test]
    fn same_inputs_same_result() {
        let spec = spec();
        let run = || {
            let mut s = MineState::new(&spec);
            s.advance(&spec, 7_777_777).unwrap();
            s.break_down();
            s.advance(&spec, 5_000).unwrap();
            s
        };
        assert_eq!(run(), run());
    }
}
