extends "res://pilot/windshield.gd"
## Offline use of the game's sky renderer. Captures supply the recorded camera and body placement.

const NavRadarHud := preload("res://calibrator/nav_radar_hud.gd")

var last_index := -1
var source := ""
var replay_signature := ""
var rotation_catalogue := {}
var hud: Control
var hud_records: Dictionary = {}


func _init() -> void:
	super(JSON.parse_string(FileAccess.get_file_as_string("res://data/pilote.json")))
	hud = NavRadarHud.new()
	hud.name = "NavRadarHud"
	hud.field_of_view_deg = float(settings.get("field_of_view", 80.0))
	add_child(hud)
	hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var path := Repository.root().path_join("data/catalogue/corps.json")
	var catalogue: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if catalogue is Array:
		for body: Dictionary in catalogue:
			if body.get("rotation_par_jour") != null and body.get("rotation_initiale") != null:
				rotation_catalogue[str(body.designation)] = {"rotation_ndeg_per_day": body.rotation_par_jour, "rotation_initial_ndeg": body.rotation_initiale}


func present(state: RefCounted) -> void:
	var samples: Array = state.playback_samples()
	if samples.is_empty():
		source = "Calculer un vol ou importer une capture"
		hud.present({})
		hide()
		return
	show()
	var index: int = clampi(state.current_sample, 0, samples.size() - 1)
	var sample: Dictionary = samples[index]
	var diagnostic: Dictionary = state.current_diagnostic()
	var signature: String = str(state.capture_active) + str(state.data_revision)
	if signature == replay_signature and index == last_index:
		return
	if signature != replay_signature:
		hud_records.clear()
	replay_signature = signature
	var frame: Dictionary = state.visual_frame(index)
	if not frame.has("basis"):
		hide()
		source = "Orientation caméra absente"
		hud.present({})
		return
	var basis: Basis = frame.basis
	var local: Dictionary = state.current_local_3d()
	var placed: Array = _placed_for(sample, local, diagnostic, state.capture_active)
	if state.capture_active:
		source = "Caméra capturée • placement des astres enregistré"
	elif not local.is_empty():
		source = "Noyau XYZ natif • caméra solidaire du guidage visuel • rotation astronomique seule" if str(local.get("source", "")) == "kernel_native_xyz_spline" else "Noyau 3D projeté • caméra solidaire du vaisseau dérivé • rotation astronomique seule"
	else:
		source = "Visée et rotation Godot rejouées • décor spatial approximé"
	camera.basis = basis
	var seen := {}
	var scene_bodies: Array[Dictionary] = []
	var ground := {}
	var nearest := INF
	for item: Dictionary in placed:
		var key := str(item.body)
		var radius := float(item.scene_radius_m)
		if radius <= 0.0:
			continue
		var sphere: MeshInstance3D = spheres.get(key)
		if sphere == null:
			sphere = _sphere(key, radius / maxf(float(item.get("scale_ratio", 1.0)), 1.0e-12))
			spheres[key] = sphere
		var offset: Array = item.scene_offset_xyz_m
		sphere.position = Vector3(float(offset[0]), float(offset[1]), float(offset[2]))
		var time_ms := float(sample.get("simulation_ms", float(diagnostic.get("departure_ms", 0)) + state.elapsed_ms(sample)))
		var spin := SkyState.spin(rotation_catalogue.get(key, {}), time_ms)
		sphere.basis = globe(key, {"spin": spin, "lean": Basis.IDENTITY}).scaled(Vector3.ONE * radius)
		sphere.mesh.material.set_shader_parameter("sunward", (sphere.basis.inverse() * _light.global_basis.z).normalized())
		seen[key] = true
		var ratio := float(item.get("scale_ratio", 1.0))
		if ratio > 0.0 and local.is_empty():
			var planar := Vector2(float(offset[0]), -float(offset[2]))
			var physical_radius := radius / ratio
			var height := maxf((planar.length() - radius) / ratio, float(settings.eye_m))
			scene_bodies.append({"body": key, "offset": planar, "ratio": ratio})
			if height < nearest and planar.length() > 0.0:
				nearest = height
				ground = {"body": key, "height_m": height, "radius_m": physical_radius,
					"turned": 0.0, "from_base": Vector2(-planar.angle() * physical_radius, 0.0),
					"whole": 0.0, "base": ""}
	for key: String in spheres.keys():
		if not seen.has(key):
			spheres[key].visible = false
		else:
			spheres[key].visible = true
	if local.is_empty():
		_show_ground({"ground": ground, "bodies": scene_bodies}, [], int(state.elapsed_ms(sample) / state.time_rate()))
	else:
		_show_local_3d_ground(local, sample, str(diagnostic.get("body", {}).get("designation", "")))
	var hud_data := _hud_snapshot(state, sample, frame, placed, local, diagnostic)
	hud.present(hud_data)
	hud_records[index] = _hud_record(state, sample, frame, hud_data)
	last_index = index


func _placed_for(sample: Dictionary, local: Dictionary, diagnostic: Dictionary,
		captured: bool) -> Array:
	if captured:
		return sample.get("rendered_bodies", [])
	var placed: Array = []
	var body: Dictionary = diagnostic.get("body", {})
	if body.is_empty():
		return placed
	var radius := float(local.get("body_radius_m", body.get("radius_m", 0)))
	var radial := Vector3.ZERO
	if not local.is_empty():
		var position: Array = sample.get("position_xyz_m", [])
		if position.size() != 3:
			return placed
		radial = _scene_xyz(position)
	else:
		radial = in_scene(Vector2(float(sample.position_x_m) - float(body.center_x_m),
			float(sample.position_y_m) - float(body.center_y_m)))
		if radial.length() < radius + float(settings.eye_m):
			radial = radial.normalized() * (radius + float(settings.eye_m))
	var ratio := float(settings.bounded_m) / (radial.length() + float(settings.bounded_m))
	var offset := -radial * ratio
	placed.append({"body": body.designation,
		"scene_offset_xyz_m": [offset.x, offset.y, offset.z],
		"scene_radius_m": radius * ratio, "scale_ratio": ratio})
	return placed


func _hud_snapshot(state: RefCounted, sample: Dictionary, frame: Dictionary,
		placed: Array, local: Dictionary, diagnostic: Dictionary) -> Dictionary:
	var up: Vector3 = frame.get("up", Vector3.ZERO)
	var velocity: Variant = null
	var acceleration: Variant = null
	if not local.is_empty():
		velocity = _scene_xyz(sample.get("ground_velocity_xyz_m_s", []))
		acceleration = _scene_xyz(sample.get("acceleration_xyz_m_s2", []))
	elif state.capture_active:
		velocity = _scene_xy(sample.get("ground_velocity_xy_m_s"))
		acceleration = _scene_xy(sample.get("course_acceleration_m_s2"))
	elif diagnostic.has("body"):
		var body: Dictionary = diagnostic.body
		var omega := deg_to_rad(float(rotation_catalogue.get(str(body.get("designation", "")), {}).get("rotation_ndeg_per_day", 0)) / 1.0e9) / 86400.0
		var x := float(sample.position_x_m) - float(body.center_x_m)
		var y := float(sample.position_y_m) - float(body.center_y_m)
		velocity = in_scene(Vector2(float(sample.velocity_x_mm_s) / 1000.0 + omega * y,
			float(sample.velocity_y_mm_s) / 1000.0 - omega * x))
	var body_data: Array[Dictionary] = []
	for placed_body: Dictionary in placed:
		var offset: Array = placed_body.get("scene_offset_xyz_m", [])
		if offset.size() != 3:
			continue
		var center := Vector3(float(offset[0]), float(offset[1]), float(offset[2]))
		var radius := float(placed_body.get("scene_radius_m", 0))
		if not local.is_empty() and center.length() <= radius and center.length() > 0.0:
			center = center.normalized() * (radius + float(settings.eye_m) * float(placed_body.get("scale_ratio", 1.0)))
		body_data.append({"name": str(placed_body.get("body", "")), "offset": center, "radius": radius})
	var contacts: Array[Dictionary] = []
	if not local.is_empty() and sample.has("position_xyz_m"):
		var latitude := deg_to_rad(float(local.arrival_latitude_ndeg) / 1.0e9)
		var longitude := deg_to_rad(float(local.arrival_longitude_ndeg) / 1.0e9)
		var spin := deg_to_rad((float(local.rotation_initial_ndeg) + float(local.rotation_ndeg_per_day) \
			* (float(diagnostic.get("departure_ms", 0)) + float(sample.elapsed_ms)) / 86400000.0) / 1.0e9)
		var angle := longitude + spin
		var radius := float(local.body_radius_m)
		var destination := Vector3(radius * cos(latitude) * cos(angle), radius * sin(latitude),
			-radius * cos(latitude) * sin(angle))
		var toward: Vector3 = destination - _scene_xyz(sample.position_xyz_m)
		contacts.append({"kind": "base", "name": str(state.route_to), "destination": true,
			"direction": toward, "distance_m": toward.length()})
	var ship_basis: Basis = frame.get("vessel_basis", frame.basis)
	var valid_ship := frame.has("vessel_basis") and not bool(frame.get("orientation_indeterminate", false))
	var vertical: Variant = null
	if velocity is Vector3 and up.length_squared() > 0.5:
		vertical = velocity.dot(up.normalized())
	return {"camera_basis": frame.basis, "vessel_basis": ship_basis, "up": up,
		"ship_orientation_valid": valid_ship,
		"ship_angles": frame.get("vessel_angles", []),
		"orientation_source": str(frame.get("orientation_source", "captured_visual" if state.capture_active else "godot_replay")),
		"ground_velocity": velocity, "acceleration": acceleration,
		"altitude_m": sample.get("altitude_m"), "vertical_speed_m_s": vertical,
		"bodies": body_data, "contacts": contacts}


static func _scene_xyz(value: Variant) -> Variant:
	if value is Array and value.size() == 3:
		return Vector3(float(value[0]), float(value[2]), -float(value[1]))
	return null


static func _scene_xy(value: Variant) -> Variant:
	if value is Array and value.size() == 2:
		return in_scene(Vector2(float(value[0]), float(value[1])))
	return null


static func _vec(value: Variant) -> Variant:
	if value is Vector3:
		return [value.x, value.y, value.z]
	return null


static func _quat(value: Basis) -> Array:
	var q := value.get_rotation_quaternion()
	return [q.x, q.y, q.z, q.w]


func _hud_record(state: RefCounted, sample: Dictionary, frame: Dictionary,
		data: Dictionary) -> Dictionary:
	var ground: Variant = data.ground_velocity
	var local: Dictionary = state.current_local_3d()
	var native_xyz := str(local.get("source", "")) == "kernel_native_xyz_spline"
	var direction: Variant = null
	var displayed_signed_longitudinal_speed: Variant = null
	if ground is Vector3 and ground.length() >= NavRadarHud.MIN_DIRECTION_M_S:
		direction = _vec(ground.normalized())
		displayed_signed_longitudinal_speed = (-data.vessel_basis.z.normalized()).dot(ground)
	var kernel_position: Variant = sample.get("position_xyz_m", sample.get("course_position_m"))
	var kernel_velocity: Variant = sample.get("velocity_xyz_m_s", sample.get("course_velocity_m_s"))
	var kernel_acceleration: Variant = sample.get("acceleration_xyz_m_s2")
	if not state.capture_active and not sample.has("position_xyz_m"):
		kernel_position = [sample.get("position_x_m"), sample.get("position_y_m"), 0.0]
		kernel_velocity = [float(sample.get("velocity_x_mm_s", 0)) / 1000.0,
			float(sample.get("velocity_y_mm_s", 0)) / 1000.0, 0.0]
		var segments: Array = state.current_diagnostic().get("segments", [])
		var segment_index := int(sample.get("segment_index", -1))
		if segment_index >= 0 and segment_index < segments.size():
			var segment: Dictionary = segments[segment_index]
			kernel_acceleration = [float(segment.get("thrust_x_nm_s2", 0)) / 1.0e9,
				float(segment.get("thrust_y_nm_s2", 0)) / 1.0e9, 0.0]
	return {"sample_index": state.current_sample, "elapsed_real_s": state.current_real_seconds(sample),
		"elapsed_simulated_ms": state.elapsed_ms(sample),
		"kernel_position_xyz_m": kernel_position,
		"kernel_position_body_fixed_xyz_m": sample.get("position_body_fixed_xyz_m"),
		"kernel_velocity_xyz_m_s": kernel_velocity,
		"kernel_ground_velocity_xyz_m_s": sample.get("ground_velocity_xyz_m_s"),
		"kernel_acceleration_xyz_m_s2": kernel_acceleration,
		"kernel_thrust_command_xyz_m_s2": sample.get("thrust_command_xyz_m_s2"),
		"kernel_thrust_command_available": sample.has("thrust_command_xyz_m_s2"),
		"kernel_thrust_direction_xyz": sample.get("thrust_direction_xyz"),
		"kernel_thrust_direction_estimate_xyz": sample.get("thrust_direction_xyz"),
		"kernel_thrust_direction_semantics": "derived from kinematic acceleration; not a force command" if native_xyz else "unavailable",
		"kernel_phase": sample.get("phase"),
		"kernel_attitude_quaternion_xyzw": sample.get("attitude_quaternion_xyzw"),
		"kernel_angular_velocity_xyz_deg_s": sample.get("angular_velocity_xyz_deg_s"),
		"kernel_angular_acceleration_xyz_deg_s2": sample.get("angular_acceleration_xyz_deg_s2"),
		"kernel_signed_longitudinal_speed_m_s": sample.get("signed_longitudinal_speed_m_s"),
		"displayed_signed_longitudinal_speed_m_s": displayed_signed_longitudinal_speed,
		"kernel_longitudinal_source": "kernel_quaternion_dot_surface_velocity" if sample.has("signed_longitudinal_speed_m_s") else "unavailable",
		"kernel_thrust_command_kind": "unavailable_kinematic_route_only" if native_xyz else "unavailable",
		"kernel_ground_heading_deg": sample.get("ground_heading_deg"),
		"kernel_lateral_acceleration_m_s2": sample.get("lateral_acceleration_m_s2"),
		"kernel_segment_index": sample.get("segment_index"),
		"ship_visual_quaternion_xyzw": _quat(data.vessel_basis) if bool(data.ship_orientation_valid) else null,
		"camera_visual_quaternion_xyzw": _quat(data.camera_basis),
		"ship_angles_pitch_roll_heading_deg": data.ship_angles,
		"ground_velocity_scene_m_s": _vec(ground), "flight_direction_scene": direction,
		"altitude_m": data.altitude_m, "vertical_speed_m_s": data.vertical_speed_m_s,
		"orientation_source": data.orientation_source,
		"orientation_valid": data.ship_orientation_valid,
		"velocity_reference": "rotating_surface" if ground is Vector3 else "unavailable",
		"position_reference": str(state.current_local_3d().get("frame", "kernel_xy_or_capture"))}


func export_hud_trace(state: RefCounted) -> String:
	var samples: Array = state.playback_samples()
	if samples.is_empty():
		return ""
	var saved_index: int = state.current_sample
	var local: Dictionary = state.current_local_3d()
	var diagnostic: Dictionary = state.current_diagnostic()
	var frames: Array[Dictionary] = state.visual_frames()
	for i in samples.size():
		state.current_sample = i
		if i >= frames.size() or not frames[i].has("basis"):
			continue
		var sample: Dictionary = samples[i]
		var frame: Dictionary = frames[i]
		var placed := _placed_for(sample, local, diagnostic, state.capture_active)
		var hud_data := _hud_snapshot(state, sample, frame, placed, local, diagnostic)
		hud_records[i] = _hud_record(state, sample, frame, hud_data)
	state.current_sample = saved_index
	var ordered: Array[Dictionary] = []
	for i in samples.size():
		if hud_records.has(i):
			ordered.append(hud_records[i])
	var route_parameters := {}
	for key: String in ["source", "frame", "clearance_percent", "departure_lift_height_m",
			"departure_lift_duration_ms", "departure_transition_duration_ms",
			"departure_transition_peak_acceleration_m_s2", "initial_heading_deg",
			"target_heading_deg", "alignment_delta_deg", "alignment_duration_ms",
			"angular_velocity_limit_deg_s", "angular_acceleration_limit_deg_s2",
			"acceleration_limit_m_s2", "maximum_initial_departure_acceleration_m_s2"]:
		if local.has(key):
			route_parameters[key] = local[key]
	route_parameters["time_factor"] = state.time_rate()
	route_parameters["propulsive_magnitude_modelled"] = false if not local.is_empty() else null
	var folder := "user://calibrator_hud"
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(folder))
	var path := folder.path_join("hud_%d.json" % Time.get_unix_time_from_system())
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return ""
	file.store_string(JSON.stringify({"version": 1, "from": state.route_from,
		"to": state.route_to, "source": "capture" if state.capture_active else "kernel_recalculation",
		"kernel_route_source": str(local.get("source", "kernel_xy")),
		"profile_id": str(state.trajectories[state.selected_trajectory].get("profile_id", "—")) if not state.trajectories.is_empty() else "capture",
		"transit_profile_id": str(state.trajectories[state.selected_trajectory].get("transit_profile_id", "historical")) if not state.trajectories.is_empty() else "capture",
		"waypoint_offset_deg": local.get("waypoint_offset_deg"),
		"route_parameters": route_parameters,
		"samples": ordered}, "  "))
	file.close()
	return ProjectSettings.globalize_path(path)


## The game's near-ground shader, with a tangent frame built from the true XYZ
## position. Only this offline subclass uses it; the globe keeps astronomical spin.
func _show_local_3d_ground(local: Dictionary, sample: Dictionary, key: String) -> void:
	_show_ground({"ground": {}, "bodies": []}, [], 0)
	if not spheres.has(key):
		return
	var height := float(sample.altitude_m)
	var radius := float(local.body_radius_m)
	if height >= radius * LOW:
		return
	var xyz: Array = sample.position_xyz_m
	var up := Vector3(float(xyz[0]), float(xyz[2]), -float(xyz[1])).normalized()
	var east := Vector3.UP.cross(up).normalized()
	if east.length_squared() < 1.0e-8:
		east = Vector3.FORWARD.cross(up).normalized()
	var land := Basis(east, up, east.cross(up))
	var sphere: MeshInstance3D = spheres[key]
	var material: ShaderMaterial = sphere.mesh.material
	_pane.material_override = material
	_pane.visible = true
	material.set_shader_parameter("low", true)
	material.set_shader_parameter("to_land", land.inverse() * camera.basis)
	material.set_shader_parameter("to_body", sphere.basis.orthonormalized().inverse() * land)
	material.set_shader_parameter("height_m", maxf(height, float(settings.eye_m)))
	material.set_shader_parameter("radius_m", radius)
	var fixed: Array = sample.position_body_fixed_xyz_m
	var longitude := atan2(float(fixed[1]), float(fixed[0]))
	var latitude := asin(clampf(float(fixed[2]) / maxf(Vector3(float(fixed[0]), float(fixed[1]), float(fixed[2])).length(), 1.0), -1.0, 1.0))
	var initial_latitude := deg_to_rad(float(local.departure_latitude_ndeg) / 1.0e9)
	var initial_longitude := deg_to_rad(float(local.departure_longitude_ndeg) / 1.0e9)
	material.set_shader_parameter("from_base", Vector2(
		wrapf(longitude - initial_longitude, -PI, PI) * radius * cos(initial_latitude),
		(latitude - initial_latitude) * radius))
	material.set_shader_parameter("whole", 0.0)
	material.set_shader_parameter("behind", STANDING_M * float(settings.bounded_m) / (radius + height + float(settings.bounded_m)))
	material.set_shader_parameter("travelled", 0.0)
	sphere.layers = 0
	if atmospheres.has(key):
		atmospheres[key].set_shader_parameter("clear", STANDING_M * float(settings.bounded_m) / (radius + height + float(settings.bounded_m)))
	base.visible = false
