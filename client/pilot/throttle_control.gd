extends Control
## A physical-style throttle lying on the dashboard: a rail, a moving handle and declared detents,
## each with its setting written under it.

signal level_chosen(target: String, value: String)

const InstrumentFont := preload("res://pilot/instrument_font.gd")
const INK := Color("b7c8d1")
const RIM := Color("7f9aab")

var target := ""
var levels: Array = []
var labels: Array[String] = []
var lever_position := 0.0
var dragging := false
## Times the size of the drawing, laid out for a window 900 pixels high.
var zoom := 1.0


## The labels say the settings of `new_levels`, in order.
func configure(new_target: String, new_levels: Array, words: Array[String]) -> void:
	target = new_target
	levels = new_levels
	labels = words
	lever_position = 0.0
	queue_redraw()


## The handle at the share of their ceiling the engines give, unless a hand holds it.
func follow(share: float) -> void:
	if dragging or is_equal_approx(lever_position, share):
		return
	lever_position = clampf(share, 0.0, 1.0)
	queue_redraw()


func _rail() -> Rect2:
	var margin := 34.0 * zoom
	return Rect2(margin, 16.0 * zoom, size.x - 2.0 * margin, 14.0 * zoom)


func _draw() -> void:
	var rail := _rail()
	draw_rect(rail, Color("0c1216"))
	draw_rect(rail, Color("55656f"), false, 1.5)
	if levels.is_empty():
		return
	var font := InstrumentFont.PANEL
	var height := roundi(16.0 * zoom)
	for index in levels.size():
		var x := rail.position.x + float(index) / maxf(float(levels.size() - 1), 1.0) * rail.size.x
		draw_line(Vector2(x, rail.position.y - 6.0 * zoom), Vector2(x, rail.end.y + 6.0 * zoom), RIM,
				2.0)
		var wide := font.get_string_size(labels[index], HORIZONTAL_ALIGNMENT_LEFT, -1, height).x
		draw_string(font, Vector2(clampf(x - wide / 2.0, 0.0, maxf(size.x - wide, 0.0)),
				rail.end.y + 28.0 * zoom), labels[index], HORIZONTAL_ALIGNMENT_LEFT, -1, height, INK)
	var knob := Rect2(rail.position.x + lever_position * rail.size.x - 11.0 * zoom,
			rail.get_center().y - 19.0 * zoom, 22.0 * zoom, 38.0 * zoom)
	# The handle: a knurled grip, a white line at its middle.
	draw_rect(knob.grow(2.0 * zoom), Color("050607"))
	draw_polygon(PackedVector2Array([knob.position, Vector2(knob.end.x, knob.position.y), knob.end,
			Vector2(knob.position.x, knob.end.y)]), PackedColorArray([Color("e0843a"), Color("c8641e"),
			Color("7c3a10"), Color("95481a")]))
	for at in 5:
		var x := knob.position.x + knob.size.x * (at + 0.5) / 5.0
		draw_line(Vector2(x, knob.position.y + 3.0 * zoom), Vector2(x, knob.end.y - 3.0 * zoom),
				Color("5e2b0b"), 1.4 * zoom)
	draw_line(Vector2(knob.get_center().x, knob.position.y), Vector2(knob.get_center().x, knob.end.y),
			Color("f0ede2"), 2.0 * zoom)


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		dragging = event.pressed
		if dragging:
			_follow(event.position.x)
		else:
			_emit_detent()
		accept_event()
	elif event is InputEventMouseMotion and dragging:
		_follow(event.position.x)
		accept_event()


func _follow(x: float) -> void:
	var rail := _rail()
	lever_position = clampf((x - rail.position.x) / maxf(rail.size.x, 1.0), 0.0, 1.0)
	queue_redraw()


func _emit_detent() -> void:
	if levels.is_empty():
		return
	var index := clampi(roundi(lever_position * float(levels.size() - 1)), 0, levels.size() - 1)
	lever_position = float(index) / maxf(float(levels.size() - 1), 1.0)
	queue_redraw()
	level_chosen.emit(target, str(levels[index].get("key", "")))
