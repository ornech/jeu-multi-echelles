extends RefCounted
## State kept by the visualizer; it never becomes a source of physical truth.

var trajectories: Array[Dictionary] = []
var selected_trajectory := 0
var reference: Dictionary = {}
var imported_capture: Dictionary = {}
var current_sample := 0
var playing := false
var playback_speed := 1.0
var synchronization := "elapsed"
var view_mode := "global"
var graph_mode := "altitude"
var pending_request_id := -1
var capture_active := false
var data_revision := 0
var visual_attitude := preload("res://calibrator/visual_attitude.gd").new()
var attitude_revision := -1
var route_from := ""
var route_to := ""
var replay_context: Dictionary = {}
var steering_experiment: Dictionary = {}
var rotation_rates := {}
## The active world supplies the rate; historical captures retain their recorded rate.
func time_rate() -> float:
	if capture_active:
		return maxf(float(imported_capture.get("metadata", {}).get("time_rate_world_ms_per_real_ms", 1)), 0.001)
	return maxf(float(replay_context.get("sky", {}).get("time_rate", 1)), 0.001)

const SkyState := preload("res://pilot/sky_state.gd")


func _init() -> void:
	var catalogue: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://../data/catalogue/corps.json"))
	if catalogue is Array:
		for body: Dictionary in catalogue:
			rotation_rates[str(body.designation)] = deg_to_rad(float(body.get("rotation_par_jour", 0)) / 1.0e9) / 86400.0


func surface_speed(sample: Dictionary, diagnostic: Dictionary, captured: bool) -> Variant:
	if captured:
		return sample.get("ground_speed_m_s")
	if sample.has("ground_velocity_xyz_m_s"):
		var velocity: Array = sample.ground_velocity_xyz_m_s
		return Vector3(float(velocity[0]), float(velocity[1]), float(velocity[2])).length()
	var body: Variant = diagnostic.get("body")
	if not body is Dictionary or not rotation_rates.has(str(body.get("designation", ""))):
		return null
	# Diagnostic positions and velocities are expressed in the body's inertial frame.
	var omega: float = rotation_rates[str(body.designation)]
	var x := float(sample.position_x_m) - float(body.center_x_m)
	var y := float(sample.position_y_m) - float(body.center_y_m)
	return Vector2(float(sample.velocity_x_mm_s) / 1000.0 + omega * y, float(sample.velocity_y_mm_s) / 1000.0 - omega * x).length()


func visual_frames() -> Array[Dictionary]:
	if attitude_revision != data_revision:
		var context := replay_context.duplicate()
		var active_experiment := steering_experiment.duplicate(true)
		if not trajectories.is_empty():
			context["local_3d"] = current_local_3d()
			context["departure_calibration"] = trajectories[selected_trajectory].get("departure_calibration", {}) if bool(trajectories[selected_trajectory].get("departure_calibration_applied", false)) else {}
			if str(trajectories[selected_trajectory].get("profile_id", "")) == "historical-default":
				active_experiment = {}
				if steering_experiment.has("initial_heading_relative_deg"):
					active_experiment.initial_heading_relative_deg = steering_experiment.initial_heading_relative_deg
		visual_attitude.rebuild(current_diagnostic(), imported_capture, capture_active,
			context, active_experiment)
		attitude_revision = data_revision
	return visual_attitude.frames


func visual_frame(index: int) -> Dictionary:
	var frames := visual_frames()
	return frames[clampi(index, 0, frames.size() - 1)] if not frames.is_empty() else {}


## The initial climb ends at 10 km of altitude; the threshold is an observation bound,
## not a physical transition inserted in the route.
func departure_metrics() -> Dictionary:
	if capture_active or trajectories.is_empty() or not current_local_3d().is_empty() or replay_context.get("sky", {}).is_empty():
		return {}
	var sky := SkyState.new()
	sky.take_sky(replay_context.sky)
	sky._frame = str(replay_context.from_body)
	var samples: Array = current_diagnostic().get("samples", [])
	var frames := visual_frames()
	var duration_real_s := 0.0
	var backward_distance_m := 0.0
	var maximum_reverse_m_s := 0.0
	var minimum_signed_m_s := INF
	var first_reverse_ms: Variant = null
	var previous_ms := 0.0
	for i in mini(samples.size(), frames.size()):
		var sample: Dictionary = samples[i]
		var elapsed := float(sample.elapsed_ms)
		if i > 0 and float(sample.get("altitude_m", 0.0)) >= 10000.0:
			break
		var frame: Dictionary = frames[i]
		if not frame.has("vessel_basis"):
			continue
		var position := Vector2(float(sample.position_x_m), float(sample.position_y_m))
		var velocity := Vector2(float(sample.velocity_x_mm_s), float(sample.velocity_y_mm_s)) / 1000.0
		var centre := sky.carried(str(replay_context.from_body), float(replay_context.departure_ms) + elapsed)
		var radial := position - Vector2(float(centre[0]), float(centre[1]))
		var ground_velocity := sky.ground(str(replay_context.from_body), radial)
		var basis: Basis = frame.vessel_basis
		var forward := -basis.z
		var signed := Vector2(forward.x, -forward.z).dot(velocity - ground_velocity)
		minimum_signed_m_s = minf(minimum_signed_m_s, signed)
		# Kernel diagnostic velocity is quantized to 1 mm/s; retain the raw minimum.
		if signed < -0.001:
			if first_reverse_ms == null:
				first_reverse_ms = elapsed
			var step_s := maxf((elapsed - previous_ms) / 1000.0, 0.0)
			duration_real_s += step_s / time_rate()
			backward_distance_m += -signed * step_s
			maximum_reverse_m_s = maxf(maximum_reverse_m_s, -signed)
		previous_ms = elapsed
	return {"reverse_real_s": duration_real_s, "reverse_distance_m": backward_distance_m,
		"maximum_reverse_m_s": maximum_reverse_m_s,
		"minimum_signed_m_s": minimum_signed_m_s,
		"first_reverse_sim_ms": first_reverse_ms, "phase_end": "altitude 10 km",
		"source": "noyau + pilotage Godot rejoué; validation en vol requise"}


func displayed_attitude_frame(index: int) -> Dictionary:
	var frame := visual_frame(index)
	if (capture_active and view_mode != "cockpit" or not current_local_3d().is_empty()) and frame.has("vessel_basis"):
		return {"basis": frame.vessel_basis, "up": frame.get("up", Vector3.ZERO),
			"angles": frame.get("vessel_angles", []),
			"orientation_source": frame.get("orientation_source", "")}
	return frame


func set_result(result: Dictionary) -> void:
	replay_context = {"sky": result.get("sky", {}), "from_body": result.get("from_body", ""),
		"to_body": result.get("to_body", ""), "departure_ms": result.get("departure_ms", 0),
		"from": result.get("from", ""), "to": result.get("to", "")}
	selected_trajectory = 0
	data_revision += 1
	capture_active = false
	route_from = str(result.get("from", ""))
	route_to = str(result.get("to", ""))
	playing = false
	trajectories.clear()
	for profile: Dictionary in result.get("profiles", []):
		trajectories.append(profile)
	current_sample = 0


func current_diagnostic() -> Dictionary:
	if trajectories.is_empty():
		return {}
	return trajectories[selected_trajectory].get("diagnostic", {})


func current_local_3d() -> Dictionary:
	if trajectories.is_empty() or capture_active:
		return {}
	return trajectories[selected_trajectory].get("local_3d", {})


func keep_reference() -> void:
	if not trajectories.is_empty():
		reference = trajectories[selected_trajectory].duplicate(true)


func reset() -> void:
	data_revision += 1
	trajectories.clear()
	reference.clear()
	imported_capture.clear()
	capture_active = false
	current_sample = 0
	playing = false


func has_reference() -> bool:
	return not reference.is_empty()


func reference_trajectory() -> Dictionary:
	return reference


func sample_count() -> int:
	return playback_samples().size()


func playback_samples() -> Array:
	if capture_active:
		return imported_capture.get("samples", [])
	if not current_local_3d().is_empty():
		return current_local_3d().get("samples", [])
	return current_diagnostic().get("samples", [])


func elapsed_ms(sample: Dictionary) -> float:
	if capture_active:
		var samples: Array = playback_samples()
		return float(sample.get("simulation_ms", 0)) - float(samples[0].get("simulation_ms", 0))
	return float(sample.get("elapsed_ms", 0))


func current_real_seconds(sample: Dictionary) -> float:
	if capture_active:
		return float(sample.get("real_elapsed_s", 0))
	return elapsed_ms(sample) / (1000.0 * time_rate())
