extends RefCounted
## Where the vessel and the bodies are at a time, for the MFD pages (specs/noyau/mfd-pilote.md,
## 3.1 and 3.3), after the prototype (tools/deck/mfd/navigation.gd). Display only: every value
## comes from the `pilot` and `sky` messages; the kernel decides.
## Lengths in metres, speeds in m/s, accelerations in m/s², times in world ms.

const SkyState := preload("res://pilot/sky_state.gd")
const Orbiting := preload("res://pilot/orbiting.gd")
const DAY_S := 86400.0
## The time over which the speed of a station is measured.
const STATION_S := 10.0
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
	var now := exact(flight, time_ms)
	return {"position": Vector2(now[0], now[1]), "velocity": Vector2(now[2], now[3]),
			"thrust": Vector2(now[4], now[5])}


## `state`, finer than a Vector2 can hold: x, y, then the same of the velocity and of the thrust.
static func exact(flight: Dictionary, time_ms: float) -> PackedFloat64Array:
	var departure := float(flight.departure_ms)
	var duration := float(flight.arrival_ms) - departure
	var end := float(flight.get("end_ms", flight.arrival_ms))
	var drift := maxf(time_ms - end, 0.0) / 1000.0
	var elapsed := clampf(minf(time_ms, end) - departure, 0.0, duration)
	var early := elapsed < duration and elapsed <= float(flight.switch_at_ms) - departure
	var origin := [flight.departure_x_m, flight.departure_y_m]
	var speed: Array = flight.departure_velocity_um_s
	var push: Array = flight.thrust_nm_s2[0]
	var span := elapsed / 1000.0
	var turn: Dictionary = flight.get("turn", {})
	if not turn.is_empty():
		# A turn comes first: before its end from the departure, then from its end to the switch.
		var turned := float(turn.end_ms) - departure
		if elapsed < turned:
			push = turn.thrust_nm_s2
		elif early:
			origin = [turn.x_m, turn.y_m]
			speed = turn.velocity_um_s
			span = (elapsed - turned) / 1000.0
	if not early:
		origin = [flight.arrival_x_m, flight.arrival_y_m]
		speed = flight.arrival_velocity_um_s
		push = flight.thrust_nm_s2[1]
		span = (elapsed - duration) / 1000.0
	var found := PackedFloat64Array([0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
	for axis in 2:
		var thrust := float(push[axis]) / 1.0e9
		var velocity := float(speed[axis]) / 1.0e6
		found[axis + 2] = velocity + thrust * span
		found[axis] = float(origin[axis]) + velocity * span + 0.5 * thrust * span * span \
				+ found[axis + 2] * drift
		found[axis + 4] = thrust if drift <= 0.0 and time_ms < float(flight.arrival_ms) else 0.0
	return found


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


## `thrust_share`, negative when the vessel pushes backwards: the pilot's order, or the braking that
## follows the switch of a programmed flight.
static func signed_share(flight: Dictionary, time_ms: float, ceiling_mm_s2: float) -> float:
	var share := thrust_share(flight, time_ms, ceiling_mm_s2)
	if share == 0.0:
		return 0.0
	var backwards := bool(by_hand(flight).get("backward", false)) if flight.has("manual") \
			else bool(flight.get("braking", false)) or time_ms > float(flight.switch_at_ms)
	return -share if backwards else share


## The thrust the pilot commands by hand (specs/noyau/pilotage-auto-manuel.md); empty when the
## autopilot flies.
static func by_hand(flight: Dictionary) -> Dictionary:
	return flight.get("manual", {})


## When the way of `flight` stops being worth a drawing: its end, or, by hand, the braking point;
## without one, about when the destination would be reached at this pace.
static func shown_end(sky: SkyState, flight: Dictionary) -> float:
	var end := float(flight.get("end_ms", flight.arrival_ms))
	if not flight.has("manual"):
		return end
	if flight.manual.has("braking_ms"):
		return float(flight.manual.braking_ms)
	var from := maxf(float(flight.departure_ms), float(sky.operational().get("time_ms", 0)))
	var own := state(flight, from)
	var left: float = own.position.distance_to(target(sky, flight, from).position)
	var pace := maxf(own.velocity.length(), sqrt(left * own.thrust.length()))
	return minf(from + left / maxf(pace, 1.0) * 1000.0, end)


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


## The vessel at `time_ms`: along its flight, on its drift or its orbit, or still at its last position.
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
## destination is the station of the jump; what the autopilot would aim at, for a flight by hand; where the vessel joins its orbit, turning with the body,
## for an insertion; the station in orbit it leads to, moving with its body; otherwise its body when placed
## in the frame, the arrival point when not.
static func target(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var orbit := sky.orbiting()
	if not orbit.is_empty():
		var centre := body_state(sky, str(orbit.body), time_ms)
		return {"position": centre.position + Orbiting.start(orbit),
				"velocity": centre.velocity}
	var hand := by_hand(flight)
	if not hand.is_empty():
		var moving := _pair(hand.aim_velocity_mm_s, 1000.0)
		return {"position": Vector2(float(hand.aim_x_m), float(hand.aim_y_m)) + moving
				* ((time_ms - float(sky.operational().get("time_ms", 0))) / 1000.0), "velocity": moving}
	var dock := {} if bool(flight.get("clearance", false)) else sky.dock_named(str(flight.get("to", "")))
	if dock.has("stand") and not dock.has("latitude_ndeg"):
		var later := time_ms + STATION_S * 1000.0
		var there := sky.dock_at(dock, time_ms)
		return {"position": there, "velocity": (sky.dock_at(dock, later) - there) / STATION_S}
	var made := sky.planned(flight)
	if not made.is_empty():
		var end: Dictionary = SkyState.Route.at(made, made.arrival_ms)
		if made.has("around"):
			var carrier := body_state(sky, made.around, time_ms)
			return {"position": carrier.position + end.offset, "velocity": carrier.velocity}
		return {"position": end.position, "velocity": Vector2.ZERO}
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
## "distance", "speed"}, the point being jump, clearance_end, turn_end, switch, arrival, drift, or
## braking for a flight by hand; distance and speed are relative to the destination. Nothing is ahead
## of a vessel that drifts, nor of one flown by hand on no way to stop at its destination.
static func next_point(sky: SkyState, flight: Dictionary, time_ms: float) -> Dictionary:
	var end := float(flight.get("end_ms", flight.arrival_ms))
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
	var end := shown_end(sky, flight)
	for key: String in sky.around():
		if key in ends or not sky.bodies[key].has("centre"):
			continue
		for step in steps + 1:
			var time := lerpf(float(flight.departure_ms), end, float(step) / steps)
			var gap: float = along(sky, flight, time).position.distance_to(
					body_state(sky, key, time).position)
			if found.is_empty() or gap < found.distance:
				found = {"body": key, "distance": gap, "time_ms": time}
	return found
