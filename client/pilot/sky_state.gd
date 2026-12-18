extends RefCounted
## What the client knows to draw the sky (specs/noyau/vue-pilote.md, section 3.4): the bodies of
## the `sky` message, the last `pilot` message and when it came. Every position is computed here,
## for the display only: the kernel decides.

const DAY_MS := 86400000.0
const FULL_TURN_NDEG := 360000000000.0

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


## The vessel at `now_ms`: the last position, moved by its velocity over the world time since.
func vessel(now_ms: int) -> Vector2:
	var at := Vector2(float(pilot.get("x_m", 0)), float(pilot.get("y_m", 0)))
	var velocity: Array = pilot.get("velocity_mm_s", [0, 0])
	var since_s := (world_ms(now_ms) - float(pilot.get("time_ms", 0))) / 1000.0
	return at + Vector2(float(velocity[0]), float(velocity[1])) / 1000.0 * since_s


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


## Where the camera looks, in the common plane: towards the arrival in flight, towards the
## central body otherwise; along the x axis when the vessel stands at the point aimed at.
func aim(from: Vector2) -> Vector2:
	var target := Vector2.ZERO
	var flight: Dictionary = pilot.get("flight", {})
	if not flight.is_empty():
		target = Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m))
	var towards := target - from
	return towards.normalized() if towards.length() > 1.0 else Vector2.RIGHT


## The camera at `time_ms`, from the vessel at `at`: its position and its aim. Within `lowest`
## radii of a body, it is moved back to that distance, on the side opposite to its aim.
func camera(at: Vector2, time_ms: float, lowest: float) -> Dictionary:
	var looking := aim(at)
	var position := at
	for key in around():
		var centre := orbit_point(bodies[key], time_ms)
		var reach := float(bodies[key].radius_m) * lowest
		if position.distance_to(centre) < reach:
			position = centre - looking * reach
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
