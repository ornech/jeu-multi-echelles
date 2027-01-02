extends SceneTree
## Targeted J5.4 bridge and layout smoke test.

const Calibrator := preload("res://calibrator/calibrator.tscn")
var view: Control


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var view_script := preload("res://calibrator/calibrator_view.gd")
	var old_trace := [
		{"pilot_decisions": {"steering": {"roll_target_deg": 0, "significant_change": false}}},
		{"pilot_decisions": {"steering": {"roll_target_deg": 180, "significant_change": false}}},
	]
	if view_script.next_roll_target_change(old_trace, 0) != 1 \
			or view_script.next_roll_target_change(old_trace, 1) != -1:
		_fail("Old capture roll-order changes must be navigable despite the old motion flag")
		return
	var criterion: Dictionary = view_script.old_roll_criterion({"aim_after_xy": [0.0736620426, -0.9972832799],
		"down_xy": [123.5699844, -992.3098145], "roll_target_deg": 180})
	if criterion.reason != "body_on_left" or criterion.cross_scene <= criterion.threshold_scene:
		_fail("Old capture roll order must have a numerically justified retrospective criterion")
		return
	var attitude := preload("res://calibrator/visual_attitude.gd")
	var aim := Vector3(0, 0.5, -sqrt(0.75))
	var known := Basis.looking_at(aim, Vector3.UP)
	known = Basis(aim, deg_to_rad(20.0)) * known
	var known_angles: Array = attitude.horizon_angles(known, Vector3.UP)
	if absf(float(known_angles[0]) - 30.0) > 0.01 or absf(float(known_angles[1]) - 20.0) > 0.01:
		_fail("Local horizon pitch and roll convention")
		return
	var vertical := attitude.horizon_angles(Basis.looking_at(Vector3.UP, Vector3.FORWARD), Vector3.UP)
	if vertical[1] != null:
		_fail("Roll must be indeterminate at the vertical")
		return
	if not "--visual-review" in OS.get_cmdline_user_args():
		root.size = Vector2i(1280, 720)
	view = Calibrator.instantiate()
	root.add_child(view)
	await process_frame
	if not view.initial_heading.editable or view.initial_heading_override.button_pressed:
		_fail("Initial heading must be editable without silently overriding the dock heading")
		return
	view.initial_heading.value = 108.37
	if not view.initial_heading_override.button_pressed:
		_fail("Editing the initial heading must activate its experimental override")
		return
	view.initial_heading_override.button_pressed = false
	view.initial_heading.set_value_no_signal(0.0)
	for _index in 1200:
		await process_frame
		if view.catalog_request_id == -1 and view.from_field.item_count > 1:
			break
	var from_index: int = -1
	var to_index: int = -1
	for index in view.from_field.item_count:
		if view.from_field.get_item_text(index) == "Colonie d'Ahuna":
			from_index = index
	if from_index >= 0:
		view.from_field.select(from_index)
		view._refresh_destinations()
	for index in view.to_field.item_count:
		if view.to_field.get_item_text(index) == "Colonie d'Occator":
			to_index = index
	if to_index >= 0:
		view.to_field.select(to_index)
	view._recalculate()
	for _index in 1200:
		await process_frame
		if not view.busy:
			break
	if view.busy:
		_fail("J5.4 recalculation timeout")
		return
	if view.state.trajectories.size() != 2:
		_fail("J5.4 recalculation did not return two trajectories")
		return
	if not is_equal_approx(view.state.time_rate(), 1.0):
		_fail("Calibrator must receive the current world-time rate")
		return
	view.state.imported_capture = {"metadata": {"time_rate_world_ms_per_real_ms": 24}}
	view.state.capture_active = true
	if not is_equal_approx(view.state.time_rate(), 24.0):
		_fail("A historical capture must retain its recorded rate")
		return
	view.state.capture_active = false
	view.state.imported_capture = {}
	print("J5.4 bridge: recalculation returned ", view.state.trajectories.size(), " trajectories")
	if "--visual-review" in OS.get_cmdline_user_args():
		view.sequencer_tabs.current_tab = 0
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("/tmp/sillage-sequencer.png")
	var frames: Array = view.state.visual_frames()
	var pitch_min := INF
	var pitch_max := -INF
	var roll_min := INF
	var roll_max := -INF
	var roll_change := 0.0
	var previous_roll: Variant = null
	for frame: Dictionary in frames:
		var angles: Array = frame.get("angles", [])
		if angles.size() == 3:
			pitch_min = minf(pitch_min, float(angles[0]))
			pitch_max = maxf(pitch_max, float(angles[0]))
			if angles[1] != null:
				roll_min = minf(roll_min, float(angles[1]))
				roll_max = maxf(roll_max, float(angles[1]))
				if previous_roll != null:
					roll_change += absf(wrapf(float(angles[1]) - float(previous_roll), -180.0, 180.0))
				previous_roll = angles[1]
	if frames.size() != view.state.sample_count() or pitch_max - pitch_min < 0.1 or roll_change < 0.1:
		_fail("Expected changing horizon-relative pitch on the recalculated flight")
		return
	# Probe within the configurable real-time steering window at either world-time rate.
	var probe := mini(int(5.0 * view.state.time_rate()), frames.size() - 1)
	var original_basis: Basis = frames[probe].basis
	view.state.selected_trajectory = 0
	view.state.data_revision += 1
	var historical_basis: Basis = view.state.visual_frame(probe).basis
	view.state.steering_experiment.target_heading_relative_deg = 180.0
	view.state.selected_trajectory = 1
	view.state.data_revision += 1
	var changed_basis: Basis = view.state.visual_frame(probe).basis
	if changed_basis.is_equal_approx(original_basis):
		_fail("An experimental heading instruction must change the replayed attitude")
		return
	view.state.selected_trajectory = 0
	view.state.data_revision += 1
	if not view.state.visual_frame(probe).basis.is_equal_approx(historical_basis):
		_fail("Changing an experimental instruction must preserve the historical reference")
		return
	view.state.steering_experiment.erase("target_heading_relative_deg")
	view.state.selected_trajectory = 1
	view.state.data_revision += 1
	if not view.state.visual_frame(probe).basis.is_equal_approx(original_basis):
		_fail("Reverting an experimental instruction must restore its original replay")
		return
	print("Visual horizon pitch: ", pitch_min, " … ", pitch_max, "°, roll: ", roll_min, " … ", roll_max, "°, accumulated roll: ", roll_change, "°")
	if not view.canvas.clip_contents:
		_fail("Trajectory drawing must be clipped to its panel")
		return
	var sites: Array = view.canvas.site_markers()
	if sites.size() < 2 or view.canvas.SITE_M != 5000.0 or not is_equal_approx(view.canvas.QUAY_RADIUS_M * 2.0, 86.6):
		_fail("Expected two surface sites and the game decor dimensions")
		return
	view._focus_site("arrival")
	await process_frame
	await process_frame
	var map_scale: float = view.canvas._base_scale * view.canvas.zoom
	if map_scale <= 0.0 or view.state.view_mode != "site":
		_fail("Site focus must display the true scale ground plan")
		return
	if "--visual-review" in OS.get_cmdline_user_args():
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("/tmp/sillage-quai.png")
		var quay: Vector2 = view.canvas.size / 2.0 - Vector2(0, view.canvas._base_scale * 700.0)
		view.canvas._zoom_at(quay, 15.0)
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("/tmp/sillage-quai-detail.png")
	view.canvas.reset_view()
	view._select_view("cockpit")
	view.state.current_sample = view.state.sample_count() / 2
	await process_frame
	await process_frame
	if not view.cockpit.visible or view.cockpit.spheres.is_empty():
		_fail("Cockpit replay must render the diagnostic body")
		return
	var chart: Control = view.graphs[1]
	view.sequencer_tabs.current_tab = 2
	await process_frame
	var wheel := InputEventMouseButton.new()
	wheel.button_index = MOUSE_BUTTON_WHEEL_UP
	wheel.pressed = true
	wheel.position = chart.plot.get_center()
	chart._gui_input(wheel)
	if chart.zoom.x <= 1.0 or chart.zoom.y <= 1.0:
		_fail("Graph zoom must change both axes")
		return
	chart.reset_view()
	view.sequencer_tabs.current_tab = 0
	await process_frame
	var kernel_decisions: Array = view.decision_index.events.filter(func(event: Dictionary) -> bool: return event.kind == "kernel")
	if kernel_decisions.is_empty():
		_fail("Kernel construction decisions must be indexed")
		return
	if view.source_notice.text.find("pilotage Godot") < 0 \
			or not view.decision_index.events.any(func(event: Dictionary) -> bool: return str(event.title) == "Visée de départ") \
			or not view.decision_index.functional_lanes.any(func(lane: Dictionary) -> bool: return lane.name == "VISÉE"):
		_fail("Recalculation must expose the replayed departure aim instruction")
		return
	view._seek_sample(int(kernel_decisions[0].index))
	view._inspect_decision(kernel_decisions[0])
	if view.technical_inspector.text.find("Route::plan_with_decision") < 0:
		_fail("Decision navigation must synchronize cursor and causal inspector")
		return
	view.sequencer_tabs.current_tab = 1
	await process_frame
	if view.technical_sequencer.vertical_bar == null or not view.technical_sequencer.vertical_bar.visible \
			or view.technical_sequencer.vertical_bar.max_value <= view.technical_sequencer.vertical_bar.page:
		_fail("All sequencer lanes must be reachable through a visible scrollbar")
		return
	view.technical_sequencer.vertical_bar.value = view.technical_sequencer.vertical_bar.max_value - view.technical_sequencer.vertical_bar.page
	if view.technical_sequencer.vertical_scroll <= 0.0:
		_fail("Sequencer scrollbar must scroll the lanes")
		return
	var technical_expand: Button = view.find_child("ExpandTechnicalTracks", true, false)
	if technical_expand == null:
		_fail("Technical tracks must expose an enlargement button")
		return
	technical_expand.emit_signal("pressed")
	await process_frame
	await process_frame
	var enlarged_technical: Control = view.find_child("ExpandedSequencer", true, false)
	if enlarged_technical == null or enlarged_technical.mode != "technical" \
			or enlarged_technical.size.y <= view.technical_sequencer.size.y \
			or enlarged_technical.lane_height < 60.0 \
			or enlarged_technical.header_width < 320.0:
		_fail("Expanded technical tracks must be larger and use legible labels")
		return
	view.find_child("CloseSequencer", true, false).emit_signal("pressed")
	await process_frame
	view.sequencer_tabs.current_tab = 0
	await process_frame
	view._expand_sequencer()
	await process_frame
	await process_frame
	var expanded: Control = view.find_child("ExpandedSequencer", true, false)
	if expanded == null or view.find_child("FlightPreview", true, false) == null \
			or expanded.size.y < 175.0:
		_fail("Sequencer expansion must retain a visible flight preview and tracks")
		return
	view.find_child("CloseSequencer", true, false).emit_signal("pressed")
	await process_frame
	view._seek_seconds(10.0)
	if view.state.elapsed_ms(view.state.playback_samples()[view.state.current_sample]) < 10000.0:
		_fail("Graph seek must change the flight cursor")
		return
	view._expand_graph("Altitude", "Altitude")
	await process_frame
	if "--visual-review" in OS.get_cmdline_user_args():
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("/tmp/sillage-chart.png")
	view.get_child(view.get_child_count() - 1).queue_free()
	await process_frame
	if "--visual-review" in OS.get_cmdline_user_args():
		view._expand_graph("Tangage / roulis (°) — caméra / horizon", "Tangage / roulis")
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("/tmp/sillage-attitude.png")
		view.get_child(view.get_child_count() - 1).queue_free()
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("/tmp/sillage-cockpit.png")
		view._select_view("exterior")
		view.state.current_sample = view.state.sample_count() / 2
		view._update_timeline()
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("/tmp/sillage-exterior.png")
		view._select_view("global")
		view.canvas._zoom_at(Vector2(view.canvas.size.x * 0.6, view.canvas.size.y * 0.2), 7.43)
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("/tmp/sillage-zoom.png")
		var args := OS.get_cmdline_user_args()
		var capture_index := args.find("--capture-review")
		if capture_index >= 0 and capture_index + 1 < args.size():
			var capture: Variant = JSON.parse_string(FileAccess.get_file_as_string(args[capture_index + 1]))
			if not capture is Dictionary or capture.get("samples", []).is_empty():
				_fail("Capture review input missing")
				return
			view.load_capture(capture)
			view._refresh_decisions()
			view.sequencer_tabs.current_tab = 0
			await process_frame
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-sequencer-capture.png")
			var targets: Array = view.decision_index.events.filter(func(event: Dictionary) -> bool: return event.kind == "target")
			if targets.is_empty():
				_fail("Real capture must expose target transitions independently of old significance flags")
				return
			view._seek_sample(int(targets[0].index))
			view._inspect_decision(targets[0])
			if view.decision_inspector.text.find("Windshield.level") < 0:
				_fail("Target transition cause must be inspectable")
				return
			await process_frame
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-functional-decision.png")
			view.right_tabs.current_tab = 0
			view._select_view("exterior")
			await process_frame
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-cadrans-capture.png")
			view.sequencer_tabs.current_tab = 1
			view.technical_sequencer.vertical_bar.value = 0.0
			view.technical_sequencer.scroll = 0.0
			await process_frame
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-technical-compact.png")
			view.find_child("ExpandTechnicalTracks", true, false).emit_signal("pressed")
			await process_frame
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-technical-expanded.png")
			view.find_child("CloseSequencer", true, false).emit_signal("pressed")
			view.sequencer_tabs.current_tab = 0
			view._expand_sequencer()
			await process_frame
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-sequencer-expanded.png")
			view.find_child("CloseSequencer", true, false).emit_signal("pressed")
			await process_frame
			view.state.current_sample = view.state.sample_count() / 2
			view._update_timeline()
			view._select_view("cockpit")
			await process_frame
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png("/tmp/sillage-cockpit-capture.png")
			var q: Array = view.state.playback_samples()[view.state.current_sample].visual_camera_quaternion_xyzw
			var expected := Basis(Quaternion(float(q[0]), float(q[1]), float(q[2]), float(q[3])).normalized())
			if not view.cockpit.camera.basis.is_equal_approx(expected):
				_fail("Recorded camera quaternion was not reproduced")
				return
	var capture_check := OS.get_cmdline_user_args().find("--capture-check")
	if capture_check >= 0 and capture_check + 1 < OS.get_cmdline_user_args().size():
		var capture_path: String = OS.get_cmdline_user_args()[capture_check + 1]
		var recorded: Variant = JSON.parse_string(FileAccess.get_file_as_string(capture_path))
		if not recorded is Dictionary:
			_fail("Capture JSON unavailable")
			return
		view.load_capture(recorded)
		if view.to_field.get_item_text(view.to_field.selected) != str(recorded.get("metadata", {}).get("flight_at_departure", {}).get("to", "")):
			_fail("Capture destination must be selected from its own body")
			return
		if not view.analyzed_profile.disabled or view.analyzed_profile.get_item_text(0).find("CAPTURE") < 0:
			_fail("Analyzed capture must not be confused with recalculation profile")
			return
		view._refresh_decisions()
		var transition: Dictionary = {}
		for decision: Dictionary in view.decision_index.events:
			if decision.kind == "target" and str(decision.title).find("180") >= 0:
				transition = decision
				break
		if transition.is_empty():
			_fail("Historical 180-degree target transition must be visible")
			return
		var maneuver_lane: Dictionary = {}
		for lane: Dictionary in view.decision_index.functional_lanes:
			if lane.name == "MANŒUVRES":
				maneuver_lane = lane
				break
		if maneuver_lane.is_empty() or maneuver_lane.blocks.size() != 1 \
				or not is_equal_approx(float(maneuver_lane.blocks[0].start_s), float(transition.time_s)) \
				or maneuver_lane.blocks[0].event.index != transition.index \
				or float(maneuver_lane.blocks[0].end_s) <= float(maneuver_lane.blocks[0].start_s):
			_fail("Maneuver blocks must come from recorded target decisions")
			return
		view._expand_sequencer()
		await process_frame
		await process_frame
		var large_sequence: Control = view.find_child("ExpandedSequencer", true, false)
		var target_marker: Dictionary = {}
		for marker: Dictionary in large_sequence._event_boxes:
			if marker.event.kind == "target" and int(marker.event.index) == int(transition.index):
				target_marker = marker
				break
		if target_marker.is_empty():
			_fail("Target change must have a clickable marker in the enlarged sequencer")
			return
		view.state.current_sample = 0
		var select_marker := InputEventMouseButton.new()
		select_marker.button_index = MOUSE_BUTTON_LEFT
		select_marker.pressed = true
		select_marker.position = target_marker.rect.get_center()
		large_sequence._gui_input(select_marker)
		if view.state.current_sample != int(transition.index) or view.right_tabs.current_tab != 2:
			_fail("Clicking a decision must seek the vessel and open its cause")
			return
		var zoom_marker := InputEventMouseButton.new()
		zoom_marker.button_index = MOUSE_BUTTON_WHEEL_UP
		zoom_marker.pressed = true
		zoom_marker.position = select_marker.position
		large_sequence._gui_input(zoom_marker)
		if large_sequence.zoom <= 1.0:
			_fail("Temporal zoom must enlarge a maneuver")
			return
		view.find_child("CloseSequencer", true, false).emit_signal("pressed")
		await process_frame
		view._seek_sample(int(transition.index))
		view._inspect_decision(transition)
		if view.decision_inspector.text.find("Windshield.level") < 0:
			_fail("Historical target cause must be inspectable")
			return
		if view.decision_inspector.text.find("SENS") < 0 \
				or view.decision_inspector.text.find("VITESSE DE ROULIS") < 0 \
				or view.decision_inspector.text.find("Décisions antérieures enregistrées") < 0 \
				or view.decision_inspector.text.find("Données brutes :") >= 0 \
				or view.technical_inspector.text.find("Données brutes :") < 0:
			_fail("Rotation direction, rate and prior decisions must be inspectable")
			return
		var sample: Dictionary = view.state.playback_samples()[view.state.current_sample]
		var vessel_q: Array = sample.visual_vessel_quaternion_xyzw
		var camera_q: Array = sample.visual_camera_quaternion_xyzw
		var expected_vessel := Basis(Quaternion(float(vessel_q[0]), float(vessel_q[1]), float(vessel_q[2]), float(vessel_q[3])).normalized())
		var expected_camera := Basis(Quaternion(float(camera_q[0]), float(camera_q[1]), float(camera_q[2]), float(camera_q[3])).normalized())
		view._select_view("exterior")
		if not (view.state.displayed_attitude_frame(view.state.current_sample).basis as Basis).is_equal_approx(expected_vessel):
			_fail("Exterior ship and attitude gauges must use the captured vessel quaternion")
			return
		view._select_view("cockpit")
		await process_frame
		if not (view.state.displayed_attitude_frame(view.state.current_sample).basis as Basis).is_equal_approx(expected_camera) \
				or not view.cockpit.camera.basis.is_equal_approx(expected_camera) \
				or view.state.current_sample != int(transition.index):
			_fail("Cockpit and attitude gauges must use the captured camera quaternion")
			return
		var captured_rule: Dictionary = transition.detail.get("roll_target_decision", {})
		if not captured_rule.is_empty() and view.decision_inspector.text.find(str(captured_rule.get("reason", ""))) < 0:
			_fail("Captured roll criterion must appear in causal inspector")
			return
		print("J5.4 bis.3 capture: ", transition.title, " at ", transition.time_s, " s")
	var modern_check := OS.get_cmdline_user_args().find("--modern-capture-check")
	if modern_check >= 0 and modern_check + 1 < OS.get_cmdline_user_args().size():
		var modern: Variant = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[modern_check + 1]))
		if not modern is Dictionary:
			_fail("Recent instrumented capture unavailable")
			return
		view.load_capture(modern)
		view._refresh_decisions()
		var recorded_target: Dictionary = {}
		for decision: Dictionary in view.decision_index.events:
			if decision.kind == "target" and not decision.detail.get("roll_target_decision", {}).is_empty():
				recorded_target = decision
				break
		if recorded_target.is_empty():
			_fail("Recent capture must contain the recorded roll criterion")
			return
		view._inspect_decision(recorded_target)
		if view.decision_inspector.text.find("condition capturé") < 0 \
				or view.decision_inspector.text.find("POURQUOI") < 0 \
				or view.decision_inspector.text.find("VITESSE DE ROULIS") < 0:
			_fail("The functional inspector must expose the captured cause and angular rate")
			return
	view.queue_free()
	quit(0)

func _fail(message: String) -> void:
	printerr("J5.4 FAILED: ", message)
	quit(1)
