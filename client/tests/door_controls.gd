extends SceneTree

const Door := preload("res://deck/door.gd")
var failures := 0

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)

func _initialize() -> void:
	for axis: String in ["h", "v"]:
		var door := Door.new()
		root.add_child(door)
		door.setup({"axis": axis, "line": 4.0, "lo": 2.0, "hi": 4.0,
				"between": ["a", "b"]})
		var boxes := door.control_boxes()
		check(boxes.size() == 2, "two control boxes per door")
		check(boxes[0].get_center().y < 0 and boxes[1].get_center().y > 0, "one box faces each adjoining room")
		var opening := Rect2(-door.length * door.PX * 0.5, -12, door.length * door.PX, 24)
		for box: Rect2 in boxes:
			check(not box.intersects(opening), "box sits beside the opening, not in its middle")
		door.advance(1.0, true)
		check(door.openness == 1, "decorative boxes preserve ordinary door movement")
		door.free()
	print("door controls: %d failures" % failures)
	quit(1 if failures else 0)
