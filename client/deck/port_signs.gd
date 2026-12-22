extends Node2D
## Dock floor markings and proximity-revealed service labels for the station.

const PX := 96.0
const FLOOR_ARROW_HEAD_LENGTH_PX := 30.0
const FLOOR_ARROW_HEAD_HALF_WIDTH_PX := 18.0
const Layer := preload("res://deck/layer.gd")
const PortPlan := preload("res://deck/port_plan.gd")
const SignFont := preload("res://assets/fonts/Barlow-SemiBold.ttf")

@export_range(0.8, 3.0, 0.1) var plaque_reveal_distance_m := 2.5
@export_range(1.4, 2.8, 0.1) var plaque_width_m := 1.8
@export_range(0.3, 0.6, 0.05) var plaque_height_m := 0.42
@export_range(12, 24, 1) var plaque_font_px := 18
@export_range(1.8, 3.0, 0.1) var floor_mark_length_m := 2.4
@export_range(20, 36, 1) var floor_label_font_px := 28
@export_range(0.7, 1.2, 0.05) var floor_mark_width_m := 0.9
@export_range(3.0, 7.0, 0.1) var range_mark_length_m := 5.8
@export_range(0.9, 2.0, 0.1) var range_mark_width_m := 1.6
@export_range(28, 60, 1) var range_label_font_px := 48
@export_range(0.0, 0.1, 0.01) var floor_mark_door_gap_m := 0.02
@export var dock_colour := Color("e8b54d")
@export var public_colour := Color("55c8d4")
@export var service_colour := Color("80cba9")
@export var security_colour := Color("db716a")

var _layout: Dictionary = {}
var _texts
var _plan
var _modules := {}
var _panel_layer: CanvasItem
var _player_position := Vector2(INF, INF)
var _player_room := ""


func configure(layout: Dictionary, texts, plan = null) -> void:
	_layout = layout.duplicate(true)
	_texts = texts
	_plan = plan
	_index_modules()
	if _panel_layer == null:
		var panels := Layer.new()
		panels.z_index = 5
		panels.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
		var material := CanvasItemMaterial.new()
		material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
		panels.material = material
		panels.painter = _draw_plaques
		_panel_layer = panels
		add_child(panels)
	queue_redraw()
	_panel_layer.queue_redraw()


## The scene owner injects the player's position; labels stay hidden until approached.
func set_player_position(position_m: Vector2) -> void:
	if _player_position.distance_squared_to(position_m) < 0.01:
		return
	_player_position = position_m
	_player_room = str(_plan.piece_at(position_m).get("piece", "")) if _plan != null else ""
	if _panel_layer != null:
		_panel_layer.queue_redraw()


func _index_modules() -> void:
	_modules.clear()
	for module: Dictionary in _layout.get("modules", []):
		_modules[int(module.get("id", -1))] = module
	var berths: Array[Dictionary] = []
	for module: Dictionary in _layout.get("modules", []):
		if bool(module.get("terminal", false)):
			berths.append(module)
	berths.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a.get("dock_number", int(a.get("id", 0)) + 1)) \
				< int(b.get("dock_number", int(b.get("id", 0)) + 1)))
	for index in berths.size():
		var id := int(berths[index].get("id", -1))
		var module: Dictionary = _modules.get(id, {})
		module["assigned_dock_number"] = index + 1
		_modules[id] = module


func _draw() -> void:
	if _plan == null:
		return
	_draw_dock_floor_marks()
	_draw_corridor_range_marks()
	for portal: Dictionary in _plan.portals:
		_draw_portal_arrow(portal)


func _draw_plaques(canvas: CanvasItem) -> void:
	if _plan == null or _texts == null:
		return
	_draw_service_room_plaques(canvas)
	_draw_service_plaques(canvas)


func _draw_portal_arrow(portal: Dictionary) -> void:
	var from := str(portal.get("piece", ""))
	var to := str(portal.get("target_piece", ""))
	if not from.begins_with("port_") or not to.begins_with("port_"):
		return
	var at: Vector2 = portal.get("at", Vector2.ZERO)
	if _is_lift_portal(portal):
		_draw_elevator_pad(at)


func _draw_dock_floor_marks() -> void:
	if _texts == null:
		return
	for dock_module: Dictionary in _layout.get("modules", []):
		if not bool(dock_module.get("terminal", false)):
			continue
		var dock_id := int(dock_module.get("id", -1))
		var dock_number := _dock_number(_modules.get(dock_id, {}))
		var path := _path_from_module_to_guide(dock_id)
		if dock_number <= 0 or path.size() < 2:
			continue
		var guide_id: int = path[0]
		var entry_id: int = path[1]
		for id: int in path.slice(1):
			if str(_modules.get(id, {}).get("function", "")).to_lower() == "sas":
				entry_id = id
				break
		_draw_mark_at_module_entry(guide_id, entry_id, dock_number)


## At the door of each corridor, the docks that it serves.
func _draw_corridor_range_marks() -> void:
	if _texts == null:
		return
	for corridor: Dictionary in corridor_ranges():
		var label: String = _texts.text("client.port_info.sign_docks_range",
			{"first": "%03d" % corridor.first, "last": "%03d" % corridor.last})
		if corridor.first == corridor.last:
			label = _texts.text("client.port_info.sign_dock_floor",
				{"dock": "%03d" % corridor.first})
		for connection: Dictionary in _module_entry_connections(corridor.room, corridor.gallery):
			_draw_mark_from_connection(connection.guide, connection.entry, connection.access,
					label, Vector2(range_mark_length_m, range_mark_width_m), range_label_font_px)


## Each corridor with docks: the room it opens from, its first gallery, its lowest and highest dock.
func corridor_ranges() -> Array[Dictionary]:
	var docks := {}
	for id: int in _modules:
		if not bool(_modules[id].get("terminal", false)):
			continue
		var path := _path_from_module_to_guide(id)
		if not path.is_empty():
			docks.get_or_add(path[0], []).append(_dock_number(_modules[id]))
	var result: Array[Dictionary] = []
	var start := PortPlan.public_hall(_layout)
	var seen := {start: true}
	var pending: Array[int] = [start]
	while not pending.is_empty():
		var room: int = pending.pop_front()
		for peer: int in _neighbours(room):
			if seen.has(peer):
				continue
			seen[peer] = true
			if not _is_gallery(_modules[peer]) or _is_gallery(_modules[room]):
				pending.append(peer)
				continue
			var numbers: Array = []
			for gallery: int in _corridor_from(peer):
				seen[gallery] = true
				pending.append(gallery)
				numbers.append_array(docks.get(gallery, []))
			if not numbers.is_empty():
				result.append({"room": room, "gallery": peer,
					"first": numbers.min(), "last": numbers.max()})
	return result


func _corridor_from(gallery: int) -> Array[int]:
	var result: Array[int] = [gallery]
	var index := 0
	while index < result.size():
		for peer: int in _neighbours(result[index]):
			if _is_gallery(_modules[peer]) and peer not in result:
				result.append(peer)
		index += 1
	return result


func _neighbours(id: int) -> Array[int]:
	var result: Array[int] = []
	for joint: Dictionary in _modules.get(id, {}).get("joints", []):
		result.append(int(joint.get("peer", -1)))
	var lift: Array = _layout.get("lift", []) if _layout.get("lift") != null else []
	for index in lift.size():
		if int(lift[index]) == id:
			result.append(int(lift[1 - index]))
	return result.filter(func(peer: int) -> bool: return _modules.has(peer))


func _path_from_module_to_guide(module_id: int) -> Array[int]:
	var parents := {module_id: -1}
	var pending: Array[int] = [module_id]
	var guide_id := -1
	while not pending.is_empty():
		var current: int = pending.pop_front()
		var current_module: Dictionary = _modules.get(current, {})
		if _is_guide(current_module, current):
			guide_id = current
			break
		for joint: Dictionary in current_module.get("joints", []):
			var peer := int(joint.get("peer", -1))
			if peer < 0 or parents.has(peer) or not _modules.has(peer):
				continue
			parents[peer] = current
			pending.append(peer)
	if guide_id < 0:
		return []
	var path: Array[int] = []
	var cursor := guide_id
	while cursor >= 0:
		path.append(cursor)
		cursor = int(parents.get(cursor, -1))
	return path


func _draw_mark_at_module_entry(guide_id: int, entry_id: int, dock_number: int) -> void:
	var label: String = _texts.text("client.port_info.sign_dock_floor",
		{"dock": "%03d" % dock_number})
	for connection: Dictionary in _module_entry_connections(guide_id, entry_id):
		_draw_mark_from_connection(connection.guide, connection.entry,
				connection.access, label)


func _draw_service_room_plaques(canvas: CanvasItem) -> void:
	for module: Dictionary in _layout.get("modules", []):
		if str(module.get("role", "")) not in ["service", "authority"]:
			continue
		var service_id := int(module.get("id", -1))
		var path := _path_from_module_to_guide(service_id)
		if path.size() < 2:
			continue
		var guide_id: int = path[0]
		var entry_id: int = path[1]
		var label := str(module.get("function", "")).strip_edges().to_upper()
		if label.is_empty():
			continue
		var tint := security_colour if label.contains("POLICE") else service_colour
		for connection: Dictionary in _module_entry_connections(guide_id, entry_id):
			var direction: Vector2 = (connection.target - connection.access).normalized()
			var centre: Vector2 = connection.access - direction * 0.72
			_draw_panel(canvas, centre, label, tint, direction)


func _module_entry_connections(guide_id: int, entry_id: int) -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	for door: Dictionary in _plan.doors:
		if door.between.size() != 2:
			continue
		var first_name := str(door.between[0])
		var second_name := str(door.between[1])
		var first := _module_id(first_name)
		var second := _module_id(second_name)
		if first == guide_id and second == entry_id:
			var connection := _entry_connection(first_name, second_name, door.centre)
			if not connection.is_empty():
				result.append(connection)
		elif second == guide_id and first == entry_id:
			var connection := _entry_connection(second_name, first_name, door.centre)
			if not connection.is_empty():
				result.append(connection)
	for portal: Dictionary in _plan.portals:
		var from_piece := str(portal.get("piece", ""))
		var to_piece := str(portal.get("target_piece", ""))
		if _module_id(from_piece) == guide_id and _module_id(to_piece) == entry_id:
			var connection := _entry_connection(from_piece, to_piece,
					Vector2(portal.get("at", Vector2.ZERO)),
					Vector2(portal.get("target", Vector2.ZERO)))
			if not connection.is_empty():
				result.append(connection)
		elif _module_id(to_piece) == guide_id and _module_id(from_piece) == entry_id:
			var connection := _entry_connection(to_piece, from_piece,
					Vector2(portal.get("target", Vector2.ZERO)),
					Vector2(portal.get("at", Vector2.ZERO)))
			if not connection.is_empty():
				result.append(connection)
	return result


func _entry_connection(guide_name: String, entry_name: String, access: Vector2,
		target: Vector2 = Vector2.ZERO) -> Dictionary:
	var guide: Dictionary = _plan.piece_named(guide_name)
	var entry: Dictionary = _plan.piece_named(entry_name)
	if guide.is_empty() or entry.is_empty():
		return {}
	var destination: Vector2 = target if target != Vector2.ZERO else entry.rect.get_center()
	return {"guide": guide_name, "entry": entry_name, "access": access,
		"target": destination}


func _draw_mark_from_connection(guide_name: String, entry_name: String, access: Vector2,
		label: String,
		mark_m := Vector2(floor_mark_length_m, floor_mark_width_m),
		largest_font_px := floor_label_font_px) -> void:
	var guide: Dictionary = _plan.piece_named(guide_name)
	var entry: Dictionary = _plan.piece_named(entry_name)
	if guide.is_empty() or entry.is_empty():
		return
	var axis := Vector2.RIGHT if guide.rect.size.x >= guide.rect.size.y else Vector2.DOWN
	var perpendicular := axis.orthogonal()
	# Use the actual corridor edge, not the neighboring room's center: this keeps
	# arrows aimed at the doorway and mirrors their direction on opposite walls.
	var from_centre: Vector2 = access - guide.rect.get_center()
	var half_length: float = (absf(axis.x) * guide.rect.size.x \
			+ absf(axis.y) * guide.rect.size.y) * 0.5
	var half_width: float = (absf(perpendicular.x) * guide.rect.size.x \
			+ absf(perpendicular.y) * guide.rect.size.y) * 0.5
	var along_ratio := absf(from_centre.dot(axis)) / maxf(half_length, 0.001)
	var across_ratio := absf(from_centre.dot(perpendicular)) / maxf(half_width, 0.001)
	var direction := perpendicular * signf(from_centre.dot(perpendicular))
	if along_ratio > across_ratio:
		direction = axis * signf(from_centre.dot(axis))
	if direction == Vector2.ZERO:
		return
	var length_m := minf(mark_m.x,
			absf(axis.x) * guide.rect.size.x + absf(axis.y) * guide.rect.size.y - 0.25)
	var width_m := minf(mark_m.y,
			absf(perpendicular.x) * guide.rect.size.x \
			+ absf(perpendicular.y) * guide.rect.size.y - 0.25)
	var local_direction := Vector2(direction.dot(axis), direction.dot(perpendicular)).normalized()
	var edge_distance := length_m * 0.5 if absf(local_direction.x) > 0.001 else width_m * 0.5
	if absf(local_direction.x) > 0.001:
		edge_distance = minf(edge_distance, length_m * 0.5 / absf(local_direction.x))
	if absf(local_direction.y) > 0.001:
		edge_distance = minf(edge_distance, width_m * 0.5 / absf(local_direction.y))
	var centre := access - direction * (edge_distance + floor_mark_door_gap_m)
	_draw_dock_floor_mark(guide.rect, centre, direction, label, mark_m, largest_font_px)


func _is_guide(module: Dictionary, id: int) -> bool:
	return _is_gallery(module) or id == PortPlan.public_hall(_layout)


## The direction towards the door, in the frame of a mark painted along `corridor_axis`.
static func mark_direction(corridor_axis: Vector2, direction: Vector2) -> Vector2:
	return direction.rotated(-corridor_axis.angle()).normalized()


func _draw_dock_floor_mark(room: Rect2, centre: Vector2, direction: Vector2,
		label: String, mark_m: Vector2, largest_font_px: int) -> void:
	if direction == Vector2.ZERO:
		return
	var corridor_axis := Vector2.RIGHT if room.size.x >= room.size.y else Vector2.DOWN
	# A door close to a corner leaves less floor: the mark shrinks instead of disappearing.
	var before := (centre - room.position).dot(corridor_axis)
	var after := (room.end - centre).dot(corridor_axis)
	var length_m := minf(mark_m.x, 2.0 * minf(before, after) - 0.02)
	var across := corridor_axis.orthogonal().abs()
	var width_m := minf(mark_m.y, room.size.dot(across) - 0.25)
	if length_m < 1.5 or width_m < 0.6:
		return
	var half_across := across * width_m * 0.5
	if not room.has_point(centre + half_across) or not room.has_point(centre - half_across):
		return
	var length_px := length_m * PX
	var width_px := width_m * PX
	draw_set_transform(centre * PX, corridor_axis.angle(), Vector2.ONE)
	var paint := Color(dock_colour, 0.85)
	var font: Font = SignFont
	var font_size := largest_font_px
	var local_direction := mark_direction(corridor_axis, direction)
	var along := absf(local_direction.x) >= absf(local_direction.y)
	var label_width := length_px * (0.7 if along else 0.92)
	var text_width := font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1.0, font_size).x
	while font_size > 18 and text_width > label_width:
		font_size -= 1
		text_width = font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1.0, font_size).x
	var text_height := font.get_ascent(font_size) + font.get_descent(font_size)
	# The label lies at the far end of the mark, the arrow points at the door.
	var plate := Vector2(text_width + 20.0, text_height + 4.0)
	var reach := (length_px if along else width_px) * 0.5
	var towards_door := (Vector2(signf(local_direction.x), 0.0) if along
			else Vector2(0.0, signf(local_direction.y)))
	var label_centre := -towards_door * (reach - (plate.x if along else plate.y) * 0.5)
	draw_rect(Rect2(label_centre - plate * 0.5, plate), paint)
	draw_string(font, label_centre + Vector2(-text_width * 0.5,
			(font.get_ascent(font_size) - font.get_descent(font_size)) * 0.5),
			label, HORIZONTAL_ALIGNMENT_LEFT, -1.0, font_size, Color("071116"))
	var tip := towards_door * (reach - 2.0)
	var base := tip - towards_door * FLOOR_ARROW_HEAD_LENGTH_PX
	var wing := towards_door.orthogonal() * FLOOR_ARROW_HEAD_HALF_WIDTH_PX
	draw_colored_polygon(PackedVector2Array([tip, base - wing, base + wing]), paint)
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _draw_service_plaques(canvas: CanvasItem) -> void:
	var seen := {}
	for prop: Dictionary in _plan.props:
		# Kiosks carry a physical plaque on their counter instead of a floating overlay.
		if str(prop.get("kind", "")) in ["shopfront", "service_counter"]:
			continue
		var label := str(prop.get("service_label", "")).strip_edges()
		if label.is_empty():
			continue
		var room := str(prop.get("piece", ""))
		if not room.begins_with("port_"):
			continue
		var key := "%s|%s" % [room, label]
		if seen.has(key):
			continue
		seen[key] = true
		var rect: Rect2 = prop.rect
		var at := rect.get_center() + Vector2(0, -rect.size.y * 0.5 - 0.28)
		var direction := Vector2.UP
		if str(prop.get("kind", "")) == "shopfront":
			var turns := int(prop.get("turns", 0)) % 4
			var front := Vector2.DOWN.rotated(float(turns) * PI * 0.5)
			var side := front.orthogonal()
			var original_height := rect.size.y if turns % 2 == 0 else rect.size.x
			var sign_width := minf(2.8, 0.65 + float(label.length()) * 0.12)
			var beside_door := 1.15 + sign_width * 0.5
			at = rect.get_center() + front * (original_height * 0.5 + 0.28) \
					+ side * beside_door
			direction = -side
		_draw_panel(canvas, at, label, _service_colour(label), direction)


func _draw_elevator_pad(centre: Vector2) -> void:
	var rect := Rect2(centre * PX - Vector2.ONE * 0.72 * PX, Vector2.ONE * 1.44 * PX)
	draw_rect(rect.grow(5.0), Color("071116", 0.75))
	draw_rect(rect, Color("182a32", 0.95))
	draw_rect(rect, public_colour, false, 4.0, true)
	var inner := rect.grow(-12.0)
	draw_rect(inner, Color("263c43"), false, 2.0, true)
	for corner: Vector2 in [rect.position + Vector2(10, 10),
			Vector2(rect.end.x - 10, rect.position.y + 10),
			rect.end - Vector2(10, 10), Vector2(rect.position.x + 10, rect.end.y - 10)]:
		draw_circle(corner, 5.0, public_colour)
	var mid := rect.get_center()
	draw_rect(Rect2(mid + Vector2(-4, -15), Vector2(8, 30)), Color("e4f3f1"))
	_draw_arrow_head(self, mid + Vector2(0, -8), Vector2.UP, dock_colour, 10.0)
	_draw_arrow_head(self, mid + Vector2(0, 8), Vector2.DOWN, public_colour, 10.0)


func _is_lift_portal(portal: Dictionary) -> bool:
	var lift: Array = _layout.get("lift", [])
	if lift.size() != 2:
		return false
	var from := _module_id(str(portal.get("piece", "")))
	var to := _module_id(str(portal.get("target_piece", "")))
	return (from == int(lift[0]) and to == int(lift[1])) \
			or (from == int(lift[1]) and to == int(lift[0]))


func _draw_arrow_head(canvas: CanvasItem, at: Vector2, direction: Vector2,
		tint: Color, size: float) -> void:
	var side := direction.orthogonal() * size * 0.75
	var point := at + direction * size
	canvas.draw_colored_polygon(PackedVector2Array([point, at - side, at + side]), tint)


func _draw_panel(canvas: CanvasItem, centre: Vector2, label: String, tint: Color,
		direction: Vector2) -> void:
	var panel_room := str(_plan.piece_at(centre).get("piece", ""))
	if panel_room.is_empty() or panel_room != _player_room:
		return
	var marker := Rect2(centre * PX - Vector2(14.0, 4.0), Vector2(28.0, 8.0))
	canvas.draw_rect(marker.grow(8.0), Color("28bde8", 0.22))
	canvas.draw_rect(marker, Color("6bdcff", 0.98))
	if not _panel_is_revealed(centre):
		return
	var label_width_m := minf(2.8, 0.65 + float(label.length()) * 0.12)
	var size := Vector2(maxf(plaque_width_m, label_width_m), plaque_height_m) * PX
	var rect := Rect2(centre * PX - size * 0.5, size)
	canvas.draw_rect(rect.grow(3.0), Color("071116", 0.75))
	canvas.draw_rect(rect, Color("15242b", 0.96))
	canvas.draw_rect(rect, tint.darkened(0.08), false, 2.0)
	canvas.draw_rect(Rect2(rect.position + Vector2(4, 4), Vector2(4, rect.size.y - 8)), tint)
	var arrow_at := rect.position + Vector2(rect.size.x - 8, rect.size.y * 0.5)
	_draw_arrow_head(canvas, arrow_at, direction, tint, 5.0)
	var font: Font = SignFont
	var font_size := plaque_font_px
	while font_size > 14 and font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT,
			-1.0, font_size).x > rect.size.x - 24:
		font_size -= 1
	var text_y := rect.position.y + (rect.size.y + font.get_height(font_size)) * 0.5 - 2
	canvas.draw_string(font, Vector2(rect.position.x + 8, text_y), label,
			HORIZONTAL_ALIGNMENT_LEFT, rect.size.x - 24, font_size, Color("e6eff0"))


func _panel_is_revealed(centre: Vector2) -> bool:
	var panel_room := str(_plan.piece_at(centre).get("piece", "")) if _plan != null else ""
	return not panel_room.is_empty() and panel_room == _player_room \
			and _player_position.distance_to(centre) <= plaque_reveal_distance_m


func _service_colour(label: String) -> Color:
	return security_colour if label.to_lower().contains("police") else service_colour


func _module_for_piece(piece_name: String) -> Dictionary:
	var id := _module_id(piece_name)
	return _modules.get(id, {})


func _module_id(piece_name: String) -> int:
	var parts := piece_name.split("_")
	return int(parts[1]) if parts.size() >= 3 and parts[0] == "port" \
			and parts[1].is_valid_int() else -1


func _is_gallery(module: Dictionary) -> bool:
	var function_name := str(module.get("function", module.get("module", ""))).to_lower()
	return function_name in ["galerie", "coursive", "couloir"]


func _dock_number(module: Dictionary) -> int:
	if module.has("assigned_dock_number"):
		return int(module.assigned_dock_number)
	return int(module.get("dock_number", 0)) if module.get("dock_number") != null else 0
