extends RefCounted
## Deterministic preview of the existing windshield steering, and local horizon measurements.

const Windshield := preload("res://pilot/windshield.gd")
const SkyState := preload("res://pilot/sky_state.gd")
var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/pilote.json"))
var frames: Array[Dictionary] = []
var _time_rate := 1.0


func rebuild(diagnostic: Dictionary, capture: Dictionary, captured: bool,
		context: Dictionary = {}, experiment: Dictionary = {}) -> void:
	frames.clear()
	_time_rate = maxf(float(context.get("sky", {}).get("time_rate", 1)), 0.001)
	if not captured and not context.get("local_3d", {}).is_empty():
		_rebuild_local_3d(context.local_3d, experiment)
		return
	var samples: Array = capture.get("samples", []) if captured else diagnostic.get("samples", [])
	if captured:
		for sample: Dictionary in samples:
			frames.append(_capture_frame(sample))
		return
	if samples.is_empty() or context.get("sky", {}).is_empty():
		return
	var sky := SkyState.new()
	sky.take_sky(context.sky)
	sky.aim_settings = settings.aim
	sky.decision_trace_enabled = true
	sky._frame = str(context.get("from_body", ""))
	var departure := float(context.departure_ms)
	var first: Dictionary = samples[0]
	sky.pilot = {"state": "on", "vessel": {"berth": context.from},
		"x_m": first.position_x_m, "y_m": first.position_y_m}
	var initial := sky.aim(departure)
	if experiment.has("initial_heading_relative_deg"):
		var dock: Dictionary = sky.dock_named(str(context.from))
		if not dock.is_empty():
			var place := sky.place(dock, departure)
			var centre := sky.carried(str(context.from_body), departure)
			var radial := Vector2(float(place[0]) - float(centre[0]), float(place[1]) - float(centre[1]))
			initial = Vector2.RIGHT.rotated(radial.angle() + deg_to_rad(float(experiment.initial_heading_relative_deg)))
	if initial.is_zero_approx():
		initial = Vector2.RIGHT
	var legs := []
	for segment: Dictionary in diagnostic.get("segments", []):
		legs.append({"start_ms": int(context.departure_ms) + int(segment.start_ms),
			"position_mm": [segment.position_x_mm, segment.position_y_mm],
			"velocity_um_s": [segment.velocity_x_um_s, segment.velocity_y_um_s],
			"thrust_nm_s2": [segment.thrust_x_nm_s2, segment.thrust_y_nm_s2]})
	if legs.is_empty():
		return
	var flight := {"from": context.from, "to": context.to,
		"from_body": context.from_body, "to_body": context.to_body,
		"departure_ms": int(departure),
		"arrival_ms": int(departure) + int(diagnostic.duration_ms),
		"end_ms": int(departure) + int(diagnostic.duration_ms), "legs": legs}
	var departure_calibration: Dictionary = context.get("departure_calibration") if context.get("departure_calibration") is Dictionary else {}
	if not departure_calibration.is_empty():
		flight.departure_aim_sample_ms = int(departure_calibration.get("lift_duration_ms", 60000)) \
			+ int(departure_calibration.get("hover_duration_ms", 0)) + 5000
	sky.pilot = {"state": "on", "vessel": {"berth": null}, "flight": flight}
	var windshield := Windshield.new(settings)
	windshield.capture_enabled = true
	windshield._shown_aim = initial
	var initial_down := sky.carried(str(context.from_body), departure)
	var down_at_start := Vector2(float(initial_down[0]) - float(first.position_x_m),
		float(initial_down[1]) - float(first.position_y_m))
	windshield._level = Windshield.level(initial, down_at_start, 0.0)
	windshield._roll = windshield._level
	var previous_ms := 0.0
	for sample: Dictionary in samples:
		var elapsed := float(sample.elapsed_ms)
		var now := departure + elapsed
		var leaves := elapsed < float(experiment.get("turn_window_real_s", settings.camera_leave.for_s)) * 1000.0 * _time_rate
		var target := sky.camera(now, float(settings.eye_m)).aim as Vector2
		var actual_target := target
		if elapsed < float(experiment.get("orientation_start_ms", 0)):
			target = initial
		elif leaves and experiment.has("target_heading_relative_deg"):
			var own := Vector2(float(sample.position_x_m), float(sample.position_y_m))
			var centre_for_target := sky.carried(str(context.from_body), now)
			var radial_for_target := own - Vector2(float(centre_for_target[0]), float(centre_for_target[1]))
			target = Vector2.RIGHT.rotated(radial_for_target.angle() + deg_to_rad(float(experiment.target_heading_relative_deg)))
		elif leaves and not is_zero_approx(float(experiment.get("target_offset_deg", 0))):
			target = target.rotated(deg_to_rad(float(experiment.target_offset_deg)))
		var centre := sky.carried(str(context.from_body), now)
		var down := Vector2(float(centre[0]) - float(sample.position_x_m),
			float(centre[1]) - float(sample.position_y_m))
		windshield.calibration = experiment if leaves else {}
		windshield._steer(target, down, (elapsed - previous_ms) / _time_rate, false, leaves)
		var basis := Basis.looking_at(Windshield.in_scene(windshield._shown_aim),
			Windshield.upright(windshield._shown_aim, windshield._roll))
		var up := Windshield.in_scene(-down).normalized()
		frames.append({"basis": basis, "vessel_basis": basis, "up": up,
			"angles": horizon_angles(basis, up), "vessel_angles": horizon_angles(basis, up),
			"decision_trace": {"origin": "SkyState.aim → Nose.of → Windshield._steer",
				"provenance": "kernel_route_replayed_by_real_godot_pilot_rules",
				"target_original_xy": [actual_target.x, actual_target.y],
				"steering": windshield.steering_decision.duplicate(true),
				"nose": sky.nose_decision.duplicate(true),
				"aim": sky.aim_decision.duplicate(true),
				"horizon": sky.horizon_decision.duplicate(true),
				"experiment": experiment.duplicate(true)}})
		previous_ms = elapsed
	windshield.queue_free()


## Native XYZ carries the kernel's bounded kinematic attitude. Older local-3D
## exports still use a clearly labelled velocity-derived visual frame.
func _rebuild_local_3d(local: Dictionary, _experiment: Dictionary = {}) -> void:
	var samples: Array = local.get("samples", [])
	var departure: Array = local.get("departure_xyz_m", [])
	var arrival: Array = local.get("arrival_xyz_m", [])
	if departure.size() != 3 or arrival.size() != 3:
		return
	var start := _xyz_to_scene(departure).normalized()
	var end := _xyz_to_scene(arrival).normalized()
	var initial_tangent := (end - start * end.dot(start)).normalized()
	var native := str(local.get("source", "")) == "kernel_native_xyz_spline"
	var previous_basis := Basis.IDENTITY
	var previous_elapsed_ms := 0.0
	for i in samples.size():
		var sample: Dictionary = samples[i]
		var up := _xyz_to_scene(sample.position_xyz_m).normalized()
		var attitude: Variant = sample.get("attitude_quaternion_xyzw", [])
		var physical_attitude: bool = native and attitude is Array and attitude.size() == 4
		var indeterminate := false
		var vessel_basis: Basis
		if physical_attitude:
			var physical_q := Quaternion(float(attitude[0]), float(attitude[1]), float(attitude[2]), float(attitude[3]))
			if physical_q.length_squared() < 1.0e-12:
				physical_attitude = false
			else:
				var normalized_q := physical_q.normalized()
				var kernel_right := normalized_q * Vector3.RIGHT
				var kernel_up := normalized_q * Vector3.UP
				var kernel_backward := normalized_q * Vector3.BACK
				var scene_right := _xyz_to_scene([kernel_right.x, kernel_right.y, kernel_right.z])
				var scene_up := _xyz_to_scene([kernel_up.x, kernel_up.y, kernel_up.z])
				var scene_backward := _xyz_to_scene([kernel_backward.x, kernel_backward.y, kernel_backward.z])
				if scene_right.length_squared() < 1.0e-12 or scene_up.length_squared() < 1.0e-12 or scene_backward.length_squared() < 1.0e-12:
					physical_attitude = false
				else:
					vessel_basis = Basis(scene_right, scene_up, scene_backward).orthonormalized()
		if not physical_attitude:
			var forward := _xyz_to_scene(sample.ground_velocity_xyz_m_s)
			indeterminate = forward.length() < 0.01
			if indeterminate:
				forward = -previous_basis.z if i > 0 else initial_tangent
			var reference_up := up
			if absf(forward.normalized().dot(up)) > 0.995:
				var tangent := initial_tangent - up * initial_tangent.dot(up)
				if tangent.length_squared() < 1.0e-8:
					tangent = Vector3.UP.cross(up)
				reference_up = tangent.normalized()
			vessel_basis = Basis.looking_at(forward.normalized(), reference_up)
			if native:
				# Only old exports lack a kernel attitude; retain their visual-only guidance.
				var bank_deg := clampf(rad_to_deg(atan2(float(sample.get("lateral_acceleration_m_s2", 0.0)), 9.81)), -35.0, 35.0)
				vessel_basis = vessel_basis.rotated(forward.normalized(), deg_to_rad(bank_deg))
				if i > 0:
					var previous_q := previous_basis.get_rotation_quaternion()
					var target_q := vessel_basis.get_rotation_quaternion()
					var elapsed_real_s := (float(sample.elapsed_ms) - previous_elapsed_ms) / (1000.0 * _time_rate)
					var max_turn := deg_to_rad(float(settings.camera_leave.turn_deg_s) * maxf(elapsed_real_s, 0.0))
					var angle := previous_q.angle_to(target_q)
					if angle > max_turn and angle > 0.0:
						vessel_basis = Basis(previous_q.slerp(target_q, max_turn / angle))
		previous_basis = vessel_basis
		previous_elapsed_ms = float(sample.elapsed_ms)
		# The experimental cockpit is fixed to the derived ship visual frame.
		# Captured flights keep their independently recorded camera quaternion.
		var camera_basis := vessel_basis
		frames.append({"elapsed_ms": float(sample.get("elapsed_ms", 0.0)),
			"basis": camera_basis, "vessel_basis": vessel_basis, "up": up,
			"angles": horizon_angles(camera_basis, up),
			"vessel_angles": [] if indeterminate else horizon_angles(vessel_basis, up),
			"orientation_source": "kernel_bounded_kinematic_attitude" if physical_attitude else "guidance_from_kernel_native_xyz_pva" if native else "derived_from_kernel_3d_ground_velocity",
			"orientation_indeterminate": indeterminate,
			"kernel_kinematic_attitude_available": physical_attitude,
			"physical_attitude_available": false})


static func _xyz_to_scene(value: Array) -> Vector3:
	return Vector3(float(value[0]), float(value[2]), -float(value[1]))


static func _capture_frame(sample: Dictionary) -> Dictionary:
	var q: Variant = sample.get("visual_camera_quaternion_xyzw")
	if not q is Array or q.size() != 4:
		return {}
	var quaternion := Quaternion(float(q[0]), float(q[1]), float(q[2]), float(q[3]))
	if quaternion.length_squared() < 1.0e-12:
		return {}
	var basis := Basis(quaternion.normalized())
	var radial := Vector3.ZERO
	var nearest := INF
	for body: Dictionary in sample.get("rendered_bodies", []):
		var offset: Variant = body.get("scene_offset_xyz_m")
		if not offset is Array or offset.size() != 3:
			continue
		var direction := Vector3(float(offset[0]), float(offset[1]), float(offset[2]))
		var distance := float(body.get("distance_m", INF))
		var ratio := float(body.get("scale_ratio", 0))
		if ratio <= 0.0:
			continue
		var height := absf(distance - float(body.get("scene_radius_m", 0)) / ratio)
		if height < nearest:
			nearest = height
			radial = -direction
	var frame := {"basis": basis, "up": radial.normalized(), "angles": horizon_angles(basis, radial)}
	var vessel_q: Variant = sample.get("visual_vessel_quaternion_xyzw")
	if vessel_q is Array and vessel_q.size() == 4:
		var visual_vessel := Quaternion(float(vessel_q[0]), float(vessel_q[1]), float(vessel_q[2]), float(vessel_q[3]))
		if visual_vessel.length_squared() > 1.0e-12:
			var vessel_basis := Basis(visual_vessel.normalized())
			frame["vessel_basis"] = vessel_basis
			frame["vessel_angles"] = horizon_angles(vessel_basis, radial)
	return frame


static func horizon_angles(basis: Basis, radial: Vector3) -> Array:
	if radial.length_squared() < 1.0e-12:
		return []
	var up := radial.normalized()
	var forward := -basis.z.normalized()
	var pitch := rad_to_deg(asin(clampf(forward.dot(up), -1.0, 1.0)))
	var horizon_up := up - forward * up.dot(forward)
	# Near vertical, Euler roll is numerically ill-conditioned; do not present it as a measurement.
	if horizon_up.length() < sin(deg_to_rad(5.0)):
		return [pitch, null, null]
	var bank := rad_to_deg(horizon_up.normalized().signed_angle_to(basis.y.normalized(), forward))
	var horizontal := (forward - up * forward.dot(up)).normalized()
	var north := Vector3.UP - up * up.dot(Vector3.UP)
	var heading: Variant = null
	if north.length_squared() > 1.0e-10:
		var east := north.normalized().cross(up).normalized()
		heading = fposmod(rad_to_deg(atan2(horizontal.dot(east), horizontal.dot(north.normalized()))), 360.0)
	return [pitch, bank, heading]
