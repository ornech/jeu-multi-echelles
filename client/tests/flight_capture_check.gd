extends SceneTree
## Targeted J5.1 export and CPU-cost check using a kernel-generated fixture.
## Run: godot --headless --path client --script res://tests/flight_capture_check.gd

const FlightSuite := preload("res://tests/flight_suite.gd")
const FlightCapture := preload("res://pilot/flight_capture.gd")
const Windshield := preload("res://pilot/windshield.gd")


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var suite := FlightSuite.new()
	var images: Array[Dictionary] = suite.images("hop")
	var sky = suite.sky()
	sky.take_pilot(images[1], 2500)
	var settings: Dictionary = suite.settings
	var windshield := Windshield.new(settings)
	root.add_child(windshield)
	await process_frame
	var output := "user://j5_capture_test_%d" % Time.get_ticks_usec()
	var capture := FlightCapture.new(output)
	var departure: Dictionary = images[1].flight.duplicate(true)
	departure.ground_profile_snapshot = {"id": "reference", "ground_clearance_percent": "25",
			"rise_duration_ms": 60000, "departure_climb_ratio": "2", "arrival_descent_ratio": "3",
			"held_thrust_tenths": "9", "fold_share": 40, "longest_fold_ms": 168000,
			"braking_distance_nm": "0", "final_distance_nm": "1000000000000",
			"final_entry_speed_um_s": "3800000", "final_step_count": "32"}
	var base_us := 0
	var captured_us := 0
	capture.begin(departure, str(images[1].frame), sky.time_rate)
	departure.ground_profile_snapshot.id = "mutated_after_departure"
	for round_index in 3:
		windshield.capture_enabled = false
		for index in 360:
			var now := 2500 + index * 16
			var start := Time.get_ticks_usec()
			windshield.show_sky(sky, now)
			if index >= 60:
				base_us += Time.get_ticks_usec() - start
		windshield.capture_enabled = true
		for index in 360:
			var now := 2500 + index * 16
			var start := Time.get_ticks_usec()
			var scene: Dictionary = windshield.show_sky(sky, now)
			if index >= 60:
				capture.sample_frame(sky, windshield, scene, now, "cockpit")
				captured_us += Time.get_ticks_usec() - start
	capture.finish("docked")
	capture.stop()
	var root_path := ProjectSettings.globalize_path(output)
	var runs := DirAccess.get_directories_at(root_path)
	if runs.size() != 1:
		_fail("expected one completed capture")
		return
	var path := root_path.path_join(runs[0])
	var result: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(path.path_join("result.json")))
	var exported: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(path.path_join("capture.json")))
	if result.status != "docked" or int(result.written_samples) + int(result.dropped_samples) != 900 \
			or int(result.sequence_gaps) != int(result.dropped_samples):
		_fail("completed export sample accounting")
		return
	if exported.samples.size() != int(result.written_samples) \
			or not FileAccess.file_exists(path.path_join("capture.csv")):
		_fail("completed JSON/CSV export")
		return
	if exported.metadata.profile_snapshot.id != "reference" \
			or exported.metadata.profile_snapshot.final_distance_nm != "1000000000000" \
			or exported.metadata.profile_snapshot.completeness != "full_kernel_snapshot":
		_fail("profile must remain frozen at the first departure projection")
		return
	if int(result.written_samples) > 0:
		var one: Dictionary = exported.samples[0]
		if one.visual_camera_quaternion_xyzw.size() != 4 \
				or one.visual_vessel_quaternion_xyzw.size() != 4 \
				or one.segment_index == null or one.projection_tick == null \
				or one.forward_physical_xy.size() != 2 \
				or not one.has("forward_ground_dot_raw") \
				or not one.has("signed_longitudinal_speed_m_s") \
				or not one.has("departure_direction_indeterminate"):
			_fail("telemetry provenance")
			return
	if exported.metadata.conventions.quaternion_forward != \
				"Godot local -Z transformed by the vessel Basis, then (x,-z) into the physical x/y frame":
		_fail("quaternion forward convention")
		return
	var nose_forward := FlightCapture._forward_physical(Basis.IDENTITY)
	var nose_reversed := FlightCapture._forward_physical(Basis(Vector3.UP, PI))
	if not is_equal_approx(nose_forward[0], 0.0) or not is_equal_approx(nose_forward[1], 1.0) \
			or not is_equal_approx(nose_reversed[0], 0.0) or not is_equal_approx(nose_reversed[1], -1.0):
		_fail("Godot quaternion forward convention does not match the physical frame")
		return
	var partial := FlightCapture.new(output)
	partial.begin(images[1].flight, str(images[1].frame), sky.time_rate)
	partial.sample({"monotonic_us": Time.get_ticks_usec(), "simulation_ms": images[1].time_ms})
	partial.stop()
	runs = DirAccess.get_directories_at(root_path)
	if runs.size() != 2:
		_fail("expected one partial capture")
		return
	var partial_found := false
	for run in runs:
		var folder := root_path.path_join(run)
		var status: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(folder.path_join("result.json")))
		if status.status == "client_interrupted":
			partial_found = FileAccess.file_exists(folder.path_join("samples.partial.jsonl"))
	if not partial_found:
		_fail("interrupted capture preservation")
		return
	var reference := Windshield.new(settings)
	var observed := Windshield.new(settings)
	observed.capture_enabled = true
	root.add_child(reference)
	root.add_child(observed)
	for index in 30:
		var now := 2500 + index * 16
		reference.show_sky(sky, now)
		observed.show_sky(sky, now)
		if not reference.attitude.is_equal_approx(observed.attitude) \
				or not reference.camera.basis.is_equal_approx(observed.camera.basis):
			_fail("capture must not change the visual vessel or camera orientation")
			return
	print("J5 capture baseline_us_per_frame=%.1f captured_us_per_frame=%.1f delta_us=%.1f" % [
			base_us / 900.0, captured_us / 900.0, (captured_us - base_us) / 900.0])
	print("J5 capture exported=", result.written_samples, " dropped=", result.dropped_samples,
			" path=", path)
	windshield.queue_free()
	reference.queue_free()
	observed.queue_free()
	quit(0)


func _fail(reason: String) -> void:
	printerr("J5 capture FAILED: ", reason)
	quit(1)
