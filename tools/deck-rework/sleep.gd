extends Control
## Throwaway mock-up: what is seen while the character sleeps. No effect on the character: no rule
## says what sleep does yet. World time runs faster and an alarm wakes.

## Real seconds left to see the curtain close before the dark falls.
const BEFORE_DARK := 0.7

var date := ""
var slept_ms := 0.0
var _since := 0.0


func enter() -> void:
	_since = 0.0
	slept_ms = 0.0


func _process(delta: float) -> void:
	if is_visible_in_tree():
		_since += delta
		queue_redraw()


func _draw() -> void:
	var dark := smoothstep(BEFORE_DARK, BEFORE_DARK + 1.0, _since)
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.004, 0.006, 0.014, 0.9 * dark))
	var font := ThemeDB.fallback_font
	var ink := Color(0.72, 0.80, 0.92, dark)
	var dim := Color(0.45, 0.52, 0.62, dark)
	var middle := size.y * 0.5
	draw_string(font, Vector2(0, middle - 60), "SOMMEIL", HORIZONTAL_ALIGNMENT_CENTER, size.x, 26,
			dim)
	draw_string(font, Vector2(0, middle + 4), date, HORIZONTAL_ALIGNMENT_CENTER, size.x, 40, ink)
	var minutes := int(slept_ms / 60000.0)
	draw_string(font, Vector2(0, middle + 46), "endormi depuis %d h %02d" % [minutes / 60,
			minutes % 60], HORIZONTAL_ALIGNMENT_CENTER, size.x, 18, dim)
	draw_string(font, Vector2(0, size.y - 60), "E · SE RÉVEILLER      une alarme réveille",
			HORIZONTAL_ALIGNMENT_CENTER, size.x, 14, dim)
