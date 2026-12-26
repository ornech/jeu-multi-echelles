extends RefCounted
## What the client knows to draw the sky (specs/noyau/vue-pilote.md, section 3.4): the bodies of
## the `sky` message, the last `pilot` message and when it came. Every position is computed here,
## for the display only: the kernel decides.

const DAY_MS := 86400000.0
const FULL_TURN_NDEG := 360000000000.0
## The least time a lag of the clock takes to fade, in real milliseconds, and the greatest share of
## the pace of the world the fading may take: the time shown never stops nor goes back.
const LAG_FADE_MS := 5000.0
const LAG_SHARE := 0.4
## The real time without a message, or the lag, past which the sky shown starts anew.
const SILENCE_MS := 30000.0
const GAP_FADE_MS := 10000.0
## The half angle, in radians, a body is seen under from where the camera starts looking for its
## horizon, and from where it always shows it.
const HORIZON_FADE := Vector2(PI / 6.0, PI / 3.0)
## The share of a hop over which the globe turns from the base left to the one of arrival.
const HOP_LEAN := Vector2(0.15, 0.65)
## The share of a flight from one body to another after which the globe reached has turned.
const CROSSING_LEANT := 0.35
const Flight := preload("res://pilot/mfd/flight.gd")
const Route := preload("res://pilot/route.gd")
const Orbiting := preload("res://pilot/orbiting.gd")
const Circling := preload("res://pilot/circling.gd")

## Body label key to its entry of the `sky` message.
var bodies: Dictionary = {}
## The stations with a dock, by name: {name, body, latitude_ndeg on the ground} (specs/noyau/ordre-de-depart.md, 3.3).
var docks: Array = []
## The bodies without station to orbit: {body, lowest_m, highest_m, gm_micro_km3_s2}
## (specs/noyau/mise-en-orbite.md, 3.1).
var orbits: Array = []
## World milliseconds per real millisecond.
var time_rate := 1.0
## The last `pilot` message, or empty.
var pilot: Dictionary = {}
## The last flight a `pilot` message carried, kept once it is over: the vessel at rest after it
## holds the heading it ended on.
var last_flight: Dictionary = {}
## The last flight was stopped before its end: the vessel is not where its route led.
var cut_short := false
## The way the vessel looked when its flight was cut or changed, or when its jump started: with its
## engines stopped, it does not turn.
var _held := Vector2.ZERO
## Body label key to the lean of its globe when the last flight started, or when it was cut (see
## `lean`), in the frame that turns with the body.
var _leans: Dictionary = {}
## The `route` parameters of pilote.json, for the pages of the NAV; without them they show the
## trajectory of the kernel.
var route_settings: Dictionary = {}
## The plan of the last flight asked, kept while that flight and the sky stay the same.
var _planned: Dictionary = {}
var _planned_flight: Dictionary = {}
## The plan of the route last shown, and what it was made for: flight, central body, settings.
var _made: Dictionary = {}
var _made_for: Array = []
## The real time (ms) the last `pilot` message came at.
var received_ms := 0
## How far the time shown was from that of the last message when it came, in world milliseconds:
## it fades over `_lag_fade_ms` real milliseconds, so the sky never steps.
var _lag_ms := 0.0
var _lag_fade_ms := LAG_FADE_MS
## The central body kept while a jump lasts, the message of a vessel in a jump naming none.
var _frame := ""
## What separated the vessel shown from its new place when a message moved it: a turn around the
## central body in radians, the logarithm of a ratio of distances. It fades over `GAP_FADE_MS`.
var _gap := Vector2.ZERO
var _gap_ms := 0
## Counts the changes of place no motion links to the last: the end of a jump, a long silence. The
## windshield takes its aim at once then.
var cuts := 0
## The agent has ended: the time shown stays at the last message.
var stopped := false


func take_sky(message: Dictionary) -> void:
	bodies.clear()
	_planned_flight = {}
	_made_for = []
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
	orbits = message.get("orbits", [])


func take_pilot(message: Dictionary, now_ms: int) -> void:
	var first := pilot.is_empty()
	var time := world_ms(now_ms)
	var lag := time - float(message.get("time_ms", 0))
	var before: Vector2 = shown(time, route_settings).position
	var looked := aim(before, time, route_settings) if on() else Vector2.ZERO
	var over := {}
	for key in around():
		over[key] = _leaning(key, time).lean
	var left := _frame
	var circled := not circling().is_empty()
	var jumped := _jumping(pilot) and not _jumping(message)
	if _jumping(message) and not _jumping(pilot):
		_held = looked
	var anew := first or jumped or absf(lag) > SILENCE_MS * time_rate
	pilot = message
	received_ms = now_ms
	_lag_ms = 0.0 if first or absf(lag) > SILENCE_MS * time_rate else lag
	_lag_fade_ms = maxf(LAG_FADE_MS, absf(_lag_ms) / maxf(time_rate, 0.001) / LAG_SHARE)
	if message.has("frame") or not _jumping(message):
		_frame = str(message.get("frame", ""))
	elif not first:
		pilot = message.duplicate()
		pilot.x_m = before.x
		pilot.y_m = before.y
	if message.has("flight"):
		if message.flight.get("departure_ms") != last_flight.get("departure_ms"):
			_leans = over
			_held = looked
			if first:
				for key: String in bodies:
					_leans[key] = _based(str(message.flight.get("from", "")), key, Vector2(
							float(message.flight.get("departure_x_m", 0)),
							float(message.flight.get("departure_y_m", 0))),
							float(message.flight.get("departure_ms", 0))).get("lean", Basis.IDENTITY)
		last_flight = message.flight
		cut_short = false
	elif not last_flight.is_empty() \
			and float(message.get("time_ms", 0)) < float(last_flight.get("arrival_ms", 0)):
		if not cut_short:
			_held = looked
			_leans = over
		cut_short = true
	if circled and circling().is_empty() and not message.has("flight"):
		# Out of the circle, the vessel goes straight on, its nose where it was.
		_held = looked
		cut_short = true
	if anew or _frame != left:
		cuts += 1
		_gap = Vector2.ZERO
		return
	var after: Vector2 = shown(world_ms(now_ms), route_settings).position
	if before.length() < 1.0 or after.length() < 1.0:
		return
	var moved := Vector2(after.angle_to(before), log(before.length() / after.length()))
	if moved.length() > 1.0e-5:
		_gap = _gap_left(now_ms) + moved
		_gap_ms = now_ms


## Whether the vessel of a `pilot` message is in a jump.
static func _jumping(message: Dictionary) -> bool:
	var vessel = message.get("vessel")
	return vessel is Dictionary and not (vessel.get("jump", {}) as Dictionary).is_empty()


func _gap_left(now_ms: int) -> Vector2:
	return _gap * (1.0 - smoothstep(0.0, GAP_FADE_MS, float(now_ms - _gap_ms)))


## The data source used by MFD pages. The WorldStore overrides this with the systems projection.
func operational(_subject := "") -> Dictionary:
	return pilot


func on() -> bool:
	return pilot.get("state") == "on"


## The world time shown: that of the last image, plus the real time since, at the world pace. The
## images do not come at an even pace: what the time shown led or trailed by fades.
func world_ms(now_ms: int) -> float:
	var since := 0.0 if stopped else float(now_ms - received_ms)
	return float(pilot.get("time_ms", 0)) + since * time_rate + _lag_ms * exp(-since / _lag_fade_ms)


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


## The turn of the globe of `key` at `time_ms`, before that of its meridians, in the scene of the
## windshield. The kernel's world is a plane that crosses each body at its equator; the bases on the
## ground keep their longitude alone in it. The globe leans to put the base the vessel leaves, then
## the one it goes to, on that plane, at its real latitude. It keeps that lean all along the climb
## and the descent, the ground sliding straight back; between the two, on the way round, it turns.
func lean(key: String, time_ms: float) -> Basis:
	var turned := _meridians(key, time_ms)
	return turned * (_leaning(key, time_ms).lean as Basis) * turned.inverse()


func _meridians(key: String, time_ms: float) -> Basis:
	var angle := spin(bodies[key], time_ms)
	return Basis(Vector3.UP, 0.0 if is_nan(angle) else angle)


## The lean of `key` in the frame that turns with it: {"lean"}, and, over a base, or before and after
## the turn between two, that base: {"base"}, as `_based`. `whole` goes from 1 to 0 in the turn.
func _leaning(key: String, time_ms: float) -> Dictionary:
	if moored():
		var here := _based(str(pilot.vessel.berth), key, Vector2(float(pilot.get("x_m", 0)),
				float(pilot.get("y_m", 0))), float(pilot.get("time_ms", 0)))
		if not here.is_empty():
			return {"lean": here.lean, "base": here, "whole": 1.0}
	var from: Basis = _leans.get(key, Basis.IDENTITY)
	if last_flight.is_empty():
		return {"lean": from, "base": {}, "whole": 1.0}
	var left := _based(str(last_flight.get("from", "")), key, Vector2(
			float(last_flight.get("departure_x_m", 0)), float(last_flight.get("departure_y_m", 0))),
			float(last_flight.departure_ms))
	var to := {} if bool(last_flight.get("clearance", false)) else _based(
			str(last_flight.get("to", "")), key, Vector2(float(last_flight.get("arrival_x_m", 0)),
			float(last_flight.get("arrival_y_m", 0))), float(last_flight.arrival_ms))
	if cut_short or to.is_empty():
		return {"lean": from, "base": left, "whole": 1.0}
	var share := _leaned(time_ms)
	var half := _between(from, to.lean, share)
	var around_vessel := _straight(key, time_ms, from, to.lean) if share > 0.0 and share < 1.0 \
			else Basis.IDENTITY
	return {"lean": around_vessel * half, "base": left if share < 0.5 else to,
			"whole": absf(share * 2.0 - 1.0)}


## How far the globe has turned at `time_ms` from its lean at the departure to that at the arrival.
func _leaned(time_ms: float) -> float:
	var span := float(last_flight.arrival_ms) - float(last_flight.departure_ms)
	var x := (time_ms - float(last_flight.departure_ms)) / maxf(span, 1.0)
	match str(_plan(last_flight, route_settings).get("kind", "")):
		"approach":
			# The jump hid the turn.
			return 1.0
		"hop":
			return smoothstep(HOP_LEAN.x, HOP_LEAN.y, x)
		"crossing":
			# Done far from the body reached: its base stays ahead during the whole descent.
			return smoothstep(0.0, CROSSING_LEANT, x)
	return smoothstep(0.0, 1.0, x)


static func _between(from: Basis, to: Basis, share: float) -> Basis:
	return Basis(from.get_rotation_quaternion().slerp(to.get_rotation_quaternion(), share))


## The turn about the vertical of the vessel that makes the ground of `key` slide straight back while
## its lean changes from `from` to `to`, in the frame that turns with the body.
func _straight(key: String, time_ms: float, from: Basis, to: Basis) -> Basis:
	if str(_plan(last_flight, route_settings).get("kind", "")) != "hop" or key != _frame:
		return Basis.IDENTITY
	var step := (float(last_flight.arrival_ms) - float(last_flight.departure_ms)) * 0.002
	var under: Array[Vector3] = []
	for time: float in [time_ms - step, time_ms + step]:
		under.append(_between(from, to, _leaned(time)).inverse()
				* (_meridians(key, time).inverse() * _above(key, time)))
	var moved := _between(from, to, _leaned(time_ms)) * (under[1] - under[0])
	var up := _meridians(key, time_ms).inverse() * _above(key, time_ms)
	var east := moved.dot(Vector3.UP.cross(up))
	return Basis(up, -(-1.0 if east < 0.0 else 1.0) * atan2(moved.y, absf(east)))


## The way from the centre of `key` to the vessel, in the scene of the windshield.
func _above(key: String, time_ms: float) -> Vector3:
	var at: Vector2 = shown(time_ms, route_settings).position - orbit_point(bodies[key], time_ms)
	return Vector3(at.x, 0.0, -at.y).normalized() if at.length() > 1.0 else Vector3.RIGHT


## The base `name` standing at `at`, at `time_ms`, on the ground of `key`: its name, the angle of its
## meridian in the frame that turns with the body, and the lean that puts it on the plane. Empty when
## it is not on that ground.
func _based(name: String, key: String, at: Vector2, time_ms: float) -> Dictionary:
	for dock: Dictionary in docks:
		if dock.name == name and dock.body == key and dock.has("latitude_ndeg"):
			var turned := spin(bodies[key], time_ms)
			var meridian := (at - orbit_point(bodies[key], time_ms)).angle() \
					- (0.0 if is_nan(turned) else turned)
			var out := Vector3(cos(meridian), 0.0, -sin(meridian))
			return {"name": name, "meridian": meridian, "lean": Basis(Vector3.UP.cross(out),
					deg_to_rad(float(dock.latitude_ndeg) / 1.0e9))}
	return {}


## What the windshield draws the ground under the vessel from, for the vessel at `at` seen at
## `time_ms`: the body, the height of the eye, at least `eye_m`, how far the vessel is from the base
## of that ground, in metres along the plane then aside, the turn of that ground about the
## vertical, and the base. `gap` is what `scene` adds to the place of the vessel.
func ground(at: Vector2, time_ms: float, eye_m: float, route: Dictionary, gap: Vector2) -> Dictionary:
	var key := _below(at, time_ms)
	if not bodies.has(key):
		return {}
	var radius := float(bodies[key].radius_m)
	var out := at - orbit_point(bodies[key], time_ms)
	var height := out.length() - radius
	var leant := _leaning(key, time_ms)
	var base: Dictionary = leant.base
	var place := Vector2.ZERO
	var turned := 0.0
	if not base.is_empty():
		var up := _meridians(key, time_ms).inverse() * Vector3(out.x, 0.0, -out.y).normalized()
		var own: Basis = (base.lean as Basis) * (leant.lean as Basis).inverse()
		var there := own * up
		var facing := Vector3(cos(base.meridian), 0.0, -sin(base.meridian))
		var east := Vector3.UP.cross(facing)
		place = Vector2(atan2(there.dot(east), there.dot(facing)), asin(clampf(there.y, -1.0, 1.0))) \
				* radius
		var ahead := own.inverse() * Vector3.UP.cross(there).normalized()
		turned = Vector3.UP.cross(up).signed_angle_to(ahead, up)
		var fine: Dictionary = {} if moored() else shown(time_ms, route).get("ground", {})
		if moored() and base.name == str(pilot.vessel.berth):
			height = 0.0
			place = Vector2.ZERO
		elif not fine.is_empty() and leant.whole == 1.0 \
				and base.name == str(last_flight.get("to" if fine.end else "from", "")):
			height = fine.radius_m * exp(gap.y) - radius
			place = Vector2((fine.angle + gap.x) * radius, 0.0)
	return {"body": key, "radius_m": radius, "height_m": sqrt(pow(maxf(height, 0.0), 2.0) + eye_m * eye_m),
			"from_base": place, "turned": turned, "whole": leant.whole, "base": base.get("name", "")}


## The position of a body from the frame of the vessel at `time_ms`, in metres. The way common to
## both is never added: it would drown a station in its rounding.
func from_frame(key: String, time_ms: float) -> Vector2:
	var frame := str(pilot.get("frame", ""))
	var at := absolute(key, time_ms, frame)
	return at if _turns_around(key, frame) else at - absolute(frame, time_ms)


## The station `named`, empty when the sky does not know it.
func dock_named(named: String) -> Dictionary:
	for dock: Dictionary in docks:
		if str(dock.name) == named:
			return dock
	return {}


## The position of the station `dock` from the frame of the vessel at `time_ms`, in metres: around its
## body, with its ground, or, `aligned`, on the line from its central body.
func dock_at(dock: Dictionary, time_ms: float) -> Vector2:
	return from_frame(str(dock.body), time_ms) + _dock_from_body(dock, time_ms)


## Where the station `dock` is from the vessel, whose eye is at `eye`. Around the same moon, their
## places are never told from the planet: it would drown them in its rounding. On the last line of the
## flight that leads there, the way left tells it, for the same reason.
func to_dock(dock: Dictionary, time_ms: float, eye: Vector2, route: Dictionary) -> Vector2:
	var own := shown(time_ms, route)
	if own.has("to_go") and str(last_flight.get("to", "")) == str(dock.name):
		return own.to_go
	if own.get("around", "") == str(dock.body):
		return _dock_from_body(dock, time_ms) - own.offset
	return dock_at(dock, time_ms) - eye


func _dock_from_body(dock: Dictionary, time_ms: float) -> Vector2:
	var stand: Dictionary = dock.get("stand", {})
	var body: Dictionary = bodies.get(str(dock.body), {})
	if stand.is_empty() or body.is_empty():
		return Vector2.ZERO
	var up := str(body.get("centre", body.get("system_centre", "")))
	var phase := spin(body, time_ms)
	if bool(stand.aligned):
		phase = absolute(str(dock.body), time_ms, up).angle()
	return Vector2.from_angle((0.0 if is_nan(phase) else phase)
			+ deg_to_rad(float(stand.angle_ndeg) / 1.0e9)) * float(stand.distance_m)


func _turns_around(key: String, centre: String) -> bool:
	for depth in bodies.size():
		if key == centre:
			return true
		var body: Dictionary = bodies.get(key, {})
		key = str(body.get("centre", body.get("system_centre", "")))
	return false


## The position of a body from the root of the sky, or from `root` if it turns around it, at
## `time_ms`, in metres: its orbit added to those of the bodies it turns around, the orbit of a
## system included.
func absolute(key: String, time_ms: float, root := "") -> Vector2:
	var at := Vector2.ZERO
	for depth in bodies.size():
		if key == root or not bodies.has(key):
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
## in a straight line when adrift, or turned around the central body at the angular speed of its last
## velocity, so a vessel moored stays on the orbit of its station.
func vessel(now_ms: int) -> Vector2:
	return motion(world_ms(now_ms)).position


## The vessel at `time_ms`: {"position", "velocity", "nose"}, the nose being the direction its
## camera looks along (specs/noyau/vue-pilote.md, 3.5): the thrust before the switch, against it
## after, that is along the approach; along the velocity without thrust; zero at rest. By hand, see
## `_hand_nose`.
func motion(time_ms: float) -> Dictionary:
	var flight: Dictionary = pilot.get("flight", {})
	if not orbiting().is_empty():
		return _orbit_motion(time_ms)
	if not circling().is_empty():
		var held := Circling.state(circling(), time_ms)
		return {"position": held.position, "velocity": held.velocity,
				"nose": Circling.nose(circling(), time_ms)}
	if _flying(flight, time_ms):
		var along := Flight.state(flight, time_ms)
		var nose: Vector2 = along.velocity
		if flight.has("manual"):
			nose = _hand_nose(flight, nose)
		else:
			var last := time_ms
			if bool(flight.get("clearance", false)):
				last = minf(time_ms, float(flight.arrival_ms) - 1.0)
			nose = Route.heading(flight, Flight.state(flight, last).velocity, last)
		return {"position": along.position, "velocity": along.velocity, "nose": nose.normalized()}
	var at := Vector2(float(pilot.get("x_m", 0)), float(pilot.get("y_m", 0)))
	var speed: Array = pilot.get("velocity_mm_s", [0, 0])
	var velocity := Vector2(float(speed[0]), float(speed[1])) / 1000.0
	var turn := 0.0 if at.length() < 1.0 else at.cross(velocity) / at.length_squared()
	var angle := turn * (time_ms - float(pilot.get("time_ms", 0))) / 1000.0
	if adrift():
		# The kernel lets it drift in a straight line.
		at += velocity * (time_ms - float(pilot.get("time_ms", 0))) / 1000.0
		angle = 0.0
	velocity = velocity.rotated(angle)
	if adrift() and not route_settings.is_empty():
		for key in around():
			var centre := Flight.body_state(self, key, time_ms)
			var from: Vector2 = at - centre.position
			var out := Route.out_of(bodies[key], from, route_settings)
			if out != from:
				at = centre.position + out
				velocity = centre.velocity + (velocity - centre.velocity).project(out.orthogonal()) \
						* (out.length() / from.length())
	if moored() and velocity.is_zero_approx() and bodies.has(_frame) and not route_settings.is_empty():
		var told := float(pilot.get("time_ms", 0))
		var body: Dictionary = bodies[_below(at, told)]
		var out := at - orbit_point(body, told)
		angle = Route.place_rate(body, out, route_settings) * (time_ms - told) / 1000.0
		return {"position": orbit_point(body, time_ms) + out.rotated(angle), "velocity": velocity,
				"nose": Vector2.ZERO}
	return {"position": at.rotated(angle), "velocity": velocity, "nose": velocity.normalized()}


## The nose of a vessel flown by hand: against the thrust when the pilot pushes backwards, where it
## was when the engines give nothing, or along `velocity` when it is not known.
func _hand_nose(flight: Dictionary, velocity: Vector2) -> Vector2:
	var pushed: Array = flight.thrust_nm_s2[0]
	var push := Vector2(float(pushed[0]), float(pushed[1]))
	if push.is_zero_approx():
		return velocity if _held.is_zero_approx() else _held
	return -push if bool(flight.manual.get("backward", false)) else push


## The orbit the vessel is on or is taking, from the last message; empty without one.
func orbiting() -> Dictionary:
	var vessel_now = pilot.get("vessel")
	return vessel_now.get("orbit", {}) if vessel_now is Dictionary else {}


## The circle the vessel holds around the one it joined, from the last message; empty without one.
func circling() -> Dictionary:
	var vessel_now = pilot.get("vessel")
	return vessel_now.get("circle", {}) if vessel_now is Dictionary else {}


## The vessel on its orbit, or on the line that leads to it, at `time_ms`: as `motion`. The nose
## is along the way, as seen from the body.
func _orbit_motion(time_ms: float) -> Dictionary:
	var orbit := orbiting()
	var flight: Dictionary = pilot.get("flight", {})
	var body := str(orbit.body)
	var own := {}
	if time_ms < float(orbit.start_ms) and flight.has("departure_x_m"):
		var departure := float(flight.departure_ms)
		var from := Vector2(float(flight.departure_x_m), float(flight.departure_y_m))
		own = Orbiting.insertion(orbit, from - Flight.body_state(self, body, departure).position,
				departure, time_ms)
	else:
		own = Orbiting.circle(orbit, time_ms)
	var centre := Flight.body_state(self, body, time_ms)
	return {"position": centre.position + own.position, "velocity": centre.velocity + own.velocity,
			"nose": (own.velocity as Vector2).normalized()}


## The body whose horizon the windshield keeps for the vessel at `at` at `time_ms`: the one orbited,
## otherwise the one that looks the largest, the central body or one of its moons.
func _below(at: Vector2, time_ms: float) -> String:
	var body := str(orbiting().get("body", ""))
	if bodies.has(body):
		return body
	var found := _frame
	var widest := 0.0
	for key in around():
		var width := float(bodies[key].radius_m) \
				/ maxf(at.distance_to(orbit_point(bodies[key], time_ms)), 1.0)
		if width > widest:
			widest = width
			found = key
	return found


## Whether the flight places the vessel at `time_ms`: from its departure to its end, and past it
## for a flight that runs dry or a clearance, where it drifts.
static func _flying(flight: Dictionary, time_ms: float) -> bool:
	return not flight.is_empty() and time_ms >= float(flight.departure_ms) \
			and (time_ms < float(flight.end_ms) or bool(flight.get("runs_dry", false))
			or bool(flight.get("clearance", false)))


## The bodies around the central body of the vessel, that body first.
func around() -> Array[String]:
	var found: Array[String] = []
	if bodies.has(_frame):
		found.append(_frame)
	for key: String in bodies:
		if bodies[key].get("centre") == _frame:
			found.append(key)
	return found


## Where the camera looks, in the common plane: along the nose of the vessel shown in flight; the way
## it looked when its flight was cut, as long as it drifts; at
## rest off a berth after a flight, along the heading that flight ended on, so the end of a
## clearance does not turn the vessel; at the berth a flight led to, the way it came in; otherwise along
## the nose, then along the horizon of the body below, the way the place turns, at a berth its last route
## led to or within `near_radii` of that body, otherwise towards that body;
## along the x axis when the vessel stands at its centre. In orbit, along the orbit; around another
## vessel, towards it; in a jump, the way it looked at its start.
func aim(from: Vector2, time_ms: float, route := {}) -> Vector2:
	var shown_now: Dictionary = shown(time_ms, route)
	if not orbiting().is_empty() or not circling().is_empty():
		return shown_now.nose
	if _jumping(pilot) and not _held.is_zero_approx():
		return _held
	var flight: Dictionary = pilot.get("flight", {})
	if (_flying(flight, time_ms) or shown_now.get("routed", false)) \
			and not (shown_now.nose as Vector2).is_zero_approx():
		return shown_now.nose
	if cut_short and adrift() and not _held.is_zero_approx():
		return _held
	if not moored() and last_flight.has("departure_x_m"):
		var heading := ended_heading(last_flight, route)
		if not heading.is_zero_approx():
			return heading
	if not (shown_now.nose as Vector2).is_zero_approx():
		return shown_now.nose
	return _berthed(from, time_ms, route)


## The aim of a vessel at rest at `from`: at the berth its flight has just led it to, the way it came in,
## which turns with the place from then on, so the clamps close on a vessel that does not turn; `_rest`
## anywhere else.
func _berthed(from: Vector2, time_ms: float, route: Dictionary) -> Vector2:
	var below := _below(from, time_ms)
	if not moored() or cut_short or not bodies.has(below) \
			or str(last_flight.get("to", "")) != str(pilot.vessel.berth):
		return _rest(from, time_ms, route)
	var made := _plan(last_flight, route)
	if made.is_empty():
		return _rest(from, time_ms, route)
	var landed := float(last_flight.arrival_ms)
	var nose: Vector2 = Route.at(made, landed).nose
	var stood := Vector2(float(last_flight.arrival_x_m), float(last_flight.arrival_y_m)) \
			- orbit_point(bodies[below], landed)
	var stands := from - orbit_point(bodies[below], time_ms)
	if stood.length() <= 1.0 or stands.length() <= 1.0:
		return _rest(from, time_ms, route)
	return nose.rotated(stood.angle_to(stands))


## The aim of a vessel at rest at `from`: see `aim`.
func _rest(from: Vector2, time_ms: float, route: Dictionary) -> Vector2:
	var below := _below(from, time_ms)
	var out := from - orbit_point(bodies[below], time_ms) if bodies.has(below) else from
	if out.length() <= 1.0:
		return Vector2.RIGHT
	if route.is_empty() or not bodies.has(below):
		return -out.normalized()
	var made := _plan(last_flight, route) if not last_flight.is_empty() else {}
	var led := str(made.get("kind", "")) if below == str(made.get("around", _frame)) else ""
	if out.length() > float(bodies[below].radius_m) * float(route.near_radii) \
			and (led.is_empty() or led == "clearance"):
		return -out.normalized()
	var turn := -1.0 if Route.place_rate(bodies[below], out, route) < 0.0 else 1.0
	return out.normalized().rotated(turn * PI / 2.0)


## The heading `flight` ends on: along the route shown at its end, otherwise that of its thrust.
func ended_heading(flight: Dictionary, route: Dictionary) -> Vector2:
	var made := _plan(flight, route)
	if not made.is_empty():
		return Route.at(made, made.arrival_ms).nose
	var last := float(flight.arrival_ms) - 1.0
	return Route.heading(flight, Flight.state(flight, last).velocity, last)


## The camera at `time_ms`, from the vessel at `at`: its position and its aim. Lower than `eye_m`
## metres over a body, it is pushed out along the radius to that height, so it never jumps.
func camera(at: Vector2, time_ms: float, eye_m: float, route := {}) -> Dictionary:
	var looking := aim(at, time_ms, route)
	var position := at
	for key in around():
		var centre := orbit_point(bodies[key], time_ms)
		var reach := float(bodies[key].radius_m) + eye_m
		var out := position - centre
		if out.length() < reach:
			var side := out.normalized() if out.length() > 1.0 else -looking
			position = centre + side * reach
	return {"position": position, "aim": _over_horizon(looking, position, time_ms, route)}


## The way a vessel comes to rest at the station `dock`: its aim, the offset of the body it keeps `down`,
## and the time it is so. At the end of the flight under way when it leads there, otherwise as it would
## stay there.
func berth_axes(dock: Dictionary, time_ms: float, route := {}) -> Dictionary:
	var flight: Dictionary = pilot.get("flight", {})
	var then := time_ms
	var led := str(flight.get("to", "")) == str(dock.name) and not bool(flight.get("clearance", false))
	if led:
		then = maxf(float(flight.arrival_ms) - 1000.0, time_ms)
	var at := dock_at(dock, then)
	var looking := aim(at, then, route) if led else _rest(at, then, route)
	var below := _below(at, then)
	return {"aim": _over_horizon(looking, at, then, route), "time_ms": then,
			"down": orbit_point(bodies[below], then) - at if bodies.has(below) else Vector2.ZERO}


func _over_horizon(looking: Vector2, position: Vector2, time_ms: float, route: Dictionary) -> Vector2:
	var below := _below(position, time_ms)
	if not bodies.has(below) or not route.has("horizon_deg"):
		return looking
	return _framed(looking, position - orbit_point(bodies[below], time_ms),
			float(bodies[below].radius_m), float(route.horizon_deg))


## `looking` lowered towards the body below, of `radius_m`, seen from `position` from its centre,
## until its horizon is at most `margin_deg` under the middle of the image. Only near the body,
## fading as it gets smaller, but always in orbit, so the body orbited stays in sight.
func _framed(looking: Vector2, position: Vector2, radius_m: float, margin_deg: float) -> Vector2:
	var half := asin(minf(radius_m / maxf(position.length(), 1.0), 1.0))
	var down := looking.angle_to(-position)
	var over := absf(down) - half - deg_to_rad(margin_deg)
	if over <= 0.0:
		return looking
	return looking.rotated(signf(down) * over * (smoothstep(HORIZON_FADE.x, HORIZON_FADE.y, half)
			if orbiting().is_empty() else 1.0))


## The scene of the windshield: each body around, in its direction from the camera, at most
## `bounded` metres away, its radius reduced in the same proportion. Its apparent size is exact.
## `down` is the offset of the body below, the camera keeping it below; `light` the way the light
## of the root of the sky travels at that body, zero when it is the root; `ground` as `ground`.
func scene(now_ms: int, bounded: float, eye_m: float, route := {}) -> Dictionary:
	var time := world_ms(now_ms)
	var gap := _gap_left(now_ms)
	var stands: Vector2 = shown(time, route).position.rotated(gap.x) * exp(gap.y)
	var eye := camera(stands, time, eye_m, route)
	var placed: Array[Dictionary] = []
	var down := Vector2.ZERO
	var below := _below(eye.position, time)
	for key in around():
		var offset: Vector2 = orbit_point(bodies[key], time) - eye.position
		var distance := maxf(offset.length(), 1.0)
		var reduced := bounded * distance / (distance + bounded)
		var ratio := reduced / distance
		placed.append({"body": key, "offset": offset * ratio,
				"radius": float(bodies[key].radius_m) * ratio, "distance": distance,
				"spin": spin(bodies[key], time), "lean": lean(key, time), "ratio": ratio})
		if key == below:
			down = offset * ratio
	return {"camera": eye, "bodies": placed, "down": down,
			"ground": ground(stands, time, eye_m, route, gap),
			"light": absolute(_frame, time).normalized() if bodies.has(_frame) else Vector2.ZERO}


## Whether the flight under way has run out of fuel at `now_ms`.
func ran_dry(now_ms: int) -> bool:
	var flight: Dictionary = pilot.get("flight", {})
	return not flight.is_empty() and bool(flight.runs_dry) and world_ms(now_ms) >= float(flight.end_ms)


## Whether the vessel is at a berth.
func moored() -> bool:
	var berth = pilot.get("vessel", {}).get("berth")
	return berth != null and not str(berth).is_empty()


## Whether the vessel is out of a berth, of a flight, of a jump, of an orbit and of a circle.
func adrift() -> bool:
	var vessel_now = pilot.get("vessel")
	return on() and vessel_now is Dictionary and vessel_now.get("berth") == null \
			and pilot.get("flight", {}).is_empty() and not _jumping(pilot) \
			and orbiting().is_empty() and circling().is_empty()


## Whether the vessel drifts where its clearance has led it, still by the body it left.
func cleared() -> bool:
	return adrift() and not cut_short and bool(last_flight.get("clearance", false)) \
			and str(last_flight.get("from_body", "")) in around()


## The vessel shown at `time_ms`: on the route of its flight (route.gd) while it lasts, whether the
## message that ends it comes before or after; otherwise `motion`, the drift after a clearance
## included. `routed` tells them apart. `route` comes from pilote.json.
func shown(time_ms: float, route: Dictionary) -> Dictionary:
	var made := followed(time_ms, route)
	if made.is_empty():
		return motion(time_ms)
	var found := Route.at(made, time_ms)
	found.routed = true
	return found


## The plan of the route of `flight` for the pages of the NAV; empty when the kernel's is shown, and
## for the line that leads to an orbit.
func planned(flight: Dictionary) -> Dictionary:
	if not orbiting().is_empty():
		return {}
	if not is_same(flight, _planned_flight):
		_planned_flight = flight
		_planned = Route.plan(bodies, str(pilot.get("frame", "")), flight, route_settings)
	return _planned


## The plan of the route the vessel is on at `time_ms`; empty when it is on none.
func followed(time_ms: float, route: Dictionary) -> Dictionary:
	if not orbiting().is_empty() or not circling().is_empty():
		return {}
	var flight: Dictionary = pilot.get("flight", {})
	if flight.is_empty():
		if last_flight.is_empty() or cut_short:
			return {}
		if time_ms >= float(last_flight.get("arrival_ms", 0)):
			return {}
		flight = last_flight
	return _plan(flight, route)


## The plan of the route of `flight`, made again only when what it depends on changes.
func _plan(flight: Dictionary, route: Dictionary) -> Dictionary:
	if _made_for.is_empty() or not is_same(flight, _made_for[0]) or _frame != _made_for[1] \
			or not is_same(route, _made_for[2]):
		_made_for = [flight, _frame, route]
		_made = Route.plan(bodies, _frame, flight, route)
	return _made
