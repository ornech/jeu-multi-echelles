//! Global time parameterization of a fixed spatial path (third-order TOPP).
//!
//! The unknown is `h(u) = (du/dt)^2` along the native path parameter `u`, so
//!
//! - velocity      `v = p' sqrt(h)`
//! - acceleration  `a = p'' h + p' h' / 2`
//! - jerk          `j = sqrt(h) (p''' h + 3/2 p'' h' + p' h'' / 2)`
//!
//! plus the terms of the rotating body frame. `h` is a cubic spline: speed and
//! acceleration are continuous by construction. Flight time is minimized under
//! the vector acceleration and jerk limits, all together, by a log-barrier
//! Newton method on a banded system; no local speed cap is ever introduced.
//!
//! Working in `u` instead of arc length matters at planned stops: there the
//! path derivative vanishes with the distance cubed, curvature per metre is
//! unbounded, yet every expression above stays finite.

use super::{Vec3, add, cross, dot, length, mul, sub};
use alloc::vec::Vec;

/// Position and its first three derivatives with respect to `u`.
pub(super) type PathJet = [Vec3; 4];

/// Share of each limit kept back while optimizing, so that the profile stays
/// inside the exact limit between two control points.
const INTERPOLATION_RESERVE: f64 = 2e-3;
const POINTS_PER_CELL: usize = 4;
/// Four-point Gauss-Lobatto rule on [0, 1].
const LOBATTO_AT: [f64; 4] = [0.0, 0.276_393_202_250_021, 0.723_606_797_749_979, 1.0];
const LOBATTO_WEIGHT: [f64; 4] = [1.0 / 12.0, 5.0 / 12.0, 5.0 / 12.0, 1.0 / 12.0];
const CHECKS_PER_CELL: usize = 12;
const MAXIMUM_REFINEMENTS: usize = 4;
const MAXIMUM_NEWTON_STEPS: usize = 600;
/// Accepted distance to the optimum, as a share of the flight time.
const RELATIVE_GAP: f64 = 2e-4;
const BARRIER_REDUCTION: f64 = 0.12;
const ENVELOPE_WINDOW: f64 = 0.97;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TimingError {
    /// The imposed initial state already breaks a limit, at any pace.
    InitialStateInfeasible,
    /// The imposed arrival state already breaks a limit, at any pace.
    ArrivalStateInfeasible,
    /// The method stalled. Says nothing about the physics of the path.
    NumericalFailure,
    /// The bounded number of steps was spent before convergence.
    BudgetExceeded,
}

#[derive(Clone, Copy)]
pub(super) struct TimingLimits {
    pub acceleration_m_s2: f64,
    pub jerk_m_s3: f64,
    /// Rotation of the body frame around its z axis.
    pub spin_rad_s: f64,
}

/// Motion imposed at the end of a path that is left without stopping.
#[derive(Clone, Copy)]
pub(super) struct Arrival {
    pub speed_m_s: f64,
    /// Along the path, negative when braking.
    pub acceleration_m_s2: f64,
}

#[derive(Clone, Copy)]
pub(super) struct TimingState {
    pub leg: usize,
    pub u: f64,
    pub position: Vec3,
    /// Velocity and acceleration relative to the body, in the body frame.
    pub velocity: Vec3,
    pub acceleration: Vec3,
    /// Inertial acceleration and jerk as shares of their limits.
    pub acceleration_use: f64,
    pub jerk_use: f64,
}

impl TimingState {
    pub(super) fn jerk_limited(&self) -> bool {
        self.jerk_use >= ENVELOPE_WINDOW && self.jerk_use >= self.acceleration_use
    }
}

#[derive(Clone, Copy)]
struct Cell {
    start: f64,
    span: f64,
    /// `h` on the cell, as a polynomial of the fraction travelled.
    h: [f64; 4],
    start_time_s: f64,
    duration_s: f64,
}

struct Section {
    first_leg: usize,
    cells: Vec<Cell>,
    start_time_s: f64,
}

pub(super) struct PathTiming {
    sections: Vec<Section>,
    limits: TimingLimits,
    pub duration_s: f64,
    /// Spent on the whole path, against `MAXIMUM_NEWTON_STEPS`.
    newton_steps: usize,
}

struct Point {
    first: usize,
    basis: [[f64; 3]; 4],
    weight: f64,
    jet: PathJet,
}

#[derive(Clone, Copy)]
struct Motion {
    acceleration: Vec3,
    jerk: Vec3,
}

fn spin_cross(v: Vec3, spin: f64) -> Vec3 {
    cross([0.0, 0.0, spin], v)
}

fn motion(jet: &PathJet, [h, h1, h2]: [f64; 3], spin: f64) -> Motion {
    let root = h.max(0.0).sqrt();
    let relative = add(mul(jet[2], h), mul(jet[1], 0.5 * h1));
    let shape = add(
        mul(jet[3], h),
        add(mul(jet[2], 1.5 * h1), mul(jet[1], 0.5 * h2)),
    );
    let centrifugal = spin_cross(spin_cross(jet[0], spin), spin);
    let turning = spin_cross(jet[1], spin);
    Motion {
        acceleration: add(add(relative, mul(turning, 2.0 * root)), centrifugal),
        jerk: add(
            add(mul(shape, root), mul(spin_cross(relative, spin), 3.0)),
            add(
                mul(spin_cross(turning, spin), 3.0 * root),
                spin_cross(centrifugal, spin),
            ),
        ),
    }
}

/// Adds `-log(1 - |r|^2 / limit^2)` with its derivatives in `(h, h', h'')`.
/// `curved` receives the part of the Hessian that may be indefinite.
struct Barrier {
    value: f64,
    gradient: [f64; 3],
    convex: [[f64; 3]; 3],
    curved: [[f64; 3]; 3],
}

impl Barrier {
    fn add_norm_limit(
        &mut self,
        residual: Vec3,
        jacobian: [Vec3; 3],
        second_h: [Vec3; 3],
        limit: f64,
    ) -> bool {
        let scale = 1.0 / (limit * limit);
        let slack = 1.0 - dot(residual, residual) * scale;
        if slack <= 0.0 || !slack.is_finite() {
            return false;
        }
        self.value -= slack.ln();
        let slope = jacobian.map(|column| 2.0 * scale * dot(residual, column) / slack);
        for i in 0..3 {
            self.gradient[i] += slope[i];
            for j in 0..3 {
                self.convex[i][j] +=
                    2.0 * scale * dot(jacobian[i], jacobian[j]) / slack + slope[i] * slope[j];
            }
            let bend = 2.0 * scale * dot(residual, second_h[i]) / slack;
            self.curved[0][i] += bend;
            if i > 0 {
                self.curved[i][0] += bend;
            }
        }
        true
    }
}

fn barrier(jet: &PathJet, values: [f64; 3], limits: &TimingLimits) -> Option<Barrier> {
    let [h, h1, h2] = values;
    if h <= 0.0 || !h.is_finite() {
        return None;
    }
    let spin = limits.spin_rad_s;
    let root = h.sqrt();
    let Motion { acceleration, jerk } = motion(jet, values, spin);
    let turning = spin_cross(jet[1], spin);
    let turning_twice = spin_cross(turning, spin);
    let shape = add(
        mul(jet[3], h),
        add(mul(jet[2], 1.5 * h1), mul(jet[1], 0.5 * h2)),
    );
    let mut result = Barrier {
        value: 0.0,
        gradient: [0.0; 3],
        convex: [[0.0; 3]; 3],
        curved: [[0.0; 3]; 3],
    };
    let admissible = result.add_norm_limit(
        acceleration,
        [
            add(jet[2], mul(turning, 1.0 / root)),
            mul(jet[1], 0.5),
            [0.0; 3],
        ],
        [mul(turning, -0.5 / (h * root)), [0.0; 3], [0.0; 3]],
        limits.acceleration_m_s2,
    ) && result.add_norm_limit(
        jerk,
        [
            add(
                add(mul(shape, 0.5 / root), mul(jet[3], root)),
                add(
                    mul(spin_cross(jet[2], spin), 3.0),
                    mul(turning_twice, 1.5 / root),
                ),
            ),
            add(mul(jet[2], 1.5 * root), mul(turning, 1.5)),
            mul(jet[1], 0.5 * root),
        ],
        [
            add(
                sub(mul(jet[3], 1.0 / root), mul(shape, 0.25 / (h * root))),
                mul(turning_twice, -0.75 / (h * root)),
            ),
            mul(jet[2], 0.75 / root),
            mul(jet[1], 0.25 / root),
        ],
        limits.jerk_m_s3,
    );
    admissible.then_some(result)
}

/// Values and two derivatives of the four cubic B-splines alive on a span.
fn cubic_basis(knots: &[f64], span: usize, x: f64) -> [[f64; 3]; 4] {
    let ratio = |numerator: f64, width: f64| if width > 0.0 { numerator / width } else { 0.0 };
    // levels[p][k] is the degree-p spline number `span - p + k`.
    let mut levels = [[0.0; 4]; 4];
    levels[0][0] = 1.0;
    for degree in 1..=3 {
        for k in 0..=degree {
            let i = span + k - degree;
            let left = if k > 0 {
                levels[degree - 1][k - 1]
            } else {
                0.0
            };
            let right = if k < degree {
                levels[degree - 1][k]
            } else {
                0.0
            };
            levels[degree][k] = ratio((x - knots[i]) * left, knots[i + degree] - knots[i])
                + ratio(
                    (knots[i + degree + 1] - x) * right,
                    knots[i + degree + 1] - knots[i + 1],
                );
        }
    }
    let slope = |degree: usize, k: usize, lower: &[f64; 4]| {
        let i = span + k - degree;
        let left = if k > 0 { lower[k - 1] } else { 0.0 };
        let right = if k < degree { lower[k] } else { 0.0 };
        degree as f64
            * (ratio(left, knots[i + degree] - knots[i])
                - ratio(right, knots[i + degree + 1] - knots[i + 1]))
    };
    let mut quadratic_slopes = [0.0; 4];
    for (k, value) in quadratic_slopes.iter_mut().enumerate().take(3) {
        *value = slope(2, k, &levels[1]);
    }
    core::array::from_fn(|k| {
        [
            levels[3][k],
            slope(3, k, &levels[2]),
            slope(3, k, &quadratic_slopes),
        ]
    })
}

/// Symmetric matrix of half-bandwidth 3; `rows[i][d]` is the entry `(i, i - d)`.
type Band = Vec<[f64; 4]>;

/// Solves `matrix * x = rhs`; `None` when the matrix is not positive definite.
fn solve_band(mut matrix: Band, rhs: &[f64]) -> Option<Vec<f64>> {
    let scales = matrix
        .iter()
        .map(|row| (row[0] > 0.0).then(|| 1.0 / row[0].sqrt()))
        .collect::<Option<Vec<_>>>()?;
    for i in 0..matrix.len() {
        for d in 0..=3.min(i) {
            matrix[i][d] *= scales[i] * scales[i - d];
        }
    }
    for i in 0..matrix.len() {
        for d in (0..=3.min(i)).rev() {
            let j = i - d;
            let mut value = matrix[i][d];
            for k in i.saturating_sub(3)..j {
                if j - k <= 3 {
                    value -= matrix[i][i - k] * matrix[j][j - k];
                }
            }
            if d == 0 {
                if value <= 1e-13 || !value.is_finite() {
                    return None;
                }
                matrix[i][0] = value.sqrt();
            } else {
                matrix[i][d] = value / matrix[j][0];
            }
        }
    }
    let mut x = rhs
        .iter()
        .zip(&scales)
        .map(|(value, scale)| value * scale)
        .collect::<Vec<_>>();
    for i in 0..x.len() {
        for d in 1..=3.min(i) {
            x[i] -= matrix[i][d] * x[i - d];
        }
        x[i] /= matrix[i][0];
    }
    for i in (0..x.len()).rev() {
        for d in 1..=3.min(x.len() - 1 - i) {
            x[i] -= matrix[i + d][d] * x[i + d];
        }
        x[i] /= matrix[i][0];
    }
    for (value, scale) in x.iter_mut().zip(&scales) {
        *value *= scale;
    }
    Some(x)
}

struct Problem {
    points: Vec<Point>,
    limits: TimingLimits,
    /// Leading coefficients imposed by the initial speed and acceleration.
    fixed: usize,
    /// Trailing coefficients imposed by the arrival in motion.
    fixed_end: usize,
}

impl Problem {
    fn values(point: &Point, coefficients: &[f64]) -> [f64; 3] {
        let mut values = [0.0; 3];
        for (basis, c) in point.basis.iter().zip(&coefficients[point.first..]) {
            for (value, share) in values.iter_mut().zip(basis) {
                *value += share * c;
            }
        }
        values
    }

    /// Flight time and barrier value, or `None` outside the limits.
    fn evaluate(&self, coefficients: &[f64]) -> Option<(f64, f64)> {
        let mut time = 0.0;
        let mut total = 0.0;
        for point in &self.points {
            let values = Self::values(point, coefficients);
            if values[0] <= 0.0 || !values[0].is_finite() {
                return None;
            }
            let Motion { acceleration, jerk } = motion(&point.jet, values, self.limits.spin_rad_s);
            let a = length(acceleration) / self.limits.acceleration_m_s2;
            let j = length(jerk) / self.limits.jerk_m_s3;
            if !(a < 1.0 && j < 1.0) {
                return None;
            }
            total -= (1.0 - a * a).ln() + (1.0 - j * j).ln();
            time += point.weight / values[0].sqrt();
        }
        Some((time, total))
    }

    /// Newton direction and decrement for `time / weight + barrier`.
    fn direction(&self, coefficients: &[f64], weight: f64) -> Option<(Vec<f64>, f64)> {
        let size = coefficients.len() - self.fixed - self.fixed_end;
        let mut gradient = alloc::vec![0.0; size];
        let mut safe: Band = alloc::vec![[0.0; 4]; size];
        let mut exact: Band = alloc::vec![[0.0; 4]; size];
        for point in &self.points {
            let values = Self::values(point, coefficients);
            let mut local = barrier(&point.jet, values, &self.limits)?;
            let time = point.weight / (values[0].sqrt() * weight);
            local.gradient[0] -= 0.5 * time / values[0];
            local.convex[0][0] += 0.75 * time / (values[0] * values[0]);
            for row in 0..4 {
                let Some(i) = (point.first + row)
                    .checked_sub(self.fixed)
                    .filter(|i| *i < size)
                else {
                    continue;
                };
                let b = &point.basis[row];
                gradient[i] += dot(local.gradient, *b);
                let convex: [f64; 3] = core::array::from_fn(|k| {
                    (0..3).map(|l| b[l] * local.convex[l][k]).sum::<f64>()
                });
                let curved: [f64; 3] = core::array::from_fn(|k| {
                    (0..3).map(|l| b[l] * local.curved[l][k]).sum::<f64>()
                });
                for column in 0..=row {
                    if point.first + column < self.fixed {
                        continue;
                    }
                    let c = point.basis[column];
                    let convex = dot(convex, c);
                    safe[i][row - column] += convex;
                    exact[i][row - column] += convex + dot(curved, c);
                }
            }
        }
        let downhill = gradient.iter().map(|value| -value).collect::<Vec<_>>();
        let step = solve_band(exact, &downhill).or_else(|| solve_band(safe, &downhill))?;
        let decrement = step
            .iter()
            .zip(&downhill)
            .map(|(a, b)| a * b)
            .sum::<f64>()
            .max(0.0);
        Some((step, decrement))
    }

    fn minimize(
        &self,
        mut coefficients: Vec<f64>,
        steps: &mut usize,
    ) -> Result<Vec<f64>, TimingError> {
        let barriers = (2 * self.points.len()) as f64;
        let (mut time, mut penalty) = self
            .evaluate(&coefficients)
            .ok_or(TimingError::NumericalFailure)?;
        let mut weight = time / barriers;
        loop {
            let last = weight * barriers <= RELATIVE_GAP * time;
            let precision = if last { 1e-3 } else { 0.25 };
            loop {
                let (step, decrement) = self
                    .direction(&coefficients, weight)
                    .ok_or(TimingError::NumericalFailure)?;
                if decrement <= precision {
                    break;
                }
                if *steps >= MAXIMUM_NEWTON_STEPS {
                    return Err(TimingError::BudgetExceeded);
                }
                *steps += 1;
                let current = time / weight + penalty;
                let mut share = 1.0;
                let accepted = loop {
                    let mut candidate = coefficients.clone();
                    for (c, d) in candidate[self.fixed..].iter_mut().zip(&step) {
                        *c += share * d;
                    }
                    if let Some((t, p)) = self.evaluate(&candidate)
                        && t / weight + p <= current - 0.1 * share * decrement
                    {
                        break Some((candidate, t, p));
                    }
                    share *= 0.5;
                    if share < 1e-9 {
                        break None;
                    }
                };
                match accepted {
                    Some((candidate, t, p)) => {
                        coefficients = candidate;
                        time = t;
                        penalty = p;
                    }
                    // Rounding hides any further progress at this weight.
                    None if decrement < 1e-2 * barriers.sqrt() => break,
                    None => return Err(TimingError::NumericalFailure),
                }
            }
            if last {
                return Ok(coefficients);
            }
            weight *= BARRIER_REDUCTION;
        }
    }
}

/// Cell boundaries on one leg, in `[0, 1]`. Cells shrink geometrically towards
/// an end where the vessel is slow: `start_scale` and `end_scale` give, in `u`,
/// the extent below which that refinement stops.
fn leg_boundaries(start_scale: Option<f64>, end_scale: Option<f64>) -> Vec<f64> {
    const GROWTH: f64 = 0.07;
    const WIDEST: f64 = 1.0 / 64.0;
    let half = |scale: Option<f64>| {
        let mut offsets = alloc::vec![0.0];
        let mut at: f64 = 0.0;
        while at < 0.5 {
            let width = scale.map_or(WIDEST, |scale| (GROWTH * (at + scale)).min(WIDEST));
            at = if at + 1.5 * width >= 0.5 {
                0.5
            } else {
                at + width
            };
            offsets.push(at);
        }
        offsets
    };
    let mut boundaries = half(start_scale);
    boundaries.extend(half(end_scale).into_iter().rev().skip(1).map(|w| 1.0 - w));
    boundaries
}

/// `h` and `h'` giving a speed and a tangential acceleration.
fn imposed_profile(jet: &PathJet, speed_m_s: f64, acceleration_m_s2: f64) -> (f64, f64) {
    let steepness = dot(jet[1], jet[1]);
    let h = speed_m_s * speed_m_s / steepness;
    (
        h,
        2.0 * (acceleration_m_s2 * steepness.sqrt() - h * dot(jet[1], jet[2])) / steepness,
    )
}

/// Share of the arrival motion in the starting guess, and its `h`, at `u` on the
/// last leg: the vessel crawls, then gathers the speed it must arrive with.
fn arrival_guess(jet: &PathJet, u: f64, leg_length_m: f64, arrival: Arrival) -> (f64, f64) {
    const GATHERING_M: f64 = 20_000.0;
    let to_go = (1.0 - u) * leg_length_m;
    let x = (to_go / GATHERING_M.min(0.5 * leg_length_m)).clamp(0.0, 1.0);
    let share = 1.0 - x * x * x * (10.0 - 15.0 * x + 6.0 * x * x);
    let square = arrival.speed_m_s * arrival.speed_m_s - 2.0 * arrival.acceleration_m_s2 * to_go;
    (share, share * square / dot(jet[1], jet[1]))
}

/// Whether some motion leaves the imposed state within the limits. Speed and
/// tangential acceleration are given; only the jerk along the path is free.
fn imposed_state_admissible(
    jet: &PathJet,
    speed_m_s: f64,
    acceleration_m_s2: f64,
    limits: &TimingLimits,
) -> bool {
    let steepness = dot(jet[1], jet[1]);
    let (h, slope) = imposed_profile(jet, speed_m_s, acceleration_m_s2);
    let Motion { acceleration, jerk } = motion(jet, [h, slope, 0.0], limits.spin_rad_s);
    let imposed = sub(jerk, mul(jet[1], dot(jerk, jet[1]) / steepness));
    length(acceleration) <= limits.acceleration_m_s2 && length(imposed) <= limits.jerk_m_s3
}

struct SectionSolution {
    cells: Vec<Cell>,
    duration_s: f64,
}

fn solve_on_grid<F: Fn(usize, f64) -> PathJet>(
    path: &F,
    first_leg: usize,
    grid: &[f64],
    initial_speed_m_s: Option<f64>,
    arrival: Option<Arrival>,
    limits: &TimingLimits,
    steps: &mut usize,
) -> Result<SectionSolution, TimingError> {
    let last = grid.len() - 1;
    let mut knots = alloc::vec![grid[0]; 4];
    for x in &grid[1..last] {
        knots.push(*x);
        // The third path derivative jumps at a leg join: let h'' follow it.
        if x.fract() == 0.0 {
            knots.push(*x);
        }
    }
    knots.extend([grid[last]; 4]);
    let spans = (3..knots.len() - 4)
        .filter(|i| knots[i + 1] > knots[*i])
        .collect::<Vec<_>>();
    let mut points = Vec::with_capacity(spans.len() * POINTS_PER_CELL);
    for &span in &spans {
        let (start, width) = (knots[span], knots[span + 1] - knots[span]);
        let leg = start.floor();
        for (at, weight) in LOBATTO_AT.iter().zip(LOBATTO_WEIGHT) {
            let x = start + width * at;
            points.push(Point {
                first: span - 3,
                basis: cubic_basis(&knots, span, x),
                weight: weight * width,
                jet: path(first_leg + leg as usize, x - leg),
            });
        }
    }
    let reserve = 1.0 - INTERPOLATION_RESERVE;
    let problem = Problem {
        points,
        limits: TimingLimits {
            acceleration_m_s2: limits.acceleration_m_s2 * reserve,
            jerk_m_s3: limits.jerk_m_s3 * reserve,
            spin_rad_s: limits.spin_rad_s,
        },
        fixed: if initial_speed_m_s.is_some() { 2 } else { 0 },
        fixed_end: if arrival.is_some() { 2 } else { 0 },
    };
    let count = knots.len() - 4;
    let last_leg = grid[last] - 1.0;
    let end_jet = path(first_leg + last_leg as usize, 1.0);
    // Joins a crawling profile to the arrival motion, which is then imposed exactly.
    let with_arrival = |mut coefficients: Vec<f64>| {
        let Some(arrival) = arrival else {
            return coefficients;
        };
        for (i, c) in coefficients.iter_mut().enumerate() {
            let u = (knots[i + 1] + knots[i + 2] + knots[i + 3]) / 3.0 - last_leg;
            if u > 0.0 {
                let jet = path(first_leg + last_leg as usize, u);
                let (share, h) = arrival_guess(&jet, u, length(end_jet[1]), arrival);
                *c = *c * (1.0 - share) + h;
            }
        }
        let (h, slope) = imposed_profile(&end_jet, arrival.speed_m_s, arrival.acceleration_m_s2);
        coefficients[count - 1] = h;
        coefficients[count - 2] = h - slope * (grid[last] - grid[last - 1]) / 3.0;
        coefficients
    };
    let start = if let Some(speed) = initial_speed_m_s {
        let jet = path(first_leg, 0.0);
        // No tangential acceleration at the hand-over from the previous phase.
        let (h, slope) = imposed_profile(&jet, speed, 0.0);
        let mut start = alloc::vec![h + slope * (grid[1] - grid[0]) / 3.0; count];
        start[0] = h;
        with_arrival(start)
    } else {
        let mut h = 1.0;
        let mut start = with_arrival(alloc::vec![h; count]);
        while problem
            .evaluate(&start)
            .is_none_or(|(_, penalty)| penalty > 0.1 * problem.points.len() as f64)
        {
            h *= 0.25;
            if h < 1e-30 {
                return Err(TimingError::NumericalFailure);
            }
            start = with_arrival(alloc::vec![h; count]);
        }
        start
    };
    if let Some(speed) = initial_speed_m_s
        && !imposed_state_admissible(&path(first_leg, 0.0), speed, 0.0, limits)
    {
        return Err(TimingError::InitialStateInfeasible);
    }
    if let Some(end) = arrival
        && !imposed_state_admissible(&end_jet, end.speed_m_s, end.acceleration_m_s2, limits)
    {
        return Err(TimingError::ArrivalStateInfeasible);
    }
    let coefficients = problem.minimize(start, steps)?;

    let mut cells = Vec::with_capacity(spans.len());
    let mut time = 0.0;
    for &span in &spans {
        let (start, width) = (knots[span], knots[span + 1] - knots[span]);
        let mut at_start = [0.0; 3];
        let mut at_end = 0.0;
        for k in 0..4 {
            let c = coefficients[span - 3 + k];
            let left = cubic_basis(&knots, span, start);
            let right = cubic_basis(&knots, span, start + width);
            for (value, share) in at_start.iter_mut().zip(left[k]) {
                *value += share * c;
            }
            at_end += right[k][0] * c;
        }
        let h1 = at_start[1] * width;
        let h2 = 0.5 * at_start[2] * width * width;
        let mut cell = Cell {
            start,
            span: width,
            h: [at_start[0], h1, h2, at_end - at_start[0] - h1 - h2],
            start_time_s: time,
            duration_s: 0.0,
        };
        cell.duration_s = cell.time_to(1.0);
        if !cell.duration_s.is_finite() || cell.duration_s <= 0.0 {
            return Err(TimingError::NumericalFailure);
        }
        time += cell.duration_s;
        cells.push(cell);
    }
    Ok(SectionSolution {
        cells,
        duration_s: time,
    })
}

impl Cell {
    /// `h`, `h'` and `h''` with respect to the path parameter.
    fn profile(&self, fraction: f64) -> [f64; 3] {
        let [a, b, c, d] = self.h;
        [
            a + fraction * (b + fraction * (c + fraction * d)),
            (b + fraction * (2.0 * c + 3.0 * fraction * d)) / self.span,
            (2.0 * c + 6.0 * fraction * d) / (self.span * self.span),
        ]
    }

    /// Time from the start of the cell, by five-point Gauss-Legendre.
    fn time_to(&self, fraction: f64) -> f64 {
        const AT: [f64; 5] = [
            0.046_910_077_030_668,
            0.230_765_344_947_158_5,
            0.5,
            0.769_234_655_052_841_5,
            0.953_089_922_969_332,
        ];
        const WEIGHT: [f64; 5] = [
            0.118_463_442_528_094_5,
            0.239_314_335_249_683_2,
            0.284_444_444_444_444_4,
            0.239_314_335_249_683_2,
            0.118_463_442_528_094_5,
        ];
        self.span
            * fraction
            * AT.iter()
                .zip(WEIGHT)
                .map(|(at, weight)| weight / self.profile(at * fraction)[0].sqrt())
                .sum::<f64>()
    }

    fn fraction_at(&self, elapsed_s: f64) -> f64 {
        if elapsed_s <= 0.0 {
            return 0.0;
        }
        if elapsed_s >= self.duration_s {
            return 1.0;
        }
        let mut fraction = elapsed_s / self.duration_s;
        for _ in 0..8 {
            let error = self.time_to(fraction) - elapsed_s;
            let change = error * self.profile(fraction)[0].sqrt() / self.span;
            fraction = (fraction - change).clamp(0.0, 1.0);
            if change.abs() < 1e-13 {
                break;
            }
        }
        fraction
    }
}

fn state<F: Fn(usize, f64) -> PathJet>(
    path: &F,
    first_leg: usize,
    cell: &Cell,
    fraction: f64,
    limits: &TimingLimits,
) -> TimingState {
    let base = cell.start.floor();
    let leg = first_leg + base as usize;
    let u = (cell.start - base + cell.span * fraction).min(1.0);
    let jet = path(leg, u);
    let profile = cell.profile(fraction);
    let Motion { acceleration, jerk } = motion(&jet, profile, limits.spin_rad_s);
    TimingState {
        leg,
        u,
        position: jet[0],
        velocity: mul(jet[1], profile[0].max(0.0).sqrt()),
        acceleration: add(mul(jet[2], profile[0]), mul(jet[1], 0.5 * profile[1])),
        acceleration_use: length(acceleration) / limits.acceleration_m_s2,
        jerk_use: length(jerk) / limits.jerk_m_s3,
    }
}

impl PathTiming {
    /// `path` gives the jet of a leg at `u` in `[0, 1]`. Two legs are crossed in
    /// motion when their derivative at the join is not null; a null derivative is
    /// a planned stop, where the two sides are independent problems. `arrival`
    /// is the motion imposed at the end of a path that does not finish stopped.
    pub(super) fn build<F: Fn(usize, f64) -> PathJet>(
        path: &F,
        leg_count: usize,
        initial_speed_m_s: f64,
        arrival: Option<Arrival>,
        limits: TimingLimits,
    ) -> Result<Self, TimingError> {
        let stops_at = |leg: usize, u: f64| {
            let middle = length(path(leg, 0.5)[1]);
            length(path(leg, u)[1]) <= 1e-9 * middle
        };
        let mut timing = Self {
            sections: Vec::new(),
            limits,
            duration_s: 0.0,
            newton_steps: 0,
        };
        let mut first_leg = 0;
        while first_leg < leg_count {
            let mut end_leg = first_leg + 1;
            while end_leg < leg_count && !stops_at(end_leg - 1, 1.0) {
                end_leg += 1;
            }
            let moving_start = (first_leg == 0 && !stops_at(0, 0.0)).then_some(initial_speed_m_s);
            let moving_end = arrival.filter(|_| end_leg == leg_count);
            let mut grid = Vec::new();
            for leg in first_leg..end_leg {
                // One metre after a moving start; a share of the leg at a stop,
                // where distance grows as the cube of `u`.
                let start = (leg == first_leg).then(|| {
                    moving_start.map_or(0.02, |_| 1.0 / length(path(leg, 0.0)[1]).max(1.0))
                });
                // A hundred metres before an arrival in motion.
                let end = (leg + 1 == end_leg).then(|| {
                    moving_end.map_or(0.02, |_| 100.0 / length(path(leg, 1.0)[1]).max(100.0))
                });
                let offset = (leg - first_leg) as f64;
                let skipped = usize::from(leg > first_leg);
                grid.extend(
                    leg_boundaries(start, end)
                        .into_iter()
                        .skip(skipped)
                        .map(|u| offset + u),
                );
            }
            let solution = timing.solve_section(path, first_leg, grid, moving_start, moving_end)?;
            timing.sections.push(Section {
                first_leg,
                cells: solution.cells,
                start_time_s: timing.duration_s,
            });
            timing.duration_s += solution.duration_s;
            first_leg = end_leg;
        }
        Ok(timing)
    }

    /// Solves, then checks the exact limits densely between the control points.
    /// Cells found outside are split and the whole section is solved again.
    fn solve_section<F: Fn(usize, f64) -> PathJet>(
        &mut self,
        path: &F,
        first_leg: usize,
        mut grid: Vec<f64>,
        initial_speed_m_s: Option<f64>,
        arrival: Option<Arrival>,
    ) -> Result<SectionSolution, TimingError> {
        for _ in 0..=MAXIMUM_REFINEMENTS {
            let solution = solve_on_grid(
                path,
                first_leg,
                &grid,
                initial_speed_m_s,
                arrival,
                &self.limits,
                &mut self.newton_steps,
            )?;
            let mut splits = Vec::new();
            for cell in &solution.cells {
                let exceeded = (0..=CHECKS_PER_CELL).any(|check| {
                    let fraction = check as f64 / CHECKS_PER_CELL as f64;
                    let at = state(path, first_leg, cell, fraction, &self.limits);
                    at.acceleration_use > 1.0 || at.jerk_use > 1.0
                });
                if exceeded {
                    splits.push(cell.start + 0.5 * cell.span);
                }
            }
            if splits.is_empty() {
                return Ok(solution);
            }
            grid.extend(splits);
            grid.sort_by(f64::total_cmp);
        }
        Err(TimingError::NumericalFailure)
    }

    pub(super) fn state_at<F: Fn(usize, f64) -> PathJet>(
        &self,
        path: &F,
        elapsed_s: f64,
    ) -> TimingState {
        let section = &self.sections[self
            .sections
            .partition_point(|section| section.start_time_s <= elapsed_s)
            .saturating_sub(1)];
        let local = elapsed_s - section.start_time_s;
        let cell = &section.cells[section
            .cells
            .partition_point(|cell| cell.start_time_s <= local)
            .saturating_sub(1)];
        let fraction = cell.fraction_at(local - cell.start_time_s);
        state(path, section.first_leg, cell, fraction, &self.limits)
    }

    /// Start of the part that follows the last planned stop.
    pub(super) fn last_section_start_s(&self) -> f64 {
        self.sections
            .last()
            .map_or(0.0, |section| section.start_time_s)
    }

    /// Instants where a cell begins, in order, over the whole path.
    pub(super) fn cell_times(&self) -> impl DoubleEndedIterator<Item = f64> + '_ {
        self.sections.iter().flat_map(|section| {
            section
                .cells
                .iter()
                .map(|cell| section.start_time_s + cell.start_time_s)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: TimingLimits = TimingLimits {
        acceleration_m_s2: 49.05,
        jerk_m_s3: 10.0,
        spin_rad_s: 0.0,
    };

    /// Straight rest-to-rest line of `distance` metres, null derivatives at ends.
    fn line(distance: f64) -> impl Fn(usize, f64) -> PathJet {
        move |_, u| {
            let x = |value: f64| [distance * value, 0.0, 0.0];
            [
                x(u * u * u * (10.0 - 15.0 * u + 6.0 * u * u)),
                x(30.0 * u * u * (1.0 - u) * (1.0 - u)),
                x(60.0 * u * (1.0 - u) * (1.0 - 2.0 * u)),
                x(60.0 * (1.0 - 6.0 * u + 6.0 * u * u)),
            ]
        }
    }

    #[test]
    fn straight_line_reaches_the_known_optimal_time() {
        // Jerk-limited only: T = (32 d / j)^(1/3).
        let short = PathTiming::build(&line(30.0), 1, 0.0, None, LIMITS).unwrap();
        let optimum = (32.0_f64 * 30.0 / 10.0).cbrt();
        assert!(
            short.duration_s >= optimum && short.duration_s < optimum * 1.01,
            "{} s for an optimum of {optimum} s",
            short.duration_s
        );
        // Acceleration plateau: T = a/j + sqrt((a/j)^2 + 4 d / a).
        let distance = 1_000_000.0;
        let long = PathTiming::build(&line(distance), 1, 0.0, None, LIMITS).unwrap();
        let ramp: f64 = 49.05 / 10.0;
        let optimum = ramp + (ramp * ramp + 4.0 * distance / 49.05).sqrt();
        assert!(
            long.duration_s >= optimum && long.duration_s < optimum * 1.01,
            "{} s for an optimum of {optimum} s",
            long.duration_s
        );
    }

    #[test]
    fn a_looser_jerk_limit_never_lengthens_the_flight() {
        let path = line(200_000.0);
        let durations = [2.5, 5.0, 10.0, 20.0].map(|jerk_m_s3| {
            PathTiming::build(
                &path,
                1,
                0.0,
                None,
                TimingLimits {
                    jerk_m_s3,
                    ..LIMITS
                },
            )
            .unwrap()
            .duration_s
        });
        assert!(durations.windows(2).all(|pair| pair[1] < pair[0]));
    }

    #[test]
    fn an_initial_speed_too_high_for_the_bend_is_a_physical_refusal() {
        let circle = |_: usize, u: f64| {
            let (sin, cos) = u.sin_cos();
            [
                [100.0 * cos, 100.0 * sin, 0.0],
                [-100.0 * sin, 100.0 * cos, 0.0],
                [-100.0 * cos, -100.0 * sin, 0.0],
                [100.0 * sin, -100.0 * cos, 0.0],
            ]
        };
        let refused = PathTiming::build(&circle, 1, 500.0, None, LIMITS);
        assert_eq!(refused.err(), Some(TimingError::InitialStateInfeasible));
    }
}
