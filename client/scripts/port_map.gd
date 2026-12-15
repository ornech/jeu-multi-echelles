extends Control
## Interactive schematic. Geometry, player position and labels are injected by its owner.

signal module_selected(module: int)
signal zoom_changed(ratio: float)

const PortPlan := preload("res://deck/port_plan.gd")
const BACK := Color("091620")
const INK := Color("cddfe8")
const CYAN := Color("69d6e5")
const GOLD := Color("f6c575")

@export var zoom_step := 1.25

var texts
var layout: Dictionary = {}
var current_room := ""
var selected_module := -1
var route: Array[int] = []
var player_position := Vector2.INF
var _modules := {}
var _neighbors := {}
var _bounds := Rect2()
var _scale := 1.0
var _fit_scale := 1.0
var _offset := Vector2.ZERO
var _last_size := Vector2.ZERO
var _auto_fit := true
var _dragging := false
var _travel := 0.0
var _hover := -1


func configure(source: Dictionary, room: String, point := Vector2.INF) -> void:
	layout = source.duplicate(true)
	current_room = room
	player_position = point
	_modules.clear()
	_neighbors.clear()
	_bounds = Rect2()
	for module: Dictionary in layout.get("modules", []):
		var rect := _rect(module)
		if rect.size.x <= 0.0 or rect.size.y <= 0.0:
			continue
		_modules[int(module.id)] = module
		_bounds = rect if _modules.size() == 1 else _bounds.merge(rect)
	for id: int in _modules:
		for joint: Dictionary in _modules[id].get("joints", []):
			_connect_rooms(id, int(joint.get("peer", -1)))
	var lift: Array = layout.get("lift", [])
	if lift.size() == 2:
		_connect_rooms(int(lift[0]), int(lift[1]))
	fit_all()


func _ready() -> void:
	clip_contents = true
	mouse_filter = Control.MOUSE_FILTER_STOP
	focus_mode = Control.FOCUS_CLICK
	mouse_default_cursor_shape = Control.CURSOR_DRAG
	resized.connect(_resize_map)
	mouse_exited.connect(func() -> void:
		_hover = -1
		queue_redraw())
	_resize_map()


func _connect_rooms(a: int, b: int) -> void:
	if not _modules.has(a) or not _modules.has(b):
		return
	for pair: Array in [[a, b], [b, a]]:
		if not _neighbors.has(pair[0]):
			_neighbors[pair[0]] = []
		if not _neighbors[pair[0]].has(pair[1]):
			_neighbors[pair[0]].append(pair[1])


func fit_all() -> void:
	_auto_fit = true
	if _bounds.size == Vector2.ZERO or size.x < 1 or size.y < 1:
		return
	_fit_scale = maxf(0.01, minf(maxf(1, size.x - 72) / _bounds.size.x,
		maxf(1, size.y - 72) / _bounds.size.y))
	_scale = _fit_scale
	_offset = size * 0.5 - _bounds.get_center() * _scale
	_last_size = size
	zoom_changed.emit(1.0)
	queue_redraw()


func _resize_map() -> void:
	if _auto_fit:
		fit_all()
	else:
		_offset += (size - _last_size) * 0.5
		_last_size = size
		queue_redraw()


func zoom_at(factor: float, anchor: Vector2) -> void:
	var before := view_to_world(anchor)
	_scale = clampf(_scale * factor, _fit_scale * 0.25, maxf(64, _fit_scale * 64))
	_offset = anchor - before * _scale
	_auto_fit = false
	zoom_changed.emit(_scale / _fit_scale)
	queue_redraw()


func pan_by(motion: Vector2) -> void:
	_offset += motion
	_auto_fit = false
	queue_redraw()


func world_to_view(point: Vector2) -> Vector2:
	return point * _scale + _offset


func view_to_world(point: Vector2) -> Vector2:
	return (point - _offset) / _scale


func player_point() -> Vector2:
	if player_position.is_finite():
		return player_position
	return _rect(_modules[_current_module()]).get_center() if _modules.has(_current_module()) else Vector2.INF


func update_player(room: String, point := Vector2.INF) -> void:
	current_room = room
	player_position = point
	route = _route(_current_module(), selected_module)
	queue_redraw()


func centre_player() -> void:
	var point := player_point()
	if not point.is_finite():
		return
	zoom_at(maxf(1.0, _fit_scale * 4.0 / _scale), size * 0.5)
	_offset = size * 0.5 - point * _scale
	queue_redraw()


func focus_module(module_id: int) -> void:
	if not _modules.has(module_id):
		return
	_select(module_id)
	var rect := _rect(_modules[module_id])
	var wanted := minf(16.0, minf(size.x / maxf(1, rect.size.x * 2), size.y / maxf(1, rect.size.y * 2)))
	zoom_at(maxf(1, wanted / _scale), size * 0.5)
	_offset = size * 0.5 - rect.get_center() * _scale
	queue_redraw()


func module_centre(module_id: int) -> Vector2:
	return world_to_view(_rect(_modules[module_id]).get_center()) if _modules.has(module_id) else Vector2.ZERO


func module_at(point: Vector2) -> int:
	var world := view_to_world(point)
	for id: int in _modules:
		if _rect(_modules[id]).has_point(world):
			return id
	return -1


func module_label(id: int) -> String:
	if not _modules.has(id):
		return ""
	var module: Dictionary = _modules[id]
	var dock := _dock_number(module)
	if dock > 0:
		return _text("client.port_info.dock_name", {"dock": dock})
	if id == PortPlan.public_hall(layout):
		return _text("client.port_info.sign_hall")
	return str(module.get("function", module.get("module", ""))).capitalize()


func _select(id: int) -> void:
	selected_module = id
	route = _route(_current_module(), id)
	module_selected.emit(id)
	queue_redraw()


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		if event.pressed and event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			zoom_at(zoom_step if event.button_index == MOUSE_BUTTON_WHEEL_UP else 1.0 / zoom_step, event.position)
		elif event.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_MIDDLE, MOUSE_BUTTON_RIGHT]:
			if event.pressed:
				_dragging = true
				_travel = 0.0
				grab_focus()
			else:
				if _dragging and _travel < 4 and event.button_index == MOUSE_BUTTON_LEFT:
					var id := module_at(event.position)
					if id >= 0:
						_select(id)
				_dragging = false
		accept_event()
	elif event is InputEventMouseMotion:
		if _dragging:
			_travel += event.relative.length()
			pan_by(event.relative)
		_hover = module_at(event.position)
		tooltip_text = module_label(_hover)
		queue_redraw()
		accept_event()


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_WINDOW_FOCUS_OUT or what == NOTIFICATION_VISIBILITY_CHANGED:
		_dragging = false


func _current_module() -> int:
	var parts := current_room.split("_")
	return int(parts[1]) if parts.size() >= 3 and parts[0] == "port" and parts[1].is_valid_int() else -1


func _route(from: int, target: int) -> Array[int]:
	if not _modules.has(from) or not _modules.has(target):
		return []
	var pending: Array[int] = [from]
	var previous := {from: -1}
	while not pending.is_empty():
		var current: int = pending.pop_front()
		if current == target:
			var found: Array[int] = []
			while current >= 0:
				found.push_front(current)
				current = int(previous[current])
			return found
		for peer: int in _neighbors.get(current, []):
			if not previous.has(peer):
				previous[peer] = current
				pending.append(peer)
	return []


func _rect(module: Dictionary) -> Rect2:
	var r: Array = module.get("rect", [])
	return Rect2(float(r[0]) / 1000, float(r[1]) / 1000, float(r[2]) / 1000, float(r[3]) / 1000) if r.size() == 4 else Rect2()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BACK)
	_draw_grid()
	for id: int in _modules:
		for peer: int in _neighbors.get(id, []):
			if peer <= id:
				continue
			if _is_transfer(id, peer):
				for endpoint: int in [id, peer]:
					draw_arc(module_centre(endpoint), 8, 0, TAU, 24, GOLD, 2, true)
			else:
				draw_line(module_centre(id), module_centre(peer), Color("284b5e"), 2, true)
	for id: int in _modules:
		_draw_module(id)
	for index in maxi(0, route.size() - 1):
		var a := module_centre(route[index])
		var b := module_centre(route[index + 1])
		if not _is_transfer(route[index], route[index + 1]):
			draw_line(a, b, Color(GOLD, 0.75), 2, true)
	var player := player_point()
	if player.is_finite():
		var at := world_to_view(player)
		draw_circle(at, 12, Color(CYAN, 0.14))
		draw_arc(at, 10, 0, TAU, 28, CYAN, 1.5, true)
		draw_circle(at, 4, Color.WHITE)
		if Rect2(Vector2.ZERO, size).grow(-80).has_point(at):
			_draw_caption(at + Vector2(15, -12), _text("client.port_info.you_are_here"), CYAN)
	_draw_scale()


func _draw_module(id: int) -> void:
	var module: Dictionary = _modules[id]
	var raw := _rect(module)
	var rect := Rect2(world_to_view(raw.position), raw.size * _scale)
	if not Rect2(Vector2.ZERO, size).intersects(rect):
		return
	var role := str(module.get("role", ""))
	var fill := Color("1b3042")
	if role in ["service", "authority"]:
		fill = Color("263c39")
	if _dock_number(module) > 0:
		fill = Color("24334b")
	var edge := Color("4b6c81")
	if route.has(id):
		fill = Color("3b3e31")
	if id == _current_module():
		edge = CYAN
	if id == selected_module:
		fill = Color("4b4030")
		edge = GOLD
	elif id == _hover:
		fill = fill.lightened(0.15)
		edge = INK
	if minf(rect.size.x, rect.size.y) < 2:
		draw_circle(rect.get_center(), 1, edge)
		return
	draw_rect(Rect2(rect.position + Vector2(2, 3), rect.size), Color(0, 0, 0, 0.3))
	draw_rect(rect.grow(-0.7), fill)
	draw_rect(rect.grow(-0.7), edge, false, 1.6)
	if rect.size.x < 28 or rect.size.y < 18:
		return
	var font := ThemeDB.fallback_font
	var label := module_label(id)
	if _dock_number(module) > 0 and rect.size.x < 76:
		label = "Q%d" % _dock_number(module)
	draw_string(font, rect.position + Vector2(6, 16), label, HORIZONTAL_ALIGNMENT_LEFT,
		rect.size.x - 10, 12, INK)
	if rect.size.y > 44 and rect.size.x > 72:
		draw_string(font, rect.position + Vector2(6, 33), _text("client.port_info.sector", {"number": id}),
			HORIZONTAL_ALIGNMENT_LEFT, rect.size.x - 10, 10, Color("8ca9ba"))


func _draw_grid() -> void:
	var step := _scale_step() * _scale
	if step < 1:
		return
	var x := fposmod(_offset.x, step)
	while x < size.x:
		draw_line(Vector2(x, 0), Vector2(x, size.y), Color("102733"), 1)
		x += step
	var y := fposmod(_offset.y, step)
	while y < size.y:
		draw_line(Vector2(0, y), Vector2(size.x, y), Color("102733"), 1)
		y += step


func _draw_scale() -> void:
	var metres := _scale_step()
	var width := metres * _scale
	var at := Vector2(18, size.y - 20)
	draw_line(at, at + Vector2(width, 0), INK, 2, true)
	draw_line(at - Vector2(0, 4), at + Vector2(0, 4), INK, 2)
	draw_line(at + Vector2(width, -4), at + Vector2(width, 4), INK, 2)
	draw_string(ThemeDB.fallback_font, at - Vector2(0, 9), _text("client.port_info.metres", {"value": metres}),
		HORIZONTAL_ALIGNMENT_LEFT, -1, 11, INK)


func _scale_step() -> float:
	var base := pow(10, floor(log(90.0 / maxf(0.01, _scale)) / log(10)))
	return base * (5 if base * _scale < 25 else 2 if base * _scale < 50 else 1)


func _draw_caption(at: Vector2, label: String, color: Color) -> void:
	var font := ThemeDB.fallback_font
	var span := font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1, 12)
	var box := Rect2(at - Vector2(5, 15), span + Vector2(10, 8))
	draw_rect(box, BACK)
	draw_rect(box, Color(color, 0.5), false)
	draw_string(font, at, label, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, color)


func _is_lift(a: int, b: int) -> bool:
	var pair: Array = layout.get("lift", [])
	return pair.size() == 2 and ((a == int(pair[0]) and b == int(pair[1])) \
		or (b == int(pair[0]) and a == int(pair[1])))


func _is_transfer(a: int, b: int) -> bool:
	return _is_lift(a, b) or not _rect(_modules[a]).grow(0.01).intersects(_rect(_modules[b]))


func _dock_number(module: Dictionary) -> int:
	return int(module.dock_number) if module.get("dock_number") != null else 0


func _text(key: String, params: Dictionary = {}) -> String:
	return texts.text(key, params) if texts != null else ""
