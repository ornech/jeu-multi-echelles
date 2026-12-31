extends RefCounted
## Opt-in, local recording of a displayed flight. Only the worker touches files; the render thread
## queues bounded, immutable samples. A crash leaves complete JSONL and CSV prefixes on disk.

const MAX_QUEUED_SAMPLES := 2048
const PREDEPARTURE_WINDOW_US := 15_000_000
const MAX_PREDEPARTURE_FRAMES := 1200
const Flight := preload("res://pilot/mfd/flight.gd")
const Motion := preload("res://pilot/motion.gd")
const Windshield := preload("res://pilot/windshield.gd")
const SkyState := preload("res://pilot/sky_state.gd")
const CSV_FIELDS := [
	"sequence", "monotonic_us", "real_elapsed_s", "simulation_ms", "fps", "capture_cost_us",
	"frame", "projection_tick", "projection_time_ms", "projection_x_m", "projection_y_m",
	"projection_vx_m_s", "projection_vy_m_s", "segment_index", "segment_start_ms",
	"segment_position_mm", "segment_velocity_um_s", "segment_thrust_nm_s2",
	"reconstructed_position_m", "reconstructed_velocity_m_s", "reconstructed_thrust_m_s2",
	"course_position_m", "course_velocity_m_s", "surface_position_m", "surface_velocity_m_s",
	"visual_eye_m", "visual_scene_origin_xyz_m", "visual_nose_target_xy",
	"visual_camera_aim_target_xy", "visual_aim_shown_xy",
	"visual_vessel_quaternion_xyzw", "visual_camera_quaternion_xyzw",
	"visual_vessel_target_quaternion_xyzw", "visual_camera_target_quaternion_xyzw",
	"visual_vessel_euler_pitch_roll_yaw_deg", "visual_camera_euler_pitch_roll_yaw_deg",
	"visual_vessel_target_euler_pitch_roll_yaw_deg", "visual_camera_target_euler_pitch_roll_yaw_deg",
	"altitude_m", "remaining_m", "relative_speed_m_s", "movement_direction_xy",
	"forward_physical_xy", "ground_velocity_xy_m_s", "forward_ground_dot_raw",
	"signed_longitudinal_speed_m_s", "ground_speed_m_s", "velocity_reference", "departure_phase",
	"departure_direction_classification", "departure_direction_indeterminate",
	"thrust_direction_xy", "analysis_phase", "rendered_bodies", "view_mode", "pilot_decisions"
]

var _root: String
var _thread: Thread
var _mutex := Mutex.new()
var _wake := Semaphore.new()
var _pending: Array[Dictionary] = []
var _queued_samples := 0
var _stopping := false
var _active := false
var _sequence := 0
var _dropped := 0
var _run_id := ""
var _unrendered_frames := 0
var _started_us := 0
var _last_segment_index := -1
var _predeparture_frames: Array[Dictionary] = []


func _init(output_root: String = "user://navigation_captures") -> void:
	_root = ProjectSettings.globalize_path(output_root)


func active() -> bool:
	return _active


func begin(flight: Dictionary, frame: String, time_rate: float) -> void:
	if _active:
		finish("interrupted_by_new_departure")
	_run_id = "flight_%d_%d" % [int(flight.get("departure_ms", 0)), Time.get_ticks_usec()]
	_started_us = Time.get_ticks_usec()
	_sequence = 0
	_dropped = 0
	_unrendered_frames = 0
	_last_segment_index = -1
	_active = true
	if _thread == null:
		_stopping = false
		_thread = Thread.new()
		_thread.start(_write)
	_enqueue({"kind": "begin", "run_id": _run_id, "flight": flight.duplicate(true),
			"frame": frame, "time_rate": time_rate,
			"started_monotonic_us": _started_us,
			"predeparture_frames": _predeparture_frames.duplicate(true)})
	_predeparture_frames.clear()
	print("navigation capture: ", _root.path_join(_run_id))


## Optional bounded history of what the pilot actually saw while still at the berth.
## No file operation occurs on the render thread; the writer saves it when a flight begins.
func stage_predeparture(sky: SkyState, windshield: Windshield, now_ms: int) -> void:
	if _active or not sky.moored():
		return
	var observed_us := Time.get_ticks_usec()
	_predeparture_frames.append({"monotonic_us": observed_us, "now_ms": now_ms,
		"simulation_ms": sky.world_ms(now_ms), "projection_time_ms": sky.pilot.get("time_ms"),
		"projection_tick": sky.pilot.get("tick"), "berth": sky.pilot.get("vessel", {}).get("berth"),
		"shown_aim_xy": _xy(windshield.capture_shown_aim()),
		"vessel_quaternion_xyzw": _quaternion(windshield.attitude),
		"camera_quaternion_xyzw": _quaternion(windshield.camera.basis),
		"steering": windshield.steering_decision.duplicate(true)})
	while _predeparture_frames.size() > MAX_PREDEPARTURE_FRAMES or \
			observed_us - int(_predeparture_frames[0].monotonic_us) > PREDEPARTURE_WINDOW_US:
		_predeparture_frames.remove_at(0)


## The sequence advances even on overflow, so a missing sample is detectable in both exports.
func sample(values: Dictionary) -> void:
	if not _active:
		return
	var sequence := _sequence
	_sequence += 1
	_mutex.lock()
	if _queued_samples >= MAX_QUEUED_SAMPLES:
		_dropped += 1
		_mutex.unlock()
		return
	values["sequence"] = sequence
	var was_empty := _pending.is_empty()
	_pending.append({"kind": "sample", "values": values})
	_queued_samples += 1
	_mutex.unlock()
	if was_empty:
		_wake.post()


## The windshield is not drawn while the pilot view is closed. This is a known observation gap,
## distinct from a sample dropped because the writer could not keep up.
func not_rendered() -> void:
	if _active:
		_unrendered_frames += 1


## Called once per displayed image, after show_sky has set the final 3D camera basis.
func sample_frame(sky: SkyState, windshield: Windshield, scene: Dictionary, now_ms: int,
		view_mode: String) -> void:
	if not _active:
		return
	var began := Time.get_ticks_usec()
	var simulation_ms := sky.world_ms(now_ms)
	var flight: Dictionary = sky.pilot.get("flight", {})
	var projection: Dictionary = sky.pilot
	var velocity: Array = projection.get("velocity_mm_s", [])
	var reconstructed := PackedFloat64Array()
	var segment_index := -1
	var segment: Dictionary = {}
	if not flight.is_empty() and not (flight.get("legs", []) as Array).is_empty():
		reconstructed = Flight.exact(flight, simulation_ms)
		segment_index = _segment_index(flight.legs, simulation_ms)
		segment = flight.legs[segment_index]
	var course: PackedFloat64Array = sky.course(simulation_ms)
	var movement := Motion.velocity(course)
	var course_velocity := Vector2(course[2], course[3])
	var ground_velocity := course_velocity
	var surface_flight := Flight.is_surface_flight(sky, flight) if not flight.is_empty() else false
	var thrust := Vector2.ZERO if reconstructed.is_empty() else Vector2(reconstructed[4], reconstructed[5])
	var target_basis: Basis = windshield.capture_target_basis
	var nose_target: Vector2 = sky.aim(simulation_ms)
	var vessel_target_basis := Basis.IDENTITY
	if not nose_target.is_zero_approx():
		vessel_target_basis = Basis.looking_at(Windshield.in_scene(nose_target),
				Windshield.upright(nose_target, windshield.capture_target_roll_deg))
	var vessel_basis: Basis = windshield.attitude
	var camera_basis: Basis = windshield.camera.basis
	var sample_data := {
		"monotonic_us": began, "real_elapsed_s": (began - _started_us) / 1.0e6,
		"simulation_ms": simulation_ms,
		"fps": Engine.get_frames_per_second(), "frame": str(projection.get("frame", "")),
		"projection_tick": projection.get("tick"),
		"projection_time_ms": projection.get("time_ms"),
		"projection_x_m": projection.get("x_m"), "projection_y_m": projection.get("y_m"),
		"projection_vx_m_s": float(velocity[0]) / 1000.0 if velocity.size() == 2 else null,
		"projection_vy_m_s": float(velocity[1]) / 1000.0 if velocity.size() == 2 else null,
		"segment_index": segment_index if segment_index >= 0 else null,
		"segment_start_ms": segment.get("start_ms"),
		"segment_position_mm": segment.get("position_mm"),
		"segment_velocity_um_s": segment.get("velocity_um_s"),
		"segment_thrust_nm_s2": segment.get("thrust_nm_s2"),
		"reconstructed_position_m": [reconstructed[0], reconstructed[1]] if not reconstructed.is_empty() else null,
		"reconstructed_velocity_m_s": [reconstructed[2], reconstructed[3]] if not reconstructed.is_empty() else null,
		"reconstructed_thrust_m_s2": [reconstructed[4], reconstructed[5]] if not reconstructed.is_empty() else null,
		"course_position_m": [course[0], course[1]],
		"course_velocity_m_s": [course[2], course[3]],
		"surface_position_m": null, "surface_velocity_m_s": null,
		"visual_eye_m": [scene.camera.eye[0], scene.camera.eye[1]],
		"visual_scene_origin_xyz_m": [0.0, 0.0, 0.0],
		"visual_nose_target_xy": _xy(nose_target),
		"visual_camera_aim_target_xy": _xy(windshield.capture_target_aim),
		"visual_aim_shown_xy": _xy(windshield.capture_shown_aim()),
		"visual_vessel_target_quaternion_xyzw": _quaternion(vessel_target_basis),
		"visual_camera_target_quaternion_xyzw": _quaternion(target_basis),
		"visual_vessel_quaternion_xyzw": _quaternion(vessel_basis),
		"visual_camera_quaternion_xyzw": _quaternion(camera_basis),
		"visual_vessel_target_euler_pitch_roll_yaw_deg": _angles(vessel_target_basis),
		"visual_camera_target_euler_pitch_roll_yaw_deg": _angles(target_basis),
		"visual_vessel_euler_pitch_roll_yaw_deg": _angles(vessel_basis),
		"visual_camera_euler_pitch_roll_yaw_deg": _angles(camera_basis),
		"altitude_m": null, "remaining_m": null, "relative_speed_m_s": null,
		"forward_physical_xy": _forward_physical(vessel_basis),
		"ground_velocity_xy_m_s": null, "forward_ground_dot_raw": null,
		"signed_longitudinal_speed_m_s": null, "ground_speed_m_s": null,
		"velocity_reference": "rotating_surface" if surface_flight else "body_centered_inertial",
		"departure_phase": "not_applicable",
		"departure_direction_classification": "indeterminate",
		"departure_direction_indeterminate": true,
		"movement_direction_xy": _xy(movement.normalized()),
		"thrust_direction_xy": _xy(thrust.normalized()),
		"analysis_phase": "unclassified",
		"pilot_decisions": {"previous_sequence": _sequence - 1 if _sequence > 0 else null,
			"physical_segment_index": segment_index if segment_index >= 0 else null,
			"physical_instruction": {
				"origin": "kernel_projected_flight_legs", "segment_index": segment_index,
				"previous_observed_segment_index": _last_segment_index,
				"segment_changed": segment_index != _last_segment_index,
				"start_ms": segment.get("start_ms"),
				"position_mm": segment.get("position_mm"),
				"velocity_um_s": segment.get("velocity_um_s"),
				"thrust_nm_s2": segment.get("thrust_nm_s2"),
				"construction_reason": "not_transmitted",
			},
			"aim": sky.aim_decision.duplicate(true),
			"nose": sky.nose_decision.duplicate(true),
			"horizon": sky.horizon_decision.duplicate(true),
			"steering": windshield.steering_decision.duplicate(true),
			"provenance": "godot_visual_decisions; kernel_projected_legs; physical_attitude_unavailable"},
		"rendered_bodies": _rendered_bodies(scene), "view_mode": view_mode
	}
	var body := str(flight.get("to_body", flight.get("from_body", "")))
	if sky.bodies.has(body):
		var reference: Dictionary = Flight.body_relative_course_state(sky, body, simulation_ms)
		sample_data.altitude_m = (reference.position as Vector2).length() \
				- float(sky.bodies[body].radius_m)
		if surface_flight:
			var surface: Dictionary = Flight.surface_course_state(sky, body, simulation_ms)
			sample_data.surface_position_m = _xy(surface.position)
			sample_data.surface_velocity_m_s = _xy(surface.velocity)
			ground_velocity = surface.velocity
		else:
			ground_velocity = reference.velocity
		var forward := Vector2(sample_data.forward_physical_xy[0], sample_data.forward_physical_xy[1])
		if surface_flight:
			var spin_angle := sky.spin(sky.bodies[body], simulation_ms)
			forward = _forward_in_reference(forward, spin_angle) if is_finite(spin_angle) \
					else Vector2.ZERO
		var ground_speed := ground_velocity.length()
		sample_data.ground_velocity_xy_m_s = _xy(ground_velocity)
		sample_data.ground_speed_m_s = ground_speed
		if forward.length() >= 1.0e-6 and ground_speed >= 1.0e-6:
			var dot_raw := forward.normalized().dot(ground_velocity.normalized())
			sample_data.forward_ground_dot_raw = dot_raw
			sample_data.signed_longitudinal_speed_m_s = forward.normalized().dot(ground_velocity)
			sample_data.departure_direction_indeterminate = false
			sample_data.departure_direction_classification = "reverse" \
				if sample_data.signed_longitudinal_speed_m_s < 0.0 else "forward"
		if not flight.is_empty():
			var approach: Dictionary = Flight.body_relative_approach(sky, flight, simulation_ms)
			sample_data.remaining_m = approach.distance
			sample_data.relative_speed_m_s = (approach.velocity as Vector2).length()
			var remaining: float = approach.distance
			var final_m := float(flight.get("final_distance_m", 0))
			var braking_m := float(flight.get("braking_distance_m", 0))
			sample_data.analysis_phase = "within_final_distance" if final_m > 0.0 and remaining <= final_m \
					else "within_braking_distance" if braking_m > 0.0 and remaining <= braking_m \
					else "outside_distance_thresholds"
			var departure := Vector2(float(flight.get("departure_x_m", 0.0)),
					float(flight.get("departure_y_m", 0.0)))
			var clearance_m := float(sky.bodies[body].radius_m) \
					* float(flight.get("ground_clearance_percent", 0.0)) / 100.0
			var departure_distance := (reference.position as Vector2).distance_to(departure)
			if body == str(flight.get("from_body", "")) and clearance_m > 0.0 \
					and float(sample_data.altitude_m) <= clearance_m \
					and departure_distance <= clearance_m * 2.0:
				sample_data.departure_phase = "departure_clearance"
	sample_data.capture_cost_us = Time.get_ticks_usec() - began
	sample(sample_data)
	_last_segment_index = segment_index


static func _segment_index(legs: Array, simulation_ms: float) -> int:
	var low := 0
	var high := legs.size() - 1
	while low < high:
		var middle := (low + high + 1) / 2
		if float(legs[middle].start_ms) <= simulation_ms:
			low = middle
		else:
			high = middle - 1
	return low


static func _xy(vector: Vector2) -> Array[float]:
	return [vector.x, vector.y]


static func _forward_physical(basis: Basis) -> Array[float]:
	var forward_scene := basis * Vector3(0.0, 0.0, -1.0)
	var forward_physical := Vector2(forward_scene.x, -forward_scene.z)
	if forward_physical.length() < 1.0e-6:
		return [0.0, 0.0]
	forward_physical = forward_physical.normalized()
	return _xy(forward_physical)


## The visual forward axis and surface velocity must use the same rotating axes.
static func _forward_in_reference(forward_physical: Vector2, spin_angle: float) -> Vector2:
	return forward_physical.rotated(-spin_angle)


static func _quaternion(basis: Basis) -> Array[float]:
	var turned := basis.get_rotation_quaternion()
	return [turned.x, turned.y, turned.z, turned.w]


static func _angles(basis: Basis) -> Array[float]:
	var euler := basis.get_euler()
	return [rad_to_deg(euler.x), rad_to_deg(euler.z), rad_to_deg(euler.y)]


static func _rendered_bodies(scene: Dictionary) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	for placed: Dictionary in scene.bodies:
		found.append({"body": placed.body, "scene_offset_xyz_m": [placed.offset.x, 0.0,
				-placed.offset.y], "scene_radius_m": placed.radius, "distance_m": placed.distance,
				"scale_ratio": placed.ratio})
	return found


func finish(reason: String = "docked") -> void:
	if not _active:
		return
	_active = false
	_enqueue({"kind": "finish", "reason": reason, "expected_samples": _sequence,
			"dropped_samples": _dropped, "unrendered_frames": _unrendered_frames,
			"ended_monotonic_us": Time.get_ticks_usec()})


## Called outside the render loop, when the pilot view is destroyed.
func stop() -> void:
	finish("client_interrupted")
	if _thread == null:
		return
	_mutex.lock()
	_stopping = true
	_mutex.unlock()
	_wake.post()
	_thread.wait_to_finish()
	_thread = null


func _enqueue(event: Dictionary) -> void:
	_mutex.lock()
	var was_empty := _pending.is_empty()
	_pending.append(event)
	_mutex.unlock()
	if was_empty:
		_wake.post()


func _write() -> void:
	var run: Dictionary = {}
	while true:
		_wake.wait()
		var batch: Array[Dictionary] = []
		_mutex.lock()
		batch = _pending
		_pending = []
		_queued_samples = 0
		var stopping := _stopping
		_mutex.unlock()
		for event in batch:
			match str(event.kind):
				"begin":
					run = _open_run(event)
				"sample":
					if not run.is_empty():
						_write_sample(run, event.values)
				"finish":
					if not run.is_empty():
						_close_run(run, event)
						run = {}
		if not run.is_empty():
			(run.jsonl as FileAccess).flush()
			(run.csv as FileAccess).flush()
		if stopping:
			break
	if not run.is_empty():
		_close_run(run, {"reason": "client_interrupted", "expected_samples": -1,
				"dropped_samples": -1, "ended_monotonic_us": Time.get_ticks_usec()})


func _open_run(event: Dictionary) -> Dictionary:
	var path: String = _root.path_join(str(event.run_id))
	if DirAccess.make_dir_recursive_absolute(path) != OK:
		printerr("navigation capture: cannot create ", path)
		return {}
	var jsonl := FileAccess.open(path.path_join("samples.partial.jsonl"), FileAccess.WRITE)
	var csv := FileAccess.open(path.path_join("samples.partial.csv"), FileAccess.WRITE)
	if jsonl == null or csv == null:
		printerr("navigation capture: cannot open ", path)
		return {}
	csv.store_csv_line(PackedStringArray(CSV_FIELDS))
	var metadata := {"schema_version": 1, "run_id": event.run_id,
			"started_monotonic_us": event.started_monotonic_us,
			"predeparture_frames": event.predeparture_frames.size(),
			"time_rate_world_ms_per_real_ms": event.time_rate,
			"flight_frame": event.frame, "flight_at_departure": event.flight,
			"profile_snapshot": _profile(event.flight),
			"conventions": {
				"physical": "2D inertial axes of pilot.frame; x/y in metres, vx/vy in m/s; z unavailable",
				"surface": "same body, axes rotated by -spin at sample time; translation and omega cross r removed from velocity",
				"visual": "Godot 3D: (x, y)_physical -> (x, 0, -y)_scene; vessel at scene origin; camera eye may be raised and bodies distance bounded",
				"quaternion": "Godot Quaternion x,y,z,w from Basis; Euler YXZ order stored as pitch=x, roll=z, yaw=y in degrees; visual only",
				"visual_vessel": "pre-turret camera basis currently shared with visual vessel; no independent ship attitude exists",
				"visual_camera": "actual camera basis includes optional turret turn; target and shown aims are distinct",
				"kernel_projection": "latest server sample, with its own tick/time; not interpolated to the render frame",
				"kernel_segment": "raw constant-thrust leg; Godot reconstruction is separately labelled",
				"analysis_phase": "client distance/time classification, not a phase supplied by the kernel",
				"quaternion_forward": "Godot local -Z transformed by the vessel Basis, then (x,-z) into the physical x/y frame",
				"departure_direction": "visual forward (x,-z), rotated by -body spin for a surface flight, dotted with velocity in the same reference; body-centred inertial otherwise",
				"direction_zero_tolerance_m_s": 1.0e-6,
				"departure_phase": "body-relative altitude at or below the configured clearance and distance from the departure point no greater than twice that clearance; no fixed time window",
				"departure_direction_indeterminate": "forward or ground speed below the numerical tolerance; this is not accepted behaviour"
			}}
	var meta_file := FileAccess.open(path.path_join("metadata.json"), FileAccess.WRITE)
	if meta_file != null:
		meta_file.store_string(JSON.stringify(metadata, "  "))
	if not event.predeparture_frames.is_empty():
		var predeparture_file := FileAccess.open(path.path_join("predeparture.json"), FileAccess.WRITE)
		if predeparture_file != null:
			predeparture_file.store_string(JSON.stringify(event.predeparture_frames, "  "))
	return {"path": path, "jsonl": jsonl, "csv": csv, "metadata": metadata,
			"written": 0, "first_sequence": -1, "last_sequence": -1, "sequence_gaps": 0,
			"first_monotonic_us": -1, "last_monotonic_us": -1,
			"first_simulation_ms": null, "last_simulation_ms": null}


static func _profile(flight: Dictionary) -> Dictionary:
	var found := {"id": flight.get("ground_profile_id", ""),
			"completeness": "projection_subset", "captured_at": "first_observed_projection"}
	for key in ["ground_clearance_percent", "braking_distance_m", "final_distance_m",
			"held_thrust_tenths"]:
		if flight.has(key):
			found[key] = flight[key]
	if flight.has("ground_profile_snapshot"):
		found = flight.ground_profile_snapshot.duplicate(true)
		found["completeness"] = "full_kernel_snapshot"
		found["captured_at"] = "first_observed_projection"
	return found


func _write_sample(run: Dictionary, values: Dictionary) -> void:
	var previous: int = run.last_sequence
	var sequence: int = values.sequence
	if previous >= 0:
		run.sequence_gaps += maxi(sequence - previous - 1, 0)
	elif sequence > 0:
		run.sequence_gaps += sequence
	if run.first_sequence < 0:
		run.first_sequence = sequence
		run.first_monotonic_us = values.monotonic_us
		run.first_simulation_ms = values.simulation_ms
	run.last_sequence = sequence
	run.last_monotonic_us = values.monotonic_us
	run.last_simulation_ms = values.simulation_ms
	run.written += 1
	(run.jsonl as FileAccess).store_line(JSON.stringify(values))
	var cells := PackedStringArray()
	for key in CSV_FIELDS:
		var value: Variant = values.get(key)
		cells.append("" if value == null else JSON.stringify(value) if value is Array or value is Dictionary
				else str(value))
	(run.csv as FileAccess).store_csv_line(cells)


func _close_run(run: Dictionary, event: Dictionary) -> void:
	(run.jsonl as FileAccess).flush()
	(run.csv as FileAccess).flush()
	var expected: int = int(event.expected_samples)
	var missing_tail := maxi(expected - int(run.last_sequence) - 1, 0) if expected >= 0 else 0
	var result := {"status": event.reason, "expected_samples": expected,
			"written_samples": run.written, "dropped_samples": event.dropped_samples,
			"unrendered_frames": event.get("unrendered_frames", 0),
			"sequence_gaps": int(run.sequence_gaps) + missing_tail,
			"observed_real_duration_s": (int(run.last_monotonic_us) - int(run.first_monotonic_us)) / 1.0e6
					if run.written > 0 else null,
			"observed_simulation_duration_s": (float(run.last_simulation_ms) - float(run.first_simulation_ms)) / 1000.0
					if run.written > 0 else null,
			"ended_monotonic_us": event.ended_monotonic_us}
	var report := FileAccess.open(str(run.path).path_join("result.json"), FileAccess.WRITE)
	if report != null:
		report.store_string(JSON.stringify(result, "  "))
	if str(event.reason) != "docked":
		return
	var source := FileAccess.open(str(run.path).path_join("samples.partial.jsonl"), FileAccess.READ)
	var output := FileAccess.open(str(run.path).path_join("capture.json"), FileAccess.WRITE)
	if source == null or output == null:
		printerr("navigation capture: JSON export failed in ", run.path)
		return
	output.store_string("{\"metadata\":" + JSON.stringify(run.metadata) + ",\"result\":"
			+ JSON.stringify(result) + ",\"samples\":[\n")
	var first := true
	while not source.eof_reached():
		var line := source.get_line()
		if line.is_empty():
			continue
		if not first:
			output.store_string(",\n")
		output.store_string(line)
		first = false
	output.store_string("\n]}\n")
	output.flush()
	DirAccess.copy_absolute(str(run.path).path_join("samples.partial.csv"),
			str(run.path).path_join("capture.csv"))
