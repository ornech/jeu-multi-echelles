extends Control
## The alert strip at the top of an MFD, on every page (specs/noyau/radar-mfd.md, 3.5): cells with
## the name of a parameter above its value, in the colour of the level. A click silences the alarm.
## When nothing presses, it tells what the game has to tell.

signal silence_asked
signal surrender_asked

const Alarms := preload("res://pilot/alarms.gd")
const InstrumentFont := preload("res://pilot/instrument_font.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")
const DARK := Color("0b1114")
const EDGE := Color("2c3a45")
const CALM := Color("8aa9a1")
const COLOURS: Array[Color] = [Color("8ff0c8"), Color("8ff0c8"), Color("ffb000"), Color("ff4536")]
const LETTERS := Color("140a06")
## The drawing is laid out for this height, in the units of the MFD screen, then scaled to the strip.
const HEIGHT := 66.0
const GAP := 14.0
const MARGIN := 10.0
## The characters of the names and of the values: the sizes of the pages.
const NAME := 25
const VALUE := 28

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
	font = InstrumentFont.SCREEN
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
	_notice.add_theme_font_override("font", font)
	_notice.position = Vector2(MARGIN, 0.0) * zoom
	_notice.size = size - Vector2(2.0 * MARGIN, 0.0) * zoom
	_notice.add_theme_font_size_override("font_size", maxi(roundi(NAME * zoom), 1))
	surrender.add_theme_font_size_override("font_size", maxi(roundi(NAME * zoom), 1))
	surrender.size = Vector2(150.0, HEIGHT - 10.0) * zoom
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
	var shown := held(size.x / zoom - 2.0 * MARGIN
			- (surrender.size.x / zoom if surrender.visible else 0.0))
	var width := -GAP
	for cell: Array in shown:
		width += _width(cell) + GAP
	draw_set_transform(Vector2((size.x / zoom - width) / 2.0 if bare else MARGIN, 0.0) * zoom, 0.0,
			Vector2(zoom, zoom))
	var x := 0.0
	for cell: Array in shown:
		_write(Vector2(x, 26.0), cell[0], NAME, Color(ink, 0.85))
		_write(Vector2(x, 57.0), cell[1], VALUE, ink)
		x += _width(cell) + GAP


## The cells that hold in `room`: the first ones, and the key that silences the alarm.
func held(room: float) -> Array:
	var found := cells + ([[texts.text("client.alert.name.sound"), "K"]] if sounding else [])
	while found.size() > 1:
		var width := -GAP
		for cell: Array in found:
			width += _width(cell) + GAP
		if width <= room:
			break
		found.remove_at(cells.size() - 1 if sounding and found.size() == cells.size() + 1
				and cells.size() > 1 else found.size() - 1)
	return found


func _write(at: Vector2, words: String, height: int, colour: Color) -> void:
	if bare:
		draw_string_outline(font, at, words, HORIZONTAL_ALIGNMENT_LEFT, -1, height, 8,
				Color(0.02, 0.03, 0.04, 0.75))
	draw_string(font, at, words, HORIZONTAL_ALIGNMENT_LEFT, -1, height, colour,
			TextServer.JUSTIFICATION_NONE, TextServer.DIRECTION_AUTO, TextServer.ORIENTATION_HORIZONTAL,
			_zoom())


func _width(cell: Array) -> float:
	return maxf(font.get_string_size(cell[0], HORIZONTAL_ALIGNMENT_LEFT, -1, NAME).x,
			font.get_string_size(cell[1], HORIZONTAL_ALIGNMENT_LEFT, -1, VALUE).x)
