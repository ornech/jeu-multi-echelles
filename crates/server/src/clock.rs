//! The server clock, injected. Nothing in the server reads the system time directly, except this file.

use std::time::Instant;

/// A source of monotonic milliseconds. `Send + Sync`: one clock is shared by every connection task.
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// The real clock: milliseconds since the server started, from the monotonic system clock.
pub struct MonotonicClock {
    start: Instant,
}

impl MonotonicClock {
    pub fn new() -> Self {
        MonotonicClock {
            start: Instant::now(),
        }
    }
}

impl Default for MonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for MonotonicClock {
    fn now_ms(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// A fresh monotonic clock whose world-time origin is placed at a saved tick.
pub struct ResumedClock {
    inner: MonotonicClock,
    offset_ms: u64,
}

impl ResumedClock {
    pub fn new(tick: u64, k: u64, region_tick_ms: u64) -> Result<Self, String> {
        if k == 0 {
            return Err("world.time_invalid".to_owned());
        }
        let numerator = u128::from(tick) * u128::from(region_tick_ms);
        let offset = numerator.div_ceil(u128::from(k));
        let offset_ms = u64::try_from(offset).map_err(|_| "world.time_overflow")?;
        Ok(Self {
            inner: MonotonicClock::new(),
            offset_ms,
        })
    }

    /// Resumes a clean stop at its exact simulated time, including the fraction of a business tick.
    pub fn from_world_ms(world_ms: u64, k: u64) -> Result<Self, String> {
        if k == 0 {
            return Err("world.time_invalid".to_owned());
        }
        let offset = u128::from(world_ms).div_ceil(u128::from(k));
        let offset_ms = u64::try_from(offset).map_err(|_| "world.time_overflow")?;
        Ok(Self {
            inner: MonotonicClock::new(),
            offset_ms,
        })
    }
}

impl Clock for ResumedClock {
    fn now_ms(&self) -> u64 {
        self.inner.now_ms().saturating_add(self.offset_ms)
    }
}

/// Wall-clock time of day in UTC to the millisecond (`HH:MM:SS.mmm`), so that a server line can
/// be compared with the client's player traces. Logging only: never read by the simulation.
pub fn utc_time_of_day() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = now.as_secs() % 86_400;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60,
        now.subsec_millis()
    )
}
