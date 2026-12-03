extends Node2D
## Throwaway mock-up: draws the vessel from `ship.gd` with code alone. Lit layers receive the 2D
## lights; the glow layer (screens, lamps) stays bright in the dark.

const Layer := preload("res://layer.gd")
const Ship := preload("res://ship.gd")
const Materials := preload("res://materials.gd")

const PX := 96.0
const CYAN := Color("5fe0f0")
const AMBER := Color("ffb347")
const GREEN := Color("63e6a0")
const OUTLINE := Color("0b0f13")

var ship: Ship
var materials: Materials
var _glow: Node2D
var _props: Node2D
var _time := 0.0


func build(model: Ship) -> void:
	ship = model
	materials = Materials.new()
	_layer(_paint_hull, -10)
	_layer(_paint_floors, -8)
	_props = _layer(_paint_props, 0)
	_layer(_paint_walls, 8)
	var unshaded := CanvasItemMaterial.new()
	unshaded.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_glow = _layer(_paint_glow, 2)
	_glow.material = unshaded
	_add_occluders()


## How hard the engines push, from 0 to 1.
var drive := 1.0


func redraw_props() -> void:
	_props.queue_redraw()


func _process(delta: float) -> void:
	_time += delta
	for prop: Dictionary in ship.props:
		var wanted := 1.0 if prop.opened else 0.0
		if not is_equal_approx(prop.open, wanted):
			prop.open = move_toward(prop.open, wanted, delta * 2.8)
			_props.queue_redraw()
	if _glow != null:
		_glow.queue_redraw()


func _layer(painter: Callable, z: int) -> Node2D:
	var node := Layer.new()
	node.painter = painter
	node.z_index = z
	node.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	node.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	add_child(node)
	return node


## Walls stop light: the occluder is thinner than the wall, whose lit faces stay visible.
func _add_occluders() -> void:
	for i in (0 if ship.single_room else Ship.NOSE.size() - 1):
		var a := Ship.NOSE[i] * PX
		var b := Ship.NOSE[i + 1] * PX
		var side := (b - a).orthogonal().normalized() * 3.0
		var slant := LightOccluder2D.new()
		var polygon := OccluderPolygon2D.new()
		polygon.polygon = PackedVector2Array([a + side, b + side, b - side, a - side])
		slant.occluder = polygon
		add_child(slant)
	for wall in ship.walls:
		var r := _px(wall)
		var inset := Vector2(0.0, r.size.y * 0.34) if r.size.x > r.size.y \
				else Vector2(r.size.x * 0.34, 0.0)
		r = Rect2(r.position + inset, r.size - inset * 2.0)
		var occluder := LightOccluder2D.new()
		var shape := OccluderPolygon2D.new()
		shape.polygon = PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end,
				Vector2(r.position.x, r.end.y)])
		occluder.occluder = shape
		add_child(occluder)


# ---------------------------------------------------------------- helpers

func _px(r: Rect2) -> Rect2:
	return Rect2(r.position * PX, r.size * PX)


func _box(c: CanvasItem, r: Rect2, colour: Color, radius := 6.0, border := OUTLINE,
		width := 2) -> void:
	var style := StyleBoxFlat.new()
	style.bg_color = colour
	style.set_corner_radius_all(int(radius))
	style.border_color = border
	style.set_border_width_all(width)
	style.anti_aliasing = true
	c.draw_style_box(style, r)


## A soft contact shadow, offset away from the light of the room.
func _shadow(c: CanvasItem, r: Rect2, radius := 10.0, depth := 14.0) -> void:
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0, 0, 0, 0.30)
	style.set_corner_radius_all(int(radius))
	style.shadow_color = Color(0, 0, 0, 0.42)
	style.shadow_size = int(depth)
	style.shadow_offset = Vector2(5, 8)
	c.draw_style_box(style, r)


func _gradient_quad(c: CanvasItem, a: Vector2, b: Vector2, inward: Vector2, alpha: float) -> void:
	var dark := Color(0, 0, 0, alpha)
	var clear := Color(0, 0, 0, 0)
	c.draw_polygon(PackedVector2Array([a, b, b + inward, a + inward]),
			PackedColorArray([dark, dark, clear, clear]))


# ---------------------------------------------------------------- hull and floors

func _paint_hull(c: CanvasItem) -> void:
	if ship.single_room:
		return
	var points := PackedVector2Array()
	var uvs := PackedVector2Array()
	for p: Vector2 in Ship.HULL:
		points.append(p * PX)
		uvs.append(p * PX / float(Materials.TILE))
	var shadow := PackedVector2Array()
	for p in points:
		shadow.append(p + Vector2(26, 34))
	c.draw_colored_polygon(shadow, Color(0, 0, 0, 0.5))
	# Engines, under the stern plating.
	for y: float in [1.4, 4.9]:
		_box(c, Rect2(Vector2(22.6, y) * PX, Vector2(1.0, 1.7) * PX), Color("333b44"), 22.0)
		for i in 4:
			c.draw_rect(Rect2(Vector2(22.9 + i * 0.16, y + 0.05) * PX, Vector2(0.07, 1.6) * PX),
					Color("20262d"))
	c.draw_polygon(points, PackedColorArray([Color.WHITE]), uvs, materials.textures.hull)
	var closed := points.duplicate()
	closed.append(points[0])
	c.draw_polyline(closed, Color("8d99a6"), 7.0, true)
	c.draw_polyline(closed, OUTLINE, 2.0, true)
	# Radiator fins along the hold.
	for y: float in [-0.55, 8.2]:
		for i in 22:
			_box(c, Rect2(Vector2(10.0 + i * 0.3, y) * PX, Vector2(0.18, 0.36) * PX),
					Color("2a3038"), 3.0)
	# Water tanks in the volume the compact cabin frees: shielding for the berths.
	for i in 3:
		var tank := Rect2(Vector2(5.3 + i * 1.17, 0.85) * PX, Vector2(1.05, 0.95) * PX)
		_box(c, tank.grow(5.0), Color("1b2127"), 30.0)
		_box(c, tank, Color("4f7482"), 28.0)
		for t: float in [0.28, 0.72]:
			c.draw_rect(Rect2(tank.position + Vector2(tank.size.x * t - 5, -4),
					Vector2(10, tank.size.y + 8)), Color("2c353d"))
		c.draw_line(tank.position + Vector2(16, 18), tank.position + Vector2(tank.size.x - 16, 18),
				Color(1, 1, 1, 0.20), 6.0)
	c.draw_line(Vector2(5.4, 1.88) * PX, Vector2(8.6, 1.88) * PX, Color("6f8a94"), 6.0)

func _paint_floors(c: CanvasItem) -> void:
	for piece: Dictionary in ship.pieces:
		var r := _px(piece.rect)
		c.draw_texture_rect(materials.textures[piece.kind], r, true)
		var reach := PX * 0.55
		var a := r.position
		var b := Vector2(r.end.x, r.position.y)
		var d := Vector2(r.position.x, r.end.y)
		_gradient_quad(c, a, b, Vector2(0, reach), 0.55)
		_gradient_quad(c, a, d, Vector2(reach, 0), 0.50)
		_gradient_quad(c, b, r.end, Vector2(-reach, 0), 0.38)
		_gradient_quad(c, d, r.end, Vector2(0, -reach), 0.32)
	if not ship.single_room:
		_paint_nose_floor(c)


func _paint_nose_floor(c: CanvasItem) -> void:
	var origin: Vector2 = (Ship.PIECES[0].rect as Rect2).position * PX
	var points := PackedVector2Array()
	var uvs := PackedVector2Array()
	for p: Vector2 in Ship.NOSE:
		points.append(p * PX)
		uvs.append((p * PX - origin) / float(Materials.TILE))
	c.draw_polygon(points, PackedColorArray([Color.WHITE]), uvs, materials.textures.bridge)
	var middle := Vector2(-0.4, 4.0) * PX
	for i in Ship.NOSE.size() - 1:
		var a := Ship.NOSE[i] * PX
		var b := Ship.NOSE[i + 1] * PX
		var inward := (b - a).orthogonal().normalized() * PX * 0.35
		if inward.dot(middle - a) < 0.0:
			inward = -inward
		_gradient_quad(c, a, b, inward, 0.45)
	# Sill of the bay and the guide arc behind the pilot.
	c.draw_line(Vector2(0.0, 2.1) * PX, Vector2(0.0, 5.9) * PX, Color("171c21"), 12.0)
	c.draw_line(Vector2(0.0, 2.1) * PX, Vector2(0.0, 5.9) * PX, Color(0.85, 0.68, 0.2, 0.6), 4.0)
	c.draw_arc(ship.pilot_seat * PX, PX * 0.72, -1.15, 1.15, 48,
			Color(0.55, 0.75, 0.85, 0.28), 4.0, true)


# ---------------------------------------------------------------- walls

func _paint_walls(c: CanvasItem) -> void:
	if not ship.single_room:
		_paint_nose_walls(c)
	for wall in ship.walls:
		_shadow(c, _px(wall), 4.0, 12.0)
	for wall in ship.walls:
		var r := _px(wall)
		c.draw_rect(r.grow(2.0), OUTLINE)
	for wall in ship.walls:
		var r := _px(wall)
		c.draw_texture_rect(materials.textures.wall, r, true)
		var horizontal := r.size.x > r.size.y
		if horizontal:
			c.draw_rect(Rect2(r.position, Vector2(r.size.x, 4)), Color(1, 1, 1, 0.16))
			c.draw_rect(Rect2(Vector2(r.position.x, r.end.y - 5), Vector2(r.size.x, 5)),
					Color(0, 0, 0, 0.35))
		else:
			c.draw_rect(Rect2(r.position, Vector2(4, r.size.y)), Color(1, 1, 1, 0.12))
			c.draw_rect(Rect2(Vector2(r.end.x - 5, r.position.y), Vector2(5, r.size.y)),
					Color(0, 0, 0, 0.30))


## The bay's walls; the glazed ones show the canopy edge-on, as seen from above.
func _paint_nose_walls(c: CanvasItem) -> void:
	var width := Ship.NOSE_WALL * PX
	var line := PackedVector2Array()
	for p: Vector2 in Ship.NOSE:
		line.append(p * PX)
	var shadow := PackedVector2Array()
	for p in line:
		shadow.append(p + Vector2(5, 8))
	c.draw_polyline(shadow, Color(0, 0, 0, 0.4), width + 6.0, true)
	for i in line.size() - 1:
		var a := line[i]
		var b := line[i + 1]
		c.draw_line(a, b, OUTLINE, width + 4.0, true)
		if i in Ship.GLAZED:
			c.draw_line(a, b, Color("33586b"), width - 2.0, true)
			c.draw_line(a.lerp(b, 0.12), a.lerp(b, 0.55), Color(0.75, 0.92, 1.0, 0.55), 4.0, true)
		else:
			c.draw_line(a, b, Color("8f9cab"), width - 2.0, true)
	for p in line:
		c.draw_circle(p, width * 0.62, OUTLINE)
		c.draw_circle(p, width * 0.46, Color("a5b1be"))


# ---------------------------------------------------------------- furniture

func _paint_props(c: CanvasItem) -> void:
	if not ship.single_room:
		_console(c)
	for prop: Dictionary in ship.props:
		var r := _px(prop.rect)
		match prop.kind:
			"seat":
				_seat(c, r.get_center())
			"bank":
				_bank(c, r, prop.variant)
			"berth":
				_berth(c, r, prop.variant, prop.open)
			"table":
				_table(c, r, prop.open, prop.meals)
			"lockers":
				_lockers(c, r)
			"wetcell":
				_wetcell(c, r)
			"marking":
				_marking(c, r)
			"container":
				_container(c, r, prop.variant)
			"crate":
				_crate(c, r, prop.variant)
			"galley":
				_galley(c, r)
			"tank":
				_tank(c, r)
			"reactor":
				_reactor(c, r)
			"thruster":
				_thruster(c, r, prop.variant)
			"post":
				_post(c, r)


func _console(c: CanvasItem) -> void:
	var shape := PackedVector2Array()
	var shadow := PackedVector2Array()
	for p: Vector2 in Ship.CONSOLE:
		shape.append(p * PX)
		shadow.append(p * PX + Vector2(8, 11))
	c.draw_colored_polygon(shadow, Color(0, 0, 0, 0.45))
	c.draw_colored_polygon(shape, Color("4a5460"))
	var closed := shape.duplicate()
	closed.append(shape[0])
	c.draw_polyline(closed, OUTLINE, 3.0, true)


## The three screens and the lamps of the pilot's console, along its segments.
func _paint_console_glow(c: CanvasItem) -> void:
	var path: Array[Vector2] = [Vector2(-0.72, 2.77), Vector2(-1.16, 3.31),
			Vector2(-1.16, 4.69), Vector2(-0.72, 5.23)]
	for i in 3:
		var a := path[i] * PX
		var b := path[i + 1] * PX
		var length := a.distance_to(b) - 14.0
		c.draw_set_transform((a + b) * 0.5, (b - a).angle() - PI * 0.5, Vector2.ONE)
		_screen(c, Rect2(-12, -length * 0.5, 24, length), CYAN if i != 2 else AMBER, i + 3)
		c.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	for i in 2:
		_led(c, path[i + 1] * PX + Vector2(14, 0), GREEN if i == 0 else AMBER, i)


func _seat(c: CanvasItem, at: Vector2) -> void:
	c.draw_circle(at + Vector2(6, 9), PX * 0.36, Color(0, 0, 0, 0.4))
	c.draw_circle(at, PX * 0.16, Color("1b2127"))
	_box(c, Rect2(at - Vector2(30, 32), Vector2(58, 64)), Color("414b57"), 20.0)
	_box(c, Rect2(at - Vector2(22, 22), Vector2(38, 44)), Color("5a4a3a"), 12.0)
	_box(c, Rect2(at + Vector2(20, -34), Vector2(20, 68)), Color("343d47"), 10.0)
	for side: float in [-40.0, 28.0]:
		_box(c, Rect2(at + Vector2(-24, side), Vector2(40, 12)), Color("29313a"), 5.0)


func _bank(c: CanvasItem, r: Rect2, variant: int) -> void:
	_shadow(c, r)
	_box(c, r, Color("424c58"), 8.0)
	var count := int(r.size.x / 62.0)
	for i in count:
		var cell := Rect2(r.position + Vector2(10 + i * (r.size.x - 14) / count, 9),
				Vector2((r.size.x - 14) / count - 8, r.size.y - 18))
		_box(c, cell, Color("20272f"), 4.0)
		if (i + variant) % 3 == 0:
			for k in 4:
				c.draw_rect(Rect2(cell.position + Vector2(6, 6 + k * 8),
						Vector2(cell.size.x - 12, 3)), Color("46525e"))


## A stack of three berths seen from above: the top one, the ladder and the stack under it.
func _berth(c: CanvasItem, r: Rect2, variant: int, open: float) -> void:
	_shadow(c, r, 8.0, 14.0)
	_box(c, r, Color("59626d"), 8.0, OUTLINE, 3)
	var recess := Rect2(r.position + Vector2(6, 6), r.size - Vector2(12, 20))
	_box(c, recess, Color("151a20"), 6.0)
	var mattress := recess.grow(-4.0)
	_box(c, mattress, Color("a9a396"), 8.0)
	_box(c, Rect2(mattress.position + Vector2(5, 6), Vector2(30, mattress.size.y - 12)),
			Color("e4dfd2"), 10.0, Color("8d877b"), 2)
	var bag := Rect2(mattress.position + Vector2(42, 3),
			Vector2(mattress.size.x - 46, mattress.size.y - 6))
	_box(c, bag, Color("3f6070") if variant == 0 else Color("6b5a43"), 16.0, Color("1d2830"), 2)
	c.draw_line(Vector2(bag.position.x + 6, bag.get_center().y),
			Vector2(bag.end.x - 8, bag.get_center().y), Color(0, 0, 0, 0.3), 2.0)
	# Restraint straps for the engine cut-offs.
	for t: float in [0.35, 0.75]:
		var x := bag.position.x + bag.size.x * t
		c.draw_line(Vector2(x, recess.position.y), Vector2(x, recess.end.y), Color("20252a"), 7.0)
		c.draw_rect(Rect2(x - 5, bag.get_center().y - 5, 10, 10), Color("b9c0c6"))
	# Pleated curtain, drawn back towards the foot.
	var width := recess.size.x * (1.0 - 0.86 * open)
	var curtain := Rect2(recess.end.x - width, recess.position.y, width, recess.size.y)
	var cloth := Color("7a3b32") if variant == 0 else Color("33545a")
	c.draw_rect(curtain, cloth)
	var fold := 22.0 * (1.0 - 0.7 * open)
	var x := curtain.position.x
	while x < curtain.end.x - 2.0:
		c.draw_rect(Rect2(x, curtain.position.y, minf(fold * 0.45, curtain.end.x - x),
				curtain.size.y), cloth.lightened(0.14))
		c.draw_rect(Rect2(x + fold * 0.72, curtain.position.y,
				clampf(curtain.end.x - x - fold * 0.72, 0.0, fold * 0.28), curtain.size.y),
				cloth.darkened(0.35))
		x += fold
	c.draw_rect(curtain, OUTLINE, false, 2.0)
	c.draw_line(Vector2(recess.position.x, recess.end.y), recess.end, Color("c4ccd4"), 3.0)
	# Drawer fronts of the berths below, then the ladder.
	var front := r.end.y - 12.0
	for i in 3:
		var drawer := Rect2(r.position.x + 8 + i * (r.size.x - 62) / 3.0, front,
				(r.size.x - 62) / 3.0 - 5, 9)
		_box(c, drawer, Color("46505a"), 2.0, OUTLINE, 1)
		c.draw_rect(Rect2(drawer.get_center() - Vector2(7, 1), Vector2(14, 2)), Color("aab4be"))
	var ladder := r.end.x - 46.0 if variant == 0 else r.position.x + 18.0
	for rail: float in [0.0, 24.0]:
		c.draw_line(Vector2(ladder + rail, r.end.y - 14), Vector2(ladder + rail, r.end.y + 12),
				Color("7d8893"), 4.0)
	for rung: float in [-6.0, 2.0, 10.0]:
		c.draw_line(Vector2(ladder, r.end.y + rung), Vector2(ladder + 24, r.end.y + rung),
				Color("626c76"), 3.0)


## Table and two seats that fold flat against the end wall.
func _table(c: CanvasItem, r: Rect2, open: float, meals: Array) -> void:
	var depth := lerpf(12.0, r.size.x, open)
	var top := Rect2(r.position + Vector2(0, 6), Vector2(depth, r.size.y - 12))
	if open > 0.05:
		_shadow(c, top, 6.0, 10.0 * open)
		for y: float in [20.0, r.size.y - 20.0]:
			var seat := r.position + Vector2(r.size.x * open + 12.0 * open, y)
			c.draw_circle(seat, 13.0 * open, OUTLINE)
			c.draw_circle(seat, 11.0 * open, Color("58616c"))
	_box(c, top, Color("6b5646"), 5.0)
	c.draw_line(top.position, Vector2(top.position.x, top.end.y), Color("c4ccd4"), 4.0)
	if open <= 0.9:
		return
	for i in meals.size():
		if meals[i] >= 0.0:
			_tray(c, Rect2(top.position + Vector2(6, 2 + i * top.size.y * 0.5),
					Vector2(60, top.size.y * 0.5 - 4)), meals[i])
	if meals.all(func(left: float) -> bool: return left < 0.0):
		_box(c, Rect2(top.position + Vector2(24, 12), Vector2(26, 34)), Color("d8d2c0"), 2.0,
				Color("8a846f"), 1)
		var mug := top.position + Vector2(40, top.size.y - 16)
		c.draw_circle(mug, 9.0, OUTLINE)
		c.draw_circle(mug, 7.0, Color("c9ced4"))
		c.draw_circle(mug, 4.0, Color("3b2a1e"))


func _lockers(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r)
	_box(c, r, Color("66727f"), 5.0)
	var width := (r.size.x - 8.0) / 3.0
	for i in 3:
		var door := Rect2(r.position + Vector2(5 + i * width, 5), Vector2(width - 2, r.size.y - 10))
		_box(c, door, Color("56616d"), 3.0)
		for k in 3:
			c.draw_rect(Rect2(door.position + Vector2(6, 7 + k * 6),
					Vector2(door.size.x - 12, 2)), Color("2a3139"))
		c.draw_rect(Rect2(door.position + Vector2(door.size.x * 0.5 - 7, door.size.y - 10),
				Vector2(14, 4)), Color("c4ccd4"))


## Shower, toilet and folding basin in a single sealed cubicle.
func _wetcell(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r)
	_box(c, r, Color("8795a0"), 12.0, OUTLINE, 3)
	_box(c, r.grow(-8.0), Color("2f4650"), 9.0)
	var drain := r.get_center() + Vector2(-8, 4)
	for radius: float in [14.0, 9.0, 4.0]:
		c.draw_arc(drain, radius, 0.0, TAU, 24, Color("6f8a94"), 1.5, true)
	var bowl := r.position + Vector2(r.size.x - 26, 28)
	_box(c, Rect2(bowl - Vector2(13, 18), Vector2(26, 12)), Color("c9d2d8"), 4.0)
	c.draw_circle(bowl + Vector2(0, 5), 13.0, OUTLINE)
	c.draw_circle(bowl + Vector2(0, 5), 11.0, Color("c9d2d8"))
	c.draw_circle(bowl + Vector2(0, 5), 6.0, Color("5c6c74"))
	var head := r.position + Vector2(20, 18)
	c.draw_line(head + Vector2(-8, -6), head, Color("c4ccd4"), 4.0)
	c.draw_circle(head, 7.0, Color("aab4be"))
	# Sliding door on the side facing the aisle.
	c.draw_rect(Rect2(r.position + Vector2(1, 10), Vector2(7, r.size.y - 20)), Color("b9c6ce"))


## A meal tray; what is left on it goes from 1 to 0.
func _tray(c: CanvasItem, r: Rect2, left: float) -> void:
	_box(c, r, Color("aab4bc"), 5.0)
	var bowl := r.position + Vector2(18, r.size.y * 0.5)
	c.draw_circle(bowl, 12.0, OUTLINE)
	c.draw_circle(bowl, 10.5, Color("e8ecef"))
	if left > 0.02:
		c.draw_circle(bowl, 8.5 * sqrt(left), Color("c9702f"))
		c.draw_circle(bowl + Vector2(-2, -2), 2.8 * sqrt(left), Color("6f9a45"))
	_box(c, Rect2(r.position + Vector2(32, 6), Vector2(10, r.size.y - 12)), Color("c4a24b"), 3.0)
	var cup := r.position + Vector2(r.size.x - 9, r.size.y * 0.5)
	c.draw_circle(cup, 7.0, OUTLINE)
	c.draw_circle(cup, 5.5, Color("d6dde2"))
	if left > 0.3:
		c.draw_circle(cup, 3.5, Color("3b2a1e"))


## Compact galley: lockers of rations, the heater and the water tap over its sink.
func _galley(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r)
	_box(c, r, Color("77828d"), 7.0, OUTLINE, 3)
	var inner := r.grow(-6.0)
	var width := inner.size.x / 3.0
	for k in 2:
		for i in 2:
			var hatch := Rect2(inner.position + Vector2(i * width * 0.5, k * inner.size.y * 0.5),
					Vector2(width * 0.5 - 3, inner.size.y * 0.5 - 3))
			_box(c, hatch, Color("56616d"), 3.0)
			c.draw_rect(Rect2(hatch.get_center() - Vector2(8, 2), Vector2(16, 4)), Color("c4ccd4"))
	var oven := Rect2(inner.position + Vector2(width + 3, 0), Vector2(width - 6, inner.size.y))
	_box(c, oven, Color("2c343c"), 5.0)
	_box(c, Rect2(oven.position + Vector2(7, 8), Vector2(oven.size.x - 22, oven.size.y - 16)),
			Color("171b1f"), 4.0)
	var sink := Rect2(inner.position + Vector2(2 * width + 3, 0), Vector2(width - 3, inner.size.y))
	_box(c, sink, Color("aeb9c2"), 5.0)
	_box(c, sink.grow(-7.0), Color("5c6c76"), 12.0)
	c.draw_circle(sink.get_center(), 4.0, OUTLINE)
	c.draw_line(Vector2(sink.get_center().x, sink.end.y - 2), sink.get_center() + Vector2(0, 6),
			Color("dfe5ea"), 5.0)


## The fuel tank, strapped along the wall, and its feed line to the reactor.
func _tank(c: CanvasItem, r: Rect2) -> void:
	var feed := PackedVector2Array([Vector2(r.end.x - 20, r.get_center().y),
			Vector2(r.end.x + 40, r.get_center().y), Vector2(r.end.x + 40, r.end.y + 70)])
	c.draw_polyline(feed, OUTLINE, 18.0, true)
	c.draw_polyline(feed, Color("a5793c"), 13.0, true)
	_shadow(c, r, 50.0, 24.0)
	_box(c, r, Color("6c6251"), r.size.y * 0.48, OUTLINE, 3)
	_box(c, r.grow_individual(-20, -14, -20, -50), Color("8b7f68"), 28.0, Color("6c6251"), 1)
	c.draw_line(r.position + Vector2(50, 30), Vector2(r.end.x - 50, r.position.y + 30),
			Color(1, 1, 1, 0.22), 7.0)
	for t: float in [0.2, 0.5, 0.8]:
		var x := r.position.x + r.size.x * t
		_box(c, Rect2(x - 7, r.position.y - 5, 14, r.size.y + 10), Color("333c45"), 4.0)
		for y: float in [r.position.y + 4, r.end.y - 4]:
			c.draw_circle(Vector2(x, y), 3.0, Color("b9c0c6"))
	var valve := r.position + Vector2(r.size.x * 0.65, r.size.y * 0.62)
	c.draw_circle(valve, 17.0, OUTLINE)
	c.draw_arc(valve, 12.0, 0.0, TAU, 32, Color("c94f3d"), 5.0, true)
	for k in 3:
		var spoke := Vector2.from_angle(TAU * k / 3.0) * 12.0
		c.draw_line(valve, valve + spoke, Color("c94f3d"), 3.0)


## Fusion reactor seen from above: shield ring, coils and the feeds of the thrusters.
func _reactor(c: CanvasItem, r: Rect2) -> void:
	var at := r.get_center()
	var radius := minf(r.size.x, r.size.y) * 0.5
	for side: float in [-1.0, 1.0]:
		var pipe := PackedVector2Array([at, at + Vector2(radius * 0.9, side * radius * 0.55),
				at + Vector2(radius + 40, side * (radius + 55))])
		c.draw_polyline(pipe, OUTLINE, 22.0, true)
		c.draw_polyline(pipe, Color("56717f"), 16.0, true)
	c.draw_circle(at + Vector2(7, 11), radius + 4.0, Color(0, 0, 0, 0.45))
	c.draw_circle(at, radius, OUTLINE)
	c.draw_circle(at, radius - 3.0, Color("66707b"))
	c.draw_circle(at, radius * 0.72, Color("2c343d"))
	for k in 12:
		var towards := Vector2.from_angle(TAU * k / 12.0)
		c.draw_line(at + towards * radius * 0.42, at + towards * radius * 0.9, OUTLINE, 15.0)
		c.draw_line(at + towards * radius * 0.44, at + towards * radius * 0.88, Color("9a7447"),
				10.0)
	c.draw_circle(at, radius * 0.42, OUTLINE)
	c.draw_circle(at, radius * 0.36, Color("1a2140"))


func _thruster(c: CanvasItem, r: Rect2, variant: int) -> void:
	_shadow(c, r)
	_box(c, r, Color("4c555f"), 10.0, OUTLINE, 3)
	var y := r.position.y + 12
	while y < r.end.y - 14:
		_box(c, Rect2(r.position.x + 8, y, r.size.x - 16, 10), Color("2a3138"), 3.0)
		y += 18
	c.draw_rect(Rect2(r.position.x, r.position.y + 6 if variant == 1 else r.end.y - 14,
			r.size.x, 8), Color("c9a236"))


## The post of the engine room.
func _post(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r)
	_box(c, r, Color("4a5460"), 8.0, OUTLINE, 3)
	_box(c, Rect2(r.position + Vector2(8, 22), Vector2(r.size.x - 16, r.size.y - 30)),
			Color("222a32"), 4.0)


func _marking(c: CanvasItem, r: Rect2) -> void:
	var paint := Color(0.88, 0.68, 0.18, 0.55)
	c.draw_rect(r, paint, false, 5.0)
	var x := r.position.x + 24
	while x < r.end.x - 40:
		for y: float in [r.position.y - 22, r.end.y + 8]:
			c.draw_colored_polygon(PackedVector2Array([Vector2(x, y + 14), Vector2(x + 12, y),
					Vector2(x + 26, y), Vector2(x + 14, y + 14)]), paint)
		x += 40
	var mid := r.get_center()
	for i in 3:
		var tip := mid + Vector2(70 - i * 70, 0)
		c.draw_polyline(PackedVector2Array([tip + Vector2(-26, -30), tip,
				tip + Vector2(-26, 30)]), Color(0.9, 0.9, 0.9, 0.14), 10.0)


func _container(c: CanvasItem, r: Rect2, variant: int) -> void:
	var colour: Color = [Color("8a4f35"), Color("3f6068"), Color("6e6b45")][variant]
	_shadow(c, r, 8.0, 26.0)
	_box(c, r, colour.darkened(0.35), 6.0, OUTLINE, 3)
	var lid := r.grow(-9.0)
	_box(c, lid, colour, 3.0, colour.darkened(0.55), 2)
	var x := lid.position.x + 14
	while x < lid.end.x - 16:
		c.draw_rect(Rect2(x, lid.position.y + 5, 9, lid.size.y - 10), colour.lightened(0.13))
		c.draw_rect(Rect2(x + 9, lid.position.y + 5, 5, lid.size.y - 10), colour.darkened(0.30))
		x += 28
	for corner: Vector2 in [r.position, Vector2(r.end.x - 20, r.position.y),
			Vector2(r.position.x, r.end.y - 20), r.end - Vector2(20, 20)]:
		_box(c, Rect2(corner, Vector2(20, 20)), Color("b9c0c6").darkened(0.25), 3.0)
		c.draw_circle(corner + Vector2(10, 10), 4.0, OUTLINE)
	for t: float in [0.3, 0.7]:
		var sx := r.position.x + r.size.x * t
		c.draw_line(Vector2(sx, r.position.y - 7), Vector2(sx, r.end.y + 7), Color("1c1f22"), 8.0)
		c.draw_line(Vector2(sx, r.position.y - 7), Vector2(sx, r.end.y + 7), Color("c9a236"), 4.0)


func _crate(c: CanvasItem, r: Rect2, variant: int) -> void:
	var colour := Color("7a6140") if variant == 0 else Color("566049")
	_shadow(c, r, 6.0, 16.0)
	_box(c, r, colour.darkened(0.3), 5.0, OUTLINE, 3)
	var inner := r.grow(-10.0)
	_box(c, inner, colour, 2.0, colour.darkened(0.5), 2)
	c.draw_line(inner.position, inner.end, colour.darkened(0.35), 7.0)
	c.draw_line(Vector2(inner.end.x, inner.position.y), Vector2(inner.position.x, inner.end.y),
			colour.darkened(0.35), 7.0)


# ---------------------------------------------------------------- lights that shine by themselves

func _screen(c: CanvasItem, r: Rect2, colour: Color, seed_value: int) -> void:
	c.draw_rect(r.grow(3.0), Color(colour, 0.10))
	c.draw_rect(r, Color(colour.r * 0.14, colour.g * 0.18, colour.b * 0.22))
	var row := 0
	var y := r.position.y + 5
	while y < r.end.y - 5:
		var length := 0.25 + 0.7 * fposmod(sin(float(row * 7 + seed_value) * 12.9898) * 43758.5, 1.0)
		c.draw_rect(Rect2(r.position.x + 4, y, (r.size.x - 8) * length, 2), Color(colour, 0.65))
		y += 7
		row += 1
	var sweep := r.position.y + fposmod(_time * 26.0 + seed_value * 17.0, r.size.y)
	c.draw_rect(Rect2(r.position.x, sweep, r.size.x, 2), Color(colour, 0.30))


func _led(c: CanvasItem, at: Vector2, colour: Color, phase: float) -> void:
	var on := 0.35 + 0.65 * float(sin(_time * 2.2 + phase * 3.1) > -0.3)
	c.draw_circle(at, 8.0, Color(colour, 0.12 * on))
	c.draw_circle(at, 3.0, Color(colour, on))


func _paint_glow(c: CanvasItem) -> void:
	if not ship.single_room:
		_paint_console_glow(c)
	for prop: Dictionary in ship.props:
		var r := _px(prop.rect)
		match prop.kind:
			"bank":
				var count := int(r.size.x / 62.0)
				for i in count:
					var at := r.position + Vector2(10 + i * (r.size.x - 14) / count, 9)
					var cell := Vector2((r.size.x - 14) / count - 8, r.size.y - 18)
					if (i + prop.variant) % 3 == 0:
						_led(c, at + cell - Vector2(8, 7), GREEN, i + prop.variant)
					else:
						_screen(c, Rect2(at + Vector2(3, 3), cell - Vector2(6, 6)),
								CYAN if (i + prop.variant) % 2 else GREEN, i * 5 + prop.variant)
			"berth":
				for i in 3:
					_led(c, Vector2(r.end.x - 66 + i * 7, r.end.y - 8) if prop.variant == 0
							else Vector2(r.end.x - 24 + i * 7, r.end.y - 8),
							AMBER if (i + prop.variant) % 3 == 0 else GREEN, 0.0)
				if prop.user != "":
					# Occupied: an amber lamp on the curtain rail.
					var busy := Vector2(r.get_center().x, r.end.y - 8)
					c.draw_circle(busy, 11.0, Color(AMBER, 0.22))
					c.draw_circle(busy, 4.0, AMBER)
				if prop.open > 0.5:
					var lamp := r.position + Vector2(18, 13)
					c.draw_circle(lamp, 24.0, Color(1.0, 0.75, 0.4, 0.14 * prop.open))
					c.draw_circle(lamp, 4.0, Color(1.0, 0.86, 0.6))
			"wetcell":
				_led(c, r.position + Vector2(5, r.size.y * 0.5), GREEN, 5.0)
			"galley":
				c.draw_rect(Rect2(r.position + Vector2(r.size.x / 3.0 + 18, 16),
						Vector2(r.size.x / 3.0 - 48, r.size.y - 32)), Color(1.0, 0.55, 0.2, 0.28))
				_led(c, r.position + Vector2(r.size.x * 2.0 / 3.0 - 12, r.size.y * 0.5), GREEN, 2.0)
			"reactor":
				var core := r.get_center()
				var pulse := 0.8 + 0.2 * sin(_time * 3.1)
				for k in 4:
					c.draw_circle(core, PX * (0.34 - k * 0.07),
							Color(0.45, 0.55, 1.0, 0.16 * pulse + k * 0.07))
				c.draw_circle(core, 6.0, Color(0.9, 0.93, 1.0, pulse))
			"thruster":
				_led(c, r.position + Vector2(r.size.x * 0.5, r.size.y * 0.5), GREEN,
						prop.variant * 2.0)
			"post":
				_screen(c, Rect2(r.position + Vector2(14, 28), Vector2(r.size.x * 0.5, 20)), CYAN,
						11)
				_screen(c, Rect2(r.position + Vector2(r.size.x * 0.62, 28),
						Vector2(r.size.x * 0.32 - 4, 20)), AMBER, 17)
				for i in 5:
					_led(c, r.position + Vector2(18 + i * 22, 11), GREEN if i != 3 else AMBER, i)
			"container":
				_led(c, r.position + Vector2(r.size.x - 38, r.size.y - 16), AMBER, r.position.x)
	# Floor guide lights of the passage, and the stern engines.
	for i in 7:
		_led(c, Vector2(5.45 + i * 0.52, 4.68) * PX, CYAN, i * 0.35)
	for y: float in [2.25, 5.75]:
		var flicker := 0.85 + 0.15 * sin(_time * 21.0 + y)
		for k in 5:
			c.draw_circle(Vector2(23.7 + k * 0.17, y) * PX, PX * (0.55 - k * 0.08),
					Color(0.35, 0.65, 1.0, 0.13 * flicker * drive))
