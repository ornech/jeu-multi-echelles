//! Offline, read-only navigation calibration runner (J5.2).
//! Specification: `specs/noyau/sequenceur-pilotage.md` for the J5.4 bis.3 viewer bridge.
//! It loads the starting world in memory, never opens the persistent world store, and calls the
//! kernel's diagnostic API for deterministic recalculation.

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
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments.iter().any(|argument| argument == "--interactive") {
        return run_interactive(&arguments);
    }
    let options = Options::parse(arguments.into_iter())?;
    fs::create_dir_all(&options.output)?;
    fs::write(options.output.join("indicators.jsonl"), "")?;
    let starting = server::starting::load(&options.data).map_err(io::Error::other)?;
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
                let native = run_kernel
                    .navigation_diagnostic_native_3d(
                        from,
                        to,
                        [latitudes[0].unwrap(), latitudes[1].unwrap()],
                        departure_ms,
                        transit_acceleration,
                        sample_step,
                        offset,
                        selected
                            .get("initial_heading_relative_deg")
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0),
                        selected
                            .get("angular_velocity_limit_deg_s")
                            .and_then(Value::as_f64)
                            .unwrap_or(30.0),
                        selected
                            .get("angular_acceleration_limit_deg_s2")
                            .and_then(Value::as_f64)
                            .unwrap_or(15.0),
                    )
                    .map_err(|error| format!("native_3d: {}", error.code()))?;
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
                results.push(json!({"profile_id": format!("{id} · {transit_profile_id} · XYZ native {kind}"),
                    "diagnostic": native_diagnostic, "local_3d": native,
                    "transit_profile_id": transit_profile_id,
                    "transit_acceleration_mm_s2": transit_acceleration,
                    "phase_durations_ms": phase_durations_ms,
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
                "--help" => {
                    println!(
                        "--data DIR --captures DIR --output DIR --from NAME --to NAME --departure-ms MS --acceleration-mm-s2 MM/S2 --sample-step-ms MS"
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
