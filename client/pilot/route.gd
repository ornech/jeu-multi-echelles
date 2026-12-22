extends RefCounted
## The route shown for a flight near its central body (specs/noyau/vue-pilote.md, 3.4), in place of
## the straight trajectory of the kernel, which crosses the body. Display only: it keeps the two
## ends, the duration and the end velocities of the flight, and its position, speed and direction
## never break. A departure climbs then flattens on an orbit, held until the jump; an approach
## falls along a tangent of the orbit, follows it, then comes down onto the place of arrival.
##
## A plan is made once by `plan`, read at any time by `at`. Angles in radians, lengths in metres;
## rates and speeds of a plan are per duration of the flight.

const DAY_S := 86400.0
## The shortest arc of orbit an approach follows; a shorter one is given a full turn more.
const SHORTEST_ARC := 1.0
## A departure covers at least this many times its climb.
const CLIMB_SLOPE := 3.0


## The kind of route `flight` is shown on around `frame`: "approach" after a jump, "clearance"
## before one, "hop" between two places of the body, "" for the trajectory of the kernel.
static func kind(bodies: Dictionary, frame: String, flight: Dictionary, settings: Dictionary) -> String:
	if settings.is_empty() or flight.is_empty() or not bodies.has(frame) \
			or bool(flight.get("runs_dry", false)):
		return ""
	var ground := float(bodies[frame].radius_m) * 0.99
	var leaves: bool = _departure(flight).length() >= ground and flight.get("from_body") == frame
	if bool(flight.get("clearance", false)):
		return "clearance" if leaves else ""
	if flight.get("to_body") != frame or _arrival(flight).length() < ground:
		return ""
	var thrusts: Array = flight.thrust_nm_s2
	if thrusts.all(func(thrust: Array) -> bool: return thrust[0] == 0 and thrust[1] == 0):
		return "approach"
	return "hop" if leaves else ""


## The plan of the route of `flight` around `frame`; empty when it follows that of the kernel.
static func plan(bodies: Dictionary, frame: String, flight: Dictionary, settings: Dictionary) -> Dictionary:
	var sort := kind(bodies, frame, flight, settings)
	if sort.is_empty():
		return {}
	var body: Dictionary = bodies[frame]
	var from := _departure(flight)
	var to := _arrival(flight)
	var span := maxf(float(flight.arrival_ms) - float(flight.departure_ms), 1.0) / 1000.0
	var lowest := float(body.radius_m) * (1.0 + float(settings.altitude_radii))
	var made := {"kind": sort, "shape": "round", "departure_ms": float(flight.departure_ms),
			"arrival_ms": float(flight.arrival_ms), "span_s": span, "line": 0.0,
			"climb": clampf(float(settings.climb_share), 0.01, 0.5),
			"ramp": clampf(float(settings.speed_ramp_share), 0.01, 0.5),
			"early": clampf(float(settings.speed_ramp_share), 0.01, 0.5),
			"start_angle": from.angle(), "start_radius": from.length(), "end_radius": to.length()}
	if sort == "approach":
		_plan_approach(made, body, from, to, lowest, settings)
		return made
	var left := _rate(from, flight.departure_velocity_um_s) * span
	made.start_rate = left
	made.orbit_radius = maxf(lowest, from.length())
	if sort == "clearance":
		var arc := maxf(from.distance_to(to), CLIMB_SLOPE * (made.orbit_radius - from.length()))
		var sense := -1.0 if left < 0.0 else 1.0
		made.sense = sense
		made.rate = left + sense * minf(arc / made.orbit_radius, PI)
		made.end_rate = made.rate
		made.end_radius = made.orbit_radius
		return made
	made.end_rate = _rate(to, flight.arrival_velocity_um_s) * span
	made.orbit_radius = maxf(made.orbit_radius, to.length())
	_go_round(made, from.angle_to(to), left)
	return made


## An approach: down a tangent of the orbit then round it when it starts well above; round the body
## when it starts below; along a curve when the place is too far out for its orbit to be followed.
static func _plan_approach(made: Dictionary, body: Dictionary, from: Vector2, to: Vector2,
		lowest: float, settings: Dictionary) -> void:
	made.end_rate = place_rate(body, to, settings) * made.span_s
	made.orbit_radius = maxf(lowest, to.length())
	made.sense = -1.0 if made.end_rate < 0.0 else 1.0
	if not _near(body, to, settings):
		made.shape = "curve"
		var along: Vector2 = to.normalized().orthogonal() * -made.sense
		var points := _curve(from, to, along, lowest)
		if points.is_empty():
			# The body is in the way: the jump, which hides the change, ends on the side of the place.
			points = _curve(to.normalized() * lowest * 2.0, to, along, lowest)
		made.points = points
		made.end_velocity = to.orthogonal() * -made.end_rate
		return
	var orbit: float = made.orbit_radius
	if from.length() <= orbit * 1.05:
		made.start_radius = maxf(from.length(), lowest)
		made.early = made.climb
		_go_round(made, from.angle_to(to), NAN)
		return
	var touch: float = from.angle() + made.sense * acos(orbit / from.length())
	var arc := fposmod((to.angle() - touch) * made.sense, TAU)
	if arc < SHORTEST_ARC:
		arc += TAU
	var length := sqrt(from.length_squared() - orbit * orbit)
	var ramp: float = made.ramp
	# Never longer than what keeps the fall faster than the orbit: the vessel only slows down.
	made.line = minf(float(settings.fall_share),
			length * (1.0 - ramp / 2.0) / (length + arc * orbit))
	made.length = length
	made.start_angle = touch
	made.start_radius = orbit
	made.rate = (made.sense * arc - ramp * made.end_rate / 2.0) / (1.0 - made.line - ramp / 2.0)
	made.start_rate = made.rate


## The rate, in radians a second, at which a place at `at` turns around `body`: with it when it is
## near, with its orbit at a balance point.
static func place_rate(body: Dictionary, at: Vector2, settings: Dictionary) -> float:
	var turning := "rotation_ndeg_per_day" if _near(body, at, settings) else "mean_motion_ndeg_per_day"
	return deg_to_rad(float(body.get(turning, 0)) / 1.0e9) / DAY_S


static func _near(body: Dictionary, at: Vector2, settings: Dictionary) -> bool:
	return at.length() <= float(body.radius_m) * float(settings.orbit_radii)


## The steady rate that takes the angle over `turn`, the way the body turns; `left` is the rate at
## the start, NAN for a vessel already going round, slowing down as it rises to the orbit.
static func _go_round(made: Dictionary, turn: float, left: float) -> void:
	var ramp: float = made.ramp
	var early: float = made.early
	var faster := pow(float(made.orbit_radius) / float(made.start_radius), 2.0)
	var led: float = made.end_rate if made.end_rate != 0.0 or is_nan(left) else left
	var sense := -1.0 if led < 0.0 else 1.0
	var arc := fposmod(turn * sense, TAU)
	made.sense = sense
	for more in 2:
		var ends: float = made.end_rate * ramp + (0.0 if is_nan(left) else left * early)
		var steady := 1.0 - (ramp + early) / 2.0 + (faster * early / 2.0 if is_nan(left) else 0.0)
		made.rate = (sense * (arc + more * TAU) - ends / 2.0) / steady
		if made.rate * sense > 0.0:
			break
	made.start_rate = made.rate * faster if is_nan(left) else left


## The vessel on the route at `time_ms`: {"position", "velocity", "nose"}. Before the departure, it
## turns with the place it leaves; past the arrival, it goes on along its orbit, or with the place
## it reached.
static func at(made: Dictionary, time_ms: float) -> Dictionary:
	var elapsed: float = (time_ms - made.departure_ms) / 1000.0 / made.span_s
	var u := maxf(elapsed, 0.0)
	if made.shape == "curve":
		return _on_curve(made, u)
	if u < made.line:
		return _on_line(made, u)
	var ramp: float = made.ramp
	var climb: float = made.climb
	var since: float = u - made.line
	# The angle: from the rate at the start to the steady rate, then to the rate at the end.
	var early := minf(since / made.early, 1.0)
	var late := clampf((u - 1.0 + ramp) / ramp, 0.0, 1.0)
	var after := maxf(u - 1.0, 0.0)
	var angle: float = made.start_angle + made.rate * (since - after) + made.end_rate * after \
			+ (made.start_rate - made.rate) * made.early * (early - _eased_sum(early)) \
			+ (made.end_rate - made.rate) * ramp * _eased_sum(late)
	if made.kind != "approach":
		angle += made.start_rate * minf(elapsed, 0.0)
	var turning: float = made.rate + (made.start_rate - made.rate) * (1.0 - _eased(early)) \
			+ (made.end_rate - made.rate) * _eased(late)
	# The radius: up to the orbit, then down to the place.
	var up := minf(since / climb, 1.0)
	var down := clampf((u - 1.0 + climb) / climb, 0.0, 1.0)
	var rise: float = made.orbit_radius - made.start_radius
	var fall: float = made.end_radius - made.orbit_radius
	var radius: float = made.start_radius + rise * _climbed(up) + fall * _climbed(down)
	var climbing := (rise * _climbing(up) + fall * _climbing(down)) / climb
	var out := Vector2(cos(angle), sin(angle))
	var side := Vector2(-out.y, out.x)
	return _state(out * radius, (out * climbing + side * (radius * turning)) / made.span_s,
			side * made.sense)


static func _on_line(made: Dictionary, u: float) -> Dictionary:
	var touch := Vector2.from_angle(made.start_angle)
	var along := Vector2(-touch.y, touch.x) * float(made.sense)
	var orbital: float = absf(made.rate) * made.start_radius
	var steady: float = orbital * made.line
	var left: float = 1.0 - u / made.line
	var remaining: float = steady * left + (made.length - steady) * pow(left, 3.0)
	var speed: float = orbital + 3.0 * (made.length - steady) * left * left / made.line
	return _state(touch * float(made.start_radius) - along * remaining,
			along * (speed / made.span_s), along)


static func _on_curve(made: Dictionary, u: float) -> Dictionary:
	var points: Array[Vector2] = made.points
	var settled: Vector2 = made.end_velocity
	var along := (points[3] - points[2]).normalized()
	if u >= 1.0:
		var turned: float = made.end_rate * (u - 1.0)
		return _state(points[3].rotated(turned), settled.rotated(turned) / made.span_s,
				along.rotated(turned))
	# Slows down all the way, to the speed of the place reached.
	var last := settled.length() / maxf(3.0 * points[2].distance_to(points[3]), 1.0)
	var s := 1.0 - (1.0 - u) * (last + (1.0 - last) * (1.0 - u))
	var pace := last + 2.0 * (1.0 - last) * (1.0 - u)
	var tangent := points[0].bezier_derivative(points[1], points[2], points[3], s)
	return _state(points[0].bezier_interpolate(points[1], points[2], points[3], s),
			tangent * (pace / made.span_s), tangent.normalized())


static func _state(position: Vector2, velocity: Vector2, otherwise: Vector2) -> Dictionary:
	return {"position": position, "velocity": velocity,
			"nose": velocity.normalized() if velocity.length() > 0.001 else otherwise}


## The curve from `from` that reaches `to` going `along`, out of `lowest`; empty when none is.
static func _curve(from: Vector2, to: Vector2, along: Vector2, lowest: float) -> Array[Vector2]:
	# From ahead of the place, a wide turn on the outer side rather than a half-turn on the spot.
	var aside := to.normalized() * maxf((from - to).dot(along), 0.0) * 0.5
	for share: float in [0.3, 0.5, 0.15]:
		var before: Vector2 = to - along * (from.distance_to(to) * share)
		var points: Array[Vector2] = [from, from.lerp(before, 0.5) + aside, before, to]
		if _clear(points, lowest):
			return points
	return []


## Whether the curve stays out of `lowest` around the centre.
static func _clear(points: Array[Vector2], lowest: float) -> bool:
	for step in 100:
		if points[0].bezier_interpolate(points[1], points[2], points[3], step / 100.0).length() < lowest:
			return false
	return true


static func _departure(flight: Dictionary) -> Vector2:
	return Vector2(float(flight.get("departure_x_m", 0)), float(flight.get("departure_y_m", 0)))


static func _arrival(flight: Dictionary) -> Vector2:
	return Vector2(float(flight.get("arrival_x_m", 0)), float(flight.get("arrival_y_m", 0)))


## The rate, in radians a second, at which a velocity in µm/s turns a point around the centre.
static func _rate(from: Vector2, velocity: Array) -> float:
	return from.cross(Vector2(float(velocity[0]), float(velocity[1])) / 1.0e6) \
			/ maxf(from.length_squared(), 1.0)


static func _eased(x: float) -> float:
	return x * x * (3.0 - 2.0 * x)


## The integral of `_eased` from 0.
static func _eased_sum(x: float) -> float:
	return x * x * x * (1.0 - x / 2.0)


## From 0 to 1, starting and ending level, without a jump of the rate nor of its change.
static func _climbed(x: float) -> float:
	return x * x * x * x * (35.0 + x * (-84.0 + x * (70.0 - 20.0 * x)))


static func _climbing(x: float) -> float:
	return 140.0 * pow(x * (1.0 - x), 3.0)
