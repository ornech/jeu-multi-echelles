//! The free-switch trajectory between two moving places
//! (specs/noyau/trajectoire-a-bascule-libre.md): full thrust in one direction, then from the
//! switch instant in a second one, from the position and velocity of the departure to those of
//! the arrival. Integers only; no value of the world.

use serde::{Serialize, Serializer};

use crate::space::{OrbitalPoint, SpaceError};

/// Fraction bits of the dimensionless terms of section 3.2.
const Q: u32 = 60;
const ONE: i128 = 1 << Q;
/// Fraction bits of an acceleration, in mm/s^2.
const KICK: u32 = 40;
/// Fraction bits kept on a velocity change, in um/s, before it moves a position.
const FINE: u32 = 16;
/// A divisor longer than this is shortened with its dividend: their ratio fits.
const DIVISOR_BITS: u32 = 66;
/// A duration is found by doubling 1 ms at most this many times.
const MAX_DOUBLINGS: u32 = 40;
const NM_PER_M: i128 = 1_000_000_000;

/// Position and velocity of a place at an instant, finer than the queries show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Motion {
    /// (x, y) in nanometres.
    #[serde(serialize_with = "in_two_integers")]
    pub(crate) position_nm: [i128; 2],
    /// (x, y) in micrometres per second.
    pub(crate) velocity_um_s: [i64; 2],
}

/// The canonical form holds no integer above 64 bits: whole metres, then nanometres.
fn in_two_integers<S: Serializer>(value: &[i128; 2], serializer: S) -> Result<S::Ok, S::Error> {
    value
        .map(|nm| {
            (
                nm.div_euclid(NM_PER_M) as i64,
                nm.rem_euclid(NM_PER_M) as i64,
            )
        })
        .serialize(serializer)
}

/// Where the thrust changes direction, and the two thrusts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Split {
    /// Share of the duration flown before the switch, in units of 2^-60.
    share: i128,
    /// Accelerations before and after the switch, in units of 2^-40 mm/s^2.
    first: [i128; 2],
    second: [i128; 2],
}

/// A trajectory: its ends and its duration give all the rest, so they alone are serialized.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Trajectory {
    from: Motion,
    to: Motion,
    pub(crate) duration_ms: i64,
    /// From the departure.
    #[serde(skip)]
    pub(crate) switch_ms: i64,
    #[serde(skip)]
    split: Split,
}

/// `num / den` in units of 2^-60, for `|num| <= den` and a positive `den`.
fn ratio(num: i128, den: i128) -> i128 {
    let excess = (i128::BITS - den.leading_zeros()).saturating_sub(DIVISOR_BITS);
    ((num >> excess) << Q) / (den >> excess)
}

/// The split of a flight of `duration_ms` between two motions, none when the thrust cannot
/// make it in that time.
fn split(
    from: &Motion,
    to: &Motion,
    duration_ms: i64,
    acceleration_mm_s2: i64,
) -> Result<Option<Split>, SpaceError> {
    let duration = i128::from(duration_ms);
    // Velocity gained at full thrust over the whole duration (um/s), and a T^2 (nm).
    let gained = i128::from(acceleration_mm_s2)
        .checked_mul(duration)
        .ok_or(SpaceError::Overflow)?;
    let reach = gained.checked_mul(duration).ok_or(SpaceError::Overflow)?;
    let (mut p, mut q) = ([0; 2], [0; 2]);
    for axis in 0..2 {
        let start = i128::from(from.velocity_um_s[axis]);
        let end = i128::from(to.velocity_um_s[axis]);
        let change = end - start;
        // 2 (r - r0) - (v0 + v) T, in nm.
        let gap = to.position_nm[axis]
            .checked_sub(from.position_nm[axis])
            .and_then(|span| span.checked_mul(2))
            .zip((start + end).checked_mul(duration))
            .and_then(|(twice, coasted)| twice.checked_sub(coasted))
            .ok_or(SpaceError::Overflow)?;
        // A feasible duration has |p| < 1 and |q| <= 1/2.
        if change.unsigned_abs() >= gained.unsigned_abs()
            || gap.unsigned_abs() > reach.unsigned_abs() / 2
        {
            return Ok(None);
        }
        p[axis] = ratio(change, gained);
        q[axis] = ratio(gap, reach);
    }
    let dot = |u: [i128; 2], v: [i128; 2]| u[0] * v[0] + u[1] * v[1];
    let margin = ONE - (dot(p, p) >> Q);
    if margin <= 0 {
        return Ok(None);
    }
    let pq = dot(p, q) >> Q;
    if 4 * (pq * pq + (dot(q, q) >> Q) * margin) > margin * margin {
        return Ok(None);
    }
    let share = (ONE / 2 + (pq << Q) / margin).clamp(0, ONE);
    // a (p + sign q / part), the part being the share of the duration flown under it.
    let thrust = |sign: i128, part: i128| {
        let mut kick = [0; 2];
        for axis in 0..2 {
            let turn = (q[axis] << Q).checked_div(part).unwrap_or(0);
            kick[axis] = p[axis]
                .checked_add(sign * turn)
                .and_then(|unit| unit.checked_mul(i128::from(acceleration_mm_s2)))
                .ok_or(SpaceError::Overflow)?
                >> (Q - KICK);
        }
        Ok::<_, SpaceError>(kick)
    };
    Ok(Some(Split {
        share,
        first: thrust(1, share)?,
        second: thrust(-1, ONE - share)?,
    }))
}

/// The trajectory from `from` to the motion `to` gives for a duration: the duration is
/// feasible and the one a millisecond shorter is not (section 3.2).
pub(crate) fn solve(
    from: Motion,
    to: impl Fn(i64) -> Result<Motion, SpaceError>,
    acceleration_mm_s2: i64,
) -> Result<Trajectory, SpaceError> {
    let tried = |duration_ms: i64| {
        let end = to(duration_ms)?;
        let split = split(&from, &end, duration_ms, acceleration_mm_s2)?;
        Ok::<_, SpaceError>(split.map(|split| (duration_ms, end, split)))
    };
    let (mut short, mut long, mut doublings) = (0, 1, 0);
    let mut found = loop {
        if let Some(found) = tried(long)? {
            break found;
        }
        if doublings == MAX_DOUBLINGS {
            return Err(SpaceError::NotConverged);
        }
        doublings += 1;
        (short, long) = (long, long * 2);
    };
    while found.0 - short > 1 {
        let middle = short + (found.0 - short) / 2;
        match tried(middle)? {
            Some(shorter) => found = shorter,
            None => short = middle,
        }
    }
    let (duration_ms, to, split) = found;
    // A share of at most one, of a duration below 2^41.
    let switch_ms = ((split.share * i128::from(duration_ms) + ONE / 2) >> Q) as i64;
    Ok(Trajectory {
        from,
        to,
        duration_ms,
        switch_ms,
        split,
    })
}

impl Trajectory {
    /// Position in whole metres and velocity as (x, y) in mm/s, `elapsed_ms` after the
    /// departure, within the duration (section 3.3).
    /// The accelerations before and after the switch, as (x, y) in nm/s^2, rounded.
    pub(crate) fn thrusts_nm_s2(&self) -> Result<[(i64, i64); 2], SpaceError> {
        let round = |kick: [i128; 2]| -> Result<(i64, i64), SpaceError> {
            let nm = |value: i128| {
                value
                    .checked_mul(1_000_000)
                    .ok_or(SpaceError::Overflow)
                    .and_then(|value| whole(value, 1 << KICK))
            };
            Ok((nm(kick[0])?, nm(kick[1])?))
        };
        Ok([round(self.split.first)?, round(self.split.second)?])
    }

    /// The velocities at the departure and at the arrival, as (x, y) in um/s.
    pub(crate) fn end_velocities_um_s(&self) -> [(i64, i64); 2] {
        [self.from.velocity_um_s, self.to.velocity_um_s].map(|[x, y]| (x, y))
    }

    pub(crate) fn at(&self, elapsed_ms: i64) -> Result<(OrbitalPoint, (i64, i64)), SpaceError> {
        let elapsed = elapsed_ms.clamp(0, self.duration_ms);
        // Before the switch, from the departure; after it, back from the arrival.
        let early = elapsed < self.duration_ms && elapsed <= self.switch_ms;
        let (end, kick, span) = if early {
            (&self.from, self.split.first, elapsed)
        } else {
            (&self.to, self.split.second, elapsed - self.duration_ms)
        };
        // Negative when counted back from the arrival.
        let span = i128::from(span);
        let (mut position, mut velocity) = ([0i64; 2], [0i64; 2]);
        for axis in 0..2 {
            let speed = i128::from(end.velocity_um_s[axis]);
            // mm/s^2 times ms is um/s; um/s times ms is nm.
            let change = kick[axis].checked_mul(span).ok_or(SpaceError::Overflow)? >> (KICK - FINE);
            let pushed = change.checked_mul(span).ok_or(SpaceError::Overflow)? >> (FINE + 1);
            let nm = speed
                .checked_mul(span)
                .and_then(|coasted| end.position_nm[axis].checked_add(coasted))
                .and_then(|coasted| coasted.checked_add(pushed))
                .ok_or(SpaceError::Overflow)?;
            position[axis] = whole(nm, NM_PER_M)?;
            velocity[axis] = whole(speed + (change >> FINE), 1_000)?;
        }
        let [x_m, y_m] = position;
        Ok((OrbitalPoint { x_m, y_m }, (velocity[0], velocity[1])))
    }
}

/// `value / unit`, to the nearest.
pub(crate) fn whole(value: i128, unit: i128) -> Result<i64, SpaceError> {
    let rounded = value
        .checked_add(unit / 2)
        .ok_or(SpaceError::Overflow)?
        .div_euclid(unit);
    i64::try_from(rounded).map_err(|_| SpaceError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::philox4x64_10;
    use crate::space::orbit_motion;

    /// Radius (m), mean motion (ndeg per day), initial phase (ndeg): the moons of the
    /// control values, then a centre at rest and a far body.
    const ORBITS: [Option<(i64, i64, i64)>; 4] = [
        Some((23_458_413, 285_137_431_840, 197_050_705_314)),
        Some((9_378_562, 1_127_970_594_380, 42_245_105_582)),
        None,
        Some((50_000_000, 100_000_000_000, 0)),
    ];

    /// Reproducible pseudo-random integer from `low` to `high` (no global generator).
    fn between(i: u64, k: u64, low: i64, high: i64) -> i64 {
        let sample = philox4x64_10([i, k, 0, 0], [23, 7])[0];
        let width = u64::try_from(high - low + 1).unwrap();
        low + i64::try_from(sample % width).unwrap()
    }

    /// A departure between two different orbits and an acceleration, drawn.
    fn drawn(i: u64) -> (Motion, impl Fn(i64) -> Result<Motion, SpaceError>, i64) {
        let first = usize::try_from(between(i, 0, 0, 3)).unwrap();
        let second = (first + usize::try_from(between(i, 1, 1, 3)).unwrap()) % 4;
        let departure = between(i, 2, 0, 3_155_760_000_000);
        let acceleration = between(i, 3, 1, 50_000);
        let arrival = move |duration| orbit_motion(ORBITS[second], departure + duration);
        let start = orbit_motion(ORBITS[first], departure).unwrap();
        (start, arrival, acceleration)
    }

    fn rounded(motion: &Motion) -> (OrbitalPoint, (i64, i64)) {
        let [x_m, y_m] = motion.position_nm.map(|nm| whole(nm, NM_PER_M).unwrap());
        let [vx, vy] = motion
            .velocity_um_s
            .map(|v| whole(i128::from(v), 1_000).unwrap());
        (OrbitalPoint { x_m, y_m }, (vx, vy))
    }

    /// BL-T02 (BL-I1, BL-I2): the ends, the continuity at the switch and the thrusts.
    #[test]
    fn bl_t02_drawn_trajectories_join_their_ends_within_the_thrust() {
        for i in 0..3_000 {
            let (start, arrival, acceleration) = drawn(i);
            let found = solve(start, &arrival, acceleration).expect("a trajectory");
            let end = arrival(found.duration_ms).unwrap();
            assert_eq!(found.at(0).unwrap(), rounded(&start), "draw {i}");
            assert_eq!(found.at(found.duration_ms).unwrap(), rounded(&end), "{i}");
            // Both thrusts at the switch lead to the same place at the same velocity.
            let switch = found.switch_ms;
            assert!((0..=found.duration_ms).contains(&switch), "draw {i}");
            let other = Trajectory {
                switch_ms: switch - 1,
                ..found.clone()
            };
            let (early, late) = (found.at(switch).unwrap(), other.at(switch).unwrap());
            assert!(early.0.x_m.abs_diff(late.0.x_m) <= 1, "draw {i}");
            assert!(early.0.y_m.abs_diff(late.0.y_m) <= 1, "draw {i}");
            // Half a millisecond of rounding of the switch, under both thrusts.
            let slack = (acceleration / 1_000 + 1).unsigned_abs();
            assert!(early.1.0.abs_diff(late.1.0) <= slack, "draw {i}");
            assert!(early.1.1.abs_diff(late.1.1) <= slack, "draw {i}");
            // Neither thrust is above the programmed acceleration, to a millionth: the
            // duration is rounded up to the millisecond.
            let limit = (i128::from(acceleration) << KICK) / 1_000_000 * 1_000_001;
            for [x, y] in [found.split.first, found.split.second] {
                let (x, y) = (x >> 8, y >> 8);
                assert!(x * x + y * y <= (limit >> 8).pow(2), "draw {i}");
            }
        }
    }

    /// BL-T03 (section 3.2): the duration found is feasible, a millisecond less is not.
    #[test]
    fn bl_t03_a_millisecond_less_is_not_feasible() {
        for i in 0..3_000 {
            let (start, arrival, acceleration) = drawn(i);
            let duration = solve(start, &arrival, acceleration)
                .expect("a trajectory")
                .duration_ms;
            let feasible = |t| {
                split(&start, &arrival(t).unwrap(), t, acceleration)
                    .unwrap()
                    .is_some()
            };
            assert!(feasible(duration), "draw {i}");
            assert!(duration == 1 || !feasible(duration - 1), "draw {i}");
        }
    }

    /// BL-T04 (BL-I3): between two places at rest, 2 √(d / a) and a switch half way.
    #[test]
    fn bl_t04_between_places_at_rest_the_switch_is_half_way() {
        for i in 0..3_000 {
            let place = |k| Motion {
                position_nm: [k, k + 1].map(|k| {
                    i128::from(between(i, k, -1_000_000_000_000, 1_000_000_000_000)) * NM_PER_M
                }),
                velocity_um_s: [0, 0],
            };
            let (from, to) = (place(0), place(2));
            let acceleration = between(i, 4, 1, 50_000);
            let found = solve(from, |_| Ok(to), acceleration).expect("a trajectory");
            let square: u128 = (0..2)
                .map(|axis| {
                    from.position_nm[axis]
                        .abs_diff(to.position_nm[axis])
                        .div_ceil(1_000)
                        .pow(2)
                })
                .sum();
            // t^2 = 4 d / a, with d in nm, a in mm/s^2 and t in ms.
            let target = 4_000 * square.isqrt() / u128::from(acceleration.unsigned_abs());
            let rest = i64::try_from(target.isqrt()).unwrap();
            assert!(found.duration_ms.abs_diff(rest) <= 2, "{i}: {found:?}");
            let half = found.duration_ms / 2;
            assert!(found.switch_ms.abs_diff(half) <= 1, "{i}: {found:?}");
        }
    }
}
