//! Temporal regimes: decay with a half-life, read-time evaluation, and accumulation
//! (`specs/noyau/regimes-temporels.md`). Integer arithmetic only: no float, no clock, no
//! randomness. A decay is evaluated only when read; a read writes nothing.

use super::WorldTime;

/// Largest magnitude of a decay anchor value, `2^40` (spec §5, RT-I7).
pub const DECAY_VALUE_MAX: i64 = 1 << 40;

/// `c_j = 2^(-2^(-j))` for `j = 1..=48`, in fixed point Q0.64, rounded to nearest. Mathematical
/// constants (generated with 120-digit decimal arithmetic), not world data.
pub const DECAY_TABLE: [u64; 48] = [
    0xB504F333F9DE6484,
    0xD744FCCAD69D6AF4,
    0xEAC0C6E7DD24392F,
    0xF5257D152486CC2C,
    0xFA83B2DB722A033A,
    0xFD3E0C0CF486C175,
    0xFE9E115C7B8F884C,
    0xFF4ECB59511EC8A5,
    0xFFA756521C8DAED2,
    0xFFD3A751C0F7E10C,
    0xFFE9D2B2F7DB2756,
    0xFFF4E91BFF1B8C3E,
    0xFFFA747EA0040664,
    0xFFFD3A3B7814EB54,
    0xFFFE9D1CC60DDAB1,
    0xFFFF4E8E25879BFA,
    0xFFFFA7470363F451,
    0xFFFFD3A37DDA0313,
    0xFFFFE9D1BDF703AF,
    0xFFFFF4E8DEBE025E,
    0xFFFFFA746F4FA150,
    0xFFFFFD3A37A3F8B0,
    0xFFFFFE9D1BD1065A,
    0xFFFFFF4E8DE845AE,
    0xFFFFFFA746F41377,
    0xFFFFFFD3A37A05E4,
    0xFFFFFFE9D1BD01FC,
    0xFFFFFFF4E8DE80C0,
    0xFFFFFFFA746F4051,
    0xFFFFFFFD3A37A025,
    0xFFFFFFFE9D1BD011,
    0xFFFFFFFF4E8DE808,
    0xFFFFFFFFA746F404,
    0xFFFFFFFFD3A37A02,
    0xFFFFFFFFE9D1BD01,
    0xFFFFFFFFF4E8DE81,
    0xFFFFFFFFFA746F40,
    0xFFFFFFFFFD3A37A0,
    0xFFFFFFFFFE9D1BD0,
    0xFFFFFFFFFF4E8DE8,
    0xFFFFFFFFFFA746F4,
    0xFFFFFFFFFFD3A37A,
    0xFFFFFFFFFFE9D1BD,
    0xFFFFFFFFFFF4E8DF,
    0xFFFFFFFFFFFA746F,
    0xFFFFFFFFFFFD3A38,
    0xFFFFFFFFFFFE9D1C,
    0xFFFFFFFFFFFF4E8E,
];

/// Refusals of the decay computations (RT-I6, RT-I7): never corrected, never truncated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecayError {
    /// A half-life of 0 ms.
    ZeroHalfLife,
    /// An anchor value whose magnitude exceeds [`DECAY_VALUE_MAX`].
    ValueOutOfRange,
    /// A read at an instant before the anchor.
    ReadBeforeAnchor,
    /// An interval or a sum that does not fit in 64 bits.
    Overflow,
}

/// Refusal of an accumulation change: the sum would leave `i64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccumulationError {
    /// The sum does not fit in `i64`.
    Overflow,
}

/// Half-life of a decay, in world milliseconds, at least 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HalfLife(u64);

impl HalfLife {
    /// Refuses a half-life of 0.
    pub fn new(ms: u64) -> Result<HalfLife, DecayError> {
        if ms == 0 {
            Err(DecayError::ZeroHalfLife)
        } else {
            Ok(HalfLife(ms))
        }
    }

    /// The half-life in world milliseconds.
    pub fn ms(self) -> u64 {
        self.0
    }
}

/// Number of decay evaluations performed. Lives outside the state and the state fingerprint
/// (TL-T05): it only lets tests observe that nothing is evaluated without a read.
#[derive(Debug, Default)]
pub struct EvaluationCounter(u64);

impl EvaluationCounter {
    /// A counter at 0.
    pub fn new() -> EvaluationCounter {
        EvaluationCounter(0)
    }

    /// Evaluations counted so far.
    pub fn count(&self) -> u64 {
        self.0
    }
}

/// A decaying variable: the anchor (value, instant) and the half-life. The state never holds a
/// read result (RT-I8); only a fact re-anchors it ([`DecayState::modified`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecayState {
    anchor_value: i64,
    anchor_time: WorldTime,
    half_life: HalfLife,
}

impl DecayState {
    /// Anchors `value` at `at`. Refuses a magnitude above [`DECAY_VALUE_MAX`].
    pub fn new(value: i64, at: WorldTime, half_life: HalfLife) -> Result<DecayState, DecayError> {
        if value.unsigned_abs() > DECAY_VALUE_MAX as u64 {
            return Err(DecayError::ValueOutOfRange);
        }
        Ok(DecayState {
            anchor_value: value,
            anchor_time: at,
            half_life,
        })
    }

    /// The anchor value.
    pub fn anchor_value(&self) -> i64 {
        self.anchor_value
    }

    /// The anchor instant.
    pub fn anchor_time(&self) -> WorldTime {
        self.anchor_time
    }

    /// The half-life.
    pub fn half_life(&self) -> HalfLife {
        self.half_life
    }

    /// The value at `at`, within one unit of the exact value (RT-I4), rounded to nearest with ties
    /// away from zero. Writes nothing: the state is borrowed immutably.
    pub fn value_at(
        &self,
        at: WorldTime,
        counter: &mut EvaluationCounter,
    ) -> Result<i64, DecayError> {
        if at.0 < self.anchor_time.0 {
            return Err(DecayError::ReadBeforeAnchor);
        }
        let delta =
            at.0.checked_sub(self.anchor_time.0)
                .ok_or(DecayError::Overflow)? as u64;
        counter.0 += 1;
        let h = self.half_life.0;
        let (n, r) = (delta / h, delta % h);
        if n >= 64 {
            return Ok(0);
        }
        let f = (u128::from(r) << 48) / u128::from(h);
        // `factor` is Q0.64 held in 128 bits so that 1.0 (= 2^64) is representable.
        let mut factor: u128 = 1 << 64;
        for (index, &c) in DECAY_TABLE.iter().enumerate() {
            if (f >> (47 - index)) & 1 == 1 {
                factor = (factor * u128::from(c)) >> 64;
            }
        }
        let shift = 64 + n as u32;
        let product = u128::from(self.anchor_value.unsigned_abs()) * factor;
        let magnitude = ((product + (1u128 << (shift - 1))) >> shift) as i64;
        Ok(if self.anchor_value < 0 {
            -magnitude
        } else {
            magnitude
        })
    }

    /// The state after a fact varying the variable by `variation` at `at`: new anchor value =
    /// value read at `at` + `variation`, new anchor instant = `at` (RT-I2). Builds a new state.
    pub fn modified(
        &self,
        at: WorldTime,
        variation: i64,
        counter: &mut EvaluationCounter,
    ) -> Result<DecayState, DecayError> {
        let read = self.value_at(at, counter)?;
        let value = read.checked_add(variation).ok_or(DecayError::Overflow)?;
        DecayState::new(value, at, self.half_life)
    }
}

/// A variable that changes only by facts (RT-I3). It has no time input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accumulation(i64);

impl Accumulation {
    /// An accumulation at `value`.
    pub fn new(value: i64) -> Accumulation {
        Accumulation(value)
    }

    /// The current value.
    pub fn value(&self) -> i64 {
        self.0
    }

    /// Applies the variation of a fact. A refused variation changes nothing.
    pub fn apply(&mut self, variation: i64) -> Result<(), AccumulationError> {
        self.0 = self
            .0
            .checked_add(variation)
            .ok_or(AccumulationError::Overflow)?;
        Ok(())
    }
}
