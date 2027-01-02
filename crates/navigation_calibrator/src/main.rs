//! Offline, read-only navigation calibration runner (J5.2).
//! Specification: `specs/noyau/sequenceur-pilotage.md` for the J5.4 bis.3 viewer bridge.
//! It loads the starting world in memory, never opens the persistent world store, and calls the
//! kernel's diagnostic API for deterministic recalculation.
#![recursion_limit = "256"]
// Diagnostic reports compare and print physical quantities; nothing here is
// counted or written to the world.
#![allow(clippy::float_arithmetic)]

use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use kernel::{
    DepartureCalibration, EntityId, GroundKinematicProfile, Kernel, NavigationDiagnostic,
};
use serde_json::{Value, json};
use server::world_port::WorldPort;

const DEFAULT_CAPTURE_ROOT: &str =
    "/home/jf/.local/share/godot/app_userdata/client/navigation_captures";
const DEFAULT_OUTPUT: &str = "artifacts/j5.2-calibrator";
const DEFAULT_FROM: &str = "Colonie d'Occator";
const DEFAULT_TO: &str = "Colonie d'Ahuna";
const DEFAULT_DEPARTURE_MS: i64 = 1_926_840_000;
const DEFAULT_ACCELERATION_MM_S2: i64 = 9_810;

#[derive(Debug)]
struct Options {
    data: PathBuf,
    captures: PathBuf,
    output: PathBuf,
    from: String,
    to: String,
    departure_ms: i64,
    acceleration_mm_s2: i64,
    sample_step_ms: i64,
    native_clearance_sweep: bool,
    native_d4_comparison: bool,
    native_d4_lot_d: bool,
    scenario_filter: Option<String>,
    clearance_filter: Option<i128>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments.iter().any(|argument| argument == "--interactive") {
        return run_interactive(&arguments);
    }
    let options = Options::parse(arguments.into_iter())?;
    fs::create_dir_all(&options.output)?;
    let starting = server::starting::load(&options.data).map_err(io::Error::other)?;
    if options.native_clearance_sweep {
        return run_native_clearance_sweep(&options, starting);
    }
    if options.native_d4_comparison {
        return run_native_d4_comparison(&options, starting, false);
    }
    if options.native_d4_lot_d {
        return run_native_d4_comparison(&options, starting, true);
    }
    fs::write(options.output.join("indicators.jsonl"), "")?;
    let kernel = starting.kernel;
    let from = named_place(&kernel, &options.from)?;
    let to = named_place(&kernel, &options.to)?;

    let inventory = inventory(&options.captures)?;
    write_json(&options.output.join("capture-inventory.json"), &inventory)?;
    let capture_diagnostics = capture_diagnostics(&inventory)?;
    write_json(
        &options.output.join("capture-diagnostics.json"),
        &capture_diagnostics,
    )?;

    let template = inventory
        .as_array()
        .and_then(|rows| {
            rows.iter().find(|row| {
                row["from"].as_str() == Some(options.from.as_str())
                    && row["to"].as_str() == Some(options.to.as_str())
            })
        })
        .and_then(|row| row["profile_snapshot"].as_object())
        .cloned();
    let profiles = [
        ("historical-default", None),
        ("explicit-25", Some(profile(&template, "explicit-25", 25)?)),
        ("explicit-15", Some(profile(&template, "explicit-15", 15)?)),
    ];

    let mut comparison = Vec::new();
    for (id, selected) in profiles {
        let mut run_kernel = kernel.clone();
        if let Some((clearance, ground_profile)) = selected {
            run_kernel.set_ground_profile(id.to_owned(), clearance, ground_profile);
        }
        let diagnostic = run_kernel
            .navigation_diagnostic(
                from,
                to,
                options.departure_ms,
                options.acceleration_mm_s2,
                options.sample_step_ms,
            )
            .map_err(|error| format!("kernel diagnostic failed: {}", error.code()))?;
        write_diagnostic(&options.output, id, &diagnostic)?;
        write_surface_projection(&options.data, &options.output, id, &diagnostic)?;
        let indicators = indicators(id, &diagnostic);
        append_indicator(&options.output, &indicators)?;
        comparison.push(json!({
            "profile_id": id,
            "clearance_percent": selected.map(|(clearance, _)| clearance).unwrap_or(25),
            "duration_ms": diagnostic.duration_ms,
            "segment_count": diagnostic.segments.len(),
            "sample_count": diagnostic.samples.len(),
            "minimum_altitude_m": diagnostic.samples.iter().filter_map(|s| s.altitude_m).min(),
            "first_incoherence_candidate": first_incoherence(&diagnostic),
        }));
    }
    write_json(
        &options.output.join("profiles-comparison.json"),
        &Value::Array(comparison),
    )?;
    consolidate_indicators(&options.output)?;
    write_readme(&options, &inventory, &from, &to, &capture_diagnostics)?;
    println!(
        "navigation_calibrator: {} capture(s) imported",
        inventory.as_array().map_or(0, Vec::len)
    );
    println!(
        "navigation_calibrator: outputs written to {}",
        options.output.display()
    );
    Ok(())
}

const CLEARANCE_SWEEP: [(&str, i128); 5] =
    [("C01", 1), ("C02", 2), ("C05", 5), ("C10", 10), ("C15", 15)];
const LOT_B_SCENARIOS: [(&str, &str, &str); 5] = [
    ("ceres_ahuna", "Colonie de Cérès", "Colonie d'Ahuna"),
    ("ahuna_ceres", "Colonie d'Ahuna", "Colonie de Cérès"),
    ("ahuna_occator", "Colonie d'Ahuna", "Colonie d'Occator"),
    ("baikonour_kourou", "Base de Baïkonour", "Base de Kourou"),
    (
        "shackleton_malapert",
        "Colonie de Shackleton",
        "Colonie de Malapert",
    ),
];
const LOT_B_T3_ACCELERATION_MM_S2: i64 = 49_050;

fn run_native_d4_comparison(
    options: &Options,
    starting: server::starting::StartingWorld,
    include_lot_d: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if starting.time.k != 1 {
        return Err(format!(
            "calibration requires time factor x1, got x{}",
            starting.time.k
        )
        .into());
    }
    if options.sample_step_ms <= 0 {
        return Err("sample step must be positive".into());
    }
    let source_commit = std::process::Command::new("git")
        .args([
            "-C",
            options.data.to_str().ok_or("non-UTF8 data path")?,
            "rev-parse",
            "HEAD",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned());
    let mut summaries = Vec::new();
    let mut details = Vec::new();
    let mut csv = String::from(
        "scenario_id,from,to,profile_id,variant,clearance_percent,elapsed_ms,phase,d4_phase,speed_constraint,segment_index,x_m,y_m,z_m,vx_m_s,vy_m_s,vz_m_s,speed_surface_m_s,ax_m_s2,ay_m_s2,az_m_s2,acceleration_total_m_s2,acceleration_tangential_m_s2,acceleration_normal_m_s2,jerk_m_s3,distance_remaining_m,altitude_m,pitch_local_deg,roll_local_deg,heading_local_deg,angular_vx_deg_s,angular_vy_deg_s,angular_vz_deg_s,angular_ax_deg_s2,angular_ay_deg_s2,angular_az_deg_s2,angular_speed_deg_s,quaternion_x,quaternion_y,quaternion_z,quaternion_w,signed_longitudinal_speed_m_s,net_acceleration_direction_x,net_acceleration_direction_y,net_acceleration_direction_z\n",
    );
    let scenarios = LOT_B_SCENARIOS
        .iter()
        .copied()
        .filter(|(scenario_id, _, _)| {
            options
                .scenario_filter
                .as_deref()
                .is_none_or(|selected| selected == *scenario_id)
        })
        .collect::<Vec<_>>();
    if scenarios.is_empty() {
        return Err(format!(
            "unknown Lot D scenario {}; expected one of {}",
            options.scenario_filter.as_deref().unwrap_or("<all>"),
            LOT_B_SCENARIOS
                .iter()
                .map(|(id, _, _)| *id)
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into());
    }
    for (scenario_id, from_name, to_name) in scenarios.iter().copied() {
        println!("Lot D: recalculating {scenario_id} ({from_name} → {to_name})");
        let from = named_place(&starting.kernel, from_name)?;
        let to = named_place(&starting.kernel, to_name)?;
        let latitudes = [
            starting
                .layouts
                .latitude_ndeg(from_name)
                .ok_or_else(|| format!("missing latitude for {from_name}"))?,
            starting
                .layouts
                .latitude_ndeg(to_name)
                .ok_or_else(|| format!("missing latitude for {to_name}"))?,
        ];
        let mut kernel = starting.kernel.clone();
        kernel.set_departure_calibration(Some(DepartureCalibration {
            lift_height_m: 30,
            lift_duration_ms: 11_000,
            hover_duration_ms: 0,
        }));
        let reference = kernel
            .navigation_diagnostic_native_3d_with_clearance(
                from,
                to,
                latitudes,
                options.departure_ms,
                LOT_B_T3_ACCELERATION_MM_S2,
                options.sample_step_ms,
                0.0,
                0.0,
                30.0,
                15.0,
                15,
                None,
            )
            .map_err(|error| format!("{scenario_id}/D1-D3 reference: {}", error.code()))?;
        let fixed_d3 = reference.departure_transition_direction_xyz_body_fixed;
        for (profile_id, clearance) in CLEARANCE_SWEEP {
            if options
                .clearance_filter
                .is_some_and(|selected| selected != clearance)
            {
                continue;
            }
            let historical = kernel
                .navigation_diagnostic_native_3d_with_clearance(
                    from,
                    to,
                    latitudes,
                    options.departure_ms,
                    LOT_B_T3_ACCELERATION_MM_S2,
                    options.sample_step_ms,
                    0.0,
                    0.0,
                    30.0,
                    15.0,
                    clearance,
                    Some(fixed_d3),
                )
                .map_err(|error| {
                    format!("{scenario_id}/{profile_id}/historical: {}", error.code())
                })?;
            let corrected = kernel
                .navigation_diagnostic_native_3d_corrected_with_clearance(
                    from,
                    to,
                    latitudes,
                    options.departure_ms,
                    LOT_B_T3_ACCELERATION_MM_S2,
                    options.sample_step_ms,
                    0.0,
                    0.0,
                    30.0,
                    15.0,
                    clearance,
                    Some(fixed_d3),
                )
                .map_err(|error| {
                    format!("{scenario_id}/{profile_id}/corrected: {}", error.code())
                })?;
            let unchanged = |left: &kernel::Native3dDiagnostic,
                             right: &kernel::Native3dDiagnostic| {
                let left_samples = left
                    .samples
                    .iter()
                    .filter(|sample| is_departure(sample.phase))
                    .collect::<Vec<_>>();
                let right_samples = right
                    .samples
                    .iter()
                    .filter(|sample| is_departure(sample.phase))
                    .collect::<Vec<_>>();
                let mut common = 0;
                let mut values_match = true;
                for a in &left_samples {
                    if let Some(b) = right_samples
                        .iter()
                        .find(|sample| sample.elapsed_ms == a.elapsed_ms)
                    {
                        common += 1;
                        values_match &= a.elapsed_ms == b.elapsed_ms
                            && a.phase == b.phase
                            && norm3([
                                a.position_xyz_m[0] - b.position_xyz_m[0],
                                a.position_xyz_m[1] - b.position_xyz_m[1],
                                a.position_xyz_m[2] - b.position_xyz_m[2],
                            ]) <= 0.01
                            && norm3([
                                a.ground_velocity_xyz_m_s[0] - b.ground_velocity_xyz_m_s[0],
                                a.ground_velocity_xyz_m_s[1] - b.ground_velocity_xyz_m_s[1],
                                a.ground_velocity_xyz_m_s[2] - b.ground_velocity_xyz_m_s[2],
                            ]) <= 1e-5
                            && norm3([
                                a.acceleration_xyz_m_s2[0] - b.acceleration_xyz_m_s2[0],
                                a.acceleration_xyz_m_s2[1] - b.acceleration_xyz_m_s2[1],
                                a.acceleration_xyz_m_s2[2] - b.acceleration_xyz_m_s2[2],
                            ]) <= 1e-5
                            && a.attitude_quaternion_xyzw
                                .iter()
                                .zip(b.attitude_quaternion_xyzw)
                                .all(|(left, right)| (left - right).abs() <= 1e-7)
                    }
                }
                common > 0
                    && values_match
                    && left.departure_lift_height_m == right.departure_lift_height_m
                    && left.departure_lift_duration_ms == right.departure_lift_duration_ms
                    && left.departure_transition_duration_ms
                        == right.departure_transition_duration_ms
                    && left.departure_transition_peak_acceleration_m_s2
                        == right.departure_transition_peak_acceleration_m_s2
            };
            if !unchanged(&historical, &corrected) {
                let before = historical
                    .samples
                    .iter()
                    .filter(|sample| is_departure(sample.phase))
                    .collect::<Vec<_>>();
                let after = corrected
                    .samples
                    .iter()
                    .filter(|sample| is_departure(sample.phase))
                    .collect::<Vec<_>>();
                let first_difference = before.iter().zip(&after).find_map(|(a, b)| {
                    let position_delta = norm3([
                        a.position_xyz_m[0] - b.position_xyz_m[0],
                        a.position_xyz_m[1] - b.position_xyz_m[1],
                        a.position_xyz_m[2] - b.position_xyz_m[2],
                    ]);
                    let velocity_delta = norm3([
                        a.ground_velocity_xyz_m_s[0] - b.ground_velocity_xyz_m_s[0],
                        a.ground_velocity_xyz_m_s[1] - b.ground_velocity_xyz_m_s[1],
                        a.ground_velocity_xyz_m_s[2] - b.ground_velocity_xyz_m_s[2],
                    ]);
                    let acceleration_delta = norm3([
                        a.acceleration_xyz_m_s2[0] - b.acceleration_xyz_m_s2[0],
                        a.acceleration_xyz_m_s2[1] - b.acceleration_xyz_m_s2[1],
                        a.acceleration_xyz_m_s2[2] - b.acceleration_xyz_m_s2[2],
                    ]);
                    (position_delta > 1e-6
                        || velocity_delta > 1e-9
                        || acceleration_delta > 1e-9
                        || a.attitude_quaternion_xyzw
                            .iter()
                            .zip(b.attitude_quaternion_xyzw)
                            .any(|(x, y)| (x - y).abs() > 1e-10))
                    .then_some((
                        a.elapsed_ms,
                        position_delta,
                        velocity_delta,
                        acceleration_delta,
                    ))
                });
                return Err(format!("{scenario_id}/{profile_id}: D1-D3 changed; sample counts {}/{} first difference {:?}", before.len(), after.len(), first_difference).into());
            }
            let mut variants = vec![
                ("historical".to_owned(), historical),
                ("lot_c".to_owned(), corrected),
            ];
            let mut computation_ms = std::collections::BTreeMap::new();
            if include_lot_d {
                let sweep = [
                    ("lot_d_bis", kernel::D4Timing::LocalCaps),
                    ("lot_d_ter", kernel::D4Timing::Global),
                ]
                .into_iter()
                .flat_map(|(prefix, timing)| {
                    [2.5_f64, 5.0, 10.0].map(|jerk_limit| (prefix, timing, jerk_limit, None))
                });
                for (prefix, d4_timing, jerk_limit, terminal) in sweep.chain([(
                    "lot_d5_d8",
                    kernel::D4Timing::Global,
                    2.5,
                    Some(TERMINAL_APPROACH),
                )]) {
                    let variant = format!("{prefix}_{}", jerk_limit.to_string().replace('.', "_"));
                    if std::env::var_os("SILLAGE_D4_COST_TRACE").is_some() {
                        eprintln!(
                            "d4_case scenario={scenario_id} clearance={clearance} variant={variant}"
                        );
                    }
                    let computation_started = std::time::Instant::now();
                    let result = kernel
                        .navigation_diagnostic_native_3d_jerk_limited_with_clearance(
                            from,
                            to,
                            latitudes,
                            options.departure_ms,
                            LOT_B_T3_ACCELERATION_MM_S2,
                            options.sample_step_ms,
                            0.0,
                            0.0,
                            30.0,
                            15.0,
                            clearance,
                            Some(fixed_d3),
                            jerk_limit,
                            d4_timing,
                            terminal,
                        );
                    let elapsed_ms = computation_started.elapsed().as_secs_f64() * 1000.0;
                    computation_ms.insert(variant.clone(), elapsed_ms);
                    let route = match result {
                        Ok(route) => route,
                        Err(error) => {
                            let rejected = json!({
                                "scenario_id":scenario_id,"from":from_name,"to":to_name,
                                "profile_id":profile_id,"clearance_percent":clearance,
                                "variant":variant,"status":"rejected","error_code":error.code(),
                                "reason": refusal_reason(&variant, error.code()),
                                "jerk_limit_m_s3":jerk_limit,"calculation_wall_ms":elapsed_ms
                            });
                            summaries.push(rejected.clone());
                            details.push(rejected);
                            continue;
                        }
                    };
                    if !unchanged(&route, &reference) {
                        return Err(
                            format!("{scenario_id}/{profile_id}/{variant}: D1-D3 changed").into(),
                        );
                    }
                    variants.push((variant, route));
                }
            }
            for (variant, route) in variants {
                if route.maximum_acceleration_m_s2
                    > LOT_B_T3_ACCELERATION_MM_S2 as f64 / 1000.0 + 1e-4
                    || route.minimum_altitude_m < -1e-9
                    || route.endpoint_error_m.iter().any(|error| *error > 0.01)
                    || route
                        .samples
                        .last()
                        .is_none_or(|sample| norm3(sample.ground_velocity_xyz_m_s) > 1e-6)
                    || route
                        .jerk_limit_m_s3
                        .is_some_and(|limit| route.maximum_d4_jerk_m_s3 > limit * (1.0 + 1e-6))
                {
                    if variant.starts_with("lot_d") {
                        let rejected = json!({
                            "scenario_id":scenario_id,"from":from_name,"to":to_name,
                            "profile_id":profile_id,"clearance_percent":clearance,
                            "variant":variant,"status":"rejected",
                            "error_code":"physical_acceptance_failed",
                            "calculation_wall_ms":computation_ms.get(&variant).copied(),
                            "reason":"measured acceleration, altitude, terminal state or jerk exceeded its bound"
                        });
                        summaries.push(rejected.clone());
                        details.push(rejected);
                        continue;
                    }
                    return Err(format!(
                        "{scenario_id}/{profile_id}/{variant}: physical acceptance condition failed"
                    )
                    .into());
                }
                let mut summary = lot_c_summary(
                    scenario_id,
                    from_name,
                    to_name,
                    profile_id,
                    clearance,
                    &variant,
                    &route,
                );
                summary["calculation_wall_ms"] = computation_ms
                    .get(&variant)
                    .copied()
                    .map_or(serde_json::Value::Null, |v| json!(v));
                summaries.push(summary.clone());
                for sample in &route.samples {
                    let mut fields = vec![
                        scenario_id.to_owned(),
                        from_name.to_owned(),
                        to_name.to_owned(),
                        profile_id.to_owned(),
                        variant.clone(),
                        clearance.to_string(),
                        sample.elapsed_ms.to_string(),
                        sample.phase.to_owned(),
                        sample.d4_phase.unwrap_or("").to_owned(),
                        sample.speed_constraint.to_owned(),
                        sample.segment_index.to_string(),
                    ];
                    for value in sample
                        .position_xyz_m
                        .into_iter()
                        .chain(sample.ground_velocity_xyz_m_s)
                    {
                        fields.push(format!("{value:.9}"));
                    }
                    fields.push(format!("{:.9}", norm3(sample.ground_velocity_xyz_m_s)));
                    for value in sample.acceleration_xyz_m_s2 {
                        fields.push(format!("{value:.9}"));
                    }
                    fields.extend(
                        [
                            norm3(sample.acceleration_xyz_m_s2),
                            sample.tangential_acceleration_m_s2,
                            sample.normal_acceleration_m_s2,
                            sample.jerk_m_s3,
                        ]
                        .map(|value| format!("{value:.9}")),
                    );
                    fields.push(
                        sample
                            .distance_remaining_m
                            .map(|value| format!("{value:.9}"))
                            .unwrap_or_default(),
                    );
                    fields.extend(
                        [
                            sample.altitude_m,
                            sample.local_pitch_deg,
                            sample.local_roll_deg,
                            sample.local_heading_deg,
                        ]
                        .map(|value| format!("{value:.9}")),
                    );
                    fields.extend(
                        sample
                            .angular_velocity_xyz_deg_s
                            .into_iter()
                            .chain(sample.angular_acceleration_xyz_deg_s2)
                            .map(|value| format!("{value:.9}")),
                    );
                    fields.push(format!("{:.9}", norm3(sample.angular_velocity_xyz_deg_s)));
                    fields.extend(
                        sample
                            .attitude_quaternion_xyzw
                            .map(|value| format!("{value:.12}")),
                    );
                    fields.push(format!("{:.9}", sample.signed_longitudinal_speed_m_s));
                    let net_acceleration_length = norm3(sample.acceleration_xyz_m_s2);
                    fields.extend(sample.acceleration_xyz_m_s2.map(|value| {
                        format!(
                            "{:.9}",
                            if net_acceleration_length > 1e-12 {
                                value / net_acceleration_length
                            } else {
                                0.0
                            }
                        )
                    }));
                    csv.push_str(
                        &fields
                            .iter()
                            .map(|field| csv_cell(field))
                            .collect::<Vec<_>>()
                            .join(","),
                    );
                    csv.push('\n');
                }
                details.push(summary);
            }
        }
    }
    let summary_name = if include_lot_d {
        "lot-d-summary.csv"
    } else {
        "comparison-summary.csv"
    };
    let sample_name = if include_lot_d {
        "lot-d-samples.csv"
    } else {
        "comparison-samples.csv"
    };
    write_lot_c_summary_csv(&options.output.join(summary_name), &summaries)?;
    fs::write(options.output.join(sample_name), csv)?;
    write_json(
        &options.output.join(if include_lot_d {
            "lot-d-results.json"
        } else {
            "comparison-results.json"
        }),
        &json!({
            "schema":if include_lot_d { "j1-lot-d-ter-native-xyz-d4-v1" } else { "j1-lot-c-native-xyz-d4-v1" },"source_commit":source_commit,"source_tree_state":"working tree contains experimental J1 Lot D ter changes","time_factor":starting.time.k,
            "acceleration_cap_mm_s2":LOT_B_T3_ACCELERATION_MM_S2,"scenario_count":scenarios.len(),
            "clearances_percent":CLEARANCE_SWEEP.map(|(_, value)|value),"sample_step_ms":options.sample_step_ms,
            "d1_d3_invariant_checked":true,"kernel_is_physics_authority":true,
            "jerk_limits_m_s3":if include_lot_d { json!([2.5, 5.0, 10.0]) } else { Value::Null },
            "acceleration_definition":"inertial net XYZ acceleration including body-rotation terms; longitudinal and normal components are body-fixed path acceleration",
            "runs":details
        }),
    )?;
    println!(
        "J1 Lot {} — {} summary rows ({} scenario(s) × 5 clearances)",
        if include_lot_d { "D" } else { "C" },
        summaries.len(),
        scenarios.len()
    );
    for row in &summaries {
        println!(
            "{}/{}/{} status={} duration={:.3}s max-v={:.2}m/s max-a-net={:.3}m/s² max-a-D4={:.3}m/s² max-a-t={:.3}m/s² max-a-n={:.3}m/s² max-jerk-D4={:.3}m/s³ contour-range={:.3}m braking={:.2}s reductions={}",
            row["scenario_id"].as_str().unwrap_or(""),
            row["profile_id"].as_str().unwrap_or(""),
            row["variant"].as_str().unwrap_or(""),
            row["status"].as_str().unwrap_or("accepted"),
            row["duration_real_s"].as_f64().unwrap_or_default(),
            row["max_surface_speed_m_s"].as_f64().unwrap_or_default(),
            row["max_acceleration_m_s2"].as_f64().unwrap_or_default(),
            row["max_d4_acceleration_m_s2"].as_f64().unwrap_or_default(),
            row["max_d4_tangential_acceleration_m_s2"]
                .as_f64()
                .unwrap_or_default(),
            row["max_d4_normal_acceleration_m_s2"]
                .as_f64()
                .unwrap_or_default(),
            row["max_d4_jerk_m_s3"].as_f64().unwrap_or_default(),
            row["contour_altitude_range_m"].as_f64().unwrap_or_default(),
            row["braking_duration_s"].as_f64().unwrap_or_default(),
            row["intermediate_speed_reductions"]
                .as_u64()
                .unwrap_or_default()
        );
    }
    Ok(())
}

/// JF's choices of 2027-01-02, still experimental: no production profile uses them.
const TERMINAL_APPROACH: kernel::TerminalApproach = kernel::TerminalApproach {
    braking_distance_m: 3_000.0,
    braking_duration_ms: 30_000,
    standoff_altitude_m: 3.0,
    stabilization_duration_ms: 2_000,
    docking_position_tolerance_m: 0.5,
    docking_speed_tolerance_m_s: 0.1,
    docking_attitude_tolerance_deg: 1.0,
};

/// D1 to D3, the phases every variant must leave untouched.
fn is_departure(phase: &str) -> bool {
    ["D1_", "D2_", "D3_"]
        .iter()
        .any(|prefix| phase.starts_with(prefix))
}

/// Exported duration of a phase; zero when the variant does not have it.
fn phase_duration_s(route: &kernel::Native3dDiagnostic, prefix: &str) -> f64 {
    route
        .samples
        .windows(2)
        .filter(|pair| pair[0].phase.starts_with(prefix))
        .map(|pair| pair[1].elapsed_ms - pair[0].elapsed_ms)
        .sum::<i64>() as f64
        / 1000.0
}

fn refusal_reason(variant: &str, code: &str) -> &'static str {
    match code {
        // The local caps report the same code when they fail to converge.
        "travel_bad_acceleration" if !variant.starts_with("lot_d_bis_") => {
            "refusal: an imposed state exceeds a limit, or the requested geometry cannot be flown"
        }
        "travel_budget_exceeded" => {
            "computation budget exceeded; not proof of physical infeasibility"
        }
        "travel_bad_time" => {
            "diagnostic duration budget exceeded; not proof of physical infeasibility"
        }
        _ => {
            "numerical failure: no converged admissible candidate; not proof of physical infeasibility"
        }
    }
}

fn lot_c_summary(
    scenario: &str,
    from: &str,
    to: &str,
    profile: &str,
    clearance: i128,
    variant: &str,
    route: &kernel::Native3dDiagnostic,
) -> Value {
    let contour_target = route.body_radius_m as f64 * clearance as f64 / 100.0;
    let contour_range =
        (route.maximum_contour_altitude_m - route.minimum_contour_altitude_m).max(0.0);
    let mut constraint_seconds = [0.0_f64; 5];
    for pair in route.samples.windows(2) {
        let sample = &pair[0];
        if !["D4_", "D5_"]
            .iter()
            .any(|prefix| sample.phase.starts_with(prefix))
        {
            continue;
        }
        let elapsed = (pair[1].elapsed_ms - sample.elapsed_ms).max(0) as f64 / 1000.0;
        let index = match sample.speed_constraint {
            "propulsion" => Some(0),
            "curvature" => Some(1),
            "jerk" => Some(2),
            "terminal_braking" | "terminal_conditions" => Some(3),
            _ => Some(4),
        };
        if let Some(index) = index {
            constraint_seconds[index] += elapsed;
        }
    }
    json!({
        "scenario_id":scenario,"from":from,"to":to,"profile_id":profile,"clearance_percent":clearance,"variant":variant,
        "status":"accepted",
        "duration_real_s":route.duration_ms as f64/1000.0,"duration_simulated_s":route.duration_ms as f64/1000.0,"length_m":route.length_m,
        "d1_lift_duration_s":route.departure_lift_duration_ms as f64/1000.0,
        "d2_alignment_duration_s":route.alignment_duration_ms as f64/1000.0,
        "d3_transition_duration_s":route.departure_transition_duration_ms as f64/1000.0,
        "d4_transit_approach_duration_s":(route.duration_ms-route.departure_lift_duration_ms-route.alignment_duration_ms-route.departure_transition_duration_ms) as f64/1000.0,
        "d5_descent_duration_s":phase_duration_s(route,"D5_"),
        "d6_braking_duration_s":phase_duration_s(route,"D6_"),
        "d7_stabilization_duration_s":phase_duration_s(route,"D7_"),
        "d8_final_descent_duration_s":phase_duration_s(route,"D8_"),
        "d4_propulsion_limited_sampled_s":constraint_seconds[0],
        "d4_curvature_limited_sampled_s":constraint_seconds[1],
        "d4_jerk_limited_sampled_s":constraint_seconds[2],
        "d4_terminal_limited_sampled_s":constraint_seconds[3],
        "d4_other_limited_sampled_s":constraint_seconds[4],
        "max_surface_speed_m_s":route.maximum_ground_speed_m_s,"max_acceleration_m_s2":route.maximum_acceleration_m_s2,
        "max_d4_acceleration_m_s2":route.maximum_d4_acceleration_m_s2,
        "max_d4_tangential_acceleration_m_s2":route.maximum_d4_tangential_acceleration_m_s2,
        "max_d4_normal_acceleration_m_s2":route.maximum_d4_normal_acceleration_m_s2,
        "max_jerk_m_s3":route.maximum_jerk_m_s3,"max_d4_jerk_m_s3":route.maximum_d4_jerk_m_s3,
        "max_jerk_elapsed_ms":route.maximum_jerk_elapsed_ms,"max_d4_jerk_elapsed_ms":route.maximum_d4_jerk_elapsed_ms,
        "max_d4_jerk_segment_index":route.maximum_d4_jerk_segment_index,
        "min_signed_longitudinal_speed_m_s":route.minimum_signed_longitudinal_speed_m_s,
        "max_signed_longitudinal_speed_m_s":route.maximum_signed_longitudinal_speed_m_s,
        "intermediate_speed_reductions":route.intermediate_speed_reductions,
        "contour_altitude_min_m":route.minimum_contour_altitude_m,"contour_altitude_max_m":route.maximum_contour_altitude_m,
        "contour_altitude_range_m":contour_range,"requested_contour_altitude_m":contour_target,
        "contour_error_m":route.minimum_contour_altitude_m-contour_target,"braking_start_ms":route.braking_start_ms,
        "braking_duration_s":route.braking_duration_ms as f64/1000.0,"minimum_altitude_m":route.minimum_altitude_m,
        "maximum_altitude_m":route.maximum_altitude_m,"endpoint_error_m":route.endpoint_error_m,
        "max_angular_speed_deg_s":route.maximum_angular_speed_deg_s,"max_angular_acceleration_deg_s2":route.maximum_angular_acceleration_deg_s2,
        "jerk_limit_m_s3":route.jerk_limit_m_s3,
        "effective_tangential_jerk_limit_m_s3":route.effective_tangential_jerk_limit_m_s3,
        "effective_tangential_jerk_limits_by_leg_m_s3":route.effective_tangential_jerk_limits_by_leg_m_s3,
        "tangential_capacity_utilization":route.maximum_d4_tangential_acceleration_m_s2/route.acceleration_limit_m_s2,
        "normal_capacity_utilization":route.maximum_d4_normal_acceleration_m_s2/route.acceleration_limit_m_s2,
        "jerk_capacity_utilization":route.jerk_limit_m_s3.map(|limit|route.maximum_d4_jerk_m_s3/limit),
        "d4_profile":route.d4_profile,
        "D1_D3_unchanged":true
    })
}

fn write_lot_c_summary_csv(path: &Path, rows: &[Value]) -> io::Result<()> {
    let columns = [
        "scenario_id",
        "from",
        "to",
        "profile_id",
        "variant",
        "status",
        "error_code",
        "reason",
        "clearance_percent",
        "duration_real_s",
        "calculation_wall_ms",
        "duration_simulated_s",
        "d1_lift_duration_s",
        "d2_alignment_duration_s",
        "d3_transition_duration_s",
        "d4_transit_approach_duration_s",
        "d5_descent_duration_s",
        "d6_braking_duration_s",
        "d7_stabilization_duration_s",
        "d8_final_descent_duration_s",
        "d4_propulsion_limited_sampled_s",
        "d4_curvature_limited_sampled_s",
        "d4_jerk_limited_sampled_s",
        "d4_terminal_limited_sampled_s",
        "d4_other_limited_sampled_s",
        "length_m",
        "max_surface_speed_m_s",
        "max_acceleration_m_s2",
        "max_d4_acceleration_m_s2",
        "max_d4_tangential_acceleration_m_s2",
        "max_d4_normal_acceleration_m_s2",
        "max_jerk_m_s3",
        "max_d4_jerk_m_s3",
        "max_jerk_elapsed_ms",
        "max_d4_jerk_elapsed_ms",
        "max_d4_jerk_segment_index",
        "intermediate_speed_reductions",
        "min_signed_longitudinal_speed_m_s",
        "max_signed_longitudinal_speed_m_s",
        "contour_altitude_min_m",
        "contour_altitude_max_m",
        "contour_altitude_range_m",
        "requested_contour_altitude_m",
        "contour_error_m",
        "braking_start_ms",
        "braking_duration_s",
        "minimum_altitude_m",
        "maximum_altitude_m",
        "max_angular_speed_deg_s",
        "max_angular_acceleration_deg_s2",
        "jerk_limit_m_s3",
        "effective_tangential_jerk_limit_m_s3",
        "effective_tangential_jerk_limits_by_leg_m_s3",
        "tangential_capacity_utilization",
        "normal_capacity_utilization",
        "jerk_capacity_utilization",
        "d4_profile",
    ];
    let mut output = columns.join(",");
    output.push('\n');
    for row in rows {
        output.push_str(
            &columns
                .iter()
                .map(|column| {
                    let value = &row[*column];
                    let text = match value {
                        Value::String(value) => value.clone(),
                        Value::Null => String::new(),
                        _ => value.to_string(),
                    };
                    csv_cell(&text)
                })
                .collect::<Vec<_>>()
                .join(","),
        );
        output.push('\n');
    }
    fs::write(path, output)
}

fn run_native_clearance_sweep(
    options: &Options,
    starting: server::starting::StartingWorld,
) -> Result<(), Box<dyn std::error::Error>> {
    if starting.time.k != 1 {
        return Err(format!(
            "calibration requires time factor x1, got x{}",
            starting.time.k
        )
        .into());
    }
    let source_commit = std::process::Command::new("git")
        .args([
            "-C",
            options.data.to_str().ok_or("non-UTF8 data path")?,
            "rev-parse",
            "HEAD",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned());
    let departure_ms = options.departure_ms;
    let sample_step_ms = options.sample_step_ms;
    if sample_step_ms <= 0 {
        return Err("sample step must be positive".into());
    }
    let mut summaries = Vec::new();
    let mut details = Vec::new();
    let mut samples_csv = String::from(
        "scenario_id,from,to,profile_id,clearance_percent,elapsed_ms,phase,segment_index,position_x_m,position_y_m,position_z_m,body_fixed_x_m,body_fixed_y_m,body_fixed_z_m,velocity_x_m_s,velocity_y_m_s,velocity_z_m_s,ground_vx_m_s,ground_vy_m_s,ground_vz_m_s,accel_x_m_s2,accel_y_m_s2,accel_z_m_s2,net_acceleration_direction_x,net_acceleration_direction_y,net_acceleration_direction_z,attitude_qx,attitude_qy,attitude_qz,attitude_qw,euler_roll_deg,euler_pitch_deg,euler_yaw_deg,signed_longitudinal_speed_m_s,vertical_speed_m_s,angular_vx_deg_s,angular_vy_deg_s,angular_vz_deg_s,angular_ax_deg_s2,angular_ay_deg_s2,angular_az_deg_s2,ground_heading_deg,lateral_acceleration_m_s2,altitude_m,axis_velocity_error_deg\n",
    );

    for (scenario_id, from_name, to_name) in LOT_B_SCENARIOS {
        let from = named_place(&starting.kernel, from_name)?;
        let to = named_place(&starting.kernel, to_name)?;
        let latitudes = [
            starting
                .layouts
                .latitude_ndeg(from_name)
                .ok_or_else(|| format!("missing latitude for {from_name}"))?,
            starting
                .layouts
                .latitude_ndeg(to_name)
                .ok_or_else(|| format!("missing latitude for {to_name}"))?,
        ];
        let mut kernel = starting.kernel.clone();
        kernel.set_departure_calibration(Some(DepartureCalibration {
            lift_height_m: 30,
            lift_duration_ms: 11_000,
            hover_duration_ms: 0,
        }));
        kernel.set_ground_profile(
            format!("j1-lot-b-{scenario_id}-c15-reference"),
            15,
            GroundKinematicProfile::REFERENCE,
        );
        let c15_reference = kernel
            .navigation_diagnostic_native_3d_with_clearance(
                from,
                to,
                latitudes,
                departure_ms,
                LOT_B_T3_ACCELERATION_MM_S2,
                sample_step_ms,
                0.0,
                0.0,
                30.0,
                15.0,
                15,
                None,
            )
            .map_err(|error| format!("{scenario_id}/C15 reference: {}", error.code()))?;
        let fixed_d3 = c15_reference.departure_transition_direction_xyz_body_fixed;
        let mut reference_d1_d3: Option<Vec<kernel::Native3dSample>> = None;

        // C15 defines the unchanged D1–D3 inputs for this scenario. Other contour values
        // receive that same transition vector; only D4's contour radius is varied.
        for (profile_id, clearance) in CLEARANCE_SWEEP {
            if options
                .clearance_filter
                .is_some_and(|selected| selected != clearance)
            {
                continue;
            }
            kernel.set_ground_profile(
                format!("j1-lot-b-{scenario_id}-{profile_id}"),
                clearance,
                GroundKinematicProfile::REFERENCE,
            );
            let route = if clearance == 15 {
                c15_reference.clone()
            } else {
                kernel
                    .navigation_diagnostic_native_3d_with_clearance(
                        from,
                        to,
                        latitudes,
                        departure_ms,
                        LOT_B_T3_ACCELERATION_MM_S2,
                        sample_step_ms,
                        0.0,
                        0.0,
                        30.0,
                        15.0,
                        clearance,
                        Some(fixed_d3),
                    )
                    .map_err(|error| format!("{scenario_id}/{profile_id}: {}", error.code()))?
            };
            if route.clearance_percent != clearance as i64 {
                return Err(format!(
                    "{scenario_id}/{profile_id}: clearance changed to {}",
                    route.clearance_percent
                )
                .into());
            }
            let d1_d3 = route
                .samples
                .iter()
                .filter(|sample| sample.phase != "D4_xyz_route")
                .cloned()
                .collect::<Vec<_>>();
            if let Some(reference) = &reference_d1_d3 {
                if &d1_d3 != reference {
                    return Err(format!(
                        "{scenario_id}/{profile_id}: D1–D3 changed during contour-only sweep"
                    )
                    .into());
                }
            } else {
                reference_d1_d3 = Some(d1_d3);
            }
            if route.minimum_altitude_m < -1e-9 {
                return Err(format!(
                    "{scenario_id}/{profile_id}: surface excursion {:.9} m",
                    route.minimum_altitude_m
                )
                .into());
            }
            if route.maximum_acceleration_m_s2 > route.acceleration_limit_m_s2 + 1e-4 {
                return Err(
                    format!("{scenario_id}/{profile_id}: acceleration cap exceeded").into(),
                );
            }
            if route.endpoint_error_m.iter().any(|error| *error > 0.01) {
                return Err(
                    format!("{scenario_id}/{profile_id}: endpoint error exceeds 1 cm").into(),
                );
            }
            if scenario_id == "ceres_ahuna"
                && clearance == 15
                && (route.duration_ms as f64 / 1000.0 - 545.4).abs() > 0.3
            {
                return Err(format!(
                    "Cérès→Ahuna C15/T3 duration regression: {:.3}s",
                    route.duration_ms as f64 / 1000.0
                )
                .into());
            }
            let summary = native_route_summary(
                scenario_id,
                from_name,
                to_name,
                profile_id,
                clearance,
                &route,
                &c15_reference,
            );
            summaries.push(summary);
            for sample in &route.samples {
                write_native_sample_csv(
                    &mut samples_csv,
                    scenario_id,
                    from_name,
                    to_name,
                    profile_id,
                    clearance,
                    sample,
                );
            }
            details.push(json!({
                "scenario_id": scenario_id,
                "from": from_name,
                "to": to_name,
                "profile_id": profile_id,
                "requested_clearance_percent": clearance,
                "applied_clearance_percent": route.clearance_percent,
                "fixed_d3_reference_profile": "C15",
                "d1_d3_samples_identical_to_c15": true,
                "diagnostic": route,
            }));
        }
    }
    write_summary_csv(&options.output.join("clearance-summary.csv"), &summaries)?;
    fs::write(options.output.join("clearance-samples.csv"), samples_csv)?;
    write_json(
        &options.output.join("clearance-results.json"),
        &json!({
            "schema": "j1-lot-b-native-xyz-clearance-sweep-v1",
            "source_commit": source_commit,
            "time_factor": starting.time.k,
            "departure_ms": departure_ms,
            "acceleration_cap_mm_s2": LOT_B_T3_ACCELERATION_MM_S2,
            "clearance_profiles_percent": CLEARANCE_SWEEP.map(|(_, value)| value),
            "scenario_count": LOT_B_SCENARIOS.len(),
            "distance_and_braking_margin": "not independently modeled by the native XYZ spline diagnostic",
            "obstacle_geometry": "not available; only spherical body surface is checked",
            "sample_interval_ms": sample_step_ms,
            "surface_validation_interval_ms": 100,
            "surface_numeric_tolerance_m": 1e-9,
            "initial_conditions": {
                "departure_ms": departure_ms,
                "initial_heading_deg": 0.0,
                "waypoint_offset_deg": 0.0,
                "departure_lift_height_m": 30,
                "departure_lift_duration_ms": 11000,
                "departure_transition_duration_ms": 2000,
                "departure_transition_acceleration_limit_m_s2": 2.0,
                "angular_velocity_limit_deg_s": 30.0,
                "angular_acceleration_limit_deg_s2": 15.0,
            },
            "attitude_source": "kernel native XYZ guidance quaternion; Euler values derived from that quaternion for plotting",
            "trajectory_source": "kernel native XYZ spline diagnostic",
            "runs": details,
        }),
    )?;
    println!("J1 Lot B — T3 49.05 m/s², x1, 5 scenarios × 5 clearances");
    println!(
        "scenario,profile,clearance,duration_s,length_km,min_contour_alt_m,max_alt_m,max_speed_m_s,max_accel_m_s2,max_lateral_m_s2,min_longitudinal_m_s"
    );
    for row in &summaries {
        println!(
            "{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
            row["scenario_id"].as_str().unwrap_or(""),
            row["profile_id"].as_str().unwrap_or(""),
            row["clearance_percent"].as_i64().unwrap_or_default(),
            row["duration_real_s"].as_f64().unwrap_or_default(),
            row["length_m"].as_f64().unwrap_or_default() / 1000.0,
            row["minimum_contour_altitude_m"]
                .as_f64()
                .unwrap_or_default(),
            row["maximum_altitude_m"].as_f64().unwrap_or_default(),
            row["max_surface_speed_m_s"].as_f64().unwrap_or_default(),
            row["max_acceleration_m_s2"].as_f64().unwrap_or_default(),
            row["maximum_lateral_acceleration_m_s2"]
                .as_f64()
                .unwrap_or_default(),
            row["min_signed_longitudinal_speed_m_s"]
                .as_f64()
                .unwrap_or_default(),
        );
    }
    println!("Outputs: {}", options.output.display());
    Ok(())
}

fn native_route_summary(
    scenario_id: &str,
    from: &str,
    to: &str,
    profile_id: &str,
    clearance: i128,
    route: &kernel::Native3dDiagnostic,
    c15_reference: &kernel::Native3dDiagnostic,
) -> Value {
    let phases = [
        ("D1_vertical_clearance", route.departure_lift_duration_ms),
        ("D2_heading_alignment", route.alignment_duration_ms),
        (
            "D3_departure_acceleration",
            route.departure_transition_duration_ms,
        ),
        (
            "D4_xyz_route",
            route.duration_ms
                - route.departure_lift_duration_ms
                - route.alignment_duration_ms
                - route.departure_transition_duration_ms,
        ),
    ];
    let c15_length_m = c15_reference.length_m;
    let c15_duration_s = c15_reference.duration_ms as f64 / 1000.0;
    let duration_s = route.duration_ms as f64 / 1000.0;
    let destination_distance_m = geographic_distance_m(
        route.body_radius_m as f64,
        route.departure_latitude_ndeg,
        route.departure_longitude_ndeg,
        route.arrival_latitude_ndeg,
        route.arrival_longitude_ndeg,
    );
    let maximum_axis_velocity_error_deg = route
        .samples
        .iter()
        .filter_map(axis_velocity_error_deg)
        .fold(0.0, f64::max);
    let maximum_d4_axis_velocity_error_deg = route
        .samples
        .iter()
        .filter(|sample| sample.phase == "D4_xyz_route")
        .filter_map(axis_velocity_error_deg)
        .fold(0.0, f64::max);
    let maximum_exported_attitude_step_deg = route
        .samples
        .windows(2)
        .map(|pair| {
            quaternion_step_degrees(
                pair[0].attitude_quaternion_xyzw,
                pair[1].attitude_quaternion_xyzw,
            )
        })
        .fold(0.0, f64::max);
    json!({
        "scenario_id": scenario_id,
        "from": from,
        "to": to,
        "profile_id": profile_id,
        "clearance_percent": clearance,
        "clearance_applied_percent": route.clearance_percent,
        "requested_contour_altitude_m": route.body_radius_m as f64 * clearance as f64 / 100.0,
        "actual_contour_min_altitude_m": route.minimum_contour_altitude_m,
        "contour_shortfall_m": (route.body_radius_m as f64 * clearance as f64 / 100.0 - route.minimum_contour_altitude_m).max(0.0),
        "duration_real_s": duration_s,
        "duration_simulated_s": duration_s,
        "gain_seconds_vs_c15": c15_duration_s - duration_s,
        "gain_percent_vs_c15": (c15_duration_s - duration_s) / c15_duration_s * 100.0,
        "phase_durations_ms": phases.into_iter().collect::<std::collections::BTreeMap<_, _>>(),
        "phase_measurements": native_phase_measurements(route),
        "length_m": route.length_m,
        "destination_geographic_distance_m": destination_distance_m,
        "distance_gain_m_vs_c15": c15_length_m - route.length_m,
        "distance_gain_percent_vs_c15": (c15_length_m - route.length_m) / c15_length_m * 100.0,
        "minimum_altitude_m": route.minimum_altitude_m,
        "maximum_altitude_m": route.maximum_altitude_m,
        "minimum_contour_altitude_m": route.minimum_contour_altitude_m,
        "maximum_contour_altitude_m": route.maximum_contour_altitude_m,
        "max_surface_speed_m_s": route.maximum_ground_speed_m_s,
        "max_vertical_speed_m_s": route.maximum_vertical_speed_m_s,
        "max_signed_longitudinal_speed_m_s": route.maximum_signed_longitudinal_speed_m_s,
        "min_signed_longitudinal_speed_m_s": route.minimum_signed_longitudinal_speed_m_s,
        "max_acceleration_m_s2": route.maximum_acceleration_m_s2,
        "max_lateral_acceleration_m_s2": route.maximum_lateral_acceleration_m_s2,
        "max_angular_speed_deg_s": route.maximum_angular_speed_deg_s,
        "max_angular_acceleration_deg_s2": route.maximum_angular_acceleration_deg_s2,
        "maximum_axis_to_velocity_error_deg": maximum_axis_velocity_error_deg,
        "maximum_d4_axis_to_velocity_error_deg": maximum_d4_axis_velocity_error_deg,
        "maximum_exported_attitude_step_deg": maximum_exported_attitude_step_deg,
        "minimum_surface_clearance_sampled_m": route.minimum_altitude_m,
        "surface_clearance_status": if route.minimum_altitude_m < -1e-9 { "outside_tolerance" } else { "within_1nm_numerical_tolerance" },
        "acceleration_limit_status": if route.maximum_acceleration_m_s2 > route.acceleration_limit_m_s2 + 1e-4 { "exceeded" } else { "within_limit" },
        "endpoint_error_max_m": route.endpoint_error_m.iter().copied().fold(0.0, f64::max),
        "endpoint_error_m": route.endpoint_error_m,
        "d1_d3_reference_direction_body_fixed": route.departure_transition_direction_xyz_body_fixed,
        "duration_scale": route.duration_scale,
        "sampling_ms": route.samples.windows(2).map(|pair| pair[1].elapsed_ms - pair[0].elapsed_ms).min(),
        "braking_margin": null,
        "maneuver_count_amplitude_duration": null,
        "maneuver_limitation": "The kernel diagnostic exports continuous attitude samples but does not label semantic maneuvers; count and event duration are not inferred.",
        "fuel_consumption": null,
        "thrust_direction_limitation": "CSV acceleration direction is normalized net kinematic acceleration, not a separately modeled propulsion command.",
        "limitation": "No separate braking/approach controller or braking margin, hull envelope, terrain or facility obstacle model; D4 is a kernel spline. Surface clearance is checked against the spherical body every 100 ms.",
    })
}

fn native_phase_measurements(route: &kernel::Native3dDiagnostic) -> Value {
    let mut result = serde_json::Map::new();
    for phase in [
        "D1_vertical_clearance",
        "D2_heading_alignment",
        "D3_departure_acceleration",
        "D4_xyz_route",
    ] {
        let samples = route
            .samples
            .iter()
            .filter(|sample| sample.phase == phase)
            .collect::<Vec<_>>();
        let mut distance_sampled_m = 0.0;
        for pair in samples.windows(2) {
            distance_sampled_m += (0..3)
                .map(|axis| (pair[1].position_xyz_m[axis] - pair[0].position_xyz_m[axis]).powi(2))
                .sum::<f64>()
                .sqrt();
        }
        let value = if samples.is_empty() {
            json!({"available": false, "reason": "phase has no exported sample"})
        } else {
            json!({
                "available": true,
                "sample_count": samples.len(),
                "duration_sampled_ms": samples.last().unwrap().elapsed_ms - samples.first().unwrap().elapsed_ms,
                "distance_sampled_m": distance_sampled_m,
                "minimum_altitude_m": samples.iter().map(|sample| sample.altitude_m).fold(f64::INFINITY, f64::min),
                "maximum_altitude_m": samples.iter().map(|sample| sample.altitude_m).fold(f64::NEG_INFINITY, f64::max),
                "maximum_surface_speed_m_s": samples.iter().map(|sample| norm3(sample.ground_velocity_xyz_m_s)).fold(0.0, f64::max),
                "maximum_vertical_speed_m_s": samples.iter().map(|sample| sample.vertical_speed_m_s.abs()).fold(0.0, f64::max),
                "maximum_acceleration_m_s2": samples.iter().map(|sample| norm3(sample.acceleration_xyz_m_s2)).fold(0.0, f64::max),
                "maximum_lateral_acceleration_m_s2": samples.iter().map(|sample| sample.lateral_acceleration_m_s2.abs()).fold(0.0, f64::max),
                "signed_longitudinal_speed_min_m_s": samples.iter().map(|sample| sample.signed_longitudinal_speed_m_s).fold(f64::INFINITY, f64::min),
                "signed_longitudinal_speed_max_m_s": samples.iter().map(|sample| sample.signed_longitudinal_speed_m_s).fold(f64::NEG_INFINITY, f64::max),
                "maximum_angular_speed_deg_s": samples.iter().map(|sample| norm3(sample.angular_velocity_xyz_deg_s)).fold(0.0, f64::max),
                "maximum_angular_acceleration_deg_s2": samples.iter().map(|sample| norm3(sample.angular_acceleration_xyz_deg_s2)).fold(0.0, f64::max),
                "maximum_axis_to_velocity_error_deg": samples.iter().filter_map(|sample| axis_velocity_error_deg(sample)).fold(0.0, f64::max),
            })
        };
        result.insert(phase.to_owned(), value);
    }
    Value::Object(result)
}

fn norm3(values: [f64; 3]) -> f64 {
    values.iter().map(|value| value * value).sum::<f64>().sqrt()
}

fn write_native_sample_csv(
    output: &mut String,
    scenario_id: &str,
    from: &str,
    to: &str,
    profile_id: &str,
    clearance: i128,
    sample: &kernel::Native3dSample,
) {
    let mut fields = vec![
        scenario_id.to_owned(),
        from.to_owned(),
        to.to_owned(),
        profile_id.to_owned(),
        clearance.to_string(),
        sample.elapsed_ms.to_string(),
        sample.phase.to_owned(),
        sample.segment_index.to_string(),
    ];
    for values in [
        sample.position_xyz_m,
        sample.position_body_fixed_xyz_m,
        sample.velocity_xyz_m_s,
        sample.ground_velocity_xyz_m_s,
        sample.acceleration_xyz_m_s2,
        sample.thrust_direction_xyz,
        sample.attitude_quaternion_xyzw[..3]
            .try_into()
            .expect("3 quaternion fields"),
    ] {
        fields.extend(values.map(|value| format!("{value:.12}")));
    }
    fields.push(format!("{:.12}", sample.attitude_quaternion_xyzw[3]));
    let [roll, pitch, yaw] = quaternion_euler_degrees(sample.attitude_quaternion_xyzw);
    fields.extend([roll, pitch, yaw].map(|value| format!("{value:.12}")));
    fields.push(format!("{:.12}", sample.signed_longitudinal_speed_m_s));
    fields.push(format!("{:.12}", sample.vertical_speed_m_s));
    fields.extend(
        sample
            .angular_velocity_xyz_deg_s
            .map(|value| format!("{value:.12}")),
    );
    fields.extend(
        sample
            .angular_acceleration_xyz_deg_s2
            .map(|value| format!("{value:.12}")),
    );
    fields.push(
        sample
            .ground_heading_deg
            .map(|value| format!("{value:.12}"))
            .unwrap_or_default(),
    );
    fields.push(format!("{:.12}", sample.lateral_acceleration_m_s2));
    fields.push(format!("{:.12}", sample.altitude_m));
    fields.push(
        axis_velocity_error_deg(sample)
            .map(|value| format!("{value:.12}"))
            .unwrap_or_default(),
    );
    output.push_str(
        &fields
            .iter()
            .map(|field| csv_cell(field))
            .collect::<Vec<_>>()
            .join(","),
    );
    output.push('\n');
}

fn quaternion_euler_degrees([x, y, z, w]: [f64; 4]) -> [f64; 3] {
    let roll = (2.0 * (w * x + y * z)).atan2(1.0 - 2.0 * (x * x + y * y));
    let pitch = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0).asin();
    let yaw = (2.0 * (w * z + x * y)).atan2(1.0 - 2.0 * (y * y + z * z));
    [roll.to_degrees(), pitch.to_degrees(), yaw.to_degrees()]
}

fn geographic_distance_m(radius_m: f64, lat1: i64, lon1: i64, lat2: i64, lon2: i64) -> f64 {
    const RAD_PER_NDEG: f64 = std::f64::consts::PI / 180_000_000_000.0;
    let (lat1, lon1, lat2, lon2) = (
        lat1 as f64 * RAD_PER_NDEG,
        lon1 as f64 * RAD_PER_NDEG,
        lat2 as f64 * RAD_PER_NDEG,
        lon2 as f64 * RAD_PER_NDEG,
    );
    let first = [lat1.cos() * lon1.cos(), lat1.cos() * lon1.sin(), lat1.sin()];
    let last = [lat2.cos() * lon2.cos(), lat2.cos() * lon2.sin(), lat2.sin()];
    let dot = first
        .iter()
        .zip(last)
        .map(|(a, b)| a * b)
        .sum::<f64>()
        .clamp(-1.0, 1.0);
    radius_m * dot.acos()
}

fn axis_velocity_error_deg(sample: &kernel::Native3dSample) -> Option<f64> {
    let [x, y, z, w] = sample.attitude_quaternion_xyzw;
    let forward = [
        -2.0 * (x * z + y * w),
        2.0 * (x * w - y * z),
        -1.0 + 2.0 * (x * x + y * y),
    ];
    let speed = norm3(sample.ground_velocity_xyz_m_s);
    if speed <= 1e-8 {
        return None;
    }
    let cosine = forward
        .iter()
        .zip(sample.ground_velocity_xyz_m_s)
        .map(|(axis, velocity)| axis * velocity)
        .sum::<f64>()
        / speed;
    Some(cosine.clamp(-1.0, 1.0).acos().to_degrees())
}

fn quaternion_step_degrees(first: [f64; 4], second: [f64; 4]) -> f64 {
    let dot = first
        .iter()
        .zip(second)
        .map(|(a, b)| a * b)
        .sum::<f64>()
        .abs()
        .clamp(0.0, 1.0);
    2.0 * dot.acos().to_degrees()
}

fn csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn write_summary_csv(path: &Path, rows: &[Value]) -> io::Result<()> {
    let columns = [
        "scenario_id",
        "from",
        "to",
        "profile_id",
        "clearance_percent",
        "clearance_applied_percent",
        "requested_contour_altitude_m",
        "actual_contour_min_altitude_m",
        "contour_shortfall_m",
        "duration_real_s",
        "duration_simulated_s",
        "gain_seconds_vs_c15",
        "gain_percent_vs_c15",
        "length_m",
        "destination_geographic_distance_m",
        "distance_gain_m_vs_c15",
        "distance_gain_percent_vs_c15",
        "minimum_altitude_m",
        "maximum_altitude_m",
        "minimum_contour_altitude_m",
        "maximum_contour_altitude_m",
        "max_surface_speed_m_s",
        "max_vertical_speed_m_s",
        "max_signed_longitudinal_speed_m_s",
        "min_signed_longitudinal_speed_m_s",
        "max_acceleration_m_s2",
        "max_lateral_acceleration_m_s2",
        "max_angular_speed_deg_s",
        "max_angular_acceleration_deg_s2",
        "maximum_axis_to_velocity_error_deg",
        "maximum_d4_axis_to_velocity_error_deg",
        "maximum_exported_attitude_step_deg",
        "minimum_surface_clearance_sampled_m",
        "surface_clearance_status",
        "acceleration_limit_status",
        "endpoint_error_max_m",
        "duration_scale",
        "braking_margin",
        "limitation",
    ];
    let mut output = columns.join(",");
    output.push('\n');
    for row in rows {
        output.push_str(
            &columns
                .iter()
                .map(|column| {
                    let value = &row[*column];
                    let text = match value {
                        Value::String(value) => value.clone(),
                        Value::Null => String::new(),
                        _ => value.to_string(),
                    };
                    csv_cell(&text)
                })
                .collect::<Vec<_>>()
                .join(","),
        );
        output.push('\n');
    }
    fs::write(path, output)
}

fn run_interactive(arguments: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let data = option_value(arguments, "--data").unwrap_or_else(|| PathBuf::from("."));
    let starting = server::starting::load(&data).map_err(io::Error::other)?;
    let time_rate = starting.time.k;
    let layouts = starting.layouts;
    let kernel = starting.kernel;
    let stdin = io::stdin();
    let mut output = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let request: Value = match serde_json::from_str(&line) {
            Ok(request) => request,
            Err(error) => {
                write_json_line(
                    &mut output,
                    &json!({"id": null, "ok": false, "error": format!("invalid_json: {error}")}),
                )?;
                continue;
            }
        };
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        if request["op"].as_str() == Some("shutdown") {
            write_json_line(
                &mut output,
                &json!({"id": id, "ok": true, "status": "stopped"}),
            )?;
            break;
        }
        let result = if request["op"].as_str() == Some("catalog") {
            Ok(interactive_catalog(&kernel))
        } else {
            interactive_recalculate(&kernel, &layouts, time_rate, &request)
        };
        match result {
            Ok(value) => {
                write_json_line(&mut output, &json!({"id": id, "ok": true, "result": value}))?
            }
            Err(error) => {
                write_json_line(&mut output, &json!({"id": id, "ok": false, "error": error}))?
            }
        }
    }
    Ok(())
}

fn interactive_catalog(kernel: &Kernel) -> Value {
    let mut places: Vec<Value> = kernel
        .named_places_with_bodies()
        .into_iter()
        .map(|(_, name, body)| json!({"name": name, "body": body}))
        .collect();
    places.sort_by(|left, right| left["name"].as_str().cmp(&right["name"].as_str()));
    places.dedup_by(|left, right| left["name"] == right["name"]);
    json!({"places": places})
}

fn option_value(arguments: &[String], name: &str) -> Option<PathBuf> {
    arguments
        .iter()
        .position(|argument| argument == name)
        .and_then(|index| arguments.get(index + 1))
        .map(PathBuf::from)
}

fn write_json_line(
    output: &mut impl Write,
    value: &Value,
) -> Result<(), Box<dyn std::error::Error>> {
    serde_json::to_writer(&mut *output, value)?;
    writeln!(output)?;
    output.flush()?;
    Ok(())
}

fn interactive_recalculate(
    kernel: &Kernel,
    layouts: &server::place_layouts::PlaceLayouts,
    time_rate: u64,
    request: &Value,
) -> Result<Value, String> {
    if request["op"].as_str() != Some("recalculate") {
        return Err("unsupported_operation".into());
    }
    let from_name = request["from"].as_str().ok_or("missing_from")?;
    let to_name = request["to"].as_str().ok_or("missing_to")?;
    let from = named_place(kernel, from_name).map_err(|error| error.to_string())?;
    let to = named_place(kernel, to_name).map_err(|error| error.to_string())?;
    let departure_ms = integer(&request["departure_ms"], 1_926_840_000);
    let acceleration = integer(&request["acceleration_mm_s2"], 9_810);
    let sample_step = integer(&request["sample_step_ms"], 1_000);
    let profiles = request["profiles"].as_array().ok_or("missing_profiles")?;
    if profiles.len() > 4 {
        return Err("maximum_profiles_is_4".into());
    }
    let mut results = Vec::new();
    let sky_bodies = WorldPort::sky(kernel);
    let docks = WorldPort::docks(kernel);
    let sky_docks: Vec<Value> = docks
        .iter()
        .map(|dock| {
            let mut item = serde_json::to_value(dock).expect("SkyDock is serializable");
            item["latitude_ndeg"] = json!(layouts.latitude_ndeg(&dock.name));
            item
        })
        .collect();
    let ground_dock = |name: &str| {
        docks.iter().any(|dock| {
            dock.name == name
                && dock.stand.as_ref().is_some_and(|stand| {
                    !stand.aligned
                        && sky_bodies.iter().any(|body| {
                            body.body == dock.body
                                && stand.distance_m.abs_diff(body.radius_m) <= 1_000
                        })
                })
        })
    };
    let ground_hop_requested = ground_dock(from_name) && ground_dock(to_name);
    let place_bodies = kernel.named_places_with_bodies();
    let from_body = place_bodies
        .iter()
        .find(|(_, name, _)| name == from_name)
        .map(|(_, _, body)| body.as_str())
        .ok_or("missing_from_body")?;
    let to_body = place_bodies
        .iter()
        .find(|(_, name, _)| name == to_name)
        .map(|(_, _, body)| body.as_str())
        .ok_or("missing_to_body")?;
    let local_3d_requested = request["local_3d"].as_bool().unwrap_or(false);
    let waypoint_offset_deg = request["waypoint_offset_deg"].as_f64().unwrap_or(8.0);
    if local_3d_requested && (!waypoint_offset_deg.is_finite() || waypoint_offset_deg.abs() > 30.0)
    {
        return Err("invalid_native_3d_waypoint_offset".into());
    }
    let latitudes = [
        layouts.latitude_ndeg(from_name),
        layouts.latitude_ndeg(to_name),
    ];
    if local_3d_requested && (from_body != to_body || latitudes.contains(&None)) {
        return Err("local_3d_requires_two_ground_sites_on_one_body".into());
    }
    let mut transit_profiles = Vec::new();
    for selected in profiles {
        let id = selected["id"].as_str().ok_or("profile_missing_id")?;
        let transit_acceleration = integer(&selected["transit_acceleration_mm_s2"], acceleration);
        if transit_acceleration <= 0 {
            return Err("transit_acceleration_must_be_positive".into());
        }
        let transit_profile_id = selected["transit_profile_id"].as_str().unwrap_or("custom");
        transit_profiles.push(json!({
            "trajectory_profile_id": id,
            "transit_profile_id": transit_profile_id,
            "requested_net_acceleration_mm_s2": transit_acceleration,
            "requested_net_acceleration_m_s2": transit_acceleration as f64 / 1000.0,
            "experimental_only": selected.get("transit_acceleration_mm_s2").is_some()
        }));
        let mut run_kernel = kernel.clone();
        if id != "historical-default" {
            let clearance = integer(&selected["clearance_percent"], 25) as i128;
            run_kernel.set_ground_profile(id.to_owned(), clearance, interactive_profile(selected));
            if let Some(departure) = selected.get("departure_calibration") {
                let calibration = DepartureCalibration {
                    lift_height_m: integer(&departure["lift_height_m"], 3),
                    lift_duration_ms: integer(&departure["lift_duration_ms"], 60_000),
                    hover_duration_ms: integer(&departure["hover_duration_ms"], 0),
                };
                if !calibration.valid() {
                    return Err("invalid_departure_calibration".into());
                }
                run_kernel.set_departure_calibration(Some(calibration));
            }
        }
        match run_kernel.navigation_diagnostic(
            from,
            to,
            departure_ms,
            transit_acceleration,
            sample_step,
        ) {
            Ok(diagnostic) => {
                let route_is_hop = diagnostic
                    .route_decisions
                    .first()
                    .is_some_and(|decision| decision.branch == "ground_hop");
                if selected.get("departure_calibration").is_some()
                    && ground_hop_requested
                    && !route_is_hop
                    && !local_3d_requested
                {
                    return Err("departure_calibration_unfeasible: ground_hop_fell_back".into());
                }
                results.push(json!({"profile_id": id, "diagnostic": diagnostic,
                    "departure_calibration": selected.get("departure_calibration"),
                    "departure_calibration_applied": selected.get("departure_calibration").is_some() && route_is_hop,
                    "departure_calibration_limitation": if selected.get("departure_calibration").is_some() && !route_is_hop {
                        Some("route_is_not_a_ground_hop")
                    } else { None }}));
            }
            Err(error) if local_3d_requested && error.code() == "travel_same_body" => {}
            Err(error) => return Err(error.code().to_owned()),
        }
        if local_3d_requested && id != "historical-default" {
            let local = run_kernel
                .navigation_diagnostic_local_3d(
                    from,
                    to,
                    [latitudes[0].unwrap(), latitudes[1].unwrap()],
                    departure_ms,
                    transit_acceleration,
                    sample_step,
                )
                .map_err(|error| format!("local_3d: {}", error.code()))?;
            let template = local.template.clone();
            results.push(json!({"profile_id": format!("{id} · 3D locale"),
                "diagnostic": template, "local_3d": local,
                "departure_calibration_applied": selected.get("departure_calibration").is_some()}));
            for (kind, offset) in [("directe", 0.0), ("point de passage", waypoint_offset_deg)] {
                if kind == "point de passage" && offset == 0.0 {
                    continue;
                }
                let initial_heading = selected
                    .get("initial_heading_relative_deg")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                let angular_velocity_limit = selected
                    .get("angular_velocity_limit_deg_s")
                    .and_then(Value::as_f64)
                    .unwrap_or(30.0);
                let angular_acceleration_limit = selected
                    .get("angular_acceleration_limit_deg_s2")
                    .and_then(Value::as_f64)
                    .unwrap_or(15.0);
                let latitude_pair = [latitudes[0].unwrap(), latitudes[1].unwrap()];
                let reference = run_kernel
                    .navigation_diagnostic_native_3d_with_clearance(
                        from,
                        to,
                        latitude_pair,
                        departure_ms,
                        transit_acceleration,
                        sample_step,
                        offset,
                        initial_heading,
                        angular_velocity_limit,
                        angular_acceleration_limit,
                        15,
                        None,
                    )
                    .map_err(|error| format!("native_3d_reference: {}", error.code()))?;
                let requested_clearance = if id == "historical-default" {
                    25
                } else {
                    integer(&selected["clearance_percent"], 25)
                };
                let native = run_kernel
                    .navigation_diagnostic_native_3d_with_clearance(
                        from,
                        to,
                        latitude_pair,
                        departure_ms,
                        transit_acceleration,
                        sample_step,
                        offset,
                        initial_heading,
                        angular_velocity_limit,
                        angular_acceleration_limit,
                        requested_clearance as i128,
                        Some(reference.departure_transition_direction_xyz_body_fixed),
                    )
                    .map_err(|error| format!("native_3d: {}", error.code()))?;
                if native.clearance_percent != requested_clearance
                    || !native.departure_transition_direction_overridden
                    || native.departure_transition_direction_xyz_body_fixed
                        != reference.departure_transition_direction_xyz_body_fixed
                {
                    return Err("native_3d_clearance_sweep_invariant_failed".into());
                }
                let native_body =
                    json!({"designation": from_body, "radius_m": native.body_radius_m});
                let native_diagnostic = json!({"body": native_body,
                    "departure_ms": departure_ms, "duration_ms": native.duration_ms,
                    "samples": [], "segments": []});
                let phase_durations_ms = json!({
                    "D1_vertical_clearance": native.departure_lift_duration_ms,
                    "D2_heading_alignment": native.alignment_duration_ms,
                    "D3_departure_acceleration": native.departure_transition_duration_ms,
                    "D4_xyz_route": native.duration_ms - native.departure_lift_duration_ms
                        - native.alignment_duration_ms - native.departure_transition_duration_ms
                });
                results.push(json!({"profile_id": format!("{id} · {transit_profile_id} · XYZ natif {kind} · C{requested_clearance:02}"),
                    "diagnostic": native_diagnostic, "local_3d": native,
                    "d4_variant": "historical",
                    "transit_profile_id": transit_profile_id,
                    "transit_acceleration_mm_s2": transit_acceleration,
                    "requested_clearance_percent": requested_clearance,
                    "reference_clearance_percent_for_D1_D3": 15,
                    "phase_durations_ms": phase_durations_ms,
                    "departure_calibration_applied": selected.get("departure_calibration").is_some()}));
                let corrected = run_kernel
                    .navigation_diagnostic_native_3d_corrected_with_clearance(
                        from,
                        to,
                        latitude_pair,
                        departure_ms,
                        transit_acceleration,
                        sample_step,
                        offset,
                        initial_heading,
                        angular_velocity_limit,
                        angular_acceleration_limit,
                        requested_clearance as i128,
                        Some(reference.departure_transition_direction_xyz_body_fixed),
                    )
                    .map_err(|error| format!("native_3d_corrected: {}", error.code()))?;
                if corrected.clearance_percent != requested_clearance
                    || corrected.departure_transition_direction_xyz_body_fixed
                        != reference.departure_transition_direction_xyz_body_fixed
                {
                    return Err("native_3d_corrected_invariant_failed".into());
                }
                let corrected_body =
                    json!({"designation": from_body, "radius_m": corrected.body_radius_m});
                let corrected_diagnostic = json!({"body": corrected_body,
                    "departure_ms": departure_ms, "duration_ms": corrected.duration_ms,
                    "samples": [], "segments": []});
                let corrected_phase_durations_ms = json!({
                    "D1_vertical_clearance": corrected.departure_lift_duration_ms,
                    "D2_heading_alignment": corrected.alignment_duration_ms,
                    "D3_departure_acceleration": corrected.departure_transition_duration_ms,
                    "D4_xyz_route": corrected.duration_ms - corrected.departure_lift_duration_ms
                        - corrected.alignment_duration_ms - corrected.departure_transition_duration_ms
                });
                results.push(json!({"profile_id": format!("{id} · {transit_profile_id} · XYZ corrigé D4 {kind} · C{requested_clearance:02}"),
                    "diagnostic": corrected_diagnostic, "local_3d": corrected,
                    "d4_variant": "curvature_limited_speed_plan",
                    "transit_profile_id": transit_profile_id,
                    "transit_acceleration_mm_s2": transit_acceleration,
                    "requested_clearance_percent": requested_clearance,
                    "reference_clearance_percent_for_D1_D3": 15,
                    "phase_durations_ms": corrected_phase_durations_ms,
                    "departure_calibration_applied": selected.get("departure_calibration").is_some()}));
            }
        }
    }
    Ok(json!({
        "from": from_name,
        "to": to_name,
        "departure_ms": departure_ms,
        "acceleration_mm_s2": acceleration,
        "transit_profiles": transit_profiles,
        "from_body": from_body,
        "to_body": to_body,
        "sky": {"bodies": sky_bodies, "docks": sky_docks, "time_rate": time_rate},
        "profiles": results,
    }))
}

fn integer(value: &Value, fallback: i64) -> i64 {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
        .unwrap_or(fallback)
}

fn interactive_profile(selected: &Value) -> GroundKinematicProfile {
    let reference = GroundKinematicProfile::REFERENCE;
    let number = |name: &str, fallback: i128| -> i128 {
        selected[name]
            .as_i64()
            .map(i128::from)
            .or_else(|| selected[name].as_str().and_then(|text| text.parse().ok()))
            .unwrap_or(fallback)
    };
    GroundKinematicProfile {
        rise_duration_ms: number("rise_duration_ms", reference.rise_duration_ms.into()) as i64,
        departure_climb_ratio: number("departure_climb_ratio", reference.departure_climb_ratio),
        arrival_descent_ratio: number("arrival_descent_ratio", reference.arrival_descent_ratio),
        held_thrust_tenths: number("held_thrust_tenths", reference.held_thrust_tenths),
        fold_share: number("fold_share", reference.fold_share.into()) as i64,
        longest_fold_ms: number("longest_fold_ms", reference.longest_fold_ms.into()) as i64,
        braking_distance_nm: number("braking_distance_nm", reference.braking_distance_nm),
        final_distance_nm: number("final_distance_nm", reference.final_distance_nm),
        final_entry_speed_um_s: number("final_entry_speed_um_s", reference.final_entry_speed_um_s),
        final_step_count: number("final_step_count", reference.final_step_count),
    }
}

impl Options {
    fn parse<I>(args: I) -> Result<Self, Box<dyn std::error::Error>>
    where
        I: Iterator<Item = String>,
    {
        let args: Vec<String> = args.collect();
        let mut index = 0;
        let mut options = Self {
            data: PathBuf::from("."),
            captures: PathBuf::from(DEFAULT_CAPTURE_ROOT),
            output: PathBuf::from(DEFAULT_OUTPUT),
            from: DEFAULT_FROM.to_owned(),
            to: DEFAULT_TO.to_owned(),
            departure_ms: DEFAULT_DEPARTURE_MS,
            acceleration_mm_s2: DEFAULT_ACCELERATION_MM_S2,
            sample_step_ms: 1_000,
            native_clearance_sweep: false,
            native_d4_comparison: false,
            native_d4_lot_d: false,
            scenario_filter: None,
            clearance_filter: None,
        };
        while index < args.len() {
            let arg = &args[index];
            index += 1;
            let value = |name: &str, index: &mut usize| -> Result<String, String> {
                let value = args
                    .get(*index)
                    .cloned()
                    .ok_or_else(|| format!("{name}: option requires a value"))?;
                *index += 1;
                Ok(value)
            };
            match arg.as_str() {
                "--data" => options.data = PathBuf::from(value("--data", &mut index)?),
                "--captures" => options.captures = PathBuf::from(value("--captures", &mut index)?),
                "--output" => options.output = PathBuf::from(value("--output", &mut index)?),
                "--from" => options.from = value("--from", &mut index)?,
                "--to" => options.to = value("--to", &mut index)?,
                "--departure-ms" => {
                    options.departure_ms = value("--departure-ms", &mut index)?.parse()?
                }
                "--acceleration-mm-s2" => {
                    options.acceleration_mm_s2 =
                        value("--acceleration-mm-s2", &mut index)?.parse()?
                }
                "--sample-step-ms" => {
                    options.sample_step_ms = value("--sample-step-ms", &mut index)?.parse()?
                }
                "--native-clearance-sweep" => options.native_clearance_sweep = true,
                "--native-d4-comparison" => options.native_d4_comparison = true,
                "--native-d4-lot-d" => options.native_d4_lot_d = true,
                "--clearance-percent" => {
                    let clearance = value("--clearance-percent", &mut index)?.parse::<i128>()?;
                    if !CLEARANCE_SWEEP.iter().any(|(_, v)| *v == clearance) {
                        return Err("unsupported clearance in comparison sweep".into());
                    }
                    options.clearance_filter = Some(clearance);
                }
                "--scenario" => options.scenario_filter = Some(value("--scenario", &mut index)?),
                "--help" => {
                    println!(
                        "--native-clearance-sweep | --native-d4-comparison | --native-d4-lot-d --data DIR --captures DIR --output DIR --departure-ms MS --acceleration-mm-s2 MM/S2 --sample-step-ms MS"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown option {other}").into()),
            }
        }
        Ok(options)
    }
}

fn named_place(kernel: &Kernel, wanted: &str) -> Result<EntityId, Box<dyn std::error::Error>> {
    kernel
        .named_places()
        .into_iter()
        .find(|(_, name)| name == wanted)
        .map(|(id, _)| id)
        .ok_or_else(|| format!("named place not found: {wanted}").into())
}

fn profile(
    template: &Option<serde_json::Map<String, Value>>,
    id: &str,
    clearance: i128,
) -> Result<(i128, GroundKinematicProfile), Box<dyn std::error::Error>> {
    let number = |name: &str, fallback: i128| -> i128 {
        template
            .as_ref()
            .and_then(|object| object.get(name))
            .and_then(|value| {
                value
                    .as_i64()
                    .map(i128::from)
                    .or_else(|| value.as_f64().map(|n| n as i128))
            })
            .or_else(|| {
                template
                    .as_ref()
                    .and_then(|object| object.get(name))
                    .and_then(|value| value.as_str())
                    .and_then(|text| text.parse::<i128>().ok())
            })
            .unwrap_or(fallback)
    };
    let _ = id;
    Ok((
        clearance,
        GroundKinematicProfile {
            rise_duration_ms: number("rise_duration_ms", 60_000) as i64,
            departure_climb_ratio: number("departure_climb_ratio", 2),
            arrival_descent_ratio: number("arrival_descent_ratio", 3),
            held_thrust_tenths: number("held_thrust_tenths", 9),
            fold_share: number("fold_share", 40) as i64,
            longest_fold_ms: number("longest_fold_ms", 168_000) as i64,
            braking_distance_nm: number("braking_distance_nm", 0),
            final_distance_nm: number("final_distance_nm", 100_000_000_000),
            final_entry_speed_um_s: number("final_entry_speed_um_s", 3_800_000),
            final_step_count: number("final_step_count", 32),
        },
    ))
}

fn inventory(root: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    let mut rows = Vec::new();
    if !root.is_dir() {
        return Ok(Value::Array(rows));
    }
    for entry in fs::read_dir(root)? {
        let directory = entry?.path();
        let metadata_path = directory.join("metadata.json");
        if !metadata_path.is_file() {
            continue;
        }
        let metadata: Value = serde_json::from_reader(File::open(&metadata_path)?)?;
        let result = read_json(&directory.join("result.json"));
        let csv = directory.join("capture.csv");
        let partial_csv = directory.join("samples.partial.csv");
        let csv_path = if csv.is_file() { csv } else { partial_csv };
        let sample_count = csv_path
            .is_file()
            .then(|| fs::read_to_string(csv_path).ok())
            .flatten()
            .map(|text| text.lines().skip(1).count());
        let flight = &metadata["flight_at_departure"];
        rows.push(json!({
            "run_id": metadata["run_id"],
            "directory": directory,
            "from": flight["from"],
            "to": flight["to"],
            "profile_id": flight["ground_profile_id"],
            "profile_snapshot": metadata["profile_snapshot"],
            "departure_ms": flight["departure_ms"],
            "arrival_ms": flight["arrival_ms"],
            "result": result,
            "sample_count_from_csv": sample_count,
            "complete": directory.join("capture.csv").is_file() && directory.join("result.json").is_file(),
        }));
    }
    rows.sort_by(|left, right| left["run_id"].as_str().cmp(&right["run_id"].as_str()));
    Ok(Value::Array(rows))
}

fn read_json(path: &Path) -> Value {
    File::open(path)
        .ok()
        .and_then(|file| serde_json::from_reader(file).ok())
        .unwrap_or(Value::Null)
}

fn capture_diagnostics(inventory: &Value) -> Result<Value, Box<dyn std::error::Error>> {
    let mut rows = Vec::new();
    for row in inventory.as_array().into_iter().flatten() {
        if row["from"].as_str() != Some(DEFAULT_FROM) || row["to"].as_str() != Some(DEFAULT_TO) {
            continue;
        }
        let Some(directory) = row["directory"].as_str() else {
            continue;
        };
        let capture = read_json(&Path::new(directory).join("capture.json"));
        let samples = capture["samples"].as_array().cloned().unwrap_or_default();
        let negative = samples
            .iter()
            .filter_map(|sample| {
                sample["altitude_m"]
                    .as_f64()
                    .map(|altitude| (sample, altitude))
            })
            .filter(|(_, altitude)| *altitude < 0.0)
            .min_by(|(_, left), (_, right)| left.total_cmp(right));
        let first_negative = samples.iter().find_map(|sample| {
            sample["altitude_m"]
                .as_f64()
                .filter(|altitude| *altitude < 0.0)
                .map(|altitude| {
                    json!({
                        "sequence": sample["sequence"],
                        "simulation_ms": sample["simulation_ms"],
                        "altitude_m": altitude,
                        "projection_x_m": sample["projection_x_m"],
                        "projection_y_m": sample["projection_y_m"],
                        "segment_index": sample["segment_index"]
                    })
                })
        });
        rows.push(json!({
            "run_id": row["run_id"],
            "profile_id": row["profile_id"],
            "samples": samples.len(),
            "minimum_observed_altitude_m": negative.map(|(_, altitude)| altitude),
            "first_negative": first_negative,
            "comparison_basis": "Godot capture altitude_m versus kernel recalculation diagnostics"
        }));
    }
    Ok(Value::Array(rows))
}

fn first_incoherence(diagnostic: &NavigationDiagnostic) -> Option<Value> {
    let body = diagnostic.body.as_ref()?;
    diagnostic
        .stages
        .iter()
        .find(|stage| stage.altitude_m.is_some_and(|altitude| altitude < -1))
        .map(|stage| {
            json!({
                "stage": stage.name,
                "elapsed_ms": stage.elapsed_ms,
                "altitude_m": stage.altitude_m,
                "body_radius_m": body.radius_m,
                "basis": "kernel diagnostic route sample"
            })
        })
}

fn write_diagnostic(
    output: &Path,
    id: &str,
    diagnostic: &NavigationDiagnostic,
) -> Result<(), Box<dyn std::error::Error>> {
    write_json(&output.join(format!("{id}.json")), diagnostic)?;
    let mut file = File::create(output.join(format!("{id}-samples.csv")))?;
    writeln!(
        file,
        "elapsed_ms,position_x_m,position_y_m,velocity_x_mm_s,velocity_y_mm_s,altitude_m,segment_index"
    )?;
    for sample in &diagnostic.samples {
        writeln!(
            file,
            "{},{},{},{},{},{},{}",
            sample.elapsed_ms,
            sample.position_x_m,
            sample.position_y_m,
            sample.velocity_x_mm_s,
            sample.velocity_y_mm_s,
            sample.altitude_m.map_or(String::new(), |v| v.to_string()),
            sample.segment_index
        )?;
    }
    Ok(())
}

/// Projects the kernel's local inertial samples into the rotating body frame for comparison.
/// This is a calibrator-side transform; it does not feed back into the kernel or the client.
fn write_surface_projection(
    data: &Path,
    output: &Path,
    id: &str,
    diagnostic: &NavigationDiagnostic,
) -> Result<(), Box<dyn std::error::Error>> {
    let catalogue: Value =
        serde_json::from_reader(File::open(data.join("data/catalogue/corps.json"))?)?;
    let Some(body) = diagnostic.body.as_ref() else {
        return Ok(());
    };
    let Some(record) = catalogue.as_array().and_then(|rows| {
        rows.iter()
            .find(|row| row["designation"].as_str() == Some(body.designation.as_str()))
    }) else {
        return Ok(());
    };
    let initial_ndeg = record["rotation_initial"].as_f64().unwrap_or(0.0);
    let rate_ndeg_day = record["rotation_par_jour"].as_f64().unwrap_or(0.0);
    let ndeg_to_rad = std::f64::consts::PI / 180_000_000_000.0;
    let mut file = File::create(output.join(format!("{id}-surface.csv")))?;
    writeln!(
        file,
        "elapsed_ms,inertial_x_m,inertial_y_m,surface_x_m,surface_y_m,inertial_vx_m_s,inertial_vy_m_s,surface_vx_m_s,surface_vy_m_s"
    )?;
    for sample in &diagnostic.samples {
        let theta = (initial_ndeg
            + rate_ndeg_day * diagnostic.departure_ms as f64 / 86_400_000.0
            + rate_ndeg_day * sample.elapsed_ms as f64 / 86_400_000.0)
            * ndeg_to_rad;
        let (sin, cos) = theta.sin_cos();
        let x = sample.position_x_m as f64;
        let y = sample.position_y_m as f64;
        let surface_x = cos * x + sin * y;
        let surface_y = -sin * x + cos * y;
        let vx = sample.velocity_x_mm_s as f64 / 1000.0;
        let vy = sample.velocity_y_mm_s as f64 / 1000.0;
        let omega = rate_ndeg_day * ndeg_to_rad / 86_400.0;
        let relative_x = vx + omega * y;
        let relative_y = vy - omega * x;
        let surface_vx = cos * relative_x + sin * relative_y;
        let surface_vy = -sin * relative_x + cos * relative_y;
        writeln!(
            file,
            "{},{},{},{},{},{},{},{},{}",
            sample.elapsed_ms, x, y, surface_x, surface_y, vx, vy, surface_vx, surface_vy
        )?;
    }
    Ok(())
}

fn indicators(id: &str, diagnostic: &NavigationDiagnostic) -> Value {
    let length_m = diagnostic
        .samples
        .windows(2)
        .map(|pair| {
            let dx = (pair[1].position_x_m - pair[0].position_x_m) as f64;
            let dy = (pair[1].position_y_m - pair[0].position_y_m) as f64;
            (dx * dx + dy * dy).sqrt()
        })
        .sum::<f64>();
    let speed = |sample: &kernel::NavigationDiagnosticSample| {
        let vx = sample.velocity_x_mm_s as f64 / 1000.0;
        let vy = sample.velocity_y_mm_s as f64 / 1000.0;
        (vx * vx + vy * vy).sqrt()
    };
    let altitude_values: Vec<i64> = diagnostic
        .samples
        .iter()
        .filter_map(|sample| sample.altitude_m)
        .collect();
    let near_surface_ms = |threshold: i64| {
        diagnostic
            .samples
            .windows(2)
            .filter_map(|pair| {
                pair[0]
                    .altitude_m
                    .filter(|altitude| *altitude <= threshold)
                    .map(|_| pair[1].elapsed_ms - pair[0].elapsed_ms)
            })
            .sum::<i64>()
    };
    let acceleration_max_m_s2 = diagnostic
        .segments
        .iter()
        .map(|segment| {
            let x = segment.thrust_x_nm_s2 as f64 / 1.0e9;
            let y = segment.thrust_y_nm_s2 as f64 / 1.0e9;
            (x * x + y * y).sqrt()
        })
        .fold(0.0, f64::max);
    let min_altitude = altitude_values.iter().copied().min();
    json!({
        "profile_id": id,
        "duration_simulated_ms": diagnostic.duration_ms,
        "braking_elapsed_ms": diagnostic.braking_elapsed_ms,
        "trajectory_length_m": length_m,
        "altitude_min_m": min_altitude,
        "altitude_max_m": altitude_values.iter().copied().max(),
        "speed_max_m_s": diagnostic.samples.iter().map(speed).fold(0.0, f64::max),
        "speed_terminal_m_s": diagnostic.samples.last().map(speed),
        "acceleration_max_m_s2": acceleration_max_m_s2,
        "physical_segments": diagnostic.segments.len(),
        "under_100m_simulated_ms": near_surface_ms(100),
        "under_1km_simulated_ms": near_surface_ms(1_000),
        "under_5km_simulated_ms": near_surface_ms(5_000),
        "under_10km_simulated_ms": near_surface_ms(10_000),
        "under_5pct_radius_simulated_ms": diagnostic.body.as_ref().map(|body| near_surface_ms(body.radius_m / 20)),
        "under_10pct_radius_simulated_ms": diagnostic.body.as_ref().map(|body| near_surface_ms(body.radius_m / 10)),
        "altitude_classification": if min_altitude.is_some_and(|altitude| altitude < -1) { "outside_tolerance" } else if min_altitude.is_some_and(|altitude| altitude < 0) { "quantized_or_numeric" } else { "non_negative" },
        "source": "kernel_navigation_diagnostic"
    })
}

fn append_indicator(output: &Path, indicator: &Value) -> Result<(), Box<dyn std::error::Error>> {
    let path = output.join("indicators.jsonl");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{}", serde_json::to_string(indicator)?)?;
    Ok(())
}

fn consolidate_indicators(output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let path = output.join("indicators.jsonl");
    let rows = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .collect::<Vec<_>>();
    write_json(&output.join("indicators.json"), &Value::Array(rows.clone()))?;
    let mut file = File::create(output.join("indicators.csv"))?;
    writeln!(
        file,
        "profile_id,duration_simulated_ms,braking_elapsed_ms,trajectory_length_m,altitude_min_m,altitude_max_m,speed_max_m_s,speed_terminal_m_s,acceleration_max_m_s2,physical_segments,under_100m_simulated_ms,under_1km_simulated_ms,under_5km_simulated_ms,under_10km_simulated_ms,under_5pct_radius_simulated_ms,under_10pct_radius_simulated_ms,altitude_classification"
    )?;
    for row in rows {
        let fields = [
            "profile_id",
            "duration_simulated_ms",
            "braking_elapsed_ms",
            "trajectory_length_m",
            "altitude_min_m",
            "altitude_max_m",
            "speed_max_m_s",
            "speed_terminal_m_s",
            "acceleration_max_m_s2",
            "physical_segments",
            "under_100m_simulated_ms",
            "under_1km_simulated_ms",
            "under_5km_simulated_ms",
            "under_10km_simulated_ms",
            "under_5pct_radius_simulated_ms",
            "under_10pct_radius_simulated_ms",
            "altitude_classification",
        ];
        writeln!(
            file,
            "{}",
            fields
                .iter()
                .map(|field| row[*field].to_string().trim_matches('"').to_owned())
                .collect::<Vec<_>>()
                .join(",")
        )?;
    }
    Ok(())
}

fn write_json(
    path: &Path,
    value: &impl serde::Serialize,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create(path)?;
    serde_json::to_writer_pretty(&mut file, value)?;
    writeln!(file)?;
    Ok(())
}

fn write_readme(
    options: &Options,
    inventory: &Value,
    from: &EntityId,
    to: &EntityId,
    capture_diagnostics: &Value,
) -> Result<(), Box<dyn std::error::Error>> {
    let text = format!(
        "# J5.2/J5.3 — calibrateur autonome\n\n- Captures importées : {}\n- Scénario : {} → {}\n- Accélération : {} mm/s²\n- Pas d'échantillonnage noyau : {} ms\n- Référentiel de calcul : positions et vitesses 2D du noyau, sans transformation Godot\n- Les altitudes recalculées sont arrondies au mètre par l'API publique ; un −1 m initial peut donc être un effet de quantification et n'est pas assimilé à l'anomalie −102 km.\n- Une incohérence est signalée ici seulement sous −1 m ; les mesures brutes restent disponibles.\n- Les valeurs négatives d'altitude sont rapportées, jamais corrigées.\n- Les captures d'origine ne sont ni modifiées ni copiées dans ce répertoire.\n- Les indicateurs J5.3 sont exportés dans `indicators.json`, `indicators.csv` et `indicators.jsonl`.\n- Diagnostic Occator → Ahuna : {} capture(s) analysée(s), détails dans `capture-diagnostics.json`.\n",
        inventory.as_array().map_or(0, Vec::len),
        options.from,
        options.to,
        options.acceleration_mm_s2,
        options.sample_step_ms,
        capture_diagnostics.as_array().map_or(0, Vec::len)
    );
    fs::write(options.output.join("README.md"), text)?;
    let _ = (from, to);
    Ok(())
}

#[cfg(test)]
mod departure_tests {
    use super::*;

    #[test]
    fn local_departure_calibration_changes_physical_segments_without_changing_reference() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let starting = server::starting::load(&root).expect("starting catalogue");
        let kernel = starting.kernel;
        let from = named_place(&kernel, "Base de Baïkonour").expect("departure");
        let to = named_place(&kernel, "Base de Kourou").expect("destination");
        let calculate = |candidate: Option<DepartureCalibration>| {
            let mut clone = kernel.clone();
            clone.set_departure_calibration(candidate);
            clone
                .navigation_diagnostic(from, to, 1_252_380_000, 9_810, 1_000)
                .expect("physically feasible route")
        };
        let historical = calculate(None);
        let explicit_reference = calculate(Some(DepartureCalibration {
            lift_height_m: 3,
            lift_duration_ms: 60_000,
            hover_duration_ms: 0,
        }));
        assert_eq!(historical.segments, explicit_reference.segments);
        let experiment = calculate(Some(DepartureCalibration {
            lift_height_m: 12,
            lift_duration_ms: 60_000,
            hover_duration_ms: 120_000,
        }));
        assert_ne!(historical.segments, experiment.segments);
        assert!((119_000..121_000).contains(&(experiment.duration_ms - historical.duration_ms)));
        assert!(
            experiment.samples.iter().any(|sample| {
                sample.elapsed_ms == 60_000 && sample.altitude_m.unwrap_or(0) >= 10
            })
        );
        assert!(experiment.samples.iter().any(|sample| {
            sample.elapsed_ms == 180_000 && sample.altitude_m.unwrap_or(0) >= 10
        }));

        let station_request = json!({
            "op": "recalculate", "from": "Base de Kourou",
            "to": "Station capitale de Kourou", "profiles": [
                {"id": "historical-default"},
                {"id": "departure-experiment", "clearance_percent": 25,
                 "departure_calibration": {"lift_height_m": 12,
                    "lift_duration_ms": 60000, "hover_duration_ms": 120000}}
            ]
        });
        let station = interactive_recalculate(
            &kernel,
            &starting.layouts,
            starting.time.k,
            &station_request,
        )
        .expect("non-hop routes remain available for comparison");
        assert_eq!(
            station["profiles"][1]["departure_calibration_applied"],
            false
        );
        assert_eq!(
            station["profiles"][1]["departure_calibration_limitation"],
            "route_is_not_a_ground_hop"
        );
        assert_eq!(
            station["profiles"][0]["diagnostic"]["segments"],
            station["profiles"][1]["diagnostic"]["segments"]
        );
    }
}

#[cfg(test)]
mod local_3d_tests {
    use super::*;

    #[test]
    fn ceres_ahuna_native_xyz_transit_acceleration_profile_sweep() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let starting = server::starting::load(&root).expect("starting catalogue");
        let mut kernel = starting.kernel;
        kernel.set_ground_profile(
            "j1-lot-b-ceres-ahuna".to_owned(),
            15,
            GroundKinematicProfile::REFERENCE,
        );
        let from_name = "Colonie de Cérès";
        let to_name = "Colonie d'Ahuna";
        let from = named_place(&kernel, from_name).expect("Ceres source");
        let to = named_place(&kernel, to_name).expect("Ahuna destination");
        let latitudes = [
            starting
                .layouts
                .latitude_ndeg(from_name)
                .expect("Ceres latitude"),
            starting
                .layouts
                .latitude_ndeg(to_name)
                .expect("Ahuna latitude"),
        ];
        let profiles = [
            ("T1", 9_810),
            ("T2", 19_620),
            ("T3", 49_050),
            ("T4", 98_100),
            ("T5", 196_200),
        ];
        let mut previous_duration_ms = i64::MAX;
        for (profile, acceleration_mm_s2) in profiles {
            let route = kernel
                .navigation_diagnostic_native_3d(
                    from,
                    to,
                    latitudes,
                    1_926_840_000,
                    acceleration_mm_s2,
                    1_000,
                    0.0,
                    0.0,
                    30.0,
                    15.0,
                )
                .expect("Ceres → Ahuna native XYZ route");
            assert!(
                route.duration_ms < previous_duration_ms,
                "{profile} did not shorten the route relative to the preceding lower-cap profile"
            );
            assert!(route.endpoint_error_m.iter().all(|error| *error < 0.01));
            assert!(route.minimum_altitude_m >= -1e-6);
            assert!(route.maximum_acceleration_m_s2 <= acceleration_mm_s2 as f64 / 1000.0 + 1e-4);
            assert!((1.95..=2.001).contains(&route.maximum_initial_departure_acceleration_m_s2));
            println!(
                "{profile},acceleration_cap_m_s2={:.2},duration_real_simulated_s={:.3},d4_route_s={:.3},length_km={:.3},max_speed_m_s={:.3},max_acceleration_m_s2={:.3},min_altitude_m={:.9}",
                acceleration_mm_s2 as f64 / 1000.0,
                route.duration_ms as f64 / 1000.0,
                (route.duration_ms
                    - route.departure_lift_duration_ms
                    - route.alignment_duration_ms
                    - route.departure_transition_duration_ms) as f64
                    / 1000.0,
                route.length_m / 1000.0,
                route.maximum_ground_speed_m_s,
                route.maximum_acceleration_m_s2,
                route.minimum_altitude_m
            );
            previous_duration_ms = route.duration_ms;
        }
    }

    #[test]
    fn native_xyz_catalogue_routes_turn_and_detour_physically() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let starting = server::starting::load(&root).expect("starting catalogue");
        let kernel = starting.kernel;
        for (from, to) in [
            ("Base de Baïkonour", "Base de Kourou"),
            ("Colonie de Shackleton", "Colonie de Malapert"),
        ] {
            let source = named_place(&kernel, from).expect("source");
            let destination = named_place(&kernel, to).expect("destination");
            let latitude = [
                starting
                    .layouts
                    .latitude_ndeg(from)
                    .expect("source latitude"),
                starting
                    .layouts
                    .latitude_ndeg(to)
                    .expect("destination latitude"),
            ];
            let direct = kernel
                .navigation_diagnostic_native_3d(
                    source,
                    destination,
                    latitude,
                    1_926_840_000,
                    9_810,
                    1_000,
                    0.0,
                    0.0,
                    30.0,
                    15.0,
                )
                .expect("native direct");
            let via = kernel
                .navigation_diagnostic_native_3d(
                    source,
                    destination,
                    latitude,
                    1_926_840_000,
                    9_810,
                    1_000,
                    8.0,
                    0.0,
                    30.0,
                    15.0,
                )
                .expect("native via waypoint");
            for route in [&direct, &via] {
                assert!(route.endpoint_error_m.iter().all(|error| *error < 0.01));
                assert!(
                    route.minimum_altitude_m >= -1e-6,
                    "{}",
                    route.minimum_altitude_m
                );
                assert!(route.maximum_acceleration_m_s2 <= route.acceleration_limit_m_s2 + 1e-4);
                assert!(route.samples.len() > 100);
                assert!(
                    route
                        .samples
                        .iter()
                        .all(|sample| sample.position_xyz_m.iter().all(|v| v.is_finite()))
                );
                let lift = route
                    .samples
                    .iter()
                    .find(|sample| sample.elapsed_ms == 11_000)
                    .expect("D1 lift completion sample");
                assert!(
                    (lift.altitude_m - 30.0).abs() < 1e-6,
                    "D1 must reach the configured 30 m at 11 s: {}",
                    lift.altitude_m
                );
                assert!(
                    lift.ground_velocity_xyz_m_s
                        .iter()
                        .all(|value| value.abs() < 1e-7),
                    "D1 must end at rest relative to the dock: {:?}",
                    lift.ground_velocity_xyz_m_s
                );
                let initial = &route.samples[0];
                assert!(
                    initial
                        .ground_velocity_xyz_m_s
                        .iter()
                        .all(|value| value.abs() < 1e-9),
                    "D1 must start at rest relative to the dock"
                );
                assert!(
                    route
                        .samples
                        .iter()
                        .take_while(|sample| sample.elapsed_ms <= 11_000)
                        .map(|sample| sample
                            .ground_velocity_xyz_m_s
                            .iter()
                            .map(|value| value * value)
                            .sum::<f64>()
                            .sqrt())
                        .fold(0.0, f64::max)
                        <= 5.0 + 1e-6,
                    "D1 vertical speed must stay within 5 m/s"
                );
            }
            assert!(direct.maximum_cross_track_m < 0.01);
            assert!(via.maximum_cross_track_m > via.body_radius_m as f64 * 0.01);
            assert!(via.maximum_lateral_acceleration_m_s2 > 0.01);
            let middle = &via.samples[via.samples.len() / 2];
            let ground_speed = middle
                .ground_velocity_xyz_m_s
                .iter()
                .map(|v| v * v)
                .sum::<f64>()
                .sqrt();
            assert!(ground_speed > 1.0, "waypoint must not be a stop");
            let headings: Vec<_> = [
                via.samples.len() / 5,
                via.samples.len() / 2,
                via.samples.len() * 4 / 5,
            ]
            .into_iter()
            .map(|index| via.samples[index].ground_heading_deg.unwrap_or(f64::NAN))
            .collect();
            println!(
                "{from} → {to}: direct {:.1}s / {:.1}km / cross {:.3}m; via {:.1}s / {:.1}km / cross {:.1}km / lateral {:.3}m/s² / amax {:.3}m/s² / altmin {:.6}m / speed at midpoint {:.1}m/s / ground headings 20/50/80% {:.1}°/{:.1}°/{:.1}°",
                direct.duration_ms as f64 / 1000.0,
                direct.length_m / 1000.0,
                direct.maximum_cross_track_m,
                via.duration_ms as f64 / 1000.0,
                via.length_m / 1000.0,
                via.maximum_cross_track_m / 1000.0,
                via.maximum_lateral_acceleration_m_s2,
                via.maximum_acceleration_m_s2,
                via.minimum_altitude_m,
                ground_speed,
                headings[0],
                headings[1],
                headings[2]
            );
        }
    }

    #[test]
    fn three_ground_routes_use_catalogue_latitude_and_kernel_segments() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let starting = server::starting::load(&root).expect("starting catalogue");
        let kernel = starting.kernel;
        let mut departure_directions = Vec::new();
        for (from, to) in [
            ("Base de Baïkonour", "Base de Kourou"),
            ("Base de Baïkonour", "Base de Malindi"),
            ("Colonie de Shackleton", "Colonie de Malapert"),
        ] {
            let source = named_place(&kernel, from).expect("source");
            let destination = named_place(&kernel, to).expect("destination");
            let latitude = [
                starting
                    .layouts
                    .latitude_ndeg(from)
                    .expect("source latitude"),
                starting
                    .layouts
                    .latitude_ndeg(to)
                    .expect("destination latitude"),
            ];
            let result = kernel
                .navigation_diagnostic_local_3d(
                    source,
                    destination,
                    latitude,
                    1_926_840_000,
                    9_810,
                    5_000,
                )
                .expect("local 3d route");
            assert!(result.duration_ms > 0);
            assert!(result.samples.len() > 5);
            assert_eq!(result.duration_ms, result.template.duration_ms);
            assert!(
                result.endpoint_error_m.iter().all(|error| *error < 0.01),
                "{from} → {to}: {:?}",
                result.endpoint_error_m
            );
            assert!(
                result.minimum_altitude_m > -0.01,
                "{from} → {to}: {}",
                result.minimum_altitude_m
            );
            assert!(result.maximum_acceleration_m_s2 <= 9.81 + 0.01);
            assert!(result.length_m > 1000.0);
            assert!(
                (result.departure_xyz_m[2] - result.arrival_xyz_m[2]).abs() > 1000.0,
                "different latitudes must change the physical Z coordinate"
            );
            let climb = result
                .samples
                .iter()
                .find(|sample| sample.elapsed_ms == 60_000)
                .expect("lift completion sample");
            assert!(
                (climb.altitude_m - 3.0).abs() < 0.01,
                "the historical three-metre clearance must remain observable"
            );
            if from == "Base de Baïkonour" {
                let sample = result
                    .samples
                    .iter()
                    .find(|sample| sample.elapsed_ms == 100_000)
                    .expect("initial climb sample");
                let radial = result.departure_xyz_m;
                let norm = radial.iter().map(|value| value * value).sum::<f64>().sqrt();
                let dot = sample
                    .ground_velocity_xyz_m_s
                    .iter()
                    .zip(radial)
                    .map(|(velocity, axis)| velocity * axis)
                    .sum::<f64>()
                    / norm;
                let tangent: [f64; 3] = core::array::from_fn(|axis| {
                    sample.ground_velocity_xyz_m_s[axis] - dot * radial[axis] / norm
                });
                let speed = tangent
                    .iter()
                    .map(|value| value * value)
                    .sum::<f64>()
                    .sqrt();
                departure_directions.push(tangent.map(|value| value / speed));
            }
        }
        let azimuth_dot = departure_directions[0]
            .iter()
            .zip(departure_directions[1])
            .map(|(a, b)| a * b)
            .sum::<f64>();
        assert!(
            azimuth_dot < 0.5,
            "different destinations from Baikonur must have distinct physical azimuths"
        );
    }
}

#[cfg(test)]
mod lot_b_tests {
    use super::*;

    fn sample(q: [f64; 4], velocity: [f64; 3]) -> kernel::Native3dSample {
        kernel::Native3dSample {
            elapsed_ms: 0,
            position_xyz_m: [0.0; 3],
            position_body_fixed_xyz_m: [0.0; 3],
            velocity_xyz_m_s: velocity,
            ground_velocity_xyz_m_s: velocity,
            acceleration_xyz_m_s2: [0.0; 3],
            tangential_acceleration_m_s2: 0.0,
            normal_acceleration_m_s2: 0.0,
            jerk_m_s3: 0.0,
            distance_remaining_m: None,
            thrust_direction_xyz: [0.0; 3],
            attitude_quaternion_xyzw: q,
            local_pitch_deg: 0.0,
            local_roll_deg: 0.0,
            local_heading_deg: 0.0,
            signed_longitudinal_speed_m_s: 0.0,
            angular_velocity_xyz_deg_s: [0.0; 3],
            angular_acceleration_xyz_deg_s2: [0.0; 3],
            phase: "D4_xyz_route",
            d4_phase: None,
            speed_constraint: "propulsion",
            ground_heading_deg: None,
            lateral_acceleration_m_s2: 0.0,
            altitude_m: 0.0,
            vertical_speed_m_s: 0.0,
            segment_index: 0,
        }
    }

    #[test]
    fn compares_velocity_against_the_vessel_local_negative_z_axis() {
        let half = std::f64::consts::FRAC_1_SQRT_2;
        assert!(
            axis_velocity_error_deg(&sample([0.0, 0.0, 0.0, 1.0], [0.0, 0.0, -5.0]))
                .unwrap()
                .abs()
                < 1e-10
        );
        assert!(
            axis_velocity_error_deg(&sample([0.0, half, 0.0, half], [-5.0, 0.0, 0.0]))
                .unwrap()
                .abs()
                < 1e-10
        );
        assert!(
            (axis_velocity_error_deg(&sample([0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 5.0])).unwrap()
                - 180.0)
                .abs()
                < 1e-10
        );
        assert!(axis_velocity_error_deg(&sample([0.0, 0.0, 0.0, 1.0], [0.0; 3])).is_none());
    }
}
