//! Isolated surface-to-surface XYZ route. No planar route or live flight state is consulted.
use alloc::vec::Vec;
use serde::Serialize;

use crate::space::SpaceError;

mod path_timing;
mod terminal;
use path_timing::{Arrival, PathJet, PathTiming, TimingError, TimingLimits};
pub use terminal::TerminalApproach;
use terminal::{TerminalLimits, TerminalPlan};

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
    pub tangential_acceleration_m_s2: f64,
    pub normal_acceleration_m_s2: f64,
    pub jerk_m_s3: f64,
    pub distance_remaining_m: Option<f64>,
    pub thrust_direction_xyz: Vec3,
    pub attitude_quaternion_xyzw: [f64; 4],
    pub local_pitch_deg: f64,
    pub local_roll_deg: f64,
    pub local_heading_deg: f64,
    pub signed_longitudinal_speed_m_s: f64,
    pub angular_velocity_xyz_deg_s: Vec3,
    pub angular_acceleration_xyz_deg_s2: Vec3,
    pub phase: &'static str,
    pub d4_phase: Option<&'static str>,
    pub speed_constraint: &'static str,
    pub ground_heading_deg: Option<f64>,
    pub lateral_acceleration_m_s2: f64,
    pub altitude_m: f64,
    pub vertical_speed_m_s: f64,
    pub segment_index: usize,
}

/// Required calibration inputs for the D5-D8 terminal phase sequence.
/// Built from the agreed `TerminalApproach` and the route; no default is supplied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerminalApproachCalibration {
    pub d5_entry_distance_m: f64,
    pub d5_target_vertical_speed_m_s: f64,
    pub d6_braking_distance_m: f64,
    pub d6_target_surface_speed_m_s: f64,
    pub d7_standoff_altitude_m: f64,
    pub d7_max_surface_speed_m_s: f64,
    pub d7_max_vertical_speed_m_s: f64,
    pub d7_stabilization_duration_ms: i64,
    pub d8_max_descent_speed_m_s: f64,
    pub d8_docking_position_tolerance_m: f64,
    pub d8_docking_speed_tolerance_m_s: f64,
    pub d8_target_attitude_quaternion_xyzw: [f64; 4],
    pub d8_max_attitude_error_deg: f64,
}

impl TerminalApproachCalibration {
    pub fn validate(self) -> bool {
        let positive = [
            self.d5_entry_distance_m,
            self.d5_target_vertical_speed_m_s,
            self.d6_braking_distance_m,
            self.d6_target_surface_speed_m_s,
            self.d7_standoff_altitude_m,
            self.d7_max_surface_speed_m_s,
            self.d7_max_vertical_speed_m_s,
            self.d8_max_descent_speed_m_s,
            self.d8_docking_position_tolerance_m,
            self.d8_docking_speed_tolerance_m_s,
            self.d8_max_attitude_error_deg,
        ];
        positive
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
            && self.d5_entry_distance_m > self.d6_braking_distance_m
            && self.d7_max_surface_speed_m_s <= self.d6_target_surface_speed_m_s
            && self.d7_standoff_altitude_m > self.d8_docking_position_tolerance_m
            && self.d7_stabilization_duration_ms > 0
            && self
                .d8_target_attitude_quaternion_xyzw
                .iter()
                .all(|value| value.is_finite())
            && (self
                .d8_target_attitude_quaternion_xyzw
                .iter()
                .map(|value| value * value)
                .sum::<f64>()
                .sqrt()
                - 1.0)
                .abs()
                < 1e-6
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerminalPhase {
    D4Transit,
    D5DescentAndApproach,
    D6TerminalBraking,
    D7StandOffStabilization,
    D8FinalDescentAndDocking,
    Docked,
}

#[derive(Clone, Copy, Debug)]
pub struct TerminalApproachObservation {
    pub elapsed_ms: i64,
    pub distance_remaining_m: f64,
    pub altitude_m: f64,
    pub surface_speed_m_s: f64,
    pub vertical_speed_m_s: f64,
    pub docking_position_error_m: f64,
    pub docking_speed_m_s: f64,
    pub guidance_attitude_quaternion_xyzw: [f64; 4],
}

fn quaternion_error_deg(a: [f64; 4], b: [f64; 4]) -> Option<f64> {
    let norm_a = a.iter().map(|value| value * value).sum::<f64>().sqrt();
    let norm_b = b.iter().map(|value| value * value).sum::<f64>().sqrt();
    if norm_a <= 1e-12 || norm_b <= 1e-12 || !norm_a.is_finite() || !norm_b.is_finite() {
        return None;
    }
    let dot = a
        .iter()
        .zip(b)
        .map(|(left, right)| left * right)
        .sum::<f64>();
    Some(
        2.0 * (dot.abs() / (norm_a * norm_b))
            .clamp(0.0, 1.0)
            .acos()
            .to_degrees(),
    )
}

/// Terminal phase tracker with a D7-to-D6 retreat if stabilization is lost.
/// It classifies kernel observations only and does not calculate or alter motion.
#[derive(Clone, Copy, Debug)]
pub struct TerminalPhaseTracker {
    phase: TerminalPhase,
    stabilized_since_ms: Option<i64>,
}

impl TerminalPhaseTracker {
    pub const fn new() -> Self {
        Self {
            phase: TerminalPhase::D4Transit,
            stabilized_since_ms: None,
        }
    }

    pub const fn phase(self) -> TerminalPhase {
        self.phase
    }

    pub fn observe(
        &mut self,
        calibration: TerminalApproachCalibration,
        observation: TerminalApproachObservation,
    ) -> TerminalPhase {
        if !calibration.validate()
            || observation.elapsed_ms < 0
            || ![
                observation.distance_remaining_m,
                observation.altitude_m,
                observation.surface_speed_m_s,
                observation.vertical_speed_m_s,
                observation.docking_position_error_m,
                observation.docking_speed_m_s,
            ]
            .iter()
            .all(|value| value.is_finite())
            || observation
                .guidance_attitude_quaternion_xyzw
                .iter()
                .any(|value| !value.is_finite())
        {
            return self.phase;
        }
        self.phase = match self.phase {
            TerminalPhase::D4Transit
                if observation.distance_remaining_m <= calibration.d5_entry_distance_m =>
            {
                TerminalPhase::D5DescentAndApproach
            }
            TerminalPhase::D5DescentAndApproach
                if observation.distance_remaining_m <= calibration.d6_braking_distance_m =>
            {
                TerminalPhase::D6TerminalBraking
            }
            TerminalPhase::D6TerminalBraking => {
                let in_standoff_envelope = observation.altitude_m
                    <= calibration.d7_standoff_altitude_m
                    && observation.surface_speed_m_s <= calibration.d6_target_surface_speed_m_s
                    && observation.surface_speed_m_s <= calibration.d7_max_surface_speed_m_s
                    && observation.vertical_speed_m_s.abs()
                        <= calibration.d7_max_vertical_speed_m_s;
                if in_standoff_envelope {
                    let since = *self
                        .stabilized_since_ms
                        .get_or_insert(observation.elapsed_ms);
                    if observation.elapsed_ms - since >= calibration.d7_stabilization_duration_ms {
                        TerminalPhase::D8FinalDescentAndDocking
                    } else {
                        TerminalPhase::D7StandOffStabilization
                    }
                } else {
                    self.stabilized_since_ms = None;
                    TerminalPhase::D6TerminalBraking
                }
            }
            TerminalPhase::D7StandOffStabilization => {
                let in_standoff_envelope = observation.altitude_m
                    <= calibration.d7_standoff_altitude_m
                    && observation.surface_speed_m_s <= calibration.d6_target_surface_speed_m_s
                    && observation.surface_speed_m_s <= calibration.d7_max_surface_speed_m_s
                    && observation.vertical_speed_m_s.abs()
                        <= calibration.d7_max_vertical_speed_m_s;
                if !in_standoff_envelope {
                    self.stabilized_since_ms = None;
                    TerminalPhase::D6TerminalBraking
                } else if observation.elapsed_ms
                    - self.stabilized_since_ms.unwrap_or(observation.elapsed_ms)
                    >= calibration.d7_stabilization_duration_ms
                {
                    TerminalPhase::D8FinalDescentAndDocking
                } else {
                    TerminalPhase::D7StandOffStabilization
                }
            }
            TerminalPhase::D8FinalDescentAndDocking
                if observation.docking_position_error_m
                    <= calibration.d8_docking_position_tolerance_m
                    && observation.docking_speed_m_s
                        <= calibration.d8_docking_speed_tolerance_m_s
                    && observation.vertical_speed_m_s.abs()
                        <= calibration.d8_max_descent_speed_m_s
                    && quaternion_error_deg(
                        observation.guidance_attitude_quaternion_xyzw,
                        calibration.d8_target_attitude_quaternion_xyzw,
                    )
                    .is_some_and(|error| error <= calibration.d8_max_attitude_error_deg) =>
            {
                TerminalPhase::Docked
            }
            phase => phase,
        };
        self.phase
    }
}

impl Default for TerminalPhaseTracker {
    fn default() -> Self {
        Self::new()
    }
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
    pub maximum_d4_acceleration_m_s2: f64,
    pub maximum_d4_tangential_acceleration_m_s2: f64,
    pub maximum_d4_normal_acceleration_m_s2: f64,
    pub maximum_d4_acceleration_elapsed_ms: Option<i64>,
    pub maximum_d4_acceleration_segment_index: Option<usize>,
    pub maximum_d4_acceleration_distance_m: Option<f64>,
    pub maximum_d4_acceleration_tangential_at_max_m_s2: Option<f64>,
    pub maximum_d4_acceleration_normal_at_max_m_s2: Option<f64>,
    pub maximum_d4_acceleration_speed_at_max_m_s: Option<f64>,
    pub maximum_jerk_m_s3: f64,
    pub maximum_d4_jerk_m_s3: f64,
    pub maximum_jerk_elapsed_ms: i64,
    pub maximum_d4_jerk_elapsed_ms: Option<i64>,
    pub maximum_d4_jerk_segment_index: Option<usize>,
    pub maximum_d4_jerk_distance_m: Option<f64>,
    pub maximum_d4_jerk_speed_m_s: Option<f64>,
    pub intermediate_speed_reductions: usize,
    pub braking_start_ms: Option<i64>,
    pub braking_duration_ms: i64,
    pub d4_altitude_range_m: f64,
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
    pub d4_profile: &'static str,
    pub departure_lift_height_m: i64,
    pub departure_lift_duration_ms: i64,
    pub departure_transition_duration_ms: i64,
    pub departure_transition_peak_acceleration_m_s2: f64,
    pub duration_scale: f64,
    pub jerk_limit_m_s3: Option<f64>,
    pub effective_tangential_jerk_limit_m_s3: Option<f64>,
    pub effective_tangential_jerk_limits_by_leg_m_s3: Vec<f64>,
    #[serde(skip)]
    pub(crate) acceleration_speed_caps: Vec<(f64, f64)>,
    pub samples: Vec<Native3dSample>,
}

/// How the jerk-limited D4 transit is timed along its spatial path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum D4Timing {
    /// Lot D bis: speed plan corrected by successive local caps. Comparison reference.
    LocalCaps,
    /// Lot D ter: one optimization of the whole path under all limits together.
    Global,
}

#[derive(Clone, Copy)]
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
    pub corrected_d4: bool,
    pub jerk_limit_m_s3: Option<f64>,
    pub d4_timing: D4Timing,
    /// Without it, D4 itself stops at the lift height and sinks to the dock.
    pub terminal: Option<TerminalApproach>,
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
/// Acceleration seen from the inertial frame, every argument already turned into
/// it: relative acceleration, Coriolis and centrifugal terms.
fn inertial_acceleration(position: Vec3, velocity: Vec3, acceleration: Vec3, omega: f64) -> Vec3 {
    let axis = [0.0, 0.0, 1.0];
    add(
        add(acceleration, mul(cross(axis, velocity), 2.0 * omega)),
        mul(cross(axis, mul(cross(axis, position), omega)), omega),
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

fn local_attitude_angles(attitude: [f64; 4], position: Vec3, spin_axis: Vec3) -> [f64; 3] {
    let up = unit(position);
    let north_projection = sub(spin_axis, mul(up, dot(spin_axis, up)));
    let north = if length(north_projection) > 1e-10 {
        unit(north_projection)
    } else {
        unit(sub([1.0, 0.0, 0.0], mul(up, up[0])))
    };
    let east_axis = cross(spin_axis, up);
    let east = if length(east_axis) > 1e-10 {
        unit(east_axis)
    } else {
        unit(cross(spin_axis, north))
    };
    let forward = q_rotate(attitude, [0.0, 0.0, -1.0]);
    let horizontal = sub(forward, mul(up, dot(forward, up)));
    let pitch = dot(forward, up).clamp(-1.0, 1.0).asin().to_degrees();
    let heading = if length(horizontal) > 1e-10 {
        dot(horizontal, east)
            .atan2(dot(horizontal, north))
            .to_degrees()
            .rem_euclid(360.0)
    } else {
        0.0
    };
    let horizon_up_projection = sub(up, mul(forward, dot(up, forward)));
    let horizon_up = if length(horizon_up_projection) > 1e-10 {
        unit(horizon_up_projection)
    } else {
        north
    };
    let reference_right = unit(cross(forward, horizon_up));
    let vessel_up = q_rotate(attitude, [0.0, 1.0, 0.0]);
    let roll = dot(vessel_up, reference_right)
        .atan2(dot(vessel_up, horizon_up))
        .to_degrees();
    [pitch, roll, heading]
}
fn q_near(q: [f64; 4], reference: [f64; 4]) -> [f64; 4] {
    if q_dot(q, reference) < 0.0 {
        q.map(|value| -value)
    } else {
        q
    }
}
/// Attitude after `dt` seconds at a constant rate, in degrees per second.
fn q_turned(current: [f64; 4], rate_deg_s: Vec3, dt: f64) -> [f64; 4] {
    let speed = length(rate_deg_s);
    if speed <= 1e-12 {
        return current;
    }
    let step_deg = speed * dt;
    let half = step_deg.to_radians() * 0.5;
    let axis = mul(rate_deg_s, 1.0 / speed);
    let delta = [
        axis[0] * half.sin(),
        axis[1] * half.sin(),
        axis[2] * half.sin(),
        half.cos(),
    ];
    q_normalize(q_mul(delta, current))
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
    let next = q_near(q_turned(current, rate, dt), target);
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
    let accel_deg_s2 = maximum_acceleration;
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
#[derive(Clone)]
struct Leg {
    first: Vec3,
    velocity: Vec3,
    c2: Vec3,
    c3: Vec3,
    c4: Vec3,
    c5: Vec3,
    seconds: f64,
}

const GEOMETRY_SUBDIVISIONS: usize = 1_024;

#[derive(Clone)]
struct CurveLeg {
    shape: Leg,
    radius: Leg,
}

#[derive(Clone, Copy)]
struct CurveState {
    position: Vec3,
    tangent: Vec3,
    curvature: Vec3,
}

#[derive(Clone, Copy)]
struct ArcNode {
    distance_m: f64,
    leg: usize,
    u: f64,
    curvature_m_inv: f64,
}

#[derive(Clone)]
struct CurvePath {
    legs: Vec<CurveLeg>,
    nodes: Vec<ArcNode>,
    total_distance_m: f64,
    /// Leg that leaves the contour for the dock or the D6 gate.
    descent_leg: usize,
}

impl CurveLeg {
    fn at(&self, u: f64) -> CurveState {
        let u = u.clamp(0.0, 1.0);
        let (raw, raw_d, raw_dd) = self.shape.at(u);
        let ([radius, _, _], [radius_d, _, _], [radius_dd, _, _]) = self.radius.at(u);
        let raw_length = length(raw).max(1e-12);
        let direction = mul(raw, 1.0 / raw_length);
        let raw_length_d = dot(direction, raw_d);
        let direction_d = mul(sub(raw_d, mul(direction, raw_length_d)), 1.0 / raw_length);
        let raw_length_dd =
            (dot(raw_d, raw_d) + dot(raw, raw_dd) - raw_length_d * raw_length_d) / raw_length;
        let direction_dd = add(
            add(
                mul(raw_dd, 1.0 / raw_length),
                mul(raw_d, -2.0 * raw_length_d / raw_length.powi(2)),
            ),
            add(
                mul(raw, -raw_length_dd / raw_length.powi(2)),
                mul(raw, 2.0 * raw_length_d.powi(2) / raw_length.powi(3)),
            ),
        );
        let position = mul(direction, radius);
        let derivative = add(mul(direction_d, radius), mul(direction, radius_d));
        let second = add(
            add(mul(direction_dd, radius), mul(direction_d, 2.0 * radius_d)),
            mul(direction, radius_dd),
        );
        let derivative_length = length(derivative).max(1e-12);
        let tangent = mul(derivative, 1.0 / derivative_length);
        let curvature = mul(
            sub(second, mul(tangent, dot(second, tangent))),
            1.0 / derivative_length.powi(2),
        );
        CurveState {
            position,
            tangent,
            curvature,
        }
    }
}

impl Leg {
    /// The four derivative orders of the unit-duration polynomial.
    fn jet(&self, u: f64) -> PathJet {
        let (position, first, second) = self.at(u);
        let third = add(
            mul(self.c3, 6.0),
            add(mul(self.c4, 24.0 * u), mul(self.c5, 60.0 * u * u)),
        );
        [position, first, second, third]
    }
}

/// Derivatives of `scalar * vector` up to the third order.
fn scaled_jet(scalar: [f64; 4], vector: PathJet) -> PathJet {
    const BINOMIAL: [[f64; 4]; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [1.0, 1.0, 0.0, 0.0],
        [1.0, 2.0, 1.0, 0.0],
        [1.0, 3.0, 3.0, 1.0],
    ];
    core::array::from_fn(|order| {
        (0..=order).fold([0.0; 3], |sum, k| {
            add(sum, mul(vector[order - k], BINOMIAL[order][k] * scalar[k]))
        })
    })
}

impl CurveLeg {
    /// Exact derivatives of the position with respect to `u`: no probe, no step.
    fn jet(&self, u: f64) -> PathJet {
        let u = u.clamp(0.0, 1.0);
        let raw = self.shape.jet(u);
        let radius = self.radius.jet(u).map(|[value, _, _]| value);
        // Derivatives of 1 / |raw| from those of |raw|^2.
        let square = dot(raw[0], raw[0]);
        let square_1 = 2.0 * dot(raw[0], raw[1]);
        let square_2 = 2.0 * (dot(raw[1], raw[1]) + dot(raw[0], raw[2]));
        let square_3 = 2.0 * (3.0 * dot(raw[1], raw[2]) + dot(raw[0], raw[3]));
        let inverse = 1.0 / square.sqrt();
        let (rate_1, rate_2, rate_3) = (square_1 / square, square_2 / square, square_3 / square);
        let norm = [
            inverse,
            -0.5 * inverse * rate_1,
            inverse * (0.75 * rate_1 * rate_1 - 0.5 * rate_2),
            inverse * (-1.875 * rate_1.powi(3) + 2.25 * rate_1 * rate_2 - 0.5 * rate_3),
        ];
        scaled_jet(radius, scaled_jet(norm, raw))
    }
}

/// The timed D4 transit, whichever method produced it.
enum D4Plan {
    Speed(SpeedPlan),
    Global(GlobalPlan),
}

struct GlobalPlan {
    path: CurvePath,
    timing: PathTiming,
    jerk_limit_m_s3: f64,
    /// Start of the last uninterrupted deceleration before the stop above the dock.
    braking_start_s: f64,
    stop_s: f64,
}

/// Body-fixed state on D4: distance, tangential and normal acceleration, active
/// constraint and phase accompany the three vectors and the leg.
struct D4State {
    position: Vec3,
    velocity: Vec3,
    acceleration: Vec3,
    leg: usize,
    distance_m: f64,
    tangential: f64,
    normal: f64,
    constraint: &'static str,
}

impl GlobalPlan {
    fn build(
        path: CurvePath,
        initial_speed: f64,
        arrival: Option<Arrival>,
        limits: TimingLimits,
    ) -> Result<Self, SpaceError> {
        let jet = |leg: usize, u: f64| path.legs[leg].jet(u);
        let timing = PathTiming::build(&jet, path.legs.len(), initial_speed, arrival, limits)
            .map_err(|error| match error {
                TimingError::InitialStateInfeasible | TimingError::ArrivalStateInfeasible => {
                    SpaceError::BadAcceleration
                }
                TimingError::NumericalFailure => SpaceError::NotConverged,
                TimingError::BudgetExceeded => SpaceError::BudgetExceeded,
            })?;
        let stop_s = if arrival.is_some() {
            timing.duration_s
        } else {
            timing.last_section_start_s()
        };
        let braking_start_s = timing
            .cell_times()
            .rev()
            .filter(|at| *at < stop_s)
            .take_while(|at| {
                let state = timing.state_at(&jet, *at);
                dot(state.velocity, state.acceleration) < 0.0
            })
            .last()
            .unwrap_or(stop_s);
        Ok(Self {
            path,
            timing,
            jerk_limit_m_s3: limits.jerk_m_s3,
            braking_start_s,
            stop_s,
        })
    }

    fn state_at_time(&self, time_s: f64) -> D4State {
        let state = self
            .timing
            .state_at(&|leg, u| self.path.legs[leg].jet(u), time_s);
        let speed = length(state.velocity);
        let tangential = if speed > 1e-9 {
            dot(state.acceleration, state.velocity) / speed
        } else {
            0.0
        };
        D4State {
            position: state.position,
            velocity: state.velocity,
            acceleration: state.acceleration,
            leg: state.leg,
            distance_m: self.path.distance_at(state.leg, state.u),
            tangential,
            normal: (dot(state.acceleration, state.acceleration) - tangential * tangential)
                .max(0.0)
                .sqrt(),
            constraint: if time_s >= self.stop_s {
                "terminal_conditions"
            } else if time_s >= self.braking_start_s {
                "terminal_braking"
            } else if state.jerk_limited() {
                "jerk"
            } else {
                "propulsion"
            },
        }
    }
}

impl SpeedPlan {
    fn d4_state_at_time(&self, time_s: f64) -> D4State {
        let (distance, speed, tangential, curvature_limited, terminal, plan_constraint) =
            self.state_at_time(time_s);
        let curve = if self.jerk_limit_m_s3.is_some() {
            self.path.at_distance_jerk(distance)
        } else {
            self.path.at_distance(distance)
        };
        let normal = mul(curve.curvature, speed * speed);
        D4State {
            position: curve.position,
            velocity: mul(curve.tangent, speed),
            acceleration: add(mul(curve.tangent, tangential), normal),
            leg: self.path.leg_at_distance(distance),
            distance_m: distance,
            tangential,
            normal: length(normal),
            constraint: if terminal {
                "terminal_conditions"
            } else if tangential < -1e-5 {
                plan_constraint
            } else if curvature_limited {
                "curvature"
            } else {
                "propulsion"
            },
        }
    }
}

impl D4Plan {
    fn path(&self) -> &CurvePath {
        match self {
            Self::Speed(plan) => &plan.path,
            Self::Global(plan) => &plan.path,
        }
    }

    fn speed_plan(&self) -> Option<&SpeedPlan> {
        match self {
            Self::Speed(plan) => Some(plan),
            Self::Global(_) => None,
        }
    }

    fn duration_s(&self) -> f64 {
        match self {
            Self::Speed(plan) => plan.duration_s,
            Self::Global(plan) => plan.timing.duration_s,
        }
    }

    fn jerk_limit_m_s3(&self) -> Option<f64> {
        match self {
            Self::Speed(plan) => plan.jerk_limit_m_s3,
            Self::Global(plan) => Some(plan.jerk_limit_m_s3),
        }
    }

    fn profile(&self) -> &'static str {
        match self {
            Self::Speed(plan) if plan.jerk_limit_m_s3.is_some() => {
                "jerk_limited_curvature_speed_plan"
            }
            Self::Speed(_) => "curvature_limited_speed_plan",
            Self::Global(_) => "global_jerk_limited_time_parameterization",
        }
    }

    fn state_at_time(&self, time_s: f64) -> D4State {
        match self {
            Self::Speed(plan) => plan.d4_state_at_time(time_s),
            Self::Global(plan) => plan.state_at_time(time_s),
        }
    }
}

impl CurvePath {
    /// Length travelled along the path up to `u` on a leg.
    fn distance_at(&self, leg: usize, u: f64) -> f64 {
        let upper = self
            .nodes
            .partition_point(|node| (node.leg, node.u) < (leg, u))
            .clamp(1, self.nodes.len() - 1);
        let (left, right) = (self.nodes[upper - 1], self.nodes[upper]);
        // The first node of a leg is the last one of the previous leg.
        let left_u = if left.leg == right.leg { left.u } else { 0.0 };
        let fraction = ((u - left_u) / (right.u - left_u)).clamp(0.0, 1.0);
        left.distance_m + (right.distance_m - left.distance_m) * fraction
    }

    fn new(
        knots: &[Vec3],
        start_direction: Vec3,
        refine_leg_endpoints: bool,
        // Straight direction of a path left in motion at its last knot. Without
        // it, the last leg is the vertical one from the lift height to the dock.
        arrival_direction: Option<Vec3>,
    ) -> Result<Self, SpaceError> {
        let mut tangents = alloc::vec![[0.0; 3]; knots.len()];
        let first_length = length(sub(knots[1], knots[0]));
        tangents[0] = mul(unit(start_direction), first_length);
        let stops = if arrival_direction.is_some() { 1 } else { 2 };
        for index in 1..knots.len() - stops {
            let before = length(sub(knots[index], knots[index - 1]));
            let after = length(sub(knots[index + 1], knots[index]));
            tangents[index] = mul(
                unit(sub(knots[index + 1], knots[index - 1])),
                (before + after) * 0.5,
            );
        }
        let last = *knots.last().ok_or(SpaceError::BadAcceleration)?;
        let final_leg_length = length(sub(last, knots[knots.len() - 2]));
        if let Some(direction) = arrival_direction {
            tangents[knots.len() - 1] = mul(direction, final_leg_length);
        } else {
            tangents[knots.len() - 2] = mul(unit(last), -final_leg_length);
            tangents[knots.len() - 1] = tangents[knots.len() - 2];
        }
        let first_up = unit(knots[0]);
        let start_radius_slope = dot(tangents[0], first_up);
        let mut legs = Vec::with_capacity(knots.len() - 1);
        for index in 0..knots.len() - 1 {
            let start_radius = length(knots[index]);
            let end_radius = length(knots[index + 1]);
            let radius_start_slope = if index == 0 { start_radius_slope } else { 0.0 };
            let shape = if index == 0 {
                let tangent = sub(tangents[0], mul(first_up, start_radius_slope));
                Leg::new_with_accel(
                    knots[index],
                    knots[index + 1],
                    tangents[index],
                    tangents[index + 1],
                    mul(
                        first_up,
                        -start_radius * length(tangent).powi(2) / start_radius.powi(2),
                    ),
                    [0.0; 3],
                    1.0,
                )
            } else {
                Leg::new(
                    knots[index],
                    knots[index + 1],
                    tangents[index],
                    tangents[index + 1],
                    1.0,
                )
            };
            // Derivatives of |p| on a straight line: the leg ends without curvature.
            let (radius_end_slope, radius_end_bend) =
                if arrival_direction.is_some() && index + 2 == knots.len() {
                    let tangent = tangents[index + 1];
                    let slope = dot(tangent, unit(knots[index + 1]));
                    (slope, (dot(tangent, tangent) - slope * slope) / end_radius)
                } else {
                    (0.0, 0.0)
                };
            let radius = Leg::new_with_accel(
                [start_radius, 0.0, 0.0],
                [end_radius, 0.0, 0.0],
                [radius_start_slope, 0.0, 0.0],
                [radius_end_slope, 0.0, 0.0],
                [0.0; 3],
                [radius_end_bend, 0.0, 0.0],
                1.0,
            );
            legs.push(CurveLeg { shape, radius });
        }

        let descent_leg = legs.len() - stops;
        let mut nodes = Vec::with_capacity(legs.len() * GEOMETRY_SUBDIVISIONS + 1);
        let mut distance = 0.0;
        let mut previous: Option<Vec3> = None;
        for (leg_index, leg) in legs.iter().enumerate() {
            let parameters = if refine_leg_endpoints {
                let mut parameters = (0..=GEOMETRY_SUBDIVISIONS)
                    .map(|step| step as f64 / GEOMETRY_SUBDIVISIONS as f64)
                    .collect::<Vec<_>>();
                // Curvature can change rapidly at the ends of the radial lift and dock
                // legs. Add geometric-spaced samples there so their local caps are not
                // inferred from a centimetre-scale interval alone.
                for exponent in 1..=10 {
                    let offset = 10.0_f64.powi(-exponent);
                    parameters.push(offset);
                    parameters.push(1.0 - offset);
                }
                parameters.sort_by(f64::total_cmp);
                parameters.dedup_by(|a, b| (*a - *b).abs() <= 1e-14);
                parameters
            } else {
                (0..=GEOMETRY_SUBDIVISIONS)
                    .map(|step| step as f64 / GEOMETRY_SUBDIVISIONS as f64)
                    .collect::<Vec<_>>()
            };
            for (step, u) in parameters.into_iter().enumerate() {
                if leg_index > 0 && step == 0 {
                    continue;
                }
                let state = leg.at(u);
                if let Some(previous_position) = previous {
                    distance += length(sub(state.position, previous_position));
                }
                previous = Some(state.position);
                nodes.push(ArcNode {
                    distance_m: distance,
                    leg: leg_index,
                    u,
                    curvature_m_inv: length(state.curvature),
                });
            }
        }
        let descent_end_m = nodes
            .iter()
            .find(|node| node.leg == descent_leg && (node.u - 1.0).abs() < 1e-12)
            .map(|node| node.distance_m)
            .ok_or(SpaceError::BadAcceleration)?;
        if distance <= 0.0 || (arrival_direction.is_none() && descent_end_m >= distance) {
            return Err(SpaceError::BadAcceleration);
        }
        Ok(Self {
            legs,
            nodes,
            total_distance_m: distance,
            descent_leg,
        })
    }

    fn at_distance_jerk(&self, distance_m: f64) -> CurveState {
        let state = self.at_distance(distance_m);
        let distance_m = distance_m.clamp(0.0, self.total_distance_m);
        let leg = self.leg_at_distance(distance_m);
        let first = self.nodes.partition_point(|node| node.leg < leg);
        let end = self
            .nodes
            .partition_point(|node| node.leg <= leg)
            .saturating_sub(1);
        let leg_start_m = self.nodes[first].distance_m;
        let leg_end_m = self.nodes[end].distance_m;
        let probe_m = 0.1_f64.min((leg_end_m - leg_start_m) * 0.01).max(1e-5);
        let (tangent, curvature) = if distance_m - leg_start_m < probe_m {
            let p0 = self.at_distance(distance_m).position;
            let p1 = self
                .at_distance((distance_m + probe_m).min(leg_end_m))
                .position;
            let p2 = self
                .at_distance((distance_m + 2.0 * probe_m).min(leg_end_m))
                .position;
            let t0 = unit(sub(p1, p0));
            let t1 = unit(sub(p2, p1));
            (t0, mul(sub(t1, t0), 1.0 / probe_m))
        } else if leg_end_m - distance_m < probe_m {
            let p0 = self
                .at_distance((distance_m - 2.0 * probe_m).max(leg_start_m))
                .position;
            let p1 = self
                .at_distance((distance_m - probe_m).max(leg_start_m))
                .position;
            let p2 = self.at_distance(distance_m).position;
            let t0 = unit(sub(p1, p0));
            let t1 = unit(sub(p2, p1));
            (t1, mul(sub(t1, t0), 1.0 / probe_m))
        } else {
            let before = self.at_distance(distance_m - probe_m).position;
            let center = self.at_distance(distance_m).position;
            let after = self.at_distance(distance_m + probe_m).position;
            let t0 = unit(sub(center, before));
            let t1 = unit(sub(after, center));
            (unit(sub(after, before)), mul(sub(t1, t0), 1.0 / probe_m))
        };
        CurveState {
            tangent,
            curvature,
            ..state
        }
    }

    fn at_distance(&self, distance_m: f64) -> CurveState {
        let distance_m = distance_m.clamp(0.0, self.total_distance_m);
        let upper = self
            .nodes
            .partition_point(|node| node.distance_m < distance_m)
            .clamp(1, self.nodes.len() - 1);
        let left = self.nodes[upper - 1];
        let right = self.nodes[upper];
        let span = (right.distance_m - left.distance_m).max(1e-12);
        let fraction = ((distance_m - left.distance_m) / span).clamp(0.0, 1.0);
        let (leg, u) = if left.leg == right.leg {
            (right.leg, left.u + (right.u - left.u) * fraction)
        } else {
            (right.leg, right.u * fraction)
        };
        self.legs[leg].at(u)
    }

    fn leg_at_distance(&self, distance_m: f64) -> usize {
        let upper = self
            .nodes
            .partition_point(|node| node.distance_m < distance_m)
            .clamp(1, self.nodes.len() - 1);
        self.nodes[upper].leg
    }

    fn node_at_distance(&self, distance_m: f64) -> ArcNode {
        let upper = self
            .nodes
            .partition_point(|node| node.distance_m < distance_m)
            .clamp(1, self.nodes.len() - 1);
        let left = self.nodes[upper - 1];
        let right = self.nodes[upper];
        let span = (right.distance_m - left.distance_m).max(1e-12);
        let fraction = ((distance_m - left.distance_m) / span).clamp(0.0, 1.0);
        let (leg, u) = if left.leg == right.leg {
            (right.leg, left.u + (right.u - left.u) * fraction)
        } else {
            (right.leg, right.u * fraction)
        };
        ArcNode {
            distance_m,
            leg,
            u,
            curvature_m_inv: length(self.legs[leg].at(u).curvature),
        }
    }
}

impl SpeedPlan {
    fn build(
        path: CurvePath,
        initial_speed: f64,
        acceleration_limit: f64,
        jerk_limit_m_s3: Option<f64>,
        tangential_jerk_scales: &[f64],
        local_speed_caps: &[(f64, f64)],
    ) -> Result<Self, SpaceError> {
        let terminal_distance_m = (path.total_distance_m * 0.08).min(10_000.0);
        if terminal_distance_m <= 0.0 || terminal_distance_m >= path.total_distance_m {
            return Err(SpaceError::BadAcceleration);
        }
        let terminal_start_m = path.total_distance_m - terminal_distance_m;
        let jerk_profile = jerk_limit_m_s3.is_some();
        let mut main_nodes = if jerk_profile {
            path.nodes.clone()
        } else {
            path.nodes
                .iter()
                .copied()
                .take_while(|node| node.distance_m < terminal_start_m)
                .collect::<Vec<_>>()
        };
        if !jerk_profile {
            main_nodes.push(path.node_at_distance(terminal_start_m));
        }
        let terminal_start_index = main_nodes.len() - 1;
        // Lot C retains its historical half-budget allocation. The jerk-limited
        // D bis planner instead starts from the vessel's full physical envelope;
        // the sampled vector-acceleration check below rejects any combined
        // tangential/normal demand that exceeds it.
        let tangential_plan_limit = if jerk_profile {
            acceleration_limit
        } else {
            acceleration_limit * 0.5
        };
        let normal_plan_limit = if jerk_profile {
            acceleration_limit
        } else {
            acceleration_limit * 0.5
        };
        let terminal_speed = (1.5 * tangential_plan_limit * terminal_distance_m).sqrt();
        let mut distances = main_nodes
            .iter()
            .map(|node| node.distance_m)
            .collect::<Vec<_>>();
        let mut speed_caps = main_nodes
            .iter()
            .map(|node| {
                let curvature = if jerk_profile {
                    length(path.at_distance_jerk(node.distance_m).curvature)
                } else {
                    node.curvature_m_inv
                };
                if curvature > 1e-14 {
                    (normal_plan_limit / curvature).sqrt()
                } else {
                    f64::INFINITY
                }
            })
            .collect::<Vec<_>>();
        let mut local_speed_cap_indices = Vec::new();
        for &(distance_m, speed_m_s) in local_speed_caps {
            if speed_m_s.is_finite() && speed_m_s > 0.0 {
                for index in 0..main_nodes.len() {
                    let distance_to_constraint = (distances[index] - distance_m).abs();
                    let reachable_cap = if jerk_profile {
                        let leg = path.leg_at_distance(distances[index]);
                        let jerk = jerk_limit_m_s3.expect("jerk profile has a jerk limit")
                            * tangential_jerk_scales[leg];
                        // Skip a cap whose braking/recovery envelope cannot tighten
                        // the current bound; avoid a 56-step root search per node.
                        if speed_caps[index].is_finite()
                            && (speed_caps[index] <= speed_m_s
                                || jerk_transition_distance(
                                    speed_m_s,
                                    speed_caps[index],
                                    acceleration_limit,
                                    jerk,
                                ) <= distance_to_constraint)
                        {
                            continue;
                        }
                        maximum_jerk_reachable_speed(
                            speed_m_s,
                            distance_to_constraint,
                            acceleration_limit,
                            jerk,
                        )
                    } else {
                        (speed_m_s.powi(2) + 2.0 * acceleration_limit * distance_to_constraint)
                            .sqrt()
                    };
                    if reachable_cap < speed_caps[index] {
                        speed_caps[index] = reachable_cap;
                        local_speed_cap_indices.push(index);
                    }
                }
            }
        }
        let mut speed_constraints = speed_caps
            .iter()
            .map(|cap| {
                if cap.is_finite() {
                    "curvature"
                } else {
                    "propulsion"
                }
            })
            .collect::<Vec<_>>();
        for index in local_speed_cap_indices {
            speed_constraints[index] = "acceleration_budget";
        }
        if let Some(jerk_limit) = jerk_limit_m_s3 {
            for index in 0..main_nodes.len() {
                let leg = main_nodes[index].leg;
                let leg_first = main_nodes.partition_point(|node| node.leg < leg);
                let leg_end = main_nodes.partition_point(|node| node.leg <= leg);
                let leg_start_m = main_nodes[leg_first].distance_m;
                let leg_end_m = main_nodes[leg_end - 1].distance_m;
                // Differentiate curvature over a physical baseline, not between
                // adjacent parameter samples. The endpoint-refinement mesh is
                // highly nonuniform; adjacent differences turn harmless spline
                // round-off into thousands of false local speed minima.
                let derivative_window_m =
                    1_000.0_f64.min((leg_end_m - leg_start_m) * 0.05).max(100.0);
                let d0 = (main_nodes[index].distance_m - derivative_window_m).max(leg_start_m);
                let d1 = (main_nodes[index].distance_m + derivative_window_m).min(leg_end_m);
                let curvature_derivative = if d1 - d0 > 1e-3 {
                    length(sub(
                        path.at_distance_jerk(d1).curvature,
                        path.at_distance_jerk(d0).curvature,
                    )) / (d1 - d0)
                } else {
                    0.0
                };
                let curvature_jerk_cap = if curvature_derivative > 1e-15 {
                    (jerk_limit / curvature_derivative).cbrt()
                } else {
                    f64::INFINITY
                };
                if curvature_jerk_cap < speed_caps[index] {
                    speed_constraints[index] = "jerk";
                }
                speed_caps[index] = speed_caps[index].min(curvature_jerk_cap);
            }
            // A non-tangent-continuous spline join is a real corner in the path.
            // Preserve its positions and handle it as a planned stop instead of
            // allowing an instantaneous velocity-direction change.
            for index in 1..main_nodes.len() {
                if main_nodes[index].leg == main_nodes[index - 1].leg {
                    continue;
                }
                let previous_leg = main_nodes[index - 1].leg;
                let next_leg = main_nodes[index].leg;
                let incoming = path.legs[previous_leg].at(1.0).tangent;
                let outgoing = path.legs[next_leg].at(0.0).tangent;
                if dot(incoming, outgoing).clamp(-1.0, 1.0).acos() > 1e-4 {
                    speed_caps[index - 1] = 0.0;
                    speed_constraints[index - 1] = "curvature";
                }
            }
        }
        let terminal_speed = terminal_speed.min(speed_caps[terminal_start_index]);
        if initial_speed > speed_caps[0] * (1.0 + 1e-6) {
            return Err(SpaceError::BadAcceleration);
        }
        if !jerk_profile {
            let global_cap = (initial_speed * initial_speed
                + 2.0 * tangential_plan_limit * terminal_start_m)
                .sqrt()
                .max(terminal_speed);
            for cap in &mut speed_caps {
                *cap = cap.min(global_cap);
            }
            for (index, cap) in speed_caps.iter().enumerate() {
                if !cap.is_finite() || *cap >= global_cap {
                    speed_constraints[index] = "propulsion";
                }
            }
        }
        if let Some(jerk_limit_m_s3) = jerk_limit_m_s3 {
            if !jerk_limit_m_s3.is_finite() || jerk_limit_m_s3 <= 0.0 {
                return Err(SpaceError::BadAcceleration);
            }
            return Self::build_jerk_profile(
                path,
                distances,
                main_nodes,
                speed_caps,
                speed_constraints,
                terminal_start_index,
                terminal_start_m,
                initial_speed,
                acceleration_limit,
                jerk_limit_m_s3,
                tangential_jerk_scales,
            );
        }
        let mut speeds = speed_caps.clone();
        speeds[0] = initial_speed;
        speeds[terminal_start_index] = terminal_speed;
        speed_constraints[terminal_start_index] = "terminal_braking";
        for _ in 0..8 {
            for index in 0..terminal_start_index {
                let ds = distances[index + 1] - distances[index];
                let reachable =
                    (speeds[index] * speeds[index] + 2.0 * tangential_plan_limit * ds).sqrt();
                if reachable < speeds[index + 1] {
                    speeds[index + 1] = reachable;
                    speed_constraints[index + 1] = "propulsion";
                }
                if speed_caps[index + 1] < speeds[index + 1] {
                    speeds[index + 1] = speed_caps[index + 1];
                    speed_constraints[index + 1] = "curvature";
                }
            }
            if speeds[terminal_start_index] + 1e-8 < terminal_speed {
                return Err(SpaceError::BadAcceleration);
            }
            for index in (0..terminal_start_index).rev() {
                let ds = distances[index + 1] - distances[index];
                let reachable = (speeds[index + 1] * speeds[index + 1]
                    + 2.0 * tangential_plan_limit * ds)
                    .sqrt();
                if reachable < speeds[index] {
                    speeds[index] = reachable;
                    speed_constraints[index] = speed_constraints[index + 1];
                }
                if speed_caps[index] < speeds[index] {
                    speeds[index] = speed_caps[index];
                    speed_constraints[index] = "curvature";
                }
            }
            speeds[0] = initial_speed;
            speeds[terminal_start_index] = terminal_speed;
        }
        if speeds
            .iter()
            .any(|speed| !speed.is_finite() || *speed <= 0.0)
        {
            return Err(SpaceError::BadAcceleration);
        }
        let squared_speeds = speeds.iter().map(|speed| speed * speed).collect::<Vec<_>>();
        if jerk_limit_m_s3.is_some_and(|limit| !limit.is_finite() || limit <= 0.0) {
            return Err(SpaceError::BadAcceleration);
        }
        let terminal_speed = squared_speeds[terminal_start_index].sqrt();
        if terminal_speed <= 0.0 {
            return Err(SpaceError::BadAcceleration);
        }
        let squared_speed_slopes =
            monotone_slopes(&distances, &squared_speeds, terminal_distance_m);
        let mut interval_times_s = Vec::with_capacity(distances.len());
        let mut duration_s = 0.0;
        for index in 0..distances.len() - 1 {
            let dt = integrate_inverse_speed(
                distances[index],
                distances[index + 1],
                distances[index + 1],
                squared_speeds[index],
                squared_speeds[index + 1],
                squared_speed_slopes[index],
                squared_speed_slopes[index + 1],
            );
            if !dt.is_finite() || dt <= 0.0 {
                return Err(SpaceError::BadTime);
            }
            duration_s += dt;
            interval_times_s.push(duration_s);
        }
        let terminal_duration_s = 3.0 * terminal_distance_m / terminal_speed;
        Ok(Self {
            path,
            distances_m: core::mem::take(&mut distances),
            squared_speeds,
            squared_speed_slopes,
            speed_constraints,
            interval_times_s,
            duration_s: duration_s + terminal_duration_s,
            terminal_speed_m_s: terminal_speed,
            terminal_duration_s,
            acceleration_limit_m_s2: acceleration_limit,
            jerk_limit_m_s3,
            effective_tangential_jerk_limit_m_s3: None,
            effective_tangential_jerk_limits_by_leg_m_s3: Vec::new(),
            jerk_phases: None,
        })
    }

    fn build_jerk_profile(
        path: CurvePath,
        distances: Vec<f64>,
        nodes: Vec<ArcNode>,
        mut speed_caps: Vec<f64>,
        mut speed_constraints: Vec<&'static str>,
        terminal_start_index: usize,
        terminal_start_m: f64,
        initial_speed_m_s: f64,
        acceleration_limit_m_s2: f64,
        jerk_limit_m_s3: f64,
        tangential_jerk_scales: &[f64],
    ) -> Result<Self, SpaceError> {
        // Tangential thrust may use the full physical limit on straight
        // sections. Curvature consumes part of that vector budget locally and
        // is checked against the combined acceleration after construction.
        let tangential_limit = acceleration_limit_m_s2;
        if tangential_jerk_scales.len() != path.legs.len()
            || tangential_jerk_scales
                .iter()
                .any(|scale| !scale.is_finite() || !(0.0..=1.0).contains(scale))
        {
            return Err(SpaceError::BadAcceleration);
        }
        let terminal_speed_m_s = 0.0;
        if initial_speed_m_s > speed_caps[0] * (1.0 + 1e-6) {
            return Err(SpaceError::BadAcceleration);
        }

        let mut critical = alloc::vec![0, terminal_start_index];
        let mut corner_nodes = Vec::new();
        // Inspect the dense path envelope in 1 km windows while retaining only
        // each window's physically active local cap. These events sample the
        // geometry/jerk envelope; they do not impose a speed value themselves.
        const CONSTRAINT_WINDOW_M: f64 = 1_000.0;
        let mut window_start = 0;
        while window_start < terminal_start_index {
            let target_distance = distances[window_start] + CONSTRAINT_WINDOW_M;
            let window_end = distances
                .partition_point(|distance| *distance < target_distance)
                .min(terminal_start_index)
                .max(window_start + 1);
            if let Some((offset, _)) = speed_caps[window_start..=window_end]
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(b.1))
            {
                critical.push(window_start + offset);
            }
            window_start = window_end;
        }
        // Smooth spline joins are not maneuver boundaries: making each one a
        // separate S-curve forces an unnecessary acceleration/braking cycle.
        // Keep only joins whose geometric tangent actually changes, and model
        // those as planned zero-speed corners below.
        for index in 1..nodes.len() {
            if nodes[index].leg == nodes[index - 1].leg {
                continue;
            }
            if distances[index] - distances[index - 1] <= 1e-3 {
                continue;
            }
            let previous_leg = nodes[index - 1].leg;
            let next_leg = nodes[index].leg;
            let incoming = path.legs[previous_leg].at(1.0).tangent;
            let outgoing = path.legs[next_leg].at(0.0).tangent;
            if dot(incoming, outgoing).clamp(-1.0, 1.0).acos() > 1e-4 {
                speed_caps[index - 1] = 0.0;
                speed_constraints[index - 1] = "curvature";
                corner_nodes.push(index - 1);
            }
        }
        critical.extend(corner_nodes);
        critical.sort_unstable();
        critical.dedup();
        let critical_caps = critical
            .iter()
            .map(|index| speed_caps[*index])
            .collect::<Vec<_>>();
        let mut critical_constraints = critical
            .iter()
            .map(|index| speed_constraints[*index])
            .collect::<Vec<_>>();
        *critical_constraints.last_mut().ok_or(SpaceError::BadTime)? = "terminal_conditions";
        let mut speeds = critical_caps;
        speeds[0] = initial_speed_m_s;
        let terminal_index = speeds.len() - 1;
        speeds[terminal_index] = terminal_speed_m_s;

        for _ in 0..4 {
            for index in 1..critical.len() {
                let distance = distances[critical[index]] - distances[critical[index - 1]];
                let leg = path.leg_at_distance(
                    (distances[critical[index]] + distances[critical[index - 1]]) * 0.5,
                );
                let local_jerk_limit = jerk_limit_m_s3 * tangential_jerk_scales[leg];
                let reachable = maximum_jerk_reachable_speed(
                    speeds[index - 1],
                    distance,
                    tangential_limit,
                    local_jerk_limit,
                );
                if reachable < speeds[index] {
                    let acceleration_reachable =
                        (speeds[index - 1].powi(2) + 2.0 * tangential_limit * distance).sqrt();
                    speeds[index] = reachable;
                    critical_constraints[index] = if reachable + 1e-6 < acceleration_reachable {
                        "jerk"
                    } else {
                        "propulsion"
                    };
                }
            }
            for index in (0..terminal_index).rev() {
                let distance = distances[critical[index + 1]] - distances[critical[index]];
                let leg = path.leg_at_distance(
                    (distances[critical[index + 1]] + distances[critical[index]]) * 0.5,
                );
                let local_jerk_limit = jerk_limit_m_s3 * tangential_jerk_scales[leg];
                let reachable = maximum_jerk_reachable_speed(
                    speeds[index + 1],
                    distance,
                    tangential_limit,
                    local_jerk_limit,
                );
                if reachable < speeds[index] {
                    let acceleration_reachable =
                        (speeds[index + 1].powi(2) + 2.0 * tangential_limit * distance).sqrt();
                    speeds[index] = reachable;
                    critical_constraints[index] = if matches!(
                        critical_constraints[index + 1],
                        "terminal_braking" | "terminal_conditions"
                    ) {
                        "terminal_braking"
                    } else if reachable + 1e-6 < acceleration_reachable {
                        "jerk"
                    } else {
                        "propulsion"
                    };
                }
            }
            if speeds[0] + 1e-6 < initial_speed_m_s {
                return Err(SpaceError::BadAcceleration);
            }
            if speeds[terminal_index] + 1e-6 < terminal_speed_m_s {
                return Err(SpaceError::BadAcceleration);
            }
            speeds[0] = initial_speed_m_s;
            speeds[terminal_index] = terminal_speed_m_s;
        }

        let mut phases = Vec::new();
        let mut time_s = 0.0;
        let mut distance_m = distances[0];
        let mut speed_m_s = initial_speed_m_s;
        let mut acceleration_m_s2 = 0.0;
        for index in 0..terminal_index {
            let first = critical[index];
            let last = critical[index + 1];
            let interval_distance = distances[last] - distances[first];
            let leg = path.leg_at_distance((distances[first] + distances[last]) * 0.5);
            let tangential_jerk_limit_m_s3 = jerk_limit_m_s3 * tangential_jerk_scales[leg];
            // End-point caps are already represented by `speeds`; only interior
            // samples constrain the peak. Folding an endpoint's local minimum over
            // the whole interval would flatten the entire leg to that speed.
            let interval_cap = speed_caps[first + 1..last]
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
            let minimum_peak = speeds[index].max(speeds[index + 1]);
            // A dense-mesh cap may dip slightly between two coarse event points.
            // Keep the endpoint speed invariant and let the 10 ms vector-jerk and
            // physical-acceleration checks decide whether that dip is admissible.
            let transition_distance = |peak: f64| {
                jerk_transition_distance(
                    speeds[index],
                    peak,
                    tangential_limit,
                    tangential_jerk_limit_m_s3,
                ) + jerk_transition_distance(
                    peak,
                    speeds[index + 1],
                    tangential_limit,
                    tangential_jerk_limit_m_s3,
                )
            };
            if transition_distance(minimum_peak) > interval_distance * (1.0 + 1e-8) {
                return Err(SpaceError::BadAcceleration);
            }
            let mut peak_low = minimum_peak;
            // An unbounded curvature cap is not a usable binary-search bound.
            // Derive a finite propulsion bound from the interval distance instead.
            let mut peak_high = if interval_cap.is_finite() {
                interval_cap.max(minimum_peak)
            } else {
                minimum_peak + (2.0 * tangential_limit * interval_distance).sqrt()
            };
            for _ in 0..56 {
                let middle = (peak_low + peak_high) * 0.5;
                if transition_distance(middle) <= interval_distance {
                    peak_low = middle;
                } else {
                    peak_high = middle;
                }
            }
            let peak_speed_m_s = peak_low;
            let accel_distance = jerk_transition_distance(
                speeds[index],
                peak_speed_m_s,
                tangential_limit,
                tangential_jerk_limit_m_s3,
            );
            let decel_distance = jerk_transition_distance(
                peak_speed_m_s,
                speeds[index + 1],
                tangential_limit,
                tangential_jerk_limit_m_s3,
            );
            let constrained_by_curvature =
                interval_cap.is_finite() && peak_speed_m_s >= interval_cap * (1.0 - 1e-6);
            let interval_cap_constraint = speed_caps[first + 1..last]
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(b.1))
                .map(|(offset, _)| speed_constraints[first + 1 + offset]);
            let endpoint_constraint = if speeds[index] >= speeds[index + 1] {
                critical_constraints[index]
            } else {
                critical_constraints[index + 1]
            };
            let constraint = if constrained_by_curvature {
                interval_cap_constraint.unwrap_or("curvature")
            } else if endpoint_constraint != "propulsion" {
                endpoint_constraint
            } else {
                "propulsion"
            };
            let terminal = distances[last] >= terminal_start_m;
            let constraint = if terminal {
                "terminal_conditions"
            } else {
                constraint
            };
            append_jerk_transition(
                &mut phases,
                &mut time_s,
                &mut distance_m,
                &mut speed_m_s,
                &mut acceleration_m_s2,
                peak_speed_m_s,
                tangential_limit,
                tangential_jerk_limit_m_s3,
                constraint,
                terminal,
            );
            let cruise_distance = (interval_distance - accel_distance - decel_distance).max(0.0);
            append_jerk_phase(
                &mut phases,
                &mut time_s,
                &mut distance_m,
                &mut speed_m_s,
                &mut acceleration_m_s2,
                0.0,
                cruise_distance / peak_speed_m_s.max(1e-9),
                constraint,
                terminal,
            );
            append_jerk_transition(
                &mut phases,
                &mut time_s,
                &mut distance_m,
                &mut speed_m_s,
                &mut acceleration_m_s2,
                speeds[index + 1],
                tangential_limit,
                tangential_jerk_limit_m_s3,
                constraint,
                terminal,
            );
            distance_m = distances[last];
            speed_m_s = speeds[index + 1];
        }
        if (distance_m - path.total_distance_m).abs() > 0.01 {
            return Err(SpaceError::BadTime);
        }
        Ok(Self {
            path,
            distances_m: Vec::new(),
            squared_speeds: Vec::new(),
            squared_speed_slopes: Vec::new(),
            speed_constraints: Vec::new(),
            interval_times_s: Vec::new(),
            duration_s: time_s,
            terminal_speed_m_s,
            terminal_duration_s: time_s,
            acceleration_limit_m_s2,
            jerk_limit_m_s3: Some(jerk_limit_m_s3),
            effective_tangential_jerk_limit_m_s3: Some(
                jerk_limit_m_s3
                    * tangential_jerk_scales
                        .iter()
                        .copied()
                        .fold(1.0_f64, f64::min),
            ),
            effective_tangential_jerk_limits_by_leg_m_s3: tangential_jerk_scales
                .iter()
                .map(|scale| jerk_limit_m_s3 * scale)
                .collect(),
            jerk_phases: Some(phases),
        })
    }

    fn q_at(&self, interval: usize, distance_m: f64) -> (f64, f64) {
        let s0 = self.distances_m[interval];
        let s1 = self.distances_m[interval + 1];
        let span = s1 - s0;
        let u = ((distance_m - s0) / span).clamp(0.0, 1.0);
        let q0 = self.squared_speeds[interval];
        let q1 = self.squared_speeds[interval + 1];
        let m0 = self.squared_speed_slopes[interval];
        let m1 = self.squared_speed_slopes[interval + 1];
        let h00 = 2.0 * u.powi(3) - 3.0 * u.powi(2) + 1.0;
        let h10 = u.powi(3) - 2.0 * u.powi(2) + u;
        let h01 = -2.0 * u.powi(3) + 3.0 * u.powi(2);
        let h11 = u.powi(3) - u.powi(2);
        let q = h00 * q0 + h10 * span * m0 + h01 * q1 + h11 * span * m1;
        let dq_du = (6.0 * u * u - 6.0 * u) * q0
            + (3.0 * u * u - 4.0 * u + 1.0) * span * m0
            + (-6.0 * u * u + 6.0 * u) * q1
            + (3.0 * u * u - 2.0 * u) * span * m1;
        (q.max(0.0), dq_du / span)
    }

    fn distance_at_time(&self, elapsed_s: f64) -> f64 {
        if let Some(phases) = &self.jerk_phases {
            let phase_index = phases
                .partition_point(|phase| phase.start_time_s + phase.duration_s < elapsed_s)
                .min(phases.len().saturating_sub(1));
            let phase = phases[phase_index];
            let t = (elapsed_s - phase.start_time_s).clamp(0.0, phase.duration_s);
            return phase.start_distance_m
                + phase.start_speed_m_s * t
                + 0.5 * phase.start_acceleration_m_s2 * t.powi(2)
                + phase.jerk_m_s3 * t.powi(3) / 6.0;
        }
        let main_duration_s = *self.interval_times_s.last().unwrap_or(&0.0);
        if elapsed_s >= main_duration_s {
            let terminal_elapsed =
                (elapsed_s - main_duration_s).clamp(0.0, self.terminal_duration_s);
            let remaining_fraction = (1.0 - terminal_elapsed / self.terminal_duration_s).max(0.0);
            return self.path.total_distance_m
                - (self.path.total_distance_m - self.distances_m[self.distances_m.len() - 1])
                    * remaining_fraction.powi(3);
        }
        let interval = self
            .interval_times_s
            .partition_point(|time| *time < elapsed_s);
        let interval = interval.min(self.interval_times_s.len() - 1);
        let start_time = if interval == 0 {
            0.0
        } else {
            self.interval_times_s[interval - 1]
        };
        let wanted = elapsed_s - start_time;
        let mut low = self.distances_m[interval];
        let mut high = self.distances_m[interval + 1];
        for _ in 0..32 {
            let middle = (low + high) * 0.5;
            let partial = integrate_inverse_speed(
                self.distances_m[interval],
                self.distances_m[interval + 1],
                middle,
                self.squared_speeds[interval],
                self.squared_speeds[interval + 1],
                self.squared_speed_slopes[interval],
                self.squared_speed_slopes[interval + 1],
            );
            if partial < wanted {
                low = middle;
            } else {
                high = middle;
            }
        }
        (low + high) * 0.5
    }

    fn state_at_time(&self, elapsed_s: f64) -> (f64, f64, f64, bool, bool, &'static str) {
        if let Some(phases) = &self.jerk_phases {
            let phase_index = phases
                .partition_point(|phase| phase.start_time_s + phase.duration_s < elapsed_s)
                .min(phases.len().saturating_sub(1));
            let phase = phases[phase_index];
            let t = (elapsed_s - phase.start_time_s).clamp(0.0, phase.duration_s);
            let speed = phase.start_speed_m_s
                + phase.start_acceleration_m_s2 * t
                + 0.5 * phase.jerk_m_s3 * t.powi(2);
            let acceleration = phase.start_acceleration_m_s2 + phase.jerk_m_s3 * t;
            return (
                self.distance_at_time(elapsed_s),
                speed.max(0.0),
                acceleration,
                phase.constraint == "curvature",
                phase.terminal,
                phase.constraint,
            );
        }
        let main_duration_s = *self.interval_times_s.last().unwrap_or(&0.0);
        if elapsed_s >= main_duration_s {
            let t = (elapsed_s - main_duration_s).clamp(0.0, self.terminal_duration_s);
            let z = (1.0 - t / self.terminal_duration_s).max(0.0);
            let speed = self.terminal_speed_m_s * z * z;
            let tangential = -2.0 * self.terminal_speed_m_s / self.terminal_duration_s * z;
            return (
                self.path.total_distance_m
                    - (self.path.total_distance_m - self.distances_m[self.distances_m.len() - 1])
                        * z.powi(3),
                speed,
                tangential,
                false,
                true,
                "terminal_conditions",
            );
        }
        let distance = self.distance_at_time(elapsed_s);
        let index = self.distances_m.partition_point(|value| *value < distance);
        let interval = index.saturating_sub(1).min(self.distances_m.len() - 2);
        let (q, dq_ds) = self.q_at(interval, distance);
        let curve = self.path.at_distance(distance);
        let normal_acceleration = q * length(curve.curvature);
        let curvature_limited = normal_acceleration >= 0.45 * self.acceleration_limit_m_s2;
        (
            distance,
            q.sqrt(),
            dq_ds * 0.5,
            curvature_limited,
            false,
            self.speed_constraints[interval],
        )
    }
}

fn monotone_slopes(distances: &[f64], values: &[f64], terminal_length_m: f64) -> Vec<f64> {
    let mut slopes = alloc::vec![0.0; values.len()];
    for index in 1..values.len() - 1 {
        let h0 = distances[index] - distances[index - 1];
        let h1 = distances[index + 1] - distances[index];
        let d0 = (values[index] - values[index - 1]) / h0;
        let d1 = (values[index + 1] - values[index]) / h1;
        if d0 * d1 > 0.0 {
            let w1 = 2.0 * h1 + h0;
            let w2 = h1 + 2.0 * h0;
            slopes[index] = (w1 + w2) / (w1 / d0 + w2 / d1);
        }
    }
    let last = values.len() - 1;
    slopes[last] = -4.0 * values[last] / (3.0 * terminal_length_m);
    slopes
}

/// Lowers only unconstrained speed nodes until their spatial acceleration
/// envelope leaves margin for the requested longitudinal jerk.
fn integrate_inverse_speed(
    start: f64,
    curve_end: f64,
    end: f64,
    q0: f64,
    q1: f64,
    m0: f64,
    m1: f64,
) -> f64 {
    if end <= start {
        return 0.0;
    }
    let span = curve_end - start;
    let q_at = |s: f64| {
        let u = ((s - start) / span).clamp(0.0, 1.0);
        let h00 = 2.0 * u.powi(3) - 3.0 * u.powi(2) + 1.0;
        let h10 = u.powi(3) - 2.0 * u.powi(2) + u;
        let h01 = -2.0 * u.powi(3) + 3.0 * u.powi(2);
        let h11 = u.powi(3) - u.powi(2);
        (h00 * q0 + h10 * span * m0 + h01 * q1 + h11 * span * m1).max(1e-18)
    };
    let subdivisions = 8;
    let h = (end - start) / subdivisions as f64;
    let mut sum = 1.0 / q_at(start).sqrt() + 1.0 / q_at(end).sqrt();
    for index in 1..subdivisions {
        sum += if index % 2 == 0 { 2.0 } else { 4.0 } / q_at(start + h * index as f64).sqrt();
    }
    sum * h / 3.0
}

struct SpeedPlan {
    path: CurvePath,
    distances_m: Vec<f64>,
    squared_speeds: Vec<f64>,
    squared_speed_slopes: Vec<f64>,
    speed_constraints: Vec<&'static str>,
    interval_times_s: Vec<f64>,
    duration_s: f64,
    terminal_speed_m_s: f64,
    terminal_duration_s: f64,
    acceleration_limit_m_s2: f64,
    jerk_limit_m_s3: Option<f64>,
    effective_tangential_jerk_limit_m_s3: Option<f64>,
    effective_tangential_jerk_limits_by_leg_m_s3: Vec<f64>,
    jerk_phases: Option<Vec<JerkPhase>>,
}

#[derive(Clone, Copy)]
struct JerkPhase {
    start_time_s: f64,
    start_distance_m: f64,
    start_speed_m_s: f64,
    start_acceleration_m_s2: f64,
    jerk_m_s3: f64,
    duration_s: f64,
    constraint: &'static str,
    terminal: bool,
}

fn jerk_transition_time(
    delta_speed_m_s: f64,
    acceleration_limit_m_s2: f64,
    jerk_limit_m_s3: f64,
) -> f64 {
    if delta_speed_m_s <= 1e-12 {
        return 0.0;
    }
    let jerk_time = (delta_speed_m_s / jerk_limit_m_s3).sqrt();
    let ramp_time = (acceleration_limit_m_s2 / jerk_limit_m_s3).min(jerk_time);
    let hold_time = (delta_speed_m_s / acceleration_limit_m_s2 - ramp_time).max(0.0);
    2.0 * ramp_time + hold_time
}

fn jerk_transition_distance(
    start_speed_m_s: f64,
    end_speed_m_s: f64,
    acceleration_limit_m_s2: f64,
    jerk_limit_m_s3: f64,
) -> f64 {
    (start_speed_m_s + end_speed_m_s)
        * 0.5
        * jerk_transition_time(
            (end_speed_m_s - start_speed_m_s).abs(),
            acceleration_limit_m_s2,
            jerk_limit_m_s3,
        )
}

fn maximum_jerk_reachable_speed(
    start_speed_m_s: f64,
    distance_m: f64,
    acceleration_limit_m_s2: f64,
    jerk_limit_m_s3: f64,
) -> f64 {
    let mut low = start_speed_m_s;
    let mut high = (start_speed_m_s.powi(2) + 2.0 * acceleration_limit_m_s2 * distance_m).sqrt();
    for _ in 0..56 {
        let middle = (low + high) * 0.5;
        if jerk_transition_distance(
            start_speed_m_s,
            middle,
            acceleration_limit_m_s2,
            jerk_limit_m_s3,
        ) <= distance_m
        {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

fn append_jerk_phase(
    phases: &mut Vec<JerkPhase>,
    time_s: &mut f64,
    distance_m: &mut f64,
    speed_m_s: &mut f64,
    acceleration_m_s2: &mut f64,
    jerk_m_s3: f64,
    duration_s: f64,
    constraint: &'static str,
    terminal: bool,
) {
    if duration_s <= 1e-10 {
        return;
    }
    phases.push(JerkPhase {
        start_time_s: *time_s,
        start_distance_m: *distance_m,
        start_speed_m_s: *speed_m_s,
        start_acceleration_m_s2: *acceleration_m_s2,
        jerk_m_s3,
        duration_s,
        constraint,
        terminal,
    });
    *distance_m += *speed_m_s * duration_s
        + 0.5 * *acceleration_m_s2 * duration_s.powi(2)
        + jerk_m_s3 * duration_s.powi(3) / 6.0;
    *speed_m_s += *acceleration_m_s2 * duration_s + 0.5 * jerk_m_s3 * duration_s.powi(2);
    *acceleration_m_s2 += jerk_m_s3 * duration_s;
    *time_s += duration_s;
}

fn append_jerk_transition(
    phases: &mut Vec<JerkPhase>,
    time_s: &mut f64,
    distance_m: &mut f64,
    speed_m_s: &mut f64,
    acceleration_m_s2: &mut f64,
    target_speed_m_s: f64,
    acceleration_limit_m_s2: f64,
    jerk_limit_m_s3: f64,
    constraint: &'static str,
    terminal: bool,
) {
    let delta = target_speed_m_s - *speed_m_s;
    if delta.abs() <= 1e-10 {
        *speed_m_s = target_speed_m_s;
        *acceleration_m_s2 = 0.0;
        return;
    }
    let direction = delta.signum();
    let jerk_time = (delta.abs() / jerk_limit_m_s3).sqrt();
    let ramp_time = (acceleration_limit_m_s2 / jerk_limit_m_s3).min(jerk_time);
    let hold_time = (delta.abs() / acceleration_limit_m_s2 - ramp_time).max(0.0);
    append_jerk_phase(
        phases,
        time_s,
        distance_m,
        speed_m_s,
        acceleration_m_s2,
        direction * jerk_limit_m_s3,
        ramp_time,
        constraint,
        terminal,
    );
    append_jerk_phase(
        phases,
        time_s,
        distance_m,
        speed_m_s,
        acceleration_m_s2,
        0.0,
        hold_time,
        constraint,
        terminal,
    );
    append_jerk_phase(
        phases,
        time_s,
        distance_m,
        speed_m_s,
        acceleration_m_s2,
        -direction * jerk_limit_m_s3,
        ramp_time,
        constraint,
        terminal,
    );
    *speed_m_s = target_speed_m_s;
    *acceleration_m_s2 = 0.0;
}

impl Leg {
    fn new(first: Vec3, last: Vec3, v0: Vec3, v1: Vec3, seconds: f64) -> Self {
        Self::new_with_accel(first, last, v0, v1, [0.0; 3], [0.0; 3], seconds)
    }

    fn new_with_accel(
        first: Vec3,
        last: Vec3,
        v0: Vec3,
        v1: Vec3,
        a0: Vec3,
        a1: Vec3,
        seconds: f64,
    ) -> Self {
        let d = sub(
            sub(sub(last, first), mul(v0, seconds)),
            mul(a0, 0.5 * seconds * seconds),
        );
        let v = mul(sub(sub(v1, v0), mul(a0, seconds)), seconds);
        let a = mul(sub(a1, a0), seconds * seconds);
        Self {
            first,
            velocity: v0,
            c2: mul(a0, 0.5 * seconds * seconds),
            c3: add(sub(mul(d, 10.0), mul(v, 4.0)), mul(a, 0.5)),
            c4: add(sub(mul(d, -15.0), mul(v, -7.0)), mul(a, -1.0)),
            c5: add(sub(mul(d, 6.0), mul(v, 3.0)), mul(a, 0.5)),
            seconds,
        }
    }
    fn at(&self, seconds: f64) -> (Vec3, Vec3, Vec3) {
        let u = (seconds / self.seconds).clamp(0.0, 1.0);
        let p = add(
            add(self.first, mul(self.velocity, self.seconds * u)),
            add(
                add(mul(self.c2, u.powi(2)), mul(self.c3, u.powi(3))),
                add(mul(self.c4, u.powi(4)), mul(self.c5, u.powi(5))),
            ),
        );
        let v = add(
            self.velocity,
            mul(
                add(
                    add(mul(self.c2, 2.0 * u), mul(self.c3, 3.0 * u * u)),
                    add(mul(self.c4, 4.0 * u.powi(3)), mul(self.c5, 5.0 * u.powi(4))),
                ),
                1.0 / self.seconds,
            ),
        );
        let a = mul(
            add(
                add(mul(self.c2, 2.0), mul(self.c3, 6.0 * u)),
                add(mul(self.c4, 12.0 * u * u), mul(self.c5, 20.0 * u.powi(3))),
            ),
            1.0 / (self.seconds * self.seconds),
        );
        (p, v, a)
    }
}

impl Native3dRequest {
    fn build_curvature_limited(self) -> Result<Native3dDiagnostic, SpaceError> {
        if self.radius_m <= 0
            || self.acceleration_mm_s2 <= 0
            || self.sample_step_ms <= 0
            || self.lift_height_m <= 0
            || self.lift_duration_ms <= 0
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
        let lift_height = self.lift_height_m as f64;
        let lift_seconds = self.lift_duration_ms as f64 / 1000.0;
        if departure_lift_profile(lift_height, lift_seconds).is_none() {
            return Err(SpaceError::BadAcceleration);
        }
        let mut knots = alloc::vec![mul(first, radius + lift_height)];
        for fraction in [0.02, 0.12, 0.28, 0.50, 0.72, 0.88] {
            let theta = angle * fraction;
            let horizontal = add(mul(first, theta.cos()), mul(along, theta.sin()));
            let lateral = if self.waypoint_offset_deg == 0.0 {
                0.0
            } else {
                let offset = self.waypoint_offset_deg.to_radians().tan();
                let shape = if fraction == 0.50 {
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
        knots.push(mul(last, radius + lift_height));
        knots.push(mul(last, radius));
        let longitude = self.longitudes_ndeg[0] as f64 * RAD_PER_NDEG;
        let east = [-longitude.sin(), longitude.cos(), 0.0];
        let north = unit(cross(first, east));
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
        let acceleration_limit = self.acceleration_mm_s2 as f64 / 1000.0;
        let departure_position = mul(first, radius + lift_height);
        let transition_peak_acceleration =
            acceleration_limit.min(DEPARTURE_ACCELERATION_LIMIT_M_S2);
        let transition_direction = self
            .departure_transition_direction_xyz_body_fixed
            .map(unit)
            .unwrap_or_else(|| unit(sub(knots[1], departure_position)));
        let (transition_end_position, transition_end_velocity, _) = departure_transition_at(
            departure_position,
            transition_direction,
            transition_peak_acceleration,
            DEPARTURE_TRANSITION_S,
        );
        knots[0] = transition_end_position;
        let path = CurvePath::new(&knots, transition_direction, false, None)?;
        let plan = D4Plan::Speed(SpeedPlan::build(
            path,
            length(transition_end_velocity),
            acceleration_limit,
            None,
            &[],
            &[],
        )?);
        let diagnostic = self.sample(
            &[],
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
            Some(&plan),
            None,
            100,
        )?;
        if diagnostic.minimum_altitude_m < -1e-9
            || diagnostic
                .endpoint_error_m
                .iter()
                .any(|error| *error > 0.01)
        {
            return Err(SpaceError::BadAcceleration);
        }
        Ok(diagnostic)
    }

    /// One optimization, then one exhaustive check every 10 ms. A plan measured
    /// outside the limits is refused: it is never slowed down afterwards.
    fn build_globally_timed(self, jerk_limit: f64) -> Result<Native3dDiagnostic, SpaceError> {
        const VALIDATION_STEP_MS: i64 = 10;
        if !jerk_limit.is_finite() || jerk_limit <= 0.0 {
            return Err(SpaceError::BadAcceleration);
        }
        let route = self.build_jerk_limited_with_scales(&[], &[], VALIDATION_STEP_MS, &mut None)?;
        let acceleration_limit = self.acceleration_mm_s2 as f64 / 1000.0;
        if route.maximum_d4_acceleration_m_s2 > acceleration_limit * (1.0 + 1e-6)
            || route.maximum_d4_jerk_m_s3 > jerk_limit * (1.0 + 1e-6)
        {
            return Err(SpaceError::NotConverged);
        }
        Ok(route)
    }

    fn build_jerk_limited(self) -> Result<Native3dDiagnostic, SpaceError> {
        // Adapt only where the measured physics requires it: local speed caps
        // for vector-acceleration violations, and local jerk limits for jerk
        // violations. Every unaffected leg retains the requested envelope.
        let mut scales = alloc::vec![1.0; 7];
        let acceleration_limit = self.acceleration_mm_s2 as f64 / 1000.0;
        let jerk_limit = self.jerk_limit_m_s3.ok_or(SpaceError::BadAcceleration)?;
        let mut local_speed_caps: Vec<(f64, f64)> = Vec::new();
        for _ in 0..48 {
            let mut cached_plan = None;
            let mut route = self.build_jerk_limited_with_scales(
                &scales,
                &local_speed_caps,
                10_000,
                &mut cached_plan,
            )?;
            let mut acceleration_exceeded =
                route.maximum_d4_acceleration_m_s2 > acceleration_limit * (1.0 + 1e-6);
            let mut jerk_exceeded = route.maximum_d4_jerk_m_s3 > jerk_limit * (1.0 + 1e-6);
            if !acceleration_exceeded && !jerk_exceeded {
                for step_ms in [1_000, 100, 10] {
                    let verified = self.build_jerk_limited_with_scales(
                        &scales,
                        &local_speed_caps,
                        step_ms,
                        &mut cached_plan,
                    )?;
                    acceleration_exceeded =
                        verified.maximum_d4_acceleration_m_s2 > acceleration_limit * (1.0 + 1e-6);
                    jerk_exceeded = verified.maximum_d4_jerk_m_s3 > jerk_limit * (1.0 + 1e-6);
                    route = verified;
                    if acceleration_exceeded || jerk_exceeded {
                        break;
                    }
                }
                if !acceleration_exceeded && !jerk_exceeded {
                    return Ok(route);
                }
            }

            // Satisfy the local jerk envelope first. A velocity cap is added
            // only if the compliant jerk profile still exceeds physical thrust.
            if jerk_exceeded {
                let leg = route
                    .maximum_d4_jerk_segment_index
                    .unwrap_or(3)
                    .saturating_sub(3)
                    .min(scales.len() - 1);
                let ratio = (jerk_limit / route.maximum_d4_jerk_m_s3 * 0.95).clamp(0.1, 0.9);
                let next = (scales[leg] * ratio).max(0.01);
                if scales[leg] <= 0.1 || (next - scales[leg]).abs() <= 1e-6 {
                    let distance = route
                        .maximum_d4_jerk_distance_m
                        .ok_or(SpaceError::BadAcceleration)?;
                    let speed = route
                        .maximum_d4_jerk_speed_m_s
                        .ok_or(SpaceError::BadAcceleration)?;
                    if speed <= 1e-6 {
                        return Err(SpaceError::BadAcceleration);
                    }
                    let next_cap =
                        (speed * (jerk_limit / route.maximum_d4_jerk_m_s3).cbrt() * 0.95).max(0.01);
                    let existing = local_speed_caps
                        .iter_mut()
                        .find(|(at, _)| (*at - distance).abs() <= 1.0);
                    if let Some((_, cap)) = existing {
                        if next_cap >= *cap * (1.0 - 1e-5) {
                            return Err(SpaceError::BadAcceleration);
                        }
                        *cap = next_cap;
                    } else {
                        local_speed_caps.push((distance, next_cap));
                    }
                } else {
                    scales[leg] = next;
                }
                continue;
            }

            let mut refined = false;
            if acceleration_exceeded {
                let maximum_distance = route
                    .maximum_d4_acceleration_distance_m
                    .ok_or(SpaceError::BadAcceleration)?;
                let (distance, cap) = route
                    .acceleration_speed_caps
                    .iter()
                    .min_by(|(left, _), (right, _)| {
                        (left - maximum_distance)
                            .abs()
                            .total_cmp(&(right - maximum_distance).abs())
                    })
                    .copied()
                    .ok_or(SpaceError::BadAcceleration)?;
                if let Some((_, existing)) = local_speed_caps
                    .iter_mut()
                    .find(|(at, _)| (*at - distance).abs() <= 500.0)
                {
                    let tightened = cap.min(*existing * 0.9);
                    if tightened < *existing * (1.0 - 1e-6) {
                        *existing = tightened;
                        refined = true;
                    }
                } else {
                    local_speed_caps.push((distance, cap));
                    refined = true;
                }
                if !refined {
                    return Err(SpaceError::BadAcceleration);
                }
            }
            if !refined {
                return Err(SpaceError::BadAcceleration);
            }
        }
        Err(SpaceError::BadAcceleration)
    }

    fn build_jerk_limited_with_scales(
        self,
        tangential_jerk_scales: &[f64],
        local_speed_caps: &[(f64, f64)],
        validation_step_ms: i64,
        cached_plan: &mut Option<D4Plan>,
    ) -> Result<Native3dDiagnostic, SpaceError> {
        if self.radius_m <= 0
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
        let lift_height = self.lift_height_m as f64;
        let lift_seconds = self.lift_duration_ms as f64 / 1000.0;
        if departure_lift_profile(lift_height, lift_seconds).is_none() {
            return Err(SpaceError::BadAcceleration);
        }
        let mut knots = alloc::vec![mul(first, radius + lift_height)];
        for fraction in [0.12_f64, 0.28, 0.50, 0.72, 0.88] {
            let theta = angle * fraction;
            let horizontal = add(mul(first, theta.cos()), mul(along, theta.sin()));
            let shape = if fraction == 0.50 {
                1.0
            } else if fraction == 0.28 || fraction == 0.72 {
                0.55
            } else {
                0.0
            };
            let lateral = self.waypoint_offset_deg.to_radians().tan() * shape;
            knots.push(mul(
                unit(add(horizontal, mul(plane_normal, lateral))),
                contour,
            ));
        }
        let acceleration_limit = self.acceleration_mm_s2 as f64 / 1000.0;
        let terminal = match (self.terminal, self.d4_timing, self.jerk_limit_m_s3) {
            (None, _, _) => None,
            (Some(approach), D4Timing::Global, Some(jerk_m_s3)) => Some(TerminalPlan::new(
                approach,
                TerminalLimits {
                    acceleration_m_s2: acceleration_limit,
                    jerk_m_s3,
                    angular_velocity_deg_s: self.angular_velocity_limit_deg_s,
                    angular_acceleration_deg_s2: self.angular_acceleration_limit_deg_s2,
                },
                knots[knots.len() - 1],
                last,
                radius,
            )?),
            // Only the global timing can hand over in motion at the D6 gate.
            _ => return Err(SpaceError::BadAcceleration),
        };
        if let Some(terminal) = &terminal {
            knots.push(terminal.gate);
        } else {
            knots.push(mul(last, radius + lift_height));
            knots.push(mul(last, radius));
        }
        let longitude = self.longitudes_ndeg[0] as f64 * RAD_PER_NDEG;
        let east = [-longitude.sin(), longitude.cos(), 0.0];
        let north = unit(cross(first, east));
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
        let departure_position = mul(first, radius + lift_height);
        let transition_peak_acceleration =
            acceleration_limit.min(DEPARTURE_ACCELERATION_LIMIT_M_S2);
        // D1-D3 retain the established departure direction: it is determined
        // from the same 2% near-departure guide point used by the non-jerk D4
        // route, while the D4 curve may retain its own optimized waypoint mesh.
        let departure_theta = angle * 0.02;
        let near_departure = mul(
            add(
                mul(first, departure_theta.cos()),
                mul(along, departure_theta.sin()),
            ),
            contour,
        );
        let computed_transition_direction = unit(sub(near_departure, departure_position));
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
        let (transition_end_position, transition_end_velocity, _transition_end_acceleration) =
            departure_transition_at(
                departure_position,
                transition_direction,
                transition_peak_acceleration,
                DEPARTURE_TRANSITION_S,
            );
        knots[0] = transition_end_position;
        let plan = if let Some(plan) = cached_plan.take() {
            plan
        } else {
            let path = CurvePath::new(
                &knots,
                transition_direction,
                self.jerk_limit_m_s3.is_some(),
                terminal.as_ref().map(|terminal| terminal.direction),
            )?;
            match (self.d4_timing, self.jerk_limit_m_s3) {
                (D4Timing::Global, Some(jerk_m_s3)) => D4Plan::Global(GlobalPlan::build(
                    path,
                    length(transition_end_velocity),
                    terminal.as_ref().map(|terminal| Arrival {
                        speed_m_s: terminal.gate_speed_m_s(),
                        acceleration_m_s2: terminal.gate_acceleration_m_s2(),
                    }),
                    TimingLimits {
                        acceleration_m_s2: acceleration_limit,
                        jerk_m_s3,
                        spin_rad_s: self.rotation_ndeg_per_day as f64 * RAD_PER_NDEG / 86_400.0,
                    },
                )?),
                _ => D4Plan::Speed(SpeedPlan::build(
                    path,
                    length(transition_end_velocity),
                    acceleration_limit,
                    self.jerk_limit_m_s3,
                    tangential_jerk_scales,
                    local_speed_caps,
                )?),
            }
        };
        let diagnostic_result = self.sample(
            &[],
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
            Some(&plan),
            terminal.as_ref(),
            validation_step_ms,
        );
        *cached_plan = Some(plan);
        let diagnostic = diagnostic_result?;
        if diagnostic.minimum_altitude_m < -1e-9
            || diagnostic
                .endpoint_error_m
                .iter()
                .any(|error| *error > 0.01)
        {
            return Err(SpaceError::BadAcceleration);
        }
        Ok(diagnostic)
    }

    pub(crate) fn build(self) -> Result<Native3dDiagnostic, SpaceError> {
        if self.corrected_d4 {
            return if let Some(jerk_limit) = self.jerk_limit_m_s3 {
                match self.d4_timing {
                    D4Timing::LocalCaps => self.build_jerk_limited(),
                    D4Timing::Global => self.build_globally_timed(jerk_limit),
                }
            } else {
                self.build_curvature_limited()
            };
        }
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
        // The near-departure contour knot gives the D3 transition enough path
        // length to reach low-clearance contours without a radial spline lobe.
        for fraction in [0.02, 0.12, 0.28, 0.50, 0.72, 0.88] {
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
                None,
                None,
                100,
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
        corrected: Option<&D4Plan>,
        terminal: Option<&TerminalPlan>,
        d4_validation_step_ms: i64,
    ) -> Result<Native3dDiagnostic, SpaceError> {
        let lift_seconds = self.lift_duration_ms as f64 / 1000.0;
        let lift_height = self.lift_height_m as f64;
        let transition_end_s = route_start_s + DEPARTURE_TRANSITION_S;
        let mut boundaries = Vec::with_capacity(legs.len() + 1);
        boundaries.push(transition_end_s);
        for leg in legs {
            boundaries.push(boundaries.last().unwrap() + leg.seconds);
        }
        let gate_s = transition_end_s
            + corrected.map_or_else(
                || legs.iter().map(|leg| leg.seconds).sum(),
                D4Plan::duration_s,
            );
        let duration_s = gate_s + terminal.map_or(0.0, TerminalPlan::duration_s);
        // A timed D4 plan is rounded up, so that the last sample is its stop and
        // not a moment before it.
        let duration_ms = if corrected.is_some() {
            (duration_s * 1000.0).ceil() as i64
        } else {
            (duration_s * 1000.0).round() as i64
        };
        let alignment_end_ms = (route_start_s * 1000.0).round() as i64;
        // Diagnostic workload guard shared by tests and release builds. This
        // refusal is not a physical limit on the duration of a flight.
        if !duration_s.is_finite() || duration_ms <= 0 || duration_ms > 86_400_000 {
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
        let mut maximum_d4_acceleration = 0.0_f64;
        let mut maximum_d4_tangential_acceleration = 0.0_f64;
        let mut maximum_d4_normal_acceleration = 0.0_f64;
        let mut maximum_d4_acceleration_elapsed_ms = None;
        let mut maximum_d4_acceleration_segment_index = None;
        let mut maximum_d4_acceleration_distance_m = None;
        let mut maximum_d4_acceleration_tangential_at_max = None;
        let mut maximum_d4_acceleration_normal_at_max = None;
        let mut maximum_d4_acceleration_speed_at_max = None;
        let mut maximum_initial_departure_acceleration = 0.0_f64;
        let mut maximum_lateral = 0.0_f64;
        let mut maximum_cross_track = 0.0_f64;
        let mut maximum_ground_speed = 0.0_f64;
        let mut maximum_angular_speed = 0.0_f64;
        let mut maximum_angular_acceleration = 0.0_f64;
        let mut maximum_jerk = 0.0_f64;
        let mut maximum_d4_jerk = 0.0_f64;
        let mut maximum_jerk_elapsed_ms = 0_i64;
        let mut maximum_d4_jerk_elapsed_ms = None;
        let mut maximum_d4_jerk_segment_index = None;
        let mut maximum_d4_jerk_distance_m = None;
        let mut maximum_d4_jerk_speed_m_s = None;
        let acceleration_limit_m_s2 = self.acceleration_mm_s2 as f64 / 1000.0;
        let mut acceleration_speed_caps: Vec<(i64, f64)> = Vec::new();
        let mut previous_acceleration: Option<Vec3> = None;
        let mut previous_acceleration_ms: Option<i64> = None;
        let mut previous_phase: Option<&str> = None;
        let mut in_intermediate_reduction = false;
        let mut intermediate_speed_reductions = 0_usize;
        let mut braking_start_ms = None;
        let mut d4_min_altitude = f64::INFINITY;
        let mut d4_max_altitude = f64::NEG_INFINITY;
        let mut travelled = 0.0;
        let mut previous_position: Option<Vec3> = None;
        // Keep D1-D3 on the historical 100 ms integration cadence. The finer
        // cadence is needed only for validating the jerk-limited D4 segment.
        let transition_end_ms = (transition_end_s * 1000.0).round() as i64;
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
        // Time and body-fixed attitude from which the vessel levels for docking.
        let mut levelling_from = None;
        let mut watch = terminal.zip(corrected).map(|(terminal, plan)| {
            let path = plan.path();
            terminal.watch(path.total_distance_m - path.distance_at(path.descent_leg, 0.0))
        });
        loop {
            let time = at_ms as f64 / 1000.0;
            let arriving = terminal
                .filter(|_| time >= gate_s)
                .map(|terminal| (terminal, terminal.state_at(time - gate_s)));
            let (body_p, body_v, body_a, segment, phase, d4_metrics) =
                if let (Some((_, state)), Some(plan)) = (&arriving, corrected) {
                    (
                        state.position,
                        state.velocity,
                        state.acceleration,
                        plan.path().legs.len() + 3,
                        state.phase,
                        None,
                    )
                } else if time < lift_seconds {
                    let (altitude, speed, acceleration) =
                        departure_lift_at(lift_height, lift_seconds, time)
                            .ok_or(SpaceError::BadAcceleration)?;
                    (
                        mul(first, self.radius_m as f64 + altitude),
                        mul(first, speed),
                        mul(first, acceleration),
                        0,
                        "D1_vertical_clearance",
                        None,
                    )
                } else if time < route_start_s {
                    (
                        mul(first, self.radius_m as f64 + lift_height),
                        [0.0; 3],
                        [0.0; 3],
                        1,
                        "D2_heading_alignment",
                        None,
                    )
                } else if time < transition_end_s {
                    let (p, v, a) = departure_transition_at(
                        departure_position,
                        transition_direction,
                        transition_peak_acceleration,
                        time - route_start_s,
                    );
                    (p, v, a, 2, "D3_departure_acceleration", None)
                } else if let Some(plan) = corrected {
                    let state =
                        plan.state_at_time((time - transition_end_s).clamp(0.0, plan.duration_s()));
                    let d4_phase = if state.tangential > 1e-5 {
                        "acceleration"
                    } else if state.tangential < -1e-5 {
                        "braking"
                    } else {
                        "transit"
                    };
                    (
                        state.position,
                        state.velocity,
                        state.acceleration,
                        state.leg + 3,
                        if terminal.is_some() && state.leg == plan.path().descent_leg {
                            "D5_descent_approach"
                        } else {
                            "D4_xyz_route"
                        },
                        Some((
                            state.distance_m,
                            state.tangential,
                            state.normal,
                            state.constraint,
                            d4_phase,
                        )),
                    )
                } else {
                    let segment = boundaries
                        .partition_point(|end| *end <= time)
                        .saturating_sub(1)
                        .min(legs.len() - 1);
                    let (p, v, a) = legs[segment].at(time - boundaries[segment]);
                    (p, v, a, segment + 3, "D4_xyz_route", None)
                };
            // D5 is the end of the timed D4 path: same law, same limits.
            let on_timed_path = matches!(phase, "D4_xyz_route" | "D5_descent_approach");
            let spin = spin_at(at_ms);
            let position = rotate(body_p, spin);
            let rotated_v = rotate(body_v, spin);
            let rotation_v = mul(cross([0.0, 0.0, 1.0], position), omega);
            let velocity = add(rotated_v, rotation_v);
            let acceleration =
                inertial_acceleration(position, rotated_v, rotate(body_a, spin), omega);
            let d4_tangential = d4_metrics
                .map(|(_, tangential, _, _, _)| tangential)
                .unwrap_or_else(|| {
                    if length(body_v) > 1e-9 {
                        dot(body_a, unit(body_v))
                    } else {
                        0.0
                    }
                });
            let d4_normal = d4_metrics
                .map(|(_, _, normal, _, _)| normal)
                .unwrap_or_else(|| {
                    (length(body_a).powi(2) - d4_tangential.powi(2))
                        .max(0.0)
                        .sqrt()
                });
            if on_timed_path {
                let acceleration_norm = length(acceleration);
                if acceleration_norm > acceleration_limit_m_s2 * (1.0 + 1e-6)
                    && let Some((distance, tangential, normal, _, _)) = d4_metrics
                    && normal > 1e-9
                    && tangential.abs() < acceleration_limit_m_s2
                {
                    let normal_budget =
                        (acceleration_limit_m_s2.powi(2) - tangential.powi(2)).sqrt();
                    let cap = (length(body_v) * (normal_budget / normal).sqrt() * 0.98).max(0.01);
                    let bucket = (distance / 1_000.0).floor() as i64;
                    if let Some((last_bucket, last_cap)) = acceleration_speed_caps.last_mut()
                        && *last_bucket == bucket
                    {
                        *last_cap = last_cap.min(cap);
                    } else {
                        acceleration_speed_caps.push((bucket, cap));
                    }
                }
                if acceleration_norm > maximum_d4_acceleration {
                    maximum_d4_acceleration = acceleration_norm;
                    maximum_d4_acceleration_elapsed_ms = Some(at_ms);
                    maximum_d4_acceleration_segment_index = Some(segment);
                    maximum_d4_acceleration_distance_m =
                        d4_metrics.map(|(distance, _, _, _, _)| distance);
                    maximum_d4_acceleration_tangential_at_max = Some(d4_tangential);
                    maximum_d4_acceleration_normal_at_max = Some(d4_normal);
                    maximum_d4_acceleration_speed_at_max = Some(length(body_v));
                }
                maximum_d4_tangential_acceleration =
                    maximum_d4_tangential_acceleration.max(d4_tangential.abs());
                maximum_d4_normal_acceleration = maximum_d4_normal_acceleration.max(d4_normal);
            }
            let distance_remaining = corrected
                .zip(d4_metrics)
                .map(|(plan, (distance, _, _, _, _))| {
                    plan.path().total_distance_m - distance
                        + terminal.map_or(0.0, TerminalPlan::length_m)
                })
                .or(arriving
                    .as_ref()
                    .map(|(_, state)| state.distance_remaining_m));
            let d4_phase = d4_metrics.map(|(_, _, _, _, phase)| phase);
            let speed_constraint = d4_metrics
                .map(|(_, _, _, constraint, _)| constraint)
                .or(arriving.as_ref().map(|(_, state)| state.constraint))
                .unwrap_or("historical_spline_spacing");
            // The first D4 sample is compared with D3 at the hand-over itself, not
            // with the last D3 sample, whose own acceleration ramp is not D4's.
            let joins_d3 = phase == "D4_xyz_route"
                && previous_phase == Some("D3_departure_acceleration")
                && corrected.is_some()
                && self.jerk_limit_m_s3.is_some();
            let jerk_reference = if joins_d3 {
                let (p, v, a) = departure_transition_at(
                    departure_position,
                    transition_direction,
                    transition_peak_acceleration,
                    DEPARTURE_TRANSITION_S,
                );
                let spin = spin_at(transition_end_ms);
                Some((
                    inertial_acceleration(rotate(p, spin), rotate(v, spin), rotate(a, spin), omega),
                    transition_end_s,
                ))
            } else {
                previous_acceleration
                    .zip(previous_acceleration_ms)
                    .map(|(previous, previous_ms)| (previous, previous_ms as f64 / 1000.0))
            };
            previous_phase = Some(phase);
            let current_jerk = jerk_reference
                .filter(|_| at_ms > 0)
                .map(|(previous, previous_s)| {
                    length(sub(acceleration, previous)) / (time - previous_s).max(1e-6)
                })
                .unwrap_or(0.0);
            if current_jerk > maximum_jerk {
                maximum_jerk = current_jerk;
                maximum_jerk_elapsed_ms = at_ms;
            }
            if on_timed_path && current_jerk > maximum_d4_jerk {
                maximum_d4_jerk = current_jerk;
                maximum_d4_jerk_elapsed_ms = Some(at_ms);
                maximum_d4_jerk_segment_index = Some(segment);
                maximum_d4_jerk_distance_m = d4_metrics.map(|(distance, _, _, _, _)| distance);
                maximum_d4_jerk_speed_m_s = Some(length(body_v));
            }
            previous_acceleration = Some(acceleration);
            previous_acceleration_ms = Some(at_ms);
            let altitude = length(body_p) - self.radius_m as f64;
            if on_timed_path {
                d4_min_altitude = d4_min_altitude.min(altitude);
                d4_max_altitude = d4_max_altitude.max(altitude);
                // The terminal constraint is propagated backwards through the speed
                // envelope. Its first negative tangential acceleration is the actual
                // planned brake onset; waiting for terminal_conditions would report
                // only the final easing segment and hide the approach deceleration.
                if d4_phase == Some("braking")
                    && matches!(speed_constraint, "terminal_braking" | "terminal_conditions")
                    && braking_start_ms.is_none()
                {
                    braking_start_ms = Some(at_ms);
                }
                let reducing = d4_phase == Some("braking")
                    && speed_constraint != "terminal_braking"
                    && braking_start_ms.is_none();
                if reducing && !in_intermediate_reduction {
                    intermediate_speed_reductions += 1;
                }
                in_intermediate_reduction = reducing;
            }
            let up = unit(body_p);
            minimum = minimum.min(altitude);
            maximum_altitude = maximum_altitude.max(altitude);
            let vertical_speed = dot(body_v, up);
            maximum_vertical_speed = maximum_vertical_speed.max(vertical_speed.abs());
            // `segment` includes the D1–D3 offset (+3); exclude the first D4 climb
            // from the pad and the final D4 descent to the dock when measuring contour.
            let in_contour = if let Some(plan) = corrected {
                segment > 3 && segment < plan.path().descent_leg + 3
            } else {
                segment > 3 && segment < legs.len() + 1
            };
            if phase == "D4_xyz_route" && in_contour {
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
            let attitude_update =
                at_ms == 0 || at_ms - previous_attitude_ms >= 100 || at_ms == duration_ms;
            let dt = (at_ms - previous_attitude_ms) as f64 / 1000.0;
            if attitude_update && time <= route_start_s {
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
            } else if let Some((terminal, _)) = arriving.as_ref().filter(|_| attitude_update) {
                let half_spin = 0.5 * spin;
                let to_inertial = [0.0, 0.0, half_spin.sin(), half_spin.cos()];
                let body_rate = [0.0, 0.0, omega.to_degrees()];
                let old_rate = angular_rate;
                if let Some((start_s, from)) = levelling_from {
                    let (body_attitude, turn_rate) = terminal.attitude_at(from, time - start_s);
                    attitude = q_near(q_mul(to_inertial, body_attitude), attitude);
                    angular_rate = add(body_rate, rotate(turn_rate, spin));
                } else {
                    // D5 hands over a small residual rate: absorb it first.
                    let residual = sub(angular_rate, body_rate);
                    let absorbed = self.angular_acceleration_limit_deg_s2 * dt;
                    let left = (length(residual) - absorbed).max(0.0);
                    if left > 0.0 {
                        angular_rate = add(body_rate, mul(unit(residual), left));
                    } else {
                        angular_rate = body_rate;
                    }
                    attitude = q_turned(attitude, angular_rate, dt);
                    if left == 0.0 {
                        levelling_from = Some((time, q_mul(q_conjugate(to_inertial), attitude)));
                    }
                }
                angular_acceleration = mul(sub(angular_rate, old_rate), 1.0 / dt.max(1e-3));
            } else if attitude_update && length(rotated_v) > 0.01 {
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
            if attitude_update {
                previous_attitude_ms = at_ms;
            }
            if let (Some(watch), Some(distance)) = (&mut watch, distance_remaining) {
                let half_spin = 0.5 * spin;
                let to_body = [0.0, 0.0, -half_spin.sin(), half_spin.cos()];
                watch.observe(at_ms, distance, body_p, body_v, q_mul(to_body, attitude));
            }
            // The short terminal phases stay measurable at any export step.
            let enters_terminal_phase = (arriving.is_some() || phase == "D5_descent_approach")
                && samples.last().is_some_and(|sample| sample.phase != phase);
            if at_ms == next_export_ms
                || enters_terminal_phase
                || at_ms == duration_ms
                || at_ms == alignment_end_ms
                || at_ms == transition_end_ms
            {
                let local_angles = local_attitude_angles(attitude, position, [0.0, 0.0, 1.0]);
                samples.push(Native3dSample {
                    elapsed_ms: at_ms,
                    position_xyz_m: position,
                    position_body_fixed_xyz_m: body_p,
                    velocity_xyz_m_s: velocity,
                    ground_velocity_xyz_m_s: rotated_v,
                    acceleration_xyz_m_s2: acceleration,
                    tangential_acceleration_m_s2: d4_tangential,
                    normal_acceleration_m_s2: d4_normal,
                    jerk_m_s3: current_jerk,
                    distance_remaining_m: distance_remaining,
                    thrust_direction_xyz: if length(acceleration) > 1e-9 {
                        unit(acceleration)
                    } else {
                        [0.0; 3]
                    },
                    attitude_quaternion_xyzw: attitude,
                    local_pitch_deg: local_angles[0],
                    local_roll_deg: local_angles[1],
                    local_heading_deg: local_angles[2],
                    signed_longitudinal_speed_m_s: dot(
                        q_rotate(attitude, [0.0, 0.0, -1.0]),
                        rotated_v,
                    ),
                    angular_velocity_xyz_deg_s: angular_rate,
                    angular_acceleration_xyz_deg_s2: angular_acceleration,
                    phase,
                    d4_phase,
                    speed_constraint,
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
            let validation_step = if corrected.is_some() && self.jerk_limit_m_s3.is_some() {
                if at_ms >= transition_end_ms {
                    d4_validation_step_ms.max(1)
                } else {
                    100
                }
            } else {
                100
            };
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
        // A plan measured outside the docking tolerances is refused, never adjusted.
        if watch.is_some_and(|watch| !watch.docked()) {
            return Err(SpaceError::NotConverged);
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
            maximum_d4_acceleration_m_s2: maximum_d4_acceleration,
            maximum_d4_tangential_acceleration_m_s2: maximum_d4_tangential_acceleration,
            maximum_d4_normal_acceleration_m_s2: maximum_d4_normal_acceleration,
            maximum_d4_acceleration_elapsed_ms,
            maximum_d4_acceleration_segment_index,
            maximum_d4_acceleration_distance_m,
            maximum_d4_acceleration_tangential_at_max_m_s2:
                maximum_d4_acceleration_tangential_at_max,
            maximum_d4_acceleration_normal_at_max_m_s2: maximum_d4_acceleration_normal_at_max,
            maximum_d4_acceleration_speed_at_max_m_s: maximum_d4_acceleration_speed_at_max,
            maximum_jerk_m_s3: maximum_jerk,
            maximum_d4_jerk_m_s3: maximum_d4_jerk,
            maximum_jerk_elapsed_ms,
            maximum_d4_jerk_elapsed_ms,
            maximum_d4_jerk_segment_index,
            maximum_d4_jerk_distance_m,
            maximum_d4_jerk_speed_m_s,
            intermediate_speed_reductions,
            braking_start_ms,
            braking_duration_ms: braking_start_ms.map_or(0, |ms| duration_ms - ms),
            d4_altitude_range_m: if d4_min_altitude.is_finite() {
                d4_max_altitude - d4_min_altitude
            } else {
                0.0
            },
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
            d4_profile: corrected.map_or("historical_waypoint_spline", D4Plan::profile),
            departure_lift_height_m: self.lift_height_m,
            departure_lift_duration_ms: self.lift_duration_ms,
            departure_transition_duration_ms: (DEPARTURE_TRANSITION_S * 1000.0) as i64,
            departure_transition_peak_acceleration_m_s2: transition_peak_acceleration,
            duration_scale: 1.0,
            jerk_limit_m_s3: corrected.and_then(D4Plan::jerk_limit_m_s3),
            effective_tangential_jerk_limit_m_s3: corrected
                .and_then(D4Plan::speed_plan)
                .and_then(|plan| plan.effective_tangential_jerk_limit_m_s3),
            effective_tangential_jerk_limits_by_leg_m_s3: corrected
                .and_then(D4Plan::speed_plan)
                .map(|plan| plan.effective_tangential_jerk_limits_by_leg_m_s3.clone())
                .unwrap_or_default(),
            acceleration_speed_caps: acceleration_speed_caps
                .into_iter()
                .map(|(bucket, speed)| ((bucket as f64 + 0.5) * 1_000.0, speed))
                .collect(),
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
    fn terminal_phase_sequence_is_monotonic_and_uses_supplied_calibration() {
        let calibration = TerminalApproachCalibration {
            d5_entry_distance_m: 1_000.0,
            d5_target_vertical_speed_m_s: 2.0,
            d6_braking_distance_m: 100.0,
            d6_target_surface_speed_m_s: 5.0,
            d7_standoff_altitude_m: 20.0,
            d7_max_surface_speed_m_s: 5.0,
            d7_max_vertical_speed_m_s: 1.0,
            d7_stabilization_duration_ms: 3_000,
            d8_max_descent_speed_m_s: 1.0,
            d8_docking_position_tolerance_m: 2.0,
            d8_docking_speed_tolerance_m_s: 0.2,
            d8_target_attitude_quaternion_xyzw: [0.0, 0.0, 0.0, 1.0],
            d8_max_attitude_error_deg: 5.0,
        };
        assert!(calibration.validate());
        let mut tracker = TerminalPhaseTracker::new();
        let observe = |tracker: &mut TerminalPhaseTracker,
                       elapsed_ms,
                       distance_remaining_m,
                       altitude_m,
                       surface_speed_m_s,
                       docking_position_error_m,
                       docking_speed_m_s| {
            tracker.observe(
                calibration,
                TerminalApproachObservation {
                    elapsed_ms,
                    distance_remaining_m,
                    altitude_m,
                    surface_speed_m_s,
                    vertical_speed_m_s: 0.0,
                    docking_position_error_m,
                    docking_speed_m_s,
                    guidance_attitude_quaternion_xyzw: [0.0, 0.0, 0.0, 1.0],
                },
            )
        };
        assert_eq!(
            observe(&mut tracker, 1_000, 1_001.0, 200.0, 50.0, 100.0, 10.0),
            TerminalPhase::D4Transit
        );
        assert_eq!(
            observe(&mut tracker, 2_000, 1_000.0, 200.0, 50.0, 100.0, 10.0),
            TerminalPhase::D5DescentAndApproach
        );
        assert_eq!(
            observe(&mut tracker, 3_000, 100.0, 20.0, 4.0, 100.0, 10.0),
            TerminalPhase::D6TerminalBraking
        );
        assert_eq!(
            observe(&mut tracker, 4_000, 100.0, 20.0, 4.0, 100.0, 10.0),
            TerminalPhase::D7StandOffStabilization
        );
        assert_eq!(
            observe(&mut tracker, 7_000, 100.0, 20.0, 4.0, 100.0, 10.0),
            TerminalPhase::D8FinalDescentAndDocking
        );
        assert_eq!(
            observe(&mut tracker, 8_000, 0.0, 0.0, 0.0, 1.0, 0.1),
            TerminalPhase::Docked
        );
    }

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
            corrected_d4: false,
            d4_timing: D4Timing::LocalCaps,
            terminal: None,
            jerk_limit_m_s3: None,
        }
    }

    #[test]
    fn corrected_d4_uses_contour_geometry_and_a_bounded_distance_speed_plan() {
        let mut input = request(
            [12_000_000_000, 18_000_000_000],
            [-30_000_000_000, -20_000_000_000],
            469_700,
            0.0,
        );
        input.acceleration_mm_s2 = 49_050;
        input.sample_step_ms = 100;
        input.corrected_d4 = true;
        let route = input.build().unwrap();
        assert_eq!(route.d4_profile, "curvature_limited_speed_plan");
        assert!(route.maximum_acceleration_m_s2 <= 49.05 + 1e-5);
        assert!(route.minimum_altitude_m >= -1e-9);
        assert!(
            (route.minimum_contour_altitude_m - 70_455.0).abs() < 1.0,
            "sampled contour minimum {} m",
            route.minimum_contour_altitude_m
        );
        assert!(route.endpoint_error_m.iter().all(|error| *error < 0.01));
        assert!(route.maximum_jerk_m_s3.is_finite());
        let braking_start_ms = route.braking_start_ms.expect("terminal braking is planned");
        let braking_start = route
            .samples
            .iter()
            .find(|sample| sample.elapsed_ms == braking_start_ms)
            .expect("braking timestamp must identify a sampled physical state");
        assert_eq!(braking_start.d4_phase, Some("braking"));
        assert!(braking_start.tangential_acceleration_m_s2 < 0.0);
        assert!(matches!(
            braking_start.speed_constraint,
            "terminal_braking" | "terminal_conditions"
        ));
        assert!(route.braking_duration_ms > 0);
        assert!(length(route.samples.last().unwrap().ground_velocity_xyz_m_s) < 1e-8);
        assert!(
            route
                .samples
                .last()
                .unwrap()
                .acceleration_xyz_m_s2
                .iter()
                .all(|value| value.is_finite())
        );
    }

    #[test]
    fn jerk_limited_d4_respects_the_configured_vector_jerk_envelope() {
        for jerk_limit in [10.0, 5.0, 2.5] {
            let mut input = request(
                [12_000_000_000, 18_000_000_000],
                [-30_000_000_000, -20_000_000_000],
                469_700,
                0.0,
            );
            input.acceleration_mm_s2 = 49_050;
            input.sample_step_ms = 10;
            input.corrected_d4 = true;
            input.jerk_limit_m_s3 = Some(jerk_limit);
            let route = input.build().unwrap_or_else(|error| {
                panic!(
                    "jerk limit {jerk_limit} m/s³ did not produce an admissible route: {error:?}"
                )
            });
            assert!(route.maximum_d4_jerk_m_s3 <= jerk_limit * (1.0 + 1e-6));
            assert!(route.maximum_acceleration_m_s2 <= 49.05 + 1e-5);
            assert!(route.maximum_d4_acceleration_m_s2 <= 49.05 + 1e-5);
            assert!(
                route
                    .maximum_d4_tangential_acceleration_m_s2
                    .hypot(route.maximum_d4_normal_acceleration_m_s2)
                    <= 49.05 + 1e-5
            );
            assert!(route.minimum_altitude_m >= -1e-9);
            assert!(route.endpoint_error_m.iter().all(|error| *error < 0.01));
            assert_eq!(route.jerk_limit_m_s3, Some(jerk_limit));
            for pair in route.samples.windows(2) {
                if pair[0].phase == "D4_xyz_route"
                    && pair[1].phase == "D4_xyz_route"
                    && pair[0].segment_index != pair[1].segment_index
                {
                    let dt = (pair[1].elapsed_ms - pair[0].elapsed_ms) as f64 / 1000.0;
                    let join_jerk = length([
                        pair[1].acceleration_xyz_m_s2[0] - pair[0].acceleration_xyz_m_s2[0],
                        pair[1].acceleration_xyz_m_s2[1] - pair[0].acceleration_xyz_m_s2[1],
                        pair[1].acceleration_xyz_m_s2[2] - pair[0].acceleration_xyz_m_s2[2],
                    ]) / dt;
                    assert!(
                        join_jerk <= jerk_limit * (1.0 + 1e-6),
                        "jerk {jerk_limit} m/s³ exceeded at segment join {} -> {}: {join_jerk}",
                        pair[0].segment_index,
                        pair[1].segment_index
                    );
                }
            }
        }
    }

    #[test]
    fn ceres_ahuna_c15_jerk10_uses_available_acceleration_when_geometry_allows() {
        let latitudes = [10_000_000_000, -10_500_000_000];
        let longitudes = [0, -44_000_000_000];
        let mut reference = request(latitudes, longitudes, 469_700, 0.0);
        reference.acceleration_mm_s2 = 49_050;
        let reference = reference.build().unwrap();

        let mut input = request(latitudes, longitudes, 469_700, 0.0);
        input.acceleration_mm_s2 = 49_050;
        input.corrected_d4 = true;
        input.departure_transition_direction_xyz_body_fixed =
            Some(reference.departure_transition_direction_xyz_body_fixed);
        input.jerk_limit_m_s3 = Some(10.0);
        let route = input.build().unwrap();
        assert!(
            route.duration_ms < 900_000,
            "duration {} ms",
            route.duration_ms
        );
        assert!(route.maximum_d4_tangential_acceleration_m_s2 >= 24.525 * 0.8);
        assert!(
            route.maximum_d4_tangential_acceleration_m_s2 > 24.525,
            "D4 must use more than the former arbitrary half-thrust budget when geometry permits"
        );
        assert!(route.maximum_d4_tangential_acceleration_m_s2 <= 49.05 * (1.0 + 1e-6));
        assert!(route.maximum_d4_normal_acceleration_m_s2 <= 49.05 * (1.0 + 1e-6));
        assert!(
            route
                .maximum_d4_tangential_acceleration_m_s2
                .hypot(route.maximum_d4_normal_acceleration_m_s2)
                <= 49.05 * (1.0 + 1e-6)
        );
        assert!(route.maximum_ground_speed_m_s > 1_000.0);
        assert!(route.maximum_d4_jerk_m_s3 <= 10.0 * (1.0 + 1e-6));
        assert!(
            route
                .effective_tangential_jerk_limits_by_leg_m_s3
                .iter()
                .any(|jerk| *jerk < 10.0 - 1e-6),
            "at least the jerk-active leg must have a progressive transition limit"
        );
        let minimum_jerk = route
            .effective_tangential_jerk_limits_by_leg_m_s3
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let maximum_jerk = route
            .effective_tangential_jerk_limits_by_leg_m_s3
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            maximum_jerk > minimum_jerk + 1e-6,
            "jerk adaptation must remain segment-local, got {:?}",
            route.effective_tangential_jerk_limits_by_leg_m_s3
        );
        assert!(route.minimum_altitude_m >= -1e-9);
        assert!(route.endpoint_error_m.iter().all(|error| *error <= 0.01));
    }

    fn globally_timed(
        latitudes_ndeg: [i64; 2],
        longitudes_ndeg: [i64; 2],
        body: (i64, i64, i64),
        jerk_limit: f64,
    ) -> Native3dRequest {
        let mut input = request(latitudes_ndeg, longitudes_ndeg, body.0, 0.0);
        input.gravitational_parameter_thousands_m3_s2 = Some(body.1);
        input.rotation_ndeg_per_day = body.2;
        input.acceleration_mm_s2 = 49_050;
        input.corrected_d4 = true;
        input.d4_timing = D4Timing::Global;
        input.sample_step_ms = 100;
        input.jerk_limit_m_s3 = Some(jerk_limit);
        input
    }

    const CERES: (i64, i64, i64) = (469_700, 62_628_400, 952_153_199_687);
    const EARTH: (i64, i64, i64) = (6_371_000, 398_600_441_800, 360_985_647_366);

    /// Largest velocity and acceleration jumps left unexplained by the vector
    /// jerk limit between two consecutive samples of D4.
    fn assert_smooth_d4(route: &Native3dDiagnostic, jerk_limit: f64) {
        let d4 = route
            .samples
            .iter()
            .filter(|sample| sample.phase == "D4_xyz_route")
            .collect::<Vec<_>>();
        assert!(d4.len() > 100);
        assert!(d4.iter().all(|sample| sample.jerk_m_s3.is_finite()));
        // The last sample is the stop itself, not the millisecond before it.
        let arrival = length(route.samples.last().unwrap().ground_velocity_xyz_m_s);
        assert!(arrival <= 1e-9, "arrival speed {arrival} m/s");
        for pair in d4.windows(2) {
            let seconds = (pair[1].elapsed_ms - pair[0].elapsed_ms) as f64 / 1000.0;
            let jump = length(sub(
                pair[1].acceleration_xyz_m_s2,
                pair[0].acceleration_xyz_m_s2,
            ));
            assert!(
                jump <= jerk_limit * seconds * (1.0 + 1e-6) + 1e-6,
                "acceleration jump {jump} m/s² in {seconds} s at {} ms",
                pair[0].elapsed_ms
            );
            // 5 % covers the Coriolis term of the body-relative velocity.
            let velocity_jump = length(sub(
                pair[1].ground_velocity_xyz_m_s,
                pair[0].ground_velocity_xyz_m_s,
            ));
            assert!(
                velocity_jump <= 49.05 * seconds * 1.05 + 1e-6,
                "velocity jump {velocity_jump} m/s in {seconds} s at {} ms",
                pair[0].elapsed_ms
            );
        }
    }

    #[test]
    fn global_timing_accepts_baikonour_kourou_c15_at_every_jerk_limit() {
        let mut previous = f64::INFINITY;
        for jerk_limit in [2.5, 5.0, 10.0] {
            let input = globally_timed(
                [45_965_000_000, 5_239_000_000],
                [63_305_000_000, -52_768_000_000],
                EARTH,
                jerk_limit,
            );
            let route = input
                .build()
                .unwrap_or_else(|error| panic!("jerk {jerk_limit}: {}", error.code()));
            assert!(route.maximum_d4_acceleration_m_s2 <= 49.05 * (1.0 + 1e-6));
            assert!(route.maximum_d4_jerk_m_s3 <= jerk_limit * (1.0 + 1e-6));
            assert!(route.minimum_altitude_m >= -1e-9);
            assert!(route.endpoint_error_m.iter().all(|error| *error < 0.01));
            assert_smooth_d4(&route, jerk_limit);
            let duration = route.duration_ms as f64;
            assert!(
                duration <= previous,
                "a looser jerk limit must not lengthen the flight: {duration} > {previous}"
            );
            previous = duration;
        }
    }

    #[test]
    fn global_timing_beats_the_local_caps_on_ceres_ahuna_c15_and_keeps_d1_d3() {
        let global = globally_timed(
            [10_000_000_000, -10_500_000_000],
            [0, -44_000_000_000],
            CERES,
            10.0,
        );
        let mut local = global;
        local.d4_timing = D4Timing::LocalCaps;
        let global = global.build().unwrap();
        let local = local.build().unwrap();
        assert_smooth_d4(&global, 10.0);
        assert!(global.maximum_d4_jerk_m_s3 <= 10.0 * (1.0 + 1e-6));
        assert!(
            global.duration_ms < local.duration_ms,
            "global {} ms, local caps {} ms",
            global.duration_ms,
            local.duration_ms
        );
        let before_d4 = |route: &Native3dDiagnostic| {
            route
                .samples
                .iter()
                .filter(|sample| sample.phase != "D4_xyz_route")
                .map(|sample| (sample.elapsed_ms, sample.position_xyz_m))
                .collect::<Vec<_>>()
        };
        assert_eq!(before_d4(&global), before_d4(&local));
    }

    /// D3 ramps at more than 2.5 m/s³ by itself: D4 must be measured from the
    /// hand-over, and still join it without an acceleration step.
    #[test]
    fn global_timing_is_not_charged_with_the_d3_ramp() {
        let route = globally_timed(
            [10_000_000_000, -10_500_000_000],
            [0, -44_000_000_000],
            CERES,
            2.5,
        )
        .build()
        .unwrap_or_else(|error| panic!("{}", error.code()));
        assert!(route.maximum_jerk_m_s3 > 2.5, "D3 ramp");
        assert!(route.maximum_d4_jerk_m_s3 <= 2.5 * (1.0 + 1e-6));
    }

    #[test]
    fn global_timing_samples_the_stop_itself_whatever_the_duration() {
        // Ahuna to Occator at 5 % clearance: rounding a duration down to the
        // millisecond used to sample the vessel 0.5 ms before it stops.
        for jerk_limit in [6.0, 7.0, 8.0, 9.0, 10.0] {
            let mut input = globally_timed(
                [-10_500_000_000, 19_800_000_000],
                [316_000_000_000, 239_300_000_000],
                CERES,
                jerk_limit,
            );
            input.clearance_percent = 5;
            assert_smooth_d4(&input.build().unwrap(), jerk_limit);
        }
    }

    /// Values chosen by JF on 2027-01-02.
    const APPROACH: TerminalApproach = TerminalApproach {
        braking_distance_m: 3_000.0,
        braking_duration_ms: 30_000,
        standoff_altitude_m: 3.0,
        stabilization_duration_ms: 2_000,
        docking_position_tolerance_m: 0.5,
        docking_speed_tolerance_m_s: 0.1,
        docking_attitude_tolerance_deg: 1.0,
    };

    fn phase<'a>(route: &'a Native3dDiagnostic, prefix: &str) -> Vec<&'a Native3dSample> {
        route
            .samples
            .iter()
            .filter(|sample| sample.phase.starts_with(prefix))
            .collect()
    }

    #[test]
    fn terminal_approach_brakes_hovers_and_docks_as_agreed() {
        for (body, latitudes, longitudes) in [
            (
                CERES,
                [10_000_000_000, -10_500_000_000],
                [0, -44_000_000_000],
            ),
            (
                EARTH,
                [45_965_000_000, 5_239_000_000],
                [63_305_000_000, -52_768_000_000],
            ),
        ] {
            let mut input = globally_timed(latitudes, longitudes, body, 2.5);
            let without = input.build().unwrap();
            input.terminal = Some(APPROACH);
            let route = input
                .build()
                .unwrap_or_else(|error| panic!("{}", error.code()));

            let mut order = route.samples.iter().map(|s| s.phase).collect::<Vec<_>>();
            order.dedup();
            assert_eq!(
                order,
                [
                    "D1_vertical_clearance",
                    "D2_heading_alignment",
                    "D3_departure_acceleration",
                    "D4_xyz_route",
                    "D5_descent_approach",
                    "D6_terminal_braking",
                    "D7_standoff_stabilization",
                    "D8_final_descent",
                ]
            );
            let before_d4 = |route: &Native3dDiagnostic| {
                ["D1", "D2", "D3"].map(|name| {
                    phase(route, name)
                        .iter()
                        .map(|s| (s.elapsed_ms, s.position_xyz_m, s.attitude_quaternion_xyzw))
                        .collect::<Vec<_>>()
                })
            };
            assert_eq!(before_d4(&route), before_d4(&without));

            // The last three kilometres take thirty seconds, in a straight line.
            let braking = phase(&route, "D6");
            let hover = phase(&route, "D7");
            let taken = hover[0].elapsed_ms - braking[0].elapsed_ms;
            assert!((taken - 30_000).abs() <= 100, "{taken} ms");
            assert!((braking[0].distance_remaining_m.unwrap() - 3_003.0).abs() < 25.0);
            assert!(braking.windows(2).all(|pair| {
                length(pair[1].ground_velocity_xyz_m_s) < length(pair[0].ground_velocity_xyz_m_s)
            }));
            // Two seconds without moving, three metres above the dock.
            assert!((hover.len() as i64 * 100 - 2_000).abs() <= 100);
            for sample in &hover {
                assert!((sample.altitude_m - 3.0).abs() < 1e-3);
                assert!(length(sample.ground_velocity_xyz_m_s) < 1e-9);
            }
            // Then straight down, no faster than at departure.
            for sample in phase(&route, "D8") {
                assert!(sample.vertical_speed_m_s <= 1e-9 && sample.vertical_speed_m_s >= -5.0);
                let sideways = length(cross(
                    unit(sample.position_body_fixed_xyz_m),
                    sample.ground_velocity_xyz_m_s,
                ));
                assert!(sideways < 2.0);
            }
            let touch = route.samples.last().unwrap();
            assert!(touch.altitude_m.abs() < 1e-3);
            assert!(length(touch.ground_velocity_xyz_m_s) < 1e-3);
            assert!(touch.local_pitch_deg.abs() < 1.0 && touch.local_roll_deg.abs() < 1.0);
            assert!(route.endpoint_error_m.iter().all(|error| *error < 0.01));

            // No step in motion from D4 to the stop, nor beyond the rotation limits.
            let moving = route
                .samples
                .iter()
                .filter(|s| {
                    ["D4", "D5", "D6"]
                        .iter()
                        .any(|name| s.phase.starts_with(name))
                })
                .collect::<Vec<_>>();
            for pair in moving.windows(2) {
                let seconds = (pair[1].elapsed_ms - pair[0].elapsed_ms) as f64 / 1000.0;
                let jump = length(sub(
                    pair[1].acceleration_xyz_m_s2,
                    pair[0].acceleration_xyz_m_s2,
                ));
                assert!(
                    jump <= 2.5 * seconds * 1.01 + 1e-6,
                    "{jump} m/s² in {seconds} s at {} ms, {}",
                    pair[0].elapsed_ms,
                    pair[0].phase
                );
            }
            assert!(route.maximum_d4_acceleration_m_s2 <= 49.05 * (1.0 + 1e-6));
            assert!(route.maximum_d4_jerk_m_s3 <= 2.5 * (1.0 + 1e-6));
            for sample in route.samples.iter().filter(|s| s.phase > "D6") {
                assert!(length(sample.angular_velocity_xyz_deg_s) <= 30.1);
                assert!(
                    length(sample.angular_acceleration_xyz_deg_s2) <= 15.1,
                    "{:?} at {} ms",
                    sample.angular_acceleration_xyz_deg_s2,
                    sample.elapsed_ms
                );
            }
            input.sample_step_ms = 5_000;
            let coarse = input.build().unwrap();
            let entry = |route: &Native3dDiagnostic, name| phase(route, name)[0].elapsed_ms;
            for name in ["D5", "D6", "D7", "D8"] {
                assert!((entry(&coarse, name) - entry(&route, name)).abs() <= 100);
            }
            input.sample_step_ms = 100;
            let repeated = input.build().unwrap();
            assert_eq!(repeated.samples, route.samples);
        }
    }

    #[test]
    fn terminal_approach_stays_above_ground_on_a_long_low_route() {
        // At 1 % of the radius, the chord to the Kourou dock crosses the ground.
        let mut input = globally_timed(
            [45_965_000_000, 5_239_000_000],
            [63_305_000_000, -52_768_000_000],
            EARTH,
            2.5,
        );
        input.clearance_percent = 1;
        input.terminal = Some(APPROACH);
        let route = input
            .build()
            .unwrap_or_else(|error| panic!("{}", error.code()));
        assert!(phase(&route, "D6")[0].altitude_m > 100.0);
        assert!(
            phase(&route, "D5")
                .iter()
                .chain(&phase(&route, "D6"))
                .all(|sample| sample.altitude_m > 2.0)
        );
    }

    #[test]
    fn terminal_approach_needs_the_global_timing_and_realizable_values() {
        let mut input = globally_timed(
            [10_000_000_000, -10_500_000_000],
            [0, -44_000_000_000],
            CERES,
            2.5,
        );
        for approach in [
            TerminalApproach {
                braking_duration_ms: 0,
                ..APPROACH
            },
            TerminalApproach {
                braking_duration_ms: 5_000,
                ..APPROACH
            },
            TerminalApproach {
                standoff_altitude_m: 0.0,
                ..APPROACH
            },
        ] {
            input.terminal = Some(approach);
            assert!(matches!(input.build(), Err(SpaceError::BadAcceleration)));
        }
        input.terminal = Some(APPROACH);
        input.d4_timing = D4Timing::LocalCaps;
        assert!(matches!(input.build(), Err(SpaceError::BadAcceleration)));
    }

    #[test]
    fn global_timing_is_reproducible() {
        let input = globally_timed(
            [10_000_000_000, -10_500_000_000],
            [0, -44_000_000_000],
            CERES,
            5.0,
        );
        let first = input.build().unwrap();
        let second = input.build().unwrap();
        assert_eq!(first.duration_ms, second.duration_ms);
        assert_eq!(first.samples.len(), second.samples.len());
        for (a, b) in first.samples.iter().zip(&second.samples) {
            assert_eq!(a.position_xyz_m, b.position_xyz_m);
            assert_eq!(a.acceleration_xyz_m_s2, b.acceleration_xyz_m_s2);
        }
    }

    #[test]
    fn jerk_transition_reaches_the_requested_acceleration_ramp_time() {
        let acceleration = 24.525;
        for jerk in [2.5, 5.0, 10.0] {
            let ramp_seconds = acceleration / jerk;
            let mut phases = Vec::new();
            let mut time = 0.0;
            let mut distance = 0.0;
            let mut speed = 0.0;
            let mut actual_acceleration = 0.0;
            append_jerk_phase(
                &mut phases,
                &mut time,
                &mut distance,
                &mut speed,
                &mut actual_acceleration,
                jerk,
                ramp_seconds,
                "propulsion",
                false,
            );
            assert!((actual_acceleration - acceleration).abs() < 1e-10);
            assert!((time - ramp_seconds).abs() < 1e-12);
            assert!(phases.iter().all(|phase| phase.jerk_m_s3.abs() <= jerk));
        }
    }

    #[test]
    fn low_clearance_departure_leg_does_not_overshoot_its_contour() {
        for clearance_percent in [1, 2] {
            let mut input = request(
                [12_000_000_000, 18_000_000_000],
                [-30_000_000_000, -20_000_000_000],
                469_700,
                0.0,
            );
            input.acceleration_mm_s2 = 49_050;
            input.corrected_d4 = true;
            input.clearance_percent = clearance_percent;
            let route = input.build().unwrap();
            let first_leg_maximum = route
                .samples
                .iter()
                .filter(|sample| sample.phase == "D4_xyz_route" && sample.segment_index == 3)
                .map(|sample| sample.altitude_m)
                .fold(f64::NEG_INFINITY, f64::max);
            let requested = 469_700.0 * clearance_percent as f64 / 100.0;
            assert!(
                first_leg_maximum <= requested + 0.01,
                "C{clearance_percent:02} first-leg maximum {first_leg_maximum} m exceeds {requested} m"
            );
        }
    }

    #[test]
    fn historical_route_marks_remaining_distance_unavailable_instead_of_zero() {
        let route = request(
            [12_000_000_000, 18_000_000_000],
            [-30_000_000_000, -20_000_000_000],
            469_700,
            0.0,
        )
        .build()
        .unwrap();
        assert!(
            route
                .samples
                .iter()
                .all(|sample| sample.distance_remaining_m.is_none())
        );
    }

    #[test]
    fn jerk_limited_profile_leaves_d1_d3_state_unchanged() {
        let departure_direction = request(
            [10_000_000_000, -10_500_000_000],
            [0, -44_000_000_000],
            469_700,
            0.0,
        )
        .build()
        .unwrap()
        .departure_transition_direction_xyz_body_fixed;
        let make_request = || {
            let mut input = request(
                [10_000_000_000, -10_500_000_000],
                [0, -44_000_000_000],
                469_700,
                0.0,
            );
            input.corrected_d4 = true;
            input.acceleration_mm_s2 = 49_050;
            input.clearance_percent = 15;
            input.departure_transition_direction_xyz_body_fixed = Some(departure_direction);
            input
        };
        let baseline = make_request().build().unwrap();
        let mut jerk_input = make_request();
        jerk_input.jerk_limit_m_s3 = Some(10.0);
        let jerk_limited = jerk_input.build().unwrap();
        for expected in baseline
            .samples
            .iter()
            .filter(|sample| sample.phase != "D4_xyz_route")
        {
            let actual = jerk_limited
                .samples
                .iter()
                .find(|sample| {
                    sample.elapsed_ms == expected.elapsed_ms && sample.phase == expected.phase
                })
                .unwrap_or_else(|| panic!("missing D1-D3 sample at {} ms", expected.elapsed_ms));
            assert!(length(sub(expected.position_xyz_m, actual.position_xyz_m)) < 0.01);
            assert!(
                length(sub(
                    expected.ground_velocity_xyz_m_s,
                    actual.ground_velocity_xyz_m_s
                )) < 1e-5,
                "ground velocity changed in {} at {} ms: {:?} -> {:?}",
                expected.phase,
                expected.elapsed_ms,
                expected.ground_velocity_xyz_m_s,
                actual.ground_velocity_xyz_m_s
            );
            assert!(
                length(sub(
                    expected.acceleration_xyz_m_s2,
                    actual.acceleration_xyz_m_s2
                )) < 1e-5
            );
            let attitude_delta = expected
                .attitude_quaternion_xyzw
                .iter()
                .zip(actual.attitude_quaternion_xyzw)
                .map(|(left, right)| (left - right).abs())
                .fold(0.0_f64, f64::max);
            assert!(
                attitude_delta < 1e-7,
                "attitude differs at {} ms phase {}: {attitude_delta}; expected {:?}, actual {:?}",
                expected.elapsed_ms,
                expected.phase,
                expected.attitude_quaternion_xyzw,
                actual.attitude_quaternion_xyzw
            );
        }
    }

    #[test]
    fn corrected_curve_joints_are_c2_in_position_tangent_and_curvature() {
        let points = [
            [4_000.0, 0.0, 0.0],
            [4_100.0, 600.0, 200.0],
            [3_800.0, 1_200.0, 400.0],
            [3_300.0, 1_700.0, 700.0],
        ];
        let path = CurvePath::new(&points, unit(sub(points[1], points[0])), true, None).unwrap();
        for index in 0..path.legs.len() - 1 {
            let left = path.legs[index].at(1.0);
            let right = path.legs[index + 1].at(0.0);
            assert!(
                length(sub(left.position, right.position)) < 1e-8,
                "position at join {index}: error={:?} left={:?} right={:?} raw_left={:?} raw_right={:?} radius_left={:?} radius_right={:?}",
                sub(left.position, right.position),
                left.position,
                right.position,
                path.legs[index].shape.at(1.0).0,
                path.legs[index + 1].shape.at(0.0).0,
                path.legs[index].radius.at(1.0).0,
                path.legs[index + 1].radius.at(0.0).0
            );
            assert!(
                length(sub(left.tangent, right.tangent)) < 1e-8,
                "tangent at join {index}"
            );
            assert!(
                length(sub(left.curvature, right.curvature)) < 1e-7,
                "curvature at join {index}"
            );
        }
    }

    #[test]
    fn corrected_d4_contour_sweep_keeps_d1_d3_and_has_no_unexplained_speed_reversal() {
        let mut reference = request(
            [12_000_000_000, 18_000_000_000],
            [-30_000_000_000, -20_000_000_000],
            469_700,
            0.0,
        );
        reference.acceleration_mm_s2 = 49_050;
        reference.sample_step_ms = 500;
        reference.corrected_d4 = true;
        let c15 = reference.build().unwrap();
        for clearance in [1, 2, 5, 10] {
            let mut input = request(
                [12_000_000_000, 18_000_000_000],
                [-30_000_000_000, -20_000_000_000],
                469_700,
                0.0,
            );
            input.acceleration_mm_s2 = 49_050;
            input.sample_step_ms = 500;
            input.clearance_percent = clearance;
            input.departure_transition_direction_xyz_body_fixed =
                Some(c15.departure_transition_direction_xyz_body_fixed);
            input.corrected_d4 = true;
            let route = input.build().unwrap();
            let d1_d3 = |diagnostic: &Native3dDiagnostic| {
                diagnostic
                    .samples
                    .iter()
                    .filter(|sample| sample.phase != "D4_xyz_route")
                    .cloned()
                    .collect::<Vec<_>>()
            };
            let actual_d1_d3 = d1_d3(&route);
            let reference_d1_d3 = d1_d3(&c15);
            assert_eq!(
                actual_d1_d3.len(),
                reference_d1_d3.len(),
                "clearance={clearance}"
            );
            for (actual, reference) in actual_d1_d3.iter().zip(&reference_d1_d3) {
                assert_eq!(
                    actual.elapsed_ms, reference.elapsed_ms,
                    "clearance={clearance}"
                );
                assert_eq!(actual.phase, reference.phase, "clearance={clearance}");
                assert_eq!(
                    actual.segment_index, reference.segment_index,
                    "clearance={clearance}"
                );
                for (actual, reference) in [
                    (&actual.position_xyz_m, &reference.position_xyz_m),
                    (
                        &actual.position_body_fixed_xyz_m,
                        &reference.position_body_fixed_xyz_m,
                    ),
                    (&actual.velocity_xyz_m_s, &reference.velocity_xyz_m_s),
                    (
                        &actual.ground_velocity_xyz_m_s,
                        &reference.ground_velocity_xyz_m_s,
                    ),
                    (
                        &actual.acceleration_xyz_m_s2,
                        &reference.acceleration_xyz_m_s2,
                    ),
                    (
                        &actual.thrust_direction_xyz,
                        &reference.thrust_direction_xyz,
                    ),
                    (
                        &actual.angular_velocity_xyz_deg_s,
                        &reference.angular_velocity_xyz_deg_s,
                    ),
                    (
                        &actual.angular_acceleration_xyz_deg_s2,
                        &reference.angular_acceleration_xyz_deg_s2,
                    ),
                ] {
                    assert!(
                        length(sub(*actual, *reference)) < 1e-10,
                        "clearance={clearance}"
                    );
                }
                assert!(
                    actual
                        .attitude_quaternion_xyzw
                        .iter()
                        .zip(reference.attitude_quaternion_xyzw)
                        .all(|(actual, reference)| (actual - reference).abs() < 1e-10),
                    "clearance={clearance}"
                );
            }
            assert!(route.maximum_acceleration_m_s2 <= 49.05 + 1e-5);
            assert!(
                route
                    .samples
                    .iter()
                    .filter(|sample| sample.d4_phase == Some("braking"))
                    .all(|sample| matches!(
                        sample.speed_constraint,
                        "curvature" | "terminal_braking" | "terminal_conditions"
                    ))
            );
            assert!(
                (route.minimum_contour_altitude_m - 469_700.0 * clearance as f64 / 100.0).abs()
                    < 1e-5
            );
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
