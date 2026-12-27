//! The way of a vessel among the bodies of a system (specs/noyau/trajectoire-a-bascule-libre.md,
//! section 3.6): it leaves and arrives gently, and goes round the bodies its straight flight
//! would cross. A route is made of free-switch flights between passing points; it is the whole
//! truth of the trip, for the world and for the screens. Integers only: lengths in nanometres,
//! times in milliseconds, speeds in um/s, so that a speed times a time is a length.

use alloc::vec::Vec;

mod hop;

use crate::space::{Round, SpaceError};
use crate::trajectory::{Motion, Trajectory, solve, turn};
use crate::vector::{UNIT, Vector, cross, dot, isqrt, length, scaled, unit};

const NM_PER_M: i128 = 1_000_000_000;

/// Away from the ground, a gentle end slows down in proportion to what is left: this long for the
/// last part, or this share of the direct flight when it is short.
const LONGEST_FOLD_MS: i64 = 168_000;
const FOLD_SHARE: i64 = 40;
/// Below this distance, the speed falls evenly to nothing.
const NEAR_NM: i128 = 50 * NM_PER_M;
/// A gentle end takes at most this share of the way.
const REACH_SHARE: i128 = 3;
/// The part of the thrust a gentle end uses, in tenths: the rest follows the place.
const HELD_TENTHS: i128 = 9;
/// Coming down to a station low over a body, how far a vessel moves along the horizon at the least
/// for one down: it never goes through the body.
const GLIDE_RATIO: i128 = 11;
/// Coming down on the ground, how far a vessel moves along it for one down: steep enough for the
/// pilot to see the ground and the base ahead all the way.
const DESCENT_RATIO: i128 = 3;
/// Taking off, a vessel climbs towards its way, by at least one up for this many along the ground
/// and at most this many up for one along.
const CLIMB_RATIO: i128 = 2;
/// Over the ground, a climb or an approach is a straight line at most this share of the radius of
/// the body long.
const GROUND_REACH_SHARE: i128 = 8;
/// How many times the straight ends of a trip are shortened, each time by `SHORTER_SHARE`, when
/// they cross a body.
const SHORTER_ENDS: u32 = 4;
const SHORTER_SHARE: i128 = 4;
/// On the ground, a vessel rises this high straight up from its berth, or sets down on it from
/// there, in this time; above, it flies its way nose ahead (JF, 2026-12-27).
const RISE_NM: i128 = 3 * NM_PER_M;
pub(crate) const RISE_MS: i64 = 60_000;

/// The last way to a berth, and the speed of a vessel when it starts it: 2.8 m/s of the world are
/// 242 km/h on a screen at k = 24 (JF, 2026-12-26: at most 250 km/h, 3 km from the end). From
/// there, the speed falls evenly to nothing.
const FINAL_NM: i128 = 3_000 * NM_PER_M;
const FINAL_UM_S: i128 = 2_800_000;
/// The last way is flown in as many parts of the same time, for the vessel to keep to a place
/// that turns.
const FINAL_STEPS: i128 = 32;
/// How long the last way to a berth takes.
pub(crate) const FINAL_MS: i64 = (2 * FINAL_NM / FINAL_UM_S) as i64;
/// Before it, over the ground, a gentle end brakes at a steady thrust, flown in parts of about this
/// time, at most this many.
const STEP_MS: i128 = 8_000;
const MOST_STEPS: i128 = 64;

/// The radius of the circles a route tries to turn on around a body, in hundredths of its own.
const ROUND_PERCENTS: [i128; 4] = [115, 125, 145, 180];
/// How many times a way is bent again before a crossing nothing avoids is accepted.
const MAX_BENDS: u32 = 3;
/// The part of the thrust that turns the vessel around a body, and the one that changes its
/// speed on the way, in tenths.
const TURNING_TENTHS: i128 = 7;
/// A body is met below its radius less this much: a place on the ground stands at it.
const GRAZE_NM: i128 = 1_000 * NM_PER_M;
/// The search for a crossing never moves on by less.
const SHORTEST_STEP_MS: i64 = 100;
/// Nor by more, while a vessel comes out of a body.
const LONGEST_STEP_MS: i64 = 60_000;

/// How a trip starts or ends.
#[derive(Clone, Copy)]
pub(crate) enum Manner<'a> {
    /// At full thrust, up to the last instant.
    Sharp,
    /// Under way already: a vessel that cannot stop in time turns first.
    Turning,
    /// Gently, straight to it: a station or a vessel, near this body if any.
    Gentle(Option<&'a Round>),
    /// Gently, from or to the ground of this body: a climb, or a long glide.
    Grazing(&'a Round),
}

/// An end of a trip: where it is at a time of the world, and how the vessel takes it.
pub(crate) struct Stop<'a> {
    pub(crate) motion: &'a dyn Fn(i64) -> Result<Motion, SpaceError>,
    pub(crate) manner: Manner<'a>,
    /// Whether the vessel moors there: it comes by the last way to a berth.
    pub(crate) berth: bool,
}

/// What every part of a trip shares.
pub(crate) struct Route<'a> {
    pub(crate) bodies: &'a [Round],
    pub(crate) acceleration_mm_s2: i64,
}

/// A point of a gentle end: how far from the place along its line, how fast, how high above the
/// place the line starts, and how long before it is reached.
#[derive(Clone, Copy)]
struct Knot {
    away_nm: i128,
    speed_um_s: i128,
    rise_nm: i128,
    lead_ms: i64,
}

impl Knot {
    const PLACE: Self = Self {
        away_nm: 0,
        speed_um_s: 0,
        rise_nm: 0,
        lead_ms: 0,
    };

    /// The point further away the vessel comes from at `speed_um_s`, at a steady thrust.
    fn further(self, away_nm: i128, speed_um_s: i128) -> Self {
        let span = 2 * (away_nm - self.away_nm) / (self.speed_um_s + speed_um_s).max(1);
        Self {
            away_nm,
            speed_um_s,
            lead_ms: self.lead_ms + span as i64,
            ..self
        }
    }
}

/// A gentle end, told from the place: the direction it is taken from, and its points, the
/// nearest first.
struct Glide<'a> {
    stop: &'a Stop<'a>,
    bearing: Bearing<'a>,
    knots: Vec<Knot>,
    /// 1 away from the place, -1 towards it.
    sense: i128,
}

#[derive(Clone, Copy)]
enum Bearing<'a> {
    Fixed(Vector),
    /// Turning with the place around a body: the parts of the direction up from the body and to
    /// the left.
    Around {
        body: &'a Round,
        parts: Vector,
    },
}

impl Route<'_> {
    /// The trip between two moving ends, from a time of the world.
    pub(crate) fn plan(
        &self,
        from: &Stop<'_>,
        to: &Stop<'_>,
        departure_ms: i64,
    ) -> Result<Trajectory, SpaceError> {
        let start = (from.motion)(departure_ms)?;
        let turned = match from.manner {
            Manner::Turning => turn(start, &(to.motion)(departure_ms)?, self.acceleration_mm_s2)?,
            _ => None,
        };
        if let (Manner::Grazing(body), Manner::Grazing(other)) = (from.manner, to.manner)
            && core::ptr::eq(body, other)
            && let Some(made) = self.hop(from, to, body, departure_ms)?
        {
            return Ok(made);
        }
        let begun = turned.unwrap_or_else(|| Trajectory::starting(start));
        if let Some(made) = self.eased(begun.clone(), from, to, departure_ms)? {
            return Ok(made);
        }
        let rest = self.clear(begun.end()?, departure_ms + begun.duration_ms, to.motion, 0)?;
        Ok(begun.then(rest))
    }

    /// The trip already begun, with its gentle ends; none when the thrust cannot hold them, or
    /// when their straight ways cross a body however short they are made.
    fn eased(
        &self,
        made: Trajectory,
        from: &Stop<'_>,
        to: &Stop<'_>,
        departure_ms: i64,
    ) -> Result<Option<Trajectory>, SpaceError> {
        let (start, left_ms) = (made.end()?, departure_ms + made.duration_ms);
        let direct = self.straight(start, left_ms, to.motion)?;
        let landing_ms = left_ms + direct.duration_ms;
        let mut reach = length(minus(&(to.motion)(landing_ms)?, &start)) / REACH_SHARE;
        for _ in 0..SHORTER_ENDS {
            let Some(eased) = self.ended(made.clone(), from, to, departure_ms, &direct, reach)?
            else {
                return Ok(None);
            };
            if self.met(&eased, departure_ms)?.is_none() {
                return Ok(Some(eased));
            }
            reach /= SHORTER_SHARE;
        }
        Ok(None)
    }

    /// The trip already begun, with gentle ends reaching `reach` from their places, taken from
    /// the `direct` flight; none when the thrust cannot hold them.
    fn ended(
        &self,
        mut made: Trajectory,
        from: &Stop<'_>,
        to: &Stop<'_>,
        departure_ms: i64,
        direct: &Trajectory,
        reach: i128,
    ) -> Result<Option<Trajectory>, SpaceError> {
        let landing_ms = departure_ms + made.duration_ms + direct.duration_ms;
        let [first, last] = direct.outer_kicks();
        let fold = (direct.duration_ms / FOLD_SHARE).min(LONGEST_FOLD_MS);
        let ahead = minus(&(to.motion)(departure_ms)?, &(from.motion)(departure_ms)?);
        let behind = minus(&(from.motion)(landing_ms)?, &(to.motion)(landing_ms)?);
        let leaving = self.glide(from, departure_ms, [first, ahead], fold / 2, reach, 1)?;
        let coming = self.glide(to, landing_ms, [last, behind], fold, reach, -1)?;

        for knot in &leaving.knots {
            let time_ms = departure_ms + knot.lead_ms;
            let next = leaving.motion(knot, time_ms)?;
            if !made.join(next, time_ms - departure_ms, self.acceleration_mm_s2)? {
                return Ok(None);
            }
        }
        let Some(gate) = coming.knots.last() else {
            let left_ms = departure_ms + made.duration_ms;
            let rest = self.clear(made.end()?, left_ms, to.motion, 0)?;
            return Ok(Some(made.then(rest)));
        };
        let left_ms = departure_ms + made.duration_ms;
        let to_gate = |time_ms| coming.motion(gate, time_ms);
        let way = self.clear(made.end()?, left_ms, &to_gate, 0)?;
        made = made.then(way);
        let duration_ms = made.duration_ms + gate.lead_ms;
        for knot in coming.knots.iter().rev().skip(1) {
            let elapsed_ms = duration_ms - knot.lead_ms;
            let next = coming.motion(knot, departure_ms + elapsed_ms)?;
            if !made.join(next, elapsed_ms, self.acceleration_mm_s2)? {
                return Ok(None);
            }
        }
        let landed = (to.motion)(departure_ms + duration_ms)?;
        let joined = made.join(landed, duration_ms, self.acceleration_mm_s2)?;
        Ok(joined.then_some(made))
    }

    fn straight(
        &self,
        from: Motion,
        time_ms: i64,
        to: &dyn Fn(i64) -> Result<Motion, SpaceError>,
    ) -> Result<Trajectory, SpaceError> {
        let arrival = |duration_ms: i64| {
            to(time_ms
                .checked_add(duration_ms)
                .ok_or(SpaceError::Overflow)?)
        };
        solve(from, arrival, self.acceleration_mm_s2)
    }

    /// The gentle end at `stop`, taken from where the thrust of the direct flight points, and
    /// over the ground from the side of the other place: a vessel leaves along its thrust, or
    /// climbs towards where it goes, and comes from the side it brakes towards, or descends from
    /// where it comes from.
    fn glide<'a>(
        &self,
        stop: &'a Stop<'a>,
        time_ms: i64,
        [thrust, other]: [Vector; 2],
        fold_ms: i64,
        reach: i128,
        sense: i128,
    ) -> Result<Glide<'a>, SpaceError> {
        let towards = unit(thrust);
        // Never through the body the place turns around: low over its horizon at the least.
        let around = |body: &'a Round, grazing| {
            let up = unit(minus(&(stop.motion)(time_ms)?, &body.motion(time_ms)?));
            let [height, left] = [dot(up, towards), cross(up, towards)].map(|part| part >> UNIT);
            let side = if left >= 0 { 1 } else { -1 };
            let over = if cross(up, unit(other)) >= 0 { 1 } else { -1 };
            let parts = if grazing && sense > 0 {
                slope(1, over * CLIMB_RATIO)
            } else if grazing {
                slope(1, over * DESCENT_RATIO)
            } else if height * GLIDE_RATIO < 1 << UNIT {
                slope(1, side * GLIDE_RATIO)
            } else {
                [height, left]
            };
            Ok::<_, SpaceError>(Bearing::Around { body, parts })
        };
        let bearing = match stop.manner {
            Manner::Sharp | Manner::Turning | Manner::Gentle(None) => Bearing::Fixed(towards),
            Manner::Grazing(body) => around(body, true)?,
            Manner::Gentle(Some(body)) => around(body, false)?,
        };
        let landing = stop.berth && sense < 0;
        let knots = match stop.manner {
            Manner::Sharp | Manner::Turning => Vec::new(),
            Manner::Grazing(body) => {
                let reach = reach.min(i128::from(body.radius_m) * NM_PER_M / GROUND_REACH_SHARE);
                self.knots(fold_ms, reach, true, landing)
            }
            Manner::Gentle(_) => self.knots(fold_ms, reach, false, landing),
        };
        Ok(Glide {
            stop,
            bearing,
            knots,
            sense,
        })
    }

    /// The points of a gentle end, the nearest first: the rise from the ground, if it is on it;
    /// the last way to a berth, if it is one; then, over the ground, a braking at a steady thrust
    /// as far as `reach`, each part keeping one direction and one thrust; away from it, the
    /// distance doubles from one point to the next, the speed in proportion, as long as the thrust
    /// can hold it.
    fn knots(&self, fold_ms: i64, reach: i128, rise: bool, berth: bool) -> Vec<Knot> {
        let held = i128::from(self.acceleration_mm_s2) * HELD_TENTHS / 10;
        let mut knots = Vec::new();
        let mut last = Knot::PLACE;
        if rise {
            last.rise_nm = RISE_NM;
            last.lead_ms = RISE_MS;
            knots.push(last);
        }
        if berth {
            for step in 1..=FINAL_STEPS {
                let away_nm = FINAL_NM * step.pow(2) / FINAL_STEPS.pow(2);
                if away_nm > reach {
                    return knots;
                }
                last = last.further(away_nm, FINAL_UM_S * step / FINAL_STEPS);
                knots.push(last);
            }
        }
        let left = reach - last.away_nm;
        if left <= 0 || held <= 0 {
            return knots;
        }
        let gate = last;
        if !rise {
            let fold = i128::from(fold_ms);
            let mut out = NEAR_NM.min(left).min(held * fold * fold);
            while out > 0 {
                last = last.further(gate.away_nm + out, gate.speed_um_s + out / fold);
                knots.push(last);
                out *= 2;
                if out > left || 3 * last.speed_um_s > 2 * held * fold {
                    break;
                }
            }
            return knots;
        }
        let top = isqrt(gate.speed_um_s.pow(2) + 2 * held * left);
        let span_ms = (top - gate.speed_um_s) / held;
        // A thrust so strong that the braking takes no time leaves it to the rest of the flight.
        if span_ms <= 0 {
            return knots;
        }
        let steps = (span_ms / STEP_MS).clamp(1, MOST_STEPS);
        for step in 1..=steps {
            let speed_um_s = gate.speed_um_s + (top - gate.speed_um_s) * step / steps;
            let time_ms = span_ms * step / steps;
            let away_nm = if step == steps {
                reach
            } else {
                gate.away_nm + (gate.speed_um_s + speed_um_s) * time_ms / 2
            };
            last = Knot {
                away_nm,
                speed_um_s,
                lead_ms: gate.lead_ms + time_ms as i64,
                ..gate
            };
            knots.push(last);
        }
        knots
    }

    /// The flight from a motion at a time of the world to a moving end, bent around the bodies
    /// in its way. A crossing that nothing avoids is flown.
    fn clear(
        &self,
        from: Motion,
        time_ms: i64,
        to: &dyn Fn(i64) -> Result<Motion, SpaceError>,
        bends: u32,
    ) -> Result<Trajectory, SpaceError> {
        let direct = self.straight(from, time_ms, to)?;
        if bends == MAX_BENDS {
            return Ok(direct);
        }
        let Some(body) = self.met(&direct, time_ms)? else {
            return Ok(direct);
        };
        let side = self.quicker_side(body, &direct, time_ms)?;
        let mut kept = None;
        for (side, percent) in [side, -side]
            .into_iter()
            .flat_map(|side| ROUND_PERCENTS.map(|percent| (side, percent)))
        {
            let points = self.around(body, &direct, time_ms, side, percent)?;
            let way = self.through(from, time_ms, body, &points, to, None)?;
            let met = self.met(&way, time_ms)?;
            if met.is_none() {
                return Ok(way);
            }
            if !met.is_some_and(|met| core::ptr::eq(met, body)) {
                // Only another body is left in the way.
                kept = Some(points);
                break;
            }
            kept.get_or_insert(points);
        }
        let points = kept.unwrap_or_default();
        self.through(from, time_ms, body, &points, to, Some(bends + 1))
    }

    /// The flight by passing points told from the centre of a body, then to the end: straight
    /// from one to the next, or bent again.
    fn through(
        &self,
        from: Motion,
        time_ms: i64,
        body: &Round,
        points: &[Motion],
        to: &dyn Fn(i64) -> Result<Motion, SpaceError>,
        bends: Option<u32>,
    ) -> Result<Trajectory, SpaceError> {
        let fly = |made: Trajectory, to: &dyn Fn(i64) -> _| {
            let (from, time_ms) = (made.end()?, time_ms + made.duration_ms);
            let next = match bends {
                Some(bends) => self.clear(from, time_ms, to, bends)?,
                None => self.straight(from, time_ms, to)?,
            };
            Ok::<_, SpaceError>(made.then(next))
        };
        let mut made = Trajectory::starting(from);
        for passing in points {
            made = fly(made, &|time_ms| Ok(body.motion(time_ms)?.plus(passing)))?;
        }
        fly(made, to)
    }

    /// The first body the trajectory crosses, but for those one of its ends is in.
    pub(crate) fn met(
        &self,
        flown: &Trajectory,
        time_ms: i64,
    ) -> Result<Option<&Round>, SpaceError> {
        let mut first: Option<(i64, &Round)> = None;
        for body in self.bodies {
            let until = first.map_or(flown.duration_ms, |(at, _)| at);
            if let Some(at) = self.crossing(flown, time_ms, body, until)? {
                first = Some((at, body));
            }
        }
        Ok(first.map(|(_, body)| body))
    }

    /// When the trajectory enters a body, if it does before `until` and neither starts nor ends
    /// within it.
    fn crossing(
        &self,
        flown: &Trajectory,
        time_ms: i64,
        body: &Round,
        until: i64,
    ) -> Result<Option<i64>, SpaceError> {
        let hidden = i128::from(body.radius_m) * NM_PER_M - GRAZE_NM;
        for end in [0, flown.duration_ms] {
            if Self::gap((flown, time_ms), (body, hidden), end)?.0 <= 0 {
                return Ok(None);
            }
        }
        self.entered(flown, time_ms, body, until)
    }

    /// When the trajectory is within a body, if it is before `until`, wherever it ends. From each
    /// instant, the search moves on by the time the vessel would need to fall straight on it.
    pub(crate) fn entered(
        &self,
        flown: &Trajectory,
        time_ms: i64,
        body: &Round,
        until: i64,
    ) -> Result<Option<i64>, SpaceError> {
        let hidden = i128::from(body.radius_m) * NM_PER_M - GRAZE_NM;
        self.below((flown, time_ms), (body, hidden), (0, until))
    }

    /// When the vessel meets the ground of a body between two instants. One that starts within
    /// the body meets it only once it stops coming out of it.
    pub(crate) fn grounded(
        &self,
        flown: &Trajectory,
        time_ms: i64,
        body: &Round,
        (from, until): (i64, i64),
    ) -> Result<Option<i64>, SpaceError> {
        let ground = i128::from(body.radius_m) * NM_PER_M;
        let mut at = from;
        while at < until {
            let (vessel, centre) = (flown.motion(at)?, body.motion(time_ms + at)?);
            let (away, speed) = (minus(&vessel, &centre), difference(&vessel, &centre));
            let depth = ground - length(away);
            if depth < 0 {
                return self.below((flown, time_ms), (body, ground), (at, until));
            }
            if dot(away, speed) < 0 {
                return Ok(Some(at));
            }
            let out = i64::try_from(depth / length(speed).max(1)).unwrap_or(until);
            at += out.clamp(SHORTEST_STEP_MS, LONGEST_STEP_MS);
        }
        Ok(None)
    }

    /// Whether the vessel stays at least `height_nm` above the ground of a body.
    pub(crate) fn keeps_above(
        &self,
        flown: &Trajectory,
        time_ms: i64,
        body: &Round,
        height_nm: i128,
    ) -> Result<bool, SpaceError> {
        let reach = i128::from(body.radius_m) * NM_PER_M + height_nm;
        let span = (0, flown.duration_ms + 1);
        self.below((flown, time_ms), (body, reach), span)
            .map(|at| at.is_none())
    }

    /// When the vessel is first within `reach` of the centre of a body, between two instants.
    fn below(
        &self,
        (flown, time_ms): (&Trajectory, i64),
        (body, reach): (&Round, i128),
        (from, until): (i64, i64),
    ) -> Result<Option<i64>, SpaceError> {
        let thrust = 2 * i128::from(self.acceleration_mm_s2);
        let mut at = from;
        while at < until {
            let (gap, speed) = Self::gap((flown, time_ms), (body, reach), at)?;
            if gap <= 0 {
                return Ok(Some(at));
            }
            let square = speed.pow(2).saturating_add(thrust.saturating_mul(gap));
            let fall = 2 * gap / (speed + isqrt(square)).max(1);
            at = at.saturating_add(i64::try_from(fall).unwrap_or(until).max(SHORTEST_STEP_MS));
        }
        Ok(None)
    }

    /// How far from the circle `reach` around a body a flight is after `at`, and its speed seen
    /// from that body.
    fn gap(
        (flown, time_ms): (&Trajectory, i64),
        (body, reach): (&Round, i128),
        at: i64,
    ) -> Result<(i128, i128), SpaceError> {
        let (vessel, body) = (flown.motion(at)?, body.motion(time_ms + at)?);
        let speed = length(difference(&vessel, &body));
        Ok((length(minus(&vessel, &body)) - reach, speed))
    }

    /// The vessel seen from a body at both ends of a flight: where it is, and its velocity.
    fn ends(
        body: &Round,
        direct: &Trajectory,
        time_ms: i64,
    ) -> Result<[(Vector, Vector); 2], SpaceError> {
        let seen = |at: i64| {
            let (vessel, body) = (direct.motion(at)?, body.motion(time_ms + at)?);
            Ok::<_, SpaceError>((minus(&vessel, &body), difference(&vessel, &body)))
        };
        Ok([seen(0)?, seen(direct.duration_ms)?])
    }

    /// The side a vessel goes round a body on, 1 to the left: the shorter way, longer by what a
    /// speed held the other way costs. The angle between the ends is taken in proportion to its
    /// versed sine, half a turn at the widest.
    fn quicker_side(
        &self,
        body: &Round,
        direct: &Trajectory,
        time_ms: i64,
    ) -> Result<i128, SpaceError> {
        let [(from, leaving), (to, arriving)] = Self::ends(body, direct, time_ms)?;
        let half = 22 * i128::from(body.radius_m) * NM_PER_M / 7;
        let apart = (((1 << UNIT) - (dot(unit(from), unit(to)) >> UNIT)) * half) >> (UNIT + 1);
        let nearer = if cross(unit(from), unit(to)) >= 0 {
            1
        } else {
            -1
        };
        let cost = |side: i128| {
            let against = |at: Vector, speed: Vector| {
                ((side * cross(unit(at), speed)) >> UNIT).min(0).pow(2) / self.turning()
            };
            let arc = if side == nearer {
                apart
            } else {
                2 * half - apart
            };
            arc + against(from, leaving) + against(to, arriving)
        };
        Ok(if cost(-nearer) < cost(nearer) {
            -nearer
        } else {
            nearer
        })
    }

    /// The thrust that turns the vessel around a body.
    fn turning(&self) -> i128 {
        (i128::from(self.acceleration_mm_s2) * TURNING_TENTHS / 10).max(1)
    }

    /// The passing points around a body, told from its centre: a string drawn tight around a
    /// circle, on one side, at speeds the thrust can turn and hold.
    fn around(
        &self,
        body: &Round,
        direct: &Trajectory,
        time_ms: i64,
        side: i128,
        percent: i128,
    ) -> Result<Vec<Motion>, SpaceError> {
        let [(from, leaving), (to, arriving)] = Self::ends(body, direct, time_ms)?;
        let radius = i128::from(body.radius_m) * NM_PER_M / 100 * percent;
        let acceleration = self.turning();
        let (first, last) = (touch(from, radius, side), touch(to, radius, -side));
        let mut points = Vec::new();
        let (first_up, last_up) = (unit(first), unit(last));
        if side * cross(first_up, last_up) < 0 && dot(first_up, last_up) > 0 {
            // The string misses the circle, the flight did not: one point where it is nearest.
            points.push(scaled(nearest(from, to), radius));
        } else if close(first, last) {
            // Two points so near each other would leave no time to turn from one to the next.
            points.push(middle(first, last, radius, side));
        } else {
            if length(from) > radius {
                points.push(first);
            }
            bend(first, last, radius, side, &mut points);
            if length(to) > radius {
                points.push(last);
            }
        }
        // The squares of the speeds: held in the turn, then reached from both ends.
        let turned = length([last[0] - first[0], last[1] - first[1]]).clamp(radius / 100, radius);
        let mut squares: Vec<i128> = points
            .iter()
            .map(|_| acceleration * radius / turned * radius)
            .collect();
        let gain = |a: Vector, b: Vector| 2 * acceleration * length([b[0] - a[0], b[1] - a[1]]);
        let mut before = (from, length(leaving).pow(2));
        for (point, square) in points.iter().zip(&mut squares) {
            *square = (*square).min(before.1 + gain(before.0, *point));
            before = (*point, *square);
        }
        let mut after = (to, length(arriving).pow(2));
        for (point, square) in points.iter().zip(&mut squares).rev() {
            *square = (*square).min(after.1 + gain(after.0, *point));
            after = (*point, *square);
        }
        points
            .iter()
            .zip(squares)
            .map(|(point, square)| {
                let [x, y] = unit(*point);
                let speed = isqrt(square) * side;
                Ok(Motion {
                    position_nm: *point,
                    velocity_um_s: [narrow((-y * speed) >> UNIT)?, narrow((x * speed) >> UNIT)?],
                })
            })
            .collect()
    }
}

impl Glide<'_> {
    /// Where the vessel is at a point of the glide, and its velocity, the place moving under it.
    fn motion(&self, knot: &Knot, time_ms: i64) -> Result<Motion, SpaceError> {
        let place = (self.stop.motion)(time_ms)?;
        let (from, up, spin) = match self.bearing {
            Bearing::Fixed(from) => (from, [0, 0], (0, 1)),
            Bearing::Around {
                body,
                parts: [height, left],
            } => {
                let centre = body.motion(time_ms)?;
                let up = unit(minus(&place, &centre));
                let from = [
                    (height * up[0] - left * up[1]) >> UNIT,
                    (height * up[1] + left * up[0]) >> UNIT,
                ];
                // The speed of the place around its body, for a radius.
                let radius = length(minus(&place, &centre)).max(1);
                (
                    from,
                    up,
                    (cross(up, difference(&place, &centre)) >> UNIT, radius),
                )
            }
        };
        let offset =
            [0, 1].map(|axis| (from[axis] * knot.away_nm + up[axis] * knot.rise_nm) >> UNIT);
        let along = self.sense * knot.speed_um_s;
        // The line turns with the place: its points move across it in proportion to their distance.
        let across = [-offset[1], offset[0]];
        let axis = |axis: usize| {
            narrow(
                i128::from(place.velocity_um_s[axis])
                    + ((from[axis] * along) >> UNIT)
                    + across[axis] * spin.0 / spin.1,
            )
        };
        Ok(Motion {
            position_nm: [0, 1].map(|axis| place.position_nm[axis] + offset[axis]),
            velocity_um_s: [axis(0)?, axis(1)?],
        })
    }
}

/// Whether a trajectory starts away from the centre of a body.
pub(crate) fn leaves(flown: &Trajectory, time_ms: i64, body: &Round) -> Result<bool, SpaceError> {
    let (vessel, body) = (flown.motion(0)?, body.motion(time_ms)?);
    Ok(dot(minus(&vessel, &body), difference(&vessel, &body)) > 0)
}

/// The direction that goes `up` for `aside`, two small numbers.
fn slope(up: i128, aside: i128) -> Vector {
    unit([up << UNIT, aside << UNIT])
}

/// Where a line from `from` touches the circle, going round it on `side`; below the circle,
/// right over `from`.
fn touch(from: Vector, radius: i128, side: i128) -> Vector {
    let away = length(from);
    if away <= radius {
        return scaled(from, radius);
    }
    // The angle from `from` to the point has the radius over the distance as its cosine.
    let [x, y] = unit(from);
    let cos = (radius << UNIT) / away;
    let sin = side * isqrt((1 << (2 * UNIT)) - cos * cos);
    scaled(
        [(x * cos - y * sin) >> UNIT, (y * cos + x * sin) >> UNIT],
        radius,
    )
}

/// Whether two directions are less than 45 degrees apart: its cosine is a little over 7/10.
fn close(from: Vector, to: Vector) -> bool {
    dot(unit(from), unit(to)) >> UNIT >= (7 << UNIT) / 10
}

/// The points between two points of a circle, at most an eighth of a turn apart.
fn bend(from: Vector, to: Vector, radius: i128, side: i128, points: &mut Vec<Vector>) {
    if close(from, to) {
        return;
    }
    let half = middle(from, to, radius, side);
    bend(from, half, radius, side, points);
    points.push(half);
    bend(half, to, radius, side, points);
}

/// The point half way between two points of a circle, going round on `side`.
fn middle(from: Vector, to: Vector, radius: i128, side: i128) -> Vector {
    let (a, b) = (unit(from), unit(to));
    let half = if dot(a, b) >= 0 {
        [a[0] + b[0], a[1] + b[1]]
    } else {
        // A quarter of a turn on from the first, and back from the last.
        [side * (b[1] - a[1]), side * (a[0] - b[0])]
    };
    scaled(half, radius)
}

/// The point of the segment nearest the origin.
fn nearest(from: Vector, to: Vector) -> Vector {
    let way = [to[0] - from[0], to[1] - from[1]];
    let ahead = unit(way);
    let along = (-dot(from, ahead) >> UNIT).clamp(0, length(way));
    [0, 1].map(|axis| from[axis] + ((ahead[axis] * along) >> UNIT))
}

pub(crate) fn minus(a: &Motion, b: &Motion) -> Vector {
    [0, 1].map(|axis| a.position_nm[axis] - b.position_nm[axis])
}

/// The velocity of `a` seen from `b`.
pub(crate) fn difference(a: &Motion, b: &Motion) -> Vector {
    [0, 1].map(|axis| i128::from(a.velocity_um_s[axis]) - i128::from(b.velocity_um_s[axis]))
}

fn narrow(speed: i128) -> Result<i64, SpaceError> {
    i64::try_from(speed).map_err(|_| SpaceError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::philox4x64_10;
    use crate::space::{orbit_motion, orbital_motion};

    const DAY_NDEG: i64 = 360_000_000_000;

    /// Reproducible pseudo-random integer from `low` to `high` (no global generator).
    fn between(i: u64, k: u64, low: i64, high: i64) -> i64 {
        let sample = philox4x64_10([i, k, 0, 0], [29, 5])[0];
        let width = u64::try_from(high - low + 1).unwrap();
        low + i64::try_from(sample % width).unwrap()
    }

    /// The mean motion of an orbit around a body whose gravity on the ground is drawn, in either
    /// sense.
    fn in_orbit(i: u64, k: u64, radius_m: i64, away_m: i64) -> i64 {
        let gravity = between(i, k, -25, 25);
        // In millionths of km3/s2.
        let mass = gravity.abs().max(1) * radius_m * radius_m / 1_000;
        orbital_motion(mass, away_m).unwrap() * gravity.signum()
    }

    /// A planet and its moon, whose sizes and distance are drawn.
    fn drawn_bodies(i: u64) -> Vec<Round> {
        let radius_m = between(i, 0, 400_000, 70_000_000);
        let moon_m = between(i, 1, 10_000, radius_m / 3);
        let away_m = between(i, 2, 4 * radius_m, 60 * radius_m);
        let motion = in_orbit(i, 3, radius_m, away_m);
        let orbit = (away_m, motion, between(i, 4, 0, DAY_NDEG - 1));
        Vec::from([
            Round::drawn(radius_m, None),
            Round::drawn(moon_m, Some(orbit)),
        ])
    }

    /// A place around a body: its kind, the body and its circle there.
    struct Site<'a> {
        body: &'a Round,
        kind: i64,
        circle: (i64, i64, i64),
    }

    impl<'a> Site<'a> {
        fn drawn(i: u64, k: u64, bodies: &'a [Round]) -> Self {
            let body = &bodies[usize::try_from(between(i, k, 0, 1)).unwrap()];
            let kind = between(i, k + 1, 0, 2);
            // On the ground, in a low orbit, or far from the body.
            let radius_m = match kind {
                0 => body.radius_m,
                1 => body.radius_m + body.radius_m * between(i, k + 2, 60, 900) / 1_000,
                _ => body.radius_m * between(i, k + 2, 3, 200),
            };
            let motion = match kind {
                0 => between(i, k + 3, -200, 200) * DAY_NDEG / 100,
                _ => in_orbit(i, k + 3, body.radius_m, radius_m),
            };
            let phase = between(i, k + 4, 0, DAY_NDEG - 1);
            Site {
                body,
                kind,
                circle: (radius_m, motion, phase),
            }
        }

        fn motion(&self, time_ms: i64) -> Result<Motion, SpaceError> {
            let around = orbit_motion(Some(self.circle), time_ms)?;
            Ok(self.body.motion(time_ms)?.plus(&around))
        }

        fn manner(&self) -> Manner<'a> {
            match self.kind {
                0 => Manner::Grazing(self.body),
                1 => Manner::Gentle(Some(self.body)),
                _ => Manner::Gentle(None),
            }
        }
    }

    /// BL-T05 (section 3.6): a drawn trip starts and ends exactly with its places, without a break
    /// and within its thrust, never goes through a body, and is always the same.
    #[test]
    fn bl_t05_drawn_routes_go_round_the_bodies() {
        let mut bent = 0;
        for i in 0..4_000 {
            let bodies = drawn_bodies(i);
            let (first, last) = (Site::drawn(i, 10, &bodies), Site::drawn(i, 20, &bodies));
            let departure_ms = between(i, 30, 0, 3_155_760_000_000);
            let route = Route {
                bodies: &bodies,
                acceleration_mm_s2: between(i, 31, 500, 30_000),
            };
            let (leaving, landing) = (|t| first.motion(t), |t| last.motion(t));
            let [from, to] = [
                (&leaving as &dyn Fn(_) -> _, first.manner()),
                (&landing, last.manner()),
            ]
            .map(|(motion, manner)| Stop {
                motion,
                manner,
                berth: i % 2 == 0,
            });
            let made = route.plan(&from, &to, departure_ms).expect("a way");
            assert_eq!(made, route.plan(&from, &to, departure_ms).unwrap(), "{i}");

            let landed = landing(departure_ms + made.duration_ms).unwrap();
            assert_eq!(made.motion(0).unwrap(), leaving(departure_ms).unwrap());
            assert_eq!(made.end().unwrap(), landed, "draw {i}");

            let limit = i128::from(route.acceleration_mm_s2) * 1_000_001 + 2;
            let legs = made.legs(0).unwrap();
            for pair in legs.windows(2) {
                assert_eq!(pair[0].end_ms, pair[1].start_ms, "draw {i}");
                let before = made.at(pair[0].end_ms - 1).unwrap();
                let after = made.at(pair[1].start_ms).unwrap();
                let step = route.acceleration_mm_s2 / 500 + 3;
                let (slow, fast) = (before.1, after.1);
                assert!(slow.0.abs_diff(fast.0) <= step.unsigned_abs(), "draw {i}");
                assert!(slow.1.abs_diff(fast.1) <= step.unsigned_abs(), "draw {i}");
                let moved = i128::from(before.0.x_m - after.0.x_m).pow(2)
                    + i128::from(before.0.y_m - after.0.y_m).pow(2);
                let gone = i128::from(slow.0).pow(2) + i128::from(slow.1).pow(2);
                assert!(isqrt(moved) <= isqrt(gone) / 1_000_000 + 3, "draw {i}");
            }
            for (x, y) in legs.iter().map(|leg| leg.thrust_nm_s2) {
                let thrust = isqrt(i128::from(x).pow(2) + i128::from(y).pow(2));
                assert!(thrust <= limit, "draw {i}: {thrust} over {limit}");
            }

            // A far place drawn inside a body.
            let sunk = |motion: Motion, time_ms| {
                bodies.iter().any(|body| {
                    let centre = body.motion(time_ms).unwrap();
                    let height = length(minus(&motion, &centre)) / NM_PER_M;
                    height < i128::from(body.radius_m) - 100
                })
            };
            if sunk(made.motion(0).unwrap(), departure_ms)
                || sunk(landed, departure_ms + made.duration_ms)
            {
                continue;
            }
            for step in 0..=1_000 {
                let at = made.duration_ms * step / 1_000;
                let vessel = made.motion(at).unwrap();
                for (rank, body) in bodies.iter().enumerate() {
                    let centre = body.motion(departure_ms + at).unwrap();
                    let height = length(minus(&vessel, &centre)) / NM_PER_M;
                    assert!(
                        height >= i128::from(body.radius_m) - 1_100,
                        "draw {i}: {height} m from body {rank} of {} m, at {step}",
                        body.radius_m
                    );
                }
            }
            let direct = route.straight(made.motion(0).unwrap(), departure_ms, &landing);
            if route.met(&direct.unwrap(), departure_ms).unwrap().is_some() {
                bent += 1;
            }
        }
        assert!(bent > 300, "{bent} ways bent");
    }

    /// BL-T08 (section 3.6): whatever the destination, a vessel rises 3 m straight up, then
    /// climbs neither straight up nor along the ground.
    #[test]
    fn bl_t08_a_takeoff_climbs_on_a_slope() {
        let bodies = [Round::drawn(6_371_000, None)];
        let ground = |phase| move |t| orbit_motion(Some((6_371_000, 4_178_000, phase)), t);
        let base = ground(0);
        for ways in 0..24 {
            let far = (384_400_000, 152_504, DAY_NDEG / 24 * ways);
            let there = |t| orbit_motion(Some(far), t);
            let route = Route {
                bodies: &bodies,
                acceleration_mm_s2: 9_810,
            };
            let [from, to] = [
                (&base as &dyn Fn(_) -> _, Manner::Grazing(&bodies[0])),
                (&there, Manner::Gentle(None)),
            ]
            .map(|(motion, manner)| Stop {
                motion,
                manner,
                berth: false,
            });
            let made = route.plan(&from, &to, 0).expect("a way");
            // Height and way over the ground, in metres, in the frame that turns with the base.
            let flown = |time_ms| {
                let place = base(time_ms).unwrap();
                let up = unit(place.position_nm);
                let gone = minus(&made.motion(time_ms).unwrap(), &place);
                [dot(gone, up), cross(up, gone).abs()].map(|way| (way >> UNIT) / NM_PER_M)
            };
            for time_ms in (0..=RISE_MS).step_by(5_000) {
                let [height, aside] = flown(time_ms);
                assert!(
                    height <= 4 && aside < 1,
                    "{ways}: {height} m up, {aside} m on"
                );
            }
            let mut climbed = 0;
            for time_ms in (0..600_000).step_by(5_000) {
                let [height, aside] = flown(time_ms);
                if (5_000..40_000).contains(&height) {
                    climbed += 1;
                    assert!(
                        height * 5 > aside * 2,
                        "{ways}: {height} m up, {aside} m on"
                    );
                    assert!(
                        aside * 5 > height * 2,
                        "{ways}: {height} m up, {aside} m on"
                    );
                }
            }
            assert!(climbed > 5, "{ways}: {climbed}");
        }
    }

    /// BL-T09 (section 3.6): from the ground, a station or a jump, a vessel is 3 km from its berth
    /// at 69 m/s at most, then slows down evenly to nothing; on the ground, 3 m above it, and sets
    /// down straight.
    #[test]
    fn bl_t09_the_last_way_to_a_berth_is_slow_and_even() {
        let bodies = [Round::drawn(6_371_000, None)];
        let circle = |radius, motion| move |t| orbit_motion(Some((radius, motion, 0)), t);
        let (base, station) = (circle(6_371_000, 4_178_000), circle(42_164_000, 4_178_000));
        let far = |t| orbit_motion(Some((200_000_000, 0, DAY_NDEG / 8)), t);
        let far: (&dyn Fn(_) -> _, _) = (&far, Manner::Sharp);
        let base: (&dyn Fn(_) -> _, _) = (&base, Manner::Grazing(&bodies[0]));
        let station: (&dyn Fn(_) -> _, _) = (&station, Manner::Gentle(Some(&bodies[0])));
        let other = |t| orbit_motion(Some((6_371_000, 4_178_000, DAY_NDEG / 3)), t);
        let other: (&dyn Fn(_) -> _, _) = (&other, Manner::Grazing(&bodies[0]));
        for (from, to, rise_ms) in [
            (far, base, RISE_MS),
            (base, other, RISE_MS),
            (far, station, 0),
            (station, base, RISE_MS),
            (base, station, 0),
        ] {
            let route = Route {
                bodies: &bodies,
                acceleration_mm_s2: 9_810,
            };
            let [from, to] = [from, to].map(|(motion, manner)| Stop {
                motion,
                manner,
                berth: true,
            });
            let made = route.plan(&from, &to, 0).expect("a way");
            let left = |lead_ms| {
                let time_ms = made.duration_ms - lead_ms;
                let (vessel, place) =
                    (made.motion(time_ms).unwrap(), (to.motion)(time_ms).unwrap());
                (
                    length(minus(&vessel, &place)),
                    length(difference(&vessel, &place)),
                )
            };
            assert!(left(rise_ms + FINAL_MS + 60_000).0 > FINAL_NM);
            let mut before = FINAL_UM_S;
            for step in (0..200).rev() {
                let lead_ms = rise_ms + step * FINAL_MS / 200;
                let (away, speed) = left(lead_ms);
                assert!(away <= FINAL_NM + RISE_NM, "{lead_ms} ms before: {away}");
                assert!(speed <= before + 30_000, "{lead_ms} ms before: {speed}");
                let even = FINAL_UM_S * i128::from(step) / 200;
                assert!(
                    speed.abs_diff(even) < 60_000,
                    "{lead_ms} ms before: {speed}, {even}"
                );
                before = speed;
            }
            for lead_ms in (0..=rise_ms).step_by(5_000) {
                let time_ms = made.duration_ms - lead_ms;
                let place = (to.motion)(time_ms).unwrap();
                let up = unit(place.position_nm);
                let gone = minus(&made.motion(time_ms).unwrap(), &place);
                let [height, aside] =
                    [dot(gone, up), cross(up, gone).abs()].map(|way| (way >> UNIT) / NM_PER_M);
                assert!(
                    height <= 4 && aside < 1,
                    "{lead_ms}: {height} m up, {aside} m on"
                );
            }
        }
    }

    /// A hop from a base to another of the same body climbs straight towards it, turns level
    /// round the body, and comes down on a straight line onto it: seen from the ground, it never
    /// turns back, never climbs again once it comes down, and comes down along a line that does
    /// not turn.
    #[test]
    fn bl_t10_a_hop_climbs_turns_level_and_comes_down_straight() {
        let bodies = [Round::drawn(6_371_000, None)];
        let base = |phase| move |t| orbit_motion(Some((6_371_000, 4_178_000, phase)), t);
        for phase in [DAY_NDEG / 50, DAY_NDEG / 8, DAY_NDEG / 3, DAY_NDEG * 9 / 20] {
            let (from, to) = (base(0), base(phase));
            let route = Route {
                bodies: &bodies,
                acceleration_mm_s2: 9_810,
            };
            let [from, to] = [&from as &dyn Fn(_) -> _, &to].map(|motion| Stop {
                motion,
                manner: Manner::Grazing(&bodies[0]),
                berth: true,
            });
            let hop = route.hop(&from, &to, &bodies[0], 0).unwrap();
            let made = hop.expect("a hop");
            // Seen from the ground: turned back by the turn of the ground since the departure.
            let start = unit((from.motion)(0).unwrap().position_nm);
            let seen = |time_ms| {
                let up = unit((from.motion)(time_ms).unwrap().position_nm);
                let (cos, sin) = (dot(up, start) >> UNIT, cross(up, start) >> UNIT);
                let [x, y] = made.motion(time_ms).unwrap().position_nm;
                [(x * cos - y * sin) >> UNIT, (x * sin + y * cos) >> UNIT]
            };
            let ground = 6_371_000 * NM_PER_M;
            let there = unit((to.motion)(0).unwrap().position_nm);
            let target = [(there[0] * ground) >> UNIT, (there[1] * ground) >> UNIT];
            let (mut height, mut going, mut down, mut line) = (0, start, false, None);
            for time_ms in (RISE_MS..made.duration_ms - RISE_MS).step_by(10_000) {
                let at = seen(time_ms);
                let now = length(at) - ground;
                down |= now < height - NM_PER_M;
                assert!(
                    !down || now <= height + NM_PER_M,
                    "{phase}, {time_ms}: climbs again"
                );
                let way = unit(at);
                assert!(cross(going, way) >= 0, "{phase}, {time_ms}: turns back");
                if now < (100_000 * NM_PER_M).min(height / 3) && down {
                    let towards = unit(minus_of(target, at));
                    let first = *line.get_or_insert(towards);
                    assert!(
                        (cross(first, minus_of(at, target)) >> UNIT).abs() < 100 * NM_PER_M,
                        "{phase}, {time_ms}: the last line turns"
                    );
                }
                (height, going) = (height.max(now), way);
            }
            assert!(line.is_some(), "{phase}: no last line");
        }
    }

    fn minus_of(a: Vector, b: Vector) -> Vector {
        [a[0] - b[0], a[1] - b[1]]
    }
}
