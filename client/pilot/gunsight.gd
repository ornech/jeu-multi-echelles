extends Control
## The marks laid over what is seen outside. From the cockpit: a bracket on the hull of the attacker,
## or an arrow at the edge towards it. At the turret: the reticle, the same marks on the target
## selected on the radar, the point to shoot at when it is the attacker, and the window frame. The
## mouse then turns the turret, its left button fires, its right button locks the target, its wheel
## and its middle button select one; R changes the range of the radar, T launches a torpedo.

## The wheel asked for the next target (1) or the previous one (-1).
signal target_stepped(step: int)
## The middle button asked for the target nearest to the line of sight.
signal target_nearest_asked
## The right button asked to lock the target selected, or to release it.
signal lock_asked
signal range_asked

const InstrumentFont := preload("res://pilot/instrument_font.gd")
const Figures := preload("res://pilot/figures.gd")
const Combat := preload("res://pilot/combat.gd")
const HUD := Color("b9d3cd")
const HOSTILE := Color("e0705a")
const LOCKED := Color("e8c070")
const EDGE := 46.0

var texts: RefCounted
var combat: Combat
## The camera of the windshield: the same angle of view, along the width.
var field_of_view := 80.0
## Whether the player sits at the turret, and whether the mouse is theirs to aim with.
var manned := false
var armed := false
## At the turret, what is selected on the radar (turret_instruments.gd), empty when nothing is.
var target: Dictionary = {}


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
		elif event.pressed:
			match event.button_index:
				MOUSE_BUTTON_WHEEL_UP: target_stepped.emit(-1)
				MOUSE_BUTTON_WHEEL_DOWN: target_stepped.emit(1)
				MOUSE_BUTTON_MIDDLE: target_nearest_asked.emit()
				MOUSE_BUTTON_RIGHT: lock_asked.emit()
	elif event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode in [KEY_R, KEY_T]:
		if event.physical_keycode == KEY_R:
			range_asked.emit()
		else:
			combat.launch()
	else:
		return
	get_viewport().set_input_as_handled()


## A distance in metres, in kilometres when it is long.
func length_of(metres: float) -> String:
	if metres < 10000.0:
		return texts.text("client.combat.distance", {"v": Figures.whole(metres)})
	return Figures.kilometres(texts, metres)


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
	if not manned:
		if combat.showing():
			_paint_mark(combat.attacker, combat.their_size().z,
					HOSTILE if combat.fighting() else Color(HOSTILE, 0.5))
		return
	if not target.is_empty():
		_paint_mark(target.at, combat.their_size().z if target.hostile else 0.0,
				HOSTILE if target.hostile else HUD)
		if target.hostile and combat.fighting() and not combat.approaching() \
				and combat.turret_works():
			_paint_lead()
		if combat.tracking:
			_paint_lock(target.at)
	_paint_turret()


## The lock closes around the target, then stays around it.
func _paint_lock(point: Vector3) -> void:
	var at := place(point)
	if at == Vector2.INF:
		return
	var turn := PI / 4.0 * (1.0 - combat.lock)
	var half := lerpf(64.0, 30.0, combat.lock)
	var corners := PackedVector2Array()
	for corner in 5:
		corners.append(at + Vector2.UP.rotated(turn + corner * PI / 2.0) * half)
	draw_polyline(corners, LOCKED if combat.locked() else Color(LOCKED, 0.5), 1.8, true)


## Before the first layout the glass has no size: there is nowhere to draw the marks.
func has_room() -> bool:
	return minf(size.x, size.y) > 2.0 * EDGE


## A vessel `length` metres long at `point`, in the frame of ours.
func _paint_mark(point: Vector3, length: float, colour: Color) -> void:
	var at := place(point)
	if not Rect2(Vector2.ZERO, size).grow(-EDGE).has_point(at):
		var local := _local(point)
		var way := Vector2(local.x, -local.y).normalized()
		if way == Vector2.ZERO:
			way = Vector2.RIGHT
		var room := size / 2.0 - Vector2(EDGE, EDGE)
		var tip := size / 2.0 + way * minf(room.x / maxf(absf(way.x), 0.001),
				room.y / maxf(absf(way.y), 0.001))
		var side := way.orthogonal() * 13.0
		draw_polyline(PackedVector2Array([tip + side, tip + way * 14.0, tip - side]), colour, 2.0, true)
		return
	var half := maxf(length * 0.6 / point.length() * _focal(), 14.0)
	for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]:
		var tip := at + corner * half
		draw_polyline(PackedVector2Array([tip - Vector2(corner.x * half * 0.4, 0), tip,
				tip - Vector2(0, corner.y * half * 0.4)]), colour, 1.8, true)
	# The turret has its instruments for the distance.
	if not manned:
		draw_string(InstrumentFont.PANEL, at + Vector2(half + 8, 5), length_of(point.length()), HORIZONTAL_ALIGNMENT_LEFT, -1, 13, colour)


## Where to aim for a projectile fired now to meet the attacker, as the radar computes it.
func _paint_lead() -> void:
	var ahead := place(combat.lead())
	if ahead == Vector2.INF:
		return
	for side: Vector2 in [Vector2(1, 1), Vector2(1, -1)]:
		draw_line(ahead - side * 6.0, ahead + side * 6.0, HUD, 1.6, true)


## The reticle of the turret.
func _paint_turret() -> void:
	var centre := size / 2.0
	var colour := HUD if combat.can_fire() else HOSTILE
	for side: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP, Vector2.DOWN]:
		draw_line(centre + side * 7.0, centre + side * 34.0, Color(colour, 0.85), 1.4, true)
	# A graduation every degree, to judge an angle.
	for degree in range(1, 6):
		var x := tan(deg_to_rad(degree)) * _focal()
		for side: float in [-x, x]:
			draw_line(centre + Vector2(side, -4), centre + Vector2(side, 4), Color(colour, 0.6), 1.2, true)
	# Where the hand asks the turret to go, while it is on its way.
	var order := place(Basis(Vector3.UP, -combat.wanted_yaw) * Basis(Vector3.RIGHT, combat.wanted_pitch)
			* Vector3.FORWARD)
	if order != Vector2.INF and order.distance_to(centre) > 6.0:
		draw_arc(order, 4.0, 0.0, TAU, 20, Color(HUD, 0.6), 1.2, true)
