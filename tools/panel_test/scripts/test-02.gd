extends Control
## Second graphic study: readable, professional flight-deck display inspired by
## modern civil avionics. Static sample data; separate from the panel prototype.

const DESIGN_SIZE := Vector2(1280.0, 800.0)
const BG := Color8(5, 8, 12)
const SCREEN := Color8(7, 12, 17)
const WHITE := Color8(222, 230, 232)
const MUTED := Color8(142, 158, 166)
const GRID := Color8(38, 52, 62)
const CYAN := Color8(86, 190, 210)
const MAGENTA := Color8(203, 124, 190)
const GREEN := Color8(126, 190, 145)
const AMBER := Color8(220, 169, 76)

var font: Font


func _ready() -> void:
	font = ThemeDB.fallback_font
	DisplayServer.window_set_size(Vector2i(1280, 800))
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BG)
	var factor: float = minf(size.x / DESIGN_SIZE.x, size.y / DESIGN_SIZE.y)
	var offset := (size - DESIGN_SIZE * factor) * 0.5
	draw_set_transform(offset, 0.0, Vector2.ONE * factor)
	draw_rect(Rect2(16, 16, 1248, 768), SCREEN)

	_draw_header()
	_draw_map()
	_draw_readouts()
	_draw_timeline()
	_draw_softkeys()
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _draw_header() -> void:
	_text(38, 50, "NAVIGATION", WHITE, 22)
	_text(38, 78, "MARS  /  TRANSIT  /  SOLUTION DE NAVIGATION 1", MUTED, 14)
	_text(855, 49, "18:42:16 UTC", WHITE, 20)
	_text(855, 77, "DONNÉES REÇUES  18:41:58 UTC", MUTED, 14)
	_text(1110, 49, "LIEN  18 s", AMBER, 16)
	_text(1110, 77, "SOLUTION VALIDE", GREEN, 13)
	draw_line(Vector2(38, 94), Vector2(1242, 94), GRID, 1.0)


func _draw_map() -> void:
	var area := Rect2(38, 112, 818, 500)
	draw_rect(area, SCREEN)
	draw_rect(area, GRID, false, 1.0)
	_text(56, 140, "CARTE DE TRAJECTOIRE", WHITE, 15)
	_text(688, 140, "REPÈRE MARS-CENTRÉ", MUTED, 13)
	draw_line(Vector2(54, 154), Vector2(840, 154), GRID, 1.0)

	var plot := Rect2(64, 174, 766, 396)
	for i in range(1, 7):
		var x: float = plot.position.x + plot.size.x * i / 7.0
		draw_line(Vector2(x, plot.position.y), Vector2(x, plot.end.y), Color(GRID, 0.65), 1.0)
	for i in range(1, 5):
		var y: float = plot.position.y + plot.size.y * i / 5.0
		draw_line(Vector2(plot.position.x, y), Vector2(plot.end.x, y), Color(GRID, 0.65), 1.0)
	_text(66, 590, "−2,0", MUTED, 12)
	_text(770, 590, "+2,0 Mkm", MUTED, 12)
	_text(74, 190, "+2,0 Mkm", MUTED, 12)
	_text(74, 558, "−2,0", MUTED, 12)

	# Mars orbit reference, projected transfer path, and current spacecraft position.
	draw_arc(Vector2(382, 374), 106, 0.0, TAU, 128, Color(MUTED, 0.65), 1.2, true)
	draw_circle(Vector2(382, 374), 8, AMBER)
	_text(397, 380, "MARS", AMBER, 14)
	var planned := PackedVector2Array([
		Vector2(115, 492), Vector2(202, 465), Vector2(289, 433), Vector2(378, 399),
		Vector2(468, 365), Vector2(557, 333), Vector2(646, 304), Vector2(735, 281),
		Vector2(795, 270),
	])
	draw_dashed_line(planned[0], planned[planned.size() - 1], Color(MAGENTA, 0.55), 1.0, 8.0, true)
	draw_polyline(planned, MAGENTA, 2.0, true)
	_draw_ship(Vector2(289, 433), CYAN)
	draw_circle(Vector2(795, 270), 6, WHITE)
	draw_arc(Vector2(795, 270), 13, 0.0, TAU, 32, WHITE, 1.0, true)
	_text(113, 520, "VAISSEAU", CYAN, 14)
	_text(730, 251, "CIBLE", WHITE, 14)

	# Legend and scale are always visible and use line samples as well as color.
	draw_line(Vector2(64, 600), Vector2(92, 600), MAGENTA, 2.0)
	_text(101, 605, "TRAJECTOIRE PRÉVUE", MUTED, 13)
	draw_line(Vector2(332, 600), Vector2(360, 600), CYAN, 2.0)
	_text(369, 605, "POSITION ESTIMÉE", MUTED, 13)
	draw_line(Vector2(610, 600), Vector2(642, 600), MUTED, 1.0)
	_text(651, 605, "ORBITE DE RÉFÉRENCE", MUTED, 13)


func _draw_readouts() -> void:
	var area := Rect2(876, 112, 366, 500)
	draw_rect(area, SCREEN)
	draw_rect(area, GRID, false, 1.0)
	_text(896, 140, "RENDEZ-VOUS", WHITE, 15)
	draw_line(Vector2(892, 154), Vector2(1226, 154), GRID, 1.0)
	_readout(896, 193, "DISTANCE", "3,84 Mkm", WHITE)
	_readout(896, 270, "VITESSE RADIALE", "−1,42 km/s", CYAN)
	_readout(896, 347, "PASSAGE AU PLUS PRÈS", "06 j 14 h", WHITE)
	draw_line(Vector2(892, 370), Vector2(1226, 370), GRID, 1.0)
	_text(896, 399, "ÉTAT DE LA SOLUTION", MUTED, 13)
	_text(896, 431, "POSITION  ± 820 km", GREEN, 17)
	_text(896, 461, "VITESSE      ± 12 m/s", GREEN, 17)
	_text(896, 503, "SOURCES", MUTED, 13)
	_text(896, 531, "RADIO  ·  SUIVI OPTIQUE", WHITE, 15)
	_text(896, 573, "ÂGE DE LA MESURE  00:18", AMBER, 14)


func _draw_timeline() -> void:
	var area := Rect2(38, 628, 1204, 96)
	draw_rect(area, SCREEN)
	draw_rect(area, GRID, false, 1.0)
	_text(56, 656, "SÉQUENCE DE VOL", WHITE, 14)
	_text(56, 690, "CORRECTION 01", MUTED, 13)
	_text(265, 690, "MI-PARCOURS", MUTED, 13)
	_text(502, 690, "ARRIVÉE ESTIMÉE", MUTED, 13)
	_text(56, 713, "02:14:30", WHITE, 16)
	_text(265, 713, "03 j 08 h", WHITE, 16)
	_text(502, 713, "06 j 14 h – 06 j 19 h", WHITE, 16)
	draw_line(Vector2(780, 683), Vector2(1208, 683), GRID, 2.0)
	draw_line(Vector2(780, 683), Vector2(931, 683), CYAN, 2.0)
	draw_circle(Vector2(931, 683), 5, WHITE)
	draw_line(Vector2(1062, 675), Vector2(1062, 691), AMBER, 2.0)
	_text(780, 713, "TEMPS ÉCOULÉ", MUTED, 12)
	_text(1080, 713, "ARRIVÉE", MUTED, 12)


func _draw_softkeys() -> void:
	var y := 755.0
	draw_line(Vector2(38, 740), Vector2(1242, 740), GRID, 1.0)
	var keys := [["1", "CARTE"], ["2", "PLAN"], ["3", "ÉTAT"], ["4", "SOURCES"]]
	for i in keys.size():
		var x: float = 56.0 + i * 180.0
		_text(x, y, keys[i][0], CYAN if i == 0 else MUTED, 14)
		_text(x + 30, y, keys[i][1], WHITE if i == 0 else MUTED, 14)
		if i == 0:
			draw_line(Vector2(x, 764), Vector2(x + 124, 764), CYAN, 1.0)
	_text(1080, y, "MFD 1 / 2", MUTED, 13)


func _readout(x: float, y: float, label: String, value: String, value_color: Color) -> void:
	_text(x, y, label, MUTED, 14)
	_text(x, y + 39, value, value_color, 25)


func _draw_ship(at: Vector2, color: Color) -> void:
	var shape := PackedVector2Array([
		at + Vector2(0, -9), at + Vector2(7, 7), at, at + Vector2(-7, 7),
	])
	draw_colored_polygon(shape, color)


func _text(x: float, y: float, content: String, color: Color, font_size: int) -> void:
	draw_string(font, Vector2(x, y), content, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
