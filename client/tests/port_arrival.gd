extends SceneTree
## Consume a projection exported with PORT_SCENE_FIXTURE by the server's starting-world test.

const Aboard := preload("res://deck/aboard_view.gd")
const PortPlan := preload("res://deck/port_plan.gd")
const Texts := preload("res://scripts/texts.gd")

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
		printerr("Expected server fixture path after --")
		quit(2)
		return
	var image: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
	root.size = Vector2i(1280, 1000)
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	view.take_port_layout(image.port)
	view.receive(image.aboard)
	view.take_systems({"state": "on", "tick": 1,
		"vessel": {"berth": str(image.port.layout.name)}})
	var joined_plan = view.plan
	var next_view: Dictionary = image.aboard.duplicate(true)
	next_view["tick"] = 2
	view.receive(next_view)
	check(is_same(view.plan, joined_plan), "next aboard packet reuses the joined plan")
	var reception := "port_%d_room" % PortPlan.public_hall(image.port.layout)
	var room: Dictionary = view.plan.piece_named(reception)
	check(not room.is_empty(), "arrival room exists in unified scene")
	var shops: Array = view._station_plan.props.filter(func(prop: Dictionary) -> bool:
		return prop.kind == "shopfront")
	check(shops.size() >= 3, "fixed services plus represented faction counters")
	for shop: Dictionary in shops:
		check(shop.piece == reception, "shop is at arrival, not behind ring lift")
	check(view._station_drawing.is_visible_in_tree(), "public services drawing is visible")
	var officer: Dictionary = image.aboard.station_npcs[0]
	check(officer.room == reception, "server places reception officer at arrival")
	check(view.crew_avatars.has(officer.name), "police avatar materialized")
	var hall_passers := 0
	for passer: Dictionary in image.aboard.passers:
		if passer.room == reception:
			hall_passers += 1
	check(hall_passers == 6, "six reception passers")
	view.frozen = true
	view.position_m = room.rect.get_center()
	view.shown_room = reception
	view.camera.position = view.position_m * 96
	view.camera.zoom = Vector2.ONE * 0.30
	for frame in 4:
		await process_frame
	check(not view.crew_avatars[officer.name].visible, "reserve officers wait inside the post")
	next_view.port_shot = {"room": reception, "x_mm": 16000, "y_mm": 16000, "tick": 2}
	next_view.port_police = {"room": reception, "warnings": 1, "closed": false}
	for npc: Dictionary in next_view.station_npcs:
		npc.room = reception
	view.receive(next_view)
	var actor = view.crew_avatars.get(officer.name)
	check(actor != null and actor.is_visible_in_tree(), "police is visible in unified scene")
	if actor != null:
		check(room.rect.has_point(actor.position / 96.0), "police is inside reception")
	if args.size() > 1 and DisplayServer.get_name() != "headless":
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1])
	view.free()
	print("real port arrival: %d failures" % failures)
	quit(1 if failures else 0)
