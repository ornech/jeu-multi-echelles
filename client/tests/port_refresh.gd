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

## A door of `room`.
func _way_in(plan, room: String) -> Vector2:
	for door: Dictionary in plan.doors:
		if room in door.between:
			return door.centre
	return Vector2.INF

## The free cells of a room, sampled every half metre.
func _free_floor(view, room: String) -> Array:
	var found := []
	var rect: Rect2 = view.plan.piece_named(room).rect
	for x in int(rect.size.x * 2):
		for y in int(rect.size.y * 2):
			var at := rect.position + Vector2(x, y) * 0.5
			if view._composite_grid.is_free(at):
				found.append(at)
	return found

func _run() -> void:
	var args := OS.get_cmdline_user_args()
	if args.is_empty():
		quit(2)
		return
	var fixture: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(fixture.aboard)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": fixture.port.layout.name}})
	var room := "port_%d_room" % PortPlan.public_hall(fixture.port.layout)
	# The middle of a room may be enclosed by furniture: stand where a door can be reached.
	var way: PackedVector2Array = view._composite_grid.path(
		_way_in(view.plan, room), view.plan.centre_of(room), true)
	var start: Vector2 = way[way.size() - 1]
	check(str(view.plan.piece_at(start).get("piece", "")) == room, "the player starts in the hall")
	view.position_m = start
	view.shown_room = room
	view.avatar.position = start * view.PX
	view.camera.position = start * view.PX
	view.camera.zoom = Vector2.ONE * 0.4
	view._toggle_pistol()
	var original_plan = view.plan
	var original_camera = view.camera
	var update: Dictionary = fixture.port.duplicate(true)
	update.tick = 8
	var message: Dictionary = fixture.aboard.duplicate(true)
	message.tick = 8
	# The follow stream sends its port snapshot again when its transport reconnects.
	view.end()
	view.take_port_layout(update)
	view.receive(message)
	check(is_same(view.plan, original_plan), "identical port snapshot reuses geometry after follow reconnect")
	check(is_same(view.camera, original_camera), "repeated layout keeps camera and all scene nodes")
	check(view.shown_room == room and view.position_m == start, "repeated layout does not teleport out of the hall")
	check(view.camera.zoom == Vector2.ONE * 0.4, "repeated layout keeps zoom")
	check(view.pistol_drawn, "repeated layout does not holster the weapon")
	# A genuine layout refresh must preserve a person already standing on valid floor.
	update.layout.style["wear"] = int(update.layout.style.get("wear", 0)) + 1
	view.take_port_layout(update)
	view.receive(message)
	check(view.shown_room == room and view.position_m.distance_to(start) < 0.001, "real layout refresh keeps physical location")
	check(view.camera.zoom == Vector2.ONE * 0.4, "real layout refresh keeps zoom")
	check(view.pistol_drawn, "real layout refresh keeps weapon state")
	# Every active faction must still be represented; a faction list update is not a new boarding.
	if not message.get("trade_counters", []).is_empty():
		var hall_plan = view.plan
		var hall_avatar = view.avatar
		var hall_grid = view._composite_grid
		var hall_floor := _free_floor(view, room)
		var hall_passers = view._port_passers
		var fleeing_slot := -1
		var fleeing_goals: Array = []
		for slot: int in hall_passers._people:
			var person: Dictionary = hall_passers._people[slot]
			if person.alive and str(person.room) == room:
				fleeing_slot = slot
				hall_passers.on_shot(person.avatar.position / view.PX, room)
				fleeing_goals = person.goals.duplicate()
				break
		var counter: Dictionary = message.trade_counters[0].duplicate(true)
		counter.issuer = int(counter.issuer) + 1000
		counter.faction = "Test faction"
		message.trade_counters.append(counter)
		var began := Time.get_ticks_msec()
		view.receive(message)
		print("Reception furniture update: %d ms" % (Time.get_ticks_msec() - began))
		check(is_same(view.plan, hall_plan) and is_same(view.avatar, hall_avatar), "new faction only changes reception furniture")
		check(is_same(view._composite_grid, hall_grid), "new faction keeps the existing full port walking grid")
		check(is_same(view._port_passers, hall_passers), "new faction does not recreate passers")
		check(view._trade_clerks.size() == message.trade_counters.size(), "new faction receives a visible vendor")
		if fleeing_slot >= 0:
			var person: Dictionary = hall_passers._people[fleeing_slot]
			check(person.fleeing and person.pending and person.goals == fleeing_goals,
				"fleeing passer replans its escape instead of freezing after furniture changes")
		var added: Array = view.plan.props.filter(func(prop: Dictionary) -> bool:
			return prop.interaction_id == "trade_clerk_%d" % int(counter.issuer))
		check(added.size() == 1, "new faction receives a physical counter with interactions")
		if added.size() == 1:
			check(not view._composite_grid.is_free(added[0].rect.get_center()), "new counter blocks walking in refreshed grid")
		# A counter set up right where the player stands pushes them aside, no further.
		var pushed: Vector2 = view.position_m
		check(view.shown_room == room and pushed.distance_to(start) < 0.5, "new faction counter does not respawn the player")
		check(view.camera.zoom == Vector2.ONE * 0.4, "new faction counter keeps zoom")
		check(view.pistol_drawn, "new faction counter keeps weapon state")
		message.trade_counters.pop_back()
		view.receive(message)
		check(is_same(view.plan, hall_plan) and is_same(view._composite_grid, hall_grid), "counter removal keeps the scene and navigation grid")
		check(view._trade_clerks.size() == message.trade_counters.size(), "removed faction no longer has a vendor")
		check(_free_floor(view, room) == hall_floor, "removed counter releases its previous collision cells")
		check(view.shown_room == room and view.position_m == pushed, "counter removal keeps the character in place")
	var before: Vector2 = view.position_m
	view.advance(0.1, Vector2.RIGHT)
	check(view.position_m != before, "walking still responds after layout updates")
	view.free()
	await process_frame
	print("port refresh: %d failures" % failures)
	quit(1 if failures else 0)
