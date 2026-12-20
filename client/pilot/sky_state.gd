extends RefCounted
## What the client knows to draw the sky (specs/noyau/vue-pilote.md, section 3.4): the bodies of
## the `sky` message, the last `pilot` message and when it came. Every position is computed here,
## for the display only: the kernel decides.

const DAY_MS := 86400000.0
const FULL_TURN_NDEG := 360000000000.0
const Flight := preload("res://pilot/mfd/flight.gd")
## The pieces the route of a hop is measured in.
const HOP_STEPS := 64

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
## The real time (ms) the last `pilot` message came at.
var received_ms := 0
## The agent has ended: the time shown stays at the last message.
var stopped := false


func take_sky(message: Dictionary) -> void:
	bodies.clear()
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
	if _flying(flight, time_ms) and not (shown_now.nose as Vector2).is_zero_approx():
		return shown_now.nose
	var berth := str(pilot.get("vessel", {}).get("berth", ""))
	if berth.is_empty() and last_flight.has("departure_x_m"):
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
	if hop(flight, route):
		return (hop_point(flight, route, 1.0) - hop_point(flight, route, 0.98)).normalized()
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


## The vessel the windshield shows at `time_ms`: for a hop, a flight between two points close to
## its central body, the route of `hop_point` at the pace of `steady`, the nose along the route;
## otherwise `motion`. The straight trajectory of the kernel crosses the body on such a hop: the
## route shown keeps out of it and never speeds up on the approach. `route` comes from pilote.json.
func shown(time_ms: float, route: Dictionary) -> Dictionary:
	var flight: Dictionary = pilot.get("flight", {})
	if not _flying(flight, time_ms) or time_ms >= float(flight.arrival_ms) \
			or not hop(flight, route):
		return motion(time_ms)
	var lengths: Array[float] = [0.0]
	var last := hop_point(flight, route, 0.0)
	for step in range(1, HOP_STEPS + 1):
		var next := hop_point(flight, route, float(step) / HOP_STEPS)
		lengths.append(lengths[-1] + last.distance_to(next))
		last = next
	var span := maxf(float(flight.arrival_ms) - float(flight.departure_ms), 1.0)
	var share := clampf((time_ms - float(flight.departure_ms)) / span, 0.0, 1.0)
	var ramp := float(route.get("speed_ramp_share", 0))
	var wanted := steady(share, ramp) * lengths[-1]
	var index := mini(lengths.bsearch(wanted), HOP_STEPS)
	var s := 0.0
	if index > 0:
		var piece := maxf(lengths[index] - lengths[index - 1], 1.0e-9)
		s = (float(index - 1) + (wanted - lengths[index - 1]) / piece) / HOP_STEPS
	var tangent := hop_point(flight, route, minf(s + 0.001, 1.0)) \
			- hop_point(flight, route, maxf(s - 0.001, 0.0))
	var speed := lengths[-1] * steady_rate(share, ramp) / (span / 1000.0)
	return {"position": hop_point(flight, route, s), "velocity": tangent.normalized() * speed,
			"nose": tangent.normalized()}


## Whether `flight` is a hop: both ends near the central body of the vessel, out of it and within
## `near_radii` of its centre; a hop to another place of that body, or a clearance from it, whose
## straight line towards the destination may cross the body.
func hop(flight: Dictionary, route: Dictionary) -> bool:
	var frame := str(pilot.get("frame", ""))
	if route.is_empty() or not bodies.has(frame) or flight.get("from_body") != frame \
			or (flight.get("to_body") != frame and not bool(flight.get("clearance", false))):
		return false
	var radius := float(bodies[frame].radius_m)
	for end: Vector2 in [Vector2(float(flight.departure_x_m), float(flight.departure_y_m)),
			Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m))]:
		if end.length() < radius * 0.99 or end.length() > radius * float(route.near_radii):
			return false
	return true


## The point of the route of a hop at `s`, from 0 at its departure to 1 at its arrival: around the
## centre the short way, at least `altitude_radii` above the surface once climbed, the climb and the
## descent each over `climb_share` of the route.
func hop_point(flight: Dictionary, route: Dictionary, s: float) -> Vector2:
	var from := Vector2(float(flight.departure_x_m), float(flight.departure_y_m))
	var to := Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m))
	var lowest := float(bodies[str(pilot.frame)].radius_m) * (1.0 + float(route.altitude_radii))
	var straight := lerpf(from.length(), to.length(), s)
	var climb := float(route.climb_share)
	var lift := smoothstep(0.0, climb, s) * smoothstep(0.0, climb, 1.0 - s)
	var height := straight + maxf(lowest - straight, 0.0) * lift
	return Vector2.from_angle(from.angle() + from.angle_to(to) * s) * height


## The share of the route covered at `share` of the time: a steady speed, reached over the first
## `ramp` of the time and left over the last, so it never rises on the approach.
static func steady(share: float, ramp: float) -> float:
	if ramp <= 0.0:
		return share
	var top := 1.0 / (1.0 - ramp)
	if share < ramp:
		return top * share * share / (2.0 * ramp)
	if share > 1.0 - ramp:
		return 1.0 - top * (1.0 - share) * (1.0 - share) / (2.0 * ramp)
	return top * (share - ramp / 2.0)


## The rate of `steady`: the share of the route per share of the time.
static func steady_rate(share: float, ramp: float) -> float:
	if ramp <= 0.0:
		return 1.0
	var top := 1.0 / (1.0 - ramp)
	return top * minf(minf(share, 1.0 - share) / ramp, 1.0)
