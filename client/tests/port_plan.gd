extends SceneTree
## A numbered orbital dock joins the vessel, while the lift crosses the ring gap.
## Run: godot --headless --path client --script res://tests/port_plan.gd

const PortPlan = preload("res://deck/port_plan.gd")
const AboardView = preload("res://deck/aboard_view.gd")
const DeckPlan = preload("res://deck/deck_plan.gd")
const Places = preload("res://deck/places.gd")
const Texts = preload("res://scripts/texts.gd")
const Avatar = preload("res://deck/avatar.gd")
const TarmacMarks = preload("res://deck/tarmac_marks.gd")
const PortPassers = preload("res://deck/port_passers.gd")
const WalkGrid = preload("res://deck/walk_grid.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var layout := {"lift": [0, 2], "modules": [
		{"id": 0, "module": "sas", "turns": 0, "rect": [0, 0, 4000, 4000],
			"joints": [{"at": [4000, 2000], "side": 1, "peer": 1},
				{"at": [0, 2000], "side": 3, "peer": 2}]},
		{"id": 1, "module": "manchon", "terminal": true,
			"turns": 0, "rect": [4000, 0, 8000, 4000],
			"joints": [{"at": [4000, 2000], "side": 3, "peer": 0}]},
		{"id": 2, "module": "ascenseur", "turns": 0, "rect": [-12000, 0, 8000, 8000],
			"joints": [{"at": [-4000, 4000], "side": 1, "peer": 0}]},
	]}
	var vessel := {"pieces": [{"piece": "airlock", "kind": "airlock",
		"rect": [5, 5, 3, 2]}],
		"exterior_doors": [{"piece": "airlock", "rect": [6, 6, 1, 1]}]}
	var raw: Dictionary = PortPlan.build(layout, 1, vessel)
	var from_json: Dictionary = JSON.parse_string(JSON.stringify(layout))
	var parsed: Dictionary = PortPlan.build(from_json, 1, vessel)
	var hall_layout := {"hall_services": ["capitainerie", "guichet", "police"],
		"modules": [{"id": 0, "module": "hall", "turns": 0,
			"rect": [0, 0, 32000, 28000], "joints": []}]}
	var hall: Dictionary = PortPlan.build(hall_layout, 0, vessel)
	var eight_counter_layout := hall_layout.duplicate(true)
	eight_counter_layout["trade_counters"] = []
	for index in 8:
		eight_counter_layout.trade_counters.append({"issuer": index + 1,
			"faction": "Test faction %d" % (index + 1), "kind": "organization",
			"contracts": [], "counter": 1, "hp": 3, "corpse_visible": false})
	var eight_counter_port: Dictionary = PortPlan.build(eight_counter_layout, 0, vessel)
	var eight_counter_plan := DeckPlan.new(eight_counter_port,
		JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json")))
	var faction_booths: Array = eight_counter_plan.props.filter(func(prop: Dictionary) -> bool:
		return str(prop.get("service_id", "")) == "trade" and prop.kind == "shopfront")
	if faction_booths.size() != 8:
		printerr("expected eight faction booths, got ", faction_booths.size())
		quit(1)
		return
	var contiguous := true
	for first_index in faction_booths.size():
		var first_rect: Rect2 = faction_booths[first_index].rect
		var neighbours := 0
		for second_index in faction_booths.size():
			if second_index == first_index:
				continue
			var second_rect: Rect2 = faction_booths[second_index].rect
			var overlap_x := minf(first_rect.end.x, second_rect.end.x) \
				- maxf(first_rect.position.x, second_rect.position.x)
			var overlap_y := minf(first_rect.end.y, second_rect.end.y) \
				- maxf(first_rect.position.y, second_rect.position.y)
			if overlap_x > 0.001 and overlap_y > 0.001:
				contiguous = false
			elif (absf(first_rect.end.x - second_rect.position.x) < 0.01 \
					or absf(second_rect.end.x - first_rect.position.x) < 0.01) and overlap_y > 0.0:
				neighbours += 1
			elif (absf(first_rect.end.y - second_rect.position.y) < 0.01 \
					or absf(second_rect.end.y - first_rect.position.y) < 0.01) and overlap_x > 0.0:
				neighbours += 1
		if neighbours == 0:
			contiguous = false
	if not contiguous:
		printerr("faction booths must touch without overlapping")
		quit(1)
		return
	var eight_counter_grid := WalkGrid.new(eight_counter_plan, 0.1)
	var access_ok := true
	for booth: Dictionary in faction_booths:
		var issuer := str(booth.subject)
		var front := Vector2.DOWN.rotated(float(booth.turns) * PI * 0.5)
		var approach: Vector2 = booth.rect.get_center() + front * 3.0
		access_ok = access_ok and not eight_counter_grid.path(Vector2(16, 4), approach).is_empty()
		for prop: Dictionary in eight_counter_plan.props:
			if str(prop.get("subject", "")) != issuer \
					or str(prop.get("kind", "")) not in ["service_counter", "console"]:
				continue
			access_ok = access_ok and booth.rect.grow(0.01).encloses(prop.rect)
	if not access_ok:
		printerr("faction booths need reachable entrances with counters and terminals inside")
		quit(1)
		return
	var hall_counters: Array = hall.pieces[0].props.filter(func(prop: Dictionary) -> bool:
		return str(prop.get("kind", "")) == "service_counter")
	var hall_drawn := DeckPlan.new(hall, JSON.parse_string(FileAccess.get_file_as_string(
		"res://data/bord.json")))
	var passers := PortPassers.new()
	passers.pause_seconds = 0.0
	root.add_child(passers)
	passers.configure(hall_drawn, WalkGrid.new(hall_drawn, 0.1), hall_layout)
	var passer_entries := []
	for slot in 6:
		passer_entries.append({"slot": slot, "room": "port_0_room", "alive": true,
			"corpse_visible": false})
	passers.sync(passer_entries, {})
	passers.advance(0.0)
	var wait_until := Time.get_ticks_msec() + 5000
	while passers.paths_pending() and Time.get_ticks_msec() < wait_until:
		await process_frame
	passers.advance(0.0)
	var passer_ok := passers._people.size() == 6
	var first_passer: Avatar = passers.avatar_of(0)
	passer_ok = passer_ok and first_passer != null \
		and passers.hit_at(first_passer.position / 96.0) == 0
	var start := first_passer.position
	for frame in 90:
		passers.advance(1.0 / 60.0)
		passer_ok = passer_ok and passers._grid.is_free(first_passer.position / 96.0)
	passer_ok = passer_ok and first_passer.position.distance_to(start) > 24.0
	if first_passer.position.distance_to(start) <= 24.0:
		printerr("passer did not walk: ", first_passer.position.distance_to(start))
	var moved := first_passer.position
	passers.sync(passer_entries, {})
	passer_ok = passer_ok and first_passer.position == moved
	passers.on_shot(first_passer.position / 96.0, "port_0_room")
	passers.advance(0.1)
	passer_entries[0] = {"slot": 0, "room": "port_0_room", "alive": false,
		"corpse_visible": true, "x_mm": 16000, "y_mm": 14000}
	passers.sync(passer_entries, {})
	passer_ok = passer_ok and first_passer.dead and first_passer.visible \
		and passers.hit_at(first_passer.position / 96.0) != 0
	var body_position := first_passer.position
	passers.advance(1.0)
	passer_ok = passer_ok and first_passer.position == body_position
	passer_entries[0]["corpse_visible"] = false
	passers.sync(passer_entries, {})
	passer_ok = passer_ok and not first_passer.visible
	passers.free()
	var hall_labels: Array = hall_drawn.props.filter(func(prop: Dictionary) -> bool:
		return prop.kind == "shopfront" and str(prop.get("service_label", "")) != "")
	var hall_grid := WalkGrid.new(hall_drawn, 0.1)
	var shops_ok := true
	# The police booth stays open at the front: its officers walk out of it.
	for shop: Dictionary in hall_drawn.props.filter(func(prop: Dictionary) -> bool:
		return prop.kind == "shopfront"):
		var entrance: Vector2 = shop.rect.get_center() + Vector2(0, 3.4)
		var staff_point: Vector2 = shop.rect.get_center() - Vector2(0, 0.4)
		shops_ok = shops_ok and not hall_grid.path(Vector2(16, 14), entrance).is_empty() \
			and (hall_grid.path(entrance, staff_point).is_empty() \
				or str(shop.service_id) == "police")
		var back_wall: Vector2 = shop.rect.get_center() + Vector2(0, -2.75)
		shops_ok = shops_ok and not hall_grid.is_free(back_wall)
	if not shops_ok:
		printerr("shop entrances or collision failed")
	if not passer_ok:
		printerr("passer movement or corpse failed")
	var commerce_acts: Array = hall_drawn.props.filter(func(prop: Dictionary) -> bool:
		return str(prop.get("interaction_id", "")) in ["delivery_clerk", "commercial_terminal"])
	var info_terminals: Array = hall_drawn.props.filter(func(prop: Dictionary) -> bool:
		return str(prop.get("screen", "")) == "port_information")
	var mine_hall_layout := hall_layout.duplicate(true)
	mine_hall_layout["information_terminals"] = []
	var mine_hall: Dictionary = PortPlan.build(mine_hall_layout, 0, vessel)
	var mine_info: Array = DeckPlan.new(mine_hall,
		JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))).props.filter(
		func(prop: Dictionary) -> bool: return str(prop.get("screen", "")) == "port_information")
	var selected_gallery := {"information_terminals": [1], "modules": [
		{"id": 0, "module": "galerie", "turns": 0, "rect": [0, 0, 12000, 4000],
			"joints": []},
		{"id": 1, "module": "galerie", "turns": 0, "rect": [12000, 0, 12000, 4000],
			"joints": []},
	]}
	var gallery_plan: Dictionary = PortPlan.build(selected_gallery, 0, vessel)
	var gallery_terminals: Array = DeckPlan.new(gallery_plan,
		JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))).props.filter(
		func(prop: Dictionary) -> bool: return str(prop.get("screen", "")) == "port_information")
	var no_police: Dictionary = hall_layout.duplicate(true)
	no_police.hall_services.erase("police")
	var quiet_hall: Dictionary = PortPlan.build(no_police, 0, vessel)
	var quiet_counters: Array = quiet_hall.pieces[0].props.filter(func(prop: Dictionary) -> bool:
		return str(prop.get("kind", "")) == "service_counter")
	var converted: Dictionary = PortPlan.attach(raw, vessel)
	var extended: Dictionary = PortPlan.attach(raw, vessel, 9.0)
	var multi_layout: Dictionary = layout.duplicate(true)
	multi_layout.modules.append({"id": 3, "module": "manchon", "terminal": true,
		"turns": 0, "rect": [12000, 0, 8000, 4000], "joints": []})
	var multi: Dictionary = PortPlan.attach(PortPlan.build(multi_layout, 1, vessel), vessel)
	var numbered_layout: Dictionary = multi_layout.duplicate(true)
	numbered_layout.modules[1]["dock_number"] = 2
	numbered_layout.modules[3]["dock_number"] = 1
	numbered_layout.modules[1].joints.append({"at": [12000, 2000], "side": 1, "peer": 3})
	numbered_layout.modules[3].joints.append({"at": [12000, 2000], "side": 3, "peer": 1})
	numbered_layout["dock_footprints"] = [[18, 9], [60, 18]]
	var numbered: Dictionary = PortPlan.build(numbered_layout, 1, vessel)
	var measured_layout: Dictionary = layout.duplicate(true)
	measured_layout["dock_footprints"] = [[60, 18]]
	var measured: Dictionary = PortPlan.attach(PortPlan.build(measured_layout, 1, vessel), vessel)
	var view := AboardView.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_process(false)
	var combined: Dictionary = converted.duplicate(true)
	combined.pieces.append_array(vessel.pieces)
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
		"res://data/bord.json"))
	var deck := DeckPlan.new(combined, settings)
	var joined := false
	for door: Dictionary in deck.doors:
		joined = joined or ("airlock" in door.between and door.axis == "h"
			and is_equal_approx(float(door.line), 7.0))
	var okay: bool = passer_ok and parsed.pieces[0].piece == "port_0_room" \
		and parsed.pieces[1].piece == "port_1_room" \
		and hall_counters.size() == 3 and quiet_counters.size() == 2 \
		and hall_labels.size() == 3 and commerce_acts.size() == 2 \
		and info_terminals.size() == 1 and not bool(info_terminals[0].solid) \
		and shops_ok \
		and mine_info.is_empty() \
		and gallery_terminals.size() == 1 and gallery_terminals[0].piece == "port_1_room" \
		and raw.pieces.size() == 3 and converted.pieces.size() == 4 \
		and converted.doors.size() == 3 and converted.portals.size() == 2 and joined \
		and multi.dock_markings.size() == 2 \
		and numbered.dock_markings[0].number == 1 \
		and numbered.dock_markings[0].piece == "port_3_room" \
		and numbered.dock_markings[1].piece == "port_1_room" \
		and numbered.dock_markings[0].footprint[2] == 9.0 \
		and numbered.dock_markings[0].footprint[3] == 18.0
	view._settings = settings
	view.plan = hall_drawn
	view._station_plan = hall_drawn
	view._places = Places.new(hall_drawn, settings.places)
	var officer_home: Vector2 = view._station_officer_home("port_0_room", [])
	okay = okay and officer_home.is_finite() \
		and hall_drawn.piece_named("port_0_room").rect.has_point(officer_home)
	var office: Dictionary = PortPlan.build({"modules": [{"id": 4, "module": "police",
		"turns": 0, "rect": [0, 0, 6000, 6000], "joints": []}]}, 0, vessel)
	var office_plan := DeckPlan.new(office, settings)
	view.plan = office_plan
	view._station_plan = office_plan
	view._places = Places.new(office_plan, settings.places)
	var desk_home: Vector2 = view._station_officer_home("port_4_room", [])
	okay = okay and desk_home.is_finite() \
		and office_plan.piece_named("port_4_room").rect.has_point(desk_home)
	view._station_plan = null
	var capacity_mark: Dictionary = measured.dock_markings[0]
	var footprint: Array = capacity_mark.footprint
	var capacity_rect := Rect2(float(footprint[0]), float(footprint[1]),
		float(footprint[2]), float(footprint[3]))
	var capacity_lines: Dictionary = TarmacMarks.compute(capacity_rect,
		Vector2(capacity_mark.nose), {}, {}, TarmacMarks.config())
	okay = okay and is_equal_approx(capacity_rect.size.x * capacity_rect.size.y, 1080.0) \
		and is_equal_approx(capacity_lines.frame.size.x * capacity_lines.frame.size.y, 1323.0)
	for mark: Dictionary in multi.dock_markings:
		var room := DeckPlan.new(multi, settings).piece_named(str(mark.piece))
		okay = okay and int(mark.number) in [1, 2] and room.rect.has_point(mark.at)
	for piece: Dictionary in converted.pieces:
		if piece.piece == "port_gangway":
			okay = okay and piece.rect == [6.0, 7.0, 1.0, 6.0] \
				and bool(piece.open_deck)
			continue
		var r := Rect2(piece.rect[0], piece.rect[1], piece.rect[2], piece.rect[3])
		var ship := Rect2(5, 5, 3, 2)
		okay = okay and not r.intersects(ship)
	for piece: Dictionary in extended.pieces:
		if piece.piece == "port_gangway":
			okay = okay and piece.rect == [6.0, 7.0, 1.0, 9.0]
	var open_doors: Array = []
	open_doors.resize(deck.doors.size())
	open_doors.fill(1.0)
	for index in deck.hatches.size():
		deck.hatch_open[index] = true
	var walk := Vector2(6.5, 6.5)
	for step in 90:
		walk = deck.step(walk, Vector2(0.0, 0.1), open_doors)
	okay = okay and walk.y > 14.0
	view.state = "aboard"
	view.plan = deck
	view._portals = converted.portals
	view.shown_room = str(converted.portals[0].piece)
	view.position_m = Vector2(converted.portals[0].at)
	okay = okay and view.interaction_near().get("action", "") == "port_lift"
	view.avatar = Avatar.new()
	view.camera = Camera2D.new()
	view.add_child(view.avatar)
	view.add_child(view.camera)
	var lift_key := InputEventKey.new()
	lift_key.pressed = true
	lift_key.physical_keycode = KEY_E
	view._unhandled_input(lift_key)
	var lift_release: InputEventKey = lift_key.duplicate()
	lift_release.pressed = false
	view._unhandled_input(lift_release)
	okay = okay and view.position_m.is_equal_approx(Vector2(converted.portals[0].target))
	var ground := {"on_ground": true, "modules": [
		{"id": 0, "module": "sas", "turns": 0, "rect": [0, 0, 4000, 4000],
			"joints": [{"at": [4000, 2000], "side": 1, "peer": 1}]},
		{"id": 1, "module": "manchon", "turns": 0, "rect": [4000, 0, 8000, 4000],
			"joints": [{"at": [4000, 2000], "side": 3, "peer": 0},
				{"at": [12000, 2000], "side": 1, "peer": 2}]},
		{"id": 2, "module": "aire_de_pose", "terminal": true, "turns": 0,
			"rect": [12000, -4000, 12000, 12000],
			"joints": [{"at": [12000, 2000], "side": 3, "peer": 1}]},
	]}
	var ground_plan: Dictionary = PortPlan.build(ground, 1, vessel)
	okay = okay and ground_plan.doors[-1].between[1] == "port_2_room"
	okay = okay and bool(ground_plan.pieces[-1].get("open_deck", false))
	okay = okay and PortPlan.attach(ground_plan, vessel).portals.is_empty()
	var live_view := AboardView.new()
	live_view.texts = Texts.new()
	live_view.port_gangway_length_m = 9.0
	root.add_child(live_view)
	live_view.take_port_layout({"dock": 1, "layout": layout})
	var scene := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var polo: Dictionary = scene.aboard_plan()
	scene.free()
	live_view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": polo,
		"me": {"room": "airlock"}, "crew": [], "station_npcs": [
			{"handle": 1, "name": "Port officer", "room": "port_0_room", "hp": 3}]})
	okay = okay and live_view.crew_avatars.is_empty()
	live_view.take_systems({"state": "on", "tick": 1,
		"vessel": {"berth": "Test orbital"}})
	okay = okay and live_view.crew_avatars.has("Port officer") \
		and not live_view.crew_avatars["Port officer"].visible \
		and not live_view.crowd.walkers.has("Port officer") \
		and live_view.rooms.get("Port officer") == "port_0_room"
	var terminal_id := "port_1_room"
	okay = okay and live_view.plan.piece_named(terminal_id).rect \
		== live_view._station_plan.piece_named(terminal_id).rect
	okay = okay and is_equal_approx(
		live_view.plan.piece_named("port_gangway").rect.size.y, 9.0)
	okay = okay and live_view._dock_layer.visible
	okay = okay and live_view._gangway.visible and live_view._gangway.is_open()
	okay = okay and live_view._dock_mark() == "D1"
	okay = okay and live_view._port_dock_markings.size() == 1
	okay = okay and live_view._station_plan.piece_named(terminal_id).rect.has_point(
		Vector2(live_view._port_dock_markings[0].at))
	var other_mark: Dictionary = measured.dock_markings[0].duplicate(true)
	other_mark.number = 2
	other_mark.footprint[0] = float(other_mark.footprint[0]) + 90.0
	live_view._port_dock_markings.append(other_mark)
	var other_ship := {"dock": 2, "name": "Transit", "vessel_class": "vessel_class.hopper",
		"hull": [18, 9]}
	live_view._sync_docked_ships([other_ship, {"dock": 1, "name": "Polo", "hull": [18, 9]}])
	okay = okay and live_view._docked_ship_nodes.size() == 1
	var silhouette: Node2D = live_view._docked_ship_nodes.get(2)
	okay = okay and silhouette != null and silhouette.position.is_equal_approx(
		Rect2(float(other_mark.footprint[0]), float(other_mark.footprint[1]),
			float(other_mark.footprint[2]), float(other_mark.footprint[3])).get_center() * 96.0)
	live_view._sync_docked_ships([])
	okay = okay and live_view._docked_ship_nodes.is_empty() and live_view._dock_layer.visible
	live_view._port_dock_markings.pop_back()
	var markings := live_view.tarmac_marks()
	okay = okay and not markings.is_empty() and markings.handling.size != Vector2.ZERO \
		and markings.gangway.size != Vector2.ZERO and markings.exclusion.size != Vector2.ZERO
	live_view.position_m = Vector2(6.5, 6.5)
	live_view.shown_room = "airlock"
	for frame in 110:
		live_view.advance(0.05, Vector2.DOWN)
	okay = okay and live_view.position_m.y > 16.5 and live_view.shown_room == terminal_id
	live_view._port_dock_markings = measured.dock_markings
	live_view._dock_layer.queue_redraw()
	await process_frame
	print("numbered port and ring lift: ", "OK" if okay else "FAILED")
	live_view.free()
	view.free()
	quit(0 if okay else 1)
