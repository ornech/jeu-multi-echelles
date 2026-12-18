extends SceneTree
## A nearby wall must not put the arresting officer on the other side of the player.
## Run: godot --headless --path client --script res://tests/police_arrest_approach.gd

const Aboard := preload("res://deck/aboard_view.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const Places := preload("res://deck/places.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Crowd := preload("res://deck/crowd.gd")

var failures := 0


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _initialize() -> void:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var plan := DeckPlan.new({"pieces": [{"piece": "port_0_room", "kind": "airlock",
		"rect": [0, 0, 16, 10], "furnished": true}]}, settings)
	plan.props.append({"piece": "port_0_room", "kind": "partition", "solid": true,
		"rect": Rect2(5.4, 4, 0.2, 2)})
	var view := Aboard.new()
	view.plan = plan
	view._station_plan = plan
	view._settings = settings
	view._places = Places.new(plan, settings.places)
	view._composite_grid = WalkGrid.new(plan, float(settings.walk.cell))
	view.crowd = Crowd.new(view._composite_grid, settings.walk, [])
	view.position_m = Vector2(5, 5)
	view.shown_room = "port_0_room"
	view._police_status = {"addressed_to_me": true, "closed": false,
		"target_pose": {"armed": false}}
	view._station_npc_handles = {"officer": 1}
	var officer := Node2D.new()
	view.crew_avatars["officer"] = officer
	var contacts: Array[int] = []
	view.police_contact_reached.connect(func(handle: int) -> void: contacts.append(handle))
	var goal := view._station_officer_home(view.shown_room, [])
	check(goal.is_finite(), "a free arrest approach exists beside the player")
	check(goal.distance_to(view.position_m) <= view.CONSOLE_REACH,
		"the approach remains within interaction reach")
	check(view._composite_grid.is_clear(view.position_m, goal),
		"the approach has no wall between officer and player")
	view.crowd.send("officer", 1, Vector2(2, 5), goal)
	for step in 400:
		view.crowd.advance(0.05, [], view.position_m, true)
		view._check_police_contact(0.05)
	check(contacts == [1], "walking up to the unarmed player reports exactly one arrest contact")
	var before := contacts.size()
	view._police_status.target_pose.armed = true
	view._cuff_pending = false
	view._check_police_contact(1.0)
	check(contacts.size() == before, "an armed player cannot be cuffed")
	officer.free()
	view.free()
	print("police arrest approach: %d failures" % failures)
	quit(1 if failures else 0)
