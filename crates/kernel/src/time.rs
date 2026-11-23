//! Logical time of the world (`specs/noyau/temps-logique-et-ticks.md`).
//!
//! Integers only, no system clock: the caller says how many ticks to run.
//! World time is signed 64-bit milliseconds (0 = world creation). A region
//! tick is world time divided by the tick duration (TL-I3), never a separate
//! counter. A bubble tick counts the ticks the bubble has run since 0
//! (TL-I2). Every overflow is refused, never wrapped or truncated. The
//! temporal regimes (dissipation, accumulation, amplification) and the
//! lookahead between regions are not here yet.

/// Why a time operation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeError {
    /// A tick duration of 0 ms (or above `i64::MAX`) is meaningless.
    InvalidTickDuration,
    /// World time before creation has no region tick.
    NegativeTime,
    /// The result does not fit in 64 bits.
    Overflow,
}

/// Duration of one tick, in world milliseconds; at least 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickDuration(i64);

impl TickDuration {
    /// Region default (data may override it).
    pub const REGION_DEFAULT_MS: u64 = 60_000;
    /// Bubble default (fixed at the opening of the bubble).
    pub const BUBBLE_DEFAULT_MS: u64 = 1_000;

    pub fn new(ms: u64) -> Result<TickDuration, TimeError> {
        match i64::try_from(ms) {
            Ok(v) if v > 0 => Ok(TickDuration(v)),
            _ => Err(TimeError::InvalidTickDuration),
        }
    }

    pub fn ms(self) -> i64 {
        self.0
    }
}

/// World time in milliseconds; 0 is the creation of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct WorldTime(pub i64);

/// Region tick of a world time: integer division (TL-I3).
pub fn region_tick(time: WorldTime, duration: TickDuration) -> Result<u64, TimeError> {
    if time.0 < 0 {
        return Err(TimeError::NegativeTime);
    }
    Ok((time.0 / duration.0) as u64)
}

/// Converts a real duration into a world advance, `k` world seconds per real
/// second (`k` is read from data, never a constant of the kernel). Exact, in
/// 128 bits; refused if the result exceeds 64 bits signed.
pub fn real_to_world_ms(real_ms: u64, k: u64) -> Result<i64, TimeError> {
    let world = u128::from(real_ms) * u128::from(k);
    i64::try_from(world).map_err(|_| TimeError::Overflow)
}

/// Clock of a region: world time only moves forward (TL-I1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionClock {
    time: WorldTime,
    duration: TickDuration,
}

impl RegionClock {
    /// A region at world creation.
    pub fn new(duration: TickDuration) -> RegionClock {
        RegionClock {
            time: WorldTime(0),
            duration,
        }
    }

    pub fn time(&self) -> WorldTime {
        self.time
    }

    pub fn tick(&self) -> u64 {
        // The time is never negative here: it starts at 0 and only grows.
        (self.time.0 / self.duration.0) as u64
    }

    /// Runs `ticks` ticks; 0 is accepted and changes nothing. On overflow the
    /// clock is left unchanged.
    pub fn advance(&mut self, ticks: u64) -> Result<(), TimeError> {
        let ms = i128::from(ticks) * i128::from(self.duration.0);
        let next = i64::try_from(i128::from(self.time.0) + ms).map_err(|_| TimeError::Overflow)?;
        self.time = WorldTime(next);
        Ok(())
    }
}

/// Clock of a bubble: counts the ticks it has run, from 0 (TL-I2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BubbleClock {
    tick: u64,
    duration: TickDuration,
}

impl BubbleClock {
    pub fn open(duration: TickDuration) -> BubbleClock {
        BubbleClock { tick: 0, duration }
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn duration(&self) -> TickDuration {
        self.duration
    }

    pub fn advance(&mut self, ticks: u64) -> Result<(), TimeError> {
        self.tick = self.tick.checked_add(ticks).ok_or(TimeError::Overflow)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::philox4x64_10;

    /// Reproducible pseudo-random samples (no global generator).
    fn sample(seed: u64, i: u64) -> u64 {
        philox4x64_10([i, 0, 0, 0], [seed, 0])[0]
    }

    fn region() -> TickDuration {
        TickDuration::new(TickDuration::REGION_DEFAULT_MS).unwrap()
    }

    // TL-T01
    #[test]
    fn region_time_never_decreases() {
        for seed in 0..20 {
            let mut c = RegionClock::new(region());
            let mut previous = c.time();
            for i in 0..200 {
                c.advance(sample(seed, i) % 1_000).unwrap();
                assert!(c.time() >= previous);
                previous = c.time();
            }
        }
    }

    // TL-T11
    #[test]
    fn region_tick_is_the_integer_division() {
        for i in 0..10_000 {
            let t = (sample(1, i) >> 2) as i64;
            assert_eq!(
                region_tick(WorldTime(t), region()).unwrap(),
                (t / 60_000) as u64
            );
            let other = TickDuration::new(1_000).unwrap();
            assert_eq!(
                region_tick(WorldTime(t), other).unwrap(),
                (t / 1_000) as u64
            );
        }
    }

    #[test]
    fn clock_tick_equals_the_division_of_its_time() {
        let mut c = RegionClock::new(region());
        c.advance(7).unwrap();
        assert_eq!(c.time(), WorldTime(420_000));
        assert_eq!(c.tick(), 7);
        assert_eq!(region_tick(c.time(), region()), Ok(7));
    }

    // TL-T10
    #[test]
    fn real_duration_converts_with_k_read_from_data() {
        for i in 0..1_000 {
            let real_ms = sample(2, i) % 10_000_000;
            assert_eq!(
                real_to_world_ms(real_ms, 24).unwrap(),
                (real_ms * 24) as i64
            );
        }
        assert_eq!(real_to_world_ms(1_000, 1).unwrap(), 1_000);
    }

    #[test]
    fn conversion_overflow_is_refused() {
        assert_eq!(real_to_world_ms(u64::MAX, 24), Err(TimeError::Overflow));
    }

    #[test]
    fn zero_advance_changes_nothing() {
        let mut c = RegionClock::new(region());
        c.advance(5).unwrap();
        let before = c;
        c.advance(0).unwrap();
        assert_eq!(c, before);
    }

    #[test]
    fn ten_years_in_one_advance_is_exact() {
        let ms_per_year: u64 = 365 * 24 * 3_600_000;
        let ticks = 10 * ms_per_year / 60_000;
        let mut c = RegionClock::new(region());
        c.advance(ticks).unwrap();
        assert_eq!(c.time(), WorldTime((10 * ms_per_year) as i64));
        assert_eq!(c.tick(), ticks);
    }

    #[test]
    fn region_overflow_is_refused_and_leaves_the_clock_unchanged() {
        let mut c = RegionClock::new(region());
        c.advance(3).unwrap();
        let before = c;
        assert_eq!(c.advance(u64::MAX), Err(TimeError::Overflow));
        assert_eq!(c, before);
        let mut edge = RegionClock::new(TickDuration::new(1).unwrap());
        edge.advance(i64::MAX as u64).unwrap();
        assert_eq!(edge.advance(1), Err(TimeError::Overflow));
    }

    #[test]
    fn invalid_durations_and_negative_time_are_refused() {
        assert_eq!(TickDuration::new(0), Err(TimeError::InvalidTickDuration));
        assert_eq!(
            TickDuration::new(u64::MAX),
            Err(TimeError::InvalidTickDuration)
        );
        assert_eq!(
            region_tick(WorldTime(-1), region()),
            Err(TimeError::NegativeTime)
        );
    }

    // TL-I2
    #[test]
    fn bubble_starts_at_zero_and_counts_only_its_own_ticks() {
        let d = TickDuration::new(TickDuration::BUBBLE_DEFAULT_MS).unwrap();
        let mut a = BubbleClock::open(d);
        let mut b = BubbleClock::open(d);
        assert_eq!((a.tick(), b.tick()), (0, 0));
        a.advance(10).unwrap();
        assert_eq!((a.tick(), b.tick()), (10, 0));
        b.advance(10).unwrap();
        assert_eq!(a, b);
        a.advance(0).unwrap();
        assert_eq!(a.tick(), 10);
    }

    #[test]
    fn bubble_overflow_is_refused() {
        let mut b = BubbleClock::open(TickDuration::new(1_000).unwrap());
        b.advance(u64::MAX).unwrap();
        assert_eq!(b.advance(1), Err(TimeError::Overflow));
        assert_eq!(b.tick(), u64::MAX);
    }

    #[test]
    fn same_inputs_same_times() {
        let run = || {
            let mut c = RegionClock::new(region());
            for i in 0..100 {
                c.advance(sample(3, i) % 500).unwrap();
            }
            c
        };
        assert_eq!(run(), run());
    }
}
