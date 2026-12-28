extends RefCounted
## Deterministic preview of the existing windshield steering, and local horizon measurements.

const Windshield := preload("res://pilot/windshield.gd")
const SkyState := preload("res://pilot/sky_state.gd")
var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/pilote.json"))
var frames: Array[Dictionary] = []


func rebuild(diagnostic: Dictionary, capture: Dictionary, captured: bool) -> void:
	frames.clear()
	var samples: Array = capture.get("samples", []) if captured else diagnostic.get("samples", [])
	var shown := Vector2.ZERO
	var turn_rate := 0.0
	var roll := 0.0
	var roll_rate := 0.0
	var level := 0.0
	var previous_ms := 0.0
	var sky := SkyState.new()
	sky.aim_settings = settings.aim
	var body: Variant = diagnostic.get("body")
	for sample: Dictionary in samples:
		if captured:
			frames.append(_capture_frame(sample))
			continue
		var position := Vector2(float(sample.position_x_m), float(sample.position_y_m))
		var aim := Vector2(float(sample.velocity_x_mm_s), float(sample.velocity_y_mm_s)).normalized()
		if aim.is_zero_approx():
			aim = shown if not shown.is_zero_approx() else position.normalized()
		if aim.is_zero_approx():
			aim = Vector2.RIGHT
		var radial := Vector2.ZERO
		if body is Dictionary:
			radial = position - Vector2(float(body.center_x_m), float(body.center_y_m))
			if not radial.is_zero_approx():
				aim = sky._framed(aim, radial.normalized() * maxf(radial.length(), float(body.radius_m) + float(settings.eye_m)), float(body.radius_m), float(settings.aim.horizon_deg))
		var elapsed := float(sample.elapsed_ms)
		var dt := (elapsed - previous_ms) / 24.0
		var leaving := elapsed < float(settings.camera_leave.for_s) * 24000.0
		var rate := float(settings.camera_leave.turn_deg_s if leaving else settings.camera_turn_deg_s)
		var gain := float(settings.camera_leave.gain_deg_s2 if leaving else settings.camera_gain_deg_s2)
		if frames.is_empty():
			shown = aim
			level = Windshield.level(shown, -radial, level)
			roll = level
		else:
			var turn := Windshield.swung(rad_to_deg(shown.angle_to(aim)), turn_rate, dt, rate, gain)
			shown = shown.rotated(deg_to_rad(turn[0])).normalized()
			turn_rate = turn[1]
			level = Windshield.level(shown, -radial, level)
			var bank := Windshield.swung(level - roll, roll_rate, dt, rate, gain)
			roll += bank[0]
			roll_rate = bank[1]
		var basis := Basis.looking_at(Windshield.in_scene(shown), Windshield.upright(shown, roll))
		var up := Windshield.in_scene(radial).normalized()
		frames.append({"basis": basis, "up": up, "angles": horizon_angles(basis, up)})
		previous_ms = elapsed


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
	return {"basis": basis, "up": radial.normalized(), "angles": horizon_angles(basis, radial)}


static func horizon_angles(basis: Basis, radial: Vector3) -> Array:
	if radial.length_squared() < 1.0e-12:
		return []
	var up := radial.normalized()
	var forward := -basis.z.normalized()
	var pitch := rad_to_deg(asin(clampf(forward.dot(up), -1.0, 1.0)))
	var horizon_up := up - forward * up.dot(forward)
	# Within one degree of the vertical, the horizon supplies an unstable roll reference.
	if horizon_up.length() < sin(deg_to_rad(1.0)):
		return [pitch, null, null]
	var bank := rad_to_deg(horizon_up.normalized().signed_angle_to(basis.y.normalized(), forward))
	var horizontal := (forward - up * forward.dot(up)).normalized()
	var north := Vector3.UP - up * up.dot(Vector3.UP)
	var heading: Variant = null
	if north.length_squared() > 1.0e-10:
		heading = fposmod(rad_to_deg(north.normalized().signed_angle_to(horizontal, up)), 360.0)
	return [pitch, bank, heading]
