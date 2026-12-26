extends RefCounted
## Where a vessel on a programmed flight looks (specs/noyau/vue-pilote.md, 3.5): along its way, as
## seen from the place it leaves, then, little by little, from the one it goes to. So it leaves a
## base upwards and comes down on another with that base straight ahead, however fast both turn.

const SkyState := preload("res://pilot/sky_state.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const Motion := preload("res://pilot/motion.gd")
## Its way tells nothing at the very ends, where it is at rest at a place: it is read this far inside.
const ENDS_MS := 1000.0
## The last way to a berth is so slow that its way tells little by the end: from this long before the
## arrival, 12 real seconds, the vessel keeps its nose on the place, and turns with it.
const BERTHING_MS := 300000.0
## The share of a flight over which the place it goes to replaces the one it leaves: near either, the
## vessel is so slow that the least part of the other would turn it.
const CROSSING := Vector2(0.25, 0.75)
## A flight starts from the place it names within these: otherwise the vessel was adrift.
const AT_PLACE_M := 1000.0
const AT_PLACE_M_S := 1.0


## The way the vessel looks at `time_ms` on `flight`, in the common plane; past its end, the one it
## ended on.
static func of(sky: SkyState, flight: Dictionary, time_ms: float) -> Vector2:
	var departure := float(flight.departure_ms)
	var arrival := float(flight.arrival_ms)
	var dock := sky.reached(flight)
	var ends := arrival - (ENDS_MS if dock.is_empty() else BERTHING_MS)
	var at := maxf(minf(time_ms, minf(ends, float(flight.end_ms) - ENDS_MS)), departure + ENDS_MS)
	var left := _left(sky, flight, at)
	var reached := left if bool(flight.get("clearance", false)) and not left.is_empty() \
			else _reached(sky, flight, at)
	if left.is_empty():
		left = reached
	var gone := smoothstep(CROSSING.x, CROSSING.y, inverse_lerp(departure, arrival, at))
	var own := Flight.exact(flight, at)
	var way := Vector2(own[2] - lerpf(left[2], reached[2], gone),
			own[3] - lerpf(left[3], reached[3], gone)).normalized()
	var held := minf(time_ms, arrival)
	if dock.is_empty() or held <= ends:
		return way
	return way.rotated(sky.bearing(dock, held) - sky.bearing(dock, ends))


## The place `flight` leaves, at `time_ms`; empty when it leaves none.
static func _left(sky: SkyState, flight: Dictionary, time_ms: float) -> PackedFloat64Array:
	var dock := sky.dock_named(str(flight.get("from", "")))
	if not dock.has("stand"):
		return PackedFloat64Array()
	var departure := float(flight.departure_ms)
	var apart := Motion.minus(Flight.exact(flight, departure), sky.place(dock, departure))
	return sky.place(dock, time_ms) \
			if Motion.distance(apart) < AT_PLACE_M and Motion.speed(apart) < AT_PLACE_M_S \
			else PackedFloat64Array()


## What `flight` goes to at `time_ms`: a place, a body to orbit, or the way it ends on.
static func _reached(sky: SkyState, flight: Dictionary, time_ms: float) -> PackedFloat64Array:
	var dock := sky.reached(flight)
	if not dock.is_empty():
		return sky.place(dock, time_ms)
	if not bool(flight.get("clearance", false)) and str(flight.get("to_body", "")) in sky.around():
		return sky.carried(str(flight.to_body), time_ms)
	return Flight.exact(flight, float(flight.arrival_ms))
