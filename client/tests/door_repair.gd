extends SceneTree
## A shot destroys a control box, the character repairs with E and walks away to cancel.
## Run: godot --headless --path client --script res://tests/door_repair.gd

const AboardView = preload("res://deck/aboard_view.gd")
const Texts = preload("res://scripts/texts.gd")

var failures := 0
var events: Array = []


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var view := AboardView.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.size = Vector2(1200, 800)
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var plan: Dictionary = interior.aboard_plan()
	interior.free()
	view.receive({"type": "aboard", "tick": 1, "state": "aboard",
			"vessel_class": "vessel_class.polo", "plan": plan,
			"me": {"room": "cargo_hold", "items": [{"item": 1, "actions": ["shoot"]}]}, "crew": []})
	view.door_event_requested.connect(func(action: String, station: bool, first: String,
			second: String, side: int, generation: int) -> void:
		events.append([action, station, first, second, side, generation]))
	var door: Node2D = null
	var direction := Vector2.ZERO
	for candidate: Node2D in view.doors:
		var away: Vector2 = Vector2(0, -1).rotated(candidate.rotation)
		var start: Vector2 = candidate.box_centre(0) + away * 1.5
		if view.plan.is_free(start, view._openness()) and view.plan.is_free(
				candidate.box_centre(0) + away * 0.5, view._openness()):
			door = candidate
			direction = away
			break
	check(door != null, "a door with a reachable box")
	if door == null:
		view.free()
		quit(1)
		return
	var box: Vector2 = door.box_centre(0)
	view.position_m = box + direction * 1.5
	view.avatar.position = view.position_m * view.PX
	view._toggle_pistol()
	view._shot_cooldown_left = 0.0
	view._fire_at(box)
	view._advance_shot(1.0)
	check(not events.is_empty() and events[0][0] == "hit" and events[0][4] == 0,
			"a shot at a box reports a hit on its side: %s" % [events])
	check(events[0][5] == door.generation, "the hit carries the door's generation")

	view._door_states[door.key] = {"door": door.key, "broken": 1, "generation": 2,
			"worker_active": true, "repairing": false}
	view._sync_doors()
	check(door.broken == 1 and door.generation == 2, "the server's fault is applied")
	check(view._door_box_at(box).x < 0 or view.doors[view._door_box_at(box).x] != door \
			or view._door_box_at(box).y != 0, "a destroyed box cannot be hit again")

	events.clear()
	view.position_m = box + direction * 3.0
	check(not view._try_repair_door(), "too far to repair")
	view.position_m = box + direction * 0.6
	check(view._try_repair_door(), "close to a destroyed box, E starts the repair")
	check(events.size() == 1 and events[0][0] == "repair" and events[0][5] == 2, "repair is reported")
	check(not view._try_repair_door(), "one repair at a time")
	view.position_m = box + direction * 3.0
	view._follow_repair()
	check(events.size() == 2 and events[1][0] == "cancel", "walking away cancels the repair")
	check(view._repair_door == null, "the repair is over")

	view.position_m = box + direction * 0.6
	view._try_repair_door()
	view.door_result("repair", {"outcome": "refused", "reason": "door.clock_unknown"})
	check(view._repair_door == null, "a refused repair can be tried again")
	view._try_repair_door()
	view._door_states[door.key] = {"door": door.key, "broken": 0, "generation": 3}
	view._sync_doors()
	view._follow_repair()
	check(door.broken == 0 and view._repair_door == null, "a repaired door ends the repair")
	print("door repair: %d failures" % failures)
	view.free()
	quit(1 if failures else 0)
