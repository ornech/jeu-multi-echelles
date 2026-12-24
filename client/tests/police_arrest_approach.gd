extends SceneTree
## A nearby wall must not put the arresting officer on the other side of the player.
## Run: godot --headless --path client --script res://tests/police_arrest_approach.gd

const Aboard := preload("res://deck/aboard_view.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const Places := preload("res://deck/places.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Crowd := preload("res://deck/crowd.gd")
const Avatar := preload("res://deck/avatar.gd")

var failures := 0


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _initialize() -> void:
	_test_arrest(false)
	_test_arrest(true)
	print("police arrest approach: %d failures" % failures)
	quit(1 if failures else 0)


func _test_arrest(armed: bool) -> void:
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
	view._police_status = {"addressed_to_me": true, "closed": false, "arrest": true,
		"target_pose": {"armed": armed}}
	view.pistol_drawn = armed
	view._station_npc_handles = {"officer": 1}
	var officer := Avatar.new()
	view.crew_avatars["officer"] = officer
	var contacts: Array[int] = []
	var punches: Array[int] = []
	view.police_contact_reached.connect(func(handle: int) -> void: contacts.append(handle))
	view.contact_requested.connect(func(kind: int, handle: int, _aux: int, _room: String,
			station: bool, shot: bool, counter: bool) -> void:
		if kind == 2 and station and not shot and counter:
			punches.append(handle))
	var goal := view._station_officer_home(view.shown_room, [])
	check(goal.is_finite(), "a free arrest approach exists beside the player")
	check(goal.distance_to(view.position_m) <= view.CONSOLE_REACH,
		"the approach remains within interaction reach")
	check(view._composite_grid.is_clear(view.position_m, goal),
		"the approach has no wall between officer and player")
	view.crowd.send("officer", 1, Vector2(2, 5), goal)
	for step in 400:
		view._contact_tick = step / 20
		view.crowd.advance(0.05, [], view.position_m, true)
		officer.position = view.crowd.walkers.officer.position_m * 96.0
		view._check_police_contact(0.05)
		if punches.size() == 5:
			break
	check(punches.size() == 5, "officer can master the player with melee, armed=%s" % armed)
	check(contacts.is_empty(), "contact alone does not cuff the player")
	view.knocked_out = true # The server confirms that the combat reached the KO threshold.
	officer.knocked_out = true
	view._check_police_contact(1.0)
	check(contacts.is_empty(), "a knocked-out officer cannot cuff anyone")
	officer.knocked_out = false
	view._check_police_contact(1.0)
	view._check_police_contact(1.0)
	check(contacts == [1], "mastered player is cuffed exactly once, armed=%s" % armed)
	officer.free()
	view.free()
