extends Control
## Throwaway trial: the screen of the display and what its pages share. Layout and
## colours after the MFDs of Orbiter (MIT licence, (c) 2000-2026 Martin
## Schweiger). Right click changes what the sensor of the page gives,
## left click on the navigation map its view.

const FlightData := preload("res://scripts/flight_data.gd")
const BoardState := preload("res://scripts/board_state.gd")
const NavPage := preload("res://scripts/nav_page.gd")
const PropPage := preload("res://scripts/prop_page.gd")
const DataPage := preload("res://scripts/data_page.gd")
const CommPage := preload("res://scripts/comm_page.gd")

## Pages in the order of their buttons. A page has a SENSOR ("" without one) and
## paint(screen); with a sensor, DOUBT_AREA is what it measures on the page.
const PAGES := {"NAV": NavPage, "PROP": PropPage, "DATA": DataPage, "COMM": CommPage}
## Side of the screen in drawing units; the control scales it.
const SIDE := 600.0
const LINE := 18.0
const FONT_SIZE := 14
const SMALL_SIZE := 11
const GREEN := Color8(0, 255, 0)
const GREEN_DIM := Color8(0, 128, 0)
const YELLOW := Color8(255, 255, 0)
const GREY := Color8(224, 224, 224)
const GREY_DIM := Color8(144, 144, 144)
const RED := Color8(255, 96, 96)
const AMBER := Color8(255, 176, 0)
const FADED := Color8(95, 95, 95)
## Installed families offered, then every font file of res://fonts.
const FAMILIES := ["DejaVu Sans Mono", "Liberation Mono", "Ubuntu Mono", "Noto Mono",
		"Courier 10 Pitch", "FreeMono"]
const FONT_FOLDER := "res://fonts"

var data: FlightData
var vessel: Dictionary
var time_ms := 0.0
var message := ""
var page := "NAV"
## View of the navigation map.
var view := 0
var board := BoardState.new()
## Design aid: writes the value of the engine beside a value no longer received.
var reveal := false
## [name, Font] in the order of the button.
var fonts: Array = []
var font_at := 0
var font: Font


func _init() -> void:
	var installed := OS.get_system_fonts()
	for family in FAMILIES:
		if family in installed:
			var system := SystemFont.new()
			system.font_names = PackedStringArray([family])
			fonts.append([family, system])
	for file in DirAccess.get_files_at(FONT_FOLDER):
		if file.get_extension().to_lower() in ["ttf", "otf"]:
			var loaded := FontFile.new()
			if loaded.load_dynamic_font(FONT_FOLDER.path_join(file)) == OK:
				fonts.push_front([file.get_basename(), loaded])
	if fonts.is_empty():
		fonts.append(["police par défaut", ThemeDB.fallback_font])
	font = fonts[0][1]


func next_font() -> void:
	font_at = (font_at + 1) % fonts.size()
	font = fonts[font_at][1]


func _draw() -> void:
	draw_set_transform(_origin(), 0.0, Vector2(_scale(), _scale()))
	draw_rect(Rect2(0, 0, SIDE, SIDE), Color.BLACK)
	if not message.is_empty():
		var rows := message.split("\n")
		for row in rows.size():
			text(10, 40 + row * LINE, rows[row], RED)
		return
	text(8, 18, "%s : %s" % [page, vessel.nom], GREY)
	text(330, 18, data.date_text(time_ms), GREY)
	_draw_alert()
	if state() == BoardState.DOUBTFUL:
		hatch(PAGES[page].DOUBT_AREA, Color(AMBER, 0.2))
	PAGES[page].paint(self)
	text(330, SIDE - 8, "police : %s" % fonts[font_at][0], GREY_DIM)


func _gui_input(event: InputEvent) -> void:
	var sensor: String = PAGES[page].SENSOR
	if event is InputEventMouseButton and event.pressed \
			and event.button_index == MOUSE_BUTTON_RIGHT and not sensor.is_empty():
		board.cycle(sensor, time_ms)
		queue_redraw()
	elif event is InputEventMouseButton and event.pressed \
			and event.button_index == MOUSE_BUTTON_LEFT and page == "NAV" \
			and NavPage.MAP.has_point((event.position - _origin()) / _scale()):
		next_view()


func next_view() -> void:
	view = (view + 1) % NavPage.VIEWS.size()
	queue_redraw()


## State of the sensor of the page.
func state() -> int:
	return board.state_of(PAGES[page].SENSOR)


## The time of what the page shows: the last reception once its sensor is lost.
func shown_ms() -> int:
	return board.received_ms(PAGES[page].SENSOR, time_ms)


## A colour as the state of the sensor lets it show.
func tone(colour: Color) -> Color:
	return FADED * Color(1, 1, 1, colour.a) if state() == BoardState.LOST else colour


## True when the value of the engine must be written beside the shown one.
func revealing() -> bool:
	return reveal and state() == BoardState.LOST


func text(x: float, y: float, content: String, colour: Color, size := FONT_SIZE) -> void:
	draw_string(font, Vector2(x, y), content, HORIZONTAL_ALIGNMENT_LEFT, -1, size, colour)


## A titled list of [label, value]; live holds the same rows as the engine knows
## them. Rows marked fixed keep their colour whatever the sensor gives.
func column(x: float, y: float, title: String, colour: Color, rows: Array, live := [],
		fixed := false) -> void:
	var shade := colour if fixed else tone(colour)
	text(x, y, title, shade)
	for at in rows.size():
		y += LINE + 4.0
		text(x, y, rows[at][0], shade.darkened(0.3))
		text(x + 108.0, y, rows[at][1], shade)
		if revealing() and not live.is_empty() and live[at][1] != rows[at][1]:
			draw_string(font, Vector2(x + 108.0, y), live[at][1],
					HORIZONTAL_ALIGNMENT_RIGHT, 176.0, SMALL_SIZE, RED)


func hatch(area: Rect2, colour: Color) -> void:
	var step := 10.0
	var offset := step
	while offset < area.size.x + area.size.y:
		var low := Vector2(minf(offset, area.size.x), maxf(offset - area.size.x, 0.0))
		var high := Vector2(maxf(offset - area.size.y, 0.0), minf(offset, area.size.y))
		draw_line(area.position + low, area.position + high, colour, 1.0)
		offset += step


## The sensor of the page, then the most serious alert of the ship.
func _draw_alert() -> void:
	var sensor: String = PAGES[page].SENSOR
	if state() == BoardState.DOUBTFUL:
		text(500, 38, "DOUTEUX", AMBER)
	elif state() == BoardState.LOST:
		text(470, 38, "vu à %s" % data.date_text(board.lost_at[sensor]).substr(11), AMBER)
	var found := board.alerts(vessel, int(time_ms))
	if found.is_empty():
		return
	var names := {BoardState.ALARM: ["ALARME", RED],
			BoardState.CAUTION: ["PRÉCAUTION", AMBER],
			BoardState.ADVISORY: ["INFORMATION", GREY]}
	var level: Array = names[found[0][0]]
	var more := "" if found.size() == 1 else "  (+%d)" % (found.size() - 1)
	text(8, 56, "%s  %s%s" % [level[0], found[0][1], more], level[1])


func _scale() -> float:
	return minf(size.x, size.y) / SIDE


func _origin() -> Vector2:
	return (size - Vector2(SIDE, SIDE) * _scale()) / 2.0
