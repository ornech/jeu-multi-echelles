extends Control
## Draws the view and turns mouse gestures into changes of the state.

signal changed

const SCALE_KEYS := {"au": "format.scale_au", "km": "format.scale_km"}

const Orbit := preload("res://scripts/orbit.gd")
const MapView := preload("res://scripts/map_view.gd")
const Listing := preload("res://scripts/listing.gd")
const Distances := preload("res://scripts/distances.gd")
const DiscLayer := preload("res://scripts/disc_layer.gd")

var state: RefCounted
var texts: RefCounted
var _pressed := false
var _dragged := false
var _press_point := Vector2.ZERO
## Orbit lines of the cached date by body: [segment count, points].
var _lines := {}
var _lines_jd := 0.0
## Markers of the last drawing, front first.
var _markers: Array = []
## Above the orbit lines: the discs, then the symbols, names and scale bar.
var _discs: DiscLayer
var _overlay: Control


## Where the name of a marker starts: past its displayed diameter, not its symbol.
static func label_offset(settings: Dictionary, diameter: float) -> Vector2:
	return Vector2(diameter / 2.0 + 3.0, settings.name_size_px / 3.0)


func _init(map_state: RefCounted, map_texts: RefCounted) -> void:
	state = map_state
	texts = map_texts
	clip_contents = true
	_discs = DiscLayer.new(map_state)
	_overlay = Control.new()
	_overlay.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_overlay.draw.connect(_draw_overlay)
	for layer in [_discs, _overlay]:
		layer.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		add_child(layer)


## Bodies currently drawn as discs.
func disc_count() -> int:
	return _discs.get_children().filter(
			func(node: Node) -> bool: return node.visible).size()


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
	for id in MapView.orbit_ids(state, size):
		var body: Dictionary = state.model.bodies[id]
		var count: int = MapView.segments(state, id, size)
		if not _lines.has(id) or _lines[id][0] != count:
			_lines[id] = [count, Orbit.line(body.orbit, state.jd, count)]
		var color := Color(settings.markers[body.type].color)
		color.a = settings.orbit_alpha
		for strip in MapView.orbit_strips(state, size, id, _lines[id][1]):
			draw_polyline(strip, color, 1.0)
	var track: Dictionary = settings.track
	for found in MapView.tracks(state, size):
		for part in [["travelled", track.travelled_color], ["remaining", track.remaining_color]]:
			for strip in found[part[0]]:
				draw_polyline(strip, Color(part[1]), track.width_px)
	_markers = MapView.markers(state, size)
	# Nodes are not changed while this one is drawing.
	_discs.show_markers.call_deferred(_markers)
	_overlay.queue_redraw()


## Symbols, back to front so that the front one is drawn last, names and scale.
func _draw_overlay() -> void:
	var settings: Dictionary = state.settings
	for index in range(_markers.size() - 1, -1, -1):
		var marker: Dictionary = _markers[index]
		if DiscLayer.is_body_disc(state, marker):
			continue
		_draw_marker(marker, Color(settings.markers[marker.type].color))
	for marker in _markers:
		if marker.name_shown:
			var offset := label_offset(settings, marker.diameter)
			var label: String
			if marker.has("label_key"):
				var args: Dictionary = marker.label_args.duplicate()
				if args.has("body"):
					args.body = Listing.display_name(state.model, texts, args.body)
				label = texts.text(marker.label_key, args)
			elif marker.has("label"):
				label = marker.label
			else:
				label = Listing.display_name(state.model, texts, marker.id)
			_overlay.draw_string(ThemeDB.fallback_font, marker.position + offset, label,
					HORIZONTAL_ALIGNMENT_LEFT, -1, int(settings.name_size_px),
					Color(settings.name_color))
	_draw_scale_bar()


func scale_text(bar: Dictionary) -> String:
	return texts.text(SCALE_KEYS[bar.unit], {
		"value": Distances.grouped(bar.value),
		"body": state.centre_name(texts),
	})


func _draw_scale_bar() -> void:
	# A view not yet laid out has no scale.
	if size.y <= 0.0:
		return
	var settings: Dictionary = state.settings
	var bar: Dictionary = MapView.scale_bar(state, size)
	var margin: float = settings.scale_bar.margin_px
	var tick: float = settings.scale_bar.tick_px
	var from := Vector2(margin, size.y - margin)
	var to := from + Vector2(bar.pixels, 0)
	var color := Color(settings.name_color)
	_overlay.draw_line(from, to, color, 2.0)
	for end in [from, to]:
		_overlay.draw_line(end - Vector2(0, tick / 2.0), end + Vector2(0, tick / 2.0), color, 2.0)
	_overlay.draw_string(ThemeDB.fallback_font, from - Vector2(0, tick), scale_text(bar),
			HORIZONTAL_ALIGNMENT_LEFT, -1, int(settings.name_size_px), color)


## A square for a station, a triangle for a vessel, a disc for a body.
func _draw_marker(marker: Dictionary, color: Color) -> void:
	var radius: float = marker.diameter / 2.0
	var at: Vector2 = marker.position
	match marker.type:
		"station":
			_overlay.draw_rect(Rect2(at - Vector2(radius, radius), Vector2.ONE * marker.diameter), color)
		"vessel":
			_overlay.draw_colored_polygon(PackedVector2Array([at + Vector2(0, -radius),
					at + Vector2(radius, radius), at + Vector2(-radius, radius)]), color)
		_:
			_overlay.draw_circle(at, radius, color)
