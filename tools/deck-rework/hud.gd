extends Control
## Throwaway mock-up: room name, prompt, controls, vignette and the speech bubble of the other.

const INK := Color("d6e0ea")
const DIM := Color("7f8d9b")
const CYAN := Color("5fe0f0")
## Widest line of a speech bubble, in pixels.
const BUBBLE_WIDTH := 340.0

var room := ""
## World date and time, and a passing message.
var date := ""
var notice := ""
## What the second crew member is doing.
var crew := ""
## Alerts of the electrical system and of the fire: [serious, text].
var alerts: Array = []
## [key, prompt, action] for what can be done here.
var prompts: Array = []
## What the other crew member says, and the point on screen above its head.
var speech := ""
var speech_at := Vector2.ZERO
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
	var y := 92.0
	for alert: Array in alerts:
		draw_string(font, Vector2(size.x - 424, y), alert[1], HORIZONTAL_ALIGNMENT_RIGHT, 400, 14,
				Color("ff6a55") if alert[0] else Color("ffb020"))
		y += 20.0
	draw_circle(Vector2(30, 90), 6.0, Color("4fa8cc"))
	draw_string(font, Vector2(42, 95), "ÉQUIPIER · " + crew, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, INK)
	if notice != "":
		draw_string(font, Vector2(0, 120), notice, HORIZONTAL_ALIGNMENT_CENTER, size.x, 24,
				Color("ff6a55"))
	if speech != "":
		_bubble(font)
	draw_string(font, Vector2(24, size.y - 22),
			"ZQSD / FLÈCHES · MARCHER      E · F · AGIR      R · ORDRE      ÉCHAP · QUITTER"
					+ "      MOLETTE · ZOOM"
					+ "      M · SON      MAQUETTE : N · PHASE SUIVANTE   * · FEU MOTEUR",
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


## A comic-strip bubble whose tail points down at the speaker; a long speech goes on several lines.
func _bubble(font: Font) -> void:
	var text_size := font.get_multiline_string_size(speech, HORIZONTAL_ALIGNMENT_LEFT,
			BUBBLE_WIDTH, 16)
	var box := Rect2(speech_at + Vector2(-text_size.x * 0.5 - 14.0, -text_size.y - 34.0),
			text_size + Vector2(28.0, 18.0))
	var outline := Color("0b0f13")
	var paper := Color("f2efe6")
	var tail := PackedVector2Array([box.end - Vector2(box.size.x * 0.5 + 10.0, 2.0),
			box.end - Vector2(box.size.x * 0.5 - 6.0, 2.0), speech_at + Vector2(-4.0, -4.0)])
	var style := StyleBoxFlat.new()
	style.bg_color = paper
	style.border_color = outline
	style.set_border_width_all(2)
	style.set_corner_radius_all(12)
	style.shadow_color = Color(0, 0, 0, 0.35)
	style.shadow_size = 4
	draw_style_box(style, box)
	draw_colored_polygon(tail, paper)
	draw_polyline(PackedVector2Array([tail[0], tail[2], tail[1]]), outline, 2.0, true)
	# Hide the outline of the box where the tail joins it.
	draw_line(tail[0] + Vector2(1.5, 0.0), tail[1] - Vector2(1.5, 0.0), paper, 3.0)
	draw_multiline_string(font, box.position + Vector2(14.0, 9.0 + font.get_ascent(16)), speech,
			HORIZONTAL_ALIGNMENT_LEFT, BUBBLE_WIDTH, 16, -1, Color("1a2229"))
