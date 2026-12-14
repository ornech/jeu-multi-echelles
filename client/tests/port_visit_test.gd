extends SceneTree
## Tests of `specs/noyau/visite-d-un-port.md` on a layout given after `--`:
## `godot --headless --path client -s res://tests/port_visit_test.gd -- <layout.json>`.

const PortPlan := preload("res://visit/port_plan.gd")
## Side of the cells walked over, in metres.
const CELL := 0.5

var _failures := 0


func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	var layout: Variant = JSON.parse_string(FileAccess.get_file_as_string(args[0])) \
			if not args.is_empty() else null
	_check(layout is Dictionary and not layout.bases.is_empty(), "a layout with bases")
	if layout is Dictionary:
		for base: Dictionary in layout.bases:
			_walk_everywhere(base)
		await _drive_the_scene()
	if _failures == 0:
		print("port visit tests: OK")
	quit(mini(_failures, 1))


## `VP-T04`: choose the first base, walk with a key, go back to the list.
func _drive_the_scene() -> void:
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


func _press(code: Key, frames: int) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventKey.new()
		event.physical_keycode = code
		event.keycode = code
		event.pressed = pressed
		Input.parse_input_event(event)
		for i in frames:
			await process_frame


## `VP-T02` and `VP-T03`: walking from the centre reaches every module through the doors, and no
## path leaves the rooms.
func _walk_everywhere(base: Dictionary) -> void:
	var plan := PortPlan.new(base)
	var start := Vector2i((plan.modules[0].centre / CELL).floor())
	var seen := {start: true}
	var queue: Array[Vector2i] = [start]
	var outside := 0
	while not queue.is_empty() and outside == 0:
		var cell: Vector2i = queue.pop_back()
		var from := (Vector2(cell) + Vector2(0.5, 0.5)) * CELL
		for way: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
			var next := cell + way
			if seen.has(next):
				continue
			var to := (Vector2(next) + Vector2(0.5, 0.5)) * CELL
			if plan.step(from, to - from).distance_to(to) > 0.001:
				continue
			seen[next] = true
			queue.append(next)
			if not plan.in_a_room(to):
				outside += 1
	_check(outside == 0, "%s: the walls close the port" % base.name)
	if outside > 0:
		return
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


func _check(condition: bool, what: String) -> void:
	if not condition:
		_failures += 1
		printerr("FAILED: ", what)
