extends Control
## The plan board of a port (specs/noyau/visite-d-un-port.md): the whole port seen at once, its
## landmarks numbered, with the walker on it. The visit opens it with `show_plan`.

const PortPlan := preload("res://visit/port_plan.gd")
const Texts := preload("res://scripts/texts.gd")

const MARGIN := 24.0
const HEADER := 76.0
const LEGEND := 240.0
const LINE := 19.0
const WALKER := Color("5fe0f0")

var _texts := Texts.new()
var _plan: PortPlan
var _at := Vector2.ZERO


func show_plan(plan: PortPlan, at: Vector2) -> void:
	_plan = plan
	_at = at
	show()
	queue_redraw()


func close() -> void:
	_plan = null
	hide()


## Where a point of the port is drawn on the open plan.
func spot_of(point: Vector2) -> Vector2:
	var area := Rect2(MARGIN, HEADER, size.x - LEGEND - MARGIN * 3.0, size.y - HEADER - MARGIN)
	var scaled := minf(area.size.x / _plan.bounds.size.x, area.size.y / _plan.bounds.size.y)
	return area.get_center() + (point - _plan.bounds.get_center()) * scaled


func _draw() -> void:
	if _plan == null:
		return
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.05, 0.06, 0.08))
	_write(Vector2(MARGIN, 34.0), _texts.text("client.port_visit.plan_title",
			{"port": " · ".join(_plan.sign_lines)}), 22, _plan.style.accent)
	_write(Vector2(size.x - LEGEND - MARGIN, size.y - 10.0),
			_texts.text("client.port_visit.close"), 13, Color(1, 1, 1, 0.6))
	for room: Dictionary in _plan.rooms:
		var shape := _mapped(room.rect)
		var colour: Color = PortPlan.ROLE_COLOURS.get(room.role, Color.GRAY)
		draw_rect(shape, colour.darkened(0.45))
		draw_rect(shape, Color(_plan.style.walls, 0.6), false, 1.0)
	if _plan.ring.has_area():
		_name_zone(true, "client.port_visit.ring")
		_name_zone(false, "client.port_visit.hub")
	_draw_landmarks()
	_draw_walker()


## The numbers on the plan and their names beside it, one number for each kind of place.
func _draw_landmarks() -> void:
	var numbers := {}
	var roles := {}
	for module: Dictionary in _plan.modules:
		if not module.landmark:
			continue
		if not numbers.has(module.function):
			numbers[module.function] = numbers.size() + 1
			roles[module.function] = module.role
		var centre := spot_of(module.centre)
		draw_circle(centre, 8.0, Color(0.05, 0.06, 0.08, 0.85))
		var digits := str(numbers[module.function])
		var width := ThemeDB.fallback_font.get_string_size(digits, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x
		_write(centre + Vector2(-width * 0.5, 4.0), digits, 11, Color.WHITE)
	var at := Vector2(size.x - LEGEND - MARGIN, HEADER + LINE)
	for function: String in numbers:
		_legend(at, roles[function], "%2d  %s" % [numbers[function], function])
		at.y += LINE
	_legend(at, "berth", _texts.text("client.port_visit.berths"))


func _legend(at: Vector2, role: String, line: String) -> void:
	draw_rect(Rect2(at + Vector2(0.0, -10.0), Vector2(10.0, 10.0)),
			PortPlan.ROLE_COLOURS.get(role, Color.GRAY))
	_write(at + Vector2(18.0, 0.0), line, 14, Color(1, 1, 1, 0.85))


func _name_zone(ringed: bool, id: String) -> void:
	var zone := Rect2()
	for room: Dictionary in _plan.rooms:
		if _plan.on_ring((room.rect as Rect2).get_center()) == ringed:
			zone = room.rect if not zone.has_area() else zone.merge(room.rect)
	_write(spot_of(zone.position) + Vector2(0.0, -4.0), _texts.text(id), 16, _plan.style.accent)


## The walker and the words that point at them, on the side of the plan where there is room.
func _draw_walker() -> void:
	var here := spot_of(_at)
	draw_circle(here, 6.0, WALKER)
	draw_arc(here, 12.0, 0.0, TAU, 32, Color.WHITE, 2.0)
	var words := _texts.text("client.port_visit.here")
	var width := ThemeDB.fallback_font.get_string_size(words, HORIZONTAL_ALIGNMENT_LEFT, -1, 16).x
	var left := here.x > (size.x - LEGEND) * 0.5
	var plate := Rect2(here + Vector2(-width - 30.0 if left else 18.0, -13.0), Vector2(width + 12.0, 25.0))
	draw_rect(plate, Color(0.05, 0.06, 0.08, 0.92))
	draw_rect(plate, WALKER, false, 2.0)
	_write(plate.position + Vector2(6.0, 18.0), words, 16, WALKER)


func _write(at: Vector2, words: String, font_size: int, colour: Color) -> void:
	draw_string(ThemeDB.fallback_font, at, words, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, colour)


func _mapped(rect: Rect2) -> Rect2:
	var from := spot_of(rect.position)
	return Rect2(from, spot_of(rect.end) - from)
