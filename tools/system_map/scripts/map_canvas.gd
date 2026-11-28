extends Control
## Draws the view and turns mouse gestures into changes of the state.

signal changed

const Orbit := preload("res://scripts/orbit.gd")
const MapView := preload("res://scripts/map_view.gd")
const Listing := preload("res://scripts/listing.gd")

var state: RefCounted
var texts: RefCounted
var _pressed := false
var _dragged := false
var _press_point := Vector2.ZERO
## Orbit lines of the cached date, keyed by body and segment count.
var _lines := {}
var _lines_jd := 0.0


func _init(map_state: RefCounted, map_texts: RefCounted) -> void:
	state = map_state
	texts = map_texts
	clip_contents = true


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_LEFT:
			if event.pressed:
				_pressed = true
				_dragged = false
				_press_point = event.position
			else:
				if _pressed and not _dragged:
					state.click(event.position, event.shift_pressed, size)
					changed.emit()
				_pressed = false
		elif event.pressed and event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			state.zoom(1 if event.button_index == MOUSE_BUTTON_WHEEL_UP else -1)
			changed.emit()
	elif event is InputEventMouseMotion and _pressed:
		if event.position.distance_to(_press_point) > state.settings.camera.drag_threshold_px:
			_dragged = true
		if _dragged:
			state.rotate(event.relative.x, event.relative.y)
			changed.emit()


func _draw() -> void:
	var settings: Dictionary = state.settings
	draw_rect(Rect2(Vector2.ZERO, size), Color(settings.background_color))
	if _lines_jd != state.jd:
		_lines.clear()
		_lines_jd = state.jd
	for id in MapView.orbit_ids(state):
		var body: Dictionary = state.model.bodies[id]
		var count: int = MapView.segments(state, id)
		var key := "%s/%d" % [id, count]
		if not _lines.has(key):
			_lines[key] = Orbit.line(body.orbit, state.jd, count)
		var color := Color(settings.markers[body.type].color)
		color.a = settings.orbit_alpha
		for strip in MapView.orbit_strips(state, size, id, _lines[key]):
			draw_polyline(strip, color, 1.0)
	var markers: Array = MapView.markers(state, size)
	# Back to front, so that the front marker is drawn last.
	for index in range(markers.size() - 1, -1, -1):
		var marker: Dictionary = markers[index]
		_draw_marker(marker, Color(settings.markers[marker.type].color))
	for marker in markers:
		if marker.name_shown:
			var offset := Vector2(marker.diameter / 2.0 + 3.0, settings.name_size_px / 3.0)
			var label: String = marker.label if marker.has("label") \
					else Listing.display_name(state.model, texts, marker.id)
			draw_string(ThemeDB.fallback_font, marker.position + offset, label,
					HORIZONTAL_ALIGNMENT_LEFT, -1, int(settings.name_size_px),
					Color(settings.name_color))


## A square for a station, a triangle for a vessel, a disc for a body.
func _draw_marker(marker: Dictionary, color: Color) -> void:
	var radius: float = marker.diameter / 2.0
	var at: Vector2 = marker.position
	match marker.type:
		"station":
			draw_rect(Rect2(at - Vector2(radius, radius), Vector2.ONE * marker.diameter), color)
		"vessel":
			draw_colored_polygon(PackedVector2Array([at + Vector2(0, -radius),
					at + Vector2(radius, radius), at + Vector2(-radius, radius)]), color)
		_:
			draw_circle(at, radius, color)
