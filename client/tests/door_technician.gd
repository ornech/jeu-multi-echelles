extends SceneTree
## The maintenance technician of a broken door: he walks to it, announces his arrival until the
## server accepts it, flees from a shot, comes back after the calm period and leaves once repaired.

const Door := preload("res://deck/door.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Crowd := preload("res://deck/crowd.gd")
const DoorMaintenance := preload("res://deck/door_maintenance.gd")
const SETTINGS := "res://data/bord.json"

var failures := 0
var events: Array = []


class Dummy:
	extends Node2D
	func advance(_delta: float, _heading: Vector2) -> void:
		pass


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _count(action: String) -> int:
	var found := 0
	for event: Array in events:
		if event[0] == action:
			found += 1
	return found


func _run(maintenance: DoorMaintenance, door: Node2D, seconds: float, openness: Array) -> void:
	var elapsed := 0.0
	while elapsed < seconds:
		maintenance.advance(0.1, [door], openness, Vector2(2, 3))
		elapsed += 0.1


func _initialize() -> void:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	var plan := DeckPlan.new({"hull": [40, 20], "pieces": [
		{"piece": "alpha", "kind": "airlock", "rect": [0, 0, 8, 6], "furnished": true},
		{"piece": "beta", "kind": "airlock", "rect": [8, 0, 8, 6], "furnished": true}],
		"doors": [{"between": ["alpha", "beta"], "rect": [7.5, 2, 1, 2]}]}, settings)
	var door := Door.new()
	root.add_child(door)
	door.setup(plan.doors[0])
	door.set_meta("between_first", "alpha")
	door.set_meta("between_second", "beta")
	var crowd := Crowd.new(WalkGrid.new(plan, float(settings.walk.cell)), settings.walk, [door.centre])
	var maintenance := DoorMaintenance.new()
	maintenance.configure(plan, crowd, func() -> Node2D: return Dummy.new())
	maintenance.event_requested.connect(func(action: String, _d: Node2D, side: int) -> void:
		events.append([action, side]))
	var openness := [0.0]

	door.set_fault(1, 5)
	door.server = {"worker_active": true, "repairing": false}
	_run(maintenance, door, 15.2, openness)
	check(maintenance.avatars().size() == 1, "a technician appears for a broken door")
	var avatar: Node2D = maintenance.avatars()[0]
	check(maintenance.door_of_avatar(avatar) == door, "he is known by his door")
	var start: Vector2 = avatar.position / 96.0
	check(start.x > 8.0, "he starts in the room farther from the player: %s" % start)

	_run(maintenance, door, 20.0, openness)
	check(avatar.position.distance_to(door.centre * 96.0) < 1.3 * 96.0, "he reaches the door")
	check(_count("worker-arrived") >= 2, "he repeats his arrival until accepted: %d" % _count("worker-arrived"))

	var before := _count("worker-arrived")
	door.server = {"worker_active": true, "repairing": true}
	_run(maintenance, door, 5.0, openness)
	check(_count("worker-arrived") == before, "no announcement while the server repairs")

	maintenance.shot_fired()
	check(_count("worker-flee") == 1, "a shot makes him flee")
	door.server = {"worker_active": true, "repairing": false}
	_run(maintenance, door, 10.0, openness)
	check(avatar.position.distance_to(door.centre * 96.0) > 2.0 * 96.0, "he stays away during the calm period")
	_run(maintenance, door, 30.0, openness)
	check(avatar.position.distance_to(door.centre * 96.0) < 1.3 * 96.0, "he comes back after 15 s of calm")

	var worker_room := str(plan.piece_at(avatar.position / 96.0).get("piece", ""))
	var flee_before := _count("worker-flee")
	door.server = {"worker_active": true, "repairing": true}
	maintenance.set_contacts([{"kind": 6, "target": door.key, "hits": 1,
		"until": 0, "attacker": 99}], 2, 99)
	maintenance.advance(0.1, [door], openness, avatar.position / 96.0, worker_room)
	check(_count("worker-flee") == flee_before + 1,
		"a fist attack interrupts the technician's repair once")
	maintenance.advance(0.1, [door], openness, avatar.position / 96.0, worker_room)
	check(_count("worker-flee") == flee_before + 1,
		"the fight does not repeatedly interrupt the same repair")
	maintenance.set_contacts([], 3, 99)
	door.server = {"worker_active": true, "repairing": false}
	maintenance.advance(0.1, [door], openness, Vector2(2, 3))
	check(maintenance._workers[door.key].phase == "fleeing",
		"the technician returns home before resuming work")
	_run(maintenance, door, 30.0, openness)

	door.set_fault(0, 6)
	_run(maintenance, door, 20.0, openness)
	check(maintenance.avatars().is_empty(), "he leaves once the door is repaired")

	door.set_fault(2, 7)
	door.server = {"worker_active": true}
	_run(maintenance, door, 15.2, openness)
	check(maintenance.avatars().size() == 1, "a new fault brings a new technician")
	door.server = {"worker_active": false}
	_run(maintenance, door, 0.2, openness)
	check(maintenance.avatars().is_empty(), "he disappears when the server says he is dead")
	maintenance.clear()
	door.free()
	print("door technician: %d failures" % failures)
	quit(1 if failures else 0)
