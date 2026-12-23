extends SceneTree

const Aboard := preload("res://deck/aboard_view.gd")
const Texts := preload("res://scripts/texts.gd")

var failures := 0

func _initialize() -> void:
	call_deferred("_run")

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)

func make_view(fixture: Dictionary, message: Dictionary):
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(message)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": fixture.port.layout.name}})
	return view

func _run() -> void:
	var args := OS.get_cmdline_user_args()
	if args.is_empty():
		quit(2)
		return
	root.size = Vector2i(1280, 900)
	var fixture: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
	var message: Dictionary = fixture.aboard.duplicate(true)
	var initial = make_view(fixture, message)
	var room := "port_0_room"
	var post := ""
	for module: Dictionary in fixture.port.layout.modules:
		if str(module.function) in ["commissariat", "poste de police"]:
			post = "port_%d_room" % int(module.id)
			break
	check(not post.is_empty(), "fixture includes a police post")
	# The middle of the hall may be enclosed by furniture: start where the post can be reached.
	var way: PackedVector2Array = initial._composite_grid.path(initial.plan.centre_of(post),
		initial.plan.centre_of(room), true)
	check(not way.is_empty(), "the hall is reachable from the police post")
	if way.is_empty():
		quit(1)
		return
	var start: Vector2 = way[way.size() - 1]
	var local: Vector2i = initial._port_passers.local_from_point(room, start)
	message.me.cuffed = true
	message.port_police = {"room": room, "alert_tick": 1, "warnings": 3, "shots": 0,
		"closed": false, "fired": false, "addressed_to_me": true, "cuffed": true,
		"escort_post": post, "detained": false, "bail_amount": 30000000, "bail_decimals": 3,
		"target_pose": {"room": room, "x_mm": local.x, "y_mm": local.y, "armed": false}}
	for officer: Dictionary in message.station_npcs:
		officer.room = room
	initial.free()
	var view = make_view(fixture, message)
	check(view._escort != null, "reconnect creates forced walker from server custody state")
	if view._escort == null:
		view.free()
		quit(1)
		return
	check(view.position_m.distance_to(start) < 0.01, "server custody position overrides vessel spawn on reconnect")
	for name: String in view._station_npc_handles:
		check(view.crowd.walkers[name].position_m.distance_to(start) < 3, "reconnected guards stand beside the prisoner")
	var reports: Array = []
	view.police_escort_progressed.connect(func(module: int, x: int, y: int, arrived: bool) -> void:
		reports.append({"module": module, "x_mm": x, "y_mm": y, "arrived": arrived}))
	var payments: Array = []
	view.police_bail_requested.connect(func() -> void: payments.append(true))
	var key := InputEventKey.new()
	key.pressed = true
	key.physical_keycode = KEY_E
	view.handle_game_input(key)
	check(payments.is_empty(), "bail unavailable during escort")
	# Actual closed doors open on approach; the forced walker must wait, not cross walls.
	var crossed_door := false
	var previous_room := room
	for step in 1600:
		view.advance(0.05, Vector2.LEFT)
		var here := str(view.plan.piece_at(view.position_m).get("piece", ""))
		crossed_door = crossed_door or here != previous_room
		previous_room = here
		check(view.plan.is_free(view.position_m, view._openness()), "escort stays on walkable floor")
		if step == 20:
			var current: Vector2 = view.position_m
			view.receive(message) # stale packet must not snap back to the start.
			check(view.position_m.distance_to(current) < 0.01, "stale custody packets preserve local walking progress")
		if not reports.is_empty() and bool(reports.back().arrived):
			break
	# The guards walk behind the prisoner: they come in a few steps later.
	for step in 100:
		view.advance(0.05, Vector2.ZERO)
	check(crossed_door, "escort crosses a physical room door")
	check(not reports.is_empty() and bool(reports.back().arrived), "escort reports arrival at post")
	for name: String in view._station_npc_handles:
		check(view._police_deployment.visible(name), "escort guards stay visible under custody")
		check(str(view.plan.piece_at(view.crowd.walkers[name].position_m).get("piece", "")) == post,
			"officer reaches the post with the prisoner")
	check(view.shown_room == post, "character reaches local police post")
	check(view.position_m.distance_to(view._escort.destination) <= 0.03, "character reaches its own space beside the desk")
	if not reports.is_empty():
		var latest: Dictionary = reports.back()
		message.port_police.target_pose = {"room": "port_%d_room" % int(latest.module),
			"x_mm": latest.x_mm, "y_mm": latest.y_mm, "armed": false}
	message.port_police.detained = true
	view.receive(message)
	var detained_at: Vector2 = view.position_m
	view.advance(0.2, Vector2.RIGHT)
	check(view.position_m == detained_at, "detention blocks manual movement")
	check(view._place.text.contains("30"), "HUD displays server bail price")
	check(view.room_name(post) in ["Commissariat", "Poste De Police"], "HUD names the actual police post")
	if args.size() > 1 and DisplayServer.get_name() != "headless":
		root.size = Vector2i(1280, 900)
		view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		view.avatar.position = view.position_m * view.PX
		view.camera.position = view.avatar.position
		view.camera.zoom = Vector2.ONE
		for frame in 4:
			await process_frame
		view.camera.force_update_scroll()
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1])
	view.handle_game_input(key)
	view.handle_game_input(key)
	check(payments.size() == 1, "one bail payment while request is pending")
	view.police_custody_result("station_police_bail", {"outcome": "refused"})
	check(view.cuffed, "refused bail does not restore controls")
	var arrived_at: Vector2 = view.position_m
	view.free()
	view = make_view(fixture, message)
	check(view.cuffed and view.position_m.distance_to(arrived_at) < 0.01, "reconnect preserves detention at the post")
	message.me.cuffed = false
	message.port_police.cuffed = false
	message.port_police.closed = true
	message.port_police.detained = false
	view.receive(message)
	check(not view.cuffed and not view.avatar.cuffed, "paid bail removes visible cuffs")
	check(view._escort == null, "paid bail stops forced walking")
	view._toggle_pistol()
	check(view.pistol_drawn, "weapon controls restored after release")
	view._toggle_pistol()
	var before: Vector2 = view.position_m
	# The desk stands on one side or the other, depending on the port.
	for way_out: Vector2 in [Vector2.RIGHT, Vector2.LEFT]:
		if view.position_m == before:
			view.advance(0.1, way_out)
	check(view.position_m != before, "walking controls restored after release")
	check(view.texts.missing.is_empty(), "custody hints are translated")
	view.free()
	await process_frame
	print("police custody: %d failures" % failures)
	quit(1 if failures else 0)
