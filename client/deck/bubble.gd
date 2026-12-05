extends Node2D
## A comic speech bubble (specs/noyau/marche-de-l-equipage.md, 3.8): a light frame with rounded
## corners and dark text, its tail pointing down at the origin of the node, which is placed over
## the speaker. Its look comes from the `bubble` settings.

var settings: Dictionary
var text := "":
	set(value):
		text = value
		queue_redraw()
## Seconds left before it goes away.
var left := 0.0


func _init(look: Dictionary) -> void:
	settings = look
	z_index = 7


## How long `said` stays shown: a floor, or a time per character when longer.
static func seconds_for(said: String, look: Dictionary) -> float:
	return maxf(float(look.least_seconds), float(look.per_char) * said.length())


## The size of the frame around the text, in pixels.
func frame_size() -> Vector2:
	var font := ThemeDB.fallback_font
	var size := font.get_multiline_string_size(text, HORIZONTAL_ALIGNMENT_CENTER,
			float(settings.width), int(settings.font_size))
	return size + Vector2.ONE * 2.0 * float(settings.padding)


func _draw() -> void:
	var font := ThemeDB.fallback_font
	var frame := frame_size()
	var tail := float(settings.tail)
	var box := Rect2(Vector2(-frame.x / 2.0, -tail - frame.y), frame)
	var fill := Color(str(settings.fill))
	var edge := Color(str(settings.edge))
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.border_color = edge
	style.set_border_width_all(2)
	style.set_corner_radius_all(int(settings.radius))
	style.anti_aliasing = true
	draw_style_box(style, box)
	var half := minf(tail * 0.6, frame.x / 4.0)
	var root := Vector2(-tail * 0.3, -tail - 1.0)
	var tip := PackedVector2Array([root + Vector2(-half, -2.0), root + Vector2(half, -2.0), Vector2.ZERO])
	draw_colored_polygon(tip, fill)
	draw_line(tip[0] + Vector2(0, 2), tip[2], edge, 2.0, true)
	draw_line(tip[1] + Vector2(0, 2), tip[2], edge, 2.0, true)
	var padding := float(settings.padding)
	var size := int(settings.font_size)
	draw_multiline_string(font, box.position + Vector2(padding, padding + font.get_ascent(size)), text,
			HORIZONTAL_ALIGNMENT_CENTER, frame.x - 2.0 * padding, size, -1, Color(str(settings.ink)))
