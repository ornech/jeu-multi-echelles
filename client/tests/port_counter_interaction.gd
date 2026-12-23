extends SceneTree
## Named faction desks must answer E along their accessible public counter, without offers.

const Aboard := preload("res://deck/aboard_view.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Texts := preload("res://scripts/texts.gd")

class QuietClient extends "res://scripts/main.gd":
	func _ready() -> void:
		pass

	func _process(_delta: float) -> void:
		pass


class EmptyCounterFeed extends "res://scripts/feed.gd":
	func request(_view: String) -> Dictionary:
		return {"type": "view", "counter": 123, "tick": 1,
			"contracts": [], "prices": [], "payment_decimals": 2}

	func _intent(_args: PackedStringArray) -> Dictionary:
		return {"type": "intent.result", "outcome": "accepted"}


var failures := 0
var checks := 0


func _initialize() -> void:
	create_timer(45.0).timeout.connect(func() -> void:
		printerr("Faction desk verification timed out")
		quit(2))
	call_deferred("_run")


func check(value: bool, label: String) -> void:
	checks += 1
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _run() -> void:
	var args := OS.get_cmdline_user_args()
	if args.is_empty():
		printerr("Expected server fixture path")
		quit(2)
		return
	var fixture: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
	if args.size() > 1 and args[1] == "panels":
		check(await verify_copied_desks(fixture), "all reception counters open their actual panels")
		print("Counter panels: %d checks, %d failures" % [checks, failures])
		quit(1 if failures else 0)
		return
	check(verify_desks(fixture, false), "recorded faction desks verification completes")
	check(verify_desks(fixture, true), "eight empty faction desks verification completes")
	check(verify_fallback(fixture), "unaffiliated clerk and terminal verification completes")
	check(await verify_copied_desks(fixture), "copied hall counters open their actual panels")
	print("Faction desk interaction: %d checks, %d failures" % [checks, failures])
	quit(1 if failures else 0)


func make_view(fixture: Dictionary, message: Dictionary) -> Aboard:
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(message)
	view.take_systems({"state": "on", "tick": 1,
		"vessel": {"berth": str(fixture.port.layout.name)}})
	return view


func verify_desks(fixture: Dictionary, full: bool) -> bool:
	var message: Dictionary = fixture.aboard.duplicate(true)
	if full:
		var prototype: Dictionary = message.trade_counters[0]
		message.trade_counters = []
		for index in 8:
			var entry: Dictionary = prototype.duplicate(true)
			entry.issuer = 100 + index
			entry.faction = "Test faction %d" % index
			entry.hp = 3
			entry.contracts = []
			message.trade_counters.append(entry)
	var view := make_view(fixture, message)
	var events: Array = []
	view.interaction_used.connect(func(id: String, screen: String, _index: int, _page: String, subject: String) -> void:
		events.append({"id": id, "screen": screen, "subject": subject}))
	var checked := 0
	for prop: Dictionary in view.plan.props:
		if not str(prop.get("interaction_id", "")).begins_with("trade_clerk_"):
			continue
		checked += 1
		var issuer := int(prop.subject)
		var front := Vector2.DOWN.rotated(float(prop.turns) * PI * 0.5)
		var sideways := front.orthogonal()
		var depth: float = prop.rect.size.y if int(prop.turns) % 2 == 0 else prop.rect.size.x
		var room := str(prop.piece)
		var local: DeckPlan = view.plan.navigation_copy([room])
		var grid := WalkGrid.new(local, 0.1)
		for offset in [-0.9, 0.0, 0.9]:
			var at: Vector2 = prop.rect.get_center() + front * (depth * 0.5 + 0.6) + sideways * offset
			check(grid.is_free(at), "public counter position is walkable")
			view.position_m = at
			view.shown_room = room
			var near: Dictionary = view.interaction_near()
			check(near.get("subject", "") == str(issuer),
				"named faction %d answers at counter offset %.1f" % [issuer, offset])
			var expected := "commercial_terminal" if offset > 0.0 else "delivery_contracts"
			check(near.get("screen", "") == expected,
				"vendor and terminal can each be selected from the aisle")
			events.clear()
			var key := InputEventKey.new()
			key.physical_keycode = KEY_E
			key.pressed = true
			view.handle_game_input(key)
			var release: InputEventKey = key.duplicate()
			release.pressed = false
			view.handle_game_input(release)
			check(events.size() == 1 and events[0].subject == str(issuer),
				"E dispatches the selected faction interaction")
	check(checked == message.trade_counters.size(), "every represented faction is tested")
	var reception := str(view.shown_room)
	view.shown_room = str(message.me.room)
	message.me.room = reception
	message.tick = int(message.get("tick", 1)) + 1
	view.receive(message)
	var shops: Array = view.plan.props.filter(func(prop: Dictionary) -> bool:
		return str(prop.piece) == reception and prop.kind == "shopfront")
	check(not shops.any(func(shop: Dictionary) -> bool: return shop.rect.has_point(view.position_m)),
		"arrival in the hall starts outside the kiosks")
	view.position_m = shops[0].rect.get_center()
	var update: Dictionary = fixture.port.duplicate(true)
	update.layout.style.wear = int(update.layout.style.get("wear", 0)) + 1
	view.take_port_layout(update)
	view.receive(message)
	shops = view.plan.props.filter(func(prop: Dictionary) -> bool:
		return str(prop.piece) == reception and prop.kind == "shopfront")
	check(not shops.any(func(shop: Dictionary) -> bool: return shop.rect.has_point(view.position_m)),
		"restoring a former kiosk position returns the player to public floor")
	var first: Dictionary = message.trade_counters[0]
	first.hp = 0
	first.corpse_visible = false
	message.tick = int(message.get("tick", 1)) + 1
	view.receive(message)
	check(not view.faction_clerk_available(int(first.issuer)), "dead vendor still has no dialogue")
	for prop: Dictionary in view.plan.props:
		if str(prop.get("interaction_id", "")) != "trade_terminal_%d" % int(first.issuer):
			continue
		var front := Vector2.DOWN.rotated(float(prop.turns) * PI * 0.5)
		view.shown_room = str(prop.piece)
		view.position_m = prop.rect.get_center() + front * 0.8
		var near: Dictionary = view.interaction_near()
		check(near.get("interaction_id", "") == prop.interaction_id,
			"terminal remains usable without the vendor")
		view.position_m += front * 2.0
		check(view.interaction_near().get("subject", "") != str(first.issuer),
			"distant desk stays out of reach")
	view.free()
	return true


func verify_fallback(fixture: Dictionary) -> bool:
	var message: Dictionary = fixture.aboard.duplicate(true)
	message.trade_counters = []
	var view := make_view(fixture, message)
	var checked := 0
	for prop: Dictionary in view.plan.props:
		if str(prop.get("interaction_id", "")) not in ["delivery_clerk", "commercial_terminal"]:
			continue
		checked += 1
		var front := Vector2.DOWN.rotated(float(prop.turns) * PI * 0.5)
		var depth: float = prop.rect.size.y if int(prop.turns) % 2 == 0 else prop.rect.size.x
		view.shown_room = str(prop.piece)
		view.position_m = prop.rect.get_center() + front * (depth * 0.5 + 0.5)
		check(view.interaction_near().get("interaction_id", "") == prop.interaction_id,
			"generic clerk and terminal can each be selected from the aisle")
	check(checked == 2 * (fixture.port.layout.hall_places.count("comptoir") + 1),
		"all generic kiosks have a clerk and a terminal")
	view.free()
	return true


func verify_copied_desks(fixture: Dictionary) -> bool:
	var view := make_view(fixture, fixture.aboard.duplicate(true))
	var client := QuietClient.new()
	client.feed = EmptyCounterFeed.new()
	client.aboard = view
	root.add_child(client)
	view.interaction_used.connect(client._use_interaction)
	var checked := 0
	var named := 0
	var reception := "port_%d_room" % int(fixture.port.layout.public_hall)
	for prop: Dictionary in view.plan.props:
		if str(prop.piece) != reception:
			continue
		if str(prop.kind) == "service_counter":
			check(not str(prop.service_label).is_empty(), "every service counter carries its plaque name")
		var copied := str(prop.get("service_id", "")).begins_with("hall_counter_")
		var faction := str(prop.get("interaction_id", "")).begins_with("trade_")
		if not copied and not faction:
			continue
		if copied and str(prop.kind) == "service_counter":
			named += 1
		if str(prop.get("screen", "")) not in ["delivery_contracts", "commercial_terminal"]:
			continue
		checked += 1
		var front := Vector2.DOWN.rotated(float(prop.turns) * PI * 0.5)
		var depth: float = prop.rect.size.y if int(prop.turns) % 2 == 0 else prop.rect.size.x
		view.shown_room = str(prop.piece)
		view.position_m = prop.rect.get_center() + front * (depth * 0.5 + 0.6)
		var near: Dictionary = view.interaction_near()
		check(near.get("screen", "") == prop.screen, "each copied counter and terminal is selectable")
		var key := InputEventKey.new()
		key.physical_keycode = KEY_E
		key.keycode = KEY_E
		key.pressed = true
		Input.parse_input_event(key)
		var release: InputEventKey = key.duplicate()
		release.pressed = false
		Input.parse_input_event(release)
		for input_frame in 5:
			await process_frame
			if client.counter_desk != null:
				break
		check(client.counter_desk != null, "E opens the actual commercial screen for copied counters")
		if client.counter_desk == null:
			continue
		for frame in 100:
			await process_frame
			if client.counter_desk._thread == null:
				break
		check(client.counter_desk._thread == null, "empty counter finishes loading")
		check(client.counter_desk._unit.visible == (str(prop.screen) == "commercial_terminal"),
			"vendor dialogue and terminal open independently with no offers")
		if str(prop.screen) == "delivery_contracts":
			var choices: Array = client.counter_desk._body.get_children().filter(
				func(node: Node) -> bool: return node is Button and not node.is_queued_for_deletion())
			check(choices.size() == 4, "copied vendor presents the four existing dialogue choices")
		client._close_counter()
		client._sync_game_controls()
		await process_frame
	check(named == fixture.port.layout.hall_places.size(), "each copied service has a named counter")
	check(checked == (fixture.port.layout.hall_places.count("comptoir") + fixture.aboard.trade_counters.size()) * 2,
		"all copied and named faction counters retain vendor and terminal interactions")
	client.aboard = null
	client.free()
	view.free()
	return true
