extends Control
## Third study: spacecraft navigation using the visual grammar of professional
## glass-cockpit avionics: map symbology, data bands, and bezel soft keys.

const DESIGN := Vector2(1280.0, 800.0)
const BG := Color8(2, 5, 9)
const WHITE := Color8(230, 235, 237)
const LABEL := Color8(157, 174, 183)
const DIM := Color8(88, 105, 115)
const GRID := Color8(34, 49, 59)
const CYAN := Color8(74, 197, 221)
const MAGENTA := Color8(222, 91, 207)
const GREEN := Color8(112, 209, 160)
const AMBER := Color8(246, 190, 72)

var font: Font


func _ready() -> void:
	font = ThemeDB.fallback_font
	DisplayServer.window_set_size(Vector2i(1280, 800))
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BG)
	var s: float = minf(size.x / DESIGN.x, size.y / DESIGN.y)
	draw_set_transform((size - DESIGN * s) * 0.5, 0.0, Vector2.ONE * s)

	_header()
	_navigation_map()
	_data_strip()
	_flight_plan()
	_soft_keys()

	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _header() -> void:
	# Repeated title, source, and time fields follow an avionics display hierarchy.
	_text(34, 40, "MFD 1", WHITE, 18)
	_text(128, 40, "NAV", MAGENTA, 18)
	_text(232, 40, "MARS TRANSFER", WHITE, 18)
	_text(232, 67, "INERTIAL / MARS-CENTERED", LABEL, 14)
	_text(776, 40, "T+ 018:42:16", WHITE, 18)
	_text(776, 67, "UTC 18:42:16", LABEL, 14)
	_text(1048, 40, "DATALINK", LABEL, 13)
	_text(1048, 66, "DELAY 18 s", AMBER, 16)
	draw_line(Vector2(30, 84), Vector2(1250, 84), DIM, 1.0)

	# Top readouts in bordered digital windows, as on a primary navigation display.
	_value_window(Rect2(34, 96, 186, 65), "TRK", "084°", CYAN)
	_value_window(Rect2(228, 96, 186, 65), "GS", "1.42 km/s", WHITE)
	_value_window(Rect2(422, 96, 186, 65), "RANGE", "3.84 Mkm", WHITE)
	_value_window(Rect2(616, 96, 186, 65), "CLOSURE", "−1.42 km/s", CYAN)
	_value_window(Rect2(810, 96, 186, 65), "TGT ETA", "06 d 14 h", WHITE)
	_value_window(Rect2(1004, 96, 242, 65), "NAV SOL", "VALID  /  1σ 820 km", GREEN)


func _navigation_map() -> void:
	var map := Rect2(34, 176, 884, 490)
	draw_rect(map, BG)
	draw_rect(map, DIM, false, 1.0)
	_text(50, 201, "MAP  /  RELATIVE MOTION", LABEL, 14)
	_text(746, 201, "RANGE  5.0 Mkm", LABEL, 14)
	draw_line(Vector2(48, 212), Vector2(904, 212), GRID, 1.0)

	var plot := Rect2(74, 226, 814, 398)
	# Range rings and heading ticks are recognizable nav-map instruments.
	var own := Vector2(420, 420)
	for radius in [72.0, 144.0, 216.0, 288.0]:
		draw_arc(own, radius, 0.0, TAU, 120, Color(GRID, 0.85), 1.0, true)
	for degree in range(0, 360, 10):
		var angle := deg_to_rad(float(degree) - 90.0)
		var inner := own + Vector2.from_angle(angle) * 294.0
		var outer := own + Vector2.from_angle(angle) * (302.0 if degree % 30 == 0 else 298.0)
		draw_line(inner, outer, LABEL if degree % 30 == 0 else DIM, 1.0)
	for i in range(1, 5):
		var x: float = plot.position.x + plot.size.x * i / 5.0
		draw_line(Vector2(x, plot.position.y), Vector2(x, plot.end.y), Color(GRID, 0.35), 1.0)
	_text(404, 243, "N", WHITE, 13)
	_text(720, 411, "E", LABEL, 12)
	_text(413, 607, "S", LABEL, 12)
	_text(104, 411, "W", LABEL, 12)

	# Mars and the active flight-plan leg use conventional map symbology.
	draw_arc(Vector2(563, 382), 48, 0.0, TAU, 80, Color(AMBER, 0.85), 1.5, true)
	draw_circle(Vector2(563, 382), 5, AMBER)
	_text(579, 386, "MARS", AMBER, 14)
	var leg := PackedVector2Array([
		Vector2(420, 420), Vector2(458, 407), Vector2(498, 394), Vector2(535, 384),
		Vector2(574, 376), Vector2(612, 368), Vector2(650, 360), Vector2(688, 353),
		Vector2(727, 347), Vector2(766, 341), Vector2(805, 338),
	])
	draw_polyline(leg, MAGENTA, 2.0, true)
	for index in [3, 7]:
		var fix: Vector2 = leg[index]
		draw_rect(Rect2(fix - Vector2(3, 3), Vector2(6, 6)), MAGENTA)
	_draw_ownship(own, CYAN)
	_draw_target(Vector2(805, 338), WHITE)
	_text(672, 319, "PHOBOS", WHITE, 14)
	_text(178, 469, "RELATIVE TRACK", CYAN, 13)
	_text(50, 649, "RANGE RINGS  1.0 Mkm", LABEL, 13)

	# Scale bar and active leg convention.
	draw_line(Vector2(671, 645), Vector2(791, 645), WHITE, 1.5)
	draw_line(Vector2(671, 639), Vector2(671, 651), WHITE, 1.5)
	draw_line(Vector2(791, 639), Vector2(791, 651), WHITE, 1.5)
	_text(803, 650, "1.0 Mkm", WHITE, 13)


func _data_strip() -> void:
	# Unboxed, right-aligned data columns keep the map dominant and the values legible.
	draw_line(Vector2(936, 176), Vector2(936, 666), DIM, 1.0)
	_text(958, 201, "RENDEZ-VOUS", LABEL, 14)
	draw_line(Vector2(954, 212), Vector2(1246, 212), GRID, 1.0)
	_big_field(958, 261, "DISTANCE", "3.84 Mkm", WHITE)
	_big_field(958, 328, "CLOSING", "−1.42 km/s", CYAN)
	_big_field(958, 395, "CPA", "06 d 14 h", WHITE)
	draw_line(Vector2(954, 418), Vector2(1246, 418), GRID, 1.0)
	_text(958, 446, "SOLUTION QUALITY", LABEL, 14)
	_text(958, 477, "POSITION", WHITE, 15)
	_text(1208, 477, "± 820 km", GREEN, 16)
	_text(958, 511, "VELOCITY", WHITE, 15)
	_text(1208, 511, "± 12 m/s", GREEN, 16)
	_text(958, 555, "SOURCES", LABEL, 13)
	_text(958, 582, "RADIO  /  OPTICAL", WHITE, 15)
	_text(958, 624, "LAST UPDATE  18:41:58", AMBER, 13)


func _flight_plan() -> void:
	draw_line(Vector2(30, 681), Vector2(1250, 681), DIM, 1.0)
	_text(34, 705, "ACTIVE LEG", LABEL, 13)
	_text(34, 733, "PHOBOS INTERCEPT", WHITE, 18)
	_text(370, 705, "TIG", LABEL, 13)
	_text(370, 733, "02:14:30", WHITE, 18)
	_text(560, 705, "MIDCOURSE", LABEL, 13)
	_text(560, 733, "03 d 08 h", WHITE, 18)
	_text(780, 705, "ARRIVAL WINDOW", LABEL, 13)
	_text(780, 733, "06 d 14 h – 06 d 19 h", WHITE, 18)
	_text(1110, 705, "PLAN", LABEL, 13)
	_text(1110, 733, "ACTIVE", GREEN, 18)


func _soft_keys() -> void:
	# Captions align with physical bezel keys beneath a glass display.
	draw_line(Vector2(30, 751), Vector2(1250, 751), GRID, 1.0)
	var labels := ["MAP", "PLAN", "DATA", "SENSORS", "RANGE −", "RANGE +"]
	for i in labels.size():
		var x: float = 44.0 + i * 150.0
		var color: Color = MAGENTA if i == 0 else LABEL
		_text(x, 779, labels[i], color, 14)
		if i > 0:
			draw_line(Vector2(x - 18, 760), Vector2(x - 18, 786), GRID, 1.0)
	_text(1125, 779, "MFD 1 / 2", LABEL, 13)


func _value_window(area: Rect2, title: String, value: String, color: Color) -> void:
	draw_rect(area, BG)
	draw_rect(area, DIM, false, 1.0)
	_text(area.position.x + 10, area.position.y + 20, title, LABEL, 12)
	_text(area.position.x + 10, area.position.y + 51, value, color, 19)


func _big_field(x: float, y: float, label: String, value: String, color: Color) -> void:
	_text(x, y, label, LABEL, 13)
	_text(x, y + 35, value, color, 24)


func _draw_ownship(at: Vector2, color: Color) -> void:
	var symbol := PackedVector2Array([
		at + Vector2(0, -12), at + Vector2(8, 9), at, at + Vector2(-8, 9),
	])
	draw_colored_polygon(symbol, color)


func _draw_target(at: Vector2, color: Color) -> void:
	draw_arc(at, 10, 0.0, TAU, 32, color, 1.5, true)
	draw_line(at + Vector2(-15, 0), at + Vector2(15, 0), color, 1.0)
	draw_line(at + Vector2(0, -15), at + Vector2(0, 15), color, 1.0)


func _text(x: float, y: float, content: String, color: Color, font_size: int) -> void:
	draw_string(font, Vector2(x, y), content, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
