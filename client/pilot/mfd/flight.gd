extends RefCounted
## Where the vessel and the bodies are at a time, for the MFD pages (specs/noyau/mfd-pilote.md,
## 3.1 and 3.3), after the prototype (tools/deck/mfd/navigation.gd). Display only: every value
## comes from the `pilot` and `sky` messages; the kernel decides.
## Lengths in metres, speeds in m/s, accelerations in m/s², times in world ms.

const SkyState := preload("res://pilot/sky_state.gd")
const Orbiting := preload("res://pilot/orbiting.gd")
const DAY_S := 86400.0
const LIGHT_M_S := 299792458.0
## The astronomical unit, m (exact by definition, IAU 2012).
const AU_M := 149597870700.0
## Standard gravity, m/s² (exact by definition).
const STANDARD_G := 9.80665


static func _pair(values: Array, unit: float) -> Vector2:
	return Vector2(float(values[0]), float(values[1])) / unit


## The vessel along the free-switch trajectory of `flight` at `time_ms`: before the switch from
## the departure, after it back from the arrival, as the kernel does
## (trajectoire-a-bascule-libre.md). Past the end of a flight that runs dry, it drifts.
static func state(flight: Dictionary, time_ms: float) -> Dictionary:
	var departure := float(flight.departure_ms)
	var duration := float(flight.arrival_ms) - departure
	var end := float(flight.get("end_ms", flight.arrival_ms))
	var drift := maxf(time_ms - end, 0.0) / 1000.0
	var elapsed := clampf(minf(time_ms, end) - departure, 0.0, duration)
	var early := elapsed < duration and elapsed <= float(flight.switch_at_ms) - departure
	var thrusts: Array = flight.thrust_nm_s2
	var origin := Vector2(float(flight.departure_x_m), float(flight.departure_y_m))
	var speed := _pair(flight.departure_velocity_um_s, 1.0e6)
	var thrust := _pair(thrusts[0], 1.0e9)
	var span := elapsed / 1000.0
	var turn: Dictionary = flight.get("turn", {})
	if not turn.is_empty():
		# A turn comes first: before its end from the departure, then from its end to the switch.
		var turned := float(turn.end_ms) - departure
		if elapsed < turned:
			thrust = _pair(turn.thrust_nm_s2, 1.0e9)
		elif early:
			origin = Vector2(float(turn.x_m), float(turn.y_m))
			speed = _pair(turn.velocity_um_s, 1.0e6)
			span = (elapsed - turned) / 1000.0
	if not early:
		origin = Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m))
		speed = _pair(flight.arrival_velocity_um_s, 1.0e6)
		thrust = _pair(thrusts[1], 1.0e9)
		span = (elapsed - duration) / 1000.0
	var velocity := speed + thrust * span
	var position := origin + speed * span + thrust * (0.5 * span * span)
	if drift > 0.0:
		return {"position": position + velocity * drift, "velocity": velocity,
				"thrust": Vector2.ZERO}
	return {"position": position, "velocity": velocity,
			"thrust": thrust if time_ms < float(flight.arrival_ms) else Vector2.ZERO}


## The vessel along `flight` as the windshield shows it: on its route near the central body
## (specs/noyau/vue-pilote.md, 3.4), the thrust of the kernel turned along it; otherwise `state`.
static func along(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	if not sky.orbiting().is_empty():
		var orbiting := sky.motion(time_ms)
		return {"position": orbiting.position, "velocity": orbiting.velocity,
				"thrust": Vector2.ZERO}
	var found := state(flight, time_ms)
	var made := sky.planned(flight)
	if made.is_empty() or time_ms < float(flight.departure_ms):
		return found
	var there := SkyState.Route.at(made, time_ms)
	var push: float = found.thrust.length()
	if time_ms > float(flight.switch_at_ms):
		push = -push
	return {"position": there.position, "velocity": there.velocity, "thrust": there.nose * push}


## The part of its highest acceleration the vessel pushes with at `time_ms`, from 0 to 1; 0 with no
## flight, once the thrust has ended, or when the vessel declares no highest acceleration.
static func thrust_share(flight: Dictionary, time_ms: float, ceiling_mm_s2: float) -> float:
	if flight.is_empty() or ceiling_mm_s2 <= 0.0 or time_ms < float(flight.departure_ms):
		return 0.0
	var thrust: Vector2 = state(flight, time_ms).thrust
	return clampf(thrust.length() * 1000.0 / ceiling_mm_s2, 0.0, 1.0)


## A body around the central body: position and velocity at `time_ms`; zero for the centre.
static func body_state(sky: SkyState, key: String, time_ms: float) -> Dictionary:
	var body: Dictionary = sky.bodies.get(key, {})
	if not body.has("centre"):
		return {"position": Vector2.ZERO, "velocity": Vector2.ZERO}
	var position := SkyState.orbit_point(body, time_ms)
	var turn := deg_to_rad(float(body.mean_motion_ndeg_per_day) * 1.0e-9) / DAY_S
	var towards := position.normalized()
	return {"position": position,
			"velocity": Vector2(-towards.y, towards.x) * (float(body.orbit_radius_m) * turn)}


## Whether a body is placed in the frame of the vessel: the central body or one of its satellites.
static func in_frame(sky: SkyState, key: String) -> bool:
	var frame := str(sky.operational().get("frame", ""))
	return sky.bodies.has(key) and (key == frame or sky.bodies[key].get("centre") == frame)


static func radius(sky: SkyState, key: String) -> float:
	return float(sky.bodies.get(key, {}).get("radius_m", 0))


## The vessel at `time_ms`: along its flight, on the orbit a clearance left it on, or still at its last position.
static func vessel(sky: SkyState, time_ms: float) -> Dictionary:
	var operational := sky.operational()
	var flight: Dictionary = operational.get("flight", {})
	if flight.is_empty() and not sky.followed(time_ms, sky.route_settings).is_empty():
		flight = sky.last_flight
	if not flight.is_empty():
		return along(sky, flight, time_ms)
	if sky.adrift() or not sky.orbiting().is_empty() or not sky.circling().is_empty():
		var drifting := sky.motion(time_ms)
		return {"position": drifting.position, "velocity": drifting.velocity,
				"thrust": Vector2.ZERO}
	return {"position": Vector2(float(operational.get("x_m", 0)),
			float(operational.get("y_m", 0))),
			"velocity": Vector2.ZERO, "thrust": Vector2.ZERO}


## The thrust that holds the vessel on its circle at `time_ms`, in m/s²; zero without one or once dry.
static func circling_thrust(sky: SkyState, time_ms: float) -> float:
	var circle := sky.circling()
	return 0.0 if circle.is_empty() or time_ms >= float(circle.dry_ms) \
			else float(circle.acceleration_mm_s2) / 1000.0


## The destination of the flight at `time_ms`: the end of the route of a departure or an approach
## (specs/noyau/mfd-nav.md, 3.1); the arrival point for any other clearance, whose named
## destination is the station of the jump; where the vessel joins its orbit, turning with the body,
## for an insertion; otherwise its body when placed in the frame, the arrival
## point when not.
static func target(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var orbit := sky.orbiting()
	if not orbit.is_empty():
		var centre := body_state(sky, str(orbit.body), time_ms)
		return {"position": centre.position + Orbiting.start(orbit),
				"velocity": centre.velocity}
	var made := sky.planned(flight)
	if not made.is_empty():
		return {"position": SkyState.Route.at(made, made.arrival_ms).position,
				"velocity": Vector2.ZERO}
	var key := str(flight.get("to_body", ""))
	if not bool(flight.get("clearance", false)) and in_frame(sky, key):
		return body_state(sky, key, time_ms)
	return {"position": Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m)),
			"velocity": Vector2.ZERO}


## The vessel as seen from the destination.
static func approach(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var own := along(sky, flight, time_ms)
	var there := target(sky, flight, time_ms)
	var sight: Vector2 = there.position - own.position
	var velocity: Vector2 = own.velocity - there.velocity
	var distance := sight.length()
	var found := {"own": own, "target": there, "sight": sight, "distance": distance,
			"velocity": velocity}
	# Closer than this the line of sight means nothing.
	if distance > 100.0:
		var towards := sight / distance
		found.closing = velocity.dot(towards)
	return found


## The route error (specs/noyau/mfd-nav.md, 3.1): the signed angle, in radians, from the line of
## sight to the relative velocity, positive to the left (counter-clockwise, north up); NAN closer
## than 100 m or at rest relative to the destination.
static func route_error(near: Dictionary) -> float:
	if not near.has("closing") or near.velocity.is_zero_approx():
		return NAN
	return (near.sight as Vector2).angle_to(near.velocity)


## When the turn `flight` starts with ends; its departure without one.
static func turn_end(flight: Dictionary) -> float:
	return float(flight.get("turn", {}).get("end_ms", flight.departure_ms))


## The next point of the flight at `time_ms` (specs/noyau/mfd-nav.md, 3.2): {"point", "time_ms",
## "distance", "speed"}, the point being jump, clearance_end, turn_end, switch, arrival or drift; distance and
## speed are relative to the destination.
static func next_point(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var end := float(flight.get("end_ms", flight.arrival_ms))
	if time_ms >= end:
		return {"point": "drift" if bool(flight.get("runs_dry", false)) else "arrival",
				"time_ms": end, "distance": 0.0, "speed": 0.0}
	var at := float(flight.arrival_ms)
	var point := "arrival"
	if bool(flight.get("clearance", false)):
		point = "jump" if bool(flight.get("braking", false)) else "clearance_end"
	elif time_ms < turn_end(flight):
		point = "turn_end"
		at = turn_end(flight)
	elif time_ms < float(flight.switch_at_ms):
		point = "switch"
		at = float(flight.switch_at_ms)
	var there := along(sky, flight, at)
	var speed: Vector2 = there.velocity
	if point != "switch" and point != "turn_end":
		speed -= target(sky, flight, at).velocity
	return {"point": point, "time_ms": at,
			"distance": along(sky, flight, time_ms).position.distance_to(there.position),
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
	for key: String in sky.around():
		if key in ends or not sky.bodies[key].has("centre"):
			continue
		for step in steps + 1:
			var time := lerpf(float(flight.departure_ms), float(flight.end_ms), float(step) / steps)
			var gap: float = along(sky, flight, time).position.distance_to(
					body_state(sky, key, time).position)
			if found.is_empty() or gap < found.distance:
				found = {"body": key, "distance": gap, "time_ms": time}
	return found
