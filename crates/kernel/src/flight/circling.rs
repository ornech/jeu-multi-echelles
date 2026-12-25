//! A powered circle (specs/noyau/rendez-vous.md, section 3.4 ter): where gravity is too weak to
//! hold an orbit, a vessel goes around the one it joined under the thrust of its engines, turned
//! towards the centre, until it leaves or its tank runs dry.

use alloc::string::{String, ToString};
use core::ops::RangeInclusive;

use serde::Serialize;

use super::{
    Around, Burn, Course, Drift, Flight, FlightError, NM_PER_M, TICK_MS, field, time_of, whole,
};
use crate::fact::EntityId;
use crate::ledger::LedgerDirection;
use crate::rule::DeclaredFact;
use crate::space::{OrbitalPoint, Ring, SpaceError};
use crate::trajectory::Motion;

pub(crate) const CIRCLING_PROGRAMMED: &str = "vessel.circling.programmed";
/// The circles a vessel may choose, in metres from the vessel it goes around.
/// CHOIX FICTIF provisoire (specs/noyau/rendez-vous.md, section 4).
const RADII_M: RangeInclusive<i64> = 500..=5_000;
/// The time of a lap, in seconds. CHOIX FICTIF provisoire (the same section).
const LAPS_S: RangeInclusive<i64> = 300..=1_800;
/// Four times the square of pi, in millionths.
const FOUR_PI_SQUARED_E6: i128 = 39_478_418;
const DAY_MS: i64 = 86_400_000;
const FULL_TURN_NDEG: i64 = 360_000_000_000;
/// The scale of the part of the first lap done.
const PART: i128 = 1_000_000_000;

/// A circle under way: what its order fixed. It ends when the tank is dry, at the latest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Circling {
    /// The programming fact, cause of its end.
    pub(super) cause: String,
    pub(super) target: EntityId,
    /// The drift of the vessel joined; the circle keeps to it, even when that vessel leaves.
    pub(super) centre: Drift,
    pub(super) ring: Ring,
    /// The first lap goes from the centre to the circle.
    pub(super) lap_ms: i64,
    pub(super) acceleration_mm_s2: i64,
    limit_mm_s2: i64,
    fuel_flow_g_s: i64,
    pub(super) fuel: i64,
    /// When the tank runs dry.
    pub(super) end_ms: i64,
}

/// The acceleration that holds a circle, in mm/s², rounded up: four pi squared times the radius
/// over the square of the lap.
fn holding_acceleration(radius_m: i64, lap_s: i64) -> i64 {
    let divisor = i128::from(lap_s).pow(2) * 1_000;
    let product = FOUR_PI_SQUARED_E6 * i128::from(radius_m);
    i64::try_from((product + divisor - 1) / divisor).unwrap_or(i64::MAX)
}

impl Circling {
    fn burn(&self) -> Burn {
        Burn {
            acceleration_mm_s2: self.acceleration_mm_s2,
            limit_mm_s2: self.limit_mm_s2,
            fuel_flow_g_s: self.fuel_flow_g_s,
        }
    }

    /// Whole kilograms burned at `time_ms`, rounded up, within the tank.
    pub(super) fn burned(&self, time_ms: i64) -> i64 {
        if time_ms >= self.end_ms {
            return self.fuel;
        }
        let kilograms = self.burn().kilograms(time_ms - self.ring.start_ms);
        i64::try_from(kilograms).map_or(self.fuel, |burned| burned.min(self.fuel))
    }

    /// Where the vessel is and how fast. It leaves the centre and widens its circle over the first
    /// lap, by the part 3u² - 2u³ of its radius when the part u of the lap is done.
    fn motion(&self, time_ms: i64) -> Result<Motion, SpaceError> {
        let time_ms = time_ms.min(self.end_ms);
        let centre = self.centre.motion(time_ms)?;
        let ring = self.ring.motion(time_ms)?;
        let lap = i128::from(self.lap_ms);
        let u = (i128::from(time_ms - self.ring.start_ms) * PART / lap).min(PART);
        let wide = u * u * (3 * PART - 2 * u) / (PART * PART);
        let mut motion = centre;
        for axis in 0..2 {
            motion.position_nm[axis] += ring.position_nm[axis] * wide / PART;
            // A nanometre per millisecond is a micrometre per second.
            let widening = ring.position_nm[axis] * (6 * u * (PART - u) / PART) / (PART * lap);
            let turning = i128::from(ring.velocity_um_s[axis]) * wide / PART;
            motion.velocity_um_s[axis] = i64::try_from(widening + turning)
                .ok()
                .and_then(|own| own.checked_add(motion.velocity_um_s[axis]))
                .ok_or(SpaceError::Overflow)?;
        }
        Ok(motion)
    }

    pub(super) fn at(&self, time_ms: i64) -> Result<OrbitalPoint, FlightError> {
        let at = self.motion(time_ms)?.position_nm;
        Ok(OrbitalPoint {
            x_m: whole(at[0], NM_PER_M)?,
            y_m: whole(at[1], NM_PER_M)?,
        })
    }

    /// The straight line the vessel takes when its thrust stops at `time_ms`.
    pub(super) fn drift_at(&self, time_ms: i64) -> Result<Drift, FlightError> {
        let time_ms = time_ms.min(self.end_ms);
        Drift::along(self.centre.from, time_ms, &self.motion(time_ms)?)
    }

    /// The tick at which the engine writes that the tank is dry, when it starts at `tick`.
    fn reached_after(&self, tick: u64) -> Option<u64> {
        let reached = u64::try_from((self.end_ms - 1).div_euclid(TICK_MS) + 1).ok()?;
        Some(reached.max(tick.saturating_add(1)))
    }
}

/// The circle of a vessel, as its cockpit shows it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Circle {
    pub(crate) target: EntityId,
    /// Where the centre is when the circle starts, and its velocity in mm/s.
    pub(crate) centre: OrbitalPoint,
    pub(crate) velocity_mm_s: (i64, i64),
    pub(crate) ring: Ring,
    pub(crate) lap_ms: i64,
    pub(crate) acceleration_mm_s2: i64,
    pub(crate) dry_ms: i64,
}

impl Flight {
    /// The circle a fact starts: around the vessel joined, with fuel, at an acceleration the
    /// vessel can hold.
    pub(super) fn plan_circling(
        &self,
        fact: &DeclaredFact,
        around: &Around,
        tick: u64,
        cause: &str,
    ) -> Result<Circling, FlightError> {
        let vessel = Self::vessel(field(fact, "vessel_id")?, around)?;
        if around.catalog.ledger_direction(&self.names()?.burn_reason)
            != Some(LedgerDirection::Destruction)
        {
            return Err(FlightError::UnknownReason);
        }
        let Some(&Course::Alongside { target, drift }) = self.courses.get(&vessel) else {
            return Err(FlightError::NotAlongside);
        };
        let (radius_m, lap_s) = (field(fact, "radius_m")?, field(fact, "lap_s")?);
        if !RADII_M.contains(&radius_m) || !LAPS_S.contains(&lap_s) {
            return Err(FlightError::BadOrbit);
        }
        if self.awaited(vessel) {
            return Err(FlightError::Awaited);
        }
        let burn = self.burn(vessel, holding_acceleration(radius_m, lap_s), around)?;
        let fuel = self.tank(vessel);
        if fuel <= 0 {
            return Err(FlightError::EmptyTank);
        }
        let start_ms = time_of(tick)?;
        let lap_ms = lap_s * 1_000;
        let turn = i128::from(FULL_TURN_NDEG) * i128::from(DAY_MS) / i128::from(lap_ms);
        let turn = i64::try_from(turn).map_err(|_| FlightError::Overflow)?;
        let circling = Circling {
            cause: cause.to_string(),
            target,
            centre: drift,
            ring: Ring {
                start_ms,
                x_m: radius_m,
                y_m: 0,
                radius_m,
                mean_motion_ndeg_per_day: if field(fact, "retrograde")? != 0 {
                    -turn
                } else {
                    turn
                },
            },
            lap_ms,
            acceleration_mm_s2: burn.acceleration_mm_s2,
            limit_mm_s2: burn.limit_mm_s2,
            fuel_flow_g_s: burn.fuel_flow_g_s,
            fuel,
            end_ms: start_ms
                .checked_add(burn.dry_after(fuel))
                .ok_or(FlightError::Overflow)?,
        };
        // What the engine will write is computed now: the deadline never fails.
        circling.drift_at(circling.end_ms)?;
        circling.reached_after(tick).ok_or(FlightError::Overflow)?;
        Ok(circling)
    }

    pub(super) fn start_circling(
        &mut self,
        vessel: EntityId,
        circling: Circling,
        tick: u64,
    ) -> Option<()> {
        let start_ms = circling.ring.start_ms;
        self.due.retain(|&(_, due)| due != vessel);
        self.due.insert((circling.reached_after(tick)?, vessel));
        self.cast_off(&[vessel], start_ms);
        self.since.insert(vessel, start_ms);
        self.courses
            .insert(vessel, Course::Circling(alloc::boxed::Box::new(circling)));
        Some(())
    }

    /// The circle of a vessel under the thrust of its engines; `None` without one.
    pub(crate) fn circle(&self, vessel: EntityId) -> Option<Circle> {
        let Course::Circling(circling) = self.courses.get(&vessel)? else {
            return None;
        };
        let centre = &circling.centre;
        Some(Circle {
            target: circling.target,
            centre: centre.at(circling.ring.start_ms).ok()?,
            velocity_mm_s: (centre.velocity_x_mm_s, centre.velocity_y_mm_s),
            ring: circling.ring,
            lap_ms: circling.lap_ms,
            acceleration_mm_s2: circling.acceleration_mm_s2,
            dry_ms: circling.end_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::holding_acceleration;

    #[test]
    fn the_acceleration_grows_with_the_radius_and_falls_with_the_square_of_the_lap() {
        assert_eq!(holding_acceleration(5_000, 300), 2_194);
        assert_eq!(holding_acceleration(500, 300), 220);
        assert_eq!(holding_acceleration(5_000, 600), 549);
        assert_eq!(holding_acceleration(500, 1_800), 7);
    }
}
