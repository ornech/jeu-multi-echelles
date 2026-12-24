extends Control
## The alert strip at the top of an MFD, on every page (specs/noyau/radar-mfd.md, 3.5): cells with
## the name of a parameter above its value, in the colour of the level. A click silences the alarm.
## When nothing presses, it tells what the game has to tell.

signal silence_asked
signal surrender_asked

const Alarms := preload("res://pilot/alarms.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")
const DARK := Color("0b1114")
const EDGE := Color("2c3a45")
const CALM := Color("5f7f78")
const COLOURS: Array[Color] = [Color("8ff0c8"), Color("8ff0c8"), Color("ffb000"), Color("ff4536")]
const LETTERS := Color("140a06")
## The drawing is laid out for this height, then scaled to the strip.
const HEIGHT := 40.0
const GAP := 18.0

var texts: RefCounted
var font: Font
## Drawn straight on the view, for the gunner: no plate and no key.
var bare := false
## What `Annunciator.read` gave, and whether the alarm sounds.
var level := 0
var cells: Array = []
var sounding := false
var surrender: Button
var _notice := Label.new()


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	font = ThemeDB.fallback_font
	clip_contents = true
	_notice.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_notice.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_notice.add_theme_color_override("font_color", Color("e8c070"))
	_notice.add_theme_constant_override("line_spacing", 0)
	add_child(_notice)
	surrender = PanelButton.make(self, "", surrender_asked.emit)
	surrender.hide()
	resized.connect(_lay_out)


## Shows `said`, or `notice` when there is one; `yielding`: the text of the key that gives up, empty
## when nothing can be given up.
func tell(said: Dictionary, sounds: bool, notice := "", yielding := "") -> void:
	level = said.level if notice == "" else 0
	cells = said.cells if notice == "" else []
	sounding = sounds and notice == ""
	_notice.text = notice
	surrender.text = yielding
	surrender.visible = yielding != "" and not bare
	mouse_filter = Control.MOUSE_FILTER_IGNORE if bare else Control.MOUSE_FILTER_STOP
	_lay_out()
	queue_redraw()


func _lay_out() -> void:
	var zoom := _zoom()
	_notice.position = Vector2(8.0, 0.0) * zoom
	_notice.size = size - Vector2(16.0, 0.0) * zoom
	_notice.add_theme_font_size_override("font_size", maxi(roundi(11.0 * zoom), 1))
	surrender.add_theme_font_size_override("font_size", maxi(roundi(12.0 * zoom), 1))
	surrender.size = Vector2(82.0, HEIGHT - 10.0) * zoom
	surrender.position = Vector2(size.x - surrender.size.x - 5.0 * zoom, 5.0 * zoom)


func _zoom() -> float:
	return maxf(size.y, 1.0) / HEIGHT


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed \
			and event.button_index == MOUSE_BUTTON_LEFT:
		silence_asked.emit()
		accept_event()


## A caution is letters on steady amber, a danger on a red that flashes.
func _draw() -> void:
	var filled := level >= Alarms.CAUTION and not bare
	var plate := DARK
	if filled:
		plate = COLOURS[level]
		if level == Alarms.DANGER and Time.get_ticks_msec() % 600 >= 380:
			plate = plate.darkened(0.45)
	if not bare:
		draw_rect(Rect2(Vector2.ZERO, size), plate)
		draw_line(Vector2(0.0, size.y), size, EDGE, 2.0)
	var zoom := _zoom()
	var ink := LETTERS if filled else CALM if level == 0 else COLOURS[level]
	var shown := cells + ([[texts.text("client.alert.name.sound"), "K"]] if sounding else [])
	var width := -GAP
	for cell: Array in shown:
		width += _width(cell) + GAP
	draw_set_transform(Vector2((size.x / zoom - width) / 2.0 if bare else 8.0, 0.0) * zoom, 0.0,
			Vector2(zoom, zoom))
	var x := 0.0
	for cell: Array in shown:
		_write(Vector2(x, 13.0), cell[0], 10, Color(ink, 0.85))
		_write(Vector2(x, 32.0), cell[1], 17, ink)
		x += _width(cell) + GAP


func _write(at: Vector2, words: String, height: int, colour: Color) -> void:
	if bare:
		draw_string_outline(font, at, words, HORIZONTAL_ALIGNMENT_LEFT, -1, height, 5,
				Color(0.02, 0.03, 0.04, 0.75))
	draw_string(font, at, words, HORIZONTAL_ALIGNMENT_LEFT, -1, height, colour)


func _width(cell: Array) -> float:
	return maxf(font.get_string_size(cell[0], HORIZONTAL_ALIGNMENT_LEFT, -1, 10).x,
			font.get_string_size(cell[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 17).x)
