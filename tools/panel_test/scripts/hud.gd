extends Control
## Throwaway trial: heads-up display of the walkable deck.

var room := ""
var detail := ""
var time_text := ""
var prompt := ""
var font: Font
var vignette: GradientTexture2D
var grain: Array = []


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	font = ThemeDB.fallback_font
	vignette = _make_vignette()
	var rr := RandomNumberGenerator.new()
	rr.seed = 77
	for i in 320:
		grain.append(Vector2(rr.randf(), rr.randf()))
	resized.connect(_on_resized)
	queue_redraw()


func _on_resized() -> void:
	queue_redraw()


func _make_vignette() -> GradientTexture2D:
	var g := Gradient.new()
	g.set_color(0, Color(0, 0, 0, 0.0))
	g.set_color(1, Color(0, 0, 0, 0.62))
	g.add_point(0.6, Color(0, 0, 0, 0.06))
	var t := GradientTexture2D.new()
	t.gradient = g
	t.width = 256
	t.height = 256
	t.fill = GradientTexture2D.FILL_RADIAL
	t.fill_from = Vector2(0.5, 0.5)
	t.fill_to = Vector2(1.0, 0.5)
	return t


func _draw() -> void:
	var s := size
	if s.x < 10.0:
		return

	draw_texture_rect(vignette, Rect2(Vector2.ZERO, s), false)

	# top bar
	draw_rect(Rect2(0, 0, s.x, 60), Color(0.015, 0.025, 0.04, 0.82))
	draw_line(Vector2(0, 60), Vector2(s.x, 60), Color(0.35, 0.8, 0.9, 0.22), 1.0)
	draw_rect(Rect2(18, 14, 3, 32), Color(0.35, 0.85, 0.95, 0.85))
	draw_string(font, Vector2(30, 32), "SILLAGE", HORIZONTAL_ALIGNMENT_LEFT, -1, 22, Color("#eef6f8"))
	draw_string(font, Vector2(31, 48), "CARGO LÉGER · PONT PRINCIPAL", HORIZONTAL_ALIGNMENT_LEFT, -1, 10, Color(0.55, 0.65, 0.7, 1))

	var w := 340.0
	draw_string(font, Vector2(s.x - 24 - w, 18), time_text, HORIZONTAL_ALIGNMENT_RIGHT, w, 10, Color(0.5, 0.65, 0.7, 1))
	draw_string(font, Vector2(s.x - 24 - w, 39), room, HORIZONTAL_ALIGNMENT_RIGHT, w, 18, Color("#d8eef2"))
	draw_string(font, Vector2(s.x - 24 - w, 53), detail, HORIZONTAL_ALIGNMENT_RIGHT, w, 9, Color(0.55, 0.65, 0.7, 1))

	# bottom bar
	draw_rect(Rect2(0, s.y - 66, s.x, 66), Color(0.015, 0.025, 0.04, 0.82))
	draw_line(Vector2(0, s.y - 66), Vector2(s.x, s.y - 66), Color(0.35, 0.8, 0.9, 0.18), 1.0)
	draw_string(font, Vector2(24, s.y - 20), "ZQSD / FLÈCHES · DÉPLACER     E · INTERAGIR     ÉCHAP · FERMER     MOLETTE · ZOOM", HORIZONTAL_ALIGNMENT_LEFT, -1, 10, Color(0.45, 0.55, 0.6, 1))

	if prompt != "":
		var pw := font.get_string_size(prompt, HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x + 58.0
		var pr := Rect2(18, s.y - 118, pw, 40)
		_round_rect(pr, 5.0, Color(0.03, 0.06, 0.08, 0.93))
		draw_rect(pr, Color(0.3, 0.8, 0.9, 0.45), false, 1.0)
		_round_rect(Rect2(pr.position.x + 8, pr.position.y + 8, 24, 24), 4.0, Color(0.25, 0.75, 0.85, 0.9))
		draw_string(font, Vector2(pr.position.x + 16, pr.position.y + 25), "E", HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("#041215"))
		draw_string(font, Vector2(pr.position.x + 42, pr.position.y + 26), prompt, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("#e7f3f6"))

	for p in grain:
		draw_circle(Vector2(p.x * s.x, p.y * s.y), 0.7, Color(1, 1, 1, 0.025))


func _round_rect(r: Rect2, radius: float, color: Color) -> void:
	var rad := minf(radius, minf(r.size.x, r.size.y) * 0.5)
	draw_rect(Rect2(r.position + Vector2(rad, 0), Vector2(r.size.x - 2.0 * rad, r.size.y)), color)
	draw_rect(Rect2(r.position + Vector2(0, rad), Vector2(r.size.x, r.size.y - 2.0 * rad)), color)
	draw_circle(r.position + Vector2(rad, rad), rad, color)
	draw_circle(r.position + Vector2(r.size.x - rad, rad), rad, color)
	draw_circle(r.position + Vector2(rad, r.size.y - rad), rad, color)
	draw_circle(r.position + Vector2(r.size.x - rad, r.size.y - rad), rad, color)
