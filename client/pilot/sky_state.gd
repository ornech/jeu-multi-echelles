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
## The half angle, in radians, a body is seen under from where the camera starts looking for its
## horizon, and from where it always shows it.
const HORIZON_FADE := Vector2(PI / 6.0, PI / 3.0)
const Flight := preload("res://pilot/mfd/flight.gd")
const Orbiting := preload("res://pilot/orbiting.gd")
const Circling := preload("res://pilot/circling.gd")
const Motion := preload("res://pilot/motion.gd")
const Nose := preload("res://pilot/nose.gd")
const Globes := preload("res://pilot/globes.gd")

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
## The last flight was stopped before its end: the vessel is not where it led.
var cut_short := false
## The way the vessel looked when its flight was cut or changed, or when its jump started: with its
## engines stopped, it does not turn.
var _held := Vector2.ZERO
## How the globes stand, and the ground under the vessel.
var globes := Globes.new()
## The `aim` parameters of pilote.json; without them the camera looks along the nose alone.
var aim_settings: Dictionary = {}
var decision_trace_enabled := false
var aim_decision: Dictionary = {}
var nose_decision: Dictionary = {}
var horizon_decision: Dictionary = {}
## The real time (ms) the last `pilot` message came at.
var received_ms := 0
## How far the time shown was from that of the last message when it came, in world milliseconds:
## it fades over `_lag_fade_ms` real milliseconds, so the sky never steps.
var _lag_ms := 0.0
var _lag_fade_ms := LAG_FADE_MS
## The central body kept while a jump lasts, the message of a vessel in a jump naming none.
var _frame := ""
## Counts the changes of place no motion links to the last: the end of a jump, a long silence. The
## windshield takes its aim at once then.
var cuts := 0
## The agent has ended: the time shown stays at the last message.
var stopped := false


## The last-flight analysis is deliberately forgotten only on an explicit navigation reset.
func clear_last_flight() -> void:
	last_flight = {}
	cut_short = false


## The active flight, or the last completed one kept for post-arrival analysis.
func displayed_flight(subject: String, time_ms: float) -> Dictionary:
	var active: Dictionary = operational(subject).get("flight", {})
	if not active.is_empty() and not flight_completed(active, time_ms):
		return active
	if cut_short:
		return {}
	return last_flight


func flight_completed(flight: Dictionary, time_ms: float) -> bool:
	return not flight.is_empty() and (moored()
			or time_ms >= float(flight.get("arrival_ms", flight.get("end_ms", 0))))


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
	orbits = message.get("orbits", [])


func take_pilot(message: Dictionary, now_ms: int) -> void:
	var first := pilot.is_empty()
	var time := world_ms(now_ms)
	var lag := time - float(message.get("time_ms", 0))
	var before := course(time)
	var looked := aim(time) if on() else Vector2.ZERO
	var leant := globes.leans(self, time)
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
		pilot.x_m = before[0]
		pilot.y_m = before[1]
	if message.has("flight"):
		if message.flight.get("departure_ms") != last_flight.get("departure_ms"):
			_held = looked
			if first:
				globes.leave(self, message.flight)
			else:
				globes.keep(leant)
		last_flight = message.flight
		cut_short = false
	elif jumped:
		# It led to the jump, in the frame left.
		last_flight = {}
	elif not last_flight.is_empty() \
			and float(message.get("time_ms", 0)) < float(last_flight.arrival_ms):
		if not cut_short:
			_held = looked
			globes.keep(leant)
		cut_short = true
	if circled and circling().is_empty() and not message.has("flight"):
		# Out of the circle, the vessel goes straight on, its nose where it was.
		_held = looked
		cut_short = true
	if anew or _frame != left:
		cuts += 1


## Whether the vessel of a `pilot` message is in a jump.
static func _jumping(message: Dictionary) -> bool:
	var vessel = message.get("vessel")
	return vessel is Dictionary and not (vessel.get("jump", {}) as Dictionary).is_empty()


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


## A satellite around its central body at `time_ms`, as a motion of motion.gd: the formula of the
## kernel (positions-orbitales.md), in doubles.
static func orbit(body: Dictionary, time_ms: float) -> PackedFloat64Array:
	var travelled := float(body.mean_motion_ndeg_per_day) * time_ms / DAY_MS
	var angle := fposmod(float(body.initial_phase_ndeg) + travelled, FULL_TURN_NDEG)
	return Motion.turning(deg_to_rad(angle / 1.0e9), float(body.orbit_radius_m),
			_rate(body.mean_motion_ndeg_per_day))


## Billionths of a degree a day, in radians a second.
static func _rate(ndeg_per_day: float) -> float:
	return deg_to_rad(ndeg_per_day / 1.0e9) * 1000.0 / DAY_MS


## The angle in the plane, in radians, of the meridian of longitude 0 of `body` at `time_ms`: the
## rotation the kernel keeps (space.rs). NAN for a body without rotation.
static func spin(body: Dictionary, time_ms: float) -> float:
	if not body.has("rotation_ndeg_per_day"):
		return NAN
	var turned := float(body.rotation_ndeg_per_day) * time_ms / DAY_MS
	var angle := fposmod(float(body.rotation_initial_ndeg) + turned, FULL_TURN_NDEG)
	return deg_to_rad(angle / 1.0e9)


## The body the way of `key` turns around, of its system included; empty for the root of the sky.
func _centre(key: String) -> String:
	var body: Dictionary = bodies.get(key, {})
	return str(body.get("centre", body.get("system_centre", "")))


## The body `key` from the root of the sky, or from `root` if it turns around it, at `time_ms`: its
## orbit added to those of the bodies it turns around.
func _travelled(key: String, time_ms: float, root := "") -> PackedFloat64Array:
	var found := Motion.still(0.0, 0.0)
	for depth in bodies.size():
		if key == root or _centre(key).is_empty():
			break
		found = Motion.plus(found, orbit(bodies[key], time_ms))
		key = _centre(key)
	return found


## The place of a body from the root of the sky, or from `root` if it turns around it, in metres.
func absolute(key: String, time_ms: float, root := "") -> Vector2:
	return Motion.position(_travelled(key, time_ms, root))


## The body `key` in the frame of the vessel at `time_ms`. The way common to both is never added: it
## would drown a station in its rounding.
func carried(key: String, time_ms: float) -> PackedFloat64Array:
	var found := _travelled(key, time_ms, _frame)
	return found if _turns_around(key, _frame) else Motion.minus(found, _travelled(_frame, time_ms))


func _turns_around(key: String, centre: String) -> bool:
	for depth in bodies.size():
		if key == centre:
			return true
		key = _centre(key)
	return false


## The station `named`, empty when the sky does not know it.
func dock_named(named: String) -> Dictionary:
	for dock: Dictionary in docks:
		if str(dock.name) == named:
			return dock
	return {}


## The station `flight` leads to; empty for a clearance, a body, or a station without a place.
func reached(flight: Dictionary) -> Dictionary:
	if bool(flight.get("clearance", false)):
		return {}
	var dock := dock_named(str(flight.get("to", "")))
	return dock if dock.has("stand") else {}


## The way from its body to the station `dock` at `time_ms`, in radians: with the ground, or,
## `aligned`, along the line from the body it turns around.
func bearing(dock: Dictionary, time_ms: float) -> float:
	var key := str(dock.body)
	var phase := Motion.angle(_travelled(key, time_ms, _centre(key))) if bool(dock.stand.aligned) \
			else spin(bodies[key], time_ms)
	return (0.0 if is_nan(phase) else phase) + deg_to_rad(float(dock.stand.angle_ndeg) / 1.0e9)


## The station `dock` in the frame of the vessel at `time_ms`.
func place(dock: Dictionary, time_ms: float) -> PackedFloat64Array:
	var key := str(dock.body)
	var centre := carried(key, time_ms)
	if not dock.has("stand") or not bodies.has(key):
		return centre
	var pace := "mean_motion_ndeg_per_day" if bool(dock.stand.aligned) else "rotation_ndeg_per_day"
	return Motion.plus(centre, Motion.turning(bearing(dock, time_ms), float(dock.stand.distance_m),
			_rate(float(bodies[key].get(pace, 0)))))


## The velocity of the ground of `key` under `out`, a point taken from its centre: nothing for a body
## that does not turn.
func ground(key: String, out: Vector2) -> Vector2:
	var rate := _rate(float(bodies.get(key, {}).get("rotation_ndeg_per_day", 0)))
	return Vector2(-out.y, out.x) * rate


## The motion of what carries `dock` where `at` is, at `time_ms`: the dock itself, or, for one that
## stands on a body or on its orbit, the point under `at` of the frame turning with it. Seen from
## it, a vessel climbing from a base or coming down on it keeps its way.
func under(dock: Dictionary, at: PackedFloat64Array, time_ms: float) -> PackedFloat64Array:
	var key := str(dock.body)
	if not dock.has("stand") or not bodies.has(key):
		return place(dock, time_ms)
	var centre := carried(key, time_ms)
	var pace := "mean_motion_ndeg_per_day" if bool(dock.stand.aligned) else "rotation_ndeg_per_day"
	var out := Motion.position(Motion.minus(at, centre))
	var velocity := Motion.velocity(centre) \
			+ Vector2(-out.y, out.x) * _rate(float(bodies[key].get(pace, 0)))
	return PackedFloat64Array([at[0], at[1], velocity.x, velocity.y])


## Where the station `dock` is from the vessel at `time_ms`, in metres.
func to_dock(dock: Dictionary, time_ms: float) -> Vector2:
	return Motion.position(Motion.minus(place(dock, time_ms), course(time_ms)))


func vessel(now_ms: int) -> Vector2:
	return Motion.position(course(world_ms(now_ms)))


## The vessel in its frame at `time_ms`, as the kernel has it: on its orbit, its circle or its flight,
## at the place it is moored at, or straight on when it drifts. A flight is followed to its end
## whether the message that ends it comes before or after.
func course(time_ms: float) -> PackedFloat64Array:
	var orbiting_now := orbiting()
	if not orbiting_now.is_empty() and time_ms >= float(orbiting_now.start_ms):
		return Motion.plus(carried(str(orbiting_now.body), time_ms),
				Orbiting.circle(orbiting_now, time_ms))
	if not circling().is_empty():
		return Circling.course(circling(), time_ms)
	var told := Motion.still(float(pilot.get("x_m", 0)), float(pilot.get("y_m", 0)))
	if _jumping(pilot):
		return told
	var flight: Dictionary = pilot.get("flight", {})
	if not flight.is_empty():
		var dock := {} if flight.has("manual") or bool(flight.get("runs_dry", false)) \
				else reached(flight)
		return Flight.exact(flight, time_ms) \
				if dock.is_empty() or time_ms < float(flight.arrival_ms) else place(dock, time_ms)
	if not cut_short and not last_flight.is_empty() and time_ms < float(last_flight.arrival_ms):
		return Flight.exact(last_flight, time_ms)
	if moored():
		var berth := dock_named(str(pilot.vessel.berth))
		return told if berth.is_empty() else place(berth, time_ms)
	var speed: Array = pilot.get("velocity_mm_s", [0, 0])
	told[2] = float(speed[0]) / 1000.0
	told[3] = float(speed[1]) / 1000.0
	return Motion.on(told, (time_ms - float(pilot.get("time_ms", 0))) / 1000.0)


## The nose of a vessel flown by hand: against the thrust when the pilot pushes backwards, where it
## was when the engines give nothing, or along its way when that is not known.
func _hand_nose(flight: Dictionary, time_ms: float) -> Vector2:
	var push: Vector2 = Flight.state(flight, time_ms).thrust
	if push.is_zero_approx():
		return Motion.velocity(course(time_ms)).normalized() if _held.is_zero_approx() else _held
	return (-push if bool(flight.manual.get("backward", false)) else push).normalized()


## The orbit the vessel is on or is taking, from the last message; empty without one.
func orbiting() -> Dictionary:
	var vessel_now = pilot.get("vessel")
	return vessel_now.get("orbit", {}) if vessel_now is Dictionary else {}


## The circle the vessel holds around the one it joined, from the last message; empty without one.
func circling() -> Dictionary:
	var vessel_now = pilot.get("vessel")
	return vessel_now.get("circle", {}) if vessel_now is Dictionary else {}


## The body whose horizon the windshield keeps for the vessel at `own` at `time_ms`: the one orbited,
## otherwise the one that looks the largest, the central body or one of its moons.
func below(own: PackedFloat64Array, time_ms: float) -> String:
	var body := str(orbiting().get("body", ""))
	if bodies.has(body):
		return body
	var found := _frame
	var widest := 0.0
	for key in around():
		var width := float(bodies[key].radius_m) \
				/ maxf(Motion.distance(Motion.minus(own, carried(key, time_ms))), 1.0)
		if width > widest:
			widest = width
			found = key
	return found


## The bodies around the central body of the vessel, that body first.
func around() -> Array[String]:
	var found: Array[String] = []
	if bodies.has(_frame):
		found.append(_frame)
	for key: String in bodies:
		if bodies[key].get("centre") == _frame:
			found.append(key)
	return found


## Where the vessel looks at `time_ms`, in the common plane: along its orbit; towards the vessel it goes
## round; along the nose of its flight (nose.gd), kept once that flight is over; the way it looked when
## its flight was cut or its jump started; at a berth, the way it came in, or else as `_rest`.
func aim(time_ms: float) -> Vector2:
	if _in_orbit(time_ms):
		return _trace_aim(Motion.velocity(Orbiting.circle(orbiting(), time_ms)).normalized(), "orbit", time_ms)
	if not circling().is_empty():
		return _trace_aim(Circling.nose(circling(), time_ms), "circling", time_ms)
	if _jumping(pilot) and not _held.is_zero_approx():
		return _trace_aim(_held, "jump_hold", time_ms)
	var flight: Dictionary = pilot.get("flight", {})
	if flight.has("manual"):
		return _trace_aim(_hand_nose(flight, time_ms), "manual_thrust", time_ms)
	if flight.is_empty() and not cut_short:
		flight = last_flight
	if not flight.is_empty() and (not moored() or time_ms < float(flight.arrival_ms)):
		return _trace_aim(Nose.of(self, flight, time_ms), "programmed_flight", time_ms)
	if moored():
		return _trace_aim(_berthed(time_ms), "berthed", time_ms)
	if cut_short and not _held.is_zero_approx():
		return _trace_aim(_held, "cut_hold", time_ms)
	var own := course(time_ms)
	return _trace_aim(Motion.velocity(own).normalized() if Motion.speed(own) > 0.001 else _rest(own, time_ms), "drift" if Motion.speed(own) > 0.001 else "rest", time_ms)


func _trace_aim(result: Vector2, trigger: String, time_ms: float) -> Vector2:
	if decision_trace_enabled:
		aim_decision = {"origin": "SkyState.aim", "trigger": trigger, "time_ms": time_ms, "result_xy": [result.x, result.y]}
	return result


## The aim of a vessel moored: at the berth its flight has just led it to, the way it came in, which
## turns with the place from then on, so the clamps close on a vessel that does not turn.
func _berthed(time_ms: float) -> Vector2:
	var dock := reached(last_flight)
	if cut_short or dock.is_empty() or str(dock.name) != str(pilot.vessel.berth):
		return _rest(course(time_ms), time_ms)
	var landed := float(last_flight.arrival_ms)
	return Nose.of(self, last_flight, landed).rotated(bearing(dock, time_ms) - bearing(dock, landed))


## The aim of a vessel at rest at `at`: along the horizon of the body below, the way the place turns,
## near that body or where its last flight led it; otherwise towards that body; along the x axis at
## its centre.
func _rest(at: PackedFloat64Array, time_ms: float) -> Vector2:
	var key := below(at, time_ms)
	if not bodies.has(key):
		return Vector2.RIGHT
	var out := Motion.minus(at, carried(key, time_ms))
	if Motion.distance(out) <= 1.0:
		return Vector2.RIGHT
	var up := Motion.position(out).normalized()
	var led := not last_flight.is_empty() and not bool(last_flight.get("clearance", false)) \
			and str(last_flight.get("to_body", "")) == key
	var near := float(bodies[key].radius_m) * float(aim_settings.get("near_radii", 0))
	if not led and Motion.distance(out) > near:
		return -up
	return _over_horizon(up.rotated(-PI / 2.0 if up.cross(Motion.velocity(out)) < 0.0 else PI / 2.0),
			at, time_ms)


## Whether the vessel has left its berth for less than `for_ms` real milliseconds at `time_ms`.
func leaving(time_ms: float, for_ms: float) -> bool:
	var flight: Dictionary = pilot.get("flight", {})
	return not flight.is_empty() and not flight.has("manual") and not str(flight.get("from", "")).is_empty() \
			and time_ms - float(flight.departure_ms) < for_ms * time_rate


## The camera at `time_ms`: its place in the frame and its aim. Lower than `eye_m` metres over a body,
## it is pushed out along the radius to that height, so it never jumps. Near a body, the camera
## keeps its horizon visible without changing the vessel's physical heading.
func camera(time_ms: float, eye_m: float) -> Dictionary:
	var looking := aim(time_ms)
	var eye := course(time_ms)
	for key in around():
		var out := Motion.minus(eye, carried(key, time_ms))
		var lift := float(bodies[key].radius_m) + eye_m - Motion.distance(out)
		if lift > 0.0:
			var side := Motion.position(out).normalized() if Motion.distance(out) > 1.0 else -looking
			eye = Motion.plus(eye, Motion.still(side.x * lift, side.y * lift))
	return {"eye": eye, "aim": _over_horizon(looking, eye, time_ms)}


func _in_orbit(time_ms: float) -> bool:
	var orbiting_now := orbiting()
	return not orbiting_now.is_empty() and time_ms >= float(orbiting_now.start_ms)


## The way a vessel comes to rest at the station `dock`: its aim, the offset of the body it keeps `down`,
## and the time it is so. At the end of the flight under way when it leads there, otherwise as it would
## stay there.
func berth_axes(dock: Dictionary, time_ms: float) -> Dictionary:
	var flight: Dictionary = pilot.get("flight", {})
	var led: bool = str(reached(flight).get("name", "")) == str(dock.name)
	var then := maxf(float(flight.arrival_ms) - 1000.0, time_ms) if led else time_ms
	var at := place(dock, then)
	var key := below(at, then)
	return {"aim": aim(then) if led else _rest(at, then), "time_ms": then,
			"down": Motion.position(Motion.minus(carried(key, then), at)) if bodies.has(key)
			else Vector2.ZERO}


func _over_horizon(looking: Vector2, at: PackedFloat64Array, time_ms: float) -> Vector2:
	var key := below(at, time_ms)
	if not bodies.has(key) or not aim_settings.has("horizon_deg"):
		if decision_trace_enabled:
			horizon_decision = {"origin": "SkyState._over_horizon", "trigger": "no_body_or_margin", "before_xy": [looking.x, looking.y], "after_xy": [looking.x, looking.y], "body": key}
		return looking
	var result := _framed(looking, Motion.position(Motion.minus(at, carried(key, time_ms))),
			float(bodies[key].radius_m), float(aim_settings.horizon_deg))
	if decision_trace_enabled:
		horizon_decision = {"origin": "SkyState._over_horizon", "trigger": "body_horizon", "before_xy": [looking.x, looking.y], "after_xy": [result.x, result.y], "body": key, "radius_m": bodies[key].radius_m, "margin_deg": aim_settings.horizon_deg, "rotation_deg": rad_to_deg(looking.angle_to(result))}
	return result


## `looking` lowered towards the body below, of `radius_m`, seen from `position` from its centre,
## until its horizon is at most `margin_deg` under the middle of the image. The correction grows
## as the body gets close and fades away beyond `near_radii`; in orbit it is always complete.
func _framed(looking: Vector2, position: Vector2, radius_m: float, margin_deg: float) -> Vector2:
	var half := asin(minf(radius_m / maxf(position.length(), 1.0), 1.0))
	var down := looking.angle_to(-position)
	var over := absf(down) - half - deg_to_rad(margin_deg)
	if over <= 0.0:
		return looking
	var near_radii := maxf(float(aim_settings.get("near_radii", 0.0)), 1.0)
	var distance_radii := position.length() / maxf(radius_m, 1.0)
	var close := 1.0 - smoothstep(near_radii * 0.75, near_radii, distance_radii)
	var strength := 1.0 if not orbiting().is_empty() else maxf(
			smoothstep(HORIZON_FADE.x, HORIZON_FADE.y, half), close)
	return looking.rotated(signf(down) * over * strength)


## The scene of the windshield: each body around, in its direction from the camera, at most
## `bounded` metres away, its radius reduced in the same proportion. Its apparent size is exact.
## `down` is the offset of the body below, the camera keeping it below; `light` the way the light
## of the root of the sky travels at that body, zero when it is the root; `ground` as in globes.gd.
func scene(now_ms: int, bounded: float, eye_m: float) -> Dictionary:
	var time := world_ms(now_ms)
	var eye := camera(time, eye_m)
	var placed: Array[Dictionary] = []
	var down := Vector2.ZERO
	var nearest := below(eye.eye, time)
	for key in around():
		var offset := Motion.position(Motion.minus(carried(key, time), eye.eye))
		var distance := maxf(offset.length(), 1.0)
		var reduced := bounded * distance / (distance + bounded)
		var ratio := reduced / distance
		placed.append({"body": key, "offset": offset * ratio,
				"radius": float(bodies[key].radius_m) * ratio, "distance": distance,
				"spin": spin(bodies[key], time), "lean": globes.lean(self, key, time), "ratio": ratio})
		if key == nearest:
			down = offset * ratio
	return {"camera": eye, "bodies": placed, "down": down,
			"ground": globes.ground(self, course(time), time, eye_m),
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
