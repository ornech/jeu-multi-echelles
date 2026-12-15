extends Control
## A complete schematic from the server's placed modules. No world geometry is stored here.

var layout: Dictionary = {}
var current_room := ""
var selected_module := -1
var route: Array[int] = []
var _origin := Vector2.ZERO
var _scale := 1.0


func configure(source: Dictionary, room: String) -> void:
	layout = source.duplicate(true)
	current_room = room
	var bounds := Rect2()
	var first := true
	for module: Dictionary in layout.get("modules", []):
		var r := _rect(module)
		if first:
			bounds = r
			first = false
		else:
			bounds = bounds.merge(r)
	_scale = 2.0
	_origin = bounds.position - Vector2(8, 8)
	custom_minimum_size = (bounds.size + Vector2(16, 16)) * _scale
	queue_redraw()


func focus_module(module_id: int) -> void:
	selected_module = module_id
	route = _route(_current_module(), module_id)
	queue_redraw()


func _current_module() -> int:
	var parts := current_room.split("_")
	return int(parts[1]) if parts.size() >= 3 and parts[0] == "port" \
		and parts[1].is_valid_int() else -1


func _route(from: int, target: int) -> Array[int]:
	if from < 0 or target < 0:
		return []
	var pending: Array[int] = [from]
	var previous := {from: -1}
	while not pending.is_empty():
		var current: int = pending.pop_front()
		if current == target:
			var path: Array[int] = []
			while current >= 0:
				path.push_front(current)
				current = int(previous[current])
			return path
		for module: Dictionary in layout.get("modules", []):
			if int(module.get("id", -1)) != current:
				continue
			for joint: Dictionary in module.get("joints", []):
				var peer := int(joint.get("peer", -1))
				if not previous.has(peer):
					previous[peer] = current
					pending.append(peer)
		for connection: String in ["lift", "ring"]:
			var pair: Array = layout.get(connection, [])
			if pair.size() != 2 or current not in pair:
				continue
			var peer := int(pair[1]) if int(pair[0]) == current else int(pair[0])
			if not previous.has(peer):
				previous[peer] = current
				pending.append(peer)
	return []


func module_centre(module_id: int) -> Vector2:
	for module: Dictionary in layout.get("modules", []):
		if int(module.get("id", -1)) == module_id:
			return (_rect(module).get_center() - _origin) * _scale
	return Vector2.ZERO


func _rect(module: Dictionary) -> Rect2:
	var r: Array = module.get("rect", [])
	if r.size() != 4:
		return Rect2()
	return Rect2(Vector2(float(r[0]), float(r[1])) / 1000.0,
		Vector2(float(r[2]), float(r[3])) / 1000.0)


func _draw() -> void:
	var font := ThemeDB.fallback_font
	for module: Dictionary in layout.get("modules", []):
		var id := int(module.get("id", -1))
		var raw := _rect(module)
		if raw.size == Vector2.ZERO:
			continue
		var rect := Rect2((raw.position - _origin) * _scale, raw.size * _scale)
		var is_here := current_room.begins_with("port_%d_" % id)
		var is_selected := id == selected_module
		var fill := Color("356b81") if is_here else Color("305b4a") if is_selected \
			else Color("315249") if route.has(id) else Color("27323d")
		draw_rect(rect, fill)
		draw_rect(rect, Color("9db4be") if is_here or is_selected else Color("63727e"), false, 1.5)
		if rect.size.x < 34.0 or rect.size.y < 17.0:
			continue
		var number := _dock_number(module)
		var label := "Q%d" % number if number > 0 else str(module.get("function", ""))
		draw_string(font, rect.position + Vector2(4, minf(rect.size.y - 3.0, 15.0)),
			label, HORIZONTAL_ALIGNMENT_LEFT, rect.size.x - 6, 12, Color("e4edf1"))
	for module: Dictionary in layout.get("modules", []):
		var source := _rect(module).get_center()
		for joint: Dictionary in module.get("joints", []):
			var peer := int(joint.get("peer", -1))
			if peer <= int(module.get("id", -1)):
				continue
			for other: Dictionary in layout.get("modules", []):
				if int(other.get("id", -1)) == peer:
					draw_line((source - _origin) * _scale,
						(_rect(other).get_center() - _origin) * _scale, Color("80b8be"), 2.0)
					break
	for index in route.size() - 1:
		var from := module_centre(route[index])
		var to := module_centre(route[index + 1])
		var special := false
		for connection: String in ["lift", "ring"]:
			var pair: Array = layout.get(connection, [])
			if pair.size() == 2 and route[index] in pair and route[index + 1] in pair:
				special = true
				break
		if special:
			draw_circle(from, 6, Color("ffd178"))
			draw_circle(to, 6, Color("ffd178"))
		else:
			draw_line(from, to, Color("ffd178"), 4.0)


func _dock_number(module: Dictionary) -> int:
	var value: Variant = module.get("dock_number")
	return int(value) if value != null else 0
