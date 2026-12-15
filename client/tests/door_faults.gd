extends SceneTree

const Door := preload("res://deck/door.gd")
var failures := 0

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)

func _initialize() -> void:
	check(Door.key_of("bridge", "corridor") == 1231684100535962, "key matches the kernel's")
	check(Door.key_of("port_dock_1", "port_hall") == 4322143714390911, "key ignores the order")
	check(Door.key_of("port_hall", "port_dock_1") == 4322143714390911, "key of the hall door")
	var wire: Variant = JSON.parse_string('{"door": %d}' % Door.key_of("port_hall", "port_dock_1"))
	check(int(wire.door) == Door.key_of("port_hall", "port_dock_1"), "the key survives a JSON round trip")
	var door := Door.new()
	root.add_child(door)
	door.setup({"axis": "h", "line": 4.0, "lo": 2.0, "hi": 4.0, "between": ["bridge", "corridor"]})
	check(door.key == 1231684100535962, "setup computes the key")
	var inside: Vector2 = door.box_centre(1)
	check(door.box_side_at(inside, 0.12) == 1, "a point on a box finds its side")
	check(door.box_side_at(door.centre, 0.12) == -1, "the middle of the opening is no box")
	door.set_fault(2, 3)
	check(door.broken == 2 and door.generation == 3, "fault is stored")
	door.advance(2.0, true)
	check(door.openness == 0, "a broken door stays shut")
	check(door._fx_time > 0.0, "a broken box animates its smoke")
	door.set_fault(0, 4)
	door.advance(2.0, true)
	check(door.openness == 1, "a repaired door opens again")
	door.free()
	print("door faults: %d failures" % failures)
	quit(1 if failures else 0)
