extends Control
## Visual attitude instruments. It never substitutes a missing physical attitude.

var state: RefCounted
const BG := Color("071116")
const GRID := Color("53717d")
const ACCENT := Color("65d6c6")
const VECTOR := Color("f3b45b")
const MUTED := Color("9db0bd")


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	clip_contents = true


func _process(_delta: float) -> void:
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BG)
	var values: Array = state.visual_frame(state.current_sample).get("angles", []) if state != null else []
	var horizontal := size.x >= 600
	var slot: float = size.x / 3.0 if horizontal else (size.y - 18.0) / 2.0
	var radius: float = minf(slot * 0.35, (size.y - 100.0) * 0.5) if horizontal else minf(size.x * 0.16, maxf(24, (slot - 70) * 0.5))
	for index in 3:
		var center := Vector2(slot * (index + 0.5), radius + 24.0) if horizontal else Vector2(size.x * (0.25 + 0.5 * (index % 2)) if index < 2 else size.x * 0.5, (index / 2) * slot + radius + 16)
		var value: Variant = values[index] if index < values.size() else null
		_draw_gauge(center, radius, ["TANGAGE", "ROULIS", "CAP LOCAL"][index], value, index)
	_draw_text(Vector2(8, size.y - 6), "Caméra capturée / horizon" if state != null and state.capture_active else "Caméra estimée / horizon", MUTED, 10)


func _draw_gauge(center: Vector2, radius: float, title: String, value: Variant, _index: int) -> void:
	draw_circle(center, radius, Color("0d2028"))
	draw_arc(center, radius, 0.0, TAU, 48, GRID, 1.0)
	draw_dashed_line(center - Vector2(radius, 0), center + Vector2(radius, 0), GRID, 1, 6)
	draw_dashed_line(center - Vector2(0, radius), center + Vector2(0, radius), GRID, 1, 6)
	for tick in 36:
		var degrees := tick * 10.0
		var angle := deg_to_rad(degrees - 90.0) if _index == 2 else deg_to_rad(180.0 + degrees)
		var inner := center + Vector2(cos(angle), sin(angle)) * (radius - (12.0 if tick % 3 == 0 else 6.0))
		var outer := center + Vector2(cos(angle), sin(angle)) * radius
		draw_line(inner, outer, GRID, 1.0)
		if tick % 3 == 0 and (_index == 2 or tick <= 9 or tick >= 27):
			var number := degrees if _index == 2 or tick <= 9 else degrees - 360.0
			_center_text(center + Vector2(cos(angle), sin(angle)) * (radius + 14) + Vector2(0, 4), "%d°" % number, MUTED, 12)
	if value != null:
		var axis := Vector2.RIGHT.rotated(deg_to_rad(float(value) - 90.0) if _index == 2 else -deg_to_rad(float(value)))
		var side := axis.orthogonal()
		var length := radius * 0.78
		var nose := center + axis * length
		var tail := center - axis * length
		var silhouette := PackedVector2Array([nose, center - side * length * 0.1, tail - side * length * 0.1, tail + side * length * 0.15, center + side * length * 0.1])
		if _index == 1:
			silhouette = PackedVector2Array([nose, center + axis * length * 0.12 - side * length * 0.1, center - side * length * 0.32, center - axis * length * 0.12 - side * length * 0.1, tail, center + side * length * 0.1])
		elif _index == 2:
			silhouette = PackedVector2Array([nose, center - axis * length * 0.35 - side * length * 0.18, center - axis * length * 0.2, center - axis * length * 0.35 + side * length * 0.18])
		draw_colored_polygon(silhouette, Color("aabdca"))
		draw_line(center, nose, VECTOR, 2.0)
	else:
		draw_line(center - Vector2(radius * 0.6, 0), center + Vector2(radius * 0.6, 0), GRID, 1.0)
	_center_text(center + Vector2(0, radius + 27), "%.1f°" % float(value) if value != null else "—", ACCENT if value != null else MUTED, 22)
	_center_text(center + Vector2(0, radius + 43), title, MUTED, 12)


func _center_text(position: Vector2, value: String, color: Color, font_size: int) -> void:
	var width := ThemeDB.fallback_font.get_string_size(value, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	_draw_text(position - Vector2(width * 0.5, 0), value, color, font_size)


func _draw_text(position: Vector2, value: String, color: Color, font_size: int) -> void:
	draw_string(ThemeDB.fallback_font, position, value, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
