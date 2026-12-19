extends RefCounted
## What the client knows to draw the sky (specs/noyau/vue-pilote.md, section 3.4): the bodies of
## the `sky` message, the last `pilot` message and when it came. Every position is computed here,
## for the display only: the kernel decides.

const DAY_MS := 86400000.0
const FULL_TURN_NDEG := 360000000000.0
const Flight := preload("res://pilot/mfd/flight.gd")

## Body label key to its entry of the `sky` message.
var bodies: Dictionary = {}
## The stations with a dock, by name: {name, body} (specs/noyau/ordre-de-depart.md, 3.3).
var docks: Array = []
## World milliseconds per real millisecond.
var time_rate := 1.0
## The last `pilot` message, or empty.
var pilot: Dictionary = {}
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


## Where the camera looks, in the common plane: along the nose of the vessel; towards the central
## body at rest; along the x axis when the vessel stands at its centre.
func aim(from: Vector2, time_ms: float) -> Vector2:
	var nose: Vector2 = motion(time_ms).nose
	if not nose.is_zero_approx():
		return nose
	return -from.normalized() if from.length() > 1.0 else Vector2.RIGHT


## The camera at `time_ms`, from the vessel at `at`: its position and its aim. Within `lowest`
## radii of a body, it is pushed out along the radius to that distance, so it never jumps.
func camera(at: Vector2, time_ms: float, lowest: float) -> Dictionary:
	var looking := aim(at, time_ms)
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
func scene(now_ms: int, bounded: float, lowest: float) -> Dictionary:
	var time := world_ms(now_ms)
	var eye := camera(vessel(now_ms), time, lowest)
	var placed: Array[Dictionary] = []
	for key in around():
		var offset: Vector2 = orbit_point(bodies[key], time) - eye.position
		var distance := maxf(offset.length(), 1.0)
		var shown := bounded * distance / (distance + bounded)
		var ratio := shown / distance
		placed.append({"body": key, "offset": offset * ratio,
				"radius": float(bodies[key].radius_m) * ratio, "distance": distance})
	return {"camera": eye, "bodies": placed}
