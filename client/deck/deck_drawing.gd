@tool
extends Node2D
## Draws the deck of `deck_plan.gd` with code alone, in layers: hull, floors, furniture, walls, and
## a glow layer (screens, lamps) that stays bright in the dark. Lit layers receive the 2D lights.
## Taken from `deck.gd` of the `tools/deck` mock-up (specs/noyau/bord-du-vaisseau.md, 3.4); the
## painters of the furniture are the mock-up's own.

const DeckPlan := preload("res://deck/deck_plan.gd")
const Materials := preload("res://deck/materials.gd")
const Layer := preload("res://deck/layer.gd")
const EnginePod := preload("res://deck/engine_pod.gd")
const DeckLights := preload("res://deck/deck_lights.gd")
const CockpitArt := preload("res://deck/cockpit_art.gd")

const PX := 96.0
## The band of the outer shell, from its edge, and the length of its plates, in pixels.
const SHELL_BAND := 44.0
const SHELL_PLATE := 168.0
const CYAN := Color("5fe0f0")
const AMBER := Color("ffb347")
const GREEN := Color("63e6a0")
const OUTLINE := Color("0b0f13")
const RED_COCKPIT := Color(0.95, 0.3, 0.25)
## Seconds between two drawings of the lamps and screens that blink.
const GLOW_EVERY := 0.1
## The kinds of furniture this script knows how to draw (specs/noyau/amenagement-des-classes.md,
## 3.2: an unknown kind without an image is a warning of the editor).
const KINDS := ["console", "cockpit_console", "cockpit_pedestal", "pilot_seat", "cockpit_cabinet", "seat", "bank", "berth", "table", "lockers", "wetcell", "marking",
		"container", "crate", "galley", "tank", "reactor", "post", "intercom", "desk",
		"clinic_boundary", "clinic_partition", "clinic_bed", "clinic_scope", "clinic_reception", "clinic_wait", "clinic_plant", "dorm_bed", "bar_stool", "bar_table", "cup", "counter", "delivery_counter", "service_counter", "shopfront", "shop_wall", "banquette", "cushion", "dining_table"]

## The layers of the furniture and of the shop walls, a pair for each room.
var _furniture_layers: Array[Node2D] = []
var _damage_layer: Node2D
var _broken_props := {}
var _maintenance_props := {}
var plan: DeckPlan
var materials: Materials
var _glow: Node2D
var _glow_age := 0.0
var _wall_layer: Layer
## The part of the highest thrust the engines give, from 0 (no jet) to 1.
var thrust := 0.0
var _plumes: Node2D
var _painted_cockpit: Node2D
var open_hatches := {}
## The piece another node draws, because it moves; "" when there is none.
var drawn_apart := ""
## The images of the furniture already loaded, by path: each a CanvasTexture with its normal map if
## a `_n.png` stands beside it (3.4).
var images := {}
var _time := 0.0


func build(model: DeckPlan) -> void:
	plan = model
	materials = Materials.new(plan.settings.get("materials", {}))
	_layer(_paint_shell, -10)
	_layer(_paint_hull, -10)
	_plumes = _layer(_paint_plumes, -9)
	var burning := CanvasItemMaterial.new()
	burning.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	burning.blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	_plumes.material = burning
	_layer(_paint_nose_floor, -8)
	_room_layers(_paint_floor, -8)
	_layer(_paint_pod_pipes, -6)
	_furniture_layers = _room_layers(_paint_props, 0)
	_damage_layer = _layer(_paint_damage, 1)
	_wall_layer = _layer(_paint_walls, 8)
	_furniture_layers.append_array(_room_layers(_paint_shop_walls, 8))
	_layer(_paint_pod_frames, 8)
	var unshaded := CanvasItemMaterial.new()
	unshaded.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	if _has_painted_cockpit():
		_painted_cockpit = _layer(_paint_cockpit_texture, -7)
		_painted_cockpit.material = unshaded
	_layer(_paint_pod_lamps, 8).material = unshaded
	_build_wall_guide_lights(unshaded)
	_glow = _layer(_paint_glow, 2)
	_glow.material = unshaded
	_add_occluders()


## The painted cockpit carries its own light: no lamp of the scene can redden it.
func redden(share: float) -> void:
	if _painted_cockpit != null:
		_painted_cockpit.modulate = Color.WHITE.lerp(RED_COCKPIT, share)


func refresh_furniture() -> void:
	for layer in _furniture_layers:
		layer.queue_redraw()
	_damage_layer.queue_redraw()


func set_broken_props(ids: Dictionary) -> void:
	if ids == _broken_props:
		return
	_broken_props = ids.duplicate()
	if _damage_layer != null:
		_damage_layer.queue_redraw()
	if _glow != null:
		_glow.queue_redraw()


func set_maintenance_props(ids: Dictionary) -> void:
	if ids == _maintenance_props:
		return
	_maintenance_props = ids.duplicate()
	if _damage_layer != null:
		_damage_layer.queue_redraw()


func _paint_damage(canvas: CanvasItem) -> void:
	for prop: Dictionary in plan.props:
		if not _broken_props.has(DeckPlan.prop_contact_id(prop)):
			continue
		var r: Rect2 = prop.rect
		r = Rect2(r.position * PX, r.size * PX)
		canvas.draw_rect(r, Color(0.10, 0.13, 0.15, 0.67))
		var centre := r.get_center()
		canvas.draw_line(centre + Vector2(-14, -11), centre + Vector2(12, 9),
				Color("8c4c33"), 2.0, true)
		canvas.draw_line(centre + Vector2(12, -9), centre + Vector2(-11, 12),
				Color("8c4c33"), 2.0, true)
		var target := DeckPlan.prop_contact_id(prop)
		var label := "EN SERVICE" if _maintenance_props.has(target) else "CASSE"
		var label_rect := Rect2(r.position + Vector2(1, 1), Vector2(r.size.x - 2, 15))
		canvas.draw_rect(label_rect, Color("351e19", 0.9))
		canvas.draw_string(ThemeDB.fallback_font, label_rect.position + Vector2(2, 12), label,
				HORIZONTAL_ALIGNMENT_CENTER, label_rect.size.x - 4, 10, Color("ffd7bb"))


func set_hatches_open(open: Dictionary) -> void:
	if open == open_hatches:
		return
	open_hatches = open
	if _wall_layer != null:
		_wall_layer.queue_redraw()


func set_thrust(share: float) -> void:
	if thrust > 0.0 and share <= 0.0 and _plumes != null:
		_plumes.queue_redraw()
	thrust = share


func _process(delta: float) -> void:
	_time += delta
	if _plumes != null and thrust > 0.0:
		_plumes.queue_redraw()
	_glow_age += delta
	if _glow != null and _glow_age >= GLOW_EVERY:
		_glow_age = 0.0
		_glow.queue_redraw()


func _layer(painter: Callable, z: int) -> Node2D:
	var node := Layer.new()
	node.painter = painter
	node.z_index = z
	node.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	node.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	add_child(node)
	return node


## A layer for each room, whose painter also takes the room: the engine leaves out the rooms out of
## sight, where a single layer would send it the whole station at every frame.
func _room_layers(painter: Callable, z: int) -> Array[Node2D]:
	var layers: Array[Node2D] = []
	for piece: Dictionary in plan.pieces:
		layers.append(_layer(painter.bind(piece), z))
	return layers


## Walls stop light: the occluder is thinner than the wall, whose lit faces stay visible.
func _add_occluders() -> void:
	for wall in plan.walls:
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
	for i in maxi(plan.nose.size() - 1, 0):
		var occluder := LightOccluder2D.new()
		var shape := OccluderPolygon2D.new()
		shape.closed = false
		shape.polygon = PackedVector2Array([plan.nose[i] * PX, plan.nose[i + 1] * PX])
		occluder.occluder = shape
		add_child(occluder)


## The floor of the nose, shaded along its walls, and the sill of the opening.
func _paint_nose_floor(c: CanvasItem) -> void:
	if plan.nose.is_empty() or _has_painted_cockpit():
		return
	var points := PackedVector2Array()
	var uvs := PackedVector2Array()
	var middle := Vector2.ZERO
	for p: Vector2 in plan.nose:
		points.append(p * PX)
		uvs.append(p * PX / float(Materials.TILE))
		middle += p * PX / float(plan.nose.size())
	var floor := str(plan.nose_piece.look.get("floor", _neutral_floor()))
	c.draw_polygon(points, PackedColorArray([Color.WHITE]), uvs, materials.texture(floor))
	for i in points.size() - 1:
		var inward := (points[i + 1] - points[i]).orthogonal().normalized() * PX * 0.35
		if inward.dot(middle - points[i]) < 0.0:
			inward = -inward
		_gradient_quad(c, points[i], points[i + 1], inward, 0.45)
	var a := points[0].lerp(points[-1], 0.03)
	var b := points[-1].lerp(points[0], 0.03)
	c.draw_line(a, b, Color("171c21"), 12.0)
	c.draw_line(a, b, Color(0.85, 0.68, 0.2, 0.6), 4.0)


## The walls of the nose; its glazed segments show the dark of space through a pane.
func _paint_nose_walls(c: CanvasItem) -> void:
	if plan.nose.is_empty() or _has_painted_cockpit():
		return
	var width := float(plan.nose_piece.look.nose.get("wall", 0.2)) * PX
	var line := PackedVector2Array()
	var shadow := PackedVector2Array()
	for p: Vector2 in plan.nose:
		line.append(p * PX)
		shadow.append(p * PX + Vector2(5, 8))
	c.draw_polyline(shadow, Color(0, 0, 0, 0.4), width + 6.0, true)
	var middle := Vector2.ZERO
	for point: Vector2 in line:
		middle += point / float(line.size())
	for i in line.size() - 1:
		var a := line[i]
		var b := line[i + 1]
		if i in plan.glazed:
			# The windscreen is a deep pane, not a blue line painted on the hull.  Its inner
			# edge remains visible behind the command desk and the mullions split every panel.
			var inward := (b - a).orthogonal().normalized()
			if inward.dot(middle - a) < 0.0:
				inward = -inward
			var outer := -inward * 38.0
			var inner := inward * 14.0
			var pane := PackedVector2Array([a + outer, b + outer, b + inner, a + inner])
			c.draw_colored_polygon(pane, Color("0b1822"))
			c.draw_polygon(pane, PackedColorArray([Color("173044"), Color("173044"),
					Color("245a73"), Color("245a73")]))
			c.draw_line(a + inward * 12.0, b + inward * 12.0, Color("397f9a"), 3.0, true)
			c.draw_line(a.lerp(b, 0.10) - inward * 20.0,
					a.lerp(b, 0.57) - inward * 20.0, Color(0.66, 0.88, 1.0, 0.62), 4.0, true)
			c.draw_line(a - inward * 38.0, b - inward * 38.0, OUTLINE, 7.0, true)
			c.draw_line(a + inward * 14.0, b + inward * 14.0, Color("6f7d88"), 5.0, true)
			for end: Vector2 in [a, b]:
				c.draw_line(end - inward * 38.0, end + inward * 14.0, OUTLINE, 9.0, true)
				c.draw_line(end - inward * 38.0, end + inward * 14.0, Color("788691"), 4.0, true)
		else:
			c.draw_line(a, b, OUTLINE, width + 4.0, true)
			c.draw_line(a, b, Color("8f9cab"), width - 2.0, true)
	for p in line:
		c.draw_circle(p, 9.0, OUTLINE)
		c.draw_circle(p, 6.0, Color("7e8995"))
		c.draw_circle(p - Vector2(1.5, 1.5), 2.0, Color("c4cbd2"))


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

## The outer shell, under the rooms: its plates, their joints and a band of colour along each side.
func _paint_shell(c: CanvasItem) -> void:
	var texture := materials.texture("hull")
	for outline in plan.shell:
		var points := PackedVector2Array()
		var uvs := PackedVector2Array()
		var shadow := PackedVector2Array()
		for p: Vector2 in outline:
			points.append(p * PX)
			uvs.append(p * PX / float(Materials.TILE))
			shadow.append(p * PX + Vector2(26, 34))
		c.draw_colored_polygon(shadow, Color(0, 0, 0, 0.5))
		c.draw_polygon(points, PackedColorArray([Color("d3dce5")]), uvs, texture)
		var forward: Vector2 = plan.bow()
		var side := Vector2(-forward.y, forward.x).abs()
		var box := Rect2(points[0], Vector2.ZERO)
		for p in points:
			box = box.expand(p)
		for inner in Geometry2D.offset_polygon(points, -SHELL_BAND):
			_ring(c, inner, Color("4f8db5"), 9.0)
		for inner in Geometry2D.offset_polygon(points, -SHELL_BAND * 0.45):
			_ring(c, inner, Color(0, 0, 0, 0.35), 2.0)
		var along := forward.abs()
		var length := box.size.dot(along)
		for index in range(1, int(length / SHELL_PLATE)):
			var foot := box.position + along * SHELL_PLATE * index
			for joint in Geometry2D.intersect_polyline_with_polygon(
					PackedVector2Array([foot, foot + side * box.size.dot(side)]), points):
				c.draw_polyline(joint, Color(0, 0, 0, 0.4), 3.0)
				c.draw_polyline(Transform2D(0.0, along * 3.0) * joint, Color(1, 1, 1, 0.07), 2.0)
		_ring(c, points, Color("b3c0cd"), 9.0)
		_ring(c, points, OUTLINE, 3.0)


func _ring(c: CanvasItem, points: PackedVector2Array, color: Color, width: float) -> void:
	var closed := points.duplicate()
	closed.append(points[0])
	c.draw_polyline(closed, color, width, true)


func _paint_hull(c: CanvasItem) -> void:
	var texture := materials.texture("hull")
	var pods := _pods()
	for pair: Array in _facing_pods():
		EnginePod.web(c, pair[0], pair[1])
	for outline in plan.hull:
		var points := PackedVector2Array()
		var uvs := PackedVector2Array()
		var shadow := PackedVector2Array()
		for p: Vector2 in outline:
			points.append(p * PX)
			uvs.append(p * PX / float(Materials.TILE))
			shadow.append(p * PX + Vector2(26, 34))
		c.draw_colored_polygon(shadow, Color(0, 0, 0, 0.5))
		c.draw_polygon(points, PackedColorArray([Color.WHITE]), uvs, texture)
		var closed := points.duplicate()
		closed.append(points[0])
		c.draw_polyline(closed, Color("8d99a6"), 7.0, true)
		c.draw_polyline(closed, OUTLINE, 2.0, true)
	for piece: Dictionary in pods:
		var half := EnginePod.begin(c, plan, piece)
		EnginePod.nozzle(c, half, float(piece.look.pod.margin))
		EnginePod.end(c)


# ---------------------------------------------------------------- engine pods

func _pods() -> Array:
	return plan.pieces.filter(func(piece: Dictionary) -> bool: return piece.look.has("pod"))


## The rooms, in pixels, of the pods stacked close enough to be joined.
func _facing_pods() -> Array:
	var pairs := []
	var pods := _pods()
	for i in pods.size():
		for j in range(i + 1, pods.size()):
			var a := _px(pods[i].rect)
			var b := _px(pods[j].rect)
			var gap := maxf(a.position.y - b.end.y, b.position.y - a.end.y)
			if a.position.x == b.position.x and gap > 0.0 and gap <= PX * 1.5:
				pairs.append([a, b])
	return pairs


func _paint_plumes(c: CanvasItem) -> void:
	if thrust <= 0.0:
		return
	for piece: Dictionary in _pods():
		var half := EnginePod.begin(c, plan, piece)
		EnginePod.plume(c, half, float(piece.look.pod.margin), thrust, _time)
		EnginePod.end(c)


func _paint_pod_pipes(c: CanvasItem) -> void:
	for piece: Dictionary in _pods():
		var half := EnginePod.begin(c, plan, piece)
		var aft := plan.outward(piece.rect)
		var edge := 0.0
		for prop: Dictionary in plan.props:
			if prop.piece == piece.piece and prop.kind == "reactor":
				var from_centre: Vector2 = (prop.rect.get_center() - piece.rect.get_center()) * PX
				edge = from_centre.dot(aft) + prop.rect.size.x * PX * 0.5
		EnginePod.pipes(c, half, edge)
		EnginePod.end(c)


func _paint_pod_frames(c: CanvasItem) -> void:
	for piece: Dictionary in _pods():
		var half := EnginePod.begin(c, plan, piece)
		EnginePod.frame(c, half, float(piece.look.pod.margin), float(piece.look.pod.chamfer))
		EnginePod.end(c)


func _paint_pod_lamps(c: CanvasItem) -> void:
	for piece: Dictionary in _pods():
		var half := EnginePod.begin(c, plan, piece)
		var margin := float(piece.look.pod.margin)
		EnginePod.lamps(c, half, margin, 1.0)
		EnginePod.nozzle_glow(c, half, margin, 1.0)
		EnginePod.end(c)
	for pair: Array in _facing_pods():
		EnginePod.web_lamps(c, pair[0], pair[1])
	for prop: Dictionary in plan.props:
		if prop.kind == "reactor":
			EnginePod.hub_light(c, _px(prop.rect).get_center())


func _neutral_floor() -> String:
	return plan.settings.get("default", {}).get("floor", "")


func _paint_floor(c: CanvasItem, piece: Dictionary) -> void:
	if piece.look.has("cockpit_texture") or piece.piece == drawn_apart:
		return
	var r := _px(piece.rect)
	if piece.look.has("airlock_texture"):
		var art: Texture2D = piece.look.airlock_texture
		var source_size := art.get_size()
		# The hatch leaf is drawn on the door layer so it vanishes when the hatch opens.
		c.draw_texture_rect_region(art, r,
				Rect2(Vector2.ZERO, Vector2(source_size.x, source_size.y * 0.815)))
		return
	if piece.look.has("floor_texture"):
		_draw_plated_strip(c, piece.look.floor_texture, r, 2.0 * PX)
		return
	var texture := materials.texture(str(piece.look.get("floor", _neutral_floor())))
	c.draw_texture_rect(texture, r, true)
	if bool(piece.get("open_deck", false)):
		return
	var reach := PX * 0.55
	var a := r.position
	var b := Vector2(r.end.x, r.position.y)
	var d := Vector2(r.position.x, r.end.y)
	_gradient_quad(c, a, b, Vector2(0, reach), 0.55)
	_gradient_quad(c, a, d, Vector2(reach, 0), 0.50)
	_gradient_quad(c, b, r.end, Vector2(-reach, 0), 0.38)
	_gradient_quad(c, d, r.end, Vector2(0, -reach), 0.32)


# ---------------------------------------------------------------- walls

## Shop partitions use the port wall material on their exact collision rectangles.
func _paint_shop_walls(c: CanvasItem, room: Dictionary) -> void:
	for prop: Dictionary in plan.props:
		if prop.kind != "shop_wall" or prop.piece != room.piece:
			continue
		var texture := materials.texture(str(room.get("look", {}).get("wall", "wall")))
		var r := _turned(c, prop)
		_shadow(c, r, 3.0, 8.0)
		c.draw_texture_rect(texture, r, true)
		var top := Rect2(r.position, Vector2(r.size.x, minf(3.0, r.size.y)))
		c.draw_rect(top, Color(1, 1, 1, 0.16))
		c.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _paint_walls(c: CanvasItem) -> void:
	_paint_nose_walls(c)
	var texture := materials.texture("wall")
	var walls := _visible_walls()
	for wall in walls:
		_shadow(c, _px(wall), 4.0, 12.0)
	for wall in walls:
		c.draw_rect(_px(wall).grow(2.0), OUTLINE)
	for wall in walls:
		var r := _px(wall)
		c.draw_texture_rect(texture, r, true)
		if r.size.x > r.size.y:
			c.draw_rect(Rect2(r.position, Vector2(r.size.x, 4)), Color(1, 1, 1, 0.16))
			c.draw_rect(Rect2(Vector2(r.position.x, r.end.y - 5), Vector2(r.size.x, 5)),
					Color(0, 0, 0, 0.35))
		else:
			c.draw_rect(Rect2(r.position, Vector2(4, r.size.y)), Color(1, 1, 1, 0.12))
			c.draw_rect(Rect2(Vector2(r.end.x - 5, r.position.y), Vector2(5, r.size.y)),
					Color(0, 0, 0, 0.30))
	_paint_own_walls(c, walls)
	for index in plan.hatches.size():
		var hatch: Dictionary = plan.hatches[index]
		_hatch_frame(c, _px(hatch.rect), hatch.axis)
		if not bool(open_hatches.get(index, false)):
			var room: Dictionary = plan.piece_named(str(hatch.piece))
			var art: Texture2D = room.get("look", {}).get("airlock_texture")
			if art != null and hatch.axis == "h":
				var hatch_rect := _px(hatch.rect)
				c.draw_texture_rect_region(art,
						Rect2(hatch_rect.get_center() + Vector2(-61.0, -22.0), Vector2(122.0, 44.0)),
						Rect2(438.0, 834.0, 660.0, 190.0))
			else:
				_hatch(c, _px(hatch.rect), hatch.axis)


func _has_painted_cockpit() -> bool:
	return plan.nose_piece.get("look", {}).has("cockpit_texture")


func _paint_cockpit_texture(c: CanvasItem) -> void:
	var r: Rect2 = plan.nose_piece.look.cockpit_rect
	var room: Rect2 = plan.nose_piece.rect
	r.position += room.position
	c.draw_texture_rect(plan.nose_piece.look.cockpit_texture, _px(r), false)


## The cockpit texture already includes its walls. Keep the adjoining rooms' wall sections.
func _visible_walls() -> Array[Rect2]:
	if not _has_painted_cockpit():
		return plan.walls
	var room: Rect2 = plan.nose_piece.rect
	var walls: Array[Rect2] = []
	for wall in plan.walls:
		if wall.size.x > wall.size.y and (is_equal_approx(wall.get_center().y, room.position.y)
				or is_equal_approx(wall.get_center().y, room.end.y)) \
				and wall.position.x < room.end.x and wall.end.x > room.position.x:
			if wall.end.x > room.end.x + DeckPlan.WALL * 0.5:
				walls.append(Rect2(room.end.x, wall.position.y,
						wall.end.x - room.end.x, wall.size.y))
		else:
			walls.append(wall)
	return walls


## The walls of a room whose interior names its own wall material, over their half on its side.
func _paint_own_walls(c: CanvasItem, walls: Array[Rect2]) -> void:
	for piece: Dictionary in plan.pieces:
		var cap: Texture2D = piece.look.get("wall_cap_texture")
		if cap == null and not piece.look.has("wall"):
			continue
		var room: Rect2 = (piece.rect as Rect2).grow(DeckPlan.WALL * 0.5)
		for wall in walls:
			var part := wall.intersection(room)
			if not part.has_area():
				continue
			if cap == null:
				c.draw_texture_rect(materials.texture(str(piece.look.wall)), _px(part), true)
			elif wall.size.x > wall.size.y:
				_draw_plated_strip(c, cap, _px(part), 1.65 * PX)
			else:
				c.draw_set_transform(Vector2(part.end.x, part.position.y) * PX, PI / 2.0)
				_draw_plated_strip(c, cap, Rect2(Vector2.ZERO, Vector2(part.size.y, part.size.x) * PX),
						1.65 * PX)
				c.draw_set_transform(Vector2.ZERO)


## Repeat at the given scale and clip the last plate at the end of the run.
func _draw_plated_strip(c: CanvasItem, texture: Texture2D, r: Rect2, repeat_width: float) -> void:
	var source_size := texture.get_size()
	for i in ceili(r.size.x / repeat_width):
		var x := i * repeat_width
		var width := minf(repeat_width, r.size.x - x)
		c.draw_texture_rect_region(texture,
				Rect2(r.position + Vector2(x, 0), Vector2(width, r.size.y)),
				Rect2(Vector2.ZERO, Vector2(source_size.x * width / repeat_width, source_size.y)))


## A recessed light on each solid run. Door openings never receive fixtures.
func _build_wall_guide_lights(material: CanvasItemMaterial) -> void:
	var fixtures: Array[Dictionary] = []
	for piece: Dictionary in plan.pieces:
		if not piece.look.has("wall_cap_texture") or not piece.look.get("guide", false):
			continue
		var room: Rect2 = piece.rect
		var colour := Color(str(piece.look.get("light", "#ffb347")))
		var markers: PackedVector2Array = piece.look.get("flickering_wall_lamps", PackedVector2Array())
		for wall in _visible_walls():
			var on_edge := is_equal_approx(wall.get_center().y, room.position.y) \
					or is_equal_approx(wall.get_center().y, room.end.y)
			if not on_edge or wall.size.x <= wall.size.y:
				continue
			var left := maxf(room.position.x, wall.position.x)
			var right := minf(room.end.x, wall.end.x)
			if right - left < 0.58:
				continue
			var edge := wall.get_center().y
			var inward := signf(room.get_center().y - edge)
			var at := Vector2((left + right) * 0.5, edge + inward * 0.13) * PX
			var flicker := -1
			for index in markers.size():
				var point := room.position + markers[index]
				if is_equal_approx(point.y, edge) and point.x >= left and point.x < right:
					flicker = index
					break
			fixtures.append({"at": at, "inward": inward, "colour": colour, "flicker": flicker})
	if fixtures.is_empty():
		return
	_layer(_paint_wall_guide_lights.bind(fixtures), 8).material = material
	for fixture in fixtures:
		if fixture.flicker < 0:
			continue
		var emission := _layer(_paint_wall_guide_emission.bind(fixture), 8)
		emission.material = material
		if not Engine.is_editor_hint():
			_start_wall_lamp_flicker(emission, 7.5 + float(fixture.flicker) * 4.7)


func _paint_wall_guide_lights(c: CanvasItem, fixtures: Array[Dictionary]) -> void:
	for fixture in fixtures:
		_box(c, Rect2(fixture.at - Vector2(18, 4), Vector2(36, 8)), Color("36271d"), 3)
		if fixture.flicker < 0:
			_paint_wall_guide_emission(c, fixture)


func _paint_wall_guide_emission(c: CanvasItem, fixture: Dictionary) -> void:
	var at: Vector2 = fixture.at
	var colour: Color = fixture.colour
	var glow := Rect2(at - Vector2(44, 24) + Vector2(0, fixture.inward * 12), Vector2(88, 48))
	c.draw_texture_rect(DeckLights.texture(), glow, false, Color(colour, 0.36))
	_box(c, Rect2(at - Vector2(14, 2), Vector2(28, 4)), colour.lightened(0.35), 2, colour, 1)


func _start_wall_lamp_flicker(emission: Node2D, interval: float) -> void:
	var flicker := emission.create_tween().set_loops()
	flicker.tween_interval(interval)
	flicker.tween_property(emission, "self_modulate:a", 0.40, 0.06)
	flicker.tween_property(emission, "self_modulate:a", 1.0, 0.12)
	flicker.tween_interval(0.16)
	flicker.tween_property(emission, "self_modulate:a", 0.58, 0.07)
	flicker.tween_property(emission, "self_modulate:a", 1.0, 0.16)


## The frame of the opening cut in the hull wall for an exterior door: a post at each end, and a
## sill plate across, so that an open door reads as a way through and not as a missing wall.
func _hatch_frame(c: CanvasItem, r: Rect2, axis: String) -> void:
	var post := 7.0
	var posts := [Rect2(r.position, Vector2(post, r.size.y)),
			Rect2(Vector2(r.end.x - post, r.position.y), Vector2(post, r.size.y))] if axis == "h" \
			else [Rect2(r.position, Vector2(r.size.x, post)),
			Rect2(Vector2(r.position.x, r.end.y - post), Vector2(r.size.x, post))]
	c.draw_rect(r, Color("1b1e22"))
	for part: Rect2 in posts:
		c.draw_rect(part.grow(2.0), OUTLINE)
		c.draw_rect(part, Color("5a636d"))


## An exterior door, closed: a heavy shutter with amber and dark bands across it, unlike the
## sliding doors between rooms (specs/noyau/porte-exterieure.md, PE2).
func _hatch(c: CanvasItem, r: Rect2, axis: String) -> void:
	_shadow(c, r, 4.0, 10.0)
	c.draw_rect(r.grow(3.0), OUTLINE)
	c.draw_rect(r, Color("3a3f45"))
	var along := r.size.x if axis == "h" else r.size.y
	var band := 18.0
	var count := int(along / band)
	for i in count:
		if i % 2 == 1:
			continue
		var at := i * band
		var piece := Rect2(r.position + Vector2(at, 0), Vector2(band, r.size.y)) if axis == "h" \
				else Rect2(r.position + Vector2(0, at), Vector2(r.size.x, band))
		c.draw_rect(piece.intersection(r), Color(AMBER, 0.85))
	c.draw_rect(r, Color(1, 1, 1, 0.18), false, 2.0)


# ---------------------------------------------------------------- furniture

## Draws an item turned by its quarter turns about its centre: `r` is then its unturned rectangle,
## centred on the origin of the turned drawing.
func _turned(c: CanvasItem, prop: Dictionary) -> Rect2:
	var r := _px(prop.rect)
	var turns := int(prop.get("turns", 0))
	if turns == 0:
		return r
	var size := Vector2(r.size.y, r.size.x) if turns % 2 == 1 else r.size
	c.draw_set_transform(r.get_center(), turns * PI / 2.0)
	return Rect2(-size * 0.5, size)


## The image of an item, with its normal map if one stands beside it.
func image(path: String) -> CanvasTexture:
	if not images.has(path):
		var texture := CanvasTexture.new()
		texture.diffuse_texture = _load_image(path)
		var normal := path.get_basename() + "_n.png"
		if ResourceLoader.exists(normal) or FileAccess.file_exists(normal):
			texture.normal_texture = _load_image(normal)
		images[path] = texture
	return images[path]


func _load_image(path: String) -> Texture2D:
	if ResourceLoader.exists(path):
		return load(path)
	var loaded := Image.load_from_file(path)
	return ImageTexture.create_from_image(loaded) if loaded != null else null


func _paint_props(c: CanvasItem, room: Dictionary) -> void:
	for prop: Dictionary in plan.props:
		if prop.piece != room.piece:
			continue
		if _has_painted_cockpit() and prop.piece == plan.nose_piece.piece \
				and prop.kind in ["cockpit_console", "cockpit_pedestal", "pilot_seat", "cockpit_cabinet"]:
			continue
		var r := _turned(c, prop)
		if str(prop.get("image", "")) != "":
			c.draw_texture_rect(image(prop.image), r, false)
			c.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
			continue
		match prop.kind:
			"shopfront":
				c.draw_texture_rect(materials.texture(str(room.get("look", {}).get("floor", "floor"))), r, true)
			"shop_wall":
				pass
			"console":
				_console(c, r)
			"cockpit_console":
				CockpitArt.console(c, plan.nose, PX)
			"cockpit_pedestal":
				_cockpit_pedestal(c, r)
			"pilot_seat":
				_pilot_seat(c, r)
			"cockpit_cabinet":
				_cockpit_cabinet(c, r, prop.variant)
			"clinic_partition":
				_shadow(c, r)
				_box(c, r, Color("d0ddd8"), 2.0, Color("59797a"), 2)
				c.draw_line(Vector2(r.get_center().x, r.position.y + 3), Vector2(r.get_center().x, r.end.y - 3), Color("a0bcb8"), 3)
			"clinic_boundary":
				c.draw_rect(r, Color("20242a"))
				var stripe := r.position.y - 8.0
				while stripe < r.end.y:
					c.draw_colored_polygon(PackedVector2Array([
						Vector2(r.position.x, clampf(stripe, r.position.y, r.end.y)),
						Vector2(r.end.x, clampf(stripe + 8.0, r.position.y, r.end.y)),
						Vector2(r.end.x, clampf(stripe + 20.0, r.position.y, r.end.y)),
						Vector2(r.position.x, clampf(stripe + 12.0, r.position.y, r.end.y))
					]), Color("e4c832"))
					stripe += 24.0
			"clinic_reception":
				_shadow(c, r)
				_box(c, r, Color("687d84"), 5.0, OUTLINE, 2)
				_box(c, Rect2(r.position + Vector2(12, 9), Vector2(28, 20)), Color("dbe2d9"), 2.0)
			"clinic_scope":
				_box(c, r, Color("a0b6bc"), 4.0, OUTLINE, 2)
				c.draw_rect(r.grow(-4), Color("102b2d"))
				var wave := PackedVector2Array()
				for k in 25:
					var peak := -8.0 if k % 12 == 5 else 5.0 if k % 12 == 6 else 0.0
					wave.append(Vector2(r.position.x + 5 + float(k) * (r.size.x - 10) / 24, r.get_center().y + peak))
				c.draw_polyline(wave, Color("6eecb2"), 1.5, true)
			"clinic_bed":
				c.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
				_clinic_bed(c, prop)
			"clinic_wait":
				_box(c, r, Color("506c77"), 7.0, OUTLINE, 2)
				c.draw_line(r.position, Vector2(r.end.x, r.position.y), Color("a2bfc7"), 4.0)
			"clinic_plant":
				c.draw_circle(r.get_center() + Vector2(2, 3), r.size.x * 0.5, Color(0, 0, 0, 0.25))
				c.draw_circle(r.get_center(), r.size.x * 0.46, Color("aebfc0"))
				c.draw_circle(r.get_center(), r.size.x * 0.32, Color("35563d"))
				for leaf in 5:
					c.draw_circle(r.get_center() + Vector2.from_angle(leaf * TAU / 5.0) * r.size.x * 0.18, r.size.x * 0.10, Color("76a47b"))
			"seat":
				_seat(c, r.get_center())
			"bank":
				_bank(c, r, prop.variant)
			"dorm_bed":
				_shadow(c, r)
				_box(c, r, Color("3b4750"), 6.0, OUTLINE, 2)
				_box(c, r.grow(-6), Color("b8b3a5"), 6.0)
				_box(c, Rect2(r.position + Vector2(12, 12), Vector2(r.size.x - 24, 30)), Color("e6decb"), 8.0)
				_box(c, Rect2(r.position + Vector2(9, 50), r.size - Vector2(18, 60)), Color("436572") if prop.variant == 0 else Color("70614a"), 6.0)
			"berth":
				_berth(c, r, prop.variant, 0.0)
			"bar_stool":
				c.draw_circle(r.get_center() + Vector2(2, 3), r.size.x * 0.5, Color(0, 0, 0, 0.35))
				c.draw_circle(r.get_center(), r.size.x * 0.5, OUTLINE)
				c.draw_circle(r.get_center(), r.size.x * 0.5 - 2.0, Color("997451"))
			"bar_table":
				c.draw_circle(r.get_center() + Vector2(3, 5), r.size.x * 0.5, Color(0, 0, 0, 0.3))
				c.draw_circle(r.get_center(), r.size.x * 0.5, OUTLINE)
				c.draw_circle(r.get_center(), r.size.x * 0.5 - 3.0, Color("75533d"))
			"table":
				_table(c, r, 1.0, [-1.0, -1.0])
			"banquette":
				_banquette(c, r)
			"cushion":
				_cushion(c, r)
			"dining_table":
				_dining_table(c, r)
			"desk":
				_desk(c, r)
			"cup":
				_cup(c, r)
			"lockers":
				_lockers(c, r)
			"wetcell":
				_wetcell(c, r)
			"marking":
				_marking(c, r)
			"container":
				_container(c, r, prop.variant % 3)
			"crate":
				_crate(c, r, prop.variant)
			"galley":
				_galley(c, r)
			"counter":
				_counter(c, r)
			"tank":
				_tank(c, r)
			"reactor":
				EnginePod.turbine(c, r)
			"post":
				_post(c, r)
			"intercom":
				_intercom(c, r)
			"delivery_counter":
				_delivery_counter(c, r)
			"service_counter":
				_delivery_counter(c, r)
				_counter_plaque(c, r, prop)
		c.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


## The pillow faces the nearest outer wall, including when the station module is turned.
func _clinic_bed(c: CanvasItem, prop: Dictionary) -> void:
	var world: Rect2 = _px(prop.rect)
	var room: Rect2 = plan.piece_named(str(prop.piece)).rect
	var horizontal := world.size.x > world.size.y
	var angle := 0.0
	if horizontal:
		angle = -PI * 0.5 if prop.rect.get_center().x < room.get_center().x else PI * 0.5
	elif prop.rect.get_center().y > room.get_center().y:
		angle = PI
	var size := Vector2(world.size.y, world.size.x) if horizontal else world.size
	c.draw_set_transform(world.get_center(), angle)
	var r := Rect2(-size * 0.5, size)
	_shadow(c, r)
	_box(c, r, Color("9baeb7"), 7.0, OUTLINE, 2)
	_box(c, r.grow(-7), Color("d4e0df"), 6.0)
	_box(c, Rect2(r.position + Vector2(12, 12), Vector2(r.size.x - 24, 32)), Color("f2eadc"), 8.0)
	_box(c, Rect2(r.position + Vector2(10, 55), r.size - Vector2(20, 66)), Color("7eaaa8"), 6.0)
	for edge: float in [r.position.x + 4, r.end.x - 4]:
		c.draw_line(Vector2(edge, r.position.y + 48), Vector2(edge, r.end.y - 20), Color("dae3df"), 3.0)


func _counter(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r)
	var vertical := r.size.y > r.size.x
	_box(c, r, Color("302820"), 9.0, OUTLINE, 3)
	_box(c, r.grow(-5.0), Color("73513a"), 6.0, Color("b99164"), 2)
	var length := r.size.y if vertical else r.size.x
	for joint in range(1, int(length / 32.0)):
		var at := r.position.y + joint * 32.0 if vertical else r.position.x + joint * 32.0
		var first := Vector2(r.position.x + 8.0, at) if vertical else Vector2(at, r.position.y + 8.0)
		var last := Vector2(r.end.x - 8.0, at) if vertical else Vector2(at, r.end.y - 8.0)
		c.draw_line(first, last, Color("967454"), 2.0)
	var inset := Rect2(r.position + Vector2(9, 9), r.size - Vector2(18, 18))
	c.draw_rect(inset, Color("38291f"), false, 2.0)


## The transform in which to write about `at`, a point of an item turned by `turns` about `centre`:
## a half turn is undone, so that nothing is written upside down.
static func writing_transform(centre: Vector2, turns: int, at: Vector2) -> Transform2D:
	var angle := turns * PI / 2.0
	return Transform2D(0.0 if posmod(turns, 4) == 2 else angle, centre + at.rotated(angle))


func _counter_plaque(c: CanvasItem, counter: Rect2, prop: Dictionary) -> void:
	var label := str(prop.get("service_label", ""))
	if label.is_empty():
		return
	var width := maxf(24.0, counter.size.x - 104.0)
	var plaque := Rect2(Vector2(counter.position.x + 12.0,
		counter.end.y - 36.0), Vector2(width, 25.0))
	c.draw_rect(plaque.grow(2.0), Color("252725"))
	c.draw_rect(plaque, Color("424941"))
	c.draw_rect(plaque, Color("73796a"), false, 1.0)
	for edge: float in [plaque.position.x + 5.0, plaque.end.x - 5.0]:
		c.draw_circle(Vector2(edge, plaque.get_center().y), 1.5, Color("999785"))
	var font: Font = ThemeDB.fallback_font
	var size := 18
	while size > 10 and font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x > width - 18.0:
		size -= 1
	var baseline := (font.get_ascent(size) - font.get_descent(size)) * 0.5
	var turns := int(prop.get("turns", 0))
	var centre := _px(prop.rect).get_center() if turns != 0 else Vector2.ZERO
	c.draw_set_transform_matrix(writing_transform(centre, turns, plaque.get_center()))
	c.draw_string(font, Vector2(9.0 - width * 0.5, baseline), label,
		HORIZONTAL_ALIGNMENT_CENTER, width - 18.0, size, Color("c4c0aa"))
	c.draw_set_transform(centre, turns * PI / 2.0)
	# Fixed, faint abrasion crosses both the old paint and the lettering.
	for scratch in 4:
		var at := plaque.position + Vector2(width * (0.17 + float(scratch) * 0.21),
			4.0 + float(scratch % 2) * 11.0)
		c.draw_line(at, at + Vector2(9.0, -2.0), Color("555a4c", 0.48), 1.0, true)


func _delivery_counter(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r, 9.0, 12.0)
	_box(c, r, Color("6b4934"), 7.0, OUTLINE, 3)
	_box(c, r.grow(-8.0), Color("c08a57"), 4.0)
	c.draw_line(r.position + Vector2(12, r.size.y * 0.45),
			Vector2(r.end.x - 12, r.position.y + r.size.y * 0.45),
			Color("f0c47e"), 3.0)


## The console of the bridge: a desk along the wall, its screens on the glow layer.
func _console(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r, 10.0, 16.0)
	_box(c, r, Color("4a5460"), 10.0, OUTLINE, 3)
	_box(c, r.grow(-8.0), Color("2b333c"), 6.0)


## The central flight pedestal is ordinary solid furniture, so its drawing and collision agree.
func _cockpit_pedestal(c: CanvasItem, pedestal: Rect2) -> void:
	# A tapered bridge console projects from the nose between the pilots.  It deliberately avoids
	# the rounded rectangular silhouette that made the previous version look like an appliance.
	var y0 := pedestal.position.y
	var y1 := pedestal.end.y
	var points := PackedVector2Array([pedestal.position + Vector2(0.0, 5.0),
			Vector2(pedestal.end.x - 12.0, y0),
			pedestal.end - Vector2(0.0, pedestal.size.y - 7.0),
			pedestal.end - Vector2(0.0, 7.0),
			Vector2(pedestal.end.x - 12.0, y1), pedestal.position + Vector2(0.0, pedestal.size.y - 5.0)])
	var shadow := PackedVector2Array()
	for point: Vector2 in points:
		shadow.append(point + Vector2(7.0, 10.0))
	c.draw_colored_polygon(shadow, Color(0, 0, 0, 0.42))
	c.draw_colored_polygon(points, Color("3b4650"))
	var closed := points.duplicate()
	closed.append(points[0])
	c.draw_polyline(closed, OUTLINE, 4.0, true)
	var spine_y := pedestal.get_center().y
	c.draw_line(Vector2(pedestal.position.x + 8.0, spine_y),
			Vector2(pedestal.end.x - 12.0, spine_y), Color("7c8995"), 3.0, true)
	# Throttle quadrant, navigation pad and guarded switches, read as controls at this scale.
	var nav := Rect2(pedestal.position + Vector2(17.0, 8.0), Vector2(27.0, 14.0))
	c.draw_rect(nav.grow(3.0), OUTLINE)
	c.draw_rect(nav, Color("15536a"))
	c.draw_line(nav.position + Vector2(4.0, nav.size.y * 0.5),
			Vector2(nav.end.x - 4.0, nav.get_center().y), CYAN, 2.0)
	for lamp_index in 3:
		c.draw_circle(Vector2(pedestal.position.x + 54.0 + lamp_index * 8.0,
				y0 + 13.0), 3.0, AMBER if lamp_index == 0 else GREEN)
	for lever_y: float in [spine_y - 9.0, spine_y + 9.0]:
		c.draw_line(Vector2(pedestal.end.x - 21.0, lever_y),
				Vector2(pedestal.end.x - 12.0, lever_y), Color("b9c3cc"), 4.0, true)
		c.draw_circle(Vector2(pedestal.end.x - 10.0, lever_y), 4.0, OUTLINE)


## A broad padded flight chair, facing the console on its left, with back, arms and pedestal.
func _pilot_seat(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r, 10.0, 13.0)
	var base := Rect2(r.position + Vector2(10.0, 8.0), r.size - Vector2(20.0, 16.0))
	_box(c, base, Color("303943"), 16.0, OUTLINE, 3)
	var cushion := Rect2(base.position + Vector2(10.0, 8.0), base.size - Vector2(24.0, 16.0))
	_box(c, cushion, Color("4b4a47"), 13.0, Color("1a2026"), 3)
	var split := cushion.position.x + cushion.size.x * 0.48
	c.draw_line(Vector2(split, cushion.position.y + 5.0),
			Vector2(split, cushion.end.y - 5.0), Color("74716b"), 2.0)
	# High back on the right, two armrests and a small rotating floor mount.
	_box(c, Rect2(base.end - Vector2(17.0, base.size.y - 5.0),
			Vector2(17.0, base.size.y - 10.0)), Color("414b56"), 8.0)
	for y: float in [base.position.y + 2.0, base.end.y - 13.0]:
		_box(c, Rect2(base.position + Vector2(7.0, y - base.position.y),
				Vector2(base.size.x - 18.0, 11.0)), Color("252d35"), 5.0)
	c.draw_circle(Vector2(base.end.x + 5.0, base.get_center().y), 8.0, Color("171c22"))
	# Warm restraint straps keep the chair legible against the blue-grey deck.
	for y: float in [cushion.position.y + 8.0, cushion.end.y - 8.0]:
		c.draw_line(Vector2(cushion.position.x + 5.0, y),
				Vector2(cushion.end.x - 5.0, y), Color("b58a45"), 2.0)


## A rear technical cabinet with recessed access panels, status lights and reinforced casing.
func _cockpit_cabinet(c: CanvasItem, r: Rect2, variant: int) -> void:
	_shadow(c, r, 8.0, 11.0)
	_box(c, r, Color("4b5661"), 7.0, OUTLINE, 3)
	var panel := r.grow(-7.0)
	_box(c, panel, Color("222a31"), 4.0)
	var split := panel.position.x + panel.size.x * 0.62
	c.draw_line(Vector2(split, panel.position.y + 4.0), Vector2(split, panel.end.y - 4.0),
			Color("65727d"), 2.0)
	for line_index in 3:
		c.draw_rect(Rect2(panel.position + Vector2(7.0, 7.0 + line_index * 8.0),
				Vector2(maxf(panel.size.x * 0.45, 5.0), 3.0)), Color("3c8998"))
	for lamp_index in 2:
		c.draw_circle(panel.position + Vector2(panel.size.x * 0.78,
				10.0 + lamp_index * 12.0), 3.0,
				Color("ffb347") if (lamp_index + variant) % 2 == 0 else Color("63e6a0"))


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


## The L-shaped bench of the common room: its backrest runs along the bottom and right edges of
## `r`, against the walls. The cushions that are sat on are items of their own.
func _banquette(c: CanvasItem, r: Rect2) -> void:
	var depth := 0.55 * PX
	var back := 12.0
	_shadow(c, Rect2(r.position.x, r.end.y - depth, r.size.x, depth), 8.0, 10.0)
	_shadow(c, Rect2(r.end.x - depth, r.position.y, depth, r.size.y), 8.0, 10.0)
	_bench_shape(c, r, depth, Color("424c58"), OUTLINE)
	var seat := Rect2(r.position + Vector2(5, 5), r.size - Vector2(back + 5, back + 5))
	_bench_shape(c, seat, depth - back - 5.0, Color("2a313a"), Color("171c22"))
	# Stitched backrest, one panel per half metre.
	var x := r.position.x + 12.0
	while x < r.end.x - back - 24.0:
		_box(c, Rect2(x, r.end.y - back + 1.0, 40, back - 5.0), Color("5a4a3a"), 3.0)
		x += 48.0
	var y := r.position.y + 12.0
	while y < r.end.y - back - 24.0:
		_box(c, Rect2(r.end.x - back + 1.0, y, back - 5.0, 40), Color("5a4a3a"), 3.0)
		y += 48.0


func _bench_shape(c: CanvasItem, r: Rect2, depth: float, colour: Color, border: Color) -> void:
	var inner := r.end - Vector2(depth, depth)
	var points := PackedVector2Array([Vector2(r.position.x, inner.y), Vector2(inner.x, inner.y),
			Vector2(inner.x, r.position.y), Vector2(r.end.x, r.position.y), r.end,
			Vector2(r.position.x, r.end.y)])
	c.draw_colored_polygon(points, colour)
	points.append(points[0])
	c.draw_polyline(points, border, 2.0, true)


func _cushion(c: CanvasItem, r: Rect2) -> void:
	_box(c, r, Color("5a4a3a"), 12.0)
	_box(c, r.grow(-6.0), Color("685644"), 9.0, Color("46392d"), 1)


## The dining table: a wooden top in a metal rim, with what the crew left on it.
func _dining_table(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r, 9.0, 12.0)
	_box(c, r, Color("59626d"), 10.0, OUTLINE, 3)
	var top := r.grow(-5.0)
	_box(c, top, Color("6b5646"), 6.0, Color("3f3229"), 1)
	for k in range(1, 3):
		var y := top.position.y + top.size.y * k / 3.0
		c.draw_line(Vector2(top.position.x + 6, y), Vector2(top.end.x - 6, y),
				Color(0, 0, 0, 0.16), 2.0)
	_box(c, Rect2(top.position + Vector2(18, 14), Vector2(26, 34)), Color("d8d2c0"), 2.0,
			Color("8a846f"), 1)
	_cup(c, Rect2(top.end - Vector2(44, 40), Vector2(26, 26)))


## A compact cabin desk with a raised tablet and a recessed writing surface.
func _desk(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r, 5.0, 8.0)
	_box(c, r, Color("5b5148"), 4.0, OUTLINE, 2)
	var top := r.grow(-6.0)
	_box(c, top, Color("332e2b"), 2.0, Color("8c765f"), 1)
	var tablet := Rect2(top.position + Vector2(top.size.x * 0.18, 5),
			Vector2(top.size.x * 0.64, minf(18.0, top.size.y * 0.45)))
	_box(c, tablet, Color("172b31"), 2.0, Color("6fd9d8"), 1)
	c.draw_line(tablet.position + Vector2(5, tablet.size.y - 5),
			Vector2(tablet.end.x - 5, tablet.size.y - 5), Color("62c6ca"), 1.5)


## A small cup left on the cabin desk.
func _cup(c: CanvasItem, r: Rect2) -> void:
	var radius := minf(r.size.x, r.size.y) * 0.34
	c.draw_circle(r.get_center() + Vector2(2, 2), radius + 2.0, Color(0, 0, 0, 0.35))
	c.draw_circle(r.get_center(), radius, Color("d7d0bc"))
	c.draw_circle(r.get_center(), radius * 0.55, Color("493326"))
	c.draw_arc(r.get_center() + Vector2(radius * 0.75, 0), radius * 0.55,
			-PI * 0.5, PI * 0.5, 12, Color("d7d0bc"), 2.0, true)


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


## The post of the engine room.
func _post(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r)
	_box(c, r, Color("4a5460"), 8.0, OUTLINE, 3)
	_box(c, Rect2(r.position + Vector2(8, 22), Vector2(r.size.x - 16, r.size.y - 30)),
			Color("222a32"), 4.0)


func _intercom(c: CanvasItem, r: Rect2) -> void:
	_shadow(c, r, 3.0, 5.0)
	_box(c, r, Color("566673"), 4.0, OUTLINE, 2.0)
	c.draw_circle(r.get_center() + Vector2(0, 2), minf(r.size.x, r.size.y) * 0.22,
			Color("18242b"))
	c.draw_line(r.position + Vector2(7, 7), r.end - Vector2(7, 7), Color("9cb5bd"), 2.0)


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
	for prop: Dictionary in plan.props:
		if not _broken_props.is_empty() and _broken_props.has(DeckPlan.prop_contact_id(prop)):
			continue
		if str(prop.get("image", "")) != "":
			continue
		var r := _turned(c, prop)
		match prop.kind:
			"console":
				var count := maxi(int(r.size.y / 70.0), 1)
				var length := (r.size.y - 16.0) / count
				for i in count:
					_screen(c, Rect2(r.position + Vector2(12, 8 + i * length),
							Vector2(r.size.x - 24, length - 8)), CYAN if i % 2 == 0 else AMBER, i + 3)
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
			"wetcell":
				_led(c, r.position + Vector2(5, r.size.y * 0.5), GREEN, 5.0)
			"galley":
				c.draw_rect(Rect2(r.position + Vector2(r.size.x / 3.0 + 18, 16),
						Vector2(r.size.x / 3.0 - 48, r.size.y - 32)), Color(1.0, 0.55, 0.2, 0.28))
				_led(c, r.position + Vector2(r.size.x * 2.0 / 3.0 - 12, r.size.y * 0.5), GREEN, 2.0)
			"post":
				_screen(c, Rect2(r.position + Vector2(14, 28), Vector2(r.size.x * 0.5, 20)), CYAN,
						11)
				_screen(c, Rect2(r.position + Vector2(r.size.x * 0.62, 28),
						Vector2(r.size.x * 0.32 - 4, 20)), AMBER, 17)
				for i in 5:
					if 18 + i * 22 < r.size.x:
						_led(c, r.position + Vector2(18 + i * 22, 11), GREEN if i != 3 else AMBER, i)
			"container":
				_led(c, r.position + Vector2(r.size.x - 38, r.size.y - 16), AMBER, r.position.x)
			"intercom":
				_led(c, r.get_center() + Vector2(0, -r.size.y * 0.22), CYAN, r.position.x)
		c.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	# Warm recessed strips frame the flight deck without turning the whole room orange.
	if not plan.nose.is_empty() and not _has_painted_cockpit():
		var room: Rect2 = plan.nose_piece.rect
		for y: float in [room.position.y + 0.16, room.end.y - 0.16]:
			var lamp := Rect2(Vector2(room.position.x + 0.72, y) * PX - Vector2(23.0, 4.0),
					Vector2(46.0, 8.0))
			c.draw_rect(lamp.grow(6.0), Color(AMBER, 0.09))
			c.draw_rect(lamp, Color(AMBER, 0.88))
			c.draw_rect(lamp.grow(-2.0), Color(1.0, 0.86, 0.55, 0.75))
	# Floor guide lights along the rooms whose genre asks for them.
	for piece: Dictionary in plan.pieces:
		if bool(piece.get("open_deck", false)) or not piece.look.get("guide", false) \
				or piece.look.has("wall_cap_texture"):
			continue
		var r: Rect2 = piece.rect
		var along := r.size.x >= r.size.y
		var length := r.size.x if along else r.size.y
		for i in int(length / 0.9):
			var at := Vector2(r.position.x + 0.45 + i * 0.9, r.end.y - 0.35) if along \
					else Vector2(r.end.x - 0.35, r.position.y + 0.45 + i * 0.9)
			_led(c, at * PX, CYAN, i * 0.35)
