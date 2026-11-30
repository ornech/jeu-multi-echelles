extends Control
## Copied from tools/panel_test for the cockpit of this mock-up.
## Throwaway trial: the screen of the display and what its pages share. Layout and
## colours after the MFDs of Orbiter (MIT licence, (c) 2000-2026 Martin
## Schweiger). The keys on both sides of the screen set what the page shows.

const FlightData := preload("res://mfd/flight_data.gd")
const BoardState := preload("res://mfd/board_state.gd")
const NavPage := preload("res://mfd/nav_page.gd")
const PropPage := preload("res://mfd/prop_page.gd")
const DataPage := preload("res://mfd/data_page.gd")
const CommPage := preload("res://mfd/comm_page.gd")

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
## Installed families offered.
const FAMILIES := ["DejaVu Sans Mono", "Liberation Mono", "Ubuntu Mono", "Noto Mono",
		"Courier 10 Pitch", "FreeMono"]

var data: FlightData
var vessel: Dictionary
var time_ms := 0.0
var message := ""
var page := "NAV"
## What the side keys set, page by page.
var view := 0
var map_zoom := 1.0
var show_vectors := true
var show_orbits := true
var acceleration_in_g := true
var thrust_in_kn := false
var masses_in_kg := false
var all_equipment := false
var brightness := 1.0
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
			# Sharp at any size of the screen in the cockpit.
			system.multichannel_signed_distance_field = true
			fonts.append([family, system])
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


## The side keys of the page shown, six on the left then six on the right:
## slot -> [label, lit, action]. A slot without entry is a blank key.
func keys() -> Dictionary:
	var found := {
		5: ["LUM\n−", false, _dim.bind(-0.15)],
		11: ["LUM\n+", false, _dim.bind(0.15)],
	}
	if not PAGES[page].SENSOR.is_empty():
		found[10] = ["PANNE\nCAPT.", state() != BoardState.FRESH,
				func() -> void: board.cycle(PAGES[page].SENSOR, time_ms)]
	match page:
		"NAV":
			for at in NavPage.VIEWS.size():
				found[at] = [["SYST", "TRAJ", "APPR"][at], view == at, _view.bind(at)]
			found[3] = ["ZOOM\n+", map_zoom > 1.0, _magnify.bind(1.5)]
			found[4] = ["ZOOM\n−", map_zoom < 1.0, _magnify.bind(1.0 / 1.5)]
			found[6] = ["VECT", show_vectors, _flip.bind("show_vectors")]
			found[7] = ["ORB", show_orbits, _flip.bind("show_orbits")]
		"PROP":
			found[0] = ["ACC\n" + ("g" if acceleration_in_g else "m/s²"), false,
					_flip.bind("acceleration_in_g")]
			found[1] = ["POUS\n" + ("kN" if thrust_in_kn else "%"), false,
					_flip.bind("thrust_in_kn")]
			found[9] = ["VRAIE\nVAL.", reveal, _flip.bind("reveal")]
		"DATA":
			found[0] = ["MASSE\n" + ("kg" if masses_in_kg else "t"), false,
					_flip.bind("masses_in_kg")]
			found[1] = ["ÉQUIP.\nLISTE", all_equipment, _flip.bind("all_equipment")]
	return found


func press(slot: int) -> void:
	var found := keys()
	if found.has(slot):
		(found[slot][2] as Callable).call()
		queue_redraw()


func _view(which: int) -> void:
	view = which
	map_zoom = 1.0


func _magnify(by: float) -> void:
	map_zoom = clampf(map_zoom * by, 1.0 / 1.5 ** 2, 1.5 ** 6)


func _flip(property: String) -> void:
	set(property, not get(property))


func _dim(by: float) -> void:
	brightness = clampf(brightness + by, 0.4, 1.0)
	self_modulate = Color(brightness, brightness, brightness)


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
