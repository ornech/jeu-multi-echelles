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
var rotation_rates := {}


func _init() -> void:
	var catalogue: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://../data/catalogue/corps.json"))
	if catalogue is Array:
		for body: Dictionary in catalogue:
			rotation_rates[str(body.designation)] = deg_to_rad(float(body.get("rotation_par_jour", 0)) / 1.0e9) / 86400.0


func surface_speed(sample: Dictionary, diagnostic: Dictionary, captured: bool) -> Variant:
	if captured:
		return sample.get("ground_speed_m_s")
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
		visual_attitude.rebuild(current_diagnostic(), imported_capture, capture_active)
		attitude_revision = data_revision
	return visual_attitude.frames


func visual_frame(index: int) -> Dictionary:
	var frames := visual_frames()
	return frames[clampi(index, 0, frames.size() - 1)] if not frames.is_empty() else {}


func set_result(result: Dictionary) -> void:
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


func keep_reference() -> void:
	if not trajectories.is_empty():
		reference = trajectories[0].duplicate(true)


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
	return current_diagnostic().get("samples", [])


func elapsed_ms(sample: Dictionary) -> float:
	if capture_active:
		var samples: Array = playback_samples()
		return float(sample.get("simulation_ms", 0)) - float(samples[0].get("simulation_ms", 0))
	return float(sample.get("elapsed_ms", 0))


func current_real_seconds(sample: Dictionary) -> float:
	if capture_active:
		return float(sample.get("real_elapsed_s", 0))
	return elapsed_ms(sample) / 24000.0
