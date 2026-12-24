extends RefCounted

## One drawn sign per action, shared by the radial menu and the band of the player. `at` is the
## centre and `size` the side of the square the sign fits in.


## Draws the sign of `action`; an action without a sign of its own gets a dot.
static func paint(c: CanvasItem, action: String, at: Vector2, size: float, tint: Color) -> void:
	var u := size * 0.5
	var pen := maxf(size * 0.09, 1.0)
	match action:
		"screen":
			_frame(c, Rect2(at + Vector2(-0.85, -0.7) * u, Vector2(1.7, 1.1) * u), tint, pen)
			c.draw_line(at + Vector2(0, 0.4) * u, at + Vector2(0, 0.75) * u, tint, pen)
			c.draw_line(at + Vector2(-0.4, 0.75) * u, at + Vector2(0.4, 0.75) * u, tint, pen)
		"cargo":
			_crate(c, at, u, tint, pen)
		"pickup", "take_item":
			_crate(c, at + Vector2(0, 0.4) * u, u * 0.6, tint, pen)
			_arrow(c, at + Vector2(0, -0.2) * u, at + Vector2(0, -0.95) * u, tint, pen)
		"release", "place", "drop_item":
			_crate(c, at + Vector2(0, 0.4) * u, u * 0.6, tint, pen)
			_arrow(c, at + Vector2(0, -0.95) * u, at + Vector2(0, -0.25) * u, tint, pen)
		"delivery":
			_crate(c, at + Vector2(-0.35, 0) * u, u * 0.6, tint, pen)
			_arrow(c, at + Vector2(0.3, 0) * u, at + Vector2(1.0, 0) * u, tint, pen)
		"give_item":
			_crate(c, at + Vector2(-0.55, 0.2) * u, u * 0.42, tint, pen)
			c.draw_circle(at + Vector2(0.55, -0.45) * u, u * 0.28, tint)
			c.draw_colored_polygon(PackedVector2Array([at + Vector2(0.15, 0.75) * u,
					at + Vector2(0.3, 0) * u, at + Vector2(0.8, 0) * u,
					at + Vector2(0.95, 0.75) * u]), tint)
		"ramp_button", "cargo_door":
			c.draw_polyline(PackedVector2Array([at + Vector2(-0.9, 0.7) * u,
					at + Vector2(0.9, 0.7) * u, at + Vector2(0.9, -0.5) * u,
					at + Vector2(-0.9, 0.7) * u]), tint, pen, true)
		"exterior", "return", "private_door":
			_frame(c, Rect2(at + Vector2(-0.8, -0.85) * u, Vector2(1.0, 1.7) * u), tint, pen)
			if action == "exterior":
				_arrow(c, at + Vector2(-0.3, 0) * u, at + Vector2(0.95, 0) * u, tint, pen)
			elif action == "return":
				_arrow(c, at + Vector2(0.95, 0) * u, at + Vector2(-0.4, 0) * u, tint, pen)
			else:
				c.draw_circle(at + Vector2(-0.05, 0.05) * u, u * 0.12, tint)
		"port_lift":
			_arrow(c, at + Vector2(-0.4, 0.8) * u, at + Vector2(-0.4, -0.8) * u, tint, pen)
			_arrow(c, at + Vector2(0.4, -0.8) * u, at + Vector2(0.4, 0.8) * u, tint, pen)
		"intercom":
			c.draw_circle(at + Vector2(-0.6, 0) * u, u * 0.22, tint)
			for wave in 3:
				c.draw_arc(at + Vector2(-0.6, 0) * u, u * (0.55 + 0.4 * wave), -0.7, 0.7, 10, tint,
						pen, true)
		"personal_storage":
			_frame(c, Rect2(at + Vector2(-0.6, -0.85) * u, Vector2(1.2, 1.7) * u), tint, pen)
			c.draw_line(at + Vector2(0, -0.85) * u, at + Vector2(0, 0.85) * u, tint, pen)
			for side: float in [-0.2, 0.2]:
				c.draw_circle(at + Vector2(side, 0) * u, u * 0.09, tint)
		"shop_order", "hunts":
			_frame(c, Rect2(at + Vector2(-0.7, -0.25) * u, Vector2(1.4, 1.05) * u), tint, pen)
			c.draw_arc(at + Vector2(0, -0.25) * u, u * 0.4, PI, TAU, 12, tint, pen, true)
		"canteen_order", "galley":
			bowl(c, at, size, tint)
		"canteen_return":
			c.draw_line(at + Vector2(-0.8, 0.6) * u, at + Vector2(0.8, 0.6) * u, tint, pen * 1.6)
			_arrow(c, at + Vector2(0, -0.8) * u, at + Vector2(0, 0.35) * u, tint, pen)
		"sit", "canteen_sit", "clinic_wait":
			c.draw_polyline(PackedVector2Array([at + Vector2(-0.5, -0.85) * u,
					at + Vector2(-0.5, 0.15) * u, at + Vector2(0.5, 0.15) * u,
					at + Vector2(0.5, 0.85) * u]), tint, pen * 1.5, true)
			c.draw_line(at + Vector2(-0.5, 0.15) * u, at + Vector2(-0.5, 0.85) * u, tint, pen * 1.5)
		"stand":
			c.draw_circle(at + Vector2(0, -0.6) * u, u * 0.26, tint)
			c.draw_line(at + Vector2(0, -0.3) * u, at + Vector2(0, 0.85) * u, tint, pen * 3.0)
		"clinic_lie":
			cross(c, at, size, tint)
		"sleep":
			moon(c, at, size, tint)
		"take_uniform", "wear":
			var shirt := PackedVector2Array()
			for corner: Vector2 in [Vector2(-0.35, -0.75), Vector2(0.35, -0.75), Vector2(0.95, -0.3),
					Vector2(0.65, 0.05), Vector2(0.45, -0.1), Vector2(0.45, 0.8), Vector2(-0.45, 0.8),
					Vector2(-0.45, -0.1), Vector2(-0.65, 0.05), Vector2(-0.95, -0.3)]:
				shirt.append(at + corner * u)
			c.draw_colored_polygon(shirt, tint)
		"items":
			for corner: Vector2 in [Vector2(-0.42, -0.42), Vector2(0.42, -0.42),
					Vector2(-0.42, 0.42), Vector2(0.42, 0.42)]:
				c.draw_rect(Rect2(at + (corner - Vector2.ONE * 0.3) * u, Vector2.ONE * 0.6 * u), tint)
		_:
			c.draw_circle(at, u * 0.3, tint)


static func bowl(c: CanvasItem, at: Vector2, size: float, tint: Color) -> void:
	var shape := PackedVector2Array()
	for step in 13:
		shape.append(at + Vector2.from_angle(PI * step / 12.0) * size * 0.42)
	c.draw_colored_polygon(shape, tint)
	for side: float in [-0.18, 0.18]:
		var foot := at + Vector2(side, -0.12) * size
		c.draw_line(foot, foot - Vector2(0.0, size * 0.26), tint, size * 0.075, true)


static func moon(c: CanvasItem, at: Vector2, size: float, tint: Color) -> void:
	var shape := PackedVector2Array()
	for step in 17:
		shape.append(at + Vector2.from_angle(PI * 0.5 + PI * step / 16.0) * size * 0.42)
	for step in range(1, 16):
		var angle := -PI * 0.5 - PI * step / 16.0
		shape.append(at + Vector2(cos(angle) * 0.18, sin(angle) * 0.42) * size)
	c.draw_colored_polygon(shape, tint)


static func cross(c: CanvasItem, at: Vector2, size: float, tint: Color) -> void:
	var arm := Vector2(size * 0.8, size * 0.27)
	c.draw_rect(Rect2(at - arm * 0.5, arm), tint)
	c.draw_rect(Rect2(at - Vector2(arm.y, arm.x) * 0.5, Vector2(arm.y, arm.x)), tint)


static func _frame(c: CanvasItem, box: Rect2, tint: Color, pen: float) -> void:
	c.draw_rect(box, tint, false, pen)


static func _crate(c: CanvasItem, at: Vector2, u: float, tint: Color, pen: float) -> void:
	_frame(c, Rect2(at - Vector2(0.8, 0.7) * u, Vector2(1.6, 1.4) * u), tint, pen)
	c.draw_line(at + Vector2(-0.8, -0.2) * u, at + Vector2(0.8, -0.2) * u, tint, pen)


static func _arrow(c: CanvasItem, from: Vector2, to: Vector2, tint: Color, pen: float) -> void:
	var along := (to - from).normalized()
	var head := pen * 2.6
	c.draw_line(from, to - along * head, tint, pen)
	c.draw_colored_polygon(PackedVector2Array([to, to - along * head + along.orthogonal() * head * 0.8,
			to - along * head - along.orthogonal() * head * 0.8]), tint)
