extends Control
## Static visual study: restrained hard-SF cockpit graphics, without changing
## the existing MFD prototype or depending on its flight data.

const BG := Color8(28, 29, 27)
const FRAME := Color8(45, 46, 43)
const PANEL := Color8(9, 12, 10)
const EDGE := Color8(70, 75, 68)
const WHITE := Color8(190, 194, 182)
const MUTED := Color8(120, 126, 116)
const CYAN := Color8(145, 164, 132)
const GREEN := Color8(157, 174, 139)
const AMBER := Color8(190, 145, 78)

var font: Font


func _ready() -> void:
	font = ThemeDB.fallback_font


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BG)
	var scale_factor: float = minf(size.x / 820.0, size.y / 720.0)
	var offset := (size - Vector2(820.0, 720.0) * scale_factor) * 0.5
	draw_set_transform(offset, 0.0, Vector2.ONE * scale_factor)

	# Bezel and screen area.
	draw_rect(Rect2(14, 14, 792, 692), FRAME)
	draw_rect(Rect2(24, 24, 772, 672), PANEL)
	draw_rect(Rect2(24, 24, 772, 672), EDGE, false, 1.0)

	# Header: system identity and time / data quality.
	_text(42, 52, "NAVIGATION", WHITE, 17)
	_text(42, 74, "TRANSFERT MARS     REPÈRE INERTIEL CENTRÉ SUR MARS", MUTED, 11)
	_text(582, 52, "T+ 018:42:16", WHITE, 15)
	_text(582, 74, "DERNIÈRE MESURE  18:41:58 UTC  ·  ÂGE  00:18", GREEN, 10)
	draw_line(Vector2(40, 88), Vector2(780, 88), EDGE, 1.0)

	# Main navigation plot.
	_panel(Rect2(40, 104, 474, 386), "TRAJECTOIRE", "01")
	var plot := Rect2(54, 132, 446, 340)
	for i in range(1, 8):
		var x: float = plot.position.x + plot.size.x * i / 8.0
		draw_line(Vector2(x, plot.position.y), Vector2(x, plot.end.y), Color(EDGE, 0.38), 1.0)
	for i in range(1, 6):
		var y: float = plot.position.y + plot.size.y * i / 6.0
		draw_line(Vector2(plot.position.x, y), Vector2(plot.end.x, y), Color(EDGE, 0.38), 1.0)
	draw_rect(plot, EDGE, false, 1.0)

	# Reference orbit, predicted path, uncertainty corridor, and current state.
	draw_arc(Vector2(209, 306), 94, 0.0, TAU, 120, Color(MUTED, 0.50), 1.0, true)
	draw_circle(Vector2(209, 306), 5, AMBER)
	_text(220, 310, "MARS", AMBER, 10)
	var route := PackedVector2Array([
		Vector2(100, 418), Vector2(147, 387), Vector2(197, 351), Vector2(249, 314),
		Vector2(302, 279), Vector2(356, 247), Vector2(413, 224), Vector2(465, 210),
	])
	draw_polyline(route, GREEN, 1.5, true)
	draw_circle(Vector2(100, 418), 5, WHITE)
	draw_circle(Vector2(465, 210), 4, AMBER)
	_text(70, 450, "VAISSEAU", WHITE, 10)
	_text(421, 194, "CIBLE", AMBER, 10)
	_text(60, 462, "ÉCHELLE  1 : 2,0 × 10⁶ km", MUTED, 10)
	_text(362, 462, "DISPERSION  ± 0,8°", GREEN, 10)

	# Right column: a compact visual hierarchy for critical and supporting data.
	_panel(Rect2(526, 104, 254, 176), "RENDEZ-VOUS", "02")
	_metric(544, 160, "DISTANCE", "3,84 × 10⁶ km", WHITE)
	_metric(544, 207, "VITESSE DE RAPPROCHEMENT", "−1,42 km/s", GREEN)
	_metric(544, 254, "PASSAGE AU PLUS PRÈS", "06 j 14 h", WHITE)

	_panel(Rect2(526, 294, 254, 196), "ÉTAT ESTIMÉ", "03")
	_metric(544, 350, "POSITION  ·  1σ", "± 820 km", GREEN)
	_metric(544, 397, "VITESSE  ·  1σ", "± 12 m/s", GREEN)
	_metric(544, 444, "DERNIÈRE CORRECTION", "18:41:58 UTC", WHITE)
	_text(544, 472, "RADIO  ·  SUIVI OPTIQUE", MUTED, 10)

	# Timeline and operational status.
	_panel(Rect2(40, 504, 740, 112), "SÉQUENCE DE VOL", "04")
	_text(56, 548, "CORRECTION 01", WHITE, 11)
	_text(56, 568, "DÉBUT  02:14:30", MUTED, 10)
	_text(232, 548, "CORRECTION À MI-PARCOURS", WHITE, 11)
	_text(232, 568, "DANS  03 j 08 h", MUTED, 10)
	_text(500, 548, "ARRIVÉE ESTIMÉE", WHITE, 11)
	_text(500, 568, "06 j 14 h – 06 j 19 h", MUTED, 10)
	draw_line(Vector2(56, 586), Vector2(764, 586), EDGE, 3.0)
	draw_line(Vector2(56, 586), Vector2(306, 586), CYAN, 3.0)
	draw_circle(Vector2(306, 586), 5, WHITE)
	draw_line(Vector2(425, 580), Vector2(425, 592), AMBER, 2.0)
	draw_line(Vector2(715, 580), Vector2(715, 592), MUTED, 2.0)

	# Page selectors and restrained alert strip.
	draw_line(Vector2(40, 632), Vector2(780, 632), EDGE, 1.0)
	_page_key(48, "01", "NAV", true)
	_page_key(172, "02", "RENDEZ-VOUS", false)
	_page_key(350, "03", "ÉTAT", false)
	_page_key(492, "04", "SÉQUENCE", false)
	draw_rect(Rect2(642, 646, 122, 28), Color(AMBER, 0.06))
	draw_rect(Rect2(642, 646, 122, 28), Color(AMBER, 0.40), false, 1.0)
	_text(654, 665, "DÉLAI RADIO  18 s", AMBER, 10)
	_text(42, 686, "TEST-01  ·  ÉTUDE GRAPHIQUE", MUTED, 9)

	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _panel(rect: Rect2, title: String, key: String) -> void:
	draw_rect(rect, PANEL)
	draw_rect(rect, EDGE, false, 1.0)
	_text(rect.position.x + 14, rect.position.y + 22, title, MUTED, 10)
	_text(rect.end.x - 30, rect.position.y + 22, key, MUTED, 10)
	draw_line(Vector2(rect.position.x + 12, rect.position.y + 32),
			Vector2(rect.end.x - 12, rect.position.y + 32), Color(EDGE, 0.7), 1.0)


func _metric(x: float, y: float, label: String, value: String, colour: Color) -> void:
	_text(x, y, label, MUTED, 10)
	_text(x, y + 22, value, colour, 16)


func _page_key(x: float, key: String, label: String, active: bool) -> void:
	var color: Color = GREEN if active else MUTED
	if active:
		draw_line(Vector2(x - 8, 675), Vector2(x + 94, 675), GREEN, 1.0)
	_text(x, 657, key, color, 10)
	_text(x + 30, 657, label, WHITE if active else MUTED, 10)


func _text(x: float, y: float, content: String, color: Color, font_size: int) -> void:
	draw_string(font, Vector2(x, y), content, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
