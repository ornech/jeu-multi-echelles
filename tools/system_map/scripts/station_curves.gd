extends VBoxContainer
## Curves of the selected station over the whole history, with the mark of the
## displayed date.

const History := preload("res://scripts/history.gd")
const Loader := preload("res://scripts/history_loader.gd")

var state: RefCounted
var texts: RefCounted
## Station of the curves shown.
var station := Loader.NO_STATION
## One drawing by curve: {"curve", "title": Label, "area": Control}.
var drawings: Array = []


func _init(map_state: RefCounted, map_texts: RefCounted) -> void:
	state = map_state
	texts = map_texts


func refresh() -> void:
	var selected := History.selected_station(state)
	if selected != station:
		station = selected
		_build()
	for drawing in drawings:
		drawing.area.queue_redraw()


func _build() -> void:
	for child in get_children():
		remove_child(child)
		child.queue_free()
	drawings.clear()
	if station == Loader.NO_STATION:
		return
	for curve in History.curves(state.history, texts, station):
		var title := Label.new()
		title.text = curve.title
		title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		add_child(title)
		var area := Control.new()
		area.custom_minimum_size.y = state.settings.curves.height_px
		area.draw.connect(func() -> void: _draw_curve(area, curve))
		add_child(area)
		drawings.append({"curve": curve, "title": title, "area": area})


func _draw_curve(area: Control, curve: Dictionary) -> void:
	var settings: Dictionary = state.settings.curves
	var size := area.size
	area.draw_line(Vector2(0, size.y), Vector2(size.x, size.y), Color(settings.axis_color))
	var points := History.shape(curve, state.history.end_ms, size)
	if points.size() > 1:
		area.draw_polyline(points, Color(settings.line_color), settings.line_width_px)
	var across := History.mark(History.time_of(state, state.jd), state.history.end_ms, size.x)
	if across >= 0.0:
		area.draw_line(Vector2(across, 0), Vector2(across, size.y), Color(settings.mark_color))
