extends Control
## Throwaway mock-up: room name, prompt, controls and vignette.

const INK := Color("d6e0ea")
const DIM := Color("7f8d9b")
const CYAN := Color("5fe0f0")

var room := ""
## World date and time, and a passing message.
var date := ""
var notice := ""
## What the second crew member is doing.
var crew := ""
## [key, prompt, action] for what can be done here.
var prompts: Array = []
var _vignette: GradientTexture2D


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var gradient := Gradient.new()
	gradient.offsets = PackedFloat32Array([0.0, 0.62, 1.0])
	gradient.colors = PackedColorArray([Color(0, 0, 0, 0), Color(0, 0, 0, 0.06),
			Color(0, 0, 0, 0.72)])
	_vignette = GradientTexture2D.new()
	_vignette.gradient = gradient
	_vignette.width = 256
	_vignette.height = 256
	_vignette.fill = GradientTexture2D.FILL_RADIAL
	_vignette.fill_from = Vector2(0.5, 0.5)
	_vignette.fill_to = Vector2(1.02, 0.5)


func _draw() -> void:
	var font := ThemeDB.fallback_font
	draw_texture_rect(_vignette, Rect2(Vector2.ZERO, size), false)
	draw_rect(Rect2(24, 22, 4, 40), CYAN)
	draw_string(font, Vector2(40, 40), "SILLAGE", HORIZONTAL_ALIGNMENT_LEFT, -1, 22, INK)
	draw_string(font, Vector2(40, 59), "MAQUETTE · PETIT VAISSEAU", HORIZONTAL_ALIGNMENT_LEFT, -1,
			12, DIM)
	draw_string(font, Vector2(size.x - 424, 44), room, HORIZONTAL_ALIGNMENT_RIGHT, 400, 22, INK)
	draw_string(font, Vector2(size.x - 424, 66), date, HORIZONTAL_ALIGNMENT_RIGHT, 400, 14, DIM)
	draw_circle(Vector2(30, 90), 6.0, Color("4fa8cc"))
	draw_string(font, Vector2(42, 95), "ÉQUIPIER · " + crew, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, INK)
	if notice != "":
		draw_string(font, Vector2(0, 120), notice, HORIZONTAL_ALIGNMENT_CENTER, size.x, 24,
				Color("ff6a55"))
	draw_string(font, Vector2(24, size.y - 22),
			"ZQSD / FLÈCHES · MARCHER      E · F · AGIR      ÉCHAP · QUITTER      MOLETTE · ZOOM"
					+ "      M · SON      MAQUETTE : N · PHASE SUIVANTE",
			HORIZONTAL_ALIGNMENT_LEFT, -1, 12, DIM)
	var widths: Array[float] = []
	var total := -14.0
	for action: Array in prompts:
		widths.append(font.get_string_size(action[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 16).x + 74)
		total += widths[-1] + 14.0
	var x := (size.x - total) * 0.5
	for i in prompts.size():
		var box := Rect2(x, size.y - 108, widths[i], 44)
		draw_rect(box, Color(0.03, 0.06, 0.09, 0.92))
		draw_rect(box, Color(CYAN, 0.6), false, 1.0)
		if prompts[i][0] == "":
			# Nothing to press: a plain remark.
			draw_string(font, box.position + Vector2(0, 28), prompts[i][1],
					HORIZONTAL_ALIGNMENT_CENTER, box.size.x, 16, DIM)
			x += widths[i] + 14.0
			continue
		draw_rect(Rect2(box.position + Vector2(10, 9), Vector2(26, 26)), CYAN)
		draw_string(font, box.position + Vector2(18, 28), prompts[i][0], HORIZONTAL_ALIGNMENT_LEFT,
				-1, 16, Color("06212a"))
		draw_string(font, box.position + Vector2(52, 28), prompts[i][1], HORIZONTAL_ALIGNMENT_LEFT,
				-1, 16, INK)
		x += widths[i] + 14.0
