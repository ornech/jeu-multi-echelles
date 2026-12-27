extends RefCounted
## The small NAV and the figures of the vessel drawn on the windshield (specs/noyau/vue-pilote.md,
## 3.5): the way of the flight with the vessel on it, where it goes, how far, how long and how fast.

const Figures := preload("res://pilot/figures.gd")
const SkyState := preload("res://pilot/sky_state.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const STEPS := 90
const MARK := Color("ffd84c")
## A hop from the ground of a body to its ground keeps within a quarter of its radius over it
## (route/hop.rs, TOP_SHARE): within a third, the speed is seen from that ground.
const GROUND_SHARE := 3.0


## What the small NAV says at `time`: {to, lines: [[name, value]]}. Empty
## without a destination.
static func read(sky: SkyState, texts: RefCounted, time: float) -> Dictionary:
	var jump: Dictionary = sky.operational().get("vessel", {}).get("jump", {})
	if not jump.is_empty() and time < float(jump.get("emerges_ms", 0)):
		return {"to": texts.place(str(jump.get("to", ""))), "lines": [
				[texts.text("client.pilot.hud.left"),
				MfdScreen.span(float(jump.emerges_ms) - time)]]}
	var flight: Dictionary = sky.operational().get("flight", {})
	if flight.is_empty() or time >= float(flight.end_ms):
		# Bound for somewhere without a thrust: the jump there is to come.
		var bound: Dictionary = sky.operational().get("vessel", {}).get("destination", {})
		return {} if bound.is_empty() else {"to": texts.place(str(bound.name)), "lines": [
				[texts.text("client.pilot.hud.distance"),
				Figures.kilometres(texts, float(bound.length_m))]]}
	var near := Flight.approach(sky, flight, time)
	var lines := [[texts.text("client.pilot.hud.distance"), Figures.kilometres(texts, near.distance)]]
	if not flight.has("manual"):
		lines.append([texts.text("client.pilot.hud.left"), MfdScreen.span(float(flight.end_ms) - time)])
	elif time < float(flight.manual.get("braking_ms", 0)):
		lines.append([texts.text("client.pilot.hud.braking"),
				MfdScreen.span(float(flight.manual.braking_ms) - time)])
	if near.has("closing"):
		lines.append([texts.text("client.pilot.hud.closing"), Figures.speed(texts, near.closing)])
	return {"to": texts.place(str(flight.to)), "lines": lines}


## The speed and the acceleration of the vessel, seen from the body it orbits, if any; within an
## third of its radius of its ground, where it hops from base to base, seen from that ground.
static func motion(sky: SkyState, texts: RefCounted, time: float) -> Array:
	var own := Flight.vessel(sky, time)
	var velocity: Vector2 = own.velocity
	var orbited := str(sky.orbiting().get("body", ""))
	if not orbited.is_empty():
		var body := Flight.body_state(sky, orbited, time)
		var out: Vector2 = own.position - body.position
		velocity -= body.velocity
		if out.length() < Flight.radius(sky, orbited) * (1.0 + 1.0 / GROUND_SHARE):
			velocity -= sky.ground(orbited, out)
	return [[texts.text("client.pilot.hud.speed"), Figures.speed(texts, velocity.length())],
			[texts.text("client.pilot.hud.acceleration"), texts.text("client.mfd.unit.m_s2_value",
			{"v": Figures.decimal((own.thrust as Vector2).length(), 2)})]]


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
	var last := Flight.shown_end(sky, flight)
	for step in STEPS + 1:
		var at := lerpf(float(flight.departure_ms), last, float(step) / STEPS)
		times.append(at)
		way.append(seen.call(Flight.state(flight, at).position, at))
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
