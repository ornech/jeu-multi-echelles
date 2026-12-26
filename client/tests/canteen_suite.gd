extends RefCounted

const PortPlan := preload("res://deck/port_plan.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Passers := preload("res://deck/port_passers.gd")
const Avatar := preload("res://deck/avatar.gd")
const Activity := preload("res://deck/canteen_activity.gd")
var failures := 0


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


var _tree: SceneTree


func run(tree: SceneTree) -> int:
	_tree = tree
	for module_name: String in ["cantine", "compact_cantine"]:
		for variant in 3:
			for turns in 4:
				_check_geometry(module_name, turns, variant)
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	for variant in 3:
		_check_door_clearance("cantine", Vector2(9, 8), variant, settings)
		_check_door_clearance("compact_cantine", Vector2(6, 6), variant, settings)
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
	_tree.root.add_child(passers)
	check(passers._canteen.supports("port_1_room"), "real compact canteen provides usable dining places")
	print("canteen geometry: ", passers._canteen._rooms)
	passers.sync([{"slot": 0, "room": "port_1_room", "alive": true}, {"slot": 1, "room": "port_1_room", "alive": true}], {})
	var saw_tray := false
	var saw_meal := false
	var saw_food_decrease := false
	var saw_empty_return := false
	var saw_eating_motion := false
	var previous_hand := {}
	var completed := false
	var phases := {}
	for frame in 2400:
		passers.advance(1.0 / 30.0)
		var deadline := Time.get_ticks_msec() + 3000
		while passers.paths_pending() and Time.get_ticks_msec() < deadline:
			await _tree.process_frame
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
			if actor.seated:
				var anchor: Vector2 = actor.to_global(actor.meal_tray_rect().get_center()) / 96.0
				check(anchor.distance_to(state.seat.tray) < 0.001, "the rendered tray stays on its table anchor")
				check(actor.facing == state.seat.facing, "the diner faces straight across the table")
				saw_food_decrease = saw_food_decrease or (actor.tray_food > 0.0 and actor.tray_food < 1.0)
				var hand: Vector2 = actor._seated_hand(1.0)
				if previous_hand.has(slot):
					saw_eating_motion = saw_eating_motion or hand.distance_to(previous_hand[slot]) > 1.0
				previous_hand[slot] = hand
			elif not state.is_empty() and str(state.phase) in ["to_return", "clear"]:
				check(actor.carrying and actor.tray_food == 0.0, "returning diners carry empty dishes")
				saw_empty_return = true
			if not actor.seated:
				check(grid.is_free(actor.position / 96.0), "standing diners remain on walkable floor")
		completed = completed or (phases.has("to_return") and not passers._canteen.has_visit(0) and not passers._canteen.has_visit(1))
	check(saw_tray, "a passer collects and visibly carries a tray")
	check(saw_meal, "a passer sits and eats")
	check(saw_food_decrease, "food visibly decreases during the meal")
	check(saw_eating_motion, "the eating hand moves between dish and mouth")
	check(saw_empty_return, "the empty return phase was exercised")
	check(phases.has("to_return") and completed, "a passer returns the tray and resumes circulation")
	# Interrupt an actual seated visit and check its resources and pose are released.
	var interrupted := false
	for frame in 2400:
		passers.advance(1.0 / 30.0)
		while passers.paths_pending():
			await _tree.process_frame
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
	while passers.paths_pending():
		await _tree.process_frame
	await _tree.process_frame
	passers.free()
	await _check_preview()
	_check_player_meal()
	_check_shop_menu()
	return 1 if failures else 0


## A table too close to the entrance would be dropped, leaving its benches alone.
func _check_door_clearance(module_name: String, span: Vector2, variant: int, settings: Dictionary) -> void:
	var middle := span.y * 500
	var plan := DeckPlan.new(PortPlan.build({"public_hall": 0, "information_terminals": [], "modules": [
		{"id": 0, "module": "galerie", "function": "galerie", "rect": [0, middle - 2000, 12000, 4000],
			"joints": [{"peer": 1, "at": [12000, middle]}]},
		{"id": 1, "module": module_name, "function": "cantine", "role": "service", "furniture_variant": variant,
			"rect": [12000, 0, span.x * 1000, span.y * 1000], "joints": [{"peer": 0, "at": [12000, middle]}]}]},
		0, {}), settings)
	check(plan.reports.is_empty(), "%s layout %d leaves its door free: %s" % [module_name, variant, plan.reports])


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
			check((seat.sitting as Vector2).distance_to(seat.tray) <= float(settings.tray_reach_m),
					"a diner sits within reach of its tray (%.2f m)" % (seat.sitting as Vector2).distance_to(seat.tray))
			check(absf(seat.facing.x) + absf(seat.facing.y) == 1.0, "seated diners face a table edge without a diagonal")
			var avatar := Avatar.new()
			avatar.seated = true
			avatar.pose = "meal"
			avatar.position = seat.sitting * 96.0
			avatar.rotation = seat.facing.angle() + PI * 0.5
			avatar.meal_tray_offset = (seat.tray * 96.0 - avatar.position).rotated(-avatar.rotation)
			var tray := avatar.meal_tray_rect()
			for corner: Vector2 in [tray.position, tray.end, Vector2(tray.position.x, tray.end.y), Vector2(tray.end.x, tray.position.y)]:
				check((seat.table as Rect2).has_point(avatar.to_global(corner) / 96.0), "the entire rendered tray fits on the table in every rotation")
			avatar._time = 0.0
			var at_dish := avatar._seated_hand(1.0)
			avatar._time = 1.2
			check(at_dish.distance_to(avatar._seated_hand(1.0)) > 20.0, "the eating gesture reaches from plate to mouth")
			avatar.free()


func _check_preview() -> void:
	var scene: PackedScene = load("res://canteen_preview.tscn")
	var preview := scene.instantiate()
	_tree.root.add_child(preview)
	for standard: bool in [false, true]:
		for variant in 3:
			preview._variant = variant
			preview._standard = standard
			await preview._restart()
			check(preview._texts.missing.is_empty(), "preview controls and layouts are translated")
			var room: Dictionary = preview._plan.piece_named("port_1_room")
			check((room.rect as Rect2).size == (Vector2(9, 8) if standard else Vector2(6, 6)), "preview switches between both canteen sizes")
	preview._paused = true
	while preview._passers.paths_pending():
		await _tree.process_frame
	await _tree.process_frame
	preview.free()


func _check_player_meal() -> void:
	var view_script := load("res://deck/aboard_view.gd")
	var texts_script := load("res://scripts/texts.gd")
	var view = view_script.new()
	view.texts = texts_script.new()
	_tree.root.add_child(view)
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var layout: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/canteen_preview.json"))
	layout["canteen_price_credits"] = 1
	var plan := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
	var grid := WalkGrid.new(plan, 0.1)
	var passers := Passers.new()
	passers.configure(plan, grid, layout)
	view.add_child(passers)
	view._port_passers = passers
	view._port_layout = layout
	view._settings = settings
	view.plan = plan
	view.shown_room = "port_1_room"
	view.avatar = Avatar.new()
	view.add_child(view.avatar)
	var requests: Array[int] = []
	view.canteen_meal_requested.connect(func(module: int) -> void: requests.append(module))
	view.order_menu = "canteen"
	check(view._order_lines()[1].contains("1"), "the price is shown before paying")
	view._choose(1)
	check(requests == [1] and view.holding.is_empty(), "ordering asks the server without granting a free tray")
	view.order_menu = "canteen"
	view._choose(1)
	check(requests.size() == 1, "a pending order cannot be sent twice")
	view.canteen_meal_result({"type": "intent.result", "outcome": "refused", "reason": "canteen.insufficient_funds"})
	check(view.holding.is_empty() and not view.avatar.carrying, "a refused payment serves no meal")
	view.order_menu = "canteen"
	view._choose(1)
	view.canteen_meal_result({"type": "intent.result", "outcome": "accepted"})
	check(view.holding == "meal" and view.avatar.carrying, "an accepted payment hands over a full tray")
	var seconds: float = view._holding_left
	view._tick_holding(1.0)
	check(view._holding_left == seconds, "the player does not eat while walking with the tray")
	var available: Array = passers.available_dining_seats("port_1_room")
	var seat: Dictionary = available[0]
	view.position_m = seat.approach
	view._sit_canteen(str(seat.key))
	check(view.sitting and view.avatar.seated, "the player sits on a canteen banquette with the tray")
	check(passers.available_dining_seats("port_1_room").size() == available.size() - 1, "a player seat is unavailable to NPCs")
	var tray: Vector2 = view.avatar.to_global(view.avatar.meal_tray_rect().get_center()) / 96.0
	# The seated tray uses the meal pose after the first presentation update.
	view._tick_holding(0.1)
	tray = view.avatar.to_global(view.avatar.meal_tray_rect().get_center()) / 96.0
	check(tray.distance_to(seat.tray) < 0.001, "the player's tray sits on the same table surface as NPC trays")
	view._tick_holding(seconds)
	check(view.holding == "meal" and view.avatar.tray_food == 0.0, "finishing the player's meal leaves empty dishes")
	view._stand()
	view._tick_holding(0.0)
	check(not view.sitting and view.avatar.carrying and view.avatar.tray_food == 0.0, "the player stands carrying an empty tray")
	check(grid.is_free(view.position_m), "standing returns the player to a walkable approach")
	check(passers.available_dining_seats("port_1_room").size() == available.size(), "standing releases the player's banquette")
	view._drop_holding()
	check(view.holding.is_empty() and not view.avatar.carrying, "returning the empty tray frees the player's hands")
	view.free()


## The counter of a shop lists what the server says it sells, and one order leaves at a time.
func _check_shop_menu() -> void:
	var view = load("res://deck/aboard_view.gd").new()
	view.texts = load("res://scripts/texts.gd").new()
	_tree.root.add_child(view)
	view._status = Label.new()
	view._place = Label.new()
	view._prompt = load("res://deck/action_prompt.gd").new()
	view._band = load("res://deck/player_band.gd").new()
	for label: Control in [view._status, view._place, view._prompt, view._band]:
		view.add_child(label)
	view._port_layout = {"modules": [
		{"id": 1, "function": "shop"},
		{"id": 2, "function": "market", "places": ["empty", "stall"]},
	]}
	view._port_offers = [
		{"shop": "shop", "offer": 11, "designation": "first", "price_credits": 7},
		{"shop": "stall", "offer": 12, "designation": "second", "price_credits": 5},
		{"shop": "shop", "offer": 13, "designation": "third", "price_credits": 9},
	]
	check(view._shop_of({"kind": "counter", "piece": "port_1_room"}) == "shop", "a shop counter sells its shop's offers")
	check(view._shop_of({"kind": "chair", "piece": "port_1_room"}).is_empty(), "only a counter sells")
	check(view._shop_of({"kind": "counter", "piece": "port_2_room", "service_id": "hall_counter_1"}) == "stall", "a hall counter belongs to the shop of its rank")
	check(view._shop_of({"kind": "counter", "piece": "port_2_room", "service_id": "hall_counter_0"}).is_empty(), "a shop without offer has no menu")
	view.shown_room = "port_1_room"
	view._shop_shown = "shop"
	view.order_menu = "shop"
	var lines: PackedStringArray = view._order_lines()
	check(lines.size() == 4 and lines[1].contains("7") and lines[2].contains("9"), "each offer shows its price before paying")
	var requests: Array = []
	view.shop_item_requested.connect(func(module: int, offer: int) -> void: requests.append([module, offer]))
	view._choose(2)
	check(requests == [[1, 13]], "choosing a line asks the server for that offer")
	view.order_menu = "shop"
	view._choose(1)
	check(requests.size() == 1, "a pending purchase cannot be sent twice")
	view.shop_item_result({"type": "intent.result", "outcome": "refused", "reason": "shop.insufficient_funds"})
	view.order_menu = "shop"
	view._choose(1)
	check(requests.size() == 2, "a refused purchase can be tried again")
	view.shop_item_result({"type": "intent.result", "outcome": "accepted"})
	check(view.notice == view.texts.text("client.shop.bought"), "an accepted purchase is announced")
	_check_shipyard(view)
	view.free()


func _check_shipyard(view: Node) -> void:
	view._port_layout = {"modules": [{"id": 4, "function": "yard"}]}
	view._port_offers = []
	check(view._shop_of({"kind": "counter", "piece": "port_4_room"}).is_empty(), "a yard that sells nothing has no menu")
	view._vessel_offers = [
		{"offer": 21, "shop": "yard", "vessel_class": "small", "length_m": 8, "price_credits": 101},
		{"offer": 22, "shop": "yard", "vessel_class": "large", "length_m": 20, "price_credits": 900},
	]
	view._owned_vessels = [
		{"vessel": 5, "name": "Mine", "vessel_class": "small", "dock": 1, "commanded": true},
		{"vessel": 6, "name": "Kept", "vessel_class": "large", "dock": 2, "commanded": false},
	]
	check(view._shop_of({"kind": "counter", "piece": "port_4_room"}) == "yard", "the yard's counter sells its vessels")
	view.shown_room = "port_4_room"
	view._shop_shown = "yard"
	view.order_menu = "shipyard"
	var listed: PackedStringArray = view._order_lines()
	check(listed.size() == 5 and listed[1].contains("101") and listed[3].contains("Kept"), "the vessels for sale come first, then those left at the docks")
	var orders: Array = []
	var commands: Array = []
	view.vessel_order_requested.connect(func(module: int, offer: int, trade_in: bool) -> void: orders.append([module, offer, trade_in]))
	view.vessel_command_requested.connect(func(module: int, vessel: int) -> void: commands.append([module, vessel]))
	view._choose(1)
	check(orders.is_empty() and view.order_menu == "shipyard_deal", "a vessel is not bought before its price is settled")
	var deal: PackedStringArray = view._order_lines()
	check(deal[1].contains("101") and deal[2].contains("51") and deal[2].contains("Mine"), "the trade-in pays half of what a vessel of its class sells for, rounded down")
	view._vessel_offer = view._vessel_offers[1]
	check(view._order_lines()[2].contains("850"), "whatever the price of the new vessel")
	view._owned_vessels[0].vessel_class = "large"
	view._vessel_offer = view._vessel_offers[0]
	check(view._order_lines().size() == 3, "a vessel worth more than the new one is not traded in")
	view._owned_vessels[0].vessel_class = "small"
	view._choose(2)
	check(orders == [[4, 21, true]], "the second line hands the present vessel over")
	view.vessel_shop_result({"type": "intent.result", "outcome": "refused", "reason": "shipyard.no_free_dock"}, true)
	view._owned_vessels[0].commanded = false
	view.order_menu = "shipyard_deal"
	check(view._order_lines().size() == 3, "without a vessel in command there is nothing to trade in")
	view._choose(2)
	check(orders.size() == 1, "and the missing line orders nothing")
	view.order_menu = "shipyard"
	view._choose(4)
	check(commands == [[4, 6]], "an owned vessel at the docks can be commanded again")
	view.vessel_shop_result({"type": "intent.result", "outcome": "accepted"}, false)
	check(view.notice == view.texts.text("client.shipyard.commanded"), "the change of command is announced")
	_check_parts(view)
	var behind: Vector2 = view._behind_counter(Rect2(6, 4, 0.8, 2.6), Vector2(4, 4))
	check(behind.x > 6.8, "the seller stands behind its counter, away from the customers")


func _check_parts(view: Node) -> void:
	view._owned_vessels[0].commanded = true
	view._equipment_offers = [
		{"offer": 31, "shop": "yard", "designation": "part", "parts": 2, "price_credits": 640,
			"fitting_ms": 7200000, "changes": [
				{"designation": "property.armor", "unit": "unit.percent", "before": 0, "after": 20}]},
		{"offer": 32, "shop": "elsewhere", "designation": "part", "parts": 1, "price_credits": 9,
			"fitting_ms": 60000, "changes": []},
	]
	var orders: Array = []
	view.equipment_order_requested.connect(func(module: int, offer: int) -> void: orders.append([module, offer]))
	view.order_menu = "shipyard"
	check(view._order_lines()[4].contains("Mine"), "the vessel in command can be improved")
	view._choose(4)
	var parts: PackedStringArray = view._order_lines()
	check(view.order_menu == "shipyard_parts" and parts.size() == 3, "only the parts of this yard are offered")
	check(parts[1].contains("640") and parts[1].contains("0 → 20 %") and parts[1].contains("2 h 00"), "a part tells its price, its effect and the length of the work")
	view._equipment_offers[0].changes[0].designation = "property.cannon_rate"
	check(view._order_lines()[1].contains("Accrochage"), "a cannon tells how well it locks")
	view._choose(1)
	check(orders == [[4, 31]], "a part is ordered at the counter")
	view._shop_pending = false
	var offered: Array = view._equipment_offers.duplicate()
	for offer in range(41, 52):
		offered.append(offered[0].merged({"offer": offer}, true))
	var few: Array = view._equipment_offers
	view._equipment_offers = offered
	view.order_menu = "shipyard"
	view._choose(4)
	check(view._order_lines().size() == 12, "a long list shows nine parts and how to see the rest")
	view._choose(0)
	check(view._order_lines().size() == 6, "the next page shows the parts left")
	view._choose(3)
	check(orders.back() == [4, 51], "a part of the next page is ordered with its digit")
	orders.pop_back()
	view._equipment_offers = few
	view.equipment_shop_result({"type": "intent.result", "outcome": "accepted"})
	check(view.notice == view.texts.text("client.shipyard.fitting_started"), "the beginning of the work is announced")
	view._fitting_left_ms = 5400000.0
	view.order_menu = "shipyard"
	check(view._order_lines()[4].contains("1 h 30"), "the time left is told instead of the parts")
	view._choose(4)
	check(view.order_menu.is_empty() and orders.size() == 1, "nothing more is ordered during the work")
	view._fitting_left_ms = 0.0
