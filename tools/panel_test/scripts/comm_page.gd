extends RefCounted
## Throwaway trial: kept empty until its specification.

const SENSOR := ""


static func paint(screen: Control) -> void:
	screen.draw_string(screen.font, Vector2(0, 300), "COMM : à spécifier",
			HORIZONTAL_ALIGNMENT_CENTER, screen.SIDE, screen.FONT_SIZE, screen.GREY_DIM)
