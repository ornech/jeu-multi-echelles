//! A hop from the ground of a body to its ground again (specs/noyau/trajectoire-a-bascule-libre.md,
//! 3.6): one smooth way, drawn in the frame that turns with the ground, flown with one profile of
//! speed. The vessel rises 3 m, climbs on a straight line towards where it goes, turns over the
//! body on wide arcs, comes down on a straight line onto the base, and sets down 3 m: its thrust
//! never turns about but on the arcs, slowly.

use alloc::vec::Vec;

use super::{GroundKinematicProfile, RISE_NM, Route, STEP_MS, Stop, narrow};
use crate::space::{FULL_TURN_NDEG, Round, SpaceError, cos_sin};
use crate::trajectory::{Motion, Trajectory};
use crate::vector::{UNIT, Vector, cross, dot, isqrt, length, unit};

/// The way climbs at most this share of the radius of the body over it before it turns level.
/// The share of the thrust, in tenths, that turns the vessel on an arc: with the share that
/// speeds it up or slows it down, and the turn of the ground under it, within its thrust.
const LATERAL_TENTHS: i128 = 3;
/// The points the trajectory is drawn through are at least this far apart, in µs.
const SHORTEST_KNOT_US: i128 = 2_000_000;
/// How many points the speed is reckoned at along the way, besides its marks.
const SPEED_POINTS: i128 = 4_096;
/// How many points the last way to a berth is reckoned at.
const GENTLE_POINTS: i128 = 16;
/// The trajectory is drawn through at most this many points.
const MOST_KNOTS: i128 = 128;
/// The level way round the body is drawn by steps of at most this angle, in nanodegrees.
const LEVEL_STEP_NDEG: i128 = 15_000_000_000;
/// Nanodegrees in a radian: 180·10^9/π.
const NDEG_PER_RADIAN: i128 = 57_295_779_513;
/// The places of a hop turn alike when their turns differ by at most this share.
const ALIKE_SHARE: i128 = 1_000;

/// A part of the way: a straight line, or an arc turning from one line to the next.
enum Piece {
    Line {
        from: Vector,
        way: Vector,
        length: i128,
    },
    Arc {
        centre: Vector,
        /// From the centre to the start of the arc.
        start: Vector,
        /// The way at the start of the arc.
        way: Vector,
        /// 1 turning left, -1 right.
        turn: i128,
        radius: i128,
        length: i128,
    },
}

impl Piece {
    fn length(&self) -> i128 {
        match self {
            Piece::Line { length, .. } | Piece::Arc { length, .. } => *length,
        }
    }

    /// The point `along` the piece, and the way there.
    fn at(&self, along: i128) -> (Vector, Vector) {
        match *self {
            Piece::Line { from, way, .. } => (plus(from, stretched(way, along)), way),
            Piece::Arc {
                centre,
                start,
                way,
                turn,
                radius,
                ..
            } => {
                let angle = (turn * ((along << UNIT) / radius.max(1)) * NDEG_PER_RADIAN) >> UNIT;
                let [start, way] = [start, way].map(|part| spun(part, angle).unwrap_or(part));
                (plus(centre, start), way)
            }
        }
    }
}

/// The way of a hop, in the frame of the ground at the departure, from the body's centre.
struct Way {
    pieces: Vec<Piece>,
}

impl Way {
    fn length(&self) -> i128 {
        self.pieces.iter().map(Piece::length).sum()
    }

    fn at(&self, mut along: i128) -> (Vector, Vector) {
        for piece in &self.pieces {
            if along <= piece.length() {
                return piece.at(along);
            }
            along -= piece.length();
        }
        let last = self.pieces.last().map_or(0, Piece::length);
        self.pieces
            .last()
            .map_or(([0, 0], [0, 0]), |piece| piece.at(last))
    }

    /// Where each arc starts and ends along the way, with its radius.
    fn arcs(&self) -> Vec<(i128, i128, i128)> {
        let mut gone = 0;
        let mut arcs = Vec::new();
        for piece in &self.pieces {
            if let Piece::Arc { radius, length, .. } = piece {
                arcs.push((gone, gone + length, *radius));
            }
            gone += piece.length();
        }
        arcs
    }
}

/// The frame that turns with the ground of the body, as it was at the departure.
struct Frame<'a> {
    stop: &'a Stop<'a>,
    body: &'a Round,
    up: Vector,
}

impl Frame<'_> {
    /// The motion of the point `position`, moving at `velocity` in the frame, at `time_ms`.
    fn motion(
        &self,
        position: Vector,
        velocity: Vector,
        time_ms: i64,
    ) -> Result<Motion, SpaceError> {
        let centre = self.body.motion(time_ms)?;
        let place = (self.stop.motion)(time_ms)?;
        let out = minus(place.position_nm, centre.position_nm);
        let up = unit(out);
        let (cos, sin) = (dot(self.up, up) >> UNIT, cross(self.up, up) >> UNIT);
        let at = turned(position, cos, sin);
        let gone = turned(velocity, cos, sin);
        let spin = cross(up, minus(velocity_of(&place), velocity_of(&centre))) >> UNIT;
        let radius = length(out).max(1);
        let axis = |axis: usize| {
            let across = [-at[1], at[0]][axis];
            narrow(i128::from(centre.velocity_um_s[axis]) + gone[axis] + across * spin / radius)
        };
        Ok(Motion {
            position_nm: [0, 1].map(|axis| centre.position_nm[axis] + at[axis]),
            velocity_um_s: [axis(0)?, axis(1)?],
        })
    }
}

impl Route<'_> {
    /// The hop from `from` to `to`, both on the ground of `body` and turning alike with it; none
    /// when their ground turns unlike, when its arcs cannot be drawn, or when the thrust cannot
    /// hold its way.
    pub(super) fn hop(
        &self,
        from: &Stop<'_>,
        to: &Stop<'_>,
        body: &Round,
        departure_ms: i64,
    ) -> Result<Option<Trajectory>, SpaceError> {
        let centre = body.motion(departure_ms)?;
        let (start, there) = ((from.motion)(departure_ms)?, (to.motion)(departure_ms)?);
        let [a, b] = [&start, &there].map(|place| minus(place.position_nm, centre.position_nm));
        let [turn_a, turn_b] = [&start, &there].map(|place| turn_rate(place, &centre));
        if (turn_a - turn_b).abs() > (turn_a.abs() / ALIKE_SHARE).max(2) {
            return Ok(None);
        }
        let radius = i128::from(body.radius_m) * super::NM_PER_M;
        let Some(way) = way(
            a,
            b,
            radius,
            self.ground_clearance_percent,
            &self.ground_kinematics,
            self.departure_calibration.map_or(RISE_NM, |value| {
                i128::from(value.lift_height_m) * super::NM_PER_M
            }),
        ) else {
            return Ok(None);
        };
        let profile = self.profile(&way, to.berth);
        let Some(&(_, _, total_us)) = profile.last() else {
            return Ok(None);
        };
        let frame = Frame {
            stop: from,
            body,
            up: unit(a),
        };
        let step_us = (total_us / MOST_KNOTS).max(STEP_MS * 1_000);
        let mut made = Trajectory::starting(start);
        let mut last_ms = 0;
        let mut last_us = i128::MIN / 2;
        let rise_ms = self
            .departure_calibration
            .map_or(self.ground_kinematics.rise_duration_ms, |value| {
                value.lift_duration_ms
            });
        let hover_ms = self
            .departure_calibration
            .map_or(0, |value| value.hover_duration_ms);
        if hover_ms > 0 {
            let (low, _) = way.at(0);
            let lifted = frame.motion(low, [0, 0], departure_ms + rise_ms)?;
            if !made.join(lifted, rise_ms, self.acceleration_mm_s2)? {
                return Ok(None);
            }
            let hovering = frame.motion(low, [0, 0], departure_ms + rise_ms + hover_ms)?;
            if !made.join(hovering, rise_ms + hover_ms, self.acceleration_mm_s2)? {
                return Ok(None);
            }
            last_ms = rise_ms + hover_ms;
            last_us = 0;
        }
        let count = profile.len();
        for (rank, &(along, speed, time_us)) in profile.iter().enumerate() {
            if hover_ms > 0 && rank == 0 {
                continue;
            }
            let marked = rank == 0 || rank + 1 == count || along < 0;
            let gap_us = time_us - last_us;
            if gap_us < if marked { SHORTEST_KNOT_US } else { step_us } && rank + 1 != count {
                continue;
            }
            // The point is drawn at the whole millisecond before it is reached.
            let early_us = time_us % 1_000;
            let along = along.abs() - speed * early_us / 1_000;
            let elapsed_ms = i64::try_from(time_us / 1_000).map_err(|_| SpaceError::Overflow)?
                + rise_ms
                + hover_ms;
            let (position, heading) = way.at(along.max(0));
            let velocity = heading.map(|axis| (axis * speed) >> UNIT);
            let next = frame.motion(position, velocity, departure_ms + elapsed_ms)?;
            if !made.join(next, elapsed_ms, self.acceleration_mm_s2)? {
                return Ok(None);
            }
            (last_ms, last_us) = (elapsed_ms, time_us);
        }
        let landing_ms = last_ms + self.ground_kinematics.rise_duration_ms;
        let landed = (to.motion)(departure_ms + landing_ms)?;
        if !made.join(landed, landing_ms, self.acceleration_mm_s2)? {
            return Ok(None);
        }
        Ok(self.met(&made, departure_ms)?.is_none().then_some(made))
    }

    /// The speed along `way` and the time it takes there, in µs: (along, speed, time) at each
    /// point, a point that must be drawn through with a negative along.
    fn profile(&self, way: &Way, berth: bool) -> Vec<(i128, i128, i128)> {
        let acceleration = i128::from(self.acceleration_mm_s2);
        let held = acceleration * self.ground_kinematics.held_thrust_tenths / 10;
        let lateral = acceleration * LATERAL_TENTHS / 10;
        let whole = way.length();
        let arcs = way.arcs();
        let braking_distance = if berth {
            self.ground_kinematics.braking_distance_nm.min(whole)
        } else {
            0
        };
        // The square of the speed `left` from the berth it lands on.
        let landing = |left: i128| {
            if !berth {
                2 * held * left
            } else if left <= self.ground_kinematics.final_distance_nm {
                self.ground_kinematics.final_entry_speed_um_s
                    * self.ground_kinematics.final_entry_speed_um_s
                    * left
                    / self.ground_kinematics.final_distance_nm
            } else {
                let braking_left = if braking_distance > 0 {
                    left.min(braking_distance)
                } else {
                    left
                };
                self.ground_kinematics.final_entry_speed_um_s
                    * self.ground_kinematics.final_entry_speed_um_s
                    + 2 * held * (braking_left - self.ground_kinematics.final_distance_nm)
            }
        };
        let speed = |along: i128| {
            let mut square = (2 * held * along).min(landing(whole - along));
            // The climb and the descent are held at the speed of their arcs: the vessel speeds
            // up only on its way up, and only slows down on its way down.
            let count = arcs.len();
            for (rank, &(start, end, radius)) in arcs.iter().enumerate() {
                let before = if rank == 0 { 0 } else { start - along };
                let after = if rank + 1 == count { 0 } else { along - end };
                square = square.min(lateral * radius + 2 * held * before.max(after).max(0));
            }
            isqrt(square.max(0))
        };
        let mut points: Vec<(i128, bool)> = (0..=SPEED_POINTS)
            .map(|rank| (whole * rank / SPEED_POINTS, false))
            .collect();
        for rank in 1..=GENTLE_POINTS {
            let near =
                self.ground_kinematics.final_distance_nm.min(whole / 2) * rank / GENTLE_POINTS;
            points.push((whole - near, berth));
        }
        for &(start, end, _) in &arcs {
            points.extend([(start, true), (end, true)]);
        }
        points.sort_unstable();
        points.dedup_by(|next, kept| {
            let same = next.0 == kept.0;
            kept.1 |= same && next.1;
            same
        });
        let mut profile = Vec::with_capacity(points.len());
        let (mut before, mut was, mut time_us) = (0, 0, 0);
        for (along, marked) in points {
            let now = speed(along);
            if along > before {
                time_us += 2_000 * (along - before) / (was + now).max(1);
            }
            profile.push((if marked { -along } else { along }, now, time_us));
            (before, was) = (along, now);
        }
        profile
    }
}

/// The way from the point 3 m over `a` to the point 3 m over `b`, both on the ground of a body of
/// `radius`, from its centre: a straight climb towards `b`, a level arc round the body when the
/// climb would go too high, and a straight descent onto `b`. None when its lines do not meet.
fn way(
    a: Vector,
    b: Vector,
    radius: i128,
    clearance_percent: i128,
    profile: &GroundKinematicProfile,
    lift_nm: i128,
) -> Option<Way> {
    let side = if cross(a, b) >= 0 { 1 } else { -1 };
    let low = |ground: Vector, height| plus(ground, stretched(unit(ground), height));
    let (low_a, low_b) = (low(a, lift_nm), low(b, RISE_NM));
    let climb = sloped(unit(a), side, profile.departure_climb_ratio);
    let descent = sloped(unit(b), -side, profile.arrival_descent_ratio);
    if let Some((there, back)) = meet(low_a, climb, low_b, descent)
        && there > 0
        && back > 0
    {
        let corner = plus(low_a, stretched(climb, there));
        if length(corner) - radius <= radius * clearance_percent / 100 {
            let corners = [low_a, corner, low_b];
            return Some(Way {
                pieces: rounded(&corners, &[0, there.min(back) / 2, 0]),
            });
        }
    }
    let (corners, cuts) = level(
        low_a,
        climb,
        low_b,
        descent,
        side,
        radius,
        clearance_percent,
    )?;
    Some(Way {
        pieces: rounded(&corners, &cuts),
    })
}

/// The corners of a way that turns level round the body, a share of its `radius` over it,
/// between its climb from `low_a` and its descent onto `low_b`, and how far before each its arc
/// starts. The level way is drawn by lines touching the circle at even steps: rounded from one
/// touching point to the next, it is that circle.
fn level(
    low_a: Vector,
    climb: Vector,
    low_b: Vector,
    descent: Vector,
    side: i128,
    radius: i128,
    clearance_percent: i128,
) -> Option<(Vec<Vector>, Vec<i128>)> {
    let high = radius + radius * clearance_percent / 100;
    let first = unit(reaching(low_a, climb, high)?);
    let last = unit(reaching(low_b, descent, high)?);
    let span = swept(first, last, side)?;
    let steps = ((span + LEVEL_STEP_NDEG - 1) / LEVEL_STEP_NDEG).max(2);
    let touching: Vec<Vector> = (1..steps)
        .map(|rank| spun(first, side * rank * span / steps))
        .collect::<Option<_>>()?;
    let tangent = |up: Vector| (stretched(up, high), perpendicular(up, side));
    let (mut corners, mut cuts) = (Vec::from([low_a]), Vec::from([0]));
    let (point, along) = tangent(*touching.first()?);
    let (out, before) = meet(low_a, climb, point, along)?;
    if out <= 0 || before >= 0 {
        return None;
    }
    corners.push(plus(low_a, stretched(climb, out)));
    cuts.push((out / 2).min(-before));
    for pair in touching.windows(2) {
        let ((point, along), (next, onward)) = (tangent(pair[0]), tangent(pair[1]));
        let (half, _) = meet(point, along, next, onward)?;
        corners.push(plus(point, stretched(along, half)));
        cuts.push(half);
    }
    let (point, along) = tangent(*touching.last()?);
    let (after, back) = meet(point, along, low_b, descent)?;
    if after <= 0 || back <= 0 {
        return None;
    }
    corners.push(plus(point, stretched(along, after)));
    cuts.extend([after.min(back / 2), 0]);
    corners.push(low_b);
    Some((corners, cuts))
}

/// Where the line from `from` along `way` first reaches `high` from the centre, `from` within.
fn reaching(from: Vector, way: Vector, high: i128) -> Option<Vector> {
    let ahead = dot(from, way) >> UNIT;
    let square = ahead * ahead - dot(from, from) + high * high;
    (square >= 0).then(|| plus(from, stretched(way, isqrt(square) - ahead)))
}

/// The pieces of the way through `corners`: straight lines, each corner rounded by an arc that
/// starts its `cuts` before it.
fn rounded(corners: &[Vector], cuts: &[i128]) -> Vec<Piece> {
    let ways: Vec<(Vector, i128)> = corners
        .windows(2)
        .map(|pair| {
            let gone = minus(pair[1], pair[0]);
            (unit(gone), length(gone))
        })
        .collect();
    let mut pieces = Vec::new();
    for (rank, &(way, long)) in ways.iter().enumerate() {
        let (cut_in, cut_out) = (cuts[rank], cuts[rank + 1]);
        if long > cut_in + cut_out {
            pieces.push(Piece::Line {
                from: plus(corners[rank], stretched(way, cut_in)),
                way,
                length: long - cut_in - cut_out,
            });
        }
        if let Some(&(next, _)) = ways.get(rank + 1) {
            pieces.extend(arc(corners[rank + 1], way, next, cut_out));
        }
    }
    pieces
}

/// The arc rounding the corner at `corner` from `way` to `next`, starting `cut` before it.
fn arc(corner: Vector, way: Vector, next: Vector, cut: i128) -> Option<Piece> {
    let (cos, sin) = (dot(way, next) >> UNIT, cross(way, next) >> UNIT);
    if sin == 0 || cut == 0 {
        return None;
    }
    let turn = sin.signum();
    let radius = cut * ((1 << UNIT) + cos) / sin.abs();
    let begin = minus(corner, stretched(way, cut));
    let centre = plus(begin, stretched(perpendicular(way, turn), radius));
    let length = (radius * ((swept(way, next, turn)? << UNIT) / NDEG_PER_RADIAN)) >> UNIT;
    Some(Piece::Arc {
        centre,
        start: minus(begin, centre),
        way,
        turn,
        radius,
        length,
    })
}

/// The angle, in nanodegrees, `from` turns to the left for `turn` 1, to the right for -1, to
/// reach `to`: at most half a turn, found by halves.
fn swept(from: Vector, to: Vector, turn: i128) -> Option<i128> {
    let (mut low, mut high) = (0, i128::from(FULL_TURN_NDEG) / 2);
    while high - low > 1 {
        let middle = (low + high) / 2;
        if cross(spun(from, turn * middle)?, to) * turn > 0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(high)
}

/// `way` turned by `angle` nanodegrees, to the left when positive.
fn spun(way: Vector, angle: i128) -> Option<Vector> {
    let angle = angle.rem_euclid(i128::from(FULL_TURN_NDEG));
    let (cos, sin) = cos_sin(i64::try_from(angle).ok()?);
    Some(rotated(way, cos, sin))
}

/// Where the lines from `p` along `d` and from `q` along `e` meet: how far along each.
fn meet(p: Vector, d: Vector, q: Vector, e: Vector) -> Option<(i128, i128)> {
    let across = cross(d, e) >> UNIT;
    if across.abs() < 1 << (UNIT / 2) {
        return None;
    }
    let gap = minus(q, p);
    Some((cross(gap, e) / across, cross(gap, d) / across))
}

/// The turn of `place` around `centre`, in 2^-40 of its speed across for a nanometre away.
fn turn_rate(place: &Motion, centre: &Motion) -> i128 {
    let out = minus(place.position_nm, centre.position_nm);
    cross(unit(out), minus(velocity_of(place), velocity_of(centre))) / length(out).max(1)
}

/// One up for `ratio` along the ground, to the `side` of `up`.
fn sloped(up: Vector, side: i128, ratio: i128) -> Vector {
    let along = perpendicular(up, side);
    unit(plus(up, along.map(|axis| axis * ratio)))
}

/// `way` turned a quarter of a turn to the left for `side` 1, to the right for -1.
fn perpendicular(way: Vector, side: i128) -> Vector {
    [-way[1] * side, way[0] * side]
}

/// `vector` turned by the angle of cosine `cos` and sine `sin`, in units of 2^-62.
fn rotated(vector: Vector, cos: i128, sin: i128) -> Vector {
    [
        (vector[0] * cos - vector[1] * sin) >> 62,
        (vector[0] * sin + vector[1] * cos) >> 62,
    ]
}

/// `vector` turned by the angle of cosine `cos` and sine `sin`, in units of 2^-40.
fn turned(vector: Vector, cos: i128, sin: i128) -> Vector {
    [
        (vector[0] * cos - vector[1] * sin) >> UNIT,
        (vector[0] * sin + vector[1] * cos) >> UNIT,
    ]
}

fn stretched(way: Vector, long: i128) -> Vector {
    way.map(|axis| (axis * long) >> UNIT)
}

fn plus(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1]]
}

fn minus(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1]]
}

fn velocity_of(motion: &Motion) -> Vector {
    motion.velocity_um_s.map(i128::from)
}
