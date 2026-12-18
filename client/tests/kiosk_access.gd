extends SceneTree
## Service desks close each kiosk entrance; public paths and passer spawns stay outside.

const PortPlan := preload("res://deck/port_plan.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Passers := preload("res://deck/port_passers.gd")

var failures := 0
var checks := 0


func _initialize() -> void:
	create_timer(45.0).timeout.connect(func() -> void:
		printerr("Kiosk verification timed out")
		quit(2))
	call_deferred("_run")


func check(value: bool, label: String) -> void:
	checks += 1
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _run() -> void:
	for profile: String in ["compact", "legacy_factions", "legacy_services"]:
		for turns in 4:
			check(verify_layout(profile, turns), "%s rotation %d completes" % [profile, turns])
	print("Kiosk access: %d checks, %d failures" % [checks, failures])
	quit(1 if failures else 0)


func verify_layout(profile: String, turns: int) -> bool:
	var compact := profile == "compact"
	var scene_name := "hall_public_grand" if compact else "hall"
	var original := Vector2(16, 16) if compact else Vector2(32, 28)
	var span := Vector2(original.y, original.x) if turns % 2 else original
	var layout := {"on_ground": true, "hall_services": [], "information_terminals": [0],
		"trade_counters": [], "modules": [{"id": 0, "module": scene_name,
			"function": "hall public" if compact else "hall", "role": "circulation",
			"turns": turns, "rect": [0, 0, int(span.x * 1000), int(span.y * 1000)], "joints": []}]}
	if compact:
		layout.public_hall = 0
		layout.hall_places = ["comptoir", "comptoir", "comptoir", "comptoir"]
		layout.hall_services = ["capitainerie", "guichet", "police"]
	if profile == "legacy_services":
		layout.hall_services = ["capitainerie", "guichet", "police"]
	else:
		if not compact:
			layout.hall_services = ["capitainerie", "police"]
		for index in 8:
			layout.trade_counters.append({"issuer": index + 1, "faction": "Test %d" % index})
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var deck := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
	check(deck.reports.is_empty(), "%s furniture leaves doors clear: %s" % [profile, deck.reports])
	var grid := WalkGrid.new(deck, 0.1)
	var shops: Array = deck.props.filter(func(prop: Dictionary) -> bool: return prop.kind == "shopfront")
	check(not shops.is_empty(), "kiosks exist")
	var gated: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/port_commerce.json")).kiosk
	var start := Vector2(0.8, 0.8)
	var staff := Vector2.INF
	var occupied: Array[Rect2] = []
	for shop: Dictionary in shops:
		check(not occupied.any(func(rect: Rect2) -> bool: return rect.grow(-0.001).intersects(shop.rect)),
			"service and faction kiosks do not overlap")
		occupied.append(shop.rect)
		var front := Vector2.DOWN.rotated(float(shop.turns) * PI * 0.5)
		var sideways := front.orthogonal()
		var width: float = shop.rect.size.x if int(shop.turns) % 2 == 0 else shop.rect.size.y
		var height: float = shop.rect.size.y if int(shop.turns) % 2 == 0 else shop.rect.size.x
		var counters: Array = deck.props.filter(func(prop: Dictionary) -> bool:
			return prop.kind == "service_counter" and prop.service_id == shop.service_id and prop.subject == shop.subject)
		check(counters.size() == 1, "one full counter per kiosk")
		if counters.size() != 1:
			continue
		var counter: Dictionary = counters[0]
		var counter_width: float = counter.rect.size.x if int(counter.turns) % 2 == 0 else counter.rect.size.y
		var counter_depth: float = counter.rect.size.y if int(counter.turns) % 2 == 0 else counter.rect.size.x
		var gate: float = float(gated.staff_gate_width) if str(shop.service_id) in gated.staff_gate_services else 0.0
		if gate > 0.0:
			check(counter_width <= width - 0.23 - gate + 0.001, "police counter leaves the staff gate open")
		else:
			check(counter_width >= width - 0.23, "counter spans between the kiosk walls")
		var face: float = (counter.rect.get_center() - shop.rect.get_center()).dot(front) + counter_depth * 0.5
		check(absf(face - (height * 0.5 - 0.11)) < 0.01, "counter sits immediately inside the front wall")
		var approach: Vector2 = shop.rect.get_center() + front * (height * 0.5 + 0.5)
		staff = shop.rect.get_center() - front * 0.4
		check(grid.is_free(staff), "staff has usable floor behind the desk")
		check(not grid.path(start, approach).is_empty(), "aisle reaches the public side of the kiosk")
		if gate > 0.0:
			check(not grid.path(approach, staff).is_empty(), "police staff can leave the kiosk by the gate")
		else:
			check(grid.path(approach, staff).is_empty(), "player and passers cannot walk behind the counter")
		for offset in [-0.9, 0.0, 0.9]:
			check(grid.is_free(approach + sideways * offset), "full public counter frontage stays walkable")
		for terminal: Dictionary in deck.props:
			if terminal.kind != "console" or terminal.service_id != shop.service_id or terminal.subject != shop.subject:
				continue
			var terminal_depth: float = terminal.rect.size.y if int(terminal.turns) % 2 == 0 else terminal.rect.size.x
			var point: Vector2 = terminal.rect.get_center() + front * (terminal_depth * 0.5 + 0.5)
			check(not grid.path(start, point).is_empty(), "terminal is reachable from the aisle")
	var passers := Passers.new()
	root.add_child(passers)
	passers.configure(deck, grid, layout)
	var entries: Array = []
	for slot in 18:
		entries.append({"slot": slot, "room": "port_0_room", "alive": true})
	passers.sync(entries, {})
	for slot in 18:
		var actor = passers.avatar_of(slot)
		check(actor != null, "every passer can spawn on public floor")
		if actor == null:
			continue
		var point: Vector2 = actor.position / 96.0
		check(not shops.any(func(shop: Dictionary) -> bool: return shop.rect.has_point(point)),
			"passers never spawn in staff space")
	var actor = passers.avatar_of(0)
	if actor != null and staff.is_finite():
		actor.position = staff * 96.0
		passers.refresh_navigation()
		var point: Vector2 = actor.position / 96.0
		check(not shops.any(func(shop: Dictionary) -> bool: return shop.rect.has_point(point)),
			"furniture refresh moves a passer out of staff space")
	passers.free()
	return true
