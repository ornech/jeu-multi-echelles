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
	for frame in 4:
		await process_frame
	var room := "port_%d_room" % PortPlan.public_hall(fixture.port.layout)
	var passers = view._port_passers
	var slot := -1
	var actor
	var open: Array = view._openness()
	view.shown_room = room
	view.position_m = Vector2.INF
	var blocked := args.size() > 1 and args[1] == "blocked"
	for candidate: int in passers._people:
		if str(passers._people[candidate].room) != room:
			continue
		var from: Vector2 = passers.avatar_of(candidate).position / view.PX
		for offset: Vector2 in [Vector2(1.0, 0), Vector2(-1.0, 0), Vector2(0, 1.0), Vector2(0, -1.0)]:
			var clear: bool = view.plan.clear_melee(from, from + offset, open)
			if view.plan.is_free(from + offset, open) and clear != blocked:
				slot = candidate
				view.position_m = from + offset
				break
		if slot >= 0:
			break
	check(slot >= 0, "a passer stands in the public hall with a matching spot beside")
	if slot < 0:
		quit(1)
		return
	actor = passers.avatar_of(slot)
	var reports: Array = []
	view.contact_requested.connect(func(kind: int, target: int, _aux: int, _room: String,
			_station: bool, _shot: bool, counter: bool) -> void:
		reports.append({"kind": kind, "target": target, "counter": counter}))
	var counters: Array = []
	passers.counter_requested.connect(func(counter_slot: int, _r: String) -> void:
		counters.append(counter_slot))
	view._punch_cooldown = 0.0
	view._punch_at(actor.position / view.PX)
	check(reports.size() == 1 and reports[0].kind == 3 and reports[0].target == slot,
			"the punch is reported against the passer")
	message.tick = 5
	message.contacts = [{"kind": 3, "target": slot, "attacker": int(message.me.id),
			"hits": 1, "until": 0, "last_tick": 5, "aux": 0, "place": 0}]
	view.receive(message)
	for step in 120:
		view._process(0.05)
		if not counters.is_empty():
			break
	check(bool(passers._people[slot].fighting), "the punched passer turns to fight")
	check(not counters.is_empty(), "the punched passer hits back")
	print("failures: ", failures)
	quit(1 if failures > 0 else 0)
