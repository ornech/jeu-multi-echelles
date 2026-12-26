extends Control
## The instruments of the gunner, drawn straight on the view: the radar whose graduated rim gives the
## bearing of the turret relative to the vessel, the elevation scale at its right, and at the other
## side what is known of the target selected. Everything has a dark edge to be read on a lit planet. It
## holds the selection; the targets themselves are given each frame by the pilot view.

const InstrumentFont := preload("res://pilot/instrument_font.gd")
const Figures := preload("res://pilot/figures.gd")
const INK := Color("b9d3cd")
const DIM := Color("8fa6a0")
const WARN := Color("e0705a")
const LOCKED := Color("e8c070")
const SHADE := Color(0.02, 0.03, 0.04, 0.42)
const RADIUS := 84.0
const EDGE := 58.0
const BOTTOM := 58.0
const FONT_SIZE := 13
const LINE := 18.0
## A contact stays off the vessel drawn at the centre of the scope: the share of its radius kept free.
const NEAREST := 0.12

## The player's texts, received from the pilot view, and the fight, from the world view.
var texts: RefCounted
var combat: Node
## The identifier of the target selected, empty when nothing is.
var selected := ""
## The time left before the arrival of the flight under way, empty without one.
var arrival := ""
## The range of the radar, among those of `combat.json`.
var range_km := 0.0

var _targets: Array[Dictionary] = []
var _radar_state := "unavailable"
var _attacked_by := ""
## Whether the range follows the attacker, until the gunner sets it.
var _follows := false
## The range set before the attacker showed up, given back once it is gone.
var _range_before := 0.0
var _font := InstrumentFont.PANEL
var _shadow := _soft_shadow()


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## What can be selected now, each {id, vessel_class, at (metres, frame of the vessel), hostile,
## closing_m_s}, and the state of the radar. Those beyond its range are left out.
func show_targets(targets: Array[Dictionary], radar_state: String) -> void:
	if range_km <= 0.0:
		range_km = float(combat.settings.radar_start_km)
	_radar_state = radar_state
	# An attacker is selected when it shows up; the gunner may then look at something else.
	var attacker := ""
	for one: Dictionary in targets:
		if one.hostile:
			attacker = one.id
			if attacker != _attacked_by:
				_range_before = range_km
				_follows = true
			if _follows:
				_close_in(one.at.length())
	if attacker != _attacked_by:
		_attacked_by = attacker
		if not attacker.is_empty():
			selected = attacker
		elif _range_before > 0.0:
			range_km = _range_before
	_targets = targets.filter(func(one: Dictionary) -> bool:
		return one.hostile or one.at.length() <= range_km * 1000.0)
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


## The least range that shows something at `distance_m`.
func _close_in(distance_m: float) -> void:
	for offered: float in combat.settings.radar_km:
		if distance_m <= offered * 1000.0:
			range_km = offered
			return


## The next range of the radar, back to the least after the greatest.
func next_range() -> void:
	var offered: Array = combat.settings.radar_km
	_follows = false
	range_km = float(offered[(offered.find(range_km) + 1) % offered.size()])


## Locks the target selected, the nearest to the line of sight when none is, or releases it.
func lock() -> void:
	if target().is_empty():
		select_nearest()
	combat.designate(target())
	combat.toggle_lock()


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
	if combat == null or size.x < 10.0 * RADIUS or size.y < 5.0 * RADIUS:
		return
	var centre := Vector2(EDGE + RADIUS, size.y - BOTTOM - RADIUS)
	var data := Vector2(size.x - EDGE, centre.y - RADIUS + 24.0)
	_dim(centre + Vector2(40.0, 0.0), Vector2(260.0, 200.0))
	if not target().is_empty():
		_dim(data + Vector2(-80.0, 30.0), Vector2(210.0, 130.0))
	_paint_radar(centre)
	_paint_elevation(centre + Vector2(RADIUS + 62.0, 0.0))
	_paint_target(data)
	_paint_state()


## Shades the view behind the marks, fading out before any edge: they stay legible over a lit planet.
func _dim(centre: Vector2, reach: Vector2) -> void:
	draw_texture_rect(_shadow, Rect2(centre - reach, reach * 2.0), false)


static func _soft_shadow() -> GradientTexture2D:
	var fade := Gradient.new()
	fade.set_color(0, Color(0.0, 0.01, 0.02, 0.62))
	fade.set_color(1, Color(0.0, 0.01, 0.02, 0.0))
	fade.add_point(0.5, Color(0.0, 0.01, 0.02, 0.5))
	var shadow := GradientTexture2D.new()
	shadow.gradient = fade
	shadow.fill = GradientTexture2D.FILL_RADIAL
	shadow.fill_from = Vector2(0.5, 0.5)
	shadow.fill_to = Vector2(1.0, 0.5)
	shadow.width = 128
	shadow.height = 128
	return shadow


## The radar, nose of the vessel up. Its rim and the line of sight stay when it is out of order.
func _paint_radar(centre: Vector2) -> void:
	_circle(centre, RADIUS, DIM, 1.2)
	for degree in range(0, 360, 10):
		var way := Vector2.UP.rotated(deg_to_rad(degree))
		var major := degree % 30 == 0
		_stroke(centre + way * RADIUS, centre + way * (RADIUS + (8.0 if major else 4.0)), DIM, 1.0)
	_paint_vessel(centre, 9.0)
	var colour := INK if combat.turret_works() else WARN
	var wanted := Vector2.UP.rotated(combat.wanted_yaw)
	_stroke(centre + wanted * (RADIUS - 8.0), centre + wanted * RADIUS, Color(INK, 0.5), 1.4)
	var sight := Vector2.UP.rotated(combat.yaw)
	_stroke(centre + sight * 13.0, centre + sight * RADIUS, colour, 1.6)
	var across := sight.orthogonal() * 5.0
	var tip := centre + sight * (RADIUS + 1.0)
	draw_colored_polygon(PackedVector2Array([tip, tip + sight * 10.0 + across, tip + sight * 10.0 - across]),
			colour)
	_write(Vector2(centre.x, centre.y - RADIUS - 18.0), texts.text("client.turret.bearing",
			{"v": "%+d" % roundi(wrapf(rad_to_deg(combat.yaw), -180.0, 180.0))}), colour, 0.5)
	if not combat.radar_works():
		return
	_write(Vector2(centre.x, centre.y + RADIUS + 26.0), texts.text("client.turret.range",
			{"v": Figures.whole(range_km)}), INK, 0.5)
	draw_arc(centre, RADIUS * 0.5, 0.0, TAU, 48, Color(DIM, 0.4), 1.0, true)
	# The field seen through the sight.
	for side: float in [-0.5, 0.5]:
		var way := sight.rotated(deg_to_rad(float(combat.settings.player.field_of_view)) * side)
		draw_line(centre + way * 13.0, centre + way * RADIUS, Color(INK, 0.3), 1.0, true)
	for one: Dictionary in _targets:
		var way := Vector2.UP.rotated(deg_to_rad(angles(one.at).x))
		var at := centre + way * RADIUS * _reach(one.at.length())
		draw_circle(at, 4.6, SHADE)
		draw_circle(at, 3.0, _colour(one))
		if one.id == selected:
			draw_rect(Rect2(at - Vector2(7, 7), Vector2(14, 14)), _colour(one), false, 1.4)


## The vessel seen from above, its nose up.
func _paint_vessel(centre: Vector2, half: float) -> void:
	draw_polyline(PackedVector2Array([centre + Vector2(0, -half), centre + Vector2(half * 0.4, -half * 0.3),
			centre + Vector2(half * 0.4, half), centre + Vector2(-half * 0.4, half),
			centre + Vector2(-half * 0.4, -half * 0.3), centre + Vector2(0, -half)]), DIM, 1.2, true)


## As tall as the radar, `middle` being the middle of its line.
func _paint_elevation(middle: Vector2) -> void:
	var limits := Vector2(combat.settings.player.pitch_deg[0], combat.settings.player.pitch_deg[1])
	var height := func(degrees: float) -> float:
		return remap(degrees, limits.x, limits.y, middle.y + RADIUS, middle.y - RADIUS)
	_stroke(middle + Vector2(0, RADIUS), middle - Vector2(0, RADIUS), DIM, 1.2)
	for degree in range(ceili(limits.x / 10.0) * 10, floori(limits.y) + 1, 10):
		var y: float = height.call(degree)
		var major := degree % 30 == 0
		_stroke(Vector2(middle.x - (8.0 if major else 4.0), y), Vector2(middle.x, y), DIM, 1.0)
		if major:
			_write(Vector2(middle.x - 12.0, y + 4.0), str(degree), DIM, 1.0, 11)
	# Below this stop the guns would enter our hull.
	var stop := Vector2(middle.x + 2.0, height.call(rad_to_deg(combat.lowest_pitch(combat.yaw))))
	_stroke(Vector2(stop.x, middle.y + RADIUS), stop, DIM, 4.0)
	var colour := INK if combat.turret_works() else WARN
	var wanted: float = height.call(rad_to_deg(combat.wanted_pitch))
	_stroke(Vector2(middle.x, wanted), Vector2(middle.x + 8.0, wanted), Color(INK, 0.5), 1.4)
	var tip := Vector2(middle.x + 1.0, height.call(rad_to_deg(combat.pitch)))
	draw_colored_polygon(PackedVector2Array([tip, tip + Vector2(10, -5), tip + Vector2(10, 5)]), colour)
	var chosen := target()
	if not chosen.is_empty():
		var at := Vector2(middle.x + 19.0, height.call(clampf(angles(chosen.at).y, limits.x, limits.y)))
		draw_circle(at, 4.6, SHADE)
		draw_circle(at, 3.0, _colour(chosen))
	_write(Vector2(middle.x, middle.y - RADIUS - 18.0), texts.text("client.turret.elevation",
			{"v": "%+d" % roundi(rad_to_deg(combat.pitch))}), colour, 0.5)
	_write(Vector2(middle.x, middle.y + RADIUS + 26.0), texts.text("client.turret.torpedoes",
			{"v": combat.torpedoes}), LOCKED if combat.can_launch()
			else INK if combat.torpedoes > 0 else DIM, 0.5)


## How far from the centre of the scope a distance is, from 0 to 1.
func _reach(distance_m: float) -> float:
	return clampf(distance_m / (range_km * 1000.0), NEAREST, 1.0)


## What is known of the target selected, against the right edge.
func _paint_target(at: Vector2) -> void:
	var chosen := target()
	if chosen.is_empty():
		_write(at, texts.text(_no_target()), DIM, 1.0)
		return
	var distance: float = chosen.at.length()
	var rows: Array[Array] = [
		["client.turret.distance", _length(distance)],
		["client.turret.closing", _speed(chosen.closing_m_s)],
	]
	var reach: bool = distance <= float(combat.settings.range_m)
	if reach:
		rows.append(["client.turret.flight", texts.text("client.mfd.unit.s",
				{"v": Figures.decimal(distance / float(combat.settings.bolt_m_s), 1)})])
	_write(at, texts.text("client.radar.label",
			{"class": texts.text(chosen.vessel_class), "registration": chosen.id}), _colour(chosen), 1.0, 15)
	for index in rows.size():
		var line := at + Vector2(0, LINE * (1.4 + index))
		_write(line - Vector2(96, 0), texts.text(rows[index][0]), DIM, 1.0)
		_write(line, rows[index][1], INK, 1.0)
	if not reach:
		_write(at + Vector2(0, LINE * (1.6 + rows.size())), texts.text("client.turret.out_of_range"), WARN, 1.0)


func _no_target() -> String:
	if combat.moored:
		return "client.turret.radar_moored"
	return "client.turret.no_target" if _radar_state == "on" else "client.turret.no_radar"


func _length(metres: float) -> String:
	if metres < 10000.0:
		return texts.text("client.combat.distance", {"v": Figures.whole(metres)})
	return Figures.kilometres(texts, metres)


## Positive when the target comes closer.
func _speed(metres_s: float) -> String:
	if absf(metres_s) < 1000.0:
		return texts.text("client.turret.unit.m_s", {"v": Figures.whole(metres_s, true)})
	return texts.text("client.mfd.unit.km_s", {"v": Figures.decimal(metres_s / 1000.0, 1, true)})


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
	if combat.tracking:
		_write_centred(size.y / 2.0 + 72.0, texts.text("client.turret.lock_held" if combat.locked()
				else "client.turret.lock_coming"), LOCKED, 15)
	if not arrival.is_empty():
		_write_centred(size.y - 28.0, texts.text("client.turret.arrival", {"time": arrival}), INK, 13)
	_write_centred(size.y - 8.0, texts.text("client.turret.controls"), DIM, 12)


func _colour(one: Dictionary) -> Color:
	return WARN if one.hostile else INK


func _stroke(from: Vector2, to: Vector2, colour: Color, width: float) -> void:
	draw_line(from, to, SHADE, width + 2.4, true)
	draw_line(from, to, colour, width, true)


func _circle(centre: Vector2, radius: float, colour: Color, width: float) -> void:
	draw_arc(centre, radius, 0.0, TAU, 72, SHADE, width + 2.4, true)
	draw_arc(centre, radius, 0.0, TAU, 72, colour, width, true)


## Writes `text` with `share` of its width at the left of `at`: 0 starts there, 1 ends there.
func _write(at: Vector2, text: String, colour: Color, share: float, font_size := FONT_SIZE) -> void:
	var width := _font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	var from := at - Vector2(width * share, 0.0)
	draw_string_outline(_font, from, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, 5, Color(SHADE, 0.75))
	draw_string(_font, from, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, colour)


func _write_centred(y: float, text: String, colour: Color, font_size: int) -> void:
	_write(Vector2(size.x / 2.0, y), text, colour, 0.5, font_size)
