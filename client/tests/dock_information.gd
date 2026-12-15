extends SceneTree

const PortPlan := preload("res://deck/port_plan.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")

var failures := 0

func _initialize() -> void:
	call_deferred("_run")

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)

func _run() -> void:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var args := OS.get_cmdline_user_args()
	if not args.is_empty():
		var fixture: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
		var layout: Dictionary = fixture.port.layout
		var source := PortPlan.build(layout, 0, {})
		var plan := DeckPlan.new(source, settings)
		for module: Dictionary in layout.modules:
			if module.get("dock_number") == null:
				continue
			var room := "port_%d_room" % int(module.id)
			var found: Array = plan.props.filter(func(prop: Dictionary) -> bool:
				return prop.piece == room and prop.interaction_id == "port_information")
			check(found.size() == 1, "one information terminal at dock %s" % str(module.dock_number))
	# Check both ground and orbital models under all quarter turns, using a local grid.
	for name: String in ["manchon", "aire_de_pose"]:
		var module = load("res://lieux/%s.tscn" % name).instantiate()
		var geometry: Dictionary = module.geometry()
		module.free()
		var room_data: Dictionary = geometry.pieces[0]
		for turns in 4:
			var span := Vector2(room_data.rect[2], room_data.rect[3])
			if turns % 2:
				span = Vector2(span.y, span.x)
			var layout := {"on_ground": name == "aire_de_pose", "modules": [
				{"id": 0, "module": name, "function": name, "rect": [0, 0, int(span.x * 1000), int(span.y * 1000)],
				"turns": turns, "dock_number": 1, "terminal": true, "joints": []}]}
			var plan := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
			var terminals: Array = plan.props.filter(func(prop: Dictionary) -> bool: return prop.interaction_id == "port_information")
			check(terminals.size() == 1, "%s terminal survives rotation %d" % [name, turns])
			if terminals.size() == 1:
				var terminal: Dictionary = terminals[0]
				check(plan.piece_named(str(terminal.piece)).rect.encloses(terminal.rect), "terminal is inside its dock")
				var grid := WalkGrid.new(plan, 0.1)
				var nearby := false
				for side in 8:
					var point: Vector2 = terminal.rect.get_center() + Vector2.from_angle(side * TAU / 8) * 0.9
					nearby = nearby or grid.is_free(point)
				check(nearby, "terminal remains reachable beside its wall")
	print("dock information: %d failures" % failures)
	quit(1 if failures else 0)
