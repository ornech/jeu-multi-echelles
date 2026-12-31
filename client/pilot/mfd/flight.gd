extends RefCounted
## Where the vessel and the bodies are at a time, for the MFD pages (specs/noyau/mfd-pilote.md,
## 3.1 and 3.3), after the prototype (tools/deck/mfd/navigation.gd). Display only: every value
## comes from the `pilot` and `sky` messages; the kernel decides.
## Lengths in metres, speeds in m/s, accelerations in m/s², times in world ms.

const SkyState := preload("res://pilot/sky_state.gd")
const Orbiting := preload("res://pilot/orbiting.gd")
const Motion := preload("res://pilot/motion.gd")
const LIGHT_M_S := 299792458.0
## The astronomical unit, m (exact by definition, IAU 2012).
const AU_M := 149597870700.0
## Standard gravity, m/s² (exact by definition).
const STANDARD_G := 9.80665


## The vessel along `flight` at `time_ms`: {"position", "velocity", "thrust"}, the thrust being that of
## its engines, which give none after a jump: the vessel slows down by what the jump left it.
static func state(flight: Dictionary, time_ms: float) -> Dictionary:
	var now := exact(flight, time_ms)
	return {"position": Motion.position(now), "velocity": Motion.velocity(now),
			"thrust": Vector2.ZERO if bool(flight.get("emerged", false)) else Vector2(now[4], now[5])}


## Whether `flight` goes from one unaligned ground place to another on the same body.
static func is_surface_flight(sky: SkyState, flight: Dictionary) -> bool:
	var body := str(flight.get("from_body", ""))
	if body.is_empty() or body != str(flight.get("to_body", "")) or not sky.bodies.has(body):
		return false
	var from := sky.dock_named(str(flight.get("from", "")))
	var to := sky.dock_named(str(flight.get("to", "")))
	return from.has("stand") and to.has("stand") \
			and str(from.get("body", "")) == body and str(to.get("body", "")) == body \
			and not bool(from.stand.get("aligned", false)) \
			and not bool(to.stand.get("aligned", false))


## A raw motion seen from the surface of `body`: translation is removed from position and velocity,
## rotation is removed from velocity, and thrust is only rotated. Raw coordinates are subtracted
## before becoming Vector2 values so a distant body does not lose precision.
static func surface_motion(sky: SkyState, body: String, motion: PackedFloat64Array, time_ms: float) -> Dictionary:
	var relative := body_relative_motion(sky, body, motion, time_ms)
	var relative_position: Vector2 = relative.position
	var relative_velocity: Vector2 = relative.velocity
	var angle := sky.spin(sky.bodies[body], time_ms)
	var basis := -angle
	return {"position": relative_position.rotated(basis),
			"velocity": (relative_velocity - sky.ground(body, relative_position)).rotated(basis),
			"thrust": Vector2(motion[4], motion[5]).rotated(basis) if motion.size() > 5 else Vector2.ZERO}


## A raw motion in inertial axes centred on `body`, without rotating the axes.
static func body_relative_motion(sky: SkyState, body: String, motion: PackedFloat64Array,
		_time_ms: float) -> Dictionary:
	var centre := sky.carried(body, _time_ms)
	return {"position": Vector2(motion[0] - centre[0], motion[1] - centre[1]),
			"velocity": Vector2(motion[2] - centre[2], motion[3] - centre[3]),
			"thrust": Vector2(motion[4], motion[5]) if motion.size() > 5 else Vector2.ZERO}


static func surface_flight_state(sky: SkyState, body: String, flight: Dictionary,
			time_ms: float) -> Dictionary:
	return surface_motion(sky, body, exact(flight, time_ms), time_ms)


static func surface_course_state(sky: SkyState, body: String, time_ms: float) -> Dictionary:
	return surface_motion(sky, body, sky.course(time_ms), time_ms)


static func body_relative_flight_state(sky: SkyState, body: String, flight: Dictionary,
			time_ms: float) -> Dictionary:
	return body_relative_motion(sky, body, exact(flight, time_ms), time_ms)


static func body_relative_course_state(sky: SkyState, body: String, time_ms: float) -> Dictionary:
	return body_relative_motion(sky, body, sky.course(time_ms), time_ms)


## The approach data in the rotating surface frame, including relative velocity to the moving place.
static func surface_approach(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var body := str(flight.get("to_body", ""))
	var own := surface_course_state(sky, body, time_ms)
	var target := surface_motion(sky, body, _goal(sky, flight, time_ms), time_ms)
	var sight: Vector2 = target.position - own.position
	return {"own": own, "target": target, "sight": sight,
			"velocity": target.velocity - own.velocity, "distance": sight.length()}


static func body_relative_approach(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var body := str(flight.get("to_body", ""))
	var own := body_relative_course_state(sky, body, time_ms)
	var target := body_relative_motion(sky, body, _goal(sky, flight, time_ms), time_ms)
	var sight: Vector2 = target.position - own.position
	return {"own": own, "target": target, "sight": sight,
			"velocity": target.velocity - own.velocity, "distance": sight.length()}


## `state` in doubles, as a motion of motion.gd followed by its acceleration: along the legs the kernel
## flies (trajectoire-a-bascule-libre.md, 3.6), straight on without thrust past the end of the flight.
static func exact(flight: Dictionary, time_ms: float) -> PackedFloat64Array:
	var legs: Array = flight.legs
	var low := 0
	var high := legs.size() - 1
	while low < high:
		var middle := (low + high + 1) / 2
		if float(legs[middle].start_ms) <= time_ms:
			low = middle
		else:
			high = middle - 1
	var leg: Dictionary = legs[low]
	var start := float(leg.start_ms)
	var end := maxf(float(flight.end_ms), start)
	var pushed := (clampf(time_ms, start, end) - start) / 1000.0
	var adrift := (time_ms - start) / 1000.0 - pushed
	var found := PackedFloat64Array([0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
	for axis in 2:
		var thrust := float(leg.thrust_nm_s2[axis]) / 1.0e9
		var velocity := float(leg.velocity_um_s[axis]) / 1.0e6
		found[axis + 2] = velocity + thrust * pushed
		found[axis] = float(leg.position_mm[axis]) / 1000.0 + velocity * pushed \
				+ 0.5 * thrust * pushed * pushed + found[axis + 2] * adrift
		found[axis + 4] = thrust if adrift == 0.0 and time_ms < end else 0.0
	return found


## The part of its highest acceleration the vessel pushes with at `time_ms`, from 0 to 1; 0 with no
## flight, once the thrust has ended, or when the vessel declares no highest acceleration.
static func thrust_share(flight: Dictionary, time_ms: float, ceiling_mm_s2: float) -> float:
	if flight.is_empty() or ceiling_mm_s2 <= 0.0 or time_ms < float(flight.departure_ms):
		return 0.0
	var thrust: Vector2 = state(flight, time_ms).thrust
	return clampf(thrust.length() * 1000.0 / ceiling_mm_s2, 0.0, 1.0)


## `thrust_share`, negative when the vessel pushes backwards: the pilot's order, or the braking of a
## programmed flight, against the way the vessel looks.
static func signed_share(sky: SkyState, time_ms: float, ceiling_mm_s2: float) -> float:
	var flight: Dictionary = sky.pilot.get("flight", {})
	var share := thrust_share(flight, time_ms, ceiling_mm_s2)
	if share == 0.0:
		return 0.0
	var backwards := bool(by_hand(flight).get("backward", false)) if flight.has("manual") \
			else sky.aim(time_ms).dot(state(flight, time_ms).thrust) < 0.0
	return -share if backwards else share


## The thrust the pilot commands by hand (specs/noyau/pilotage-auto-manuel.md); empty when the
## autopilot flies.
static func by_hand(flight: Dictionary) -> Dictionary:
	return flight.get("manual", {})


## When the way of `flight` stops being worth a drawing: its end, or, by hand, the braking point;
## without one, about when the destination would be reached at this pace.
static func shown_end(sky: SkyState, flight: Dictionary) -> float:
	var end := float(flight.end_ms)
	if not flight.has("manual"):
		return end
	if flight.manual.has("braking_ms"):
		return float(flight.manual.braking_ms)
	var from := maxf(float(flight.departure_ms), float(sky.pilot.get("time_ms", 0)))
	var own := state(flight, from)
	var left: float = own.position.distance_to(target(sky, flight, from).position)
	var pace := maxf(own.velocity.length(), sqrt(left * own.thrust.length()))
	return minf(from + left / maxf(pace, 1.0) * 1000.0, end)


## A body in the frame of the vessel: position and velocity at `time_ms`.
static func body_state(sky: SkyState, key: String, time_ms: float) -> Dictionary:
	return _seen(sky.carried(key, time_ms))


static func _seen(motion: PackedFloat64Array) -> Dictionary:
	return {"position": Motion.position(motion), "velocity": Motion.velocity(motion)}


## Whether a body is placed in the frame of the vessel: the central body or one of its satellites.
static func in_frame(sky: SkyState, key: String) -> bool:
	return key in sky.around()


static func radius(sky: SkyState, key: String) -> float:
	return float(sky.bodies.get(key, {}).get("radius_m", 0))


## The vessel shown at `time_ms`, as `state`; at a berth it has no speed of its own.
static func vessel(sky: SkyState, time_ms: float) -> Dictionary:
	var found := _seen(sky.course(time_ms))
	var flight: Dictionary = sky.pilot.get("flight", {})
	found.thrust = Vector2.ZERO if flight.is_empty() else state(flight, time_ms).thrust
	if flight.is_empty() and sky.moored():
		found.velocity = Vector2.ZERO
	return found


## The thrust that holds the vessel on its circle at `time_ms`, in m/s²; zero without one or once dry.
static func circling_thrust(sky: SkyState, time_ms: float) -> float:
	var circle := sky.circling()
	return 0.0 if circle.is_empty() or time_ms >= float(circle.dry_ms) \
			else float(circle.acceleration_mm_s2) / 1000.0


## The destination of the flight at `time_ms` (specs/noyau/mfd-nav.md, 3.1): where the vessel joins
## its orbit, turning with the body; what the autopilot would aim at, for a flight by hand; the
## place it leads to, moving with its body; that body without a place; otherwise the point of arrival,
## which a clearance keeps by the body it leaves.
static func target(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	return _seen(_goal(sky, flight, time_ms))


static func _goal(sky: SkyState, flight: Dictionary, time_ms: float) -> PackedFloat64Array:
	var orbit := sky.orbiting()
	if not orbit.is_empty():
		return Motion.plus(sky.carried(str(orbit.body), time_ms),
				Motion.still(float(orbit.x_m), float(orbit.y_m)))
	var hand := by_hand(flight)
	if not hand.is_empty():
		var aimed := PackedFloat64Array([float(hand.aim_x_m), float(hand.aim_y_m),
				float(hand.aim_velocity_mm_s[0]) / 1000.0, float(hand.aim_velocity_mm_s[1]) / 1000.0])
		return Motion.on(aimed, (time_ms - float(sky.pilot.get("time_ms", 0))) / 1000.0)
	var dock := sky.reached(flight)
	if not dock.is_empty():
		return sky.place(dock, time_ms)
	var end := Motion.still(float(flight.arrival_x_m), float(flight.arrival_y_m))
	if bool(flight.get("clearance", false)):
		var left := str(flight.get("from_body", ""))
		if in_frame(sky, left):
			var then := sky.carried(left, float(flight.arrival_ms))
			return Motion.plus(Motion.minus(end, Motion.still(then[0], then[1])),
					sky.carried(left, time_ms))
	elif in_frame(sky, str(flight.get("to_body", ""))):
		return sky.carried(str(flight.to_body), time_ms)
	return end


## The vessel as seen from the destination.
static func approach(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var there := _goal(sky, flight, time_ms)
	var left := Motion.minus(there, sky.course(time_ms))
	var sight := Motion.position(left)
	var velocity := -Motion.velocity(left)
	var distance := sight.length()
	var found := {"own": vessel(sky, time_ms), "target": _seen(there), "sight": sight,
			"distance": distance, "velocity": velocity}
	# Closer than this the line of sight means nothing.
	if distance > 100.0:
		found.closing = velocity.dot(sight / distance)
	return found


## The route error (specs/noyau/mfd-nav.md, 3.1): the signed angle, in radians, from the line of
## sight to the relative velocity, positive to the left (counter-clockwise, north up); NAN closer
## than 100 m or at rest relative to the destination.
static func route_error(near: Dictionary) -> float:
	if not near.has("closing") or near.velocity.is_zero_approx():
		return NAN
	return (near.sight as Vector2).angle_to(near.velocity)


## The next point of the flight at `time_ms` (specs/noyau/mfd-nav.md, 3.2): {"point", "time_ms",
## "distance", "speed"}, the point being jump, clearance_end, switch, arrival, drift, or
## braking for a flight by hand; distance and speed are relative to the destination. Nothing is ahead
## of a vessel that drifts, nor of one flown by hand on no way to stop at its destination.
static func next_point(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var end := float(flight.end_ms)
	if time_ms >= end:
		return {"point": "drift" if bool(flight.get("runs_dry", false)) else "arrival",
				"time_ms": end, "distance": 0.0, "speed": 0.0}
	var at := float(flight.arrival_ms)
	var point := "arrival"
	if flight.has("manual"):
		at = float(flight.manual.get("braking_ms", 0))
		if time_ms >= at:
			return {"point": "drift", "time_ms": end, "distance": 0.0, "speed": 0.0}
		point = "braking"
	elif bool(flight.get("clearance", false)):
		point = "jump" if bool(flight.get("braking", false)) else "clearance_end"
	elif time_ms < float(flight.switch_at_ms):
		point = "switch"
		at = float(flight.switch_at_ms)
	var there := state(flight, at)
	var speed: Vector2 = there.velocity
	if point != "switch":
		speed -= target(sky, flight, at).velocity
	return {"point": point, "time_ms": at,
			"distance": state(flight, time_ms).position.distance_to(there.position),
			"speed": speed.length()}


## Seconds light takes from the vessel to a body of the frame; -1 for a body out of it.
static func delay(sky: SkyState, from: Vector2, key: String, time_ms: float) -> float:
	if not in_frame(sky, key):
		return -1.0
	return from.distance_to(body_state(sky, key, time_ms).position) / LIGHT_M_S


## Closest pass of the flight by a body of the frame that is neither end of it:
## {"body", "distance", "time_ms"}, empty without such a body.
static func closest_pass(sky: SkyState, flight: Dictionary) -> Dictionary:
	var ends := [str(flight.get("from_body", "")), str(flight.get("to_body", ""))]
	var found := {}
	var steps := 400
	var end := shown_end(sky, flight)
	for key: String in sky.around():
		if key in ends or not sky.bodies[key].has("centre"):
			continue
		for step in steps + 1:
			var time := lerpf(float(flight.departure_ms), end, float(step) / steps)
			var gap: float = state(flight, time).position.distance_to(
					body_state(sky, key, time).position)
			if found.is_empty() or gap < found.distance:
				found = {"body": key, "distance": gap, "time_ms": time}
	return found
