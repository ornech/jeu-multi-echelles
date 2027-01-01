//! Isolated surface-to-surface XYZ route. No planar route or live flight state is consulted.
use alloc::vec::Vec;
use serde::Serialize;

use crate::space::SpaceError;

const RAD_PER_NDEG: f64 = core::f64::consts::PI / 180_000_000_000.0;
const DAY_MS: f64 = 86_400_000.0;
const DEPARTURE_TRANSITION_S: f64 = 2.0;
const DEPARTURE_ACCELERATION_LIMIT_M_S2: f64 = 2.0;
// For a quintic leg, sqrt(5.77 * D / a) is the rest-to-rest time estimate.
// Apply it once to the D4 route so each waypoint does not get a fresh
// start/stop budget; the sampled validation loop enforces the actual XYZ cap.
const QUINTIC_ACCELERATION_TIME_FACTOR: f64 = 2.4;
const MIN_SPLINE_LEG_DURATION_S: f64 = 5.0;

type Vec3 = [f64; 3];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Native3dSample {
    pub elapsed_ms: i64,
    pub position_xyz_m: Vec3,
    pub position_body_fixed_xyz_m: Vec3,
    pub velocity_xyz_m_s: Vec3,
    pub ground_velocity_xyz_m_s: Vec3,
    pub acceleration_xyz_m_s2: Vec3,
    pub thrust_direction_xyz: Vec3,
    pub attitude_quaternion_xyzw: [f64; 4],
    pub signed_longitudinal_speed_m_s: f64,
    pub angular_velocity_xyz_deg_s: Vec3,
    pub angular_acceleration_xyz_deg_s2: Vec3,
    pub phase: &'static str,
    pub ground_heading_deg: Option<f64>,
    pub lateral_acceleration_m_s2: f64,
    pub altitude_m: f64,
    pub vertical_speed_m_s: f64,
    pub segment_index: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Native3dDiagnostic {
    pub source: &'static str,
    pub frame: &'static str,
    pub body_radius_m: i64,
    pub gravitational_parameter_thousands_m3_s2: Option<i64>,
    pub rotation_initial_ndeg: i64,
    pub rotation_ndeg_per_day: i64,
    pub departure_latitude_ndeg: i64,
    pub departure_longitude_ndeg: i64,
    pub arrival_latitude_ndeg: i64,
    pub arrival_longitude_ndeg: i64,
    pub departure_xyz_m: Vec3,
    pub arrival_xyz_m: Vec3,
    pub endpoint_error_m: [f64; 2],
    pub duration_ms: i64,
    pub length_m: f64,
    pub minimum_altitude_m: f64,
    pub maximum_altitude_m: f64,
    /// D4 transit only; D1/D3 and the terminal approach are excluded.
    pub minimum_contour_altitude_m: f64,
    pub maximum_contour_altitude_m: f64,
    pub maximum_vertical_speed_m_s: f64,
    pub minimum_signed_longitudinal_speed_m_s: f64,
    pub maximum_signed_longitudinal_speed_m_s: f64,
    pub maximum_acceleration_m_s2: f64,
    pub maximum_initial_departure_acceleration_m_s2: f64,
    pub maximum_lateral_acceleration_m_s2: f64,
    pub maximum_cross_track_m: f64,
    pub maximum_ground_speed_m_s: f64,
    /// Body-fixed direction used by D3; records the exact input shared by a sweep.
    pub departure_transition_direction_xyz_body_fixed: [f64; 3],
    pub departure_transition_direction_overridden: bool,
    pub waypoint_offset_deg: f64,
    pub initial_heading_deg: f64,
    pub target_heading_deg: f64,
    pub alignment_delta_deg: f64,
    pub alignment_duration_ms: i64,
    pub maximum_angular_speed_deg_s: f64,
    pub maximum_angular_acceleration_deg_s2: f64,
    pub angular_velocity_limit_deg_s: f64,
    pub angular_acceleration_limit_deg_s2: f64,
    pub acceleration_limit_m_s2: f64,
    pub clearance_percent: i64,
    pub departure_lift_height_m: i64,
    pub departure_lift_duration_ms: i64,
    pub departure_transition_duration_ms: i64,
    pub departure_transition_peak_acceleration_m_s2: f64,
    pub duration_scale: f64,
    pub samples: Vec<Native3dSample>,
}

pub(crate) struct Native3dRequest {
    pub radius_m: i64,
    pub gravitational_parameter_thousands_m3_s2: Option<i64>,
    pub latitudes_ndeg: [i64; 2],
    pub longitudes_ndeg: [i64; 2],
    pub rotation_initial_ndeg: i64,
    pub rotation_ndeg_per_day: i64,
    pub departure_ms: i64,
    pub acceleration_mm_s2: i64,
    pub clearance_percent: i128,
    pub lift_height_m: i64,
    pub lift_duration_ms: i64,
    pub sample_step_ms: i64,
    pub waypoint_offset_deg: f64,
    pub initial_heading_deg: f64,
    pub angular_velocity_limit_deg_s: f64,
    pub angular_acceleration_limit_deg_s2: f64,
    pub departure_transition_direction_xyz_body_fixed: Option<[f64; 3]>,
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: Vec3, k: f64) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn length(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: Vec3) -> Vec3 {
    mul(a, 1.0 / length(a))
}
fn rotate(a: Vec3, angle: f64) -> Vec3 {
    let (s, c) = angle.sin_cos();
    [a[0] * c - a[1] * s, a[0] * s + a[1] * c, a[2]]
}
fn q_normalize(q: [f64; 4]) -> [f64; 4] {
    let norm = (q.iter().map(|value| value * value).sum::<f64>()).sqrt();
    if norm <= 1e-15 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        q.map(|value| value / norm)
    }
}
fn q_mul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}
fn q_from_axes(forward: Vec3, up: Vec3) -> [f64; 4] {
    let up = unit(up);
    let projected_forward = sub(forward, mul(up, dot(forward, up)));
    let forward = if length(projected_forward) > 1e-10 {
        unit(projected_forward)
    } else {
        let north = sub([0.0, 0.0, 1.0], mul(up, up[2]));
        if length(north) > 1e-10 {
            unit(north)
        } else {
            unit(sub([1.0, 0.0, 0.0], mul(up, up[0])))
        }
    };
    q_from_forward_up(forward, up)
}
fn q_from_forward_up(forward: Vec3, preferred_up: Vec3) -> [f64; 4] {
    let forward = unit(forward);
    let projected_up = sub(preferred_up, mul(forward, dot(preferred_up, forward)));
    let up = if length(projected_up) > 1e-10 {
        unit(projected_up)
    } else {
        let fallback = if forward[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        unit(sub(fallback, mul(forward, dot(fallback, forward))))
    };
    let right = unit(cross(forward, up));
    let up = unit(cross(right, forward));
    let m00 = right[0];
    let m01 = up[0];
    let m02 = -forward[0];
    let m10 = right[1];
    let m11 = up[1];
    let m12 = -forward[1];
    let m20 = right[2];
    let m21 = up[2];
    let m22 = -forward[2];
    let trace = m00 + m11 + m22;
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        q_normalize([(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s])
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        q_normalize([0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s])
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        q_normalize([(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s])
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        q_normalize([(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s])
    }
}
fn q_with_roll(forward: Vec3, up: Vec3, roll_rad: f64) -> [f64; 4] {
    let forward = unit(forward);
    let attitude = q_from_forward_up(forward, up);
    let half = roll_rad * 0.5;
    let roll = [
        forward[0] * half.sin(),
        forward[1] * half.sin(),
        forward[2] * half.sin(),
        half.cos(),
    ];
    q_normalize(q_mul(roll, attitude))
}

/// A two-second propulsion ramp whose acceleration is zero at both ends.
fn departure_transition_at(
    start: Vec3,
    direction: Vec3,
    peak_acceleration_m_s2: f64,
    elapsed_s: f64,
) -> (Vec3, Vec3, Vec3) {
    let t = elapsed_s.clamp(0.0, DEPARTURE_TRANSITION_S);
    let phase = core::f64::consts::PI * t / DEPARTURE_TRANSITION_S;
    let velocity_scale = peak_acceleration_m_s2 * DEPARTURE_TRANSITION_S / core::f64::consts::PI
        * (1.0 - phase.cos());
    let position_scale = peak_acceleration_m_s2 * DEPARTURE_TRANSITION_S / core::f64::consts::PI
        * (t - DEPARTURE_TRANSITION_S / core::f64::consts::PI * phase.sin());
    let acceleration_scale = peak_acceleration_m_s2 * phase.sin();
    (
        add(start, mul(direction, position_scale)),
        mul(direction, velocity_scale),
        mul(direction, acceleration_scale),
    )
}
fn q_dot(a: [f64; 4], b: [f64; 4]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn q_conjugate(q: [f64; 4]) -> [f64; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}
fn q_rotate(q: [f64; 4], vector: Vec3) -> Vec3 {
    let rotated = q_mul(
        q_mul(q, [vector[0], vector[1], vector[2], 0.0]),
        q_conjugate(q),
    );
    [rotated[0], rotated[1], rotated[2]]
}
fn q_near(q: [f64; 4], reference: [f64; 4]) -> [f64; 4] {
    if q_dot(q, reference) < 0.0 {
        q.map(|value| -value)
    } else {
        q
    }
}
fn attitude_step(
    current: [f64; 4],
    current_rate_deg_s: Vec3,
    target: [f64; 4],
    dt: f64,
    maximum_rate_deg_s: f64,
    maximum_acceleration_deg_s2: f64,
) -> ([f64; 4], Vec3, Vec3) {
    if dt <= 0.0 {
        return (current, current_rate_deg_s, [0.0; 3]);
    }
    let mut error = q_near(q_mul(target, q_conjugate(current)), [0.0, 0.0, 0.0, 1.0]);
    if error[3] < 0.0 {
        error = error.map(|value| -value);
    }
    let angle_deg = (2.0 * error[3].clamp(-1.0, 1.0).acos()).to_degrees();
    let axis_length = length([error[0], error[1], error[2]]);
    let desired_rate = if axis_length > 1e-12 && angle_deg > 1e-9 {
        let rate = maximum_rate_deg_s.min((2.0 * maximum_acceleration_deg_s2 * angle_deg).sqrt());
        mul(
            [
                error[0] / axis_length,
                error[1] / axis_length,
                error[2] / axis_length,
            ],
            rate,
        )
    } else {
        [0.0; 3]
    };
    let old_rate = current_rate_deg_s;
    let mut rate_delta = sub(desired_rate, old_rate);
    let maximum_delta = maximum_acceleration_deg_s2 * dt;
    if length(rate_delta) > maximum_delta {
        rate_delta = mul(unit(rate_delta), maximum_delta);
    }
    let rate = add(old_rate, rate_delta);
    let speed = length(rate);
    if speed <= 1e-12 || angle_deg <= 1e-9 {
        return (
            if angle_deg <= 1e-9 { target } else { current },
            rate,
            mul(sub(rate, old_rate), 1.0 / dt),
        );
    }
    let step_deg = speed * dt;
    let half = step_deg.to_radians() * 0.5;
    let axis = mul(rate, 1.0 / speed);
    let delta = [
        axis[0] * half.sin(),
        axis[1] * half.sin(),
        axis[2] * half.sin(),
        half.cos(),
    ];
    let next = q_near(q_normalize(q_mul(delta, current)), target);
    (next, rate, mul(sub(rate, old_rate), 1.0 / dt))
}
fn turn_duration(angle_deg: f64, maximum_rate: f64, maximum_acceleration: f64) -> f64 {
    let angle = angle_deg.abs();
    let ramp_angle_total = maximum_rate * maximum_rate / maximum_acceleration;
    if angle <= ramp_angle_total {
        2.0 * (angle / maximum_acceleration).sqrt()
    } else {
        2.0 * maximum_rate / maximum_acceleration + (angle - ramp_angle_total) / maximum_rate
    }
}
fn turn_at(
    angle_deg: f64,
    elapsed_s: f64,
    maximum_rate: f64,
    maximum_acceleration: f64,
) -> (f64, f64, f64) {
    let sign = angle_deg.signum();
    let angle = angle_deg.abs();
    if angle <= 1e-12 {
        return (0.0, 0.0, 0.0);
    }
    let ramp_angle_total = maximum_rate * maximum_rate / maximum_acceleration;
    let ramp_s = if angle <= ramp_angle_total {
        (angle / maximum_acceleration).sqrt()
    } else {
        maximum_rate / maximum_acceleration
    };
    let cruise_s = if angle <= ramp_angle_total {
        0.0
    } else {
        (angle - ramp_angle_total) / maximum_rate
    };
    let accel_deg_s2 = if angle <= ramp_angle_total {
        maximum_acceleration
    } else {
        maximum_acceleration
    };
    let peak_deg_s = accel_deg_s2 * ramp_s;
    if elapsed_s < ramp_s {
        let t = elapsed_s.max(0.0);
        (
            sign * 0.5 * accel_deg_s2 * t * t,
            sign * accel_deg_s2 * t,
            sign * accel_deg_s2,
        )
    } else if elapsed_s < ramp_s + cruise_s {
        let t = elapsed_s - ramp_s;
        (
            sign * (0.5 * accel_deg_s2 * ramp_s * ramp_s + peak_deg_s * t),
            sign * peak_deg_s,
            0.0,
        )
    } else if elapsed_s < turn_duration(angle, maximum_rate, maximum_acceleration) {
        let t = (elapsed_s - ramp_s - cruise_s).max(0.0);
        (
            sign * (angle - 0.5 * accel_deg_s2 * (ramp_s - t).powi(2)),
            sign * accel_deg_s2 * (ramp_s - t),
            -sign * accel_deg_s2,
        )
    } else {
        (angle_deg, 0.0, 0.0)
    }
}
fn site(latitude_ndeg: i64, longitude_ndeg: i64) -> Vec3 {
    let lat = latitude_ndeg as f64 * RAD_PER_NDEG;
    let lon = longitude_ndeg as f64 * RAD_PER_NDEG;
    [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]
}

/// Symmetric, bounded-acceleration vertical lift. Returns acceleration phase,
/// cruise phase, and peak speed. The route is refused when the requested height
/// and duration cannot fit the 1 m/s² and 5 m/s D1 envelope.
fn departure_lift_profile(height_m: f64, duration_s: f64) -> Option<(f64, f64, f64)> {
    if !height_m.is_finite() || !duration_s.is_finite() || height_m <= 0.0 || duration_s <= 0.0 {
        return None;
    }
    let accel_time = (duration_s / 2.0).min(duration_s - height_m / 5.0);
    if accel_time <= 0.0 || accel_time >= duration_s / 2.0 + 1e-9 {
        return None;
    }
    let accel = height_m / (accel_time * (duration_s - accel_time));
    let peak_speed = accel * accel_time;
    let cruise_time = duration_s - 2.0 * accel_time;
    (accel <= 1.0 + 1e-9 && peak_speed <= 5.0 + 1e-9 && cruise_time >= -1e-9).then_some((
        accel_time,
        cruise_time.max(0.0),
        peak_speed,
    ))
}

fn departure_lift_at(height_m: f64, duration_s: f64, time_s: f64) -> Option<(f64, f64, f64)> {
    let (accel_time, cruise_time, peak_speed) = departure_lift_profile(height_m, duration_s)?;
    let accel = peak_speed / accel_time;
    let cruise_end = accel_time + cruise_time;
    if time_s < accel_time {
        Some((0.5 * accel * time_s * time_s, accel * time_s, accel))
    } else if time_s < cruise_end {
        Some((
            0.5 * accel * accel_time * accel_time + peak_speed * (time_s - accel_time),
            peak_speed,
            0.0,
        ))
    } else {
        let braking_time = (time_s - cruise_end).clamp(0.0, accel_time);
        let cruise_height = 0.5 * accel * accel_time * accel_time + peak_speed * cruise_time;
        Some((
            cruise_height + peak_speed * braking_time - 0.5 * accel * braking_time * braking_time,
            peak_speed - accel * braking_time,
            -accel,
        ))
    }
}

/// A spatial segment with continuous position, velocity and acceleration at both ends.
/// The boundary accelerations are zero; the internal velocity is never forced to zero.
struct Leg {
    first: Vec3,
    velocity: Vec3,
    c3: Vec3,
    c4: Vec3,
    c5: Vec3,
    seconds: f64,
}

impl Leg {
    fn new(first: Vec3, last: Vec3, v0: Vec3, v1: Vec3, seconds: f64) -> Self {
        let d = sub(sub(last, first), mul(v0, seconds));
        let v = mul(sub(v1, v0), seconds);
        Self {
            first,
            velocity: v0,
            c3: sub(mul(d, 10.0), mul(v, 4.0)),
            c4: add(mul(d, -15.0), mul(v, 7.0)),
            c5: sub(mul(d, 6.0), mul(v, 3.0)),
            seconds,
        }
    }
    fn at(&self, seconds: f64) -> (Vec3, Vec3, Vec3) {
        let u = (seconds / self.seconds).clamp(0.0, 1.0);
        let p = add(
            add(self.first, mul(self.velocity, self.seconds * u)),
            add(
                add(mul(self.c3, u.powi(3)), mul(self.c4, u.powi(4))),
                mul(self.c5, u.powi(5)),
            ),
        );
        let v = add(
            self.velocity,
            mul(
                add(
                    add(mul(self.c3, 3.0 * u * u), mul(self.c4, 4.0 * u.powi(3))),
                    mul(self.c5, 5.0 * u.powi(4)),
                ),
                1.0 / self.seconds,
            ),
        );
        let a = mul(
            add(
                add(mul(self.c3, 6.0 * u), mul(self.c4, 12.0 * u * u)),
                mul(self.c5, 20.0 * u.powi(3)),
            ),
            1.0 / (self.seconds * self.seconds),
        );
        (p, v, a)
    }
}

impl Native3dRequest {
    pub(crate) fn build(self) -> Result<Native3dDiagnostic, SpaceError> {
        if self.radius_m <= 0
            || self
                .gravitational_parameter_thousands_m3_s2
                .is_some_and(|gm| gm <= 0)
            || self.acceleration_mm_s2 <= 0
            || self.sample_step_ms <= 0
            || self.lift_height_m <= 0
            || self.lift_duration_ms <= 0
            || !self.initial_heading_deg.is_finite()
            || self.angular_velocity_limit_deg_s <= 0.0
            || self.angular_velocity_limit_deg_s > 30.0
            || self.angular_acceleration_limit_deg_s2 <= 0.0
            || self.angular_acceleration_limit_deg_s2 > 15.0
            || !(0.0..=30.0).contains(&self.waypoint_offset_deg.abs())
            || self
                .departure_transition_direction_xyz_body_fixed
                .is_some_and(|direction| {
                    direction.iter().any(|component| !component.is_finite())
                        || length(direction) <= 1e-12
                })
        {
            return Err(SpaceError::BadAcceleration);
        }
        let first = site(self.latitudes_ndeg[0], self.longitudes_ndeg[0]);
        let last = site(self.latitudes_ndeg[1], self.longitudes_ndeg[1]);
        let angle = dot(first, last).clamp(-1.0, 1.0).acos();
        if angle < 1e-8 || angle > core::f64::consts::PI - 1e-7 {
            return Err(SpaceError::SameBody);
        }
        let plane_normal = unit(cross(first, last));
        let along = unit(sub(last, mul(first, dot(first, last))));
        let radius = self.radius_m as f64;
        let contour = radius * (1.0 + self.clearance_percent as f64 / 100.0);
        let lift = self.lift_height_m as f64;
        let lift_seconds = self.lift_duration_ms as f64 / 1000.0;
        if departure_lift_profile(lift, lift_seconds).is_none() {
            return Err(SpaceError::BadAcceleration);
        }
        let mut knots = Vec::new();
        knots.push(mul(first, radius + lift));
        for fraction in [0.12, 0.28, 0.50, 0.72, 0.88] {
            let theta: f64 = angle * fraction;
            let horizontal = add(mul(first, theta.cos()), mul(along, theta.sin()));
            let lateral = if self.waypoint_offset_deg == 0.0 {
                0.0
            } else {
                let offset = self.waypoint_offset_deg.to_radians().tan();
                let shape: f64 = if fraction == 0.50 {
                    1.0
                } else if fraction == 0.28 || fraction == 0.72 {
                    0.55
                } else {
                    0.0
                };
                offset * shape
            };
            knots.push(mul(
                unit(add(horizontal, mul(plane_normal, lateral))),
                contour,
            ));
        }
        knots.push(mul(last, radius + lift));
        knots.push(mul(last, radius));
        let longitude = self.longitudes_ndeg[0] as f64 * RAD_PER_NDEG;
        let east = [-longitude.sin(), longitude.cos(), 0.0];
        let north = unit(cross(first, east));
        // The contour radius must not perturb D2: its surface tangent is the route's `along`
        // vector, independent of the requested altitude.
        let target_heading = dot(along, east)
            .atan2(dot(along, north))
            .to_degrees()
            .rem_euclid(360.0);
        let initial_heading = self.initial_heading_deg.rem_euclid(360.0);
        let mut alignment_delta =
            (target_heading - initial_heading + 180.0).rem_euclid(360.0) - 180.0;
        if (alignment_delta + 180.0).abs() < 1e-9 {
            alignment_delta = 180.0;
        }
        let alignment_seconds = turn_duration(
            alignment_delta,
            self.angular_velocity_limit_deg_s,
            self.angular_acceleration_limit_deg_s2,
        );
        let route_start_s = lift_seconds + alignment_seconds;
        let limit = self.acceleration_mm_s2 as f64 / 1000.0;
        let departure_position = mul(first, radius + lift);
        let transition_peak_acceleration = limit.min(DEPARTURE_ACCELERATION_LIMIT_M_S2);
        let computed_transition_direction = unit(sub(knots[1], departure_position));
        let transition_direction = self
            .departure_transition_direction_xyz_body_fixed
            .map(|direction| {
                if (length(direction) - 1.0).abs() <= 1e-12 {
                    direction
                } else {
                    unit(direction)
                }
            })
            .unwrap_or(computed_transition_direction);
        let (transition_end_position, transition_end_velocity, _) = departure_transition_at(
            departure_position,
            transition_direction,
            transition_peak_acceleration,
            DEPARTURE_TRANSITION_S,
        );
        knots[0] = transition_end_position;
        let route_distance: f64 = knots
            .windows(2)
            .take(knots.len() - 2)
            .map(|pair| length(sub(pair[1], pair[0])))
            .sum();
        let route_duration = (QUINTIC_ACCELERATION_TIME_FACTOR * (route_distance / limit).sqrt())
            .max(MIN_SPLINE_LEG_DURATION_S * (knots.len() - 2) as f64);
        let mut seconds = Vec::with_capacity(knots.len() - 1);
        for i in 0..knots.len() - 1 {
            seconds.push(if i == knots.len() - 2 {
                self.lift_duration_ms as f64 / 1000.0
            } else {
                (route_duration * length(sub(knots[i + 1], knots[i])) / route_distance)
                    .max(MIN_SPLINE_LEG_DURATION_S)
            });
        }
        // Increase every phase's duration only when the actual XYZ acceleration demands it.
        let mut scale = 1.0;
        let mut result = None;
        for _ in 0..12 {
            let legs = legs(&knots, &seconds, scale, transition_end_velocity);
            let diagnostic = self.sample(
                &legs,
                first,
                last,
                departure_position,
                transition_direction,
                transition_peak_acceleration,
                plane_normal,
                north,
                east,
                initial_heading,
                target_heading,
                alignment_delta,
                alignment_seconds,
                route_start_s,
            )?;
            if diagnostic.minimum_altitude_m < -1e-6 {
                return Err(SpaceError::NotConverged);
            }
            let initial_limit_scale = diagnostic.maximum_initial_departure_acceleration_m_s2 / 2.0;
            if diagnostic.maximum_acceleration_m_s2 <= limit * (1.0 + 1e-6)
                && initial_limit_scale <= 1.0 + 1e-6
            {
                result = Some(diagnostic);
                break;
            }
            scale *= (diagnostic.maximum_acceleration_m_s2 / limit)
                .max(initial_limit_scale)
                .sqrt()
                * 1.04;
        }
        let mut diagnostic = result.ok_or(SpaceError::BadAcceleration)?;
        diagnostic.duration_scale = scale;
        Ok(diagnostic)
    }

    fn sample(
        &self,
        legs: &[Leg],
        first: Vec3,
        last: Vec3,
        departure_position: Vec3,
        transition_direction: Vec3,
        transition_peak_acceleration: f64,
        plane_normal: Vec3,
        north: Vec3,
        east: Vec3,
        initial_heading: f64,
        target_heading: f64,
        alignment_delta: f64,
        alignment_seconds: f64,
        route_start_s: f64,
    ) -> Result<Native3dDiagnostic, SpaceError> {
        let lift_seconds = self.lift_duration_ms as f64 / 1000.0;
        let lift_height = self.lift_height_m as f64;
        let transition_end_s = route_start_s + DEPARTURE_TRANSITION_S;
        let mut boundaries = Vec::with_capacity(legs.len() + 1);
        boundaries.push(transition_end_s);
        for leg in legs {
            boundaries.push(boundaries.last().unwrap() + leg.seconds);
        }
        let duration_ms = (boundaries.last().unwrap() * 1000.0).round() as i64;
        let alignment_end_ms = (route_start_s * 1000.0).round() as i64;
        if duration_ms <= 0 || duration_ms > 86_400_000 {
            return Err(SpaceError::BadTime);
        }
        let omega = self.rotation_ndeg_per_day as f64 * RAD_PER_NDEG / 86_400.0;
        let spin_at = |elapsed_ms: i64| {
            (self.rotation_initial_ndeg as f64
                + self.rotation_ndeg_per_day as f64 * (self.departure_ms + elapsed_ms) as f64
                    / DAY_MS)
                * RAD_PER_NDEG
        };
        let mut samples: Vec<Native3dSample> = Vec::new();
        let mut minimum = f64::INFINITY;
        let mut maximum_altitude = f64::NEG_INFINITY;
        let mut minimum_contour_altitude = f64::INFINITY;
        let mut maximum_contour_altitude = f64::NEG_INFINITY;
        let mut maximum_vertical_speed = 0.0_f64;
        let mut minimum_signed_longitudinal_speed = f64::INFINITY;
        let mut maximum_signed_longitudinal_speed = f64::NEG_INFINITY;
        let mut maximum = 0.0_f64;
        let mut maximum_initial_departure_acceleration = 0.0_f64;
        let mut maximum_lateral = 0.0_f64;
        let mut maximum_cross_track = 0.0_f64;
        let mut maximum_ground_speed = 0.0_f64;
        let mut maximum_angular_speed = 0.0_f64;
        let mut maximum_angular_acceleration = 0.0_f64;
        let mut travelled = 0.0;
        let mut previous_position: Option<Vec3> = None;
        // Denser independent validation detects excursions between exported samples.
        let validation_step = 100;
        let mut at_ms = 0;
        let mut next_export_ms = 0;
        let start_spin = spin_at(0);
        let start_up = rotate(first, start_spin);
        let start_east = rotate(east, start_spin);
        let start_north = rotate(north, start_spin);
        let start_heading_rad = initial_heading.to_radians();
        let mut attitude = q_from_axes(
            add(
                mul(start_north, start_heading_rad.cos()),
                mul(start_east, start_heading_rad.sin()),
            ),
            start_up,
        );
        let mut angular_rate = [0.0; 3];
        let mut angular_acceleration = [0.0; 3];
        let mut previous_attitude_ms = 0_i64;
        loop {
            let time = at_ms as f64 / 1000.0;
            let (body_p, body_v, body_a, segment, phase) = if time < lift_seconds {
                let (altitude, speed, acceleration) =
                    departure_lift_at(lift_height, lift_seconds, time)
                        .ok_or(SpaceError::BadAcceleration)?;
                (
                    mul(first, self.radius_m as f64 + altitude),
                    mul(first, speed),
                    mul(first, acceleration),
                    0,
                    "D1_vertical_clearance",
                )
            } else if time < route_start_s {
                (
                    mul(first, self.radius_m as f64 + lift_height),
                    [0.0; 3],
                    [0.0; 3],
                    1,
                    "D2_heading_alignment",
                )
            } else if time < transition_end_s {
                let (p, v, a) = departure_transition_at(
                    departure_position,
                    transition_direction,
                    transition_peak_acceleration,
                    time - route_start_s,
                );
                (p, v, a, 2, "D3_departure_acceleration")
            } else {
                let segment = boundaries
                    .partition_point(|end| *end <= time)
                    .saturating_sub(1)
                    .min(legs.len() - 1);
                let (p, v, a) = legs[segment].at(time - boundaries[segment]);
                (p, v, a, segment + 3, "D4_xyz_route")
            };
            let spin = spin_at(at_ms);
            let position = rotate(body_p, spin);
            let rotated_v = rotate(body_v, spin);
            let rotation_v = mul(cross([0.0, 0.0, 1.0], position), omega);
            let velocity = add(rotated_v, rotation_v);
            let acceleration = add(
                add(
                    rotate(body_a, spin),
                    mul(cross([0.0, 0.0, 1.0], rotated_v), 2.0 * omega),
                ),
                mul(cross([0.0, 0.0, 1.0], rotation_v), omega),
            );
            let altitude = length(body_p) - self.radius_m as f64;
            let up = unit(body_p);
            minimum = minimum.min(altitude);
            maximum_altitude = maximum_altitude.max(altitude);
            let vertical_speed = dot(body_v, up);
            maximum_vertical_speed = maximum_vertical_speed.max(vertical_speed.abs());
            // `segment` includes the D1–D3 offset (+3); exclude the first D4 climb
            // from the pad and the final D4 descent to the dock when measuring contour.
            if phase == "D4_xyz_route" && segment > 3 && segment < legs.len() + 1 {
                minimum_contour_altitude = minimum_contour_altitude.min(altitude);
                maximum_contour_altitude = maximum_contour_altitude.max(altitude);
            }
            if let Some(previous) = previous_position {
                travelled += length(sub(position, previous));
            }
            previous_position = Some(position);
            maximum = maximum.max(length(acceleration));
            if phase == "D3_departure_acceleration" {
                maximum_initial_departure_acceleration =
                    maximum_initial_departure_acceleration.max(length(acceleration));
            }
            maximum_cross_track = maximum_cross_track.max(dot(body_p, plane_normal).abs());
            maximum_ground_speed = maximum_ground_speed.max(length(body_v));
            let horizontal_v = sub(body_v, mul(up, dot(body_v, up)));
            let horizontal_a = sub(body_a, mul(up, dot(body_a, up)));
            let lateral = if length(horizontal_v) > 1e-6 {
                dot(horizontal_a, unit(cross(up, horizontal_v)))
            } else {
                0.0
            };
            maximum_lateral = maximum_lateral.max(lateral.abs());
            let north_raw = sub([0.0, 0.0, 1.0], mul(up, up[2]));
            let heading = if length(horizontal_v) > 1e-6 && length(north_raw) > 1e-6 {
                let north = unit(north_raw);
                let east = unit(cross([0.0, 0.0, 1.0], up));
                Some(
                    dot(horizontal_v, east)
                        .atan2(dot(horizontal_v, north))
                        .to_degrees()
                        .rem_euclid(360.0),
                )
            } else {
                None
            };
            let dt = (at_ms - previous_attitude_ms) as f64 / 1000.0;
            if time <= route_start_s {
                let turn_elapsed = (time - lift_seconds).max(0.0);
                let (turn_angle, turn_rate, _turn_acceleration) = turn_at(
                    alignment_delta,
                    turn_elapsed.min(alignment_seconds),
                    self.angular_velocity_limit_deg_s,
                    self.angular_acceleration_limit_deg_s2,
                );
                let spin_north = rotate(north, spin);
                let spin_east = rotate(east, spin);
                let spin_up = rotate(first, spin);
                let heading_rad = (initial_heading + turn_angle).to_radians();
                let target_attitude = q_from_axes(
                    add(
                        mul(spin_north, heading_rad.cos()),
                        mul(spin_east, heading_rad.sin()),
                    ),
                    spin_up,
                );
                attitude = q_near(target_attitude, attitude);
                let body_rate = [0.0, 0.0, omega.to_degrees()];
                let old_rate = angular_rate;
                angular_rate = add(body_rate, mul(spin_up, turn_rate));
                angular_acceleration = if dt > 0.0 {
                    mul(sub(angular_rate, old_rate), 1.0 / dt)
                } else {
                    [0.0; 3]
                };
            } else if length(rotated_v) > 0.01 {
                let gravity = self
                    .gravitational_parameter_thousands_m3_s2
                    .map(|gm| gm as f64 * 1_000.0 / length(position).powi(2))
                    .unwrap_or(0.0);
                let bank = if gravity > 1e-12 {
                    lateral.atan2(gravity)
                } else {
                    0.0
                };
                let target_attitude = q_with_roll(rotated_v, unit(position), bank);
                let (next, rate, angular_accel) = attitude_step(
                    attitude,
                    angular_rate,
                    target_attitude,
                    dt,
                    self.angular_velocity_limit_deg_s,
                    self.angular_acceleration_limit_deg_s2,
                );
                attitude = next;
                angular_rate = rate;
                angular_acceleration = angular_accel;
            }
            maximum_angular_speed = maximum_angular_speed.max(length(angular_rate));
            maximum_angular_acceleration =
                maximum_angular_acceleration.max(length(angular_acceleration));
            let longitudinal_speed = dot(q_rotate(attitude, [0.0, 0.0, -1.0]), rotated_v);
            minimum_signed_longitudinal_speed =
                minimum_signed_longitudinal_speed.min(longitudinal_speed);
            maximum_signed_longitudinal_speed =
                maximum_signed_longitudinal_speed.max(longitudinal_speed);
            previous_attitude_ms = at_ms;
            let transition_end_ms = (transition_end_s * 1000.0).round() as i64;
            if at_ms == next_export_ms
                || at_ms == duration_ms
                || at_ms == alignment_end_ms
                || at_ms == transition_end_ms
            {
                samples.push(Native3dSample {
                    elapsed_ms: at_ms,
                    position_xyz_m: position,
                    position_body_fixed_xyz_m: body_p,
                    velocity_xyz_m_s: velocity,
                    ground_velocity_xyz_m_s: rotated_v,
                    acceleration_xyz_m_s2: acceleration,
                    thrust_direction_xyz: if length(acceleration) > 1e-9 {
                        unit(acceleration)
                    } else {
                        [0.0; 3]
                    },
                    attitude_quaternion_xyzw: attitude,
                    signed_longitudinal_speed_m_s: dot(
                        q_rotate(attitude, [0.0, 0.0, -1.0]),
                        rotated_v,
                    ),
                    angular_velocity_xyz_deg_s: angular_rate,
                    angular_acceleration_xyz_deg_s2: angular_acceleration,
                    phase,
                    ground_heading_deg: heading,
                    lateral_acceleration_m_s2: lateral,
                    altitude_m: altitude,
                    vertical_speed_m_s: vertical_speed,
                    segment_index: segment,
                });
                if at_ms == next_export_ms {
                    next_export_ms = next_export_ms.saturating_add(self.sample_step_ms);
                }
            }
            if at_ms == duration_ms {
                break;
            }
            let next_ms = (at_ms + validation_step)
                .min(next_export_ms)
                .min(if at_ms < transition_end_ms {
                    transition_end_ms
                } else {
                    i64::MAX
                })
                .min(duration_ms);
            at_ms = if at_ms < alignment_end_ms {
                next_ms.min(alignment_end_ms)
            } else {
                next_ms
            };
        }
        let departure = rotate(mul(first, self.radius_m as f64), spin_at(0));
        let arrival = rotate(mul(last, self.radius_m as f64), spin_at(duration_ms));
        Ok(Native3dDiagnostic {
            source: "kernel_native_xyz_spline",
            frame: "body_centered_inertial_xyz",
            body_radius_m: self.radius_m,
            gravitational_parameter_thousands_m3_s2: self.gravitational_parameter_thousands_m3_s2,
            rotation_initial_ndeg: self.rotation_initial_ndeg,
            rotation_ndeg_per_day: self.rotation_ndeg_per_day,
            departure_latitude_ndeg: self.latitudes_ndeg[0],
            departure_longitude_ndeg: self.longitudes_ndeg[0],
            arrival_latitude_ndeg: self.latitudes_ndeg[1],
            arrival_longitude_ndeg: self.longitudes_ndeg[1],
            departure_xyz_m: departure,
            arrival_xyz_m: arrival,
            endpoint_error_m: [
                length(sub(samples[0].position_xyz_m, departure)),
                length(sub(samples.last().unwrap().position_xyz_m, arrival)),
            ],
            duration_ms,
            length_m: travelled,
            minimum_altitude_m: minimum,
            maximum_altitude_m: maximum_altitude,
            minimum_contour_altitude_m: minimum_contour_altitude,
            maximum_contour_altitude_m: maximum_contour_altitude,
            maximum_vertical_speed_m_s: maximum_vertical_speed,
            minimum_signed_longitudinal_speed_m_s: minimum_signed_longitudinal_speed,
            maximum_signed_longitudinal_speed_m_s: maximum_signed_longitudinal_speed,
            maximum_acceleration_m_s2: maximum,
            maximum_initial_departure_acceleration_m_s2: maximum_initial_departure_acceleration,
            maximum_lateral_acceleration_m_s2: maximum_lateral,
            maximum_cross_track_m: maximum_cross_track,
            maximum_ground_speed_m_s: maximum_ground_speed,
            departure_transition_direction_xyz_body_fixed: transition_direction,
            departure_transition_direction_overridden: self
                .departure_transition_direction_xyz_body_fixed
                .is_some(),
            waypoint_offset_deg: self.waypoint_offset_deg,
            initial_heading_deg: initial_heading,
            target_heading_deg: target_heading,
            alignment_delta_deg: alignment_delta,
            alignment_duration_ms: (alignment_seconds * 1000.0).round() as i64,
            maximum_angular_speed_deg_s: maximum_angular_speed,
            maximum_angular_acceleration_deg_s2: maximum_angular_acceleration,
            angular_velocity_limit_deg_s: self.angular_velocity_limit_deg_s,
            angular_acceleration_limit_deg_s2: self.angular_acceleration_limit_deg_s2,
            acceleration_limit_m_s2: self.acceleration_mm_s2 as f64 / 1000.0,
            clearance_percent: self.clearance_percent as i64,
            departure_lift_height_m: self.lift_height_m,
            departure_lift_duration_ms: self.lift_duration_ms,
            departure_transition_duration_ms: (DEPARTURE_TRANSITION_S * 1000.0) as i64,
            departure_transition_peak_acceleration_m_s2: transition_peak_acceleration,
            duration_scale: 1.0,
            samples,
        })
    }
}

fn legs(knots: &[Vec3], seconds: &[f64], scale: f64, initial_velocity: Vec3) -> Vec<Leg> {
    let durations: Vec<f64> = seconds.iter().map(|t| t * scale).collect();
    let mut velocities = alloc::vec![[0.0;3];knots.len()];
    velocities[0] = initial_velocity;
    velocities[knots.len() - 2] = mul(unit(knots[knots.len() - 1]), -0.1 / scale);
    for i in 1..knots.len() - 2 {
        let before = length(sub(knots[i], knots[i - 1])) / durations[i - 1];
        let after = length(sub(knots[i + 1], knots[i])) / durations[i];
        velocities[i] = mul(
            unit(sub(knots[i + 1], knots[i - 1])),
            before.min(after) * 1.4,
        );
    }
    (0..seconds.len())
        .map(|i| {
            Leg::new(
                knots[i],
                knots[i + 1],
                velocities[i],
                velocities[i + 1],
                durations[i],
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xyz_joins_are_position_velocity_and_acceleration_continuous() {
        let knots = [
            [10.0, 0.0, 0.0],
            [12.0, 3.0, 5.0],
            [9.0, 8.0, 7.0],
            [4.0, 9.0, 3.0],
        ];
        let segments = legs(&knots, &[2.0, 3.0, 4.0], 1.0, [0.0; 3]);
        for pair in segments.windows(2) {
            let before = pair[0].at(pair[0].seconds);
            let after = pair[1].at(0.0);
            for (a, b) in [
                (before.0, after.0),
                (before.1, after.1),
                (before.2, after.2),
            ] {
                assert!(
                    length(sub(a, b)) < 1e-10,
                    "XYZ join discontinuity: {a:?} ≠ {b:?}"
                );
            }
        }
    }

    #[test]
    fn exports_non_divisor_sample_steps_without_skipping_timestamps() {
        let mut input = request(
            [45_000_000_000, 5_000_000_000],
            [63_000_000_000, -52_000_000_000],
            6_371_000,
            8.0,
        );
        input.sample_step_ms = 1_600;
        let route = input.build().unwrap();
        assert_eq!(route.samples[1].elapsed_ms, 1_600);
        assert_eq!(route.samples[2].elapsed_ms, 3_200);
        assert_eq!(route.samples.last().unwrap().elapsed_ms, route.duration_ms);
    }

    #[test]
    fn contour_sweep_keeps_d1_d2_and_d3_samples_identical() {
        let reference = request(
            [45_000_000_000, 5_000_000_000],
            [63_000_000_000, -52_000_000_000],
            6_371_000,
            0.0,
        )
        .build()
        .unwrap();
        let reference_d3 = reference.departure_transition_direction_xyz_body_fixed;
        for clearance in [1, 2, 5, 10, 15] {
            let mut input = request(
                [45_000_000_000, 5_000_000_000],
                [63_000_000_000, -52_000_000_000],
                6_371_000,
                0.0,
            );
            input.clearance_percent = clearance;
            input.departure_transition_direction_xyz_body_fixed = Some(reference_d3);
            let route = input.build().unwrap();
            assert!(route.departure_transition_direction_overridden);
            assert_eq!(route.clearance_percent, clearance as i64);
            assert_eq!(
                route.departure_transition_direction_xyz_body_fixed,
                reference_d3
            );
            assert_eq!(
                route
                    .samples
                    .iter()
                    .filter(|sample| sample.phase != "D4_xyz_route")
                    .collect::<Vec<_>>(),
                reference
                    .samples
                    .iter()
                    .filter(|sample| sample.phase != "D4_xyz_route")
                    .collect::<Vec<_>>(),
                "clearance {clearance}% changed D1–D3"
            );
            assert!(route.minimum_altitude_m >= -1e-9);
            assert!(route.maximum_acceleration_m_s2 <= route.acceleration_limit_m_s2 + 1e-4);
        }
    }

    fn request(
        latitudes_ndeg: [i64; 2],
        longitudes_ndeg: [i64; 2],
        radius_m: i64,
        waypoint_offset_deg: f64,
    ) -> Native3dRequest {
        Native3dRequest {
            radius_m,
            gravitational_parameter_thousands_m3_s2: Some(if radius_m > 4_000_000 {
                398_600_441_800
            } else {
                4_904_000_000
            }),
            latitudes_ndeg,
            longitudes_ndeg,
            rotation_initial_ndeg: 0,
            rotation_ndeg_per_day: 360_000_000_000,
            departure_ms: 1_926_840_000,
            acceleration_mm_s2: 9_810,
            clearance_percent: 15,
            lift_height_m: 30,
            lift_duration_ms: 11_000,
            sample_step_ms: 5_000,
            waypoint_offset_deg,
            initial_heading_deg: 0.0,
            angular_velocity_limit_deg_s: 30.0,
            angular_acceleration_limit_deg_s2: 15.0,
            departure_transition_direction_xyz_body_fixed: None,
        }
    }

    #[test]
    fn native_xyz_turns_out_of_plane_without_stopping_or_exceeding_thrust() {
        for (lat, lon, radius) in [
            (
                [45_000_000_000, 5_000_000_000],
                [63_000_000_000, -52_000_000_000],
                6_371_000,
            ),
            (
                [-89_000_000_000, -85_000_000_000],
                [0, 100_000_000_000],
                1_737_400,
            ),
        ] {
            let direct = request(lat, lon, radius, 0.0).build().unwrap();
            let detour = request(lat, lon, radius, 8.0).build().unwrap();
            for route in [&direct, &detour] {
                assert!(
                    route.minimum_altitude_m > -1e-6,
                    "{}",
                    route.minimum_altitude_m
                );
                assert!(route.maximum_acceleration_m_s2 <= route.acceleration_limit_m_s2 + 1e-4);
                assert!(
                    route.maximum_initial_departure_acceleration_m_s2 <= 2.001,
                    "initial horizontal acceleration phase exceeds 2 m/s²: {}",
                    route.maximum_initial_departure_acceleration_m_s2
                );
                assert!(route.endpoint_error_m.iter().all(|error| *error < 0.01));
                assert!(
                    length(route.samples.last().unwrap().ground_velocity_xyz_m_s) < 1e-6,
                    "arrival must be stationary relative to the dock: {:?}",
                    route.samples.last().unwrap().ground_velocity_xyz_m_s
                );
                assert!(route.samples.len() > 100);
                assert!(route.maximum_ground_speed_m_s > 1.0);
                let join = route
                    .samples
                    .iter()
                    .max_by(|a, b| {
                        a.position_body_fixed_xyz_m[2].total_cmp(&b.position_body_fixed_xyz_m[2])
                    })
                    .unwrap();
                assert!(join.ground_velocity_xyz_m_s.iter().all(|v| v.is_finite()));
            }
            assert!(
                direct.maximum_cross_track_m < 0.01,
                "{}",
                direct.maximum_cross_track_m
            );
            assert!(
                detour.maximum_cross_track_m > radius as f64 * 0.01,
                "{}",
                detour.maximum_cross_track_m
            );
            assert!(detour.maximum_lateral_acceleration_m_s2 > 0.01);
            let furthest = detour
                .samples
                .iter()
                .max_by(|a, b| {
                    let normal = unit(cross(site(lat[0], lon[0]), site(lat[1], lon[1])));
                    dot(a.position_body_fixed_xyz_m, normal)
                        .abs()
                        .total_cmp(&dot(b.position_body_fixed_xyz_m, normal).abs())
                })
                .unwrap();
            assert!(
                length(furthest.ground_velocity_xyz_m_s) > 1.0,
                "waypoint must not be a stop"
            );
        }
    }

    #[test]
    fn ceres_ahuna_uses_full_d3_acceleration_and_tracks_xyz_flight_path_pitch() {
        let mut input = request(
            [10_000_000_000, -10_500_000_000],
            [0, -44_000_000_000],
            469_700,
            0.0,
        );
        input.gravitational_parameter_thousands_m3_s2 = Some(62_628_400);
        input.rotation_ndeg_per_day = 952_153_199_687;
        input.sample_step_ms = 1_000;
        let route = input.build().unwrap();

        assert_eq!(route.departure_transition_duration_ms, 2_000);
        assert!(
            (1.95..=2.001).contains(&route.maximum_initial_departure_acceleration_m_s2),
            "D3 should use nearly all of the 2 m/s² allowance: {}",
            route.maximum_initial_departure_acceleration_m_s2
        );
        let phases: Vec<&str> = route.samples.iter().map(|sample| sample.phase).collect();
        for expected in [
            "D1_vertical_clearance",
            "D2_heading_alignment",
            "D3_departure_acceleration",
            "D4_xyz_route",
        ] {
            assert!(phases.contains(&expected), "missing phase {expected}");
        }
        assert!(
            route
                .samples
                .iter()
                .filter(|sample| sample.phase == "D3_departure_acceleration")
                .all(|sample| sample.signed_longitudinal_speed_m_s >= -1e-8),
            "D3 must not begin with a negative longitudinal speed"
        );
        let maximum_flight_path_pitch = route
            .samples
            .iter()
            .filter(|sample| sample.phase == "D4_xyz_route")
            .map(|sample| {
                let forward = q_rotate(sample.attitude_quaternion_xyzw, [0.0, 0.0, -1.0]);
                let up = unit(sample.position_body_fixed_xyz_m);
                dot(forward, up).clamp(-1.0, 1.0).asin().abs().to_degrees()
            })
            .fold(0.0, f64::max);
        assert!(
            maximum_flight_path_pitch > 5.0,
            "D4 still holds near the local horizon: {maximum_flight_path_pitch}°"
        );
        assert!(route.maximum_angular_speed_deg_s <= 30.01);
        assert!(route.maximum_angular_acceleration_deg_s2 <= 15.1);
    }

    #[test]
    fn native_xyz_departure_lifts_thirty_metres_in_eleven_seconds_without_horizontal_drift() {
        let mut input = request(
            [45_000_000_000, 5_000_000_000],
            [63_000_000_000, -52_000_000_000],
            6_371_000,
            0.0,
        );
        input.sample_step_ms = 1_000;
        let route = input.build().unwrap();
        let sample_at = |ms| {
            route
                .samples
                .iter()
                .find(|sample| sample.elapsed_ms == ms)
                .unwrap()
        };
        let initial = sample_at(0);
        let top = sample_at(11_000);
        assert!((initial.altitude_m - 0.0).abs() < 1e-6);
        assert!((top.altitude_m - 30.0).abs() < 1e-6);
        assert!(length(initial.ground_velocity_xyz_m_s) < 1e-9);
        assert!(length(top.ground_velocity_xyz_m_s) < 1e-9);
        assert_eq!(top.phase, "D2_heading_alignment");
        assert!(
            q_dot(
                initial.attitude_quaternion_xyzw,
                top.attitude_quaternion_xyzw
            )
            .abs()
                > 0.999
        );
        assert!(route.maximum_angular_speed_deg_s <= route.angular_velocity_limit_deg_s + 0.01);
        assert!(
            route.maximum_angular_acceleration_deg_s2
                <= route.angular_acceleration_limit_deg_s2 + 0.1,
            "maximum angular acceleration {}°/s²",
            route.maximum_angular_acceleration_deg_s2
        );
        for sample in route
            .samples
            .iter()
            .filter(|sample| sample.elapsed_ms <= 11_000)
        {
            // ground_velocity_xyz_m_s is expressed in inertial XYZ; compare it
            // with the equally rotated radial direction, not the body-fixed one.
            let radial = unit(sample.position_xyz_m);
            let tangent_speed = sub(
                sample.ground_velocity_xyz_m_s,
                mul(radial, dot(sample.ground_velocity_xyz_m_s, radial)),
            );
            assert!(
                length(tangent_speed) < 1e-6,
                "horizontal ground speed at {} ms: {:?}",
                sample.elapsed_ms,
                tangent_speed
            );
            let time_s = sample.elapsed_ms as f64 / 1000.0;
            let expected_vertical_acceleration = if time_s >= 11.0 {
                0.0
            } else {
                departure_lift_at(30.0, 11.0, time_s)
                    .expect("valid lift profile")
                    .2
            };
            let omega = route.rotation_ndeg_per_day as f64 * RAD_PER_NDEG / 86_400.0;
            let radius = length(sample.position_xyz_m);
            let expected_inertial_radial_acceleration = expected_vertical_acceleration
                - omega
                    * omega
                    * (sample.position_xyz_m[0].powi(2) + sample.position_xyz_m[1].powi(2))
                    / radius;
            let measured_radial_acceleration = dot(sample.acceleration_xyz_m_s2, radial);
            assert!(
                (measured_radial_acceleration - expected_inertial_radial_acceleration).abs() < 1e-5,
                "radial acceleration at {} ms: measured {}, expected {}",
                sample.elapsed_ms,
                measured_radial_acceleration,
                expected_inertial_radial_acceleration
            );
        }
        assert!(
            route
                .samples
                .iter()
                .filter(|sample| sample.elapsed_ms <= 11_000)
                .map(|sample| length(sample.ground_velocity_xyz_m_s))
                .fold(0.0, f64::max)
                <= 5.0 + 1e-6
        );
        for sample in route
            .samples
            .iter()
            .filter(|sample| sample.elapsed_ms <= 11_000)
        {
            let local_up = q_rotate(sample.attitude_quaternion_xyzw, [0.0, 1.0, 0.0]);
            let local_forward = q_rotate(sample.attitude_quaternion_xyzw, [0.0, 0.0, -1.0]);
            let radial = unit(sample.position_xyz_m);
            assert!(
                dot(local_up, radial) >= 1.0 - 1e-8,
                "D1/D2 roll must remain within the 2° envelope"
            );
            assert!(
                dot(local_forward, radial).abs() <= 1e-8,
                "D1/D2 pitch must remain within the 2° envelope"
            );
        }
    }

    #[test]
    fn departure_lift_profile_is_configurable_and_rejects_unrealizable_requests() {
        let (accel_time, cruise_time, peak_speed) = departure_lift_profile(30.0, 11.0).unwrap();
        assert!((accel_time - 5.0).abs() < 1e-9);
        assert!((cruise_time - 1.0).abs() < 1e-9);
        assert!((peak_speed - 5.0).abs() < 1e-9);

        let (accel_time, cruise_time, peak_speed) = departure_lift_profile(20.0, 10.0).unwrap();
        assert!((cruise_time).abs() < 1e-9);
        assert!((accel_time * peak_speed - 20.0).abs() < 1e-9);
        assert!(peak_speed <= 5.0 && peak_speed / accel_time <= 1.0);

        assert!(departure_lift_profile(30.0, 8.0).is_none());
    }

    #[test]
    fn departure_transition_uses_two_second_acceleration_ramp_and_joins_at_rest_acceleration() {
        let start = [470_000.0, 0.0, 80_000.0];
        let direction = unit([0.8, 0.0, 0.6]);
        let (initial_position, initial_velocity, initial_acceleration) =
            departure_transition_at(start, direction, 2.0, 0.0);
        let (middle_position, middle_velocity, middle_acceleration) =
            departure_transition_at(start, direction, 2.0, 1.0);
        let (end_position, end_velocity, end_acceleration) =
            departure_transition_at(start, direction, 2.0, DEPARTURE_TRANSITION_S);

        assert_eq!(initial_position, start);
        assert!(length(initial_velocity) < 1e-12);
        assert!(length(initial_acceleration) < 1e-12);
        assert!((length(middle_acceleration) - 2.0).abs() < 1e-12);
        assert!(length(middle_velocity) > 0.0);
        assert!(length(end_velocity) > 2.5);
        assert!(length(end_acceleration) < 1e-12);
        assert!(length(sub(end_position, start)) > 2.5);
        assert!(length(sub(end_position, middle_position)) > 0.0);
    }

    #[test]
    fn d4_attitude_preserves_vertical_component_of_guidance_direction() {
        let forward = unit([0.2, 0.7, -0.5]);
        let attitude = q_with_roll(forward, [0.0, 1.0, 0.0], 0.3);
        let displayed_forward = q_rotate(attitude, [0.0, 0.0, -1.0]);
        assert!(length(sub(displayed_forward, forward)) < 1e-10);
        assert!(displayed_forward[1].abs() > 0.7);
    }

    #[test]
    fn departure_alignment_uses_a_bounded_rest_to_rest_rotation() {
        assert_eq!(turn_duration(0.0, 30.0, 15.0), 0.0);
        assert!((turn_duration(30.0, 30.0, 15.0) - 2.8284271247461903).abs() < 1e-9);
        assert!((turn_duration(45.0, 30.0, 15.0) - 3.4641016151377544).abs() < 1e-9);
        assert!((turn_duration(90.0, 30.0, 15.0) - 5.0).abs() < 1e-9);
        assert!((turn_duration(180.0, 30.0, 15.0) - 8.0).abs() < 1e-9);

        let mut input = request(
            [45_000_000_000, 5_000_000_000],
            [63_000_000_000, -52_000_000_000],
            6_371_000,
            0.0,
        );
        input.sample_step_ms = 1_000;
        let reference = request(
            [45_000_000_000, 5_000_000_000],
            [63_000_000_000, -52_000_000_000],
            6_371_000,
            0.0,
        )
        .build()
        .unwrap();
        input.initial_heading_deg = reference.target_heading_deg + 180.0;
        let turned = input.build().unwrap();
        assert!((turned.alignment_delta_deg.abs() - 180.0).abs() < 1e-9);
        assert_eq!(turned.alignment_duration_ms, 8_000);
        assert!(turned.maximum_angular_speed_deg_s <= 30.01);
        assert!(
            turned.maximum_angular_acceleration_deg_s2 <= 15.1,
            "maximum angular acceleration {}°/s²",
            turned.maximum_angular_acceleration_deg_s2
        );
        let alignment_end = turned
            .samples
            .iter()
            .find(|sample| sample.elapsed_ms == 19_000)
            .expect("11 s lift plus 8 s alignment boundary");
        assert_eq!(alignment_end.phase, "D3_departure_acceleration");
        let lift_end = turned
            .samples
            .iter()
            .find(|sample| sample.elapsed_ms == 11_000)
            .expect("lift/alignment boundary");
        assert!(
            length(sub(
                alignment_end.position_body_fixed_xyz_m,
                lift_end.position_body_fixed_xyz_m,
            )) < 1e-6
        );
        assert!(length(alignment_end.ground_velocity_xyz_m_s) < 1e-7);
        let spin = (turned.rotation_initial_ndeg as f64
            + turned.rotation_ndeg_per_day as f64
                * (alignment_end.elapsed_ms + 1_926_840_000) as f64
                / DAY_MS)
            * RAD_PER_NDEG;
        let up = rotate(site(45_000_000_000, 63_000_000_000), spin);
        let longitude = 63_f64.to_radians();
        let east = rotate([-longitude.sin(), longitude.cos(), 0.0], spin);
        let north = unit(cross(up, east));
        let target = turned.target_heading_deg.to_radians();
        let expected_forward = add(mul(north, target.cos()), mul(east, target.sin()));
        let actual_forward = q_rotate(alignment_end.attitude_quaternion_xyzw, [0.0, 0.0, -1.0]);
        assert!(length(sub(actual_forward, expected_forward)) < 1e-8);
        assert!(length(alignment_end.angular_velocity_xyz_deg_s) < 0.01);
        assert!((1.95..=2.001).contains(&turned.maximum_initial_departure_acceleration_m_s2));
        assert_eq!(turned.departure_transition_duration_ms, 2_000);
        for pair in turned.samples.windows(2) {
            let elapsed_s = (pair[1].elapsed_ms - pair[0].elapsed_ms) as f64 / 1000.0;
            let delta_deg = 2.0
                * q_dot(
                    pair[0].attitude_quaternion_xyzw,
                    pair[1].attitude_quaternion_xyzw,
                )
                .abs()
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees();
            assert!(
                delta_deg <= turned.angular_velocity_limit_deg_s * elapsed_s + 0.05,
                "attitude step {}→{} ms rotates {}° in {} s, over the configured rate",
                pair[0].elapsed_ms,
                pair[1].elapsed_ms,
                delta_deg,
                elapsed_s
            );
        }
        for sample in turned.samples.iter().filter(|sample| {
            sample.elapsed_ms >= alignment_end.elapsed_ms
                && sample.elapsed_ms <= alignment_end.elapsed_ms + 2_000
        }) {
            let speed = length(sample.ground_velocity_xyz_m_s);
            if speed > 1e-3 {
                let forward = q_rotate(sample.attitude_quaternion_xyzw, [0.0, 0.0, -1.0]);
                let signed_speed = dot(forward, sample.ground_velocity_xyz_m_s);
                assert!(
                    signed_speed >= -1e-3,
                    "backwards departure in first 2 s: {} m/s at {} ms",
                    signed_speed,
                    sample.elapsed_ms
                );
            }
            assert!(
                length(sample.acceleration_xyz_m_s2) <= 2.1,
                "initial departure acceleration exceeds 2 m/s²: {} at {} ms",
                length(sample.acceleration_xyz_m_s2),
                sample.elapsed_ms
            );
        }
    }
}
