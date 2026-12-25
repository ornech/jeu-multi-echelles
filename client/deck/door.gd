extends Node2D
## A two-leaf sliding door of the aboard view, taken from `tools/deck`. Its leaves stop light, so
## the next room lights up as they open. Drawn along the local x axis and rotated for vertical walls.

const PX := 96.0
const DeckPlan := preload("res://deck/deck_plan.gd")

var openness := 0.0
## Whether the door was last told to open.
var wanted_open := false
## Captain's cabin door: the player toggles it explicitly; ordinary doors open on approach.
var manual := false
var length := 1.4
var centre := Vector2.ZERO
## The leaves slid: what they hide of the light changed.
signal moved

var _occluders: Array[LightOccluder2D] = []
var _lamp: Node2D
@export var control_box_size_m := Vector2(0.26, 0.18)
@export var control_box_jamb_gap_m := 0.12

## Stable room-pair key shared with the kernel (FNV-1a over the ordered names), 52 bits
## so that it survives a JSON number read as a double.
var key := 0
## Bit n is set when the control box of side n is destroyed; the server owns it.
var broken := 0
## The service the door is reserved to, empty when anyone may pass.
var service := ""
## The last state sent by the server for this door (worker, repair), empty when unknown.
var server := {}
var generation := 0
## Seconds of the smoke and spark animation of a destroyed box.
var _fx_time := 0.0
var _control_frame := StyleBoxFlat.new()
var _controls: Node2D
var _trim: Texture2D


## The kernel's key of the door between two rooms.
static func key_of(first: String, second: String) -> int:
	var low := first if first <= second else second
	var high := second if first <= second else first
	var hash := -3750763034362895579
	for byte in low.to_utf8_buffer():
		hash = (hash ^ byte) * 1099511628211
	hash = hash * 1099511628211
	for byte in high.to_utf8_buffer():
		hash = (hash ^ byte) * 1099511628211
	return hash & 0xfffffffffffff


## The control box (0 or 1) whose surroundings contain the point in metres, or -1.
func box_side_at(point_m: Vector2, margin: float) -> int:
	var local := (point_m - centre).rotated(-rotation) * PX
	var boxes := control_boxes()
	for index in boxes.size():
		if boxes[index].grow(margin * PX).has_point(local):
			return index
	return -1


## A destroyed box keeps the door shut; this is the point to walk to for repairing it.
func box_centre(side: int) -> Vector2:
	return centre + (control_boxes()[side].get_center() / PX).rotated(rotation)


func set_fault(mask: int, new_generation: int) -> void:
	generation = new_generation
	if mask == broken:
		return
	broken = mask
	if _controls != null:
		_controls.queue_redraw()


func setup(door: Dictionary, trim: Texture2D = null) -> void:
	_trim = trim
	key = key_of(str(door.between[0]), str(door.between[1]))
	service = str(door.get("service", ""))
	_control_frame.bg_color = Color("26343f")
	_control_frame.border_color = Color("8c9da6")
	_control_frame.set_border_width_all(2)
	_control_frame.set_corner_radius_all(3)
	length = door.hi - door.lo
	var mid: float = (door.lo + door.hi) * 0.5
	centre = Vector2(door.line, mid) if door.axis == "v" else Vector2(mid, door.line)
	position = centre * PX
	rotation = PI * 0.5 if door.axis == "v" else 0.0
	# The sill and jambs frame the passage without covering people who cross it.
	z_index = 4
	var half := length * PX * 0.5
	for side in 2:
		var occluder := LightOccluder2D.new()
		var shape := OccluderPolygon2D.new()
		var x0 := -half if side == 0 else 0.0
		shape.polygon = PackedVector2Array([Vector2(x0, -3), Vector2(x0 + half, -3),
				Vector2(x0 + half, 3), Vector2(x0, 3)])
		occluder.occluder = shape
		add_child(occluder)
		_occluders.append(occluder)
	_lamp = preload("res://deck/layer.gd").new()
	var unshaded := CanvasItemMaterial.new()
	unshaded.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_lamp.material = unshaded
	_lamp.painter = _paint_lamps
	add_child(_lamp)
	_controls = preload("res://deck/layer.gd").new()
	_controls.z_index = 5
	_controls.material = unshaded
	_controls.painter = _paint_controls
	add_child(_controls)


func advance(delta: float, wanted: bool) -> void:
	wanted = wanted and broken == 0
	wanted_open = wanted
	if broken != 0:
		_fx_time += delta
		_controls.queue_redraw()
	var before := openness
	openness = move_toward(openness, 1.0 if wanted else 0.0, delta * 2.6)
	if is_equal_approx(before, openness):
		return
	var slide := openness * length * PX * 0.5 * 0.94
	_occluders[0].position.x = -slide
	_occluders[1].position.x = slide
	moved.emit()
	queue_redraw()
	_lamp.queue_redraw()
	_controls.queue_redraw()


func _draw() -> void:
	var half := length * PX * 0.5
	# Sill and jambs.
	draw_rect(Rect2(-half, -10, half * 2.0, 20), Color("171c21") if _trim == null
			else Color("2a2621"))
	for x: float in [-half + 8.0, half - 14.0]:
		draw_rect(Rect2(x, -10, 6, 20), Color("c9a236"))
	var visible_width := half * (1.0 - openness * 0.94)
	for side: float in [-1.0, 1.0]:
		var leaf := Rect2(-half if side < 0.0 else half - visible_width, -9, visible_width, 18)
		if leaf.size.x < 2.0:
			continue
		if _trim == null:
			draw_rect(leaf, Color("8794a2"))
		else:
			var source_size := _trim.get_size()
			var visible := source_size.x * visible_width / half
			var left := source_size.x - visible if side < 0.0 else 0.0
			draw_texture_rect_region(_trim, leaf, Rect2(left, 0, visible, source_size.y))
		draw_rect(leaf, Color("0b0f13"), false, 2.0)
		draw_rect(Rect2(leaf.position + Vector2(3, 3), Vector2(maxf(leaf.size.x - 6, 0), 3)),
				Color(1, 1, 1, 0.22))
		var edge := leaf.end.x - 6.0 if side < 0.0 else leaf.position.x + 2.0
		draw_rect(Rect2(edge, -7, 4, 14), Color("2a323a"))
	for x: float in [-half - 12.0, half - 6.0]:
		var jamb := Rect2(x, -17, 18, 34)
		if _trim == null:
			draw_rect(jamb, Color("414b55"))
		else:
			var source_size := _trim.get_size()
			draw_texture_rect_region(_trim, jamb, Rect2(0, 0, source_size.x / 12.0, source_size.y))
		draw_rect(jamb, Color("0b0f13"), false, 2.0)


func _paint_lamps(c: CanvasItem) -> void:
	var half := length * PX * 0.5
	var colour := Color("63e6a0") if openness > 0.6 else Color("ffb347")
	for x: float in [-half - 3.0, half + 3.0]:
		c.draw_circle(Vector2(x, 0), 9.0, Color(colour, 0.14))
		c.draw_circle(Vector2(x, 0), 3.2, colour)


## One controller on each room-facing wall surface, outside the opening and its frame.
func control_boxes() -> Array[Rect2]:
	var found: Array[Rect2] = []
	var along := length * 0.5 + control_box_jamb_gap_m + control_box_size_m.x * 0.5
	var across := DeckPlan.WALL * 0.5 + control_box_size_m.y * 0.5
	for side: float in [-1.0, 1.0]:
		var centre_m := Vector2(side * along, side * across)
		found.append(Rect2((centre_m - control_box_size_m * 0.5) * PX, control_box_size_m * PX))
	return found


func _paint_controls(c: CanvasItem) -> void:
	var boxes := control_boxes()
	for index in boxes.size():
		var rect := boxes[index]
		if broken & (1 << index) != 0:
			_paint_destroyed_box(c, rect, index)
			continue
		c.draw_style_box(_control_frame, rect)
		var screen := rect.grow(-4.0)
		c.draw_rect(screen, Color("102e39"))
		c.draw_line(screen.position + Vector2(3, screen.size.y * 0.5),
			screen.end - Vector2(3, screen.size.y * 0.5), Color("69d6e5"), 2.0)
		c.draw_circle(rect.position + Vector2(4, 4), 1.4, Color("b9c9cf"))


## A destroyed box: scorched casing, a hole, rising smoke and now and then a small burst of sparks.
func _paint_destroyed_box(c: CanvasItem, rect: Rect2, index: int) -> void:
	var up := Vector2.UP.rotated(-global_rotation)
	var centre_point := rect.get_center()
	c.draw_rect(rect, Color("0b0908"))
	c.draw_rect(rect, Color("3a2a22"), false, 1.5)
	c.draw_circle(centre_point + Vector2(2, 1), rect.size.y * 0.28, Color("000000"))
	c.draw_line(rect.position + Vector2(2, 2), centre_point, Color("1d1511"), 2.0)
	var clock := _fx_time + index * 0.9
	for puff in 4:
		var age := fposmod(clock * 0.55 + puff * 0.25, 1.0)
		var sway := sin(clock * 2.1 + puff * 1.9) * 5.0 * age
		var at := centre_point + up * (4.0 + age * 34.0) + up.orthogonal() * sway
		c.draw_circle(at, 3.0 + age * 7.0, Color(0.34, 0.34, 0.36, 0.5 * (1.0 - age)))
	var cycle := fposmod(clock, 2.0)
	var burst := -1
	var burst_age := 0.0
	if cycle < 0.14:
		burst = 0
		burst_age = cycle
	elif cycle >= 0.24 and cycle < 0.38:
		burst = 1
		burst_age = cycle - 0.24
	elif cycle >= 1.05 and cycle < 1.19:
		burst = 2
		burst_age = cycle - 1.05
	if burst >= 0:
		var facing := centre_point.normalized()
		var count := 1 if burst == 2 else 3
		for spark in count:
			var spread := float(spark) - float(count - 1) * 0.5
			var direction := facing.rotated(spread * 0.34)
			var length := 5.0 + 8.0 * (1.0 - burst_age / 0.14)
			var start := centre_point + facing * (2.0 + burst_age * 18.0)
			var tip := start + direction * length
			c.draw_line(start, tip, Color("ffad42"), 3.0, true)
			c.draw_line(start, tip, Color("fff0ad"), 1.5, true)
