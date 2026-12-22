extends RefCounted
## What the client knows to draw the sky (specs/noyau/vue-pilote.md, section 3.4): the bodies of
## the `sky` message, the last `pilot` message and when it came. Every position is computed here,
## for the display only: the kernel decides.

const DAY_MS := 86400000.0
const FULL_TURN_NDEG := 360000000000.0
const Flight := preload("res://pilot/mfd/flight.gd")
const Route := preload("res://pilot/route.gd")

## Body label key to its entry of the `sky` message.
var bodies: Dictionary = {}
## The stations with a dock, by name: {name, body} (specs/noyau/ordre-de-depart.md, 3.3).
var docks: Array = []
## World milliseconds per real millisecond.
var time_rate := 1.0
## The last `pilot` message, or empty.
var pilot: Dictionary = {}
## The last flight a `pilot` message carried, kept once it is over: the vessel at rest after it
## holds the heading it ended on.
var last_flight: Dictionary = {}
## The last flight was stopped before its end: the vessel is not where its route led.
var cut_short := false
## The `route` parameters of pilote.json, for the pages of the NAV; without them they show the
## trajectory of the kernel.
var route_settings: Dictionary = {}
## The plan of the last flight asked, kept while that flight and the sky stay the same.
var _planned: Dictionary = {}
var _planned_flight: Dictionary = {}
## The real time (ms) the last `pilot` message came at.
var received_ms := 0
## The agent has ended: the time shown stays at the last message.
var stopped := false


func take_sky(message: Dictionary) -> void:
	bodies.clear()
	_planned_flight = {}
	for body: Dictionary in message.get("bodies", []):
		bodies[str(body.get("body", ""))] = body
	# A root with a body turning around one of its satellites has systems, the bodies just below
	# it (positions-des-etablissements.md, 3.1): each one is the origin of its frame, its orbit
	# kept apart under `system_centre`.
	var deep := {}
	for key: String in bodies:
		var centre := str(bodies[key].get("centre", ""))
		if bodies.has(centre) and bodies[centre].has("centre"):
			deep[str(bodies[centre].centre)] = true
	for key: String in bodies:
		var body: Dictionary = bodies[key]
		if deep.has(str(body.get("centre", ""))):
			body.system_centre = body.centre
			body.erase("centre")
	time_rate = float(message.get("time_rate", 1))
	docks = message.get("docks", [])


func take_pilot(message: Dictionary, now_ms: int) -> void:
	pilot = message
	received_ms = now_ms
	if message.has("flight"):
		last_flight = message.flight
		cut_short = false
	elif not last_flight.is_empty() \
			and float(message.get("time_ms", 0)) < float(last_flight.get("arrival_ms", 0)):
		cut_short = true


## The data source used by MFD pages. The WorldStore overrides this with the systems projection.
func operational(_subject := "") -> Dictionary:
	return pilot


func on() -> bool:
	return pilot.get("state") == "on"


## The world time shown: that of the last image, plus the real time since, at the world pace.
func world_ms(now_ms: int) -> float:
	var since := 0.0 if stopped else float(now_ms - received_ms)
	return float(pilot.get("time_ms", 0)) + since * time_rate


## The position of a satellite around its central body at `time_ms`, in metres; the origin for a
## central body. The formula of the kernel (positions-orbitales.md), in floats.
static func orbit_point(body: Dictionary, time_ms: float) -> Vector2:
	if not body.has("centre"):
		return Vector2.ZERO
	var travelled := float(body.mean_motion_ndeg_per_day) * time_ms / DAY_MS
	var angle := fposmod(float(body.initial_phase_ndeg) + travelled, FULL_TURN_NDEG)
	return Vector2.from_angle(deg_to_rad(angle / 1.0e9)) * float(body.orbit_radius_m)


## The angle in the plane, in radians, of the meridian of longitude 0 of `body` at `time_ms`: the
## rotation the kernel keeps (space.rs). NAN for a body without rotation.
static func spin(body: Dictionary, time_ms: float) -> float:
	if not body.has("rotation_ndeg_per_day"):
		return NAN
	var turned := float(body.rotation_ndeg_per_day) * time_ms / DAY_MS
	var angle := fposmod(float(body.rotation_initial_ndeg) + turned, FULL_TURN_NDEG)
	return deg_to_rad(angle / 1.0e9)


## The position of a body from the root of the sky at `time_ms`, in metres: its orbit added to
## those of the bodies it turns around, the orbit of a system included.
func absolute(key: String, time_ms: float) -> Vector2:
	var at := Vector2.ZERO
	for depth in bodies.size():
		if not bodies.has(key):
			break
		var body: Dictionary = bodies[key]
		var up := str(body.get("centre", body.get("system_centre", "")))
		if up.is_empty():
			break
		var orbit := body.duplicate()
		orbit.centre = up
		at += orbit_point(orbit, time_ms)
		key = up
	return at


## The vessel at `now_ms`: along its flight while it lasts; otherwise from its last position,
## turned around the central body at the angular speed of its last velocity, so a vessel moored or
## holding in orbit stays on the orbit of its station instead of drifting off it in a straight line.
func vessel(now_ms: int) -> Vector2:
	return motion(world_ms(now_ms)).position


## The vessel at `time_ms`: {"position", "velocity", "nose"}, the nose being the direction its
## camera looks along (specs/noyau/vue-pilote.md, 3.5): the thrust before the switch, against it
## after, that is along the approach; along the velocity without thrust; zero at rest.
func motion(time_ms: float) -> Dictionary:
	var flight: Dictionary = pilot.get("flight", {})
	if _flying(flight, time_ms):
		var along := Flight.state(flight, time_ms)
		var nose: Vector2 = along.velocity
		if time_ms < float(flight.arrival_ms):
			var thrusts: Array = flight.thrust_nm_s2
			var early := time_ms < float(flight.switch_at_ms)
			var push := Vector2(float(thrusts[0][0]), float(thrusts[0][1])) if early \
					else -Vector2(float(thrusts[1][0]), float(thrusts[1][1]))
			if not push.is_zero_approx():
				nose = push
		return {"position": along.position, "velocity": along.velocity, "nose": nose.normalized()}
	var at := Vector2(float(pilot.get("x_m", 0)), float(pilot.get("y_m", 0)))
	var speed: Array = pilot.get("velocity_mm_s", [0, 0])
	var velocity := Vector2(float(speed[0]), float(speed[1])) / 1000.0
	var turn := 0.0 if at.length() < 1.0 else at.cross(velocity) / at.length_squared()
	var angle := turn * (time_ms - float(pilot.get("time_ms", 0))) / 1000.0
	velocity = velocity.rotated(angle)
	return {"position": at.rotated(angle), "velocity": velocity, "nose": velocity.normalized()}


## Whether the flight places the vessel at `time_ms`: from its departure to its end, and past it
## for a flight that runs dry, where it drifts.
static func _flying(flight: Dictionary, time_ms: float) -> bool:
	return not flight.is_empty() and time_ms >= float(flight.departure_ms) \
			and (time_ms < float(flight.end_ms) or bool(flight.get("runs_dry", false)))


## The bodies around the central body of the vessel, that body first.
func around() -> Array[String]:
	var frame := str(pilot.get("frame", ""))
	var found: Array[String] = []
	if bodies.has(frame):
		found.append(frame)
	for key: String in bodies:
		if bodies[key].get("centre") == frame:
			found.append(key)
	return found


## Where the camera looks, in the common plane: along the nose of the vessel shown in flight; at
## rest off a berth after a flight, along the heading that flight ended on, so the end of a
## clearance does not turn the vessel; otherwise along the nose, then along the horizon within
## `near_radii` of the central body, the way its last flight went, otherwise towards that body;
## along the x axis when the vessel stands at its centre.
func aim(from: Vector2, time_ms: float, route := {}) -> Vector2:
	var shown_now: Dictionary = shown(time_ms, route)
	var flight: Dictionary = pilot.get("flight", {})
	if (_flying(flight, time_ms) or shown_now.get("routed", false)) \
			and not (shown_now.nose as Vector2).is_zero_approx():
		return shown_now.nose
	if not moored() and last_flight.has("departure_x_m"):
		var heading := ended_heading(last_flight, route)
		if not heading.is_zero_approx():
			return heading
	if not (shown_now.nose as Vector2).is_zero_approx():
		return shown_now.nose
	if from.length() <= 1.0:
		return Vector2.RIGHT
	var frame := str(pilot.get("frame", ""))
	if route.is_empty() or not bodies.has(frame) \
			or from.length() > float(bodies[frame].radius_m) * float(route.near_radii):
		return -from.normalized()
	var turn := 1.0
	if last_flight.has("departure_x_m"):
		var went := Vector2(float(last_flight.departure_x_m), float(last_flight.departure_y_m)) \
				.angle_to(Vector2(float(last_flight.arrival_x_m), float(last_flight.arrival_y_m)))
		turn = -1.0 if went < 0.0 else 1.0
	return from.normalized().rotated(turn * PI / 2.0)


## The heading `flight` ends on: along the route shown at its end for a hop, otherwise from its
## departure to its arrival.
func ended_heading(flight: Dictionary, route: Dictionary) -> Vector2:
	var made := Route.plan(bodies, str(pilot.get("frame", "")), flight, route)
	if not made.is_empty():
		return Route.at(made, made.arrival_ms).nose
	return (Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m))
			- Vector2(float(flight.departure_x_m), float(flight.departure_y_m))).normalized()


## The camera at `time_ms`, from the vessel at `at`: its position and its aim. Within `lowest`
## radii of a body, it is pushed out along the radius to that distance, so it never jumps.
func camera(at: Vector2, time_ms: float, lowest: float, route := {}) -> Dictionary:
	var looking := aim(at, time_ms, route)
	var position := at
	for key in around():
		var centre := orbit_point(bodies[key], time_ms)
		var reach := float(bodies[key].radius_m) * lowest
		var out := position - centre
		if out.length() < reach:
			var side := out.normalized() if out.length() > 1.0 else -looking
			position = centre + side * reach
	return {"position": position, "aim": looking}


## The scene of the windshield: each body around, in its direction from the camera, at most
## `bounded` metres away, its radius reduced in the same proportion. Its apparent size is exact.
## `down` is the offset of the central body, the camera keeping it below; `light` the way the light
## of the root of the sky travels at that body, zero when it is the root.
func scene(now_ms: int, bounded: float, lowest: float, route := {}) -> Dictionary:
	var time := world_ms(now_ms)
	var eye := camera(shown(time, route).position, time, lowest, route)
	var placed: Array[Dictionary] = []
	var down := Vector2.ZERO
	for key in around():
		var offset: Vector2 = orbit_point(bodies[key], time) - eye.position
		var distance := maxf(offset.length(), 1.0)
		var reduced := bounded * distance / (distance + bounded)
		var ratio := reduced / distance
		placed.append({"body": key, "offset": offset * ratio,
				"radius": float(bodies[key].radius_m) * ratio, "distance": distance,
				"spin": spin(bodies[key], time)})
		if key == str(pilot.get("frame", "")):
			down = offset * ratio
	var frame := str(pilot.get("frame", ""))
	return {"camera": eye, "bodies": placed, "down": down,
			"light": absolute(frame, time).normalized() if bodies.has(frame) else Vector2.ZERO}


## Whether the vessel is at a berth.
func moored() -> bool:
	var berth = pilot.get("vessel", {}).get("berth")
	return berth != null and not str(berth).is_empty()


## The vessel shown at `time_ms`: on the route of its flight (route.gd) while it lasts and until the
## message that ends it comes; then, after a clearance, along the orbit it reached, until the jump;
## otherwise `motion`. `routed` tells the first two from the last. `route` comes from pilote.json.
func shown(time_ms: float, route: Dictionary) -> Dictionary:
	var made := followed(time_ms, route)
	if made.is_empty():
		return motion(time_ms)
	var found := Route.at(made, time_ms)
	found.routed = true
	return found


## The plan of the route of `flight` for the pages of the NAV; empty when the kernel's is shown.
func planned(flight: Dictionary) -> Dictionary:
	if not is_same(flight, _planned_flight):
		_planned_flight = flight
		_planned = Route.plan(bodies, str(pilot.get("frame", "")), flight, route_settings)
	return _planned


## The plan of the route the vessel is on at `time_ms`; empty when it is on none.
func followed(time_ms: float, route: Dictionary) -> Dictionary:
	var flight: Dictionary = pilot.get("flight", {})
	if flight.is_empty():
		if last_flight.is_empty() or cut_short or moored() \
				or not bool(last_flight.get("clearance", false)):
			return {}
		flight = last_flight
	if time_ms < float(flight.departure_ms):
		return {}
	return Route.plan(bodies, str(pilot.get("frame", "")), flight, route)
