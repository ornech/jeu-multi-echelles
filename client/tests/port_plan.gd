extends SceneTree
## A numbered orbital dock joins the vessel, while the lift crosses the ring gap.
## Run: godot --headless --path client --script res://tests/port_plan.gd

const PortPlan = preload("res://deck/port_plan.gd")
const AboardView = preload("res://deck/aboard_view.gd")
const DeckPlan = preload("res://deck/deck_plan.gd")
const Texts = preload("res://scripts/texts.gd")
const Avatar = preload("res://deck/avatar.gd")
const TarmacMarks = preload("res://deck/tarmac_marks.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var layout := {"modules": [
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
	var converted: Dictionary = PortPlan.attach(raw, vessel)
	var extended: Dictionary = PortPlan.attach(raw, vessel, 9.0)
	var multi_layout: Dictionary = layout.duplicate(true)
	multi_layout.modules.append({"id": 3, "module": "manchon", "terminal": true,
		"turns": 0, "rect": [12000, 0, 8000, 4000], "joints": []})
	var multi: Dictionary = PortPlan.attach(PortPlan.build(multi_layout, 1, vessel), vessel)
	var measured_layout: Dictionary = layout.duplicate(true)
	measured_layout["dock_footprints"] = [[60, 18]]
	var measured: Dictionary = PortPlan.attach(PortPlan.build(measured_layout, 1, vessel), vessel)
	var view := AboardView.new()
	view.texts = Texts.new()
	root.add_child(view)
	var combined: Dictionary = converted.duplicate(true)
	combined.pieces.append_array(vessel.pieces)
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
		"res://data/bord.json"))
	var deck := DeckPlan.new(combined, settings)
	var joined := false
	for door: Dictionary in deck.doors:
		joined = joined or ("airlock" in door.between and door.axis == "h"
			and is_equal_approx(float(door.line), 7.0))
	var okay: bool = raw.pieces.size() == 3 and converted.pieces.size() == 4 \
		and converted.doors.size() == 3 and converted.portals.size() == 2 and joined \
		and multi.dock_markings.size() == 2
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
	live_view.take_pilot({"state": "on", "tick": 1,
		"vessel": {"berth": "Test orbital"}})
	var scene := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var polo: Dictionary = scene.aboard_plan()
	scene.free()
	live_view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": polo,
		"me": {"room": "airlock"}, "crew": []})
	var terminal_id := "port_1_room"
	okay = okay and live_view.plan.piece_named(terminal_id).rect \
		== live_view._station_plan.piece_named(terminal_id).rect
	okay = okay and is_equal_approx(
		live_view.plan.piece_named("port_gangway").rect.size.y, 9.0)
	okay = okay and live_view._dock_layer.visible
	okay = okay and live_view._dock_detail_layer.visible
	okay = okay and live_view._dock_mark() == "D1"
	okay = okay and live_view._port_dock_markings.size() == 1
	okay = okay and live_view._station_plan.piece_named(terminal_id).rect.has_point(
		Vector2(live_view._port_dock_markings[0].at))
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
