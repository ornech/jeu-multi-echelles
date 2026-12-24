extends Button
## The alarm lamp of the dashboard, between the MFDs: dark, steady amber for a caution, flashing red
## for a danger. A click silences the alarm.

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
	draw_rect(lens, colour)
	draw_rect(lens.grow(2.0), HOUSING, false, 2.0)
	draw_string(ThemeDB.fallback_font, Vector2(0.0, size.y / 2.0 + 4.0), _words,
			HORIZONTAL_ALIGNMENT_CENTER, size.x, mini(12, int(size.x / 6.0)),
			Color("140a06") if lit() else TEXT_OFF)
