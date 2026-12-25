extends RefCounted
## The small NAV and the figures of the vessel drawn on the windshield (specs/noyau/vue-pilote.md,
## 3.5): the way of the flight with the vessel on it, where it goes, how far, how long and how fast.

const SkyState := preload("res://pilot/sky_state.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const STEPS := 90
const MARK := Color("ffd84c")
const FAR_M := 1.0e7


## What the small NAV says at `time`: {to, lines: [[name, value]]}. Empty at rest at a berth.
static func read(sky: SkyState, texts: RefCounted, time: float) -> Dictionary:
	var jump: Dictionary = sky.operational().get("vessel", {}).get("jump", {})
	if not jump.is_empty() and time < float(jump.get("emerges_ms", 0)):
		return {"to": texts.place(str(jump.get("to", ""))), "lines": [
				[texts.text("client.pilot.hud.left"),
				MfdScreen.span(float(jump.emerges_ms) - time)]]}
	var flight: Dictionary = sky.operational().get("flight", {})
	if flight.is_empty() or time >= float(flight.end_ms):
		return {}
	var near := Flight.approach(sky, flight, time)
	var lines := [[texts.text("client.pilot.hud.distance"), distance(texts, near.distance)],
			[texts.text("client.pilot.hud.left"), MfdScreen.span(float(flight.end_ms) - time)]]
	if near.has("closing"):
		lines.append([texts.text("client.pilot.hud.closing"), speed(texts, near.closing)])
	return {"to": texts.place(str(flight.to)), "lines": lines}


## The speed and the acceleration of the vessel, seen from the body it orbits, if any.
static func motion(sky: SkyState, texts: RefCounted, time: float) -> Array:
	var own := Flight.vessel(sky, time)
	var velocity: Vector2 = own.velocity
	var orbited := str(sky.orbiting().get("body", ""))
	if not orbited.is_empty():
		velocity -= Flight.body_state(sky, orbited, time).velocity
	return [[texts.text("client.pilot.hud.speed"), speed(texts, velocity.length())],
			[texts.text("client.pilot.hud.acceleration"), texts.text("client.mfd.unit.m_s2_value",
			{"v": "%.2f" % (own.thrust as Vector2).length()})]]


static func distance(texts: RefCounted, metres: float) -> String:
	return texts.text("client.mfd.unit.km", {"v": "%.1f" % (metres / 1000.0)
			if absf(metres) < FAR_M else grouped(metres / 1000.0)})


static func speed(texts: RefCounted, metres_per_second: float) -> String:
	return texts.text("client.mfd.unit.km_s", {"v": "%.3f" % (metres_per_second / 1000.0)})


static func grouped(value: float) -> String:
	var digits := str(roundi(value))
	var i := digits.length() - 3
	while i > 0:
		digits = digits.insert(i, " ")
		i -= 3
	return digits


## The map in `room`, north up, on `canvas`: the way done and the way left, the bodies there, the
## vessel and its destination.
static func paint(canvas: CanvasItem, room: Rect2, sky: SkyState, time: float, ink: Color) -> void:
	var flight: Dictionary = sky.operational().get("flight", {})
	if flight.is_empty():
		return
	var orbited := str(sky.orbiting().get("body", ""))
	var seen := func(position: Vector2, at: float) -> Vector2:
		return position if orbited.is_empty() \
				else position - Flight.body_state(sky, orbited, at).position
	var own: Vector2 = seen.call(Flight.vessel(sky, time).position, time)
	var way := PackedVector2Array()
	var times := PackedFloat64Array()
	for step in STEPS + 1:
		var at := lerpf(float(flight.departure_ms), float(flight.end_ms), float(step) / STEPS)
		times.append(at)
		way.append(seen.call(Flight.along(sky, flight, at).position, at))
	var bounds := Rect2(own, Vector2.ZERO)
	for point in way:
		bounds = bounds.expand(point)
	bounds = bounds.grow(maxf(maxf(bounds.size.x, bounds.size.y) * 0.12, 1000.0))
	var factor := minf(room.size.x / bounds.size.x, room.size.y / bounds.size.y)
	var middle := bounds.get_center()
	var place := func(point: Vector2) -> Vector2:
		return room.get_center() + (point - middle) * Vector2(factor, -factor)
	for key: String in sky.around():
		var at: Vector2 = place.call(seen.call(Flight.body_state(sky, key, time).position, time))
		var radius := maxf(Flight.radius(sky, key) * factor, 2.5)
		if room.has_point(at):
			canvas.draw_arc(at, minf(radius, room.size.y / 2.0), 0.0, TAU, 32, Color(ink, 0.5), 1.5, true)
	var here: Vector2 = place.call(own)
	var behind := PackedVector2Array()
	var ahead := PackedVector2Array([here])
	for step in way.size():
		(behind if times[step] < time else ahead).append(place.call(way[step]))
	behind.append(here)
	if behind.size() > 1:
		canvas.draw_polyline(behind, Color(ink, 0.35), 1.5, true)
	if ahead.size() > 1:
		canvas.draw_polyline(ahead, ink, 2.0, true)
		var end := ahead[ahead.size() - 1]
		canvas.draw_arc(end, 6.0, 0.0, TAU, 24, MARK, 2.0, true)
	canvas.draw_circle(here, 4.0, Color.WHITE, true, -1.0, true)
