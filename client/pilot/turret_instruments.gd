extends Control
## The instruments of the gunner: where the turret points relative to the vessel (bearing dial and
## elevation scale), the radar that selects a target, and what is known of the target selected. It
## holds the selection; the targets themselves are given each frame by the pilot view.



const INK := Color("b9d3cd")
const DIM := Color("6f8580")
const WARN := Color("e0705a")
const PLATE := Color(0.05, 0.07, 0.08, 0.92)
const SIDE := 168.0
const EDGE := 16.0
const BOTTOM := 40.0
const FONT_SIZE := 13
const LINE := 18.0
## The scope is logarithmic: a kilometre at its centre, the reach of the radar at its rim.
const SCOPE_NEAR_M := 1000.0
const SCOPE_FAR_M := 1.0e8
const SCOPE_RINGS_M: Array[float] = [1.0e4, 1.0e6]

## The player's texts, received from the pilot view, and the fight, from the world view.
var texts: RefCounted
var combat: Node
## The identifier of the target selected, empty when nothing is.
var selected := ""

var _targets: Array[Dictionary] = []
var _radar_state := "unavailable"
var _attacked_by := ""
var _font := ThemeDB.fallback_font


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## What can be selected now, each {id, vessel_class, at (metres, frame of the vessel), hostile,
## closing_m_s}, and the state of the radar.
func show_targets(targets: Array[Dictionary], radar_state: String) -> void:
	_targets = targets
	_radar_state = radar_state
	# An attacker is selected when it shows up; the gunner may then look at something else.
	var attacker := ""
	for one: Dictionary in _targets:
		if one.hostile:
			attacker = one.id
	if attacker != _attacked_by:
		_attacked_by = attacker
		if not attacker.is_empty():
			selected = attacker
	if target().is_empty():
		selected = ""
	queue_redraw()


## The target selected, empty when there is none.
func target() -> Dictionary:
	if selected.is_empty():
		return {}
	for one: Dictionary in _targets:
		if one.id == selected:
			return one
	return {}


## Selects the next target (1) or the previous one (-1).
func step_target(step: int) -> void:
	var known := _identified()
	if known.is_empty():
		return
	for index in known.size():
		if known[index].id == selected:
			selected = known[posmod(index + step, known.size())].id
			return
	selected = known[0 if step > 0 else -1].id


## Selects the target nearest to the line of sight.
func select_nearest() -> void:
	var sight: Vector3 = combat.aim() * Vector3.FORWARD
	var best := -2.0
	for one: Dictionary in _identified():
		var near := sight.dot(one.at.normalized())
		if near > best:
			best = near
			selected = one.id


## A contact without a registration is on the scope but cannot be followed.
func _identified() -> Array[Dictionary]:
	return _targets.filter(func(one: Dictionary) -> bool: return not one.id.is_empty())


## The bearing of a direction in the frame of the vessel, in degrees from the nose, positive to
## starboard, and its elevation.
static func angles(at: Vector3) -> Vector2:
	return Vector2(rad_to_deg(atan2(at.x, -at.z)), rad_to_deg(atan2(at.y, Vector2(at.x, at.z).length())))


func _draw() -> void:
	if combat == null or size.x < 4.0 * SIDE or size.y < 2.0 * SIDE:
		return
	var top := size.y - SIDE - BOTTOM
	_paint_bearing(Rect2(EDGE, top, SIDE, SIDE))
	_paint_elevation(Rect2(EDGE + SIDE + 6.0, top, 76.0, SIDE))
	_paint_target(Rect2(size.x - EDGE - SIDE - 6.0 - 216.0, top, 216.0, SIDE))
	_paint_scope(Rect2(size.x - EDGE - SIDE, top, SIDE, SIDE))
	_paint_state()


func _paint_bearing(box: Rect2) -> void:
	draw_rect(box, PLATE)
	var centre := box.get_center() + Vector2(0, 8)
	var radius := 60.0
	for degree in range(0, 360, 10):
		var way := Vector2.UP.rotated(deg_to_rad(degree))
		draw_line(centre + way * radius, centre + way * (radius - (9.0 if degree % 30 == 0 else 5.0)),
				DIM, 1.0, true)
	_paint_vessel(centre, 17.0)
	var turned := rad_to_deg(combat.yaw)
	_paint_ray(centre, combat.wanted_yaw, radius, Color(INK, 0.35))
	_paint_ray(centre, combat.yaw, radius, INK if combat.turret_works() else WARN)
	var chosen := target()
	if not chosen.is_empty():
		var way := Vector2.UP.rotated(deg_to_rad(angles(chosen.at).x))
		draw_circle(centre + way * (radius + 5.0), 3.0, _colour(chosen))
	_write(box.position + Vector2(8, 16), texts.text("client.turret.bearing",
			{"v": "%+d" % roundi(wrapf(turned, -180.0, 180.0))}), INK)


func _paint_ray(centre: Vector2, angle: float, radius: float, colour: Color) -> void:
	var way := Vector2.UP.rotated(angle)
	draw_line(centre + way * 6.0, centre + way * radius, colour, 1.8, true)


## The vessel seen from above, its nose up.
func _paint_vessel(centre: Vector2, half: float) -> void:
	draw_polyline(PackedVector2Array([centre + Vector2(0, -half), centre + Vector2(half * 0.4, -half * 0.3),
			centre + Vector2(half * 0.4, half), centre + Vector2(-half * 0.4, half),
			centre + Vector2(-half * 0.4, -half * 0.3), centre + Vector2(0, -half)]), DIM, 1.2, true)


func _paint_elevation(box: Rect2) -> void:
	draw_rect(box, PLATE)
	var range_deg: Array = combat.settings.player.pitch_deg
	var limits := Vector2(range_deg[0], range_deg[1])
	var span := Rect2(box.position.x + 34.0, box.position.y + 28.0, 0.0, box.size.y - 40.0)
	var height := func(degrees: float) -> float:
		return remap(degrees, limits.x, limits.y, span.end.y, span.position.y)
	draw_line(span.position, span.end, DIM, 1.0)
	for degree in range(ceili(limits.x / 10.0) * 10, floori(limits.y) + 1, 10):
		var y: float = height.call(degree)
		var major := degree % 30 == 0
		draw_line(Vector2(span.position.x, y), Vector2(span.position.x + (9.0 if major else 5.0), y),
				DIM, 1.0)
		if major:
			_write(Vector2(box.position.x + 6.0, y + 4.0), str(degree), DIM, 11)
	for mark: Array in [[combat.wanted_pitch, Color(INK, 0.35)],
			[combat.pitch, INK if combat.turret_works() else WARN]]:
		var tip := Vector2(span.position.x + 12.0, height.call(rad_to_deg(mark[0])))
		draw_colored_polygon(PackedVector2Array([tip, tip + Vector2(11, -5), tip + Vector2(11, 5)]), mark[1])
	var chosen := target()
	if not chosen.is_empty():
		var up := clampf(angles(chosen.at).y, limits.x, limits.y)
		draw_circle(Vector2(span.position.x + 32.0, height.call(up)), 3.0, _colour(chosen))
	_write(box.position + Vector2(8, 16), texts.text("client.turret.elevation",
			{"v": "%+d" % roundi(rad_to_deg(combat.pitch))}), INK)


func _paint_scope(box: Rect2) -> void:
	draw_rect(box, PLATE)
	var centre := box.get_center() + Vector2(0, 8)
	var radius := 68.0
	draw_arc(centre, radius, 0.0, TAU, 64, DIM, 1.0, true)
	_write(box.position + Vector2(8, 16), texts.text("client.turret.radar"), INK)
	if not combat.radar_works():
		return
	for ring in SCOPE_RINGS_M:
		draw_arc(centre, radius * _reach(ring), 0.0, TAU, 48, Color(DIM, 0.45), 1.0, true)
	_paint_vessel(centre, 6.0)
	# The field seen through the sight.
	for side: float in [-0.5, 0.5]:
		var way := Vector2.UP.rotated(combat.yaw + deg_to_rad(float(combat.settings.player.field_of_view)) * side)
		draw_line(centre + way * 10.0, centre + way * radius, Color(INK, 0.3), 1.0, true)
	for one: Dictionary in _targets:
		var way := Vector2.UP.rotated(deg_to_rad(angles(one.at).x))
		var at := centre + way * radius * _reach(one.at.length())
		draw_circle(at, 2.6, _colour(one))
		if one.id == selected:
			draw_rect(Rect2(at - Vector2(6, 6), Vector2(12, 12)), _colour(one), false, 1.2)


## How far from the centre of the scope a distance is, from 0 to 1.
static func _reach(distance_m: float) -> float:
	return clampf(log(maxf(distance_m, SCOPE_NEAR_M) / SCOPE_NEAR_M)
			/ log(SCOPE_FAR_M / SCOPE_NEAR_M), 0.12, 1.0)


func _paint_target(box: Rect2) -> void:
	draw_rect(box, PLATE)
	var at := box.position + Vector2(10, 16)
	_write(at, texts.text("client.turret.target"), INK)
	var chosen := target()
	if chosen.is_empty():
		_write(at + Vector2(0, LINE * 1.4), texts.text(_no_target()), DIM)
		return
	var distance: float = chosen.at.length()
	var to := angles(chosen.at)
	var rows: Array[Array] = [
		["client.turret.distance", _length(distance)],
		["client.turret.closing", _speed(chosen.closing_m_s)],
		["client.turret.towards", "%+d° / %+d°" % [roundi(to.x), roundi(to.y)]],
	]
	var reach: bool = distance <= float(combat.settings.range_m)
	if reach:
		rows.append(["client.turret.flight", texts.text("client.mfd.unit.s",
				{"v": "%.1f" % (distance / float(combat.settings.bolt_m_s))})])
	_write(at + Vector2(0, LINE * 1.4), texts.text("client.radar.label",
			{"class": texts.text(chosen.vessel_class), "registration": chosen.id}), _colour(chosen))
	for index in rows.size():
		var line := at + Vector2(0, LINE * (2.6 + index))
		_write(line, texts.text(rows[index][0]), DIM)
		_write(line + Vector2(92, 0), rows[index][1], INK)
	if not reach:
		_write(at + Vector2(0, LINE * (3.0 + rows.size())), texts.text("client.turret.out_of_range"), WARN)


func _no_target() -> String:
	if combat.moored:
		return "client.turret.radar_moored"
	return "client.turret.no_target" if _radar_state == "on" else "client.turret.no_radar"


func _length(metres: float) -> String:
	if metres < 10000.0:
		return texts.text("client.combat.distance", {"v": roundi(metres)})
	return texts.text("client.mfd.unit.km", {"v": roundi(metres / 1000.0)})


## Positive when the target comes closer.
func _speed(metres_s: float) -> String:
	if absf(metres_s) < 1000.0:
		return texts.text("client.turret.unit.m_s", {"v": "%+d" % roundi(metres_s)})
	return texts.text("client.mfd.unit.km_s", {"v": "%+.1f" % (metres_s / 1000.0)})


## What keeps the gunner from firing or from seeing, under the line of sight, and the controls.
func _paint_state() -> void:
	var states: Array[String] = []
	if not combat.turret_works():
		states.append("client.combat.turret_out")
	elif combat.moored:
		states.append("client.turret.locked")
	if not combat.radar_works():
		states.append("client.turret.radar_out")
	for index in states.size():
		_write_centred(size.y / 2.0 + 92.0 + index * 20.0, texts.text(states[index]), WARN, 15)
	_write_centred(size.y - 8.0, texts.text("client.turret.controls"), DIM, 12)


func _colour(one: Dictionary) -> Color:
	return WARN if one.hostile else INK


func _write(at: Vector2, text: String, colour: Color, font_size := FONT_SIZE) -> void:
	draw_string(_font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, colour)


func _write_centred(y: float, text: String, colour: Color, font_size: int) -> void:
	# Readable over a lit planet as well.
	draw_string_outline(_font, Vector2(0, y), text, HORIZONTAL_ALIGNMENT_CENTER, size.x, font_size,
			5, Color(PLATE, 0.8))
	draw_string(_font, Vector2(0, y), text, HORIZONTAL_ALIGNMENT_CENTER, size.x, font_size, colour)
