extends SceneTree
## A door reserved to a service (specs/noyau/capacites-des-objets.md, rule 4, CO-T04).
## Run: godot --headless --path client --script res://tests/door_service.gd

const Door := preload("res://deck/door.gd")
const AboardView := preload("res://deck/aboard_view.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
var failures := 0

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)

func _initialize() -> void:
	var module: Node = load("res://lieux/commissariat.tscn").instantiate()
	var reserved := 0
	for door: Dictionary in module.geometry().get("doors", []):
		if str(door.get("service", "")) == "securite":
			reserved += 1
	check(reserved == 3, "the cell doors of the police station are reserved to security")
	module.free()
	var office: Node = load("res://lieux/capitainerie.tscn").instantiate()
	var office_doors: Array = office.geometry().get("doors", []).filter(
		func(door: Dictionary) -> bool: return str(door.get("service", "")) == "securite")
	check(office_doors.size() == 1 and Array(office_doors[0].between) == ["room", "office"],
		"the control office behind the harbour master's counter is reserved to security")
	office.free()
	var plan := DeckPlan.new({"pieces": [{"piece": "a", "kind": "station_room", "rect": [0, 0, 4, 4]},
			{"piece": "b", "kind": "station_room", "rect": [4, 0, 4, 4]}],
		"doors": [{"between": ["a", "b"], "rect": [4, 1, 1, 2], "service": "test.service"}]}, {})
	check(plan.doors.size() == 1 and plan.doors[0].get("service", "") == "test.service",
		"the plan keeps the service of a door")
	var door := Door.new()
	root.add_child(door)
	door.setup({"axis": "v", "line": 4.0, "lo": 1.0, "hi": 3.0, "between": ["a", "b"],
		"service": "test.service"})
	check(not AboardView.may_pass(door, []), "a door reserved to an absent service refuses passage")
	check(AboardView.may_pass(door, ["test.service"]), "the listed service opens the door")
	door.service = ""
	check(AboardView.may_pass(door, []), "an unreserved door lets anyone pass")
	door.free()
	print("door service: %d failures" % failures)
	quit(1 if failures else 0)
