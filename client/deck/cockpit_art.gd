extends RefCounted
## Built-in flight deck plates, drawn in world pixels along the bridge nose.

const EDGE := Color("0b1118")

static func console(c: CanvasItem, nose: PackedVector2Array, px: float) -> void:
	var middle := Vector2.ZERO
	for p: Vector2 in nose:
		middle += p * px / float(nose.size())
	for index: int in [0, 1, 3, 4]:
		if index >= nose.size() - 1:
			continue
		var a := nose[index] * px
		var b := nose[index + 1] * px
		var along := (b - a).normalized()
		var inward := along.orthogonal()
		if inward.dot(middle - a) < 0.0:
			inward = -inward
		var plate := PackedVector2Array([a + inward * 15, b + inward * 15,
				b + inward * 73, a + inward * 73])
		var shadow := PackedVector2Array()
		for p: Vector2 in plate:
			shadow.append(p + Vector2(5, 8))
		c.draw_colored_polygon(shadow, Color(0, 0, 0, 0.48))
		c.draw_colored_polygon(plate, Color("303c47"))
		var border := plate.duplicate()
		border.append(plate[0])
		c.draw_polyline(border, EDGE, 4.0, true)
		c.draw_line(a + inward * 19, b + inward * 19, Color("85939e"), 3.0, true)
		c.draw_line(a + inward * 69, b + inward * 69, Color("111921"), 7.0, true)
		c.draw_line(a + inward * 65, b + inward * 65, Color("7e8d98"), 2.0, true)
		var length := a.distance_to(b)
		var count := maxi(1, int(length / 36.0))
		for n in count:
			var start := a + along * (float(n) * length / count + 4.0)
			var finish := a + along * (float(n + 1) * length / count - 4.0)
			c.draw_line(start + inward * 37, finish + inward * 37, EDGE, 25.0, true)
			c.draw_line(start + inward * 37, finish + inward * 37, Color("17465d"), 18.0, true)
			c.draw_line(start + inward * 32, finish + inward * 32, Color("448fa8"), 1.5, true)
			c.draw_line(start.lerp(finish, 0.15) + inward * 38,
					start.lerp(finish, 0.8) + inward * 38, Color("65c9e6"), 2.0, true)
			c.draw_line(start.lerp(finish, 0.15) + inward * 43,
					start.lerp(finish, 0.55) + inward * 43, Color("397f9a"), 1.5, true)
			for k in 3:
				var button := start.lerp(finish, 0.2 + k * 0.3) + inward * 57
				c.draw_circle(button, 2.4, Color("e2a35a") if k == 0 else Color("7dcbd2"))
		c.draw_line(a + inward * 21, a + inward * 64, Color("8896a0"), 3.0, true)
		c.draw_line(b + inward * 21, b + inward * 64, Color("171f27"), 3.0, true)
