extends Node2D
## A small wall-mounted practice plate. Damage is local to the current client session.

const MAX_HITS := 3

var hits := 0


func active() -> bool:
	return hits < MAX_HITS


func hit() -> void:
	if not active():
		return
	hits += 1
	queue_redraw()


func _draw() -> void:
	# A dark mounting and a ceramic face distinguish it from a hot impact mark.
	draw_circle(Vector2(3.0, 5.0), 43.0, Color(0.02, 0.03, 0.04, 0.45))
	draw_circle(Vector2.ZERO, 42.0, Color("202b31"))
	if not active():
		draw_circle(Vector2.ZERO, 36.0, Color("343536"))
		draw_colored_polygon(PackedVector2Array([
				Vector2(-30, -18), Vector2(8, -31), Vector2(31, -8),
				Vector2(12, 12), Vector2(-14, 6)]), Color("171b1d"))
		draw_line(Vector2(-25, 20), Vector2(8, -31), Color("d8843b"), 2.0)
		return
	draw_circle(Vector2.ZERO, 36.0, Color("a9b5b4"))
	draw_arc(Vector2.ZERO, 28.0, 0.0, TAU, 48, Color("344b52"), 5.0, true)
	draw_circle(Vector2.ZERO, 17.0, Color("b95b35"))
	draw_circle(Vector2.ZERO, 7.0, Color("e4b66e"))
	if hits >= 1:
		draw_line(Vector2(-23, -10), Vector2(6, 8), Color("353c3d"), 2.0)
		draw_line(Vector2(6, 8), Vector2(17, 26), Color("353c3d"), 1.5)
	if hits >= 2:
		draw_line(Vector2(18, -25), Vector2(-4, 3), Color("353c3d"), 2.0)
		draw_line(Vector2(-4, 3), Vector2(-26, 22), Color("353c3d"), 1.5)
