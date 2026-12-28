extends SceneTree
## Targeted J5.4 bridge and layout smoke test.

const Calibrator := preload("res://calibrator/calibrator.tscn")
var view: Control


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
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
	view = Calibrator.instantiate()
	root.add_child(view)
	await process_frame
	for _index in 1200:
		await process_frame
		if view.catalog_request_id == -1 and view.from_field.item_count > 1:
			break
	var from_index: int = -1
	var to_index: int = -1
	for index in view.from_field.item_count:
		if view.from_field.get_item_text(index) == "Colonie d'Ahuna":
			from_index = index
		if view.to_field.get_item_text(index) == "Colonie d'Occator":
			to_index = index
	if from_index >= 0 and to_index >= 0:
		view.from_field.select(from_index)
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
	print("J5.4 bridge: recalculation returned ", view.state.trajectories.size(), " trajectories")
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
	var wheel := InputEventMouseButton.new()
	wheel.button_index = MOUSE_BUTTON_WHEEL_UP
	wheel.pressed = true
	wheel.position = chart.plot.get_center()
	chart._gui_input(wheel)
	if chart.zoom.x <= 1.0 or chart.zoom.y <= 1.0:
		_fail("Graph zoom must change both axes")
		return
	chart.reset_view()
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
	view.queue_free()
	quit(0)

func _fail(message: String) -> void:
	printerr("J5.4 FAILED: ", message)
	quit(1)
