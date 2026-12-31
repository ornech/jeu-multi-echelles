//! Isolated surface-to-surface XYZ route. No planar route or live flight state is consulted.
use alloc::vec::Vec;
use serde::Serialize;

use crate::space::SpaceError;

const RAD_PER_NDEG: f64 = core::f64::consts::PI / 180_000_000_000.0;
const DAY_MS: f64 = 86_400_000.0;

type Vec3 = [f64; 3];

#[derive(Clone, Debug, Serialize)]
pub struct Native3dSample {
    pub elapsed_ms: i64,
    pub position_xyz_m: Vec3,
    pub position_body_fixed_xyz_m: Vec3,
    pub velocity_xyz_m_s: Vec3,
    pub ground_velocity_xyz_m_s: Vec3,
    pub acceleration_xyz_m_s2: Vec3,
    pub thrust_direction_xyz: Vec3,
    pub ground_heading_deg: Option<f64>,
    pub lateral_acceleration_m_s2: f64,
    pub altitude_m: f64,
    pub segment_index: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Native3dDiagnostic {
    pub source: &'static str,
    pub frame: &'static str,
    pub body_radius_m: i64,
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
    pub maximum_acceleration_m_s2: f64,
    pub maximum_lateral_acceleration_m_s2: f64,
    pub maximum_cross_track_m: f64,
    pub maximum_ground_speed_m_s: f64,
    pub waypoint_offset_deg: f64,
    pub acceleration_limit_m_s2: f64,
    pub duration_scale: f64,
    pub samples: Vec<Native3dSample>,
}

pub(crate) struct Native3dRequest {
    pub radius_m: i64,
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
fn site(latitude_ndeg: i64, longitude_ndeg: i64) -> Vec3 {
    let lat = latitude_ndeg as f64 * RAD_PER_NDEG;
    let lon = longitude_ndeg as f64 * RAD_PER_NDEG;
    [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]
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
            || self.acceleration_mm_s2 <= 0
            || self.sample_step_ms <= 0
            || self.lift_height_m <= 0
            || self.lift_duration_ms <= 0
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
        let lift = self.lift_height_m as f64;
        // These are independently constructed XYZ waypoints, not samples of an XY route.
        let mut knots = Vec::new();
        knots.push(mul(first, radius));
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
        let limit = self.acceleration_mm_s2 as f64 / 1000.0;
        let mut seconds = Vec::new();
        for i in 0..knots.len() - 1 {
            seconds.push(if i == 0 || i == knots.len() - 2 {
                self.lift_duration_ms as f64 / 1000.0
            } else {
                (4.0 * (length(sub(knots[i + 1], knots[i])) / limit).sqrt()).max(120.0)
            });
        }
        // Increase every phase's duration only when the actual XYZ acceleration demands it.
        let mut scale = 1.0;
        let mut result = None;
        for _ in 0..12 {
            let legs = legs(&knots, &seconds, scale);
            let diagnostic = self.sample(&legs, first, last, plane_normal)?;
            if diagnostic.minimum_altitude_m < -1e-6 {
                return Err(SpaceError::NotConverged);
            }
            if diagnostic.maximum_acceleration_m_s2 <= limit * (1.0 + 1e-6) {
                result = Some(diagnostic);
                break;
            }
            scale *= (diagnostic.maximum_acceleration_m_s2 / limit).sqrt() * 1.04;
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
        plane_normal: Vec3,
    ) -> Result<Native3dDiagnostic, SpaceError> {
        let mut boundaries = Vec::with_capacity(legs.len() + 1);
        boundaries.push(0.0);
        for leg in legs {
            boundaries.push(boundaries.last().unwrap() + leg.seconds);
        }
        let duration_ms = (boundaries.last().unwrap() * 1000.0).round() as i64;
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
        let mut maximum = 0.0_f64;
        let mut maximum_lateral = 0.0_f64;
        let mut maximum_cross_track = 0.0_f64;
        let mut maximum_ground_speed = 0.0_f64;
        let mut travelled = 0.0;
        // Denser independent validation detects excursions between exported samples.
        let validation_step = 500;
        let mut at_ms = 0;
        let mut next_export_ms = 0;
        loop {
            let time = at_ms as f64 / 1000.0;
            let mut segment = boundaries
                .partition_point(|end| *end <= time)
                .saturating_sub(1);
            segment = segment.min(legs.len() - 1);
            let (body_p, body_v, body_a) = legs[segment].at(time - boundaries[segment]);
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
            minimum = minimum.min(altitude);
            maximum = maximum.max(length(acceleration));
            maximum_cross_track = maximum_cross_track.max(dot(body_p, plane_normal).abs());
            maximum_ground_speed = maximum_ground_speed.max(length(body_v));
            let up = unit(body_p);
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
            if at_ms == next_export_ms || at_ms == duration_ms {
                if let Some(previous) = samples.last() {
                    travelled += length(sub(position, previous.position_xyz_m));
                }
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
                    ground_heading_deg: heading,
                    lateral_acceleration_m_s2: lateral,
                    altitude_m: altitude,
                    segment_index: segment,
                });
                next_export_ms = next_export_ms.saturating_add(self.sample_step_ms);
            }
            if at_ms == duration_ms {
                break;
            }
            at_ms = (at_ms + validation_step)
                .min(next_export_ms)
                .min(duration_ms);
        }
        let departure = rotate(mul(first, self.radius_m as f64), spin_at(0));
        let arrival = rotate(mul(last, self.radius_m as f64), spin_at(duration_ms));
        Ok(Native3dDiagnostic {
            source: "kernel_native_xyz_spline",
            frame: "body_centered_inertial_xyz",
            body_radius_m: self.radius_m,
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
            maximum_acceleration_m_s2: maximum,
            maximum_lateral_acceleration_m_s2: maximum_lateral,
            maximum_cross_track_m: maximum_cross_track,
            maximum_ground_speed_m_s: maximum_ground_speed,
            waypoint_offset_deg: self.waypoint_offset_deg,
            acceleration_limit_m_s2: self.acceleration_mm_s2 as f64 / 1000.0,
            duration_scale: 1.0,
            samples,
        })
    }
}

fn legs(knots: &[Vec3], seconds: &[f64], scale: f64) -> Vec<Leg> {
    let durations: Vec<f64> = seconds.iter().map(|t| t * scale).collect();
    let mut velocities = alloc::vec![[0.0;3];knots.len()];
    velocities[1] = mul(unit(knots[0]), 0.1 / scale);
    velocities[knots.len() - 2] = mul(unit(knots[knots.len() - 1]), -0.1 / scale);
    for i in 2..knots.len() - 2 {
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
        let segments = legs(&knots, &[2.0, 3.0, 4.0], 1.0);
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

    fn request(
        latitudes_ndeg: [i64; 2],
        longitudes_ndeg: [i64; 2],
        radius_m: i64,
        waypoint_offset_deg: f64,
    ) -> Native3dRequest {
        Native3dRequest {
            radius_m,
            latitudes_ndeg,
            longitudes_ndeg,
            rotation_initial_ndeg: 0,
            rotation_ndeg_per_day: 360_000_000_000,
            departure_ms: 1_926_840_000,
            acceleration_mm_s2: 9_810,
            clearance_percent: 15,
            lift_height_m: 3,
            lift_duration_ms: 60_000,
            sample_step_ms: 5_000,
            waypoint_offset_deg,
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
                assert!(route.endpoint_error_m.iter().all(|error| *error < 0.01));
                assert!(
                    length(route.samples.last().unwrap().ground_velocity_xyz_m_s) < 1e-8,
                    "arrival must be stationary relative to the dock"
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
}
