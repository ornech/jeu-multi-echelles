//! Opt-in, read-only local 3D experiment. No production flight calls this module.
use alloc::vec::Vec;
use serde::Serialize;

use crate::space::{NavigationDiagnostic, SpaceError};

const RAD_PER_NDEG: f64 = core::f64::consts::PI / 180_000_000_000.0;
const DAY_MS: f64 = 86_400_000.0;

pub(crate) struct Local3dTemplate {
    pub diagnostic: NavigationDiagnostic,
    pub radius_m: i64,
    pub latitudes_ndeg: [i64; 2],
    pub from_longitude_ndeg: i64,
    pub to_longitude_ndeg: i64,
    pub rotation_initial_ndeg: i64,
    pub rotation_ndeg_per_day: i64,
    pub sign: i64,
    /// Body centre position, velocity and acceleration in the template's system frame.
    pub centres: Vec<[[f64; 2]; 3]>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Local3dSample {
    pub elapsed_ms: i64,
    pub position_xyz_m: [f64; 3],
    pub position_body_fixed_xyz_m: [f64; 3],
    pub velocity_xyz_m_s: [f64; 3],
    pub ground_velocity_xyz_m_s: [f64; 3],
    pub acceleration_xyz_m_s2: [f64; 3],
    pub altitude_m: f64,
    pub segment_index: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Local3dDiagnostic {
    pub source: &'static str,
    pub frame: &'static str,
    pub body_radius_m: i64,
    pub rotation_initial_ndeg: i64,
    pub rotation_ndeg_per_day: i64,
    pub departure_latitude_ndeg: i64,
    pub departure_longitude_ndeg: i64,
    pub arrival_latitude_ndeg: i64,
    pub arrival_longitude_ndeg: i64,
    pub departure_xyz_m: [f64; 3],
    pub arrival_xyz_m: [f64; 3],
    pub endpoint_error_m: [f64; 2],
    pub duration_ms: i64,
    pub length_m: f64,
    pub minimum_altitude_m: f64,
    pub maximum_acceleration_m_s2: f64,
    pub samples: Vec<Local3dSample>,
    /// The unchanged kernel hop used for time, altitude and in-plane thrust.
    pub template: NavigationDiagnostic,
}

fn unit(latitude: f64, longitude: f64) -> [f64; 3] {
    [
        latitude.cos() * longitude.cos(),
        latitude.cos() * longitude.sin(),
        latitude.sin(),
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], amount: f64) -> [f64; 3] {
    [a[0] * amount, a[1] * amount, a[2] * amount]
}

fn cross_z(a: [f64; 3]) -> [f64; 3] {
    [-a[1], a[0], 0.0]
}

fn rotate2(a: [f64; 2], angle: f64) -> [f64; 2] {
    let (sin, cos) = angle.sin_cos();
    [a[0] * cos - a[1] * sin, a[0] * sin + a[1] * cos]
}

fn rotate3(a: [f64; 3], angle: f64) -> [f64; 3] {
    let pair = rotate2([a[0], a[1]], angle);
    [pair[0], pair[1], a[2]]
}

pub(crate) fn central_angle_ndeg(
    from_lat: i64,
    from_lon: i64,
    to_lat: i64,
    to_lon: i64,
) -> Result<i64, SpaceError> {
    if [from_lat, to_lat]
        .iter()
        .any(|lat| lat.abs() > 90_000_000_000)
    {
        return Err(SpaceError::BadOrbit);
    }
    let a = unit(
        from_lat as f64 * RAD_PER_NDEG,
        from_lon as f64 * RAD_PER_NDEG,
    );
    let b = unit(to_lat as f64 * RAD_PER_NDEG, to_lon as f64 * RAD_PER_NDEG);
    let central = dot(a, b).clamp(-1.0, 1.0).acos();
    if central < 1e-10 || central >= core::f64::consts::PI - 1e-8 {
        return Err(SpaceError::SameBody);
    }
    Ok((central / RAD_PER_NDEG).round() as i64)
}

impl Local3dTemplate {
    pub(crate) fn build(self) -> Local3dDiagnostic {
        let from = unit(
            self.latitudes_ndeg[0] as f64 * RAD_PER_NDEG,
            self.from_longitude_ndeg as f64 * RAD_PER_NDEG,
        );
        let to = unit(
            self.latitudes_ndeg[1] as f64 * RAD_PER_NDEG,
            self.to_longitude_ndeg as f64 * RAD_PER_NDEG,
        );
        let central_cos = dot(from, to).clamp(-1.0, 1.0);
        let tangent = scale(
            add(to, scale(from, -central_cos)),
            1.0 / (1.0 - central_cos * central_cos).sqrt(),
        );
        let lon = self.from_longitude_ndeg as f64 * RAD_PER_NDEG;
        let (sin_lon, cos_lon) = lon.sin_cos();
        let omega = self.rotation_ndeg_per_day as f64 * RAD_PER_NDEG / 86_400.0;
        let map_plane = |pair: [f64; 2]| -> [f64; 3] {
            let x = pair[0] * cos_lon + pair[1] * sin_lon;
            let y = (-pair[0] * sin_lon + pair[1] * cos_lon) * self.sign as f64;
            add(scale(from, x), scale(tangent, y))
        };
        let mut samples = Vec::with_capacity(self.diagnostic.samples.len());
        let mut distance = 0.0;
        let mut minimum = f64::INFINITY;
        let mut maximum_acceleration: f64 = 0.0;
        for (sample, centre) in self.diagnostic.samples.iter().zip(&self.centres) {
            let time_ms = self.diagnostic.departure_ms + sample.elapsed_ms;
            let spin = (self.rotation_initial_ndeg as f64
                + self.rotation_ndeg_per_day as f64 * time_ms as f64 / DAY_MS)
                * RAD_PER_NDEG;
            let segment = &self.diagnostic.segments[sample.segment_index];
            let dt = (sample.elapsed_ms - segment.start_ms) as f64 / 1000.0;
            let a = [
                segment.thrust_x_nm_s2 as f64 / 1e9,
                segment.thrust_y_nm_s2 as f64 / 1e9,
            ];
            let p = [
                segment.position_x_mm as f64 / 1000.0
                    + segment.velocity_x_um_s as f64 / 1e6 * dt
                    + a[0] * dt * dt * 0.5
                    - centre[0][0],
                segment.position_y_mm as f64 / 1000.0
                    + segment.velocity_y_um_s as f64 / 1e6 * dt
                    + a[1] * dt * dt * 0.5
                    - centre[0][1],
            ];
            let v = [
                segment.velocity_x_um_s as f64 / 1e6 + a[0] * dt - centre[1][0],
                segment.velocity_y_um_s as f64 / 1e6 + a[1] * dt - centre[1][1],
            ];
            let a = [a[0] - centre[2][0], a[1] - centre[2][1]];
            let p_fixed = rotate2(p, -spin);
            let v_fixed = rotate2([v[0] + omega * p[1], v[1] - omega * p[0]], -spin);
            let a_fixed = rotate2(
                [
                    a[0] + 2.0 * omega * v[1] - omega * omega * p[0],
                    a[1] - 2.0 * omega * v[0] - omega * omega * p[1],
                ],
                -spin,
            );
            let body_p = map_plane(p_fixed);
            let body_v = map_plane(v_fixed);
            let body_a = map_plane(a_fixed);
            let position = rotate3(body_p, spin);
            let rotated_v = rotate3(body_v, spin);
            let velocity = add(rotated_v, scale(cross_z(position), omega));
            let ground_velocity = add(velocity, scale(cross_z(position), -omega));
            let acceleration = add(
                add(
                    rotate3(body_a, spin),
                    scale(cross_z(rotated_v), 2.0 * omega),
                ),
                scale(cross_z(cross_z(position)), omega * omega),
            );
            let altitude = length(position) - self.radius_m as f64;
            minimum = minimum.min(altitude);
            maximum_acceleration = maximum_acceleration.max(length(acceleration));
            if let Some(previous) = samples.last() {
                let previous: &Local3dSample = previous;
                distance += length(add(position, scale(previous.position_xyz_m, -1.0)));
            }
            samples.push(Local3dSample {
                elapsed_ms: sample.elapsed_ms,
                position_xyz_m: position,
                position_body_fixed_xyz_m: body_p,
                velocity_xyz_m_s: velocity,
                ground_velocity_xyz_m_s: ground_velocity,
                acceleration_xyz_m_s2: acceleration,
                altitude_m: altitude,
                segment_index: sample.segment_index,
            });
        }
        let at = |direction: [f64; 3], elapsed_ms: i64| {
            let spin = (self.rotation_initial_ndeg as f64
                + self.rotation_ndeg_per_day as f64
                    * (self.diagnostic.departure_ms + elapsed_ms) as f64
                    / DAY_MS)
                * RAD_PER_NDEG;
            scale(rotate3(direction, spin), self.radius_m as f64)
        };
        let departure = at(from, 0);
        let arrival = at(to, self.diagnostic.duration_ms);
        let endpoint_error_m = [
            length(add(samples[0].position_xyz_m, scale(departure, -1.0))),
            length(add(
                samples.last().unwrap().position_xyz_m,
                scale(arrival, -1.0),
            )),
        ];
        Local3dDiagnostic {
            source: "kernel_local_3d_experiment_from_ground_hop",
            frame: "body_centered_inertial_xyz",
            body_radius_m: self.radius_m,
            rotation_initial_ndeg: self.rotation_initial_ndeg,
            rotation_ndeg_per_day: self.rotation_ndeg_per_day,
            departure_latitude_ndeg: self.latitudes_ndeg[0],
            departure_longitude_ndeg: self.from_longitude_ndeg,
            arrival_latitude_ndeg: self.latitudes_ndeg[1],
            arrival_longitude_ndeg: self.to_longitude_ndeg,
            departure_xyz_m: departure,
            arrival_xyz_m: arrival,
            endpoint_error_m,
            duration_ms: self.diagnostic.duration_ms,
            length_m: distance,
            minimum_altitude_m: minimum,
            maximum_acceleration_m_s2: maximum_acceleration,
            samples,
            template: self.diagnostic,
        }
    }
}
