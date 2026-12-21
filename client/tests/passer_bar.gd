extends SceneTree

const PortPlan = preload("res://deck/port_plan.gd")
const DeckPlan = preload("res://deck/deck_plan.gd")
const WalkGrid = preload("res://deck/walk_grid.gd")
const Passers = preload("res://deck/port_passers.gd")
var failures := 0

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr(label)

func _initialize() -> void:
	call_deferred("run")

func run() -> void:
	# The old coffee drawing also matched the drinking pose, rendering a second cup.
	var avatar_source := FileAccess.get_file_as_string("res://deck/avatar.gd")
	check(avatar_source.contains('if not fallen and not moving and pose == "coffee":'),
		"coffee cup rendering is restricted to the coffee pose")
	check(not avatar_source.contains('pose in ["coffee", "drink"]'),
		"bar drinking never also renders the coffee cup")
	for module_name: String in ["compact_bar", "bar"]:
		var layout := {"public_hall": 0, "modules": [{"id": 0, "module": module_name, "function": "bar", "role": "service", "rect": [0, 0, 10000, 8000], "joints": []}]}
		var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
		var plan := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
		var tables := 0
		var stools := 0
		for prop: Dictionary in plan.props:
			if prop.kind == "bar_table":
				tables += 1
				check((prop.rect as Rect2).size.x <= 0.6 + 0.001, "small bar tables")
			elif prop.kind == "bar_stool":
				stools += 1
				check((prop.rect as Rect2).size.x <= 0.28 + 0.001, "small stools")
			check(prop.kind != "seat", "no armchairs in the bar")
		check(tables == (3 if module_name == "compact_bar" else 4), "three or four tables")
		check(stools == tables * (3 if module_name == "compact_bar" else 4), "three or four stools around each table")
		var grid := WalkGrid.new(plan, 0.1)
		var passers := Passers.new()
		passers.configure(plan, grid, layout)
		root.add_child(passers)
		check(passers._bar.supports("port_0_room"), module_name + " provides usable seats")
		var bartender = passers.bartender_of("port_0_room")
		check(bartender != null and bartender.visible, module_name + " has a visible bartender")
		passers.sync([{"slot": 0, "room": "port_0_room", "alive": true}], {})
		var saw_drink := false
		var saw_carried := false
		var saw_walking_glass := false
		var moving_hand := false
		var last_hand := Vector2.INF
		for frame in 1500:
			passers.advance(1.0 / 30.0)
			while passers.paths_pending():
				await process_frame
			var actor = passers.avatar_of(0)
			saw_carried = saw_carried or actor.holding_glass
			if actor.holding_glass and actor.moving:
				saw_walking_glass = true
				check(actor._glass_hand().distance_to(Vector2(22, -9)) < 0.01, "walking glass stays beside the body")
			if actor.pose == "drink":
				check(actor.seated and actor.holding_glass, "a drinking passer sits with a visible glass")
				saw_drink = true
				var hand: Vector2 = actor._glass_hand()
				moving_hand = moving_hand or (last_hand.is_finite() and hand.distance_to(last_hand) > 0.1)
				last_hand = hand
		check(saw_carried and saw_drink and moving_hand and saw_walking_glass, module_name + " drinking cycle and sip animation remain visible")
		while passers.paths_pending():
			await process_frame
		passers.free()
		await process_frame
	print("bar regression failures: ", failures)
	quit(1 if failures else 0)
