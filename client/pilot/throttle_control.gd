extends Control
## A physical-style throttle: a rail, a moving handle and declared detents.

signal level_chosen(target: String, value: String)

var target := ""
var levels: Array = []
var lever_position := 0.0
var dragging := false


func configure(new_target: String, new_levels: Array) -> void:
	target = new_target
	levels = new_levels
	lever_position = 0.0
	custom_minimum_size = Vector2(170, 300)
	queue_redraw()


func _draw() -> void:
	var rail := Rect2(48, 24, 28, size.y - 48)
	draw_rect(rail, Color("#26343c"), true)
	draw_rect(rail, Color("#8aa0ad"), false, 2.0)
	if levels.is_empty():
		return
	for index in levels.size():
		var at := float(index) / maxf(float(levels.size() - 1), 1.0)
		var y := rail.end.y - at * rail.size.y
		draw_line(Vector2(36, y), Vector2(88, y), Color("#7f9aab"), 2.0)
		draw_multiline_string(ThemeDB.fallback_font, Vector2(98, y + 5),
				str(levels[index].get("label", levels[index].get("key", ""))).to_upper(),
				HORIZONTAL_ALIGNMENT_LEFT, size.x - 98.0, 13, 2, Color("#b7c8d1"))
	var knob_y := rail.end.y - lever_position * rail.size.y
	draw_circle(Vector2(62, knob_y), 15.0, Color("#d7a84c"))
	draw_circle(Vector2(62, knob_y), 15.0, Color("#f1d78d"), false, 2.0)


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		dragging = event.pressed
		if dragging:
			_set_from_y(event.position.y)
		else:
			_emit_detent()
		accept_event()
	elif event is InputEventMouseMotion and dragging:
		_set_from_y(event.position.y)
		accept_event()


func _set_from_y(y: float) -> void:
	lever_position = clampf(1.0 - (y - 24.0) / maxf(size.y - 48.0, 1.0), 0.0, 1.0)
	queue_redraw()


func _emit_detent() -> void:
	if levels.is_empty():
		return
	var index := clampi(roundi(lever_position * float(levels.size() - 1)), 0, levels.size() - 1)
	lever_position = float(index) / maxf(float(levels.size() - 1), 1.0)
	queue_redraw()
	level_chosen.emit(target, str(levels[index].get("key", "")))
