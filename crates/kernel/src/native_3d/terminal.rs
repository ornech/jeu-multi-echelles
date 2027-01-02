//! D6 to D8: straight braking to a stand-off above the dock, stabilization,
//! then a vertical descent. D4 and D5 end in motion at the gate where D6 starts.

use super::{
    TerminalApproachCalibration, TerminalApproachObservation, TerminalPhase, TerminalPhaseTracker,
    Vec3, add, cross, departure_lift_at, dot, length, mul, q_conjugate, q_from_axes, q_mul, q_near,
    sub, turn_at, unit,
};
use crate::space::SpaceError;

/// Agreed shape of the arrival, supplied by the caller: the kernel has no default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerminalApproach {
    /// Straight D6 length, from the gate to the stand-off point.
    pub braking_distance_m: f64,
    pub braking_duration_ms: i64,
    pub standoff_altitude_m: f64,
    pub stabilization_duration_ms: i64,
    pub docking_position_tolerance_m: f64,
    pub docking_speed_tolerance_m_s: f64,
    pub docking_attitude_tolerance_deg: f64,
}

/// Rotation rates and limits are in degrees.
#[derive(Clone, Copy)]
pub(super) struct TerminalLimits {
    pub acceleration_m_s2: f64,
    pub jerk_m_s3: f64,
    pub angular_velocity_deg_s: f64,
    pub angular_acceleration_deg_s2: f64,
}

pub(super) struct TerminalState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub phase: &'static str,
    pub constraint: &'static str,
    pub distance_remaining_m: f64,
}

pub(super) struct TerminalPlan {
    approach: TerminalApproach,
    limits: TerminalLimits,
    pub gate: Vec3,
    /// Straight D6 direction, from the gate to the stand-off.
    pub direction: Vec3,
    dock: Vec3,
    up: Vec3,
    deceleration_m_s2: f64,
    /// Final easing of the deceleration to zero, at the jerk limit.
    easing_s: f64,
    braking_s: f64,
    stabilization_s: f64,
    descent_s: f64,
    /// Level attitude, nose along the arrival, in the body frame.
    docking_attitude: [f64; 4],
}

impl TerminalPlan {
    /// `from` is the last contour point. D6 keeps the slope of a steady descent
    /// curve from there, level at the contour: twice the mean slope. The chord
    /// itself would meet the ground on long, low routes.
    pub(super) fn new(
        approach: TerminalApproach,
        limits: TerminalLimits,
        from: Vec3,
        up: Vec3,
        radius_m: f64,
    ) -> Result<Self, SpaceError> {
        let positive = [
            approach.braking_distance_m,
            approach.standoff_altitude_m,
            approach.docking_position_tolerance_m,
            approach.docking_speed_tolerance_m_s,
            approach.docking_attitude_tolerance_deg,
        ];
        if !positive
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
            || approach.braking_duration_ms <= 0
            || approach.stabilization_duration_ms <= 0
        {
            return Err(SpaceError::BadAcceleration);
        }
        let standoff = mul(up, radius_m + approach.standoff_altitude_m);
        if length(sub(standoff, from)) <= approach.braking_distance_m {
            return Err(SpaceError::BadAcceleration);
        }
        let sideways = sub(from, mul(up, dot(from, up)));
        let ground_m = radius_m * length(sideways).atan2(dot(from, up));
        let slope = (2.0 * (length(from) - radius_m)).atan2(ground_m);
        let direction = sub(mul(unit(sideways), -slope.cos()), mul(up, slope.sin()));
        let braking_s = approach.braking_duration_ms as f64 / 1000.0;
        let deceleration_m_s2 =
            braking_deceleration(approach.braking_distance_m, braking_s, limits.jerk_m_s3)
                .filter(|deceleration| *deceleration <= limits.acceleration_m_s2)
                .ok_or(SpaceError::BadAcceleration)?;
        // Shortest descent at 1 m/s², the limit D1 already applies above the pad.
        let descent_s = (2_000.0 * approach.standoff_altitude_m.sqrt()).ceil() / 1000.0;
        departure_lift_at(approach.standoff_altitude_m, descent_s, 0.0)
            .ok_or(SpaceError::BadAcceleration)?;
        Ok(Self {
            approach,
            limits,
            gate: sub(standoff, mul(direction, approach.braking_distance_m)),
            direction,
            dock: mul(up, radius_m),
            up,
            deceleration_m_s2,
            easing_s: deceleration_m_s2 / limits.jerk_m_s3,
            braking_s,
            stabilization_s: approach.stabilization_duration_ms as f64 / 1000.0,
            descent_s,
            docking_attitude: q_from_axes(direction, up),
        })
    }

    pub(super) fn gate_speed_m_s(&self) -> f64 {
        self.deceleration_m_s2 * (self.braking_s - 0.5 * self.easing_s)
    }

    pub(super) fn gate_acceleration_m_s2(&self) -> f64 {
        -self.deceleration_m_s2
    }

    pub(super) fn duration_s(&self) -> f64 {
        self.braking_s + self.stabilization_s + self.descent_s
    }

    pub(super) fn length_m(&self) -> f64 {
        self.approach.braking_distance_m + self.approach.standoff_altitude_m
    }

    /// Body-fixed state, `elapsed_s` after the gate.
    pub(super) fn state_at(&self, elapsed_s: f64) -> TerminalState {
        let standoff_m = self.approach.standoff_altitude_m;
        if elapsed_s < self.braking_s {
            let left = self.braking_s - elapsed_s;
            let (to_go, speed, deceleration) =
                before_stop(self.deceleration_m_s2, self.easing_s, left);
            return TerminalState {
                position: sub(
                    add(self.dock, mul(self.up, standoff_m)),
                    mul(self.direction, to_go),
                ),
                velocity: mul(self.direction, speed),
                acceleration: mul(self.direction, -deceleration),
                phase: "D6_terminal_braking",
                constraint: "terminal_braking",
                distance_remaining_m: to_go + standoff_m,
            };
        }
        let descending_s = elapsed_s - self.braking_s - self.stabilization_s;
        let (phase, (descended, speed, acceleration)) = if descending_s < 0.0 {
            ("D7_standoff_stabilization", (0.0, 0.0, 0.0))
        } else {
            (
                "D8_final_descent",
                departure_lift_at(standoff_m, self.descent_s, descending_s)
                    .unwrap_or((standoff_m, 0.0, 0.0)),
            )
        };
        TerminalState {
            position: add(self.dock, mul(self.up, standoff_m - descended)),
            velocity: mul(self.up, -speed),
            acceleration: mul(self.up, -acceleration),
            phase,
            constraint: "terminal_conditions",
            distance_remaining_m: standoff_m - descended,
        }
    }

    /// Body-fixed attitude and angular rate: one rest-to-rest rotation from the
    /// steady attitude `from` to the docking attitude.
    pub(super) fn attitude_at(&self, from: [f64; 4], elapsed_s: f64) -> ([f64; 4], Vec3) {
        let turn = q_near(
            q_mul(self.docking_attitude, q_conjugate(from)),
            [0.0, 0.0, 0.0, 1.0],
        );
        let sine = length([turn[0], turn[1], turn[2]]);
        if sine <= 1e-12 {
            return (self.docking_attitude, [0.0; 3]);
        }
        let axis = mul([turn[0], turn[1], turn[2]], 1.0 / sine);
        let (angle_deg, rate_deg_s, _) = turn_at(
            (2.0 * sine.atan2(turn[3])).to_degrees(),
            elapsed_s,
            self.limits.angular_velocity_deg_s,
            self.limits.angular_acceleration_deg_s2,
        );
        let half = 0.5 * angle_deg.to_radians();
        let [x, y, z] = mul(axis, half.sin());
        (q_mul([x, y, z, half.cos()], from), mul(axis, rate_deg_s))
    }

    /// Observes the flown states with the phase tracker, `descent_length_m` being
    /// the length of D5.
    pub(super) fn watch(&self, descent_length_m: f64) -> TerminalWatch<'_> {
        let tolerance_m = self.approach.docking_position_tolerance_m;
        let hover_speed_m_s = self.approach.docking_speed_tolerance_m_s;
        TerminalWatch {
            plan: self,
            tracker: TerminalPhaseTracker::new(),
            calibration: TerminalApproachCalibration {
                d5_entry_distance_m: descent_length_m + self.length_m(),
                d5_target_vertical_speed_m_s: self.gate_speed_m_s(),
                d6_braking_distance_m: self.length_m(),
                d6_target_surface_speed_m_s: hover_speed_m_s,
                d7_standoff_altitude_m: self.approach.standoff_altitude_m + tolerance_m,
                d7_max_surface_speed_m_s: hover_speed_m_s,
                d7_max_vertical_speed_m_s: hover_speed_m_s,
                d7_stabilization_duration_ms: self.approach.stabilization_duration_ms,
                d8_max_descent_speed_m_s: 2.0 * self.approach.standoff_altitude_m / self.descent_s,
                d8_docking_position_tolerance_m: tolerance_m,
                d8_docking_speed_tolerance_m_s: hover_speed_m_s,
                d8_target_attitude_quaternion_xyzw: self.docking_attitude,
                d8_max_attitude_error_deg: self.approach.docking_attitude_tolerance_deg,
            },
        }
    }
}

pub(super) struct TerminalWatch<'a> {
    plan: &'a TerminalPlan,
    tracker: TerminalPhaseTracker,
    calibration: TerminalApproachCalibration,
}

impl TerminalWatch<'_> {
    /// Position, velocity and attitude are body-fixed.
    pub(super) fn observe(
        &mut self,
        elapsed_ms: i64,
        distance_remaining_m: f64,
        position: Vec3,
        velocity: Vec3,
        attitude: [f64; 4],
    ) {
        let up = unit(position);
        let vertical_speed_m_s = dot(velocity, up);
        self.tracker.observe(
            self.calibration,
            TerminalApproachObservation {
                elapsed_ms,
                distance_remaining_m,
                altitude_m: length(position) - length(self.plan.dock),
                surface_speed_m_s: length(cross(up, velocity)),
                vertical_speed_m_s,
                docking_position_error_m: length(sub(position, self.plan.dock)),
                docking_speed_m_s: length(velocity),
                guidance_attitude_quaternion_xyzw: attitude,
            },
        );
    }

    pub(super) fn docked(&self) -> bool {
        self.tracker.phase() == TerminalPhase::Docked
    }
}

/// Distance to the stop, speed and deceleration `left_s` before it: constant
/// deceleration, then a linear easing to zero over the last `easing_s`.
fn before_stop(deceleration: f64, easing_s: f64, left_s: f64) -> (f64, f64, f64) {
    if left_s <= easing_s {
        let jerk = deceleration / easing_s;
        return (
            jerk * left_s.powi(3) / 6.0,
            0.5 * jerk * left_s * left_s,
            jerk * left_s,
        );
    }
    let constant_s = left_s - easing_s;
    let speed = 0.5 * deceleration * easing_s;
    (
        deceleration * easing_s * easing_s / 6.0
            + speed * constant_s
            + 0.5 * deceleration * constant_s * constant_s,
        speed + deceleration * constant_s,
        deceleration,
    )
}

/// Deceleration covering `distance_m` in exactly `duration_s`; `None` when the
/// jerk limit leaves no time to ease it out.
fn braking_deceleration(distance_m: f64, duration_s: f64, jerk_m_s3: f64) -> Option<f64> {
    let covered = |deceleration: f64| {
        before_stop(deceleration, deceleration / jerk_m_s3, duration_s).0 - distance_m
    };
    let (mut low, mut high) = (0.0, jerk_m_s3 * duration_s);
    if covered(high) < 0.0 {
        return None;
    }
    for _ in 0..100 {
        let middle = 0.5 * (low + high);
        if covered(middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(high)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_kilometres_in_thirty_seconds_brake_evenly() {
        let deceleration = braking_deceleration(3_000.0, 30.0, 2.5).unwrap();
        let easing = deceleration / 2.5;
        assert!((7.0..8.0).contains(&deceleration), "{deceleration} m/s²");
        let (distance, speed, _) = before_stop(deceleration, easing, 30.0);
        assert!((distance - 3_000.0).abs() < 1e-6);
        assert!((200.0..215.0).contains(&speed), "{speed} m/s");
    }

    #[test]
    fn a_braking_the_jerk_limit_cannot_ease_out_is_refused() {
        // Jerk-limited all along, 3 s cover at most 2.5 * 3³ / 6 = 11.25 m.
        assert!(braking_deceleration(11.0, 3.0, 2.5).is_some());
        assert!(braking_deceleration(12.0, 3.0, 2.5).is_none());
    }
}
