extends SceneTree

const PortPlan := preload("res://deck/port_plan.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Passers := preload("res://deck/port_passers.gd")
const Activity := preload("res://deck/canteen_activity.gd")
var failures := 0


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	for module_name: String in ["cantine", "compact_cantine"]:
		for variant in 3:
			for turns in 4:
				_check_geometry(module_name, turns, variant)
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var layout := {"public_hall": 0, "information_terminals": [], "modules": [
		{"id": 0, "module": "galerie", "function": "galerie", "rect": [0, 1000, 12000, 4000], "joints": [{"peer": 1, "at": [12000, 3000]}]},
		{"id": 1, "module": "compact_cantine", "function": "cantine", "role": "service", "rect": [12000, 0, 6000, 6000], "joints": [{"peer": 0, "at": [12000, 3000]}]}]}
	var plan := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
	var grid := WalkGrid.new(plan, 0.1)
	var reservations := Activity.new()
	var rooms: Array[String] = ["port_1_room"]
	var local_settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/canteen_activity.json"))
	reservations.configure(plan, rooms, local_settings, grid.is_free, grid.grid_path)
	var occupied_probe := func(_point: Vector2) -> bool: return true
	check(not reservations.start(99, "port_1_room", occupied_probe), "occupied seats are not assigned")
	var available := func(_point: Vector2) -> bool: return false
	var capacity: int = reservations._rooms.get("port_1_room", {}).get("seats", []).size()
	for index in capacity:
		check(reservations.start(index, "port_1_room", available), "a free banquette is reserved")
	check(not reservations.start(99, "port_1_room", available), "a full canteen refuses an extra reservation")
	reservations.cancel(0)
	check(reservations.start(99, "port_1_room", available), "a cancelled reservation makes the seat available again")
	var passers := Passers.new()
	passers.configure(plan, grid, layout)
	# Short waits are test inputs, not changes to the presentation settings.
	passers._canteen_settings.service_seconds = 0.1
	passers._canteen_settings.meal_seconds = 0.3
	passers._canteen_settings.meal_variation_seconds = 0.0
	passers._canteen_settings.clear_seconds = 0.1
	passers._configure_canteen()
	root.add_child(passers)
	check(passers._canteen.supports("port_1_room"), "real compact canteen provides usable dining places")
	print("canteen geometry: ", passers._canteen._rooms)
	passers.sync([{"slot": 0, "room": "port_1_room", "alive": true}, {"slot": 1, "room": "port_1_room", "alive": true}], {})
	var saw_tray := false
	var saw_meal := false
	var completed := false
	var phases := {}
	for frame in 2400:
		passers.advance(1.0 / 30.0)
		var deadline := Time.get_ticks_msec() + 3000
		while passers.paths_pending() and Time.get_ticks_msec() < deadline:
			await process_frame
		if passers.paths_pending():
			check(false, "navigation completes")
			break
		var occupied := {}
		for slot in 2:
			var actor = passers.avatar_of(slot)
			var state: Dictionary = passers._canteen.state_of(slot)
			if not state.is_empty():
				phases[str(state.phase)] = true
				check(not occupied.has(state.seat.key), "two diners never reserve the same banquette")
				occupied[state.seat.key] = true
			saw_tray = saw_tray or actor.carrying
			saw_meal = saw_meal or (actor.seated and actor.pose == "meal")
			if not actor.seated:
				check(grid.is_free(actor.position / 96.0), "standing diners remain on walkable floor")
		completed = completed or (phases.has("to_return") and not passers._canteen.has_visit(0) and not passers._canteen.has_visit(1))
	check(saw_tray, "a passer collects and visibly carries a tray")
	check(saw_meal, "a passer sits and eats")
	check(phases.has("to_return") and completed, "a passer returns the tray and resumes circulation")
	# Interrupt an actual seated visit and check its resources and pose are released.
	var interrupted := false
	for frame in 2400:
		passers.advance(1.0 / 30.0)
		while passers.paths_pending():
			await process_frame
		for slot in 2:
			var actor = passers.avatar_of(slot)
			if actor.seated:
				var position: Vector2 = actor.position / 96.0
				passers.on_shot(position, passers.room_of_avatar(actor))
				check(not actor.seated and not actor.carrying, "a gunshot interrupts the meal and removes the tray")
				check(grid.is_free(actor.position / 96.0), "an interrupted diner stands on reachable floor")
				check(not passers._canteen.has_visit(slot), "an interrupted diner releases the seat")
				interrupted = true
				break
		if interrupted:
			break
	check(interrupted, "interruption was exercised while eating")
	print("canteen phases: ", phases.keys(), " failures: ", failures)
	passers.free()
	quit(1 if failures else 0)


func _check_geometry(module_name: String, turns: int, variant: int) -> void:
	var span := Vector2(9, 8) if module_name == "cantine" else Vector2(6, 6)
	if turns % 2:
		span = Vector2(span.y, span.x)
	var layout := {"public_hall": 99, "modules": [{"id": 1, "module": module_name,
		"function": "cantine", "turns": turns, "furniture_variant": variant, "rect": [0, 0, span.x * 1000, span.y * 1000]}]}
	var display: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var plan := DeckPlan.new(PortPlan.build(layout, 0, {}), display)
	var grid := WalkGrid.new(plan, 0.1)
	var repeated := DeckPlan.new(PortPlan.build(layout, 0, {}), display)
	check(plan.props == repeated.props, "same place keeps the same furniture")
	var bounds: Rect2 = plan.piece_named("port_1_room").rect
	for index in plan.props.size():
		var prop: Dictionary = plan.props[index]
		check(bounds.encloses(prop.rect), "furniture remains inside the room")
		for other in range(index + 1, plan.props.size()):
			check(not (prop.rect as Rect2).intersects(plan.props[other].rect), "furniture does not overlap")
	var activity := Activity.new()
	var rooms: Array[String] = ["port_1_room"]
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/canteen_activity.json"))
	activity.configure(plan, rooms, settings, grid.is_free, grid.grid_path)
	check(activity.supports("port_1_room"), "%s rotation %d has usable activity points" % [module_name, turns])
	if activity.supports("port_1_room"):
		var room: Dictionary = activity._rooms["port_1_room"]
		var expected := 8 if module_name == "cantine" else 4
		check(room.seats.size() == expected, "%s layout %d rotation %d: every banquette is accessible (%d/%d)" % [module_name, variant, turns, room.seats.size(), expected])
		var entrance := Vector2(0.5, span.y * 0.5)
		if turns == 1: entrance = Vector2(span.x * 0.5, 0.5)
		elif turns == 2: entrance = Vector2(span.x - 0.5, span.y * 0.5)
		elif turns == 3: entrance = Vector2(span.x * 0.5, span.y - 0.5)
		check(not grid.path(entrance, room.service).is_empty(), "the entrance remains connected to service")
		for seat: Dictionary in room.seats:
			check(not grid.path(room.service, seat.approach).is_empty(), "reserved banquette is reachable from service")
