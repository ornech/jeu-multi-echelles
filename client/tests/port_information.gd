extends SceneTree

const Scene := preload("res://scripts/port_information.tscn")
const Texts := preload("res://scripts/texts.gd")
const PortSigns := preload("res://deck/port_signs.gd")
const Signs := preload("res://deck/port_signs.tscn")
const PortPlan := preload("res://deck/port_plan.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const Aboard := preload("res://deck/aboard_view.gd")

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _frames() -> void:
	for frame in 4:
		await process_frame


func _run() -> void:
	root.size = Vector2i(1100, 700)
	for turns in 4:
		var placed: Dictionary = PortPlan.build({"on_ground": true, "hall_services": [], "modules": [
			{"id": 0, "module": "hall", "turns": 0, "rect": [10000, 5000, 32000, 28000], "joints": []}]}, 0, {})
		PortPlan._rotate_plan(placed, turns)
		var rect: Array = placed.pieces[0].rect
		var drawn := Rect2(rect[0], rect[1], rect[2], rect[3])
		check((placed.map_transform * Vector2(26, 19)).distance_to(drawn.get_center()) < 0.001,
			"map coordinates match physical room after quarter turn %d" % turns)
	var kiosk := Scene.instantiate()
	kiosk.texts = Texts.new()
	kiosk.configure({"id": "Essai", "lift": [0, 1], "ring": [17, 91], "modules": [
		{"id": 0, "function": "hall", "dock_number": null,
			"rect": [0, 0, 32000, 28000], "joints": []},
		{"id": 1, "function": "galerie", "dock_number": null,
			"rect": [32000, 12000, 12000, 4000], "joints": [{"peer": 0}, {"peer": 2}]},
		{"id": 2, "function": "sas", "dock_number": 4, "terminal": true,
			"rect": [44000, 12000, 12000, 4000], "joints": []},
	], "hall_services": ["police", "capitainerie"]},
		[{"dock": 4, "name": "Transit", "registration": "PI-42"}], "port_0_room", 4, Vector2(9, 7))
	root.add_child(kiosk)
	var signage_plan := DeckPlan.new({"pieces": [
		{"piece": "port_0_room", "kind": "station_room", "rect": [0, 0, 10, 6],
			"furnished": true, "props": [{"kind": "service_counter", "centre": [2, 2],
				"size": [1, 0.5], "service_id": "police", "service_label": "POLICE"}]},
		{"piece": "port_1_room", "kind": "station_corridor", "rect": [10, 0, 5, 6],
			"furnished": true},
		{"piece": "port_2_room", "kind": "station_room", "rect": [15, 0, 6, 6],
			"furnished": true}], "doors": [
		{"between": ["port_0_room", "port_1_room"], "rect": [9.5, 2.5, 1, 1]},
		{"between": ["port_1_room", "port_2_room"], "rect": [14.5, 2.5, 1, 1]}]},
		JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json")))
	var signs := Signs.instantiate()
	signs.configure(kiosk.layout, kiosk.texts, signage_plan)
	root.add_child(signs)
	await _frames()
	check(signs._dock_number(signs._module_for_piece("port_2_room")) == 1,
		"dock floor marking follows the berth number assigned by the plan")
	_corridor_signs(kiosk.texts)
	var map: Control = kiosk._map
	check(map.layout.modules.size() == 3, "complete map")
	check(map.current_room == "port_0_room", "current room injected")
	check(kiosk._tabs.get_tab_count() == 3, "three terminal tabs retained")
	check(kiosk._room_module("port_2_room") == 2, "room identifier")
	check(map.player_point() == Vector2(9, 7), "precise player point, not room centre")
	check(kiosk.texts.text("client.port_info.title") == "Terminal d’information", "requested name")
	check(kiosk._port_name.text == "Essai", "terminal headline names the station")
	check(kiosk._position_label.text.ends_with(", Essai"), "position line names the station")
	map.zoom_at(0.00001, map.size * 0.5)
	check(is_equal_approx(map._scale, map._fit_scale * 0.25), "zoom-out has a finite lower bound")
	await process_frame
	map.zoom_at(1e9, map.size * 0.5)
	check(is_equal_approx(map._scale, maxf(64, map._fit_scale * 64)), "zoom-in has a finite upper bound")
	await process_frame
	map.fit_all()
	var anchor := map.size * Vector2(0.3, 0.6)
	var before: Vector2 = map.view_to_world(anchor)
	var wheel := InputEventMouseButton.new()
	wheel.button_index = MOUSE_BUTTON_WHEEL_UP
	wheel.pressed = true
	wheel.position = anchor
	map._gui_input(wheel)
	check(map.view_to_world(anchor).distance_to(before) < 0.001, "wheel keeps point under cursor")
	check(map._scale > map._fit_scale, "wheel increases magnification")
	var centre: Vector2 = map.module_centre(0)
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.position = centre
	map._gui_input(press)
	var motion := InputEventMouseMotion.new()
	motion.position = centre + Vector2(80, 35)
	motion.relative = Vector2(80, 35)
	map._gui_input(motion)
	press.pressed = false
	press.position = motion.position
	map._gui_input(press)
	check(map.module_centre(0).distance_to(centre + motion.relative) < 0.001, "drag pans the map")
	check(map.selected_module == -1, "drag does not accidentally select a place")
	press.position = map.module_centre(0)
	press.pressed = true
	map._gui_input(press)
	press.pressed = false
	map._gui_input(press)
	check(map.selected_module == 0, "click selects a place from map")
	check(kiosk._detail_services.text.contains("Police"), "hall selection names its services")
	kiosk._show_dock(4)
	check(map.selected_module == 2 and map.route == [0, 1, 2], "dock list selects connected route")
	check(kiosk._detail_title.text == "Quai 4", "map identifies dock")
	var held_scale: float = map._scale
	var held_offset: Vector2 = map._offset
	kiosk.update_vessels([{"dock": 4, "name": "Transit", "registration": "PI-43"}])
	kiosk.update_player("port_1_room", Vector2(37, 14))
	check(map._scale == held_scale and map._offset == held_offset, "updates preserve map camera")
	check(map.route == [1, 2], "route follows new player room")
	map.centre_player()
	check(map.world_to_view(Vector2(37, 14)).distance_to(map.size * 0.5) < 0.001, "centre on exact player position")
	check(kiosk._known("") == "Non communiqué", "unknown traffic data remains explicit")
	for window: Vector2i in [Vector2i(800, 600), Vector2i(1100, 700), Vector2i(1600, 900)]:
		root.size = window
		await _frames()
		map.fit_all()
		var screen := Rect2(Vector2.ZERO, Vector2(window))
		for control: Control in [kiosk.get_child(1), kiosk._map, kiosk._tabs, kiosk._detail_panel]:
			check(screen.encloses(control.get_global_rect()), "terminal fits %s: %s %s" % [window, control.name, control.get_global_rect()])
		check(map.size.x >= 160 and map.size.y >= 180, "usable map at %s" % window)
		check(root.gui_get_focus_owner() != null, "terminal keyboard focus at %s" % window)
		for module: Dictionary in map.layout.modules:
			check(Rect2(Vector2.ZERO, map.size).has_point(map.module_centre(int(module.id))), "fit includes every module")
	check(kiosk.texts.missing.is_empty(), "all displayed terminal labels translated")
	kiosk.free()
	signs.free()
	var args := OS.get_cmdline_user_args()
	if not args.is_empty():
		await _real_port(args)
	print("information terminal: %d failures" % failures)
	quit(1 if failures else 0)


## A corridor on each side of the hall: each door announces the docks behind it, and only them.
func _corridor_signs(texts: RefCounted) -> void:
	var gallery := func(id: int, peers: Array) -> Dictionary:
		return {"id": id, "function": "galerie", "joints": peers.map(
			func(peer: int) -> Dictionary: return {"peer": peer})}
	var berth := func(id: int, peer: int, number: int) -> Dictionary:
		return {"id": id, "function": "sas", "terminal": true, "dock_number": number,
			"joints": [{"peer": peer}]}
	var signs := Signs.instantiate()
	signs.configure({"public_hall": 0, "lift": null, "modules": [
		{"id": 0, "function": "hall", "joints": [{"peer": 1}, {"peer": 6}]},
		gallery.call(1, [0, 2, 3]), gallery.call(2, [1, 4, 5]),
		berth.call(3, 1, 1), berth.call(4, 2, 2), berth.call(5, 2, 3),
		gallery.call(6, [0, 7]), berth.call(7, 6, 4)]}, texts)
	check(signs.corridor_ranges() == ([
		{"room": 0, "gallery": 1, "first": 1, "last": 3},
		{"room": 0, "gallery": 6, "first": 4, "last": 4}] as Array[Dictionary]),
		"each corridor entrance announces its docks: %s" % [signs.corridor_ranges()])
	check(texts.text("client.port_info.sign_docks_range", {"first": "001", "last": "003"})
		== "QUAIS DE 001 À 003", "corridor sign wording")
	for axis: Vector2 in [Vector2.RIGHT, Vector2.DOWN]:
		for door: Vector2 in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
			var drawn := PortSigns.mark_direction(axis, door).rotated(axis.angle())
			check(drawn.is_equal_approx(door), "the arrow of a mark points at its door: %s" % door)
	signs.free()


func _real_port(args: PackedStringArray) -> void:
	root.size = Vector2i(1100, 700)
	var fixture: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(fixture.aboard)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": fixture.port.layout.name}})
	var reception := int(fixture.port.layout.lift[1])
	var room := "port_%d_room" % reception
	view.shown_room = room
	var box: Rect2 = view.plan.piece_named(room).rect
	view.position_m = box.get_center()
	var raw: Array = fixture.port.layout.modules[reception].rect
	var raw_box := Rect2(float(raw[0]) / 1000, float(raw[1]) / 1000, float(raw[2]) / 1000, float(raw[3]) / 1000)
	var image: Dictionary = view.port_information_data()
	check((image.player_position as Vector2).distance_to(raw_box.get_center()) < 0.001,
		"docking rotation and translation preserve map position")
	var point := raw_box.position + raw_box.size * Vector2(0.4, 0.6)
	view.position_m = view._station_map_transform * point
	image = view.port_information_data()
	check((image.player_position as Vector2).distance_to(point) < 0.001, "off-centre player position survives docking")
	var terminal := Scene.instantiate()
	terminal.texts = view.texts
	terminal.configure(image.layout, image.vessels, image.room, image.dock, image.player_position)
	root.add_child(terminal)
	await _frames()
	check(terminal._map._is_lift(int(fixture.port.layout.lift[0]), reception), "JSON lift uses end markers, never a line through empty space")
	terminal._map.focus_module(reception)
	if args.size() > 1 and DisplayServer.get_name() != "headless":
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1] + "-detail.png")
		terminal._map.fit_all()
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1] + "-overview.png")
		root.size = Vector2i(800, 600)
		await _frames()
		terminal._map.focus_module(reception)
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1] + "-small.png")
	terminal.free()
	view.free()
	await process_frame
