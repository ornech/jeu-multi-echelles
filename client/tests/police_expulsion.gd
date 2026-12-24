extends SceneTree
## The graduated answer of the port police on the display: a reminder without handcuffs, then
## the walk back to the vessel through the lift, and the port closed behind the character.

const Aboard := preload("res://deck/aboard_view.gd")
const Texts := preload("res://scripts/texts.gd")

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
	root.size = Vector2i(1280, 900)
	var fixture: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
	var message: Dictionary = fixture.aboard.duplicate(true)
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(message)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": fixture.port.layout.name}})

	# A shot without a victim: the officers come and talk, they do not handcuff.
	var room := "port_0_room"
	view._place_in(room)
	var here: Vector2 = view.position_m
	var local: Vector2i = view._port_passers.local_from_point(room, here)
	for officer: Dictionary in message.station_npcs:
		officer.room = room
	message.port_police = {"room": room, "alert_tick": 1, "warnings": 1, "shots": 0,
		"closed": false, "fired": false, "addressed_to_me": true, "cuffed": false,
		"escort_post": null, "detained": false, "arrest": false, "fine": null, "owed": 0,
		"bail_decimals": 3,
		"target_pose": {"room": room, "x_mm": local.x, "y_mm": local.y, "armed": false}}
	view.receive(message)
	var contacts: Array = []
	view.police_contact_reached.connect(func(handle: int) -> void: contacts.append(handle))
	for step in 200:
		view.advance(0.05, Vector2.ZERO)
	check(contacts.is_empty(), "no handcuffs for a shot without a victim")
	message.port_police.closed = true
	message.port_police.fine = 0
	view.receive(message)
	check(view._place.text.contains(view.texts.text("client.police.reminder")),
		"the reminder of the law is readable")

	# Someone is wounded: handcuffs, a fine partly unpaid, and the way back to the vessel.
	message.port_police.merge({"alert_tick": 9, "closed": false, "fine": null}, true)
	view.receive(message)
	message.me.cuffed = true
	message.port_police.merge({"cuffed": true, "arrest": true, "fine": 1000000,
		"owed": 400000}, true)
	view.receive(message)
	check(view._place.text.contains("400"), "the debt is announced")
	check(view._escort != null, "the escort starts without a police post")
	if view._escort == null:
		quit(1)
		return
	var reports: Array = []
	view.police_escort_progressed.connect(func(module: int, _x: int, _y: int,
			arrived: bool) -> void: reports.append([module, arrived]))
	for step in 6000:
		view.advance(0.05, Vector2.ZERO)
		if not reports.is_empty() and reports.back()[1]:
			break
	check(not reports.is_empty() and reports.back()[1], "the escort reaches the vessel")
	var docks: Array = fixture.port.layout.modules.filter(func(module: Dictionary) -> bool:
		return str(module.get("role", "")) == "berth").map(func(module: Dictionary) -> int:
			return int(module.id))
	if not reports.is_empty():
		check(docks.has(reports.back()[0]), "the escort ends at a dock")

	# The port is closed behind the character, whose vessel keeps its freedom.
	message.me.cuffed = false
	message.port_police.merge({"cuffed": false, "closed": true}, true)
	message["port_closed_until_ms"] = int(message.get("world_time_ms", 0)) + 86400000
	view.receive(message)
	check(not view.plan.piece_named(view.shown_room).get("local_only", false),
		"the character is back aboard")
	var way: Dictionary = view._vessel_doorway()
	var outward: Vector2 = (way.centre - view.position_m).normalized()
	for step in 100:
		view.advance(0.05, outward)
	check(not view.plan.piece_at(view.position_m).get("local_only", false),
		"the door of the port stays closed")
	view._police_verdict_left = 0.0
	view._show_state()
	check(view._place.text.contains("24 h"), "the time left is given")
	message.erase("port_closed_until_ms")
	view.receive(message)
	for step in 100:
		view.advance(0.05, outward)
	check(view.plan.piece_at(view.position_m).get("local_only", false),
		"the port opens again after the delay")

	_reinforcements(view, message, room)
	view.free()
	print("police expulsion: %d failure(s)" % failures)
	quit(1 if failures else 0)


## Patrol dead: the reinforcements are announced, warn anew, then the authority wants the
## character, whose notice stays readable.
func _reinforcements(view: Aboard, message: Dictionary, room: String) -> void:
	view._place_in(room)
	view._police_verdict_left = 0.0
	message.port_police = {"room": room, "alert_tick": 40, "warnings": 3, "shots": 0,
		"wave": 0, "closed": false, "fired": false, "addressed_to_me": true, "cuffed": false,
		"escort_post": null, "detained": false, "arrest": true, "fine": null, "owed": 0,
		"bail_decimals": 3, "target_pose": {"room": room, "x_mm": 0, "y_mm": 0, "armed": true}}
	view.receive(message)
	for officer: Dictionary in message.station_npcs:
		officer.hp = 0
	var patrol: Array = message.station_npcs.map(func(officer: Dictionary) -> String:
		return str(officer.name))
	for index in 4:
		var officer: Dictionary = message.station_npcs[0].duplicate(true)
		officer.merge({"handle": 1001 + index, "name": "Renfort %d" % index, "hp": 3}, true)
		message.station_npcs.append(officer)
	message.port_police.merge({"wave": 1, "warnings": 0}, true)
	view.receive(message)
	view.advance(0.05, Vector2.ZERO)
	view._show_state()
	check(view._place.text.contains(view.texts.text("client.police.reinforcements")),
		"the reinforcements are announced")
	check(view._station_npc_handles.size() == patrol.size() + 4, "every officer has a place")
	message.port_police.warnings = 1
	view.receive(message)
	var said: Array = view.bubbles.values().map(func(bubble: Object) -> String:
		return str(bubble.text))
	check(said.has(view.texts.text("client.police.warning_3")), "their only warning is the last")

	message.port_police.merge({"closed": true}, true)
	message["wanted"] = [{"authority": "Tycho", "bail": 15000000, "decimals": 3, "here": true}]
	view.receive(message)
	view._show_state()
	check(view._place.text.contains("Tycho"), "the notice names the authority")
	view._police_verdict_left = 0.0
	view._show_state()
	check(view._place.text.contains("15"), "the bail stays readable")
	message.erase("wanted")
	view.receive(message)
	view._show_state()
	check(not view._place.text.contains("15"), "a settled notice disappears")
