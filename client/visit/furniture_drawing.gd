extends RefCounted
## The furniture of a port visit seen from above, drawn by kind (specs/noyau/visite-d-un-port.md).

const KINDS := ["altar", "banquette", "basin", "berth", "console", "container", "counter", "crate",
		"desk", "dining_table", "galley", "lockers", "machine", "marking", "mat", "planter",
		"seat", "shelf", "stall", "table"]
const EDGE := Color("12161b")
const WOOD := Color("9c6b47")
const METAL := Color("5d6977")
const CLOTH := Color("8a5a63")
const LIT := Color("5fe0f0")
const GOODS := [Color("e8a35c"), Color("7fc8a9"), Color("c9787f"), Color("7e9fd6")]


## `r` is the footprint on the canvas, in pixels.
static func paint(c: CanvasItem, kind: String, r: Rect2, variant: int) -> void:
	var tint: Color = GOODS[variant % GOODS.size()]
	match kind:
		"marking":
			var radius := minf(r.size.x, r.size.y) * 0.5
			c.draw_arc(r.get_center(), radius, 0.0, TAU, 48, Color(1, 1, 1, 0.3), 4.0)
			c.draw_arc(r.get_center(), radius * 0.4, 0.0, TAU, 32, Color(1, 1, 1, 0.3), 3.0)
		"mat":
			c.draw_rect(r, Color("3f6a8a"))
		"seat":
			c.draw_circle(r.get_center(), minf(r.size.x, r.size.y) * 0.5, CLOTH)
			c.draw_circle(r.get_center(), minf(r.size.x, r.size.y) * 0.3, CLOTH.lightened(0.2))
		"table":
			var felt := Color("2f7a55") if variant == 1 else WOOD
			if is_equal_approx(r.size.x, r.size.y):
				c.draw_circle(r.get_center(), r.size.x * 0.5, EDGE)
				c.draw_circle(r.get_center(), r.size.x * 0.5 - 2.0, felt)
			else:
				_box(c, r, felt)
		"counter", "dining_table":
			_box(c, r, WOOD)
			_box(c, r.grow(-4.0), WOOD.lightened(0.2))
		"desk":
			_box(c, r, METAL)
			c.draw_rect(Rect2(r.get_center() - Vector2(7, 5), Vector2(14, 10)), LIT)
		"console":
			_box(c, r, METAL.darkened(0.3))
			for part: Rect2 in _parts(r.grow(-3.0), 24.0):
				c.draw_rect(part.grow(-2.0), Color(LIT, 0.8))
		"shelf":
			_box(c, r, METAL.darkened(0.2))
			var parts := _parts(r.grow(-3.0), 16.0)
			for i in parts.size():
				c.draw_rect(parts[i].grow(-1.5), GOODS[(i + variant) % GOODS.size()])
		"stall":
			_box(c, r, WOOD)
			var stripes := _parts(r.grow(-3.0), 12.0)
			for i in stripes.size():
				c.draw_rect(stripes[i], tint if i % 2 == 0 else Color("d8dee4"))
		"lockers":
			for part: Rect2 in _parts(r, 20.0):
				_box(c, part, METAL)
		"banquette":
			_box(c, r, CLOTH)
		"berth":
			_box(c, r, Color("aab6c2"))
			var pillow := _parts(r.grow(-4.0), minf(r.size.x, r.size.y) * 0.6)[0]
			c.draw_rect(pillow, Color("eef2f5"))
		"crate":
			_box(c, r, Color("b58a4f"))
			c.draw_line(r.position, r.end, EDGE, 2.0)
			c.draw_line(Vector2(r.end.x, r.position.y), Vector2(r.position.x, r.end.y), EDGE, 2.0)
		"container":
			_box(c, r, tint.darkened(0.3))
			for part: Rect2 in _parts(r.grow(-4.0), 14.0):
				c.draw_rect(part.grow(-3.0), tint.darkened(0.45))
		"galley":
			_box(c, r, METAL.lightened(0.2))
			for part: Rect2 in _parts(r.grow(-3.0), 32.0):
				c.draw_circle(part.get_center(), minf(part.size.x, part.size.y) * 0.3, EDGE)
		"machine":
			_box(c, r, METAL)
			c.draw_circle(r.get_center(), minf(r.size.x, r.size.y) * 0.3, METAL.darkened(0.4))
			c.draw_circle(r.get_center(), 3.0, tint)
		"basin":
			_box(c, r, Color("aab6c2"))
			c.draw_rect(r.grow(-6.0), Color("3f8fb5"))
		"planter":
			_box(c, r, Color("4a3b2c"))
			for part: Rect2 in _parts(r.grow(-3.0), 16.0):
				c.draw_circle(part.get_center(), minf(part.size.x, part.size.y) * 0.4, Color("5fa45f"))
		"altar":
			_box(c, r, Color("cfc8b8"))
			c.draw_circle(r.get_center(), 5.0, Color("ffd88a"))
		_:
			_box(c, r, METAL)


static func _box(c: CanvasItem, r: Rect2, colour: Color) -> void:
	c.draw_rect(r, colour)
	c.draw_rect(r, EDGE, false, 1.5)


## `r` cut along its longer side into parts of about `length` pixels.
static func _parts(r: Rect2, length: float) -> Array[Rect2]:
	var across := r.size.x >= r.size.y
	var long := r.size.x if across else r.size.y
	var count := maxi(roundi(long / length), 1)
	var parts: Array[Rect2] = []
	for i in count:
		var step := long / count
		if across:
			parts.append(Rect2(r.position + Vector2(i * step, 0.0), Vector2(step, r.size.y)))
		else:
			parts.append(Rect2(r.position + Vector2(0.0, i * step), Vector2(r.size.x, step)))
	return parts
