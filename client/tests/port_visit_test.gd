extends SceneTree
## Tests of `specs/noyau/visite-d-un-port.md` on a layout given after `--`:
## `godot --headless --path client -s res://tests/port_visit_test.gd -- <layout.json>`.

const PortPlan := preload("res://visit/port_plan.gd")
const FurnitureDrawing := preload("res://visit/furniture_drawing.gd")
const PortGate := preload("res://visit/port_gate.gd")
## Side of the cells walked over, in metres.
const CELL := 0.5

var _failures := 0


func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	var layout: Variant = JSON.parse_string(FileAccess.get_file_as_string(args[0])) \
			if not args.is_empty() else null
	_check(layout is Dictionary and not layout.bases.is_empty(), "a layout with bases")
	_furnished_scenes()
	if layout is Dictionary:
		for base: Dictionary in layout.bases:
			_walk_everywhere(base)
			_looks_its_own(base)
		await _drive_the_scene(layout.bases)
		await _enter_from_the_game(layout.bases)
	if _failures == 0:
		print("port visit tests: OK")
	quit(mini(_failures, 1))


## `VP-T07`: in every module scene, the furniture is of a drawn kind, stays inside its room and
## leaves free the entry of each door and the centre of the module.
func _furnished_scenes() -> void:
	for file: String in DirAccess.get_files_at("res://lieux"):
		if file.get_extension() != "tscn":
			continue
		var module: Node = (load("res://lieux/" + file) as PackedScene).instantiate()
		var entries: Array[Rect2] = []
		var bounds := Rect2()
		for child in module.get_children():
			var local := Rect2(child.offset_left, child.offset_top,
					child.offset_right - child.offset_left, child.offset_bottom - child.offset_top)
			local = Rect2(local.position / PortPlan.PX, local.size / PortPlan.PX)
			if "genre" in child:
				bounds = local if not bounds.has_area() else bounds.merge(local)
			else:
				entries.append(local.grow(0.5))
		entries.append(Rect2(bounds.get_center() - Vector2(0.5, 0.5), Vector2.ONE))
		for piece in module.get_children():
			if not "genre" in piece:
				continue
			var floor_of_piece := Rect2(Vector2.ZERO,
					Vector2(piece.offset_right - piece.offset_left,
					piece.offset_bottom - piece.offset_top) / PortPlan.PX)
			var origin := Vector2(piece.offset_left, piece.offset_top) / PortPlan.PX
			for prop in piece.get_children():
				var where := "%s: %s" % [file, prop.name]
				var spot: Rect2 = prop.footprint()
				_check(prop.kind in FurnitureDrawing.KINDS, where + " is of a drawn kind")
				_check(floor_of_piece.grow(-PortPlan.WALL * 0.5).encloses(spot),
						where + " stays inside its room")
				spot.position += origin
				_check(not prop.solid or not entries.any(func(entry: Rect2) -> bool:
						return entry.intersects(spot)), where + " leaves doors and centre free")
		module.free()


## `VP-T10`: the port takes the colours of the layout, and its sign names it and who holds it.
func _looks_its_own(base: Dictionary) -> void:
	var plan := PortPlan.new(base)
	var look: Dictionary = base.style
	_check(plan.style.walls == Color(str(look.walls)) and plan.style.floor == Color(str(look.floor))
			and plan.style.accent == Color(str(look.accent)) and plan.style.wear == int(look.wear),
			"%s: the plan takes the look of the layout" % base.name)
	var lines := PackedStringArray([str(base.name)])
	if base.get("authority") != null:
		lines.append(str(base.authority))
	_check(plan.sign_lines == lines, "%s: the sign names the port and who holds it" % base.name)


## `VP-T08`: every shop, service and authority is furnished, and solid furniture stops the walker.
func _furniture_stops(base: Dictionary, plan: PortPlan) -> void:
	for module: Dictionary in base.modules:
		if not str(module.role) in ["service", "authority"]:
			continue
		var at: Array = module.rect
		var rect := Rect2(float(at[0]), float(at[1]), float(at[2]), float(at[3]))
		rect = Rect2(rect.position / 1000.0, rect.size / 1000.0)
		_check(plan.furniture.any(func(item: Dictionary) -> bool:
				return rect.encloses(item.rect)), "%s: %s is furnished" % [base.name, module.function])
	for item: Dictionary in plan.furniture:
		_check(not item.solid or not plan.is_free((item.rect as Rect2).get_center()),
				"%s: a %s stops the walker" % [base.name, item.kind])


## `VP-T04`: choose the first base, walk with a key, go back to the list. `VP-T06`: in a station,
## Enter in a room of the lift leads to the other one.
func _drive_the_scene(bases: Array) -> void:
	var visit: Node = load("res://visit/port_visit.tscn").instantiate()
	root.add_child(visit)
	await process_frame
	var list: ItemList = visit.get_node("Screen/Bases")
	var camera: Camera2D = visit.get_node("Camera")
	await _press(KEY_ENTER, 2)
	_check(not list.visible, "Enter opens the selected base")
	var before := camera.position
	await _press(KEY_A, 30)
	_check(camera.position.x < before.x and camera.position.y == before.y, "a key walks")
	await _press(KEY_ESCAPE, 2)
	_check(list.visible, "Escape goes back to the list")
	await _read_a_board(visit, bases)
	for index in bases.size():
		if not bases[index].has("ring"):
			continue
		var plan := PortPlan.new(bases[index])
		list.select(index)
		await _press(KEY_ENTER, 2)
		# Walking to the lift by keys would depend on the plan drawn: the walker is put there.
		visit._move_to(plan.lift[0].get_center())
		await _press(KEY_ENTER, 2)
		_check(camera.position == plan.lift[1].get_center() * visit.PPM, "the lift leads to the hub")
		await _press(KEY_ENTER, 2)
		_check(camera.position == plan.lift[0].get_center() * visit.PPM, "the lift leads back")
		return
	_check(false, "a layout with a station")


## `VP-T12`: by a board, Enter shows the plan with the walker on it, who no longer moves; Escape
## closes the plan only. Away from a board, Enter shows nothing.
func _read_a_board(visit: Node, bases: Array) -> void:
	var list: ItemList = visit.get_node("Screen/Bases")
	var camera: Camera2D = visit.get_node("Camera")
	var board: Control = visit.get_node("Screen/Board")
	# Without a screen the window is tiny: give it the size of the game.
	root.size = Vector2i(ProjectSettings.get_setting("display/window/size/viewport_width"),
			ProjectSettings.get_setting("display/window/size/viewport_height"))
	var plan := PortPlan.new(bases[0])
	list.select(0)
	await _press(KEY_ENTER, 2)
	await _press(KEY_ENTER, 2)
	_check(not board.visible, "no plan away from a board")
	visit._move_to(plan.boards[0])
	await _press(KEY_ENTER, 2)
	_check(board.visible, "Enter by a board opens the plan")
	var here: Vector2 = board.spot_of(plan.boards[0])
	_check(board.get_rect().has_point(here), "the walker is on the plan")
	_check(here != board.spot_of(plan.boards[-1]), "two places are two spots on the plan")
	var before := camera.position
	await _press(KEY_A, 10)
	_check(camera.position == before, "one does not walk while reading")
	await _press(KEY_ESCAPE, 2)
	_check(not board.visible and not list.visible, "Escape closes the plan, not the port")
	await _press(KEY_ESCAPE, 2)


## `VP-T13`: entered from the game, the port opens on the berth where the vessel is, the walker
## on its dock, and Escape asks to go back aboard.
func _enter_from_the_game(bases: Array) -> void:
	var visit: Node = load("res://visit/port_visit.tscn").instantiate()
	visit.embedded = true
	visit.base = bases[0]
	var asked := [0]
	visit.closed.connect(func() -> void: asked[0] += 1)
	root.add_child(visit)
	await process_frame
	var camera: Camera2D = visit.get_node("Camera")
	_check(not visit.get_node("Screen/Bases").visible, "no list from the game")
	var plan := PortPlan.new(bases[0])
	_check(plan.modules.any(func(module: Dictionary) -> bool:
			return module.role == "berth" and module.centre * visit.PPM == camera.position),
			"the walker arrives on a dock")
	await _press(KEY_ESCAPE, 2)
	_check(asked[0] == 1, "Escape asks to go back aboard")
	visit.free()
	if FileAccess.file_exists(PortGate.LAYOUT):
		# Through the gate: the keys must reach the visit inside its own viewport.
		var gate := PortGate.new()
		gate.berth = str(bases[0].name)
		gate.closed.connect(func() -> void: asked[0] += 1)
		root.add_child(gate)
		gate.size = Vector2(root.size)
		await process_frame
		await _press(KEY_ESCAPE, 2)
		_check(asked[0] == 2, "the gate opens the port of the berth and passes the keys on")
		gate.free()


func _press(code: Key, frames: int) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventKey.new()
		event.physical_keycode = code
		event.keycode = code
		event.pressed = pressed
		Input.parse_input_event(event)
		for i in frames:
			await process_frame


## `VP-T02`, `VP-T03` and `VP-T05`: walking from the centre reaches every module through the doors
## and the lift, no path leaves the rooms, and the ring of a station is walked past its ends.
func _walk_everywhere(base: Dictionary) -> void:
	var plan := PortPlan.new(base)
	_furniture_stops(base, plan)
	var start := Vector2i((plan.modules[0].centre / CELL).floor())
	var seen := {start: true}
	var queue: Array[Vector2i] = [start]
	var outside := 0
	var crossed := false
	while not queue.is_empty() and outside == 0:
		var cell: Vector2i = queue.pop_back()
		var from := (Vector2(cell) + Vector2(0.5, 0.5)) * CELL
		var lifted := plan.across_lift(from)
		var above := Vector2i((lifted / CELL).floor())
		if lifted != from and not seen.has(above):
			seen[above] = true
			queue.append(above)
		for way: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
			var to := (Vector2(cell + way) + Vector2(0.5, 0.5)) * CELL
			var at := plan.wrapped(to)
			var next := Vector2i((at / CELL).floor())
			if seen.has(next) or plan.step(from, to - from).distance_to(at) > 0.001:
				continue
			crossed = crossed or at.distance_to(to) > 1.0
			seen[next] = true
			queue.append(next)
			if not plan.in_a_room(to):
				outside += 1
	_check(outside == 0, "%s: the walls close the port" % base.name)
	if outside > 0:
		return
	_check(crossed == base.has("ring"), "%s: the ring is walked past its ends" % base.name)
	var reached := {}
	for cell: Vector2i in seen:
		reached[Vector2i(((Vector2(cell) + Vector2(0.5, 0.5)) * CELL).floor())] = true
	for module: Dictionary in plan.modules:
		var near := Vector2i((module.centre as Vector2).floor())
		var found := false
		for x in range(-1, 2):
			for y in range(-1, 2):
				found = found or reached.has(near + Vector2i(x, y))
		_check(found, "%s: %s is reached" % [base.name, module.function])
	# `VP-T11`: a board at the centre of the port and one in the hub of a station, all reached.
	_check(not plan.boards.is_empty()
			and plan.distance(plan.boards[0], plan.modules[0].centre) <= 2.5,
			"%s: a board at the centre" % base.name)
	_check(plan.lift.is_empty() or plan.boards.any(func(board: Vector2) -> bool:
			return plan.lift[1].has_point(board)), "%s: a board in the hub" % base.name)
	for board: Vector2 in plan.boards:
		_check(plan.is_free(board) and reached.has(Vector2i(board.floor())),
				"%s: the board at %s is reached" % [base.name, board])


func _check(condition: bool, what: String) -> void:
	if not condition:
		_failures += 1
		printerr("FAILED: ", what)
