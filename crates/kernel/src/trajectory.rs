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
pub(crate) const KICK: u32 = 40;
/// Fraction bits kept on a velocity change, in um/s, before it moves a position.
const FINE: u32 = 16;
/// A divisor longer than this is shortened with its dividend: their ratio fits.
const DIVISOR_BITS: u32 = 66;
/// A duration is found by doubling 1 ms at most this many times.
const MAX_DOUBLINGS: u32 = 40;
const NM_PER_M: i128 = 1_000_000_000;
/// The thrust of a turn, in fifths: against the speed, and aside.
const TURN_FIFTHS: [i128; 2] = [4, 3];
/// The share of its speed the longest turn takes off, in quarters.
const TURN_QUARTERS: i128 = 3;
/// A shorter turn is not worth a change of thrust.
const SHORTEST_TURN_MS: i64 = 1_000;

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

/// A thrust aside flown first, when the way left is too short to stop in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Turn {
    /// The departure.
    from: Motion,
    duration_ms: i64,
    /// Acceleration, in units of 2^-40 mm/s^2.
    #[serde(skip)]
    kick: [i128; 2],
}

/// How the turn that starts a trajectory ends: `thrust_nm_s2` led there from the departure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnEnd {
    pub end_ms: i64,
    pub position: OrbitalPoint,
    pub velocity_um_s: (i64, i64),
    pub thrust_nm_s2: (i64, i64),
}

/// A trajectory: its ends and its duration give all the rest, so they alone are serialized.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Trajectory {
    /// Flown before `from`, which is then where it ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    turn: Option<Turn>,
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
        turn: None,
        from,
        to,
        duration_ms,
        switch_ms,
        split,
    })
}

/// The trajectory from `from` like `solve`, but for a vessel that cannot stop in the way left to
/// it: rather than overshoot on a straight line and come back on it, it first pushes aside, away
/// from the place, and curves round to it. The turn lasts in proportion to the distance missing.
pub(crate) fn solve_curved(
    from: Motion,
    to: impl Fn(i64) -> Result<Motion, SpaceError>,
    acceleration_mm_s2: i64,
) -> Result<Trajectory, SpaceError> {
    let Some(turn) = turn(from, &to(0)?, acceleration_mm_s2)? else {
        return solve(from, to, acceleration_mm_s2);
    };
    let (position_nm, velocity) = moved(&turn.from, turn.kick, turn.duration_ms)?;
    let turned = Motion {
        position_nm,
        velocity_um_s: in_um_s(velocity)?,
    };
    let spent = turn.duration_ms;
    let mut trajectory = solve(turned, |left| to(spent + left), acceleration_mm_s2)?;
    trajectory.duration_ms += spent;
    trajectory.switch_ms += spent;
    trajectory.turn = Some(turn);
    Ok(trajectory)
}

/// The turn a vessel at `from` needs to reach a place at `to`, none when it has room to stop.
fn turn(from: Motion, to: &Motion, acceleration_mm_s2: i64) -> Result<Option<Turn>, SpaceError> {
    let (mut way, mut speeds) = ([0i128; 2], [0i128; 2]);
    for axis in 0..2 {
        way[axis] = to.position_nm[axis]
            .checked_sub(from.position_nm[axis])
            .ok_or(SpaceError::Overflow)?;
        speeds[axis] = i128::from(from.velocity_um_s[axis]) - i128::from(to.velocity_um_s[axis]);
    }
    let square = speeds[0]
        .checked_mul(speeds[0])
        .zip(speeds[1].checked_mul(speeds[1]))
        .and_then(|(x, y)| x.checked_add(y))
        .ok_or(SpaceError::Overflow)?;
    let speed = square.isqrt();
    let acceleration = i128::from(acceleration_mm_s2);
    if speed == 0 || acceleration <= 0 {
        return Ok(None);
    }
    // (um/s)^2 over mm/s^2 is a nanometre.
    let stopping = square / (2 * acceleration);
    // The way left along the speed, and the distance to it aside, positive to the left.
    let along = |x: i128, y: i128| {
        x.checked_mul(way[0])
            .zip(y.checked_mul(way[1]))
            .and_then(|(x, y)| x.checked_add(y))
            .map(|product| product / speed)
            .ok_or(SpaceError::Overflow)
    };
    let ahead = along(speeds[0], speeds[1])?;
    // Already behind: nothing to go round, any way must first stop.
    if ahead <= 0 {
        return Ok(None);
    }
    let aside = along(-speeds[1], speeds[0])?;
    // Far enough aside, the way back is already a curve.
    let missing = stopping - ahead;
    let straight = stopping - aside.abs();
    if missing <= 0 || straight <= 0 {
        return Ok(None);
    }
    // um/s over mm/s^2 is a millisecond.
    let longest = speed * TURN_QUARTERS * 5 / (4 * TURN_FIFTHS[0] * acceleration);
    let share = (ratio(missing, stopping) * (ratio(straight, stopping) >> (Q / 2))) >> (Q / 2);
    let duration_ms =
        i64::try_from((longest.checked_mul(share >> 20)).ok_or(SpaceError::Overflow)? >> (Q - 20))
            .map_err(|_| SpaceError::Overflow)?;
    if duration_ms < SHORTEST_TURN_MS {
        return Ok(None);
    }
    let side = if aside > 0 { -1 } else { 1 };
    let kick = |back: i128, left: i128| {
        ((side * TURN_FIFTHS[1] * left - TURN_FIFTHS[0] * back) * acceleration)
            .checked_mul(1 << KICK)
            .map(|product| product / (5 * speed))
            .ok_or(SpaceError::Overflow)
    };
    Ok(Some(Turn {
        from,
        duration_ms,
        kick: [kick(speeds[0], -speeds[1])?, kick(speeds[1], speeds[0])?],
    }))
}

/// `span` ms after `end`, or before it when negative, under `kick`: the position in nm, and the
/// velocity in units of 2^-16 um/s.
fn moved(end: &Motion, kick: [i128; 2], span: i64) -> Result<([i128; 2], [i128; 2]), SpaceError> {
    let span = i128::from(span);
    let (mut position, mut velocity) = ([0; 2], [0; 2]);
    for axis in 0..2 {
        let speed = i128::from(end.velocity_um_s[axis]);
        // mm/s^2 times ms is um/s; um/s times ms is nm.
        let change = kick[axis].checked_mul(span).ok_or(SpaceError::Overflow)? >> (KICK - FINE);
        let pushed = change.checked_mul(span).ok_or(SpaceError::Overflow)? >> (FINE + 1);
        position[axis] = speed
            .checked_mul(span)
            .and_then(|coasted| end.position_nm[axis].checked_add(coasted))
            .and_then(|coasted| coasted.checked_add(pushed))
            .ok_or(SpaceError::Overflow)?;
        velocity[axis] = (speed << FINE) + change;
    }
    Ok((position, velocity))
}

/// An acceleration in units of 2^-40 mm/s^2, as (x, y) in nm/s^2, rounded.
fn in_nm_s2(kick: [i128; 2]) -> Result<(i64, i64), SpaceError> {
    let nm = |value: i128| {
        value
            .checked_mul(1_000_000)
            .ok_or(SpaceError::Overflow)
            .and_then(|value| whole(value, 1 << KICK))
    };
    Ok((nm(kick[0])?, nm(kick[1])?))
}

impl Trajectory {
    /// The accelerations before and after the switch, as (x, y) in nm/s^2, rounded.
    pub(crate) fn thrusts_nm_s2(&self) -> Result<[(i64, i64); 2], SpaceError> {
        Ok([in_nm_s2(self.split.first)?, in_nm_s2(self.split.second)?])
    }

    /// The end of the turn it starts with, if any.
    pub(crate) fn turn_end(&self) -> Result<Option<TurnEnd>, SpaceError> {
        let Some(turn) = &self.turn else {
            return Ok(None);
        };
        let [x_m, y_m] = self.from.position_nm;
        let [x, y] = self.from.velocity_um_s;
        Ok(Some(TurnEnd {
            end_ms: turn.duration_ms,
            position: OrbitalPoint {
                x_m: whole(x_m, NM_PER_M)?,
                y_m: whole(y_m, NM_PER_M)?,
            },
            velocity_um_s: (x, y),
            thrust_nm_s2: in_nm_s2(turn.kick)?,
        }))
    }

    /// The velocities at the departure and at the arrival, as (x, y) in um/s.
    pub(crate) fn end_velocities_um_s(&self) -> [(i64, i64); 2] {
        let start = self.turn.as_ref().map_or(&self.from, |turn| &turn.from);
        [start.velocity_um_s, self.to.velocity_um_s].map(|[x, y]| (x, y))
    }

    /// One thrust all along, from `from`: what a pilot commands by hand
    /// (specs/noyau/pilotage-auto-manuel.md). `kick` is in units of 2^-40 mm/s^2.
    pub(crate) fn constant(
        from: Motion,
        kick: [i128; 2],
        duration_ms: i64,
    ) -> Result<Self, SpaceError> {
        let (position_nm, velocity) = moved(&from, kick, duration_ms)?;
        Ok(Self {
            turn: None,
            from,
            to: Motion {
                position_nm,
                velocity_um_s: in_um_s(velocity)?,
            },
            duration_ms,
            switch_ms: duration_ms,
            split: Split {
                share: ONE,
                first: kick,
                second: kick,
            },
        })
    }

    /// Position in nm and velocity in units of 2^-16 um/s, `elapsed_ms` after the departure,
    /// within the duration.
    fn flown(&self, elapsed_ms: i64) -> Result<([i128; 2], [i128; 2]), SpaceError> {
        let elapsed = elapsed_ms.clamp(0, self.duration_ms);
        let turned = self.turn.as_ref().map_or(0, |turn| turn.duration_ms);
        // Before the switch, from the departure or the end of the turn; after it, back from the
        // arrival.
        let early = elapsed < self.duration_ms && elapsed <= self.switch_ms;
        let (end, kick, span) = match &self.turn {
            Some(turn) if elapsed < turned => (&turn.from, turn.kick, elapsed),
            _ if early => (&self.from, self.split.first, elapsed - turned),
            _ => (&self.to, self.split.second, elapsed - self.duration_ms),
        };
        moved(end, kick, span)
    }

    /// Position and velocity `elapsed_ms` after the departure, as another trajectory starts
    /// from them.
    pub(crate) fn motion(&self, elapsed_ms: i64) -> Result<Motion, SpaceError> {
        let (position_nm, velocity) = self.flown(elapsed_ms)?;
        Ok(Motion {
            position_nm,
            velocity_um_s: in_um_s(velocity)?,
        })
    }

    /// Position in whole metres and velocity as (x, y) in mm/s, `elapsed_ms` after the
    /// departure, within the duration (section 3.3).
    pub(crate) fn at(&self, elapsed_ms: i64) -> Result<(OrbitalPoint, (i64, i64)), SpaceError> {
        let (position, velocity) = self.flown(elapsed_ms)?;
        let speed = |axis: usize| whole(velocity[axis] >> FINE, 1_000);
        Ok((
            OrbitalPoint {
                x_m: whole(position[0], NM_PER_M)?,
                y_m: whole(position[1], NM_PER_M)?,
            },
            (speed(0)?, speed(1)?),
        ))
    }
}

/// A velocity in units of 2^-16 um/s, in um/s.
fn in_um_s(velocity: [i128; 2]) -> Result<[i64; 2], SpaceError> {
    let whole = |speed: i128| i64::try_from(speed >> FINE).map_err(|_| SpaceError::Overflow);
    Ok([whole(velocity[0])?, whole(velocity[1])?])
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
    use alloc::vec::Vec;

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

    /// A single thrust is even: its motion at any instant starts the rest of it.
    #[test]
    fn a_constant_thrust_is_continued_from_any_of_its_motions() {
        for i in 0..1_000 {
            let (start, _, acceleration) = drawn(i);
            let kick = [i128::from(acceleration) << KICK, 0];
            let whole_way = Trajectory::constant(start, kick, 4_000_000).expect("a way");
            assert_eq!(whole_way.at(0).unwrap(), rounded(&start), "draw {i}");
            let middle = whole_way.motion(1_500_000).expect("a motion");
            let rest = Trajectory::constant(middle, kick, 2_500_000).expect("a way");
            let (straight, continued) = (
                whole_way.at(4_000_000).unwrap(),
                rest.at(2_500_000).unwrap(),
            );
            assert!(straight.0.x_m.abs_diff(continued.0.x_m) <= 1, "draw {i}");
            assert_eq!(straight.1.1, continued.1.1, "draw {i}");
            assert!(straight.1.0.abs_diff(continued.1.0) <= 1, "draw {i}");
        }
    }

    /// Metres from the place, over a trajectory cut in `steps`.
    fn distances(found: &Trajectory, steps: i64) -> Vec<i64> {
        (0..=steps)
            .map(|step| {
                let at = found
                    .at(found.duration_ms * step / steps)
                    .expect("a point")
                    .0;
                i64::try_from((i128::from(at.x_m).pow(2) + i128::from(at.y_m).pow(2)).isqrt())
                    .expect("a distance")
            })
            .collect()
    }

    /// A vessel too fast to stop curves round the place instead of crossing it: it still arrives
    /// at rest, within its thrust, without a break, and never stops on the way.
    #[test]
    fn a_vessel_too_fast_to_stop_curves_round_its_destination() {
        const A: i64 = 3_000;
        let rest = Motion {
            position_nm: [0, 0],
            velocity_um_s: [0, 0],
        };
        // 30 km/s: 150 000 km to stop.
        for (left_m, aside_m) in [(100_000_000, 0), (20_000_000, 0), (20_000_000, 3_000_000)] {
            let from = Motion {
                position_nm: [
                    -i128::from(left_m) * NM_PER_M,
                    i128::from(aside_m) * NM_PER_M,
                ],
                velocity_um_s: [30_000_000_000, 0],
            };
            let straight = solve(from, |_| Ok(rest), A).expect("solved");
            let curved = solve_curved(from, |_| Ok(rest), A).expect("solved");
            let turn = curved.turn_end().expect("read").expect("a turn");
            assert_eq!(curved.at(0).unwrap(), straight.at(0).unwrap());
            assert_eq!(
                curved.at(curved.duration_ms).unwrap(),
                (OrbitalPoint { x_m: 0, y_m: 0 }, (0, 0))
            );
            assert!(
                curved.duration_ms < straight.duration_ms * 8 / 5,
                "{curved:?}"
            );
            let [first, second] = curved.thrusts_nm_s2().expect("read");
            for (x, y) in [turn.thrust_nm_s2, first, second] {
                assert!(
                    (i128::from(x).pow(2) + i128::from(y).pow(2)).isqrt()
                        <= i128::from(A) * 1_000_000 + 2
                );
            }
            // On both sides of the end of the turn and of the switch, a millisecond apart.
            for joint in [turn.end_ms, curved.switch_ms] {
                let (before, slow) = curved.at(joint - 1).unwrap();
                let (after, fast) = curved.at(joint + 1).unwrap();
                assert!(
                    before.x_m.abs_diff(after.x_m) <= 70 && before.y_m.abs_diff(after.y_m) <= 70
                );
                assert!(slow.0.abs_diff(fast.0) <= 10 && slow.1.abs_diff(fast.1) <= 10);
            }
            // The straight way back stops short of the place; the curve keeps its speed.
            let slowest = |found: &Trajectory| {
                (1..80)
                    .map(|step| found.at(found.duration_ms * step / 100).unwrap().1)
                    .map(|(x, y)| (i128::from(x).pow(2) + i128::from(y).pow(2)).isqrt())
                    .min()
                    .unwrap()
            };
            assert!(slowest(&curved) > 10 * slowest(&straight), "{curved:?}");
            // Never through the place before the end.
            let distances = distances(&curved, 100);
            assert!(
                distances[..97].iter().all(|&m| m > 100_000),
                "{distances:?}"
            );
        }
    }

    /// With room to stop, well aside of the place or past it, the way is that of `solve`.
    #[test]
    fn a_vessel_with_room_to_stop_does_not_turn() {
        let rest = |_| {
            Ok(Motion {
                position_nm: [0, 0],
                velocity_um_s: [0, 0],
            })
        };
        for (x, y, speed) in [
            (-200_000_000, 0, 30_000_000_000),
            (0, 200_000_000, 30_000_000_000),
            (-5_000_000, 0, 0),
            (50_000_000, 0, 30_000_000_000),
        ] {
            let from = Motion {
                position_nm: [i128::from(x) * NM_PER_M, i128::from(y) * NM_PER_M],
                velocity_um_s: [speed, 0],
            };
            assert_eq!(solve_curved(from, rest, 3_000), solve(from, rest, 3_000));
        }
    }
}
