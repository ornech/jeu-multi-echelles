extends SceneTree
## Verify the recorded compact hall, its service islands and every public entrance.

const PortPlan := preload("res://deck/port_plan.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Aboard := preload("res://deck/aboard_view.gd")
const Texts := preload("res://scripts/texts.gd")

var failures := 0


func _initialize() -> void:
	create_timer(45.0).timeout.connect(func() -> void:
		printerr("Compact port verification timed out")
		quit(2))
	call_deferred("_run")


func check(value: bool, label: String) -> void:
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
	var layout: Dictionary = fixture.port.layout.duplicate(true)
	layout["trade_counters"] = fixture.aboard.get("trade_counters", [])
	if not layout.has("hall_places"):
		printerr("Expected a freshly generated compact layout")
		quit(2)
		return
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	check(verify_hall(layout, settings), "recorded hall verification completes")
	var busy: Dictionary = layout.duplicate(true)
	busy.trade_counters = []
	for index in 8:
		busy.trade_counters.append({"issuer": index + 1, "faction": "Test %d" % index})
	check(verify_hall(busy, settings), "full hall verification completes")
	check(verify_shops(layout, settings), "commercial court verification completes")
	var reception := "port_%d_room" % PortPlan.public_hall(layout)
	var people := 0
	for passer: Dictionary in fixture.aboard.passers:
		if passer.room == reception:
			people += 1
	check(people == int(layout.hall_passers), "recorded pedestrians are in the service hall")
	check(fixture.aboard.station_npcs[0].room == reception, "public officer is in the service hall")
	check(fixture.aboard.station_npcs[1].room != reception, "reserve officer retains the police post")
	if args.size() > 1 and DisplayServer.get_name() != "headless":
		root.size = Vector2i(1280, 1000)
		var view := Aboard.new()
		view.texts = Texts.new()
		root.add_child(view)
		view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		view.take_port_layout(fixture.port)
		view.receive(fixture.aboard)
		view.take_systems({"state": "on", "tick": 1,
			"vessel": {"berth": str(layout.name)}})
		var arrived: Dictionary = fixture.aboard.duplicate(true)
		arrived.me.room = reception
		arrived.tick = int(arrived.get("tick", 1)) + 1
		view.receive(arrived)
		view.frozen = true
		var hall: Dictionary = view.plan.piece_named(reception)
		if hall.is_empty():
			view.free()
			printerr("Compact hall was not attached to the arrival scene")
			quit(1)
			return
		view.camera.position = hall.rect.get_center() * 96
		view.camera.zoom = Vector2.ONE * (float(args[2]) if args.size() > 2 else 0.42)
		for frame in 4:
			await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(args[1])
		view.free()
	print("Compact port: %d failures" % failures)
	quit(1 if failures else 0)


func verify_hall(layout: Dictionary, settings: Dictionary) -> bool:
	var raw: Dictionary = PortPlan.build(layout, 0, {})
	var deck := DeckPlan.new(raw, settings)
	check(deck.reports.is_empty(), "compact furniture fits and leaves doors free: %s" % [deck.reports])
	var reception := "port_%d_room" % PortPlan.public_hall(layout)
	var hall: Dictionary = deck.piece_named(reception)
	check(not hall.is_empty(), "public hall exists")
	if hall.is_empty():
		return false
	var own: DeckPlan = deck.navigation_copy([reception])
	var grid := WalkGrid.new(own, 0.1)
	var shops: Array = deck.props.filter(func(prop: Dictionary) -> bool:
		return prop.piece == reception and prop.kind == "shopfront")
	var info: Array = deck.props.filter(func(prop: Dictionary) -> bool:
		return prop.piece == reception and str(prop.get("interaction_id", "")) == "port_information")
	check(not info.is_empty(), "information terminal remains in the hall")
	var start: Vector2 = info[0].rect.get_center() if not info.is_empty() else hall.rect.position + Vector2.ONE
	var internal := 0
	var footprint := 0.0
	for index in shops.size():
		var shop: Dictionary = shops[index]
		var rect: Rect2 = shop.rect
		check(hall.rect.encloses(rect), "service island stays within the hall")
		footprint += rect.get_area()
		if str(shop.service_id).begins_with("hall_counter_"):
			internal += 1
		if str(shop.service_id) == "trade":
			var subject := str(shop.subject)
			check(deck.props.any(func(prop: Dictionary) -> bool:
				return prop.kind == "shop_wall" and str(prop.subject) == subject),
				"faction counter keeps its physical partitions")
		for other in range(index):
			check(not rect.intersects(shops[other].rect), "service islands do not overlap")
		var front := Vector2.DOWN.rotated(float(shop.turns) * PI * 0.5)
		var height := rect.size.y if int(shop.turns) % 2 == 0 else rect.size.x
		var approach := rect.get_center() + front * (height * 0.5 + 0.5)
		var behind := rect.get_center() - front * 0.4
		check(not grid.path(start, approach).is_empty(), "public approach reaches %s" % shop.service_id)
		# The police booth is open at the front: its officers walk out of it.
		if str(shop.service_id) != "police":
			check(grid.path(approach, behind).is_empty(), "counter protects the staff area %s" % shop.service_id)
	check(internal == layout.hall_places.size(), "all central services occupy real booths")
	print("hall services: ", shops.size(), ", footprint ", footprint, ", hall area ", hall.rect.get_area())
	check(footprint / hall.rect.get_area() >= 0.24, "service islands occupy the hall interior")
	return true


func verify_shops(layout: Dictionary, settings: Dictionary) -> bool:
	var deck := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
	for module: Dictionary in layout.modules:
		var services: Array = module.get("places", [])
		if services.is_empty():
			continue
		var room := "port_%d_room" % int(module.id)
		var piece: Dictionary = deck.piece_named(room)
		var own: DeckPlan = deck.navigation_copy([room])
		var grid := WalkGrid.new(own, 0.1)
		var shops: Array = deck.props.filter(func(prop: Dictionary) -> bool:
			return prop.piece == room and prop.kind == "shopfront")
		check(shops.size() == services.size(), "all commercial services occupy interior booths")
		for shop: Dictionary in shops:
			check(piece.rect.encloses(shop.rect), "commercial booths remain inside their court")
			var front := Vector2.DOWN.rotated(float(shop.turns) * PI * 0.5)
			var approach: Vector2 = shop.rect.get_center() + front * 2.0
			var behind: Vector2 = shop.rect.get_center() - front * 0.4
			check(grid.is_free(approach), "commercial counter is accessible from the aisle")
			check(grid.path(approach, behind).is_empty(), "commercial counter protects the staff area")
	return true
