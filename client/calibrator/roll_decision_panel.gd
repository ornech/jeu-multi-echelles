extends Control
## Schematic of a recorded visual roll order. It does not depict physical attitude.

var before_deg := 0.0
var target_deg := 0.0


func _ready() -> void:
	custom_minimum_size.y = 126.0
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func show_order(before: float, target: float) -> void:
	before_deg = before
	target_deg = target
	show()
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("0a1720"))
	var middle := size.x * 0.5
	_draw_pose(Vector2(middle * 0.5, 65.0), before_deg, "AVANT")
	_draw_pose(Vector2(middle * 1.5, 65.0), target_deg, "CIBLE")
	draw_line(Vector2(middle - 15.0, 65.0), Vector2(middle + 13.0, 65.0), Color("f3b45b"), 2.0)
	draw_line(Vector2(middle + 13.0, 65.0), Vector2(middle + 5.0, 60.0), Color("f3b45b"), 2.0)
	draw_line(Vector2(middle + 13.0, 65.0), Vector2(middle + 5.0, 70.0), Color("f3b45b"), 2.0)


func _draw_pose(center: Vector2, angle_deg: float, caption: String) -> void:
	var wing := Vector2(49.0, 0.0).rotated(deg_to_rad(angle_deg))
	var nose := Vector2(0.0, -16.0)
	draw_dashed_line(center - Vector2(56.0, 0.0), center + Vector2(56.0, 0.0), Color("57717c"), 1.0, 6)
	draw_line(center - wing, center + wing, Color("aabdca"), 8.0)
	draw_line(center, center + nose, Color("aabdca"), 8.0)
	draw_line(center, center + nose, Color("65d6c6"), 2.0)
	var top_marker := Vector2(0.0, -13.0).rotated(deg_to_rad(angle_deg))
	draw_circle(center + top_marker, 4.0, Color("f3b45b"))
	var font := ThemeDB.fallback_font
	draw_string(font, center + Vector2(-48.0, -40.0), caption, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color("9db0bd"))
	draw_string(font, center + Vector2(-36.0, 49.0), "%.0f°" % angle_deg, HORIZONTAL_ALIGNMENT_LEFT, -1, 20, Color("65d6c6"))
