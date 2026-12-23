extends SceneTree

const Aboard := preload("res://deck/aboard_view.gd")
const PortPlan := preload("res://deck/port_plan.gd")
const Texts := preload("res://scripts/texts.gd")
const Desk := preload("res://scripts/counter_desk.gd")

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
	check(message.get("trade_counters", []).size() >= 2,
		"the station represents local and allied or neutral factions")
	if message.get("trade_counters", []).size() < 2:
		quit(1)
		return
	var first: Dictionary = message.trade_counters[0]
	var second: Dictionary = message.trade_counters[1]
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(message)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": fixture.port.layout.name}})
	check(view._trade_clerks.size() == message.trade_counters.size(), "one vendor per represented faction")
	check(view.plan.reports.is_empty(), "docked vessel keeps its furniture clear of the doors: %s" % [view.plan.reports])
	for prop: Dictionary in view._station_plan.props:
		if not str(prop.get("interaction_id", "")).begins_with("trade_clerk_"):
			continue
		var issuer := int(prop.subject)
		var name := "trade_%d_%d" % [int(first.counter), issuer]
		var actor = view._trade_clerks.get(name)
		check(actor != null, "vendor exists at its counter")
		if actor == null:
			continue
		var front := Vector2.DOWN.rotated(float(prop.turns) * PI * 0.5)
		check((actor.position / 96.0 - prop.rect.get_center()).dot(front) < -0.5,
			"vendor remains behind rotated counter")
		check(actor.facing.dot(front) > 0.99, "vendor faces its entrance")
	for officer: Dictionary in message.station_npcs:
		check(view.crew_avatars[officer.name].visible, "idle officers are seen at their post")
	var retained_plan = view.plan
	first.hp = 0
	first.corpse_visible = false
	message.tick = 2
	view.receive(message)
	check(is_same(view.plan, retained_plan), "health change does not rebuild port")
	check(not view.faction_clerk_available(int(first.issuer)), "dead vendor has no dialogue")
	check(view.faction_clerk_available(int(second.issuer)), "other faction remains available")
	for prop: Dictionary in view._station_plan.props:
		if str(prop.get("interaction_id", "")) != "trade_terminal_%d" % int(first.issuer):
			continue
		view.shown_room = str(prop.piece)
		view.position_m = prop.rect.get_center() + Vector2.DOWN.rotated(float(prop.turns) * PI * 0.5) * 0.75
		check(view.interaction_near().get("interaction_id", "") == prop.interaction_id,
			"terminal of the dead vendor remains usable")
	var desk := Desk.new()
	desk.issuer = 0
	check(desk._for_issuer({"contracts": [{"issuer": first.issuer}, {"issuer": second.issuer}]}).contracts.size() == 2,
		"each faction desk shows every station contract")
	desk._unit.free()
	desk.free()
	var reception := "port_%d_room" % PortPlan.public_hall(fixture.port.layout)
	var ambience = view._station_ambience
	ambience.follow(view.position_m, reception, true, 1.0)
	var hall_db := float(ambience.mix_state().ventilation_db)
	ambience.follow(view.position_m, "airlock", true, 1.0)
	check(float(ambience.mix_state().ventilation_db) < hall_db - 10.0, "station muffles inside vessel")
	ambience.react_to_shot()
	ambience.follow(view.position_m, reception, true, 0.1)
	check(float(ambience.mix_state().duck) > 0.0, "shot changes ambient mix")
	ambience.follow(view.position_m, "airlock", false, 1.0)
	check(float(ambience.mix_state().gain) == 0.0, "station audio stops in flight")
	view.free()
	await process_frame
	print("port services: %d failures" % failures)
	quit(1 if failures else 0)
