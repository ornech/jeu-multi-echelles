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
	check(message.get("trade_counters", []).size() == 1, "initial offer materializes its issuer")
	if message.get("trade_counters", []).is_empty():
		quit(1)
		return
	var first: Dictionary = message.trade_counters[0]
	var second: Dictionary = first.duplicate(true)
	second.issuer = int(first.issuer) + 1
	second.faction = "Second test faction"
	message.trade_counters.append(second)
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(message)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": fixture.port.layout.name}})
	check(view._trade_clerks.size() == 2, "one vendor for each faction")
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
		check(not view.crew_avatars[officer.name].visible, "officers stay inside their post while idle")
		check(not view.crowd.walkers.has(officer.name), "idle reserves need no walking calculation")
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
	desk.issuer = int(first.issuer)
	check(desk._for_issuer({"contracts": [{"issuer": first.issuer}, {"issuer": second.issuer}]}).contracts.size() == 1,
		"faction desk filters its offers")
	desk._unit.free()
	desk.free()
	var reception := "port_%d_room" % PortPlan.public_hall(fixture.port.layout)
	message.port_shot = {"room": reception, "x_mm": 16000, "y_mm": 16000, "tick": 2}
	message.port_police = {"room": reception, "warnings": 1, "observed": null,
		"addressed_to_me": true, "fired": false, "closed": false}
	message.station_npcs[1].room = reception
	view.receive(message)
	for officer: Dictionary in message.station_npcs:
		var actor = view.crew_avatars.get(officer.name)
		check(actor != null and actor.helmet_color == Color("111820") and actor.pistol_drawn,
			"alerted police draw their weapon and wear black helmets")
	var before := {}
	for officer: Dictionary in message.station_npcs:
		var name := str(officer.name)
		before[name] = view.crowd.walkers[name].position_m
		check(view.plan.piece_at(before[name]).get("piece", "") == reception,
			"reinforcements spawn at the local post, never on another level")
	var openness: Array = []
	openness.resize(view.plan.doors.size())
	openness.fill(1.0)
	for step in 120:
		view.crowd.advance(0.05, openness, Vector2.INF, false)
	for officer: Dictionary in message.station_npcs:
		var name := str(officer.name)
		check(view.crowd.walkers[name].position_m.distance_to(before[name]) > 0.1,
			"officer walks out of the post")
	message.port_police.closed = true
	view.receive(message)
	for officer: Dictionary in message.station_npcs:
		check(view.crew_avatars[officer.name].visible, "returning officer stays visible")
	for step in 600:
		view.crowd.advance(0.05, openness, Vector2.INF, false)
		view._police_deployment.advance()
	for officer: Dictionary in message.station_npcs:
		check(not view.crew_avatars[officer.name].visible, "officer disappears after returning inside")
		check(not view.crowd.walkers.has(officer.name), "returned officer has no walking calculation")
	var other_room := str(fixture.aboard.station_npcs[1].room)
	message.port_police.closed = false
	message.port_police.room = other_room
	message.port_shot.room = other_room
	message.port_shot.x_mm = 4000
	message.port_shot.y_mm = 4000
	for officer: Dictionary in message.station_npcs:
		officer.room = other_room
	view.receive(message)
	for officer: Dictionary in message.station_npcs:
		var walker = view.crowd.walkers.get(officer.name)
		check(walker != null, "other level has its local deployment post")
		if walker != null:
			check(view.plan.piece_at(walker.position_m).get("piece", "") == other_room,
				"officer emerges on the requested level without taking a lift")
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
