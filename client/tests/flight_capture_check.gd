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
	sky.decision_trace_enabled = true
	sky.take_pilot(images[1], 2500)
	var settings: Dictionary = suite.settings
	var windshield := Windshield.new(settings)
	root.add_child(windshield)
	await process_frame
	var output := "user://j5_capture_test_%d" % Time.get_ticks_usec()
	var capture := FlightCapture.new(output)
	var moored_sky = suite.sky()
	moored_sky.take_pilot(images[0], 0)
	var moored_windshield := Windshield.new(settings)
	root.add_child(moored_windshield)
	moored_windshield.show_sky(moored_sky, 100)
	var moored_attitude := moored_windshield.attitude
	var moored_camera := moored_windshield.camera.basis
	capture.stage_predeparture(moored_sky, moored_windshield, 100)
	if not moored_windshield.attitude.is_equal_approx(moored_attitude) \
			or not moored_windshield.camera.basis.is_equal_approx(moored_camera):
		_fail("predeparture recording must not change visual orientation")
		return
	var departure: Dictionary = images[1].flight.duplicate(true)
	departure.ground_profile_snapshot = {"id": "reference", "ground_clearance_percent": "25",
			"rise_duration_ms": 60000, "departure_climb_ratio": "2", "arrival_descent_ratio": "3",
			"held_thrust_tenths": "9", "fold_share": 40, "longest_fold_ms": 168000,
			"braking_distance_nm": "0", "final_distance_nm": "1000000000000",
			"final_entry_speed_um_s": "3800000", "final_step_count": "32"}
	departure.route_decisions = [{"source": "Route::plan_with_decision", "branch": "ground_hop", "first_segment_index": 0, "last_segment_index": 2}]
	var base_us := 0
	var captured_us := 0
	capture.begin(departure, str(images[1].frame), sky.time_rate)
	departure.ground_profile_snapshot.id = "mutated_after_departure"
	departure.route_decisions[0].branch = "mutated_after_departure"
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
	if exported.metadata.flight_at_departure.route_decisions[0].branch != "ground_hop":
		_fail("optional route decisions must remain frozen at departure")
		return
	var predeparture_path := path.path_join("predeparture.json")
	if int(exported.metadata.get("predeparture_frames", 0)) != 1 \
			or not FileAccess.file_exists(predeparture_path):
		_fail("moored visual frame must be preserved before the flight projection")
		return
	var predeparture: Array = JSON.parse_string(FileAccess.get_file_as_string(predeparture_path))
	if predeparture.size() != 1 or predeparture[0].berth != str(images[0].vessel.berth) \
			or (predeparture[0].vessel_quaternion_xyzw as Array).size() != 4:
		_fail("predeparture frame must retain the moored berth and visual orientation")
		return
	if int(result.written_samples) > 0:
		var one: Dictionary = exported.samples[0]
		if one.visual_camera_quaternion_xyzw.size() != 4 \
				or one.visual_vessel_quaternion_xyzw.size() != 4 \
				or one.segment_index == null or one.projection_tick == null \
				or one.forward_physical_xy.size() != 2 \
				or not one.has("forward_ground_dot_raw") \
				or not one.has("signed_longitudinal_speed_m_s") \
				or one.velocity_reference not in ["rotating_surface", "body_centered_inertial"] \
				or not one.has("departure_direction_indeterminate") \
				or not one.pilot_decisions.steering.has("aim_before_xy") \
				or not one.pilot_decisions.steering.has("aim_after_xy") \
				or one.pilot_decisions.physical_instruction.origin != "kernel_projected_flight_legs" \
				or not one.pilot_decisions.physical_instruction.segment_changed \
				or one.pilot_decisions.physical_instruction.construction_reason != "not_transmitted":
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
	var forward_surface := FlightCapture._forward_in_reference(Vector2(nose_forward[0],
			nose_forward[1]), PI / 2.0)
	if not forward_surface.is_equal_approx(Vector2.RIGHT) \
			or not is_equal_approx(forward_surface.dot(Vector2(4.0, 0.0)), 4.0) \
			or not is_equal_approx(forward_surface.dot(Vector2(-4.0, 0.0)), -4.0):
		_fail("longitudinal speed must compare visual forward and ground speed in surface axes")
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
	var aim := Vector2(0.04, -0.999).normalized()
	for view in [reference, observed]:
		view._shown_aim = aim
		view._roll = 0.0
		view._level = 0.0
		view._roll_rate = 0.0
	for down in [Vector2(90.0, -1000.0), Vector2(92.0, -1000.0)]:
		reference._steer(aim, down, 16.0, false, false)
		observed._steer(aim, down, 16.0, false, false)
		if not reference._shown_aim.is_equal_approx(observed._shown_aim) \
				or not is_equal_approx(reference._roll, observed._roll):
			_fail("decision tracing changed steering")
			return
	var decision: Dictionary = observed.steering_decision
	if decision.trigger != "continuous" or not decision.roll_target_changed \
			or not decision.significant_change or decision.motion_significant \
			or decision.roll_target_decision.reason != "body_on_left" \
			or decision.roll_target_decision.previous_target_deg != 0.0 \
			or decision.roll_target_decision.selected_target_deg != 180.0 \
			or decision.roll_target_decision.cross_scene <= decision.roll_target_decision.threshold_scene:
		_fail("roll target crossing must be a significant, explained decision")
		return
	print("J5 capture baseline_us_per_frame=%.1f captured_us_per_frame=%.1f delta_us=%.1f" % [
			base_us / 900.0, captured_us / 900.0, (captured_us - base_us) / 900.0])
	print("J5 capture exported=", result.written_samples, " dropped=", result.dropped_samples,
			" path=", path)
	windshield.queue_free()
	moored_windshield.queue_free()
	reference.queue_free()
	observed.queue_free()
	quit(0)


func _fail(reason: String) -> void:
	printerr("J5 capture FAILED: ", reason)
	quit(1)
