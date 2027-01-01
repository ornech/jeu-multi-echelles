extends SceneTree
## Targeted smoke test for the opt-in local XYZ route and its Godot presentation.

const Calibrator := preload("res://calibrator/calibrator.tscn")
const NavRadarHud := preload("res://calibrator/nav_radar_hud.gd")
const VisualAttitude := preload("res://calibrator/visual_attitude.gd")


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var sphere_center := Vector3(0, 0, -1200)
	for direction: Vector3 in NavRadarHud.limb_directions(sphere_center, 1000):
		var distance_to_ray := sphere_center.cross(direction).length()
		if absf(distance_to_ray - 1000.0) > 0.001:
			_fail("HUD limb is not tangent to the body")
			return
	var east_heading: Array = VisualAttitude.horizon_angles(Basis.IDENTITY, Vector3.RIGHT)
	if absf(float(east_heading[2]) - 90.0) > 0.001:
		_fail("HUD heading convention must read east as 090")
		return
	var near_vertical_angles: Array = VisualAttitude.horizon_angles(
		Basis.looking_at(Vector3.UP, Vector3.FORWARD), Vector3.UP)
	if near_vertical_angles[1] != null or near_vertical_angles[2] != null:
		_fail("Euler roll and heading must be marked indeterminate near vertical")
		return
	root.size = Vector2i(1600, 900)
	var view := Calibrator.instantiate()
	root.add_child(view)
	for i in 900:
		await process_frame
		if view.catalog_request_id == -1 and view.from_field.item_count > 1:
			break
	if view.from_field.item_count <= 1:
		_fail("catalogue did not load")
		return
	if view.transit_profile.item_count != 5 \
			or int(view.transit_profile.get_item_metadata(4).acceleration) != 196200:
		_fail("experimental transit profile selector must expose T1–T5 net acceleration caps")
		return
	if view.local_3d_enabled.get_parent() != view.recalculate_button.get_parent():
		_fail("the local 3d selector must remain visible beside Recalculate")
		return
	var saved_clearance: float = view.clearance.value
	for requested_clearance in [1.0, 2.0, 5.0, 10.0, 15.0]:
		view.clearance.value = requested_clearance
		if view.clearance.value != requested_clearance:
			_fail("calibrator must accept the requested contour clearance without a UI floor")
			return
	view.clearance.value = saved_clearance
	for pair in [["Base de Baïkonour", "Base de Kourou"],
			["Base de Baïkonour", "Base de Malindi"],
			["Colonie de Shackleton", "Colonie de Malapert"],
			["Colonie de Cérès", "Colonie d'Ahuna"]]:
		var origin := -1
		for i in view.from_field.item_count:
			if view.from_field.get_item_text(i) == pair[0]:
				origin = i
		if origin < 0:
			_fail("missing source " + pair[0])
			return
		view.from_field.select(origin)
		view._refresh_destinations()
		var destination := -1
		for i in view.to_field.item_count:
			if view.to_field.get_item_text(i) == pair[1]:
				destination = i
		if destination < 0:
			_fail("missing destination " + pair[1])
			return
		view.to_field.select(destination)
		if not view.local_3d_enabled.button_pressed:
			view.local_3d_enabled.button_pressed = true
		else:
			view._recalculate()
		for i in 12000:
			await process_frame
			if not view.busy:
				break
		if view.busy or view.state.current_local_3d().is_empty():
			_fail("local 3d route failed: " + view.status.text)
			return
		var local: Dictionary = view.state.current_local_3d()
		if str(local.get("source", "")) != "kernel_native_xyz_spline" or float(local.get("waypoint_offset_deg", 1.0)) != 0.0:
			_fail("default comparison must select the native XYZ direct route")
			return
		var via_found := false
		var via_index := -1
		var projected_found := false
		for index in view.state.trajectories.size():
			var trajectory: Dictionary = view.state.trajectories[index]
			var candidate: Dictionary = trajectory.get("local_3d", {})
			if str(candidate.get("source", "")) == "kernel_native_xyz_spline" and float(candidate.get("waypoint_offset_deg", 0.0)) != 0.0:
				via_found = float(candidate.get("maximum_cross_track_m", 0.0)) > float(candidate.get("body_radius_m", 0)) * 0.01
				via_index = index
			if not candidate.is_empty() and str(candidate.get("source", "")) != "kernel_native_xyz_spline":
				projected_found = true
		if not via_found or not projected_found:
			_fail("missing physical waypoint deviation or historical great-circle comparison")
			return
		var direct_index: int = view.state.selected_trajectory
		var via_local: Dictionary = view.state.trajectories[via_index].get("local_3d", {})
		var via_samples: Array = via_local.get("samples", [])
		var direct_samples: Array = local.samples
		if direct_samples.is_empty() or not direct_samples[0].has("attitude_quaternion_xyzw"):
			_fail("native XYZ kernel attitude is missing")
			return
		var observed_phases := {}
		for phase_sample: Dictionary in direct_samples:
			observed_phases[str(phase_sample.get("phase", ""))] = true
		var expected_phases := ["D1_vertical_clearance", "D3_departure_acceleration", "D4_xyz_route"]
		if float(local.get("alignment_duration_ms", 0.0)) > 0.0:
			expected_phases.append("D2_heading_alignment")
		for expected_phase: String in expected_phases:
			if not observed_phases.has(expected_phase):
				_fail("native route is missing phase " + expected_phase)
				return
		if float(local.get("maximum_initial_departure_acceleration_m_s2", 0.0)) < 1.95:
			_fail("the two-second D3 departure ramp does not use the authorized 2 m/s²")
			return
		if pair[0] == "Colonie de Cérès":
			var max_radial_attitude_deg := 0.0
			for phase_sample: Dictionary in direct_samples:
				if str(phase_sample.get("phase", "")) != "D4_xyz_route":
					continue
				var attitude_values: Array = phase_sample.attitude_quaternion_xyzw
				var attitude_q := Quaternion(attitude_values[0], attitude_values[1], attitude_values[2], attitude_values[3])
				var forward: Vector3 = attitude_q * Vector3.FORWARD
				var position_values: Array = phase_sample.position_body_fixed_xyz_m
				var radial_up := Vector3(position_values[0], position_values[1], position_values[2]).normalized()
				max_radial_attitude_deg = maxf(max_radial_attitude_deg,
					absf(rad_to_deg(asin(clampf(forward.dot(radial_up), -1.0, 1.0)))))
			if max_radial_attitude_deg < 5.0:
				_fail("Ceres to Ahuna D4 attitude still holds near the horizon")
				return
		var lift_end_ms := 11000.0
		var alignment_end_ms := lift_end_ms + float(local.get("alignment_duration_ms", 0.0))
		for sample: Dictionary in direct_samples:
			var elapsed_ms := float(sample.get("elapsed_ms", -1.0))
			if elapsed_ms < 0.0 or elapsed_ms > alignment_end_ms:
				continue
			var relative_ground_velocity: Array = sample.get("ground_velocity_xyz_m_s", [])
			if relative_ground_velocity.size() != 3 or Vector3(relative_ground_velocity[0], relative_ground_velocity[1], relative_ground_velocity[2]).length() > 5.0001:
				_fail("relative dock speed exceeds the D1 cap before alignment ends")
				return
			if elapsed_ms >= lift_end_ms and Vector3(relative_ground_velocity[0], relative_ground_velocity[1], relative_ground_velocity[2]).length() > 1.0e-5:
				_fail("horizontal departure movement starts before D2 alignment ends")
				return
		var d1_max_speed := 0.0
		for sample: Dictionary in direct_samples:
			if float(sample.get("elapsed_ms", -1.0)) <= lift_end_ms:
				var lift_velocity: Array = sample.get("ground_velocity_xyz_m_s", [])
				d1_max_speed = maxf(d1_max_speed, Vector3(lift_velocity[0], lift_velocity[1], lift_velocity[2]).length())
		view.state.selected_trajectory = via_index
		view.state.data_revision += 1
		var maximum_visual_bank := 0.0
		var via_frames: Array = view.state.visual_frames()
		for sample_index: int in [0, int(via_samples.size() / 2), via_samples.size() - 1]:
			var attitude_sample: Dictionary = via_samples[sample_index]
			var attitude_q: Array = attitude_sample.attitude_quaternion_xyzw
			var kernel_forward: Vector3 = Quaternion(attitude_q[0], attitude_q[1], attitude_q[2], attitude_q[3]) * Vector3.FORWARD
			var expected_forward := VisualAttitude._xyz_to_scene([kernel_forward.x, kernel_forward.y, kernel_forward.z]).normalized()
			var displayed_forward: Vector3 = -via_frames[sample_index].vessel_basis.z.normalized()
			if displayed_forward.dot(expected_forward) < 0.999:
				printerr("forward mismatch sample ", sample_index, ": expected ", expected_forward,
					" got ", displayed_forward, " dot ", displayed_forward.dot(expected_forward))
				_fail("Godot vessel forward axis disagrees with the kernel quaternion")
				return
		for frame_index in via_frames.size():
			var frame: Dictionary = via_frames[frame_index]
			var angles: Array = frame.get("vessel_angles", [])
			if angles.size() != 3:
				continue
			if angles[1] != null:
				if absf(float(angles[1])) > maximum_visual_bank:
					maximum_visual_bank = absf(float(angles[1]))
		var visual_headings := []
		for frame_index in via_frames.size():
			if float(via_frames[frame_index].get("elapsed_ms", 0.0)) < alignment_end_ms:
				continue
			var probe: Array = via_frames[frame_index].get("vessel_angles", [])
			if probe.size() == 3 and probe[2] != null:
				visual_headings.append(float(probe[2]))
		var heading_change := 0.0
		if visual_headings.size() >= 2:
			for index in range(1, visual_headings.size()):
				heading_change = maxf(heading_change, absf(wrapf(visual_headings[index] - visual_headings[0], -180.0, 180.0)))
			print(pair[0], " → ", pair[1], ": heading change ", heading_change,
			"°, bank max ", maximum_visual_bank, "°; kernel quaternion matches displayed nose")
		print("D1: ", direct_samples.filter(func(sample: Dictionary) -> bool: return sample.phase == "D1_vertical_clearance").size(),
			" samples, max surface-relative speed ", d1_max_speed, " m/s; D2: ",
			local.get("alignment_delta_deg", "—"), "° in ",
			float(local.get("alignment_duration_ms", 0.0)) / 1000.0, " s; D3 first-2-s max acceleration ",
			local.get("maximum_initial_departure_acceleration_m_s2", "—"), " m/s²")
		if maximum_visual_bank < 0.1 or heading_change < 1.0:
			_fail("native 3D guidance did not change heading and bank")
			return
		if not via_frames[mini(1, via_frames.size() - 1)].get("kernel_kinematic_attitude_available", false):
			_fail("native 3D presentation is not using the kernel attitude quaternion")
			return
		view.state.selected_trajectory = direct_index
		view.state.data_revision += 1
		view.state.current_sample = mini(20, direct_samples.size() - 1)
		view._update_live_values()
		if not view.live_values.text.contains("Longitudinale signée") or not view.live_values.text.contains("Caméra fixe au vaisseau"):
			_fail("native XYZ live indicators do not identify signed speed and ship-relative camera")
			return
		view.state.selected_trajectory = direct_index
		view.state.data_revision += 1
		var frames: Array = view.state.visual_frames()
		var middle := int(frames.size() / 2)
		if frames.size() != local.samples.size() or not frames[middle].has("basis"):
			_fail("local 3d camera sequence incomplete")
			return
		if not frames[middle].basis.is_equal_approx(frames[middle].vessel_basis):
			_fail("local 3d camera must remain fixed to the ship visual frame")
			return
		view.state.current_sample = middle
		view._select_view("cockpit")
		view.cockpit.present(view.state)
		if view.cockpit.hud.snapshot.is_empty() or view.cockpit.hud_records.is_empty():
			_fail("cockpit HUD did not receive the replayed sample")
			return
		var hud_record: Dictionary = view.cockpit.hud_records.get(view.state.current_sample, {})
		if hud_record.get("kernel_phase", "") == "" \
				or not hud_record.has("kernel_angular_velocity_xyz_deg_s") \
				or not hud_record.has("kernel_angular_acceleration_xyz_deg_s2") \
				or not hud_record.has("kernel_signed_longitudinal_speed_m_s") \
				or hud_record.get("kernel_thrust_command_available", true):
			_fail("HUD trace must carry phase and angular/signed-speed telemetry, and must not invent a thrust command")
			return
		var contacts: Array = view.cockpit.hud.snapshot.contacts
		if contacts.is_empty() or not contacts[0].has("distance_m"):
			_fail("cockpit HUD lost the measured destination contact")
			return
		if not view.cockpit.source.contains("Noyau XYZ natif"):
			_fail("cockpit did not use XYZ placement")
			return
		print(pair[0], " → ", pair[1], ": ", local.duration_ms,
			" ms, endpoint error ", local.endpoint_error_m,
			", altitude min ", local.minimum_altitude_m, " m")
		view._select_view("global")
		await process_frame
		if pair[1] == "Base de Kourou" and "--visual-review" in OS.get_cmdline_user_args():
			var trace_path: String = view.cockpit.export_hud_trace(view.state)
			if trace_path.is_empty() or not FileAccess.file_exists(trace_path):
				_fail("HUD diagnostic trace was not exported")
				return
			view.state.current_sample = mini(10, local.samples.size() - 1)
			view._select_view("cockpit")
			view._update_timeline()
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-j6-hud-depart.png")
			view._select_view("global")
			view._update_timeline()
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-j6-trajectory.png")
			view.analyzed_profile.select(via_index)
			view.analyzed_profile.item_selected.emit(via_index)
			view.state.current_sample = int(view.state.sample_count() / 2)
			view._update_timeline()
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-j6-native-waypoint.png")
			view.analyzed_profile.select(via_index - 1)
			view.analyzed_profile.item_selected.emit(via_index - 1)
			view._select_view("cockpit")
			view.state.current_sample = mini(100, local.samples.size() - 1)
			view._update_timeline()
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-j6-cockpit.png")
			view.state.current_sample = mini(200, local.samples.size() - 1)
			view._update_timeline()
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-j6-cockpit-later.png")
			view.state.current_sample = maxi(local.samples.size() - 250, 0)
			view._update_timeline()
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-j6-hud-approach.png")
			view.parameters_panel.hide()
			view.instruments_panel.hide()
			view.charts_panel.hide()
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-j6-hud-wide.png")
			view.state.current_sample = maxi(local.samples.size() - 100, 0)
			view._update_timeline()
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-j6-hud-berth.png")
	if view.from_field.selected < 0 or view.to_field.selected < 0:
		_fail("Ceres → Ahuna must remain selected for the T5 profile check")
		return
	var ceres_t1 := float(view.state.current_local_3d().get("duration_ms", 0.0))
	view.transit_profile.select(4)
	view._recalculate()
	for i in 12000:
		await process_frame
		if not view.busy:
			break
	var ceres_t5: Dictionary = view.state.current_local_3d()
	if view.busy or ceres_t5.is_empty() \
			or absf(float(ceres_t5.get("acceleration_limit_m_s2", 0.0)) - 196.2) > 0.001 \
			or float(ceres_t5.get("duration_ms", INF)) >= ceres_t1:
		_fail("T5 profile must reach the native XYZ kernel and shorten Ceres → Ahuna")
		return
	print("Cérès → Ahuna Godot profile T1 → T5: ", ceres_t1 / 1000.0,
		" s → ", float(ceres_t5.duration_ms) / 1000.0,
		" s; T5 cap ", ceres_t5.acceleration_limit_m_s2, " m/s²")
	print("J6.3 Godot native XYZ and projected comparison: OK")
	view.queue_free()
	quit()


func _fail(reason: String) -> void:
	printerr("J6.3 Godot local 3D: ", reason)
	quit(1)
