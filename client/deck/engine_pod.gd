@tool
extends RefCounted
## The drawing of an engine pod: a room whose genre has a `pod` entry, with its armoured frame,
## its pipes, its lamps and the nozzle standing outside the hull. Everything is drawn in the frame
## of the pod, centred on its room, with +x pointing aft; `begin` sets that transform.

const DeckPlan := preload("res://deck/deck_plan.gd")

const PX := 96.0
const OUTLINE := Color("0b0f13")
const AMBER := Color("ffb347")
const BLUE := Color("5ab0ff")
const STEEL := Color("5d6773")
const DARK_STEEL := Color("333a43")
const PIPE := Color("353d47")
const HUB_LIGHT := Color("6fffd2")


## Turns the canvas to the frame of `piece` and returns the half length and half width of its room.
static func begin(c: CanvasItem, plan: DeckPlan, piece: Dictionary) -> Vector2:
	var room: Rect2 = piece.rect
	var aft := plan.outward(room)
	c.draw_set_transform(room.get_center() * PX, aft.angle())
	var size := room.size if aft.y == 0.0 else Vector2(room.size.y, room.size.x)
	return size * PX * 0.5


static func end(c: CanvasItem) -> void:
	c.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


# ---------------------------------------------------------------- outside the hull

## The nozzle: a thick collar, a ring with its hot band, and a ribbed cone.
static func nozzle(c: CanvasItem, half: Vector2, margin: float) -> void:
	var width := (half.y + margin * PX) * 2.0
	var x := half.x + margin * PX - 4.0
	var collar := Rect2(x, -width * 0.43, width * 0.21, width * 0.86)
	var ring := Rect2(collar.end.x, -width * 0.37, width * 0.14, width * 0.74)
	var mouth := ring.end.x + width * 0.3
	var cone := PackedVector2Array([Vector2(ring.end.x, -width * 0.36), Vector2(mouth, -width * 0.30),
			Vector2(mouth, width * 0.30), Vector2(ring.end.x, width * 0.36)])
	var shadow := PackedVector2Array()
	for p in [collar.position, Vector2(ring.end.x, ring.position.y), cone[1], cone[2],
			Vector2(ring.end.x, ring.end.y), Vector2(collar.position.x, collar.end.y)]:
		shadow.append(p + Vector2(14, 24))
	c.draw_colored_polygon(shadow, Color(0, 0, 0, 0.45))
	_drum(c, collar, STEEL)
	for y: float in [-0.29, 0.0, 0.29]:
		c.draw_line(Vector2(collar.position.x, width * y), Vector2(collar.end.x, width * y),
				Color(0, 0, 0, 0.35), 2.0)
	for at: float in [0.14, 0.82]:
		var seam := collar.position.x + collar.size.x * at
		c.draw_line(Vector2(seam, collar.position.y), Vector2(seam, collar.end.y), OUTLINE, 3.0)
		for y: float in [-0.36, -0.16, 0.16, 0.36]:
			c.draw_circle(Vector2(seam + 7.0, width * y), 3.0, Color("c3ccd5"))
	_drum(c, ring, DARK_STEEL.lightened(0.14))
	c.draw_line(Vector2(ring.position.x + ring.size.x * 0.4, ring.position.y),
			Vector2(ring.position.x + ring.size.x * 0.4, ring.end.y), OUTLINE, 3.0)
	c.draw_colored_polygon(cone, DARK_STEEL)
	for i in 9:
		var share := (i + 0.5) / 9.0
		var from := cone[0].lerp(cone[3], share)
		var to := cone[1].lerp(cone[2], share)
		var lit := 1.0 - absf(share - 0.35) * 1.4
		c.draw_line(from, to, OUTLINE, width * 0.050)
		c.draw_line(from, to, Color("4a525c").lerp(Color("a3adb8"), clampf(lit, 0.0, 1.0)),
				width * 0.032)
	var closed := cone.duplicate()
	closed.append(cone[0])
	c.draw_polyline(closed, OUTLINE, 3.0, true)
	c.draw_line(cone[1], cone[2], Color("8d98a4"), 7.0)


## The hot band at the root of the cone, on an unshaded layer.
static func nozzle_glow(c: CanvasItem, half: Vector2, margin: float, pulse: float) -> void:
	var width := (half.y + margin * PX) * 2.0
	var x := half.x + margin * PX - 4.0 + width * 0.35
	var band := Rect2(x - width * 0.045, -width * 0.36, width * 0.05, width * 0.72)
	for i in 4:
		c.draw_rect(band.grow_individual(i * 5.0, 0.0, i * 5.0, 0.0), Color(AMBER, 0.09 * pulse))
	c.draw_rect(band, Color(AMBER, 0.8 * pulse))
	c.draw_rect(Rect2(band.position.x + band.size.x * 0.3, band.position.y + width * 0.12,
			band.size.x * 0.4, band.size.y - width * 0.40), Color(1.0, 0.92, 0.70, 0.8 * pulse))


## The jet leaving the nozzle in flight, on an additive layer: longer and brighter as `share`, the
## part of the highest thrust, rises; `time` in seconds makes it flicker.
static func plume(c: CanvasItem, half: Vector2, margin: float, share: float, time: float) -> void:
	var width := (half.y + margin * PX) * 2.0
	var mouth := half.x + margin * PX - 4.0 + width * 0.65
	var power := sqrt(share)
	var flicker := 1.0 + 0.035 * sin(time * 31.0) + 0.025 * sin(time * 53.0 + 1.7)
	var length := width * (0.8 + 2.4 * power) * flicker
	# Outer halo, hot sheath, white core: each fades to nothing towards its tip.
	for jet: Array in [[0.36, 1.0, Color(BLUE, 0.45)], [0.24, 0.78, Color(0.55, 0.82, 1.0, 0.7)],
			[0.11, 0.5, Color(0.95, 0.98, 1.0, 0.9)]]:
		var root: float = width * float(jet[0])
		var reach: float = length * float(jet[1])
		var colour: Color = jet[2]
		colour.a *= 0.45 + 0.55 * power
		var faded := Color(colour, 0.0)
		var middle := Color(colour, colour.a * 0.55)
		c.draw_polygon(PackedVector2Array([Vector2(mouth, -root),
				Vector2(mouth + reach * 0.35, -root * 0.82), Vector2(mouth + reach, 0.0),
				Vector2(mouth + reach * 0.35, root * 0.82), Vector2(mouth, root)]),
				PackedColorArray([colour, middle, faded, middle, colour]))
	for i in 3:
		var at := mouth + length * (0.13 + 0.14 * i)
		var size := width * (0.085 - 0.018 * i) * flicker
		c.draw_colored_polygon(PackedVector2Array([Vector2(at - size * 1.4, 0.0),
				Vector2(at, -size), Vector2(at + size * 1.4, 0.0), Vector2(at, size)]),
				Color(0.9, 0.97, 1.0, (0.5 - 0.12 * i) * power))
	c.draw_rect(Rect2(mouth - 8.0, -width * 0.29, 16.0, width * 0.58),
			Color(0.80, 0.92, 1.0, 0.35 + 0.45 * power))


## The dark structure joining two pods that face each other across a narrow gap.
static func web(c: CanvasItem, a: Rect2, b: Rect2) -> void:
	var top: Rect2 = a if a.position.y < b.position.y else b
	var bottom: Rect2 = b if top == a else a
	var gap := Rect2(top.position.x, top.end.y - 6.0, top.size.x - PX * 0.3,
			bottom.position.y - top.end.y + 12.0)
	c.draw_rect(gap, Color("23272d"))
	c.draw_rect(gap, OUTLINE, false, 3.0)
	for y: float in [0.3, 0.7]:
		c.draw_line(Vector2(gap.position.x, gap.position.y + gap.size.y * y),
				Vector2(gap.end.x, gap.position.y + gap.size.y * y), Color("383e47"), 7.0)
	var x := gap.position.x + PX * 0.5
	while x < gap.end.x - 8.0:
		c.draw_rect(Rect2(x, gap.position.y + 8.0, 10.0, gap.size.y - 16.0), Color("454d57"))
		x += PX * 0.9


## The amber strips of the structure between two pods, on an unshaded layer.
static func web_lamps(c: CanvasItem, a: Rect2, b: Rect2) -> void:
	var top: Rect2 = a if a.position.y < b.position.y else b
	var bottom: Rect2 = b if top == a else a
	var middle := (top.end.y + bottom.position.y) * 0.5
	for share: float in [0.2, 0.55]:
		_lamp(c, Vector2(top.position.x + top.size.x * share, middle), Vector2(52, 7), AMBER, 0.9)


# ---------------------------------------------------------------- inside the room

## The pipe runs along the walls, broken before the door of the fore wall, and the exhaust duct
## from the turbine to the aft wall.
static func pipes(c: CanvasItem, half: Vector2, turbine_edge: float) -> void:
	var left := -half.x + 33.0
	var right := half.x - 32.0
	var far := half.y - 31.0
	var door := PX * 0.66
	for side: float in [-1.0, 1.0]:
		_pipe(c, [Vector2(left, side * door), Vector2(left, side * (far - 20.0)),
				Vector2(left + 22.0, side * far), Vector2(right - 58.0, side * far),
				Vector2(right - 38.0, side * (far - 20.0)), Vector2(right - 38.0, side * PX * 0.5)],
				26.0)
		_pipe(c, [Vector2(left + 34.0, side * door), Vector2(left + 34.0, side * (far - 40.0)),
				Vector2(left + 52.0, side * (far - 28.0)), Vector2(-half.x * 0.25, side * (far - 28.0))],
				13.0)
	_pipe(c, [Vector2(right, -far + 14.0), Vector2(right, far - 14.0)], 30.0)
	var duct := Rect2(turbine_edge - 14.0, -PX * 0.55, half.x - 12.0 - turbine_edge + 14.0,
			PX * 1.1)
	_drum(c, duct, DARK_STEEL.lightened(0.08))
	for at: float in [0.3, 0.75]:
		var flange := Rect2(duct.position.x + duct.size.x * at - 7.0, duct.position.y - 8.0, 14.0,
				duct.size.y + 16.0)
		_drum(c, flange, STEEL)


static func _pipe(c: CanvasItem, path: Array, width: float) -> void:
	var line := PackedVector2Array(path)
	var shadow := PackedVector2Array()
	for p in line:
		shadow.append(p + Vector2(5, 7))
	c.draw_polyline(shadow, Color(0, 0, 0, 0.4), width + 3.0, true)
	c.draw_polyline(line, OUTLINE, width + 4.0, true)
	for p in line:
		c.draw_circle(p, (width + 4.0) * 0.5, OUTLINE)
	c.draw_polyline(line, PIPE, width, true)
	for p in line:
		c.draw_circle(p, width * 0.5, PIPE)
	c.draw_polyline(line, Color(1, 1, 1, 0.20), width * 0.22, true)
	for i in line.size() - 1:
		if line[i].distance_to(line[i + 1]) < 40.0:
			continue
		var along := (line[i + 1] - line[i]).normalized()
		var across := along.orthogonal() * (width * 0.5 + 3.0)
		for at: Vector2 in [line[i] + along * 10.0, line[i + 1] - along * 10.0]:
			c.draw_line(at - across, at + across, OUTLINE, 9.0)
			c.draw_line(at - across * 0.9, at + across * 0.9, STEEL, 5.0)


## A cylinder lying along x: dark flanks and a highlight above its axis.
static func _drum(c: CanvasItem, r: Rect2, colour: Color) -> void:
	c.draw_rect(r.grow(3.0), OUTLINE)
	var shades := [-0.45, -0.15, 0.25, 0.05, -0.25, -0.50]
	for i in shades.size():
		var shade: float = shades[i]
		c.draw_rect(Rect2(r.position.x, r.position.y + r.size.y * i / shades.size(), r.size.x,
				r.size.y / shades.size() + 1.0),
				colour.lightened(shade) if shade > 0.0 else colour.darkened(-shade))


## The turbine seen from above: square bed, thick ring, eight blades and the hub.
static func turbine(c: CanvasItem, r: Rect2) -> void:
	var at := r.get_center()
	var radius := minf(r.size.x, r.size.y) * 0.5
	var bed := PackedVector2Array()
	for k in 8:
		bed.append(at + Vector2.from_angle(TAU * (k + 0.5) / 8.0) * radius * 1.12)
	var shadow := PackedVector2Array()
	for p in bed:
		shadow.append(p + Vector2(9, 14))
	c.draw_colored_polygon(shadow, Color(0, 0, 0, 0.45))
	c.draw_colored_polygon(bed, Color("2b323b"))
	bed.append(bed[0])
	c.draw_polyline(bed, OUTLINE, 3.0, true)
	for k in 4:
		var corner := at + Vector2.from_angle(TAU * (k + 0.5) / 4.0) * radius * 1.02
		c.draw_circle(corner, 9.0, OUTLINE)
		c.draw_circle(corner, 6.0, STEEL)
	c.draw_circle(at, radius, OUTLINE)
	c.draw_circle(at, radius - 3.0, Color("6c7681"))
	c.draw_arc(at, radius - 8.0, PI * 0.9, PI * 1.75, 40, Color("c2ccd6"), 5.0, true)
	c.draw_circle(at, radius * 0.84, OUTLINE)
	c.draw_circle(at, radius * 0.80, Color("4b545f"))
	c.draw_circle(at, radius * 0.72, Color("12161c"))
	for k in 16:
		c.draw_circle(at + Vector2.from_angle(TAU * k / 16.0) * radius * 0.90, 2.5, OUTLINE)
	for k in 8:
		var from := TAU * k / 8.0
		var blade := PackedVector2Array([at + Vector2.from_angle(from + 0.05) * radius * 0.16,
				at + Vector2.from_angle(from + 0.06) * radius * 0.71,
				at + Vector2.from_angle(from + 0.50) * radius * 0.71,
				at + Vector2.from_angle(from + 0.16) * radius * 0.16])
		c.draw_colored_polygon(blade, Color("333b45"))
		var spoke := Vector2.from_angle(from)
		c.draw_line(at + spoke * radius * 0.18, at + spoke * radius * 0.73, OUTLINE, 8.0, true)
		c.draw_line(at + spoke * radius * 0.18, at + spoke * radius * 0.73, Color("9aa5b1"), 4.0,
				true)
	c.draw_circle(at, radius * 0.23, OUTLINE)
	c.draw_circle(at, radius * 0.20, Color("9da8b4"))
	c.draw_circle(at, radius * 0.12, Color("333c46"))


# ---------------------------------------------------------------- frame and lamps

## The armoured frame over the three outer walls, chamfered at the four corners.
static func frame(c: CanvasItem, half: Vector2, margin: float, chamfer: float) -> void:
	var inner := half - Vector2.ONE * DeckPlan.WALL * PX * 0.5
	var outer := half + Vector2.ONE * margin * PX
	var cut := chamfer * PX
	var fore := -half.x - DeckPlan.WALL * PX * 0.5
	for side: float in [-1.0, 1.0]:
		var bar := [Vector2(fore + cut * 0.6, side * outer.y), Vector2(outer.x - cut, side * outer.y),
				Vector2(inner.x - cut * 0.7, side * inner.y), Vector2(fore + cut * 0.6, side * inner.y)]
		_plate(c, bar, STEEL)
		_plate(c, [Vector2(outer.x - cut, side * outer.y), Vector2(outer.x, side * (outer.y - cut)),
				Vector2(inner.x, side * (inner.y - cut * 0.7)),
				Vector2(inner.x - cut * 0.7, side * inner.y)], STEEL.lightened(0.12))
		_plate(c, [Vector2(fore, side * (inner.y - cut * 0.4)), Vector2(fore, side * (outer.y - cut * 0.6)),
				Vector2(fore + cut * 0.6, side * outer.y), Vector2(fore + cut * 0.6, side * inner.y)],
				STEEL.darkened(0.12))
		var x := fore + PX * 1.0
		while x < outer.x - cut - PX * 0.3:
			c.draw_line(Vector2(x, side * outer.y), Vector2(x, side * inner.y), OUTLINE, 3.0)
			c.draw_circle(Vector2(x - 7.0, side * (inner.y + 9.0)), 3.0, Color("c3ccd5"))
			c.draw_circle(Vector2(x + 7.0, side * (inner.y + 9.0)), 3.0, Color("c3ccd5"))
			x += PX * 0.9
	var aft := [Vector2(outer.x, -outer.y + cut), Vector2(outer.x, outer.y - cut),
			Vector2(inner.x, inner.y - cut * 0.7), Vector2(inner.x, -inner.y + cut * 0.7)]
	_plate(c, aft, STEEL)
	for y: float in [-0.34, 0.34]:
		c.draw_line(Vector2(inner.x, half.y * y * 2.0), Vector2(outer.x, half.y * y * 2.0), OUTLINE,
				3.0)


static func _plate(c: CanvasItem, points: Array, colour: Color) -> void:
	var shape := PackedVector2Array(points)
	c.draw_colored_polygon(shape, colour)
	c.draw_line(shape[0], shape[1], colour.lightened(0.35), 4.0, true)
	shape.append(shape[0])
	c.draw_polyline(shape, OUTLINE, 2.5, true)


## The light in the turbine hub, on an unshaded layer.
static func hub_light(c: CanvasItem, at: Vector2) -> void:
	for i in range(3, 0, -1):
		c.draw_circle(at, 4.0 + i * 4.0, Color(HUB_LIGHT, 0.08))
	c.draw_circle(at, 6.0, HUB_LIGHT)
	c.draw_circle(at - Vector2(1.5, 1.5), 2.5, Color.WHITE)


## The amber and blue lamps, on an unshaded layer.
static func lamps(c: CanvasItem, half: Vector2, margin: float, pulse: float) -> void:
	var outer := half + Vector2.ONE * margin * PX
	for side: float in [-1.0, 1.0]:
		var frame_y := side * (outer.y + half.y - DeckPlan.WALL * PX * 0.5) * 0.5
		_lamp(c, Vector2(-half.x * 0.1, frame_y), Vector2(70, 10), AMBER, pulse)
		_lamp(c, Vector2(-half.x * 0.1, side * (half.y - 31.0)), Vector2(64, 17), AMBER, pulse)
		_lamp(c, Vector2(half.x * 0.56, side * (half.y - 49.0)), Vector2(44, 18), BLUE, 1.0)
		_lamp(c, Vector2(half.x * 0.45, frame_y), Vector2(44, 4), Color("cfe6ff"), 0.8)
	_lamp(c, Vector2(outer.x - 11.0, -half.y * 0.45), Vector2(4, 34), BLUE, 0.8)
	_lamp(c, Vector2(outer.x - 11.0, half.y * 0.45), Vector2(4, 34), BLUE, 0.8)


static func _lamp(c: CanvasItem, at: Vector2, size: Vector2, colour: Color, strength: float) -> void:
	var r := Rect2(at - size * 0.5, size)
	for i in range(3, 0, -1):
		c.draw_rect(r.grow(i * 5.0), Color(colour, 0.07 * strength))
	c.draw_rect(r.grow(2.0), OUTLINE)
	c.draw_rect(r, Color(colour, strength))
	c.draw_rect(r.grow(-minf(size.x, size.y) * 0.3), Color(1, 1, 1, 0.65 * strength))
