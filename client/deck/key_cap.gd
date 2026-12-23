extends RefCounted

## A key of the keyboard or of the mouse, drawn as a cap with what it does beside it.

const PAD := 6.0
const GAP := 6.0


static func width(font: Font, font_size: int, key: String, label: String) -> float:
	return _cap_width(font, font_size, key) + GAP \
			+ font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x


## Draws the cap and its label from `at`, the middle of the left side.
static func paint(c: CanvasItem, at: Vector2, font: Font, font_size: int, key: String,
		label: String, tint: Color) -> void:
	var cap := Vector2(_cap_width(font, font_size, key), font_size + 7.0)
	var box := Rect2(at - Vector2(0.0, cap.y * 0.5), cap)
	c.draw_rect(box, Color(0.16, 0.22, 0.28, 0.95))
	c.draw_rect(box, Color(0.45, 0.6, 0.68, 0.9), false, 1.0)
	var baseline := at.y + font_size * 0.36
	c.draw_string(font, Vector2(at.x + PAD, baseline), key, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size,
			Color.WHITE)
	c.draw_string(font, Vector2(at.x + cap.x + GAP, baseline), label, HORIZONTAL_ALIGNMENT_LEFT, -1,
			font_size, tint)


static func _cap_width(font: Font, font_size: int, key: String) -> float:
	return font.get_string_size(key, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x + PAD * 2.0
