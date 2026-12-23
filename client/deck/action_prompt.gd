extends Control

## What the keys do here, shown beside the object concerned: one line per key, written "E : …".

const KeyCap := preload("res://deck/key_cap.gd")
const FONT_SIZE := 15
const LINE := 26.0
const PAD := Vector2(10.0, 5.0)
const TINT := Color("c8f0f4")
## Room left under the point shown, for the ring that marks it.
const LIFT := 40.0

var text := "":
	set(value):
		if text != value:
			text = value
			_measure()

var _key_line := RegEx.create_from_string("^(\\S{1,6}) : (.*)$")
var _lines: Array[Dictionary] = []


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Goes under the screen point `at`, or above it when there is no room, always inside `area`.
func place_beside(at: Vector2, area: Rect2) -> void:
	var corner := at + Vector2(-size.x * 0.5, LIFT)
	if corner.y + size.y > area.end.y:
		corner.y = at.y - LIFT - size.y
	position = corner.clamp(area.position, (area.end - size).max(area.position)).round()


func _measure() -> void:
	_lines = []
	var font := ThemeDB.fallback_font
	var widest := 0.0
	for line in text.split("\n", false):
		var found := _key_line.search(line)
		var entry := {"key": "", "label": line}
		if found != null:
			entry = {"key": found.get_string(1), "label": found.get_string(2)}
			widest = maxf(widest, KeyCap.width(font, FONT_SIZE, entry.key, entry.label))
		else:
			widest = maxf(widest,
					font.get_string_size(line, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_SIZE).x)
		_lines.append(entry)
	size = Vector2(widest, LINE * _lines.size()) + PAD * 2.0
	queue_redraw()


func _draw() -> void:
	if _lines.is_empty():
		return
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.02, 0.05, 0.08, 0.78))
	var font := ThemeDB.fallback_font
	for index in _lines.size():
		var at := PAD + Vector2(0.0, LINE * (index + 0.5))
		var line := _lines[index]
		if str(line.key).is_empty():
			draw_string(font, at + Vector2(0.0, FONT_SIZE * 0.36), line.label,
					HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_SIZE, TINT)
		else:
			KeyCap.paint(self, at, font, FONT_SIZE, line.key, line.label, TINT)
