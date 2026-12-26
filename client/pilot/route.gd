extends RefCounted
## The route shown for a flight near its central body (specs/noyau/vue-pilote.md, 3.4), in place of
## the straight trajectory of the kernel, which crosses the body. Display only: it keeps the two
## ends, the duration and the end velocities of the flight, and its position, speed and direction
## never break. It is the shortest way round the body: straight lines where the body is not in the
## way, a low orbit where it is, a climb or a descent at a place on the ground.
##
## A plan is made once by `plan`, read at any time by `at`: a path in pieces, a law of the distance
## covered on it, and a turn of the whole around the body that follows the places at both ends.
## Angles in radians, lengths in metres; rates of a plan are per duration of the flight.

const Flight := preload("res://pilot/mfd/flight.gd")
const Pacing := preload("res://pilot/pacing.gd")
const DAY_S := 86400.0
## A place is on the ground when it is no farther than this many times the low orbit.
const GROUND_SHARE := 1.01
## A clearance that starts no higher than this leaves a base, and does not go on from a drift.
const GROUND_M := 100.0
## The most of an orbit the turn of an end carries on for, in radians times 27/4.
const MOST_CAUGHT := 1.5
## The same for an end on the ground, in radians, and the share of it over which the path goes with
## the ground, no drift adding to the way made: the whole descent of an approach.
const MOST_HELD := 1.6
const HELD := 0.45
## How far from its turn, in radians over the flight, an end still turns with the ground.
const SAME_TURN := 0.05
## How steeply a descent ends, and a climb starts, against its mean slope.
const GLIDE := 0.8
## The last share of a descent, over which the nose comes back level.
const FLARE := 0.002
## A departure that goes up or down faster than this is not that of a place.
const PLACE_RISES_M_S := 1.0
## The points at which the length of a curve is measured.
const CURVE_STEPS := 128
## The most the curve of a hop that joins an orbit from above goes along it, in radii of the orbit.
const JOINING := 1.15
## The shares of the flight from one body to another between which the vessel stops being placed from the
## first and comes to be placed from the second.
const HANDED_OVER := Vector2(0.35, 0.65)
## The most of such a flight an end turns with its ground, and comes back from it.
const TURNING := 0.25
## From farther than this, in radii of the orbit, a line leads to the curve that joins it, which starts
## that many radii before its bend.
const CURVE_FROM := Vector2(11.0, 1.5)


## The kind of route `flight` is shown on around `frame`: "approach" after a jump, "clearance"
## for one that ends adrift, before a jump, "hop" between two places of the body, "" for the trajectory of the kernel,
## which a flight by hand always follows.
static func kind(bodies: Dictionary, frame: String, flight: Dictionary, settings: Dictionary) -> String:
	if settings.is_empty() or flight.is_empty() or not bodies.has(frame) \
			or bool(flight.get("runs_dry", false)) or flight.has("manual"):
		return ""
	var ground := float(bodies[frame].radius_m) * 0.99
	var leaves: bool = _departure(flight).length() >= ground and flight.get("from_body") == frame
	if bool(flight.get("clearance", false)):
		return "clearance"
	# Without a body of arrival, the flight joins a vessel: its way counts only where it meets the
	# ground.
	if flight.get("to_body") == null:
		return "" if _clears(flight, float(bodies[frame].radius_m)) else "hop"
	if flight.to_body != frame or _arrival(flight).length() < ground:
		return ""
	var thrusts: Array = flight.thrust_nm_s2
	if thrusts.all(func(thrust: Array) -> bool: return thrust[0] == 0 and thrust[1] == 0):
		return "approach"
	var clear := _clears(flight, float(bodies[frame].radius_m))
	if flight.has("turn") and clear:
		return ""
	# A flight taken up again starts anywhere, under the ground included: the kernel goes through
	# the body.
	return "hop" if leaves or not clear else ""


## Whether the trajectory of the kernel stays out of a body of `radius` at the centre.
static func _clears(flight: Dictionary, radius: float) -> bool:
	var start := float(flight.departure_ms)
	var span := float(flight.arrival_ms) - start
	for step in CURVE_STEPS + 1:
		var at: Vector2 = Flight.state(flight, start + span * step / CURVE_STEPS).position
		if at.length() < radius * 0.99:
			return false
	return true


## The height, in metres, a vessel adrift `radius` from the centre of `body` is shown above the place
## the kernel gives it: see `out_of`.
static func lift(body: Dictionary, radius: float, settings: Dictionary) -> float:
	return maxf(float(body.radius_m) * (1.0 + float(settings.altitude_radii)) - radius, 0.0)


## `at` brought out of `body` when the kernel, which goes through it, places a vessel adrift lower
## than its low orbit.
static func out_of(body: Dictionary, at: Vector2, settings: Dictionary) -> Vector2:
	return at if at.length() < 1.0 else at + at.normalized() * lift(body, at.length(), settings)


## The body `flight` goes round: `frame`, or the one turning around it that the flight stays at, that a
## clearance leaves or that an approach leads to.
static func centre_of(bodies: Dictionary, frame: String, flight: Dictionary) -> String:
	var from := str(flight.get("from_body", ""))
	var to := str(flight.get("to_body", ""))
	var key := to
	if bool(flight.get("clearance", false)):
		key = from
	elif from != to and not flight.get("thrust_nm_s2", []).all(
			func(thrust: Array) -> bool: return thrust[0] == 0 and thrust[1] == 0):
		return frame
	return key if bodies.get(key, {}).get("centre") == frame else frame


## Where `body` is at `time_ms` from the one it turns around, in metres, and its velocity, in m/s: x, y,
## then the same of the velocity. A Vector2 is only 32 m fine as far as the Moon.
static func _carried(body: Dictionary, time_ms: float) -> PackedFloat64Array:
	var motion := float(body.mean_motion_ndeg_per_day)
	var angle := deg_to_rad(fposmod(float(body.initial_phase_ndeg) + motion * time_ms / (DAY_S * 1000.0),
			360.0e9) / 1.0e9)
	var orbit := float(body.orbit_radius_m)
	var pace := orbit * deg_to_rad(motion / 1.0e9) / DAY_S
	return [cos(angle) * orbit, sin(angle) * orbit, -sin(angle) * pace, cos(angle) * pace]


## `flight` as seen from `body`, which carries its two ends along.
static func _seen_from(body: Dictionary, flight: Dictionary) -> Dictionary:
	var seen := flight.duplicate()
	for end: String in ["departure", "arrival"]:
		var there := _carried(body, float(flight[end + "_ms"]))
		seen[end + "_x_m"] = float(flight[end + "_x_m"]) - there[0]
		seen[end + "_y_m"] = float(flight[end + "_y_m"]) - there[1]
		var velocity: Array = flight[end + "_velocity_um_s"]
		seen[end + "_velocity_um_s"] = [float(velocity[0]) - there[2] * 1.0e6,
				float(velocity[1]) - there[3] * 1.0e6]
	return seen


## The plan of the route of `flight` for a vessel whose positions are told from `frame`; empty when it
## follows that of the kernel. Around a body that turns around `frame`, `carrier` is that body.
static func plan(bodies: Dictionary, frame: String, flight: Dictionary, settings: Dictionary) -> Dictionary:
	if _crosses(bodies, frame, flight, settings):
		return _plan_crossing(bodies, frame, flight, settings)
	var centre := centre_of(bodies, frame, flight)
	if kind(bodies, centre, flight, settings) == "clearance":
		return _plan_clearance(bodies[centre], {} if centre == frame else {"around": centre,
				"carrier": bodies[centre]}, flight, settings)
	if centre == frame:
		return _plan_around(bodies, frame, flight, settings)
	var made := _plan_around(bodies, centre, _seen_from(bodies[centre], flight), settings)
	if not made.is_empty():
		made.around = centre
		made.carrier = bodies[centre]
	return made


## The route of a clearance, or of the braking of a vessel adrift, by `body`: the trajectory of the
## kernel, on which the vessel then drifts, so that nothing parts the two at its end. It is only
## raised out of the low orbit, as the drift is; empty when it needs not. Around a body that turns
## around the central one, `carried` tells which.
static func _plan_clearance(body: Dictionary, carried: Dictionary, flight: Dictionary,
		settings: Dictionary) -> Dictionary:
	var seen := flight if carried.is_empty() else _seen_from(body, flight)
	var from := _departure(seen)
	var ends := lift(body, _arrival(seen).length(), settings)
	var starts := lift(body, from.length(), settings)
	if starts <= 0.0 and ends <= 0.0:
		return {}
	var made := {"kind": "clearance", "departure_ms": float(flight.departure_ms),
			"arrival_ms": float(flight.arrival_ms), "flight": flight,
			"span_s": maxf(float(flight.arrival_ms) - float(flight.departure_ms), 1.0) / 1000.0,
			"starts": starts, "ends": ends}
	if from.length() <= float(body.radius_m) + GROUND_M:
		made.starts = 0.0
		made.place = [float(seen.departure_x_m), float(seen.departure_y_m)]
		made.place_rate = place_rate(body, from, settings)
	made.merge(carried)
	return made


## The vessel at `time_ms` on its clearance: as `at`.
static func _at_clearance(made: Dictionary, time_ms: float) -> Dictionary:
	var flown := Flight.exact(made.flight, time_ms)
	var carried := _carried(made.carrier, time_ms) if made.has("carrier") \
			else PackedFloat64Array([0.0, 0.0, 0.0, 0.0])
	var x := flown[0] - carried[0]
	var y := flown[1] - carried[1]
	var span: float = made.span_s
	var u: float = clampf((time_ms - made.departure_ms) / 1000.0 / span, 0.0, 1.0)
	var rest: float = made.ends - made.starts
	var above: float = made.starts + rest * _climbed(u)
	var radius := maxf(sqrt(x * x + y * y), 1.0)
	var out := Vector2(x / radius, y / radius)
	var share := 1.0 + above / radius
	var velocity := Vector2(flown[2] - carried[2], flown[3] - carried[3])
	var rising := out * velocity.dot(out)
	var offset := Vector2(x * share, y * share)
	var last := minf(time_ms, made.arrival_ms - 1.0)
	var found := {"position": Vector2(x * share + carried[0], y * share + carried[1]),
			"velocity": (velocity - rising) * share + rising + out * (rest * _climbing(u) / span)
			+ Vector2(carried[2], carried[3]),
			"nose": heading(made.flight, Flight.state(made.flight, last).velocity, last)}
	if made.has("carrier"):
		found.around = made.around
		found.offset = offset
	if made.has("place"):
		var place: Array = made.place
		var turned: float = made.place_rate * (time_ms - made.departure_ms) / 1000.0
		var across: float = cos(turned) * (place[0] * y - place[1] * x) \
				- sin(turned) * (place[0] * x + place[1] * y)
		var along: float = cos(turned) * (place[0] * x + place[1] * y) \
				+ sin(turned) * (place[0] * y - place[1] * x)
		found.ground = {"end": false, "radius_m": radius + above, "angle": atan2(across, along)}
	return found


## Whether `flight` goes, engines on, from one body to another placed around `frame`, or to `frame` itself.
## Taken up again near the body it leads to, with that body in the way, it goes round it as a hop does.
static func _crosses(bodies: Dictionary, frame: String, flight: Dictionary, settings: Dictionary) -> bool:
	if settings.is_empty() or flight.is_empty() or bool(flight.get("runs_dry", false)) \
			or flight.has("manual") or bool(flight.get("clearance", false)) \
			or flight.get("to_body") == null or flight.get("from_body") == flight.to_body \
			or not _placed(bodies, frame, str(flight.to_body)):
		return false
	if flight.thrust_nm_s2.all(func(thrust: Array) -> bool: return thrust[0] == 0 and thrust[1] == 0):
		return false
	var radius := float(bodies[flight.to_body].radius_m)
	var seen := _from_body(bodies, frame, str(flight.to_body), flight)
	var away := _departure(seen).length() / radius
	return _arrival(seen).length() >= radius * 0.99 and (away > float(settings.orbit_radii)
			or away > float(settings.near_radii) and _clears(seen, radius))


static func _placed(bodies: Dictionary, frame: String, key: String) -> bool:
	return bodies.has(key) and (key == frame or bodies[key].get("centre") == frame)


static func _from_body(bodies: Dictionary, frame: String, key: String, flight: Dictionary) -> Dictionary:
	return flight if key == frame else _seen_from(bodies[key], flight)


## The route from one body to another: two whole routes, each as seen from one of them, the vessel being
## handed over from the first to the second on the way. A flight taken up again out of a place leaves on
## the trajectory of the kernel.
static func _plan_crossing(bodies: Dictionary, frame: String, flight: Dictionary,
		settings: Dictionary) -> Dictionary:
	var made := {"kind": "crossing", "departure_ms": float(flight.departure_ms),
			"arrival_ms": float(flight.arrival_ms), "flight": flight, "leaving": {},
			"span_s": maxf(float(flight.arrival_ms) - float(flight.departure_ms), 1.0) / 1000.0}
	for side: Array in [["leaving", str(flight.get("from_body", ""))], ["reaching", str(flight.to_body)]]:
		var key: String = side[1]
		if not _placed(bodies, frame, key):
			continue
		var seen := _from_body(bodies, frame, key, flight)
		if side[0] == "leaving" and (flight.has("turn") or not _leaves_place(bodies[key], seen, settings)):
			continue
		var leg := _plan_around(bodies, key, seen, settings, side[0])
		if key != frame:
			leg.around = key
			leg.carrier = bodies[key]
		made[side[0]] = leg
	for told: String in ["around", "orbit_radius"]:
		if made.reaching.has(told):
			made[told] = made.reaching[told]
	return made


## Whether `flight`, seen from `body`, leaves a place of that body, not the empty space.
static func _leaves_place(body: Dictionary, flight: Dictionary, settings: Dictionary) -> bool:
	var from := _departure(flight)
	if from.length() < float(body.radius_m) * 0.99:
		return false
	var velocity: Array = flight.departure_velocity_um_s
	var own := Vector2(float(velocity[0]), float(velocity[1])) / 1.0e6
	return absf(from.normalized().dot(own)) <= PLACE_RISES_M_S


## `side` tells, on a flight from one body to another, which of the two `frame` is: "leaving" or
## "reaching"; its other end, far away, is not a place of the body.
static func _plan_around(bodies: Dictionary, frame: String, flight: Dictionary,
		settings: Dictionary, side := "") -> Dictionary:
	var sort := kind(bodies, frame, flight, settings) if side.is_empty() else "hop"
	if sort.is_empty():
		return {}
	var body: Dictionary = bodies[frame]
	var from := _departure(flight)
	var to := _arrival(flight)
	var span := maxf(float(flight.arrival_ms) - float(flight.departure_ms), 1.0) / 1000.0
	var orbit := float(body.radius_m) * (1.0 + float(settings.altitude_radii))
	var climb := deg_to_rad(float(settings.landing_arc_deg))
	var made := {"kind": sort, "departure_ms": float(flight.departure_ms),
			"arrival_ms": float(flight.arrival_ms), "span_s": span, "start_rate": 0.0,
			"end_rate": 0.0, "backwards": false}
	if not side.is_empty():
		made.turning = TURNING
	elif sort == "hop":
		if flight.get("to_body") == null:
			to = out_of(body, to, settings)
		# Taken up again on its way up or down, it does not lose that speed at once. A place has none.
		var velocity: Array = flight.departure_velocity_um_s
		var rising := from.normalized().dot(Vector2(float(velocity[0]), float(velocity[1])) / 1.0e6)
		if absf(rising) > PLACE_RISES_M_S or from.length() < float(body.radius_m) * 0.99:
			from = out_of(body, from, settings)
			made.rise_rate = rising / from.length() * span
			made.rise_most = float(settings.altitude_radii) / 2.0 * 27.0 / 4.0
	if sort != "approach" and side != "reaching":
		made.start_rate = _rate(from, flight.departure_velocity_um_s) * span
	if side != "leaving":
		made.end_rate = _rate(to, flight.arrival_velocity_um_s) * span if sort == "hop" \
				else place_rate(body, to, settings) * span
	if sort == "approach":
		from = _emerging(from, to, orbit, float(body.radius_m) * float(settings.near_radii))
	made.backwards = from.length() <= orbit * GROUND_SHARE and to.length() > orbit * GROUND_SHARE
	var joining := INF if sort == "approach" else orbit * JOINING
	made.pieces = _path(to, from, orbit, climb, joining) if made.backwards \
			else _path(from, to, orbit, climb, joining)
	if made.pieces.any(func(piece: Dictionary) -> bool: return piece.sort == "round"):
		made.orbit_radius = orbit
	for end: Array in [["start", from], ["end", to]]:
		var place: Vector2 = end[1]
		var with_place := place_rate(body, place, settings) * span
		made[end[0] + "_place"] = with_place
		made[end[0] + "_held"] = place.length() <= orbit * GROUND_SHARE \
				and absf(made[end[0] + "_rate"] - with_place) < SAME_TURN
	made.length = made.pieces.reduce(
			func(sum: float, piece: Dictionary) -> float: return sum + piece.length, 0.0)
	made.law = Pacing.plan(made.length, span, float(settings.arrival_fold_s),
			float(settings.arrival_near_m), sort == "hop")
	return made


## Where the approach to `to` starts for a jump that ends at `from`: out of `orbit`, and, within
## `near` of the centre, where the body is not in the way of a place in high orbit, the turn around
## it being too sharp at the speed of an emergence. The jump hides the change.
static func _emerging(from: Vector2, to: Vector2, orbit: float, near: float) -> Vector2:
	var lowest := orbit * GROUND_SHARE * 1.001
	var out := from if from.length() > 1.0 else -to
	if to.length() > near and out.length() <= near:
		var clear := acos(lowest / to.length()) + acos(lowest / maxf(out.length(), lowest))
		var turn := out.angle_to(to)
		if absf(turn) > clear:
			return to.normalized().rotated(-signf(turn) * acos(lowest / to.length())) * lowest
	return out.normalized() * maxf(out.length(), lowest)


## The pieces of the shortest path from `from` to `to` out of `orbit`, `from` on the ground only when
## `to` is; `climb` is the arc a climb or a descent takes,
## `joining` the most a curve that joins the orbit from above goes along it.
static func _path(from: Vector2, to: Vector2, orbit: float, climb: float,
		joining := INF) -> Array[Dictionary]:
	var turn := from.angle_to(to)
	var sense := -1.0 if turn < 0.0 else 1.0
	var arc := absf(turn)
	var start := from.angle()
	if from.length() <= orbit * GROUND_SHARE:
		# From the ground to the ground: lower when the two are near.
		var steep := clampf(arc / 2.0, 1.0e-6, climb)
		var ground := maxf(from.length(), to.length())
		var top := ground + (orbit - ground) * steep / climb
		return [_round(start, sense, top, steep, top - from.length(), 0.0),
				_round(start + sense * steep, sense, top, maxf(arc - 2.0 * steep, 0.0)),
				_round(to.angle() - sense * steep, sense, top, steep, 0.0, top - to.length())]
	# The angle from an end to the point where its tangent touches the orbit.
	var reach := acos(orbit / from.length())
	if to.length() > orbit * GROUND_SHARE:
		var last := acos(orbit / to.length())
		if arc <= reach + last:
			return [_line(from, to)]
		return [_line(from, Vector2.from_angle(start + sense * reach) * orbit),
				_round(start + sense * reach, sense, orbit, arc - reach - last),
				_line(Vector2.from_angle(to.angle() - sense * last) * orbit, to)]
	var landing := _round(to.angle() - sense * climb, sense, orbit, climb, 0.0, orbit - to.length())
	if arc - climb >= reach:
		return [_line(from, Vector2.from_angle(start + sense * reach) * orbit),
				_round(start + sense * reach, sense, orbit, arc - climb - reach), landing]
	# From above the place: a curve that joins the orbit just before the descent.
	var joins := Vector2.from_angle(landing.angle) * orbit
	var along := joins.normalized().orthogonal() * -sense
	var control := joins - along * minf(from.distance_to(joins) * 0.5, joining)
	if joining == INF or from.distance_to(control) <= orbit * CURVE_FROM.x:
		return [_curve(from, control, joins), landing]
	var nearer := control + (from - control).normalized() * orbit * CURVE_FROM.y
	return [_line(from, nearer), _curve(nearer, control, joins), landing]


static func _line(from: Vector2, to: Vector2) -> Dictionary:
	return {"sort": "line", "from": from, "to": to, "along": (to - from).normalized(),
			"length": from.distance_to(to)}


## A piece round the body from `angle` over `arc`: at `radius`, but for `rise` below it at its start
## and `fall` below it at its end, level at the other: a descent leaves the orbit without a break and
## keeps an almost even slope to the ground. Its length is that of the arc at `radius`.
static func _round(angle: float, sense: float, radius: float, arc: float, rise := 0.0,
		fall := 0.0) -> Dictionary:
	return {"sort": "round", "angle": angle, "sense": sense, "radius": radius, "rise": rise,
			"fall": fall, "length": radius * arc}


static func _curve(from: Vector2, control: Vector2, to: Vector2) -> Dictionary:
	var lengths := PackedFloat64Array([0.0])
	var last := from
	for step in range(1, CURVE_STEPS + 1):
		var point := _on_curve(from, control, to, float(step) / CURVE_STEPS)
		lengths.append(lengths[step - 1] + last.distance_to(point))
		last = point
	return {"sort": "curve", "from": from, "control": control, "to": to, "lengths": lengths,
			"length": lengths[CURVE_STEPS]}


static func _on_curve(from: Vector2, control: Vector2, to: Vector2, t: float) -> Vector2:
	return from.lerp(control, t).lerp(control.lerp(to, t), t)


## The rate, in radians a second, at which a place at `at` turns around `body`: with it when it is
## near, with its orbit at a balance point.
static func place_rate(body: Dictionary, at: Vector2, settings: Dictionary) -> float:
	var turning := "rotation_ndeg_per_day" if _near(body, at, settings) else "mean_motion_ndeg_per_day"
	return deg_to_rad(float(body.get(turning, 0)) / 1.0e9) / DAY_S


static func _near(body: Dictionary, at: Vector2, settings: Dictionary) -> bool:
	return at.length() <= float(body.radius_m) * float(settings.orbit_radii)


## The vessel on the route at `time_ms`: {"position", "velocity", "nose"}. Before the departure, it
## turns with the place it leaves; past the arrival, with the place it reached. On a climb from the ground or a descent to it, "ground" tells, finer than the position
## can, how high it is and how far from the place: see `_over_ground`. Around a body that carries it,
## "around" is that body, and "offset" the position from it, finer than "position" too. On a straight
## line to a place in orbit and once there, "to_go" is the place from the vessel, finer than both.
static func at(made: Dictionary, time_ms: float) -> Dictionary:
	if made.kind == "crossing":
		return _at_crossing(made, time_ms)
	if made.kind == "clearance":
		return _at_clearance(made, time_ms)
	var u: float = (time_ms - made.departure_ms) / 1000.0 / made.span_s
	if made.kind == "approach":
		u = maxf(u, 0.0)
	var x := clampf(u, 0.0, 1.0)
	var way := Pacing.at(made.law, x * made.span_s)
	var covered: float = way[0] / maxf(made.length, 1.0e-3)
	var pace: float = way[1] / maxf(made.length, 1.0e-3) * made.span_s
	var there := _along(made, covered * made.length)
	var turned := _turned(made, u)
	var risen := _caught(made.get("rise_rate", 0.0), x, made.get("rise_most", 0.0), 0.5)
	var position: Vector2 = there.position.rotated(turned.x) * (1.0 + risen.x)
	var velocity: Vector2 = there.slope.rotated(turned.x) * (pace * made.length * (1.0 + risen.x)) \
			- position.orthogonal() * turned.y + position / (1.0 + risen.x) * risen.y
	var found := {"position": position, "velocity": velocity / made.span_s,
			"nose": there.nose.rotated(turned.x)}
	if there.has("gone") and is_zero_approx(risen.x):
		found.ground = _over_ground(made, there, u, turned.x)
	if there.has("to_go"):
		found.to_go = _to_place(made, there.to_go, u, turned.x)
	if made.has("carrier"):
		var carried := _carried(made.carrier, time_ms)
		found.around = made.around
		found.offset = found.position
		found.position += Vector2(carried[0], carried[1])
		found.velocity += Vector2(carried[2], carried[3])
	return found


## The vessel at `time_ms` on its way from one body to another.
static func _at_crossing(made: Dictionary, time_ms: float) -> Dictionary:
	var u: float = (time_ms - made.departure_ms) / 1000.0 / made.span_s
	var share := smoothstep(HANDED_OVER.x, HANDED_OVER.y, u)
	if share >= 1.0:
		return at(made.reaching, time_ms)
	var left: Dictionary
	if made.leaving.is_empty():
		left = Flight.state(made.flight, time_ms)
		left = {"position": left.position, "velocity": left.velocity,
				"nose": heading(made.flight, left.velocity, time_ms)}
	else:
		left = at(made.leaving, time_ms)
	if share <= 0.0:
		return left
	var reached := at(made.reaching, time_ms)
	var width := HANDED_OVER.y - HANDED_OVER.x
	var x := (u - HANDED_OVER.x) / width
	var rate: float = 6.0 * x * (1.0 - x) / width / made.span_s
	return {"position": (left.position as Vector2).lerp(reached.position, share),
			"velocity": (left.velocity as Vector2).lerp(reached.velocity, share)
			+ (reached.position - left.position) * rate,
			"nose": (left.nose as Vector2).slerp(reached.nose, share)}


## The way the nose of a vessel at `velocity` points on the trajectory of the kernel: the thrust before
## the switch, against it after, that is along the approach; along the velocity without thrust.
static func heading(flight: Dictionary, velocity: Vector2, time_ms: float) -> Vector2:
	if flight.has("turn"):
		# Along the curve, as seen from the destination: no sudden turn at a change of thrust.
		var there: Array = flight.arrival_velocity_um_s
		return (velocity - Vector2(float(there[0]), float(there[1])) / 1.0e6).normalized()
	if time_ms < float(flight.arrival_ms):
		var thrusts: Array = flight.thrust_nm_s2
		var push := Vector2(float(thrusts[0][0]), float(thrusts[0][1])) \
				if time_ms < float(flight.switch_at_ms) \
				else -Vector2(float(thrusts[1][0]), float(thrusts[1][1]))
		if not push.is_zero_approx():
			return push.normalized()
	return velocity.normalized()


## Where the vessel is from the place its climb starts from, or its descent leads to ("end"): its
## distance to the centre, in metres, and the angle from the place, in radians, the way angles grow.
static func _over_ground(made: Dictionary, there: Dictionary, u: float, turned: float) -> Dictionary:
	var ends: bool = there.last != made.backwards
	var place: float = made.end_place * (1.0 - u) if ends else -made.start_place * u
	return {"end": ends, "radius_m": there.radius, "angle": there.gone + turned + place}


## The place the route leads to from the vessel, `left` before the path turns by `turned`: the place, which
## has yet to turn until `u` is 1, and the vessel are both too far from the centre to be told apart finely.
static func _to_place(made: Dictionary, left: Vector2, u: float, turned: float) -> Vector2:
	var end: Vector2 = made.pieces[0].from if made.backwards else made.pieces[-1].to
	var place: float = made.end_place * (u - 1.0)
	return left.rotated(turned) \
			- end.rotated((place + turned) / 2.0).orthogonal() * (2.0 * sin((place - turned) / 2.0))


## The point of the path at `distance` from its start, before it turns: its position, the change of
## the position over a metre covered and the way the nose points, level where the path goes round.
static func _along(made: Dictionary, distance: float) -> Dictionary:
	var pieces: Array = made.pieces
	var left: float = made.length - distance if made.backwards else distance
	var index := 0
	while index < pieces.size() - 1 and left > pieces[index].length:
		left -= pieces[index].length
		index += 1
	var piece: Dictionary = pieces[index]
	var way := -1.0 if made.backwards else 1.0
	var position: Vector2
	var slope: Vector2
	match piece.sort:
		"line":
			slope = piece.along * way
			# From the nearer end: from the other body, the way made is too long to be told finely.
			position = piece.from + piece.along * left if left * 2.0 < piece.length \
					else piece.to - piece.along * (piece.length - left)
			if index == (0 if made.backwards else pieces.size() - 1):
				return {"position": position, "slope": slope, "nose": slope,
						"to_go": slope * (left if made.backwards else piece.length - left)}
		"curve":
			var step := clampi(piece.lengths.bsearch(left) - 1, 0, CURVE_STEPS - 1)
			var t: float = (step + (left - piece.lengths[step])
					/ (piece.lengths[step + 1] - piece.lengths[step])) / CURVE_STEPS
			position = _on_curve(piece.from, piece.control, piece.to, t)
			slope = (piece.control - piece.from).lerp(piece.to - piece.control, t).normalized() * way
		"round":
			var x: float = left / maxf(piece.length, 1.0)
			var out := Vector2.from_angle(piece.angle + piece.sense * left / piece.radius)
			var side: Vector2 = -out.orthogonal() * piece.sense
			var radius: float = piece.radius
			var climbing := 0.0
			if piece.rise != 0.0 or piece.fall != 0.0:
				var up := _glide(x)
				var down := _glide(1.0 - x)
				radius -= piece.rise * (1.0 - up.x) + piece.fall * (1.0 - down.x)
				climbing = (piece.rise * up.y - piece.fall * down.y) / piece.length
			slope = (out * climbing + side * (radius / piece.radius)) * way
			var level := side * way
			if piece.rise != 0.0:
				level = level.slerp(slope.normalized(), smoothstep(0.0, FLARE, x))
			elif piece.fall != 0.0:
				level = level.slerp(slope.normalized(), smoothstep(0.0, FLARE, 1.0 - x))
			var on := {"position": out * radius, "nose": level, "slope": slope}
			if piece.rise != 0.0 or piece.fall != 0.0:
				on.radius = radius
				on.last = piece.fall != 0.0
				on.gone = piece.sense * (left - piece.length if on.last else left) / piece.radius
			return on
	return {"position": position, "slope": slope, "nose": slope}


## The share of its height a climb has gained at the share `x` of its way, and its rate: an even
## slope off the ground, level at the top.
static func _glide(x: float) -> Vector2:
	return Vector2(x * (GLIDE + x * (3.0 - 2.0 * GLIDE + x * (GLIDE - 2.0))),
			GLIDE + x * (6.0 - 4.0 * GLIDE + x * (3.0 * GLIDE - 6.0)))


## The angle the path has turned by at `u` durations, and its rate: the path leaves with the place
## it starts from, reaches the other with it, and turns little in between.
static func _turned(made: Dictionary, u: float) -> Vector2:
	if u < 0.0:
		return Vector2(made.start_rate * u, made.start_rate)
	if u > 1.0:
		return Vector2(made.end_rate * (u - 1.0), made.end_rate)
	var most: float = made.get("turning", 1.0)
	var leaving := _followed(made.start_rate, u, most) if made.start_held \
			else _caught(made.start_rate, u, MOST_CAUGHT, most)
	var reaching := _followed(made.end_rate, 1.0 - u, most) if made.end_held \
			else _caught(made.end_rate, 1.0 - u, MOST_CAUGHT, most)
	return Vector2(leaving.x - reaching.x, leaving.y + reaching.y)


## A turn at `rate` for the share `HELD` of at most `longest` durations, then back to nothing: the higher
## the rate, the shorter.
static func _followed(rate: float, u: float, longest := 1.0) -> Vector2:
	if is_zero_approx(rate):
		return Vector2.ZERO
	var over := minf(longest, MOST_HELD / absf(rate))
	var x := minf(u / over, 1.0)
	if x <= HELD:
		return Vector2(rate * over * x, rate)
	var left := 1.0 - HELD
	var t := (x - HELD) / left
	var back := (1.0 - t) * (1.0 - t)
	return Vector2(rate * over * back * (HELD * (1.0 + 2.0 * t) + left * t),
			rate * (1.0 - t) * (1.0 - 3.0 * t - 6.0 * t * HELD / left))


## A turn that starts at `rate` and comes back to nothing, over at most `longest` durations: the
## higher the rate, the shorter, so that it never reaches farther than `most` times 4/27.
static func _caught(rate: float, u: float, most := MOST_CAUGHT, longest := 1.0) -> Vector2:
	if is_zero_approx(rate):
		return Vector2.ZERO
	var over := minf(longest, most / absf(rate))
	var x := minf(u / over, 1.0)
	return Vector2(rate * over * x * (1.0 - x) * (1.0 - x), rate * (1.0 - x) * (1.0 - 3.0 * x))


static func _departure(flight: Dictionary) -> Vector2:
	return Vector2(float(flight.get("departure_x_m", 0)), float(flight.get("departure_y_m", 0)))


static func _arrival(flight: Dictionary) -> Vector2:
	return Vector2(float(flight.get("arrival_x_m", 0)), float(flight.get("arrival_y_m", 0)))


## The rate, in radians a second, at which a velocity in µm/s turns a point around the centre.
static func _rate(from: Vector2, velocity: Array) -> float:
	return from.cross(Vector2(float(velocity[0]), float(velocity[1])) / 1.0e6) \
			/ maxf(from.length_squared(), 1.0)


## From 0 to 1, starting and ending level, without a jump of the rate nor of its change.
static func _climbed(x: float) -> float:
	return x * x * x * x * (35.0 + x * (-84.0 + x * (70.0 - 20.0 * x)))


## The rate of `_climbed`.
static func _climbing(x: float) -> float:
	return 140.0 * pow(x * (1.0 - x), 3.0)
