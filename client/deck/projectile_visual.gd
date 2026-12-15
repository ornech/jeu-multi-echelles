extends RefCounted
## The shared molten projectile painter; presentation only, independent of hit validation.

const PX := 96.0
const IMPACT_FLASH := 0.40
const IMPACT_MARK := 1.0
var origin := Vector2.ZERO
var endpoint := Vector2.ZERO
var direction := Vector2.RIGHT
var distance := 0.0
var flight_left := 0.0
var impact_left := 0.0
var mark_left := 0.0
var kind := 0
var seed := 0


func paint(canvas: CanvasItem) -> void:
	var end := endpoint * PX
	if mark_left > 0.0 and kind == 1:
		var heat := mark_left / IMPACT_MARK
		var mark_alpha := minf(1.0, mark_left / 0.2)
		canvas.draw_circle(end, 17.0, Color(0.85, 0.12, 0.01, 0.12 * heat))
		canvas.draw_colored_polygon(_molten_outline(end, 11.0),
				Color(0.10, 0.06, 0.05, 0.85 * mark_alpha))
		canvas.draw_colored_polygon(_molten_outline(end, 7.0),
				Color(0.78, 0.16 + 0.24 * heat, 0.02, 0.8 * heat * mark_alpha))
		canvas.draw_circle(end + Vector2(-2.0, -1.0), 2.5 * heat + 0.5,
				Color(1.0, 0.69, 0.19, heat * mark_alpha))
		# A few thin wisps rise from the cooling metal after the first flash.
		var smoke_age := clampf((1.0 - heat - 0.08) / 0.82, 0.0, 1.0)
		var smoke_alpha := sin(PI * smoke_age)
		for i in 3:
			var side := sin(float(i * 5 + seed * 3)) * (2.0 + 2.0 * smoke_age)
			var puff := end + Vector2(side, -4.0 - (8.0 + i * 5.0) * smoke_age)
			var radius := 3.0 + float(i) + 3.0 * smoke_age
			canvas.draw_circle(puff, radius + 3.0,
					Color(0.49, 0.48, 0.46, 0.045 * smoke_alpha))
			canvas.draw_circle(puff, radius,
					Color(0.56, 0.55, 0.53, 0.09 * smoke_alpha))
	if flight_left > 0.0:
		var muzzle := origin * PX
		var head := muzzle + direction * distance * PX
		var tail := head - direction * minf(24.0, head.distance_to(muzzle))
		# A compact moving drop with a short incandescent wake, never a full beam.
		canvas.draw_circle(head, 13.0, Color(1.0, 0.35, 0.04, 0.19))
		canvas.draw_line(tail, head, Color(0.66, 0.11, 0.01, 0.58), 8.0)
		canvas.draw_line(tail + direction * 4.0, head,
				Color(1.0, 0.48, 0.06, 0.94), 4.0)
		canvas.draw_circle(head, 7.0, Color(1.0, 0.32, 0.02, 0.72))
		canvas.draw_circle(head, 4.5, Color(1.0, 0.84, 0.43))
		canvas.draw_circle(head + direction * 1.8, 2.5, Color(1.0, 0.99, 0.92))
		if distance < 0.5:
			var muzzle_alpha := 1.0 - distance / 0.5
			canvas.draw_circle(muzzle, 7.0 * muzzle_alpha + 1.0,
					Color(1.0, 0.42, 0.04, 0.55 * muzzle_alpha))
	if impact_left <= 0.0:
		return
	var progress := 1.0 - impact_left / IMPACT_FLASH
	var opacity := 1.0 - progress
	canvas.draw_circle(end, 16.0 * opacity + 5.0,
			Color(1.0, 0.16, 0.01, 0.24 * opacity))
	canvas.draw_circle(end, 11.0 * opacity + 3.0,
			Color(1.0, 0.42, 0.02, 0.34 * opacity))
	canvas.draw_colored_polygon(_molten_outline(end, 12.0 + 2.0 * progress),
			Color(0.62, 0.07, 0.01, opacity))
	canvas.draw_colored_polygon(_molten_outline(end, 8.0 + 2.0 * progress),
			Color(1.0, 0.42, 0.03, opacity))
	canvas.draw_circle(end, 4.0 * opacity + 1.0,
			Color(1.0, 0.95, 0.65, opacity))
	for i in 3:
		var drip_direction := (-direction).rotated((float(i) - 1.5) * 0.52)
		var drip := end + drip_direction * (9.0 + progress * (9.0 + i * 2.0))
		canvas.draw_circle(drip, 1.5 * opacity + 0.3,
				Color(1.0, 0.37, 0.02, 0.85 * opacity))
	# Hot flecks leave the molten centre in a fan and fade as they cool.
	for i in 10:
		var side := (float(i) - 4.5) / 4.5
		var angle := side * 1.35 + sin(float(i * 7 + seed * 11)) * 0.12
		var spray := (-direction).rotated(angle)
		var travel := 12.0 + progress * (23.0 + float((i * 7) % 5) * 4.0)
		var head := end + spray * travel
		var tail := head - spray * (3.0 + progress * 4.0)
		canvas.draw_line(tail, head,
				Color(1.0, 0.32 + 0.38 * opacity, 0.04, opacity), 1.1 * opacity + 0.25)
		canvas.draw_circle(head, 0.9 * opacity + 0.2,
				Color(1.0, 0.89, 0.42, opacity))


## Uneven outline of the material that splashes and then cools at the impact point.
func _molten_outline(centre: Vector2, radius: float) -> PackedVector2Array:
	var points := PackedVector2Array()
	for i in 12:
		var angle := TAU * float(i) / 12.0
		var irregular := 0.85 + 0.12 * sin(float(i * 5 + seed * 7)) \
				+ 0.08 * cos(float(i * 9 + seed * 3))
		points.append(centre + Vector2.from_angle(angle) * radius * irregular)
	return points
