extends Node2D
## A distant ship at a numbered berth. Placement and dimensions are supplied explicitly.

const PX := 96.0
@export var hull_color := Color("#354450")
@export var deck_color := Color("#657581")
@export var trim_color := Color("#aebbc2")

var vessel_name := ""
var vessel_class := ""
var hull_m := Vector2.ZERO


func configure(vessel: Dictionary, marking: Dictionary) -> bool:
	var dimensions: Array = vessel.get("hull", [])
	var footprint: Array = marking.get("footprint", [])
	if dimensions.size() != 2 or footprint.size() != 4:
		return false
	var length := float(dimensions[0])
	var width := float(dimensions[1])
	var box := Rect2(float(footprint[0]), float(footprint[1]),
			float(footprint[2]), float(footprint[3]))
	var direction := Vector2(marking.get("nose", Vector2.ZERO))
	if length <= 0.0 or width <= 0.0 or box.size.x <= 0.0 or box.size.y <= 0.0 \
			or direction.length_squared() < 0.9:
		return false
	# The long dimension follows the berth's nose, which is an axis-aligned unit vector.
	var capacity := Vector2(box.size.x, box.size.y)
	if absf(direction.y) > absf(direction.x):
		capacity = Vector2(box.size.y, box.size.x)
	if length > capacity.x + 0.01 or width > capacity.y + 0.01:
		return false
	var next_position := box.get_center() * PX
	var next_rotation := direction.angle()
	var next_hull := Vector2(length, width)
	var next_name := str(vessel.get("name", ""))
	var next_class := str(vessel.get("vessel_class", ""))
	if position != next_position or not is_equal_approx(rotation, next_rotation) \
			or hull_m != next_hull or vessel_name != next_name or vessel_class != next_class:
		position = next_position
		rotation = next_rotation
		hull_m = next_hull
		vessel_name = next_name
		vessel_class = next_class
		queue_redraw()
	return true


func _draw() -> void:
	if hull_m == Vector2.ZERO:
		return
	var half_l := hull_m.x * PX * 0.5
	var half_w := hull_m.y * PX * 0.5
	var shoulder := half_l * 0.62
	var bow := PackedVector2Array([
		Vector2(-half_l, -half_w * 0.66), Vector2(-half_l * 0.78, -half_w),
		Vector2(shoulder, -half_w), Vector2(half_l, -half_w * 0.36),
		Vector2(half_l, half_w * 0.36), Vector2(shoulder, half_w),
		Vector2(-half_l * 0.78, half_w), Vector2(-half_l, half_w * 0.66)])
	draw_colored_polygon(bow, Color("#111921"))
	var inset := maxf(3.0, minf(half_w * 0.09, 12.0))
	var inner := PackedVector2Array([
		Vector2(-half_l + inset, -half_w * 0.59),
		Vector2(-half_l * 0.76, -half_w + inset),
		Vector2(shoulder - inset, -half_w + inset),
		Vector2(half_l - inset, -half_w * 0.33),
		Vector2(half_l - inset, half_w * 0.33),
		Vector2(shoulder - inset, half_w - inset),
		Vector2(-half_l * 0.76, half_w - inset),
		Vector2(-half_l + inset, half_w * 0.59)])
	draw_colored_polygon(inner, hull_color)
	var deck := Rect2(Vector2(-half_l * 0.50, -half_w * 0.58),
		Vector2(half_l * 1.08, half_w * 1.16))
	draw_rect(deck, deck_color)
	draw_rect(deck.grow(-inset), Color("#344653"), false, maxf(2.0, inset * 0.35))
	# A few small lights and seams give the silhouette scale without implying an interior.
	for side: float in [-1.0, 1.0]:
		draw_line(Vector2(-half_l * 0.66, side * half_w * 0.72),
			Vector2(shoulder * 0.82, side * half_w * 0.72), trim_color, 3.0)
		for station: float in [-0.55, -0.15, 0.25]:
			draw_circle(Vector2(half_l * station, side * half_w * 0.88), 4.0,
				Color("#66b8d2"))
	var cabin := PackedVector2Array([
		Vector2(half_l * 0.52, -half_w * 0.32),
		Vector2(half_l * 0.80, -half_w * 0.20),
		Vector2(half_l * 0.80, half_w * 0.20),
		Vector2(half_l * 0.52, half_w * 0.32)])
	draw_colored_polygon(cabin, Color("#172f3e"))
	draw_polyline(cabin + PackedVector2Array([cabin[0]]), trim_color, 3.0)
	var label := vessel_name if not vessel_name.is_empty() else vessel_class
	if not label.is_empty():
		var font := ThemeDB.fallback_font
		var size := 18
		var text_width := font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1.0, size).x
		if text_width < hull_m.x * PX * 0.58:
			draw_string(font, Vector2(-text_width * 0.5, 6.0), label,
				HORIZONTAL_ALIGNMENT_LEFT, -1.0, size, Color("#dbe6e9"))
