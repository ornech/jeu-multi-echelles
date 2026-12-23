extends Control
## What helps to follow the attacker over the windshield: a bracket on its hull, or an arrow at the
## edge towards it. At the turret, also the reticle, the point to shoot at and the turret frame; the
## mouse then turns the turret and its left button fires.

const Combat := preload("res://pilot/combat.gd")
const HUD := Color("7ff0c8")
const HOSTILE := Color("ff6a4d")
const FRAME := Color("161c23")
const EDGE := 46.0

var texts: RefCounted
var combat: Combat
## The camera of the windshield: the same angle of view, along the width.
var field_of_view := 80.0
## Whether the player sits at the turret, and whether the mouse is theirs to aim with.
var manned := false
var armed := false


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(_delta: float) -> void:
	if is_visible_in_tree():
		queue_redraw()


## The mouse while it is captured by the turret.
func _input(event: InputEvent) -> void:
	if not armed:
		return
	if event is InputEventMouseMotion:
		combat.turn(event.relative)
	elif event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_LEFT:
			combat.trigger = event.pressed
	else:
		return
	get_viewport().set_input_as_handled()


## Where `point`, in the frame of the vessel, falls on the view, INF behind it.
func place(point: Vector3) -> Vector2:
	var local := _local(point)
	if local.z >= -0.01:
		return Vector2.INF
	return size / 2.0 + Vector2(local.x, -local.y) / -local.z * _focal()


func _local(point: Vector3) -> Vector3:
	return combat.aim().inverse() * point if manned else point


func _focal() -> float:
	return size.x / 2.0 / tan(deg_to_rad(field_of_view) / 2.0)


func _draw() -> void:
	if combat == null or not has_room():
		return
	if manned:
		_paint_turret()
	if combat.showing():
		_paint_attacker()


## Before the first layout the glass has no size: there is nowhere to draw the marks.
func has_room() -> bool:
	return minf(size.x, size.y) > 2.0 * EDGE


func _paint_attacker() -> void:
	var at := place(combat.attacker)
	var colour := HOSTILE if combat.fighting() else Color(HOSTILE, 0.5)
	if not Rect2(Vector2.ZERO, size).grow(-EDGE).has_point(at):
		var local := _local(combat.attacker)
		var way := Vector2(local.x, -local.y).normalized()
		if way == Vector2.ZERO:
			way = Vector2.RIGHT
		var room := size / 2.0 - Vector2(EDGE, EDGE)
		var tip := size / 2.0 + way * minf(room.x / maxf(absf(way.x), 0.001),
				room.y / maxf(absf(way.y), 0.001))
		var side := way.orthogonal() * 13.0
		draw_colored_polygon(PackedVector2Array([tip + way * 20.0, tip + side, tip - side]), colour)
		return
	var half := maxf(combat.their_size().z * 0.6 / combat.attacker.length() * _focal(), 14.0)
	for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]:
		var tip := at + corner * half
		draw_polyline(PackedVector2Array([tip - Vector2(corner.x * half * 0.4, 0), tip,
				tip - Vector2(0, corner.y * half * 0.4)]), colour, 1.8, true)
	draw_string(ThemeDB.fallback_font, at + Vector2(half + 8, 5), texts.text("client.combat.distance",
			{"v": roundi(combat.attacker.length())}), HORIZONTAL_ALIGNMENT_LEFT, -1, 13, colour)
	if manned and combat.fighting() and combat.turret_works():
		var ahead := place(combat.lead())
		if ahead != Vector2.INF:
			draw_line(at, ahead, Color(HUD, 0.35), 1.2, true)
			draw_arc(ahead, 7.0, 0.0, TAU, 24, HUD, 2.0, true)


## The posts of the turret window, then the reticle.
func _paint_turret() -> void:
	var post := size.x * 0.075
	for right: bool in [false, true]:
		var edge := size.x if right else 0.0
		var inward := -1.0 if right else 1.0
		draw_colored_polygon(PackedVector2Array([Vector2(edge, 0), Vector2(edge + inward * post * 1.9, 0),
				Vector2(edge + inward * post * 0.45, size.y * 0.5),
				Vector2(edge + inward * post * 1.9, size.y), Vector2(edge, size.y)]), FRAME)
	draw_rect(Rect2(0, size.y - 26.0, size.x, 26.0), FRAME)
	var centre := size / 2.0
	var works := combat.turret_works()
	var colour := HUD if works else HOSTILE
	draw_arc(centre, 26.0, 0.0, TAU, 48, Color(colour, 0.8), 1.6, true)
	draw_circle(centre, 2.0, colour)
	for side: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP, Vector2.DOWN]:
		draw_line(centre + side * 34.0, centre + side * 62.0, Color(colour, 0.8), 1.6, true)
	if not works:
		draw_string(ThemeDB.fallback_font, Vector2(0, centre.y + 96.0),
				texts.text("client.combat.turret_out"), HORIZONTAL_ALIGNMENT_CENTER, size.x, 18, HOSTILE)
