extends SceneTree

const Aboard := preload("res://deck/aboard_view.gd")
const Texts := preload("res://scripts/texts.gd")
const PortPlan := preload("res://deck/port_plan.gd")

var failures := 0

func _initialize() -> void:
	call_deferred("_run")

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)

func _run() -> void:
	var args := OS.get_cmdline_user_args()
	if args.is_empty():
		quit(2)
		return
	var fixture: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
	var message: Dictionary = fixture.aboard.duplicate(true)
	var view := Aboard.new()
	view.texts = Texts.new()
	root.size = Vector2i(1280, 900)
	root.add_child(view)
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(message)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": fixture.port.layout.name}})
	view._police_projectiles.set_process(false)
	for frame in 4:
		await process_frame
	var room := "port_%d_room" % PortPlan.public_hall(fixture.port.layout)
	view.position_m = view._public_port_position(room, view.plan.centre_of(room))
	view.shown_room = room
	var local := view._port_passers.local_from_point(room, view.position_m)
	message.port_police = {"room": room, "alert_tick": 1, "warnings": 1, "arrest": true, "shots": 0,
		"closed": false, "fired": false, "addressed_to_me": true,
		"target_pose": {"room": room, "x_mm": local.x, "y_mm": local.y, "armed": true}}
	message.port_shot = {"room": room, "tick": 1, "x_mm": local.x, "y_mm": local.y}
	for officer: Dictionary in message.station_npcs:
		officer.room = room
	var leader: String = message.station_npcs[0].name
	for warning in [1, 2, 3]:
		message.tick = warning
		message.port_police.warnings = warning
		view.receive(message)
		check(view.bubbles.has(leader), "warning %d creates a police bubble" % warning)
		if view.bubbles.has(leader):
			check(view.bubbles[leader].text == view.texts.text("client.police.warning_%d" % warning), "correct warning text")
			check(view.bubbles[leader].visible, "warning is visible in the port despite vessel server room")
			view.bubbles[leader].left = 0.1
			view.receive(message)
			check(view.bubbles[leader].left <= 0.1, "repeated packet does not replay the warning")
	# Let the deployed agents leave the post before the firing snapshot.
	var openness: Array = []
	openness.resize(view.plan.doors.size())
	openness.fill(1.0)
	for step in 400:
		view.crowd.advance(0.05, openness, view.position_m, true)
	view._move_crew(0)
	if args.size() > 1 and DisplayServer.get_name() != "headless":
		view.avatar.position = view.position_m * view.PX
		view.camera.position = view.avatar.position
		view.camera.zoom = Vector2.ONE * 0.8
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1] + "-warning.png")
	view._age_bubbles(5.1)
	message.tick = 4
	message.port_police.shots = 1
	message.port_police.fired = true
	message.port_police.shot_tick = 4
	message.port_police.firing_officer = 1
	view.receive(message)
	if args.size() > 1 and DisplayServer.get_name() != "headless":
		view.avatar.position = view.position_m * view.PX
		view.camera.position = view.avatar.position
		view.camera.zoom = Vector2.ONE * 0.8
		view._police_projectiles.advance(0.08)
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1] + "-shot.png")
	check(view._police_projectiles.active_count() == 1, "server shot creates visible projectile")
	view.receive(message)
	check(view._police_projectiles.active_count() == 1, "same shot is not replayed")
	var effects = view._police_projectiles
	var impacts: Array = []
	effects.impacted.connect(func(point: Vector2) -> void: impacts.append(point))
	effects.advance(0.01)
	check(impacts.is_empty(), "impact waits for the projectile flight")
	effects.advance(10)
	check(impacts.size() == 1, "projectile reaches its target")
	effects.advance(1)
	check(effects.active_count() == 0, "shot effect is freed after impact")
	var former_goal: Vector2 = view.homes[leader]
	var original_position: Vector2 = view.position_m
	view.position_m = view._public_port_position(room, view.position_m + Vector2(3, 0))
	view._police_follow_left = 0
	view._follow_police_target(1)
	check((view.homes[leader] as Vector2).distance_to(former_goal) > 1, "officer follows shooter rather than old shot origin")
	# The stationary player must be arrested as well, even when the approach skirts a kiosk wall.
	view.position_m = original_position
	message.port_police.target_pose.armed = false
	view.receive(message)
	check(view._police_deployment.visible(leader), "holstering does not send agents home")
	check(view.bubbles[leader].text == view.texts.text("client.police.arrest_order"), "arrest announced in bubble")
	message.port_police.target_pose.armed = true
	view.pistol_drawn = true
	view.receive(message)
	var contacts: Array = []
	var punches: Array[int] = []
	view.police_contact_reached.connect(func(handle: int) -> void: contacts.append(handle))
	view.contact_requested.connect(func(kind: int, handle: int, _aux: int, _room: String,
			station: bool, shot: bool, counter: bool) -> void:
		if kind == 2 and station and not shot and counter:
			punches.append(handle))
	# Walk to the actual armed player and master him before reporting an arrest contact.
	for step in 1600:
		if step % 20 == 0:
			message.tick += 1
			if punches.size() >= 5 and not view.knocked_out:
				message.contacts = [{"kind": 8, "target_is_me": true, "aux": 0,
					"hits": 5, "until": message.tick + 100}]
			view.receive(message)
		view._follow_police_target(0.05)
		view.advance(0.05, Vector2.ZERO)
		view._check_police_contact(0.05)
		if not contacts.is_empty():
			break
	check(punches.size() >= 5 and view.knocked_out, "arrest follows the server's KO confirmation")
	check(contacts.size() == 1, "officer contact is reported once to the server")
	view._check_police_contact(1)
	check(contacts.size() == 1, "pending cuff observation is not duplicated")
	message.me.cuffed = true
	message.port_police.cuffed = true
	for post: Dictionary in view._police_posts():
		if post.room != room:
			message.port_police.escort_post = post.room
			break
	view.receive(message)
	check(view.cuffed and view.avatar.cuffed and not view.pistol_drawn, "server restraint applies visible cuffs and disarms")
	var restrained_at := view.position_m
	var escort_reports: Array = []
	view.police_escort_progressed.connect(func(module: int, _x: int, _y: int, _arrived: bool) -> void:
		escort_reports.append(module))
	check(view._escort != null, "cuffed player has an assigned escort")
	view.advance(0.2, Vector2.RIGHT)
	check(view.position_m == restrained_at, "cuffed character cannot walk")
	check(escort_reports.is_empty(), "escort waits for the knocked-out player to wake")
	view._toggle_pistol()
	check(not view.pistol_drawn, "cuffed character cannot draw its weapon")
	check(view.bubbles[leader].text == view.texts.text("client.police.cuffed"), "restraint announced over officer")
	if args.size() > 1 and DisplayServer.get_name() != "headless":
		view.avatar.position = view.position_m * view.PX
		view.camera.position = view.avatar.position
		view.camera.zoom = Vector2.ONE * 1.1
		view._move_crew(0)
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1] + "-cuffed.png")
	check(view.texts.missing.is_empty(), "police feedback is translated")
	view.free()
	await process_frame
	print("police intervention: %d failures" % failures)
	quit(1 if failures else 0)
