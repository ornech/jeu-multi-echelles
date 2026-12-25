extends Button
## The alarm lamp of the dashboard: dark, steady amber for a caution, flashing red
## for a danger. A click silences the alarm.

const InstrumentFont := preload("res://pilot/instrument_font.gd")
const Alarms := preload("res://pilot/alarms.gd")
const RED := Color("ff4536")
const AMBER := Color("ffb000")
const OFF := Color("21100f")
const TEXT_OFF := Color("5a3330")
const HOUSING := Color("48545f")

## The level of alert shown, 0 to 3.
var level := 0
var _words := ""


func _init(texts: RefCounted) -> void:
	_words = texts.text("client.mfd.alarm")
	flat = true
	focus_mode = Control.FOCUS_NONE


func lit() -> bool:
	return level >= Alarms.CAUTION


func _process(_delta: float) -> void:
	if is_visible_in_tree():
		queue_redraw()


func _draw() -> void:
	var lens := Rect2(Vector2.ZERO, size).grow(-3.0)
	var colour := OFF
	if level == Alarms.CAUTION:
		colour = AMBER
	elif level == Alarms.DANGER:
		colour = RED if Time.get_ticks_msec() % 600 < 380 else RED.darkened(0.65)
	draw_rect(lens.grow(3.0), Color("050607"))
	draw_rect(lens.grow(2.0), HOUSING, false, 2.0)
	# A cap of ribbed plastic over the bulb.
	draw_polygon(PackedVector2Array([lens.position, Vector2(lens.end.x, lens.position.y), lens.end,
			Vector2(lens.position.x, lens.end.y)]), PackedColorArray([colour.lightened(0.14),
			colour.lightened(0.14), colour.darkened(0.28), colour.darkened(0.28)]))
	for at in range(1, 9):
		var x := lens.position.x + lens.size.x * at / 9.0
		draw_line(Vector2(x, lens.position.y), Vector2(x, lens.end.y), Color(colour.darkened(0.5), 0.35))
	draw_string(InstrumentFont.PANEL, Vector2(0.0, size.y / 2.0 + size.x / 16.0), _words,
			HORIZONTAL_ALIGNMENT_CENTER, size.x, maxi(int(size.x / 5.6), 1),
			Color("140a06") if lit() else TEXT_OFF)
