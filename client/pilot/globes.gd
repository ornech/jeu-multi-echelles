extends RefCounted
## How the globes stand in the scene of the windshield, and the ground under the vessel
## (specs/noyau/vue-pilote.md, 3.4). The world of the kernel is a plane that crosses each body at its
## equator; the bases on the ground keep their longitude alone in it. The globe leans to put the base
## the vessel leaves, then the one it goes to, on that plane, at its real latitude. It keeps that lean
## all along the climb and the descent, the ground sliding straight back; between the two, on the way
## round, it turns. Display only.

const SkyState := preload("res://pilot/sky_state.gd")
const Motion := preload("res://pilot/motion.gd")
## The share of a hop over which the globe turns from the base left to the one of arrival.
const HOP := Vector2(0.15, 0.65)
## The share of a flight from one body to another after which the globe reached has turned.
const CROSSING := 0.35

## Body label key to the lean of its globe when the last flight started, or when it was cut, in the
## frame that turns with the body.
var _kept: Dictionary = {}


## The lean of each globe around at `time_ms`, to be given back to `keep`.
func leans(sky: SkyState, time_ms: float) -> Dictionary:
	var found := {}
	for key in sky.around():
		found[key] = _leaning(sky, key, time_ms).lean
	return found


func keep(leant: Dictionary) -> void:
	_kept = leant


## The globes as `flight`, the first one known, left them.
func leave(sky: SkyState, flight: Dictionary) -> void:
	_kept = {}
	for key: String in sky.bodies:
		_kept[key] = _base(sky, str(flight.get("from", "")), key).get("lean", Basis.IDENTITY)


## The turn of the globe of `key` at `time_ms`, before that of its meridians, in the scene of the
## windshield.
func lean(sky: SkyState, key: String, time_ms: float) -> Basis:
	var turned := _meridians(sky, key, time_ms)
	return turned * (_leaning(sky, key, time_ms).lean as Basis) * turned.inverse()


## What the windshield draws the ground under the vessel from, for the vessel at `own` at `time_ms`:
## the body, the height of the eye, at least `eye_m`, how far the vessel is from the base of that
## ground, in metres along the plane then aside, the turn of that ground about the vertical, and the
## base. Empty away from any body.
func ground(sky: SkyState, own: PackedFloat64Array, time_ms: float, eye_m: float) -> Dictionary:
	var key := sky.below(own, time_ms)
	if not sky.bodies.has(key):
		return {}
	var radius := float(sky.bodies[key].radius_m)
	var out := Motion.minus(own, sky.carried(key, time_ms))
	var height := maxf(Motion.distance(out) - radius, 0.0)
	var leant := _leaning(sky, key, time_ms)
	var base: Dictionary = leant.base
	var place := Vector2.ZERO
	var turned := 0.0
	if not base.is_empty():
		var aside: Basis = (base.lean as Basis) * (leant.lean as Basis).inverse()
		if aside.is_equal_approx(Basis.IDENTITY):
			# On the plane of the base: told in doubles, to the metre.
			place.x = wrapf(Motion.angle(out) - _spin(sky, key, time_ms) - float(base.meridian),
					-PI, PI) * radius
		else:
			var up := _meridians(sky, key, time_ms).inverse() * _up(out)
			var there := aside * up
			var facing := Vector3(cos(base.meridian), 0.0, -sin(base.meridian))
			var east := Vector3.UP.cross(facing)
			place = Vector2(atan2(there.dot(east), there.dot(facing)),
					asin(clampf(there.y, -1.0, 1.0))) * radius
			var ahead := aside.inverse() * Vector3.UP.cross(there).normalized()
			turned = Vector3.UP.cross(up).signed_angle_to(ahead, up)
	return {"body": key, "radius_m": radius, "height_m": sqrt(height * height + eye_m * eye_m),
			"from_base": place, "turned": turned, "whole": leant.whole, "base": base.get("name", "")}


static func _spin(sky: SkyState, key: String, time_ms: float) -> float:
	var angle := SkyState.spin(sky.bodies[key], time_ms)
	return 0.0 if is_nan(angle) else angle


static func _meridians(sky: SkyState, key: String, time_ms: float) -> Basis:
	return Basis(Vector3.UP, _spin(sky, key, time_ms))


## The way up, in the scene of the windshield, at a place seen from the centre of its body.
static func _up(out: PackedFloat64Array) -> Vector3:
	var at := Motion.position(out)
	return Vector3(at.x, 0.0, -at.y).normalized() if at.length() > 1.0 else Vector3.RIGHT


## The lean of `key` in the frame that turns with it: {"lean"}, and, over a base, or before and after
## the turn between two, that base: {"base"}, as `_base`. `whole` goes from 1 to 0 in the turn.
func _leaning(sky: SkyState, key: String, time_ms: float) -> Dictionary:
	if sky.moored():
		var here := _base(sky, str(sky.pilot.vessel.berth), key)
		if not here.is_empty():
			return {"lean": here.lean, "base": here, "whole": 1.0}
	var from: Basis = _kept.get(key, Basis.IDENTITY)
	var flight := sky.last_flight
	if flight.is_empty():
		return {"lean": from, "base": {}, "whole": 1.0}
	var to := {} if bool(flight.get("clearance", false)) \
			else _base(sky, str(flight.get("to", "")), key)
	if sky.cut_short or to.is_empty():
		return {"lean": from, "base": _base(sky, str(flight.get("from", "")), key), "whole": 1.0}
	var share := _turned(flight, time_ms)
	var half := _between(from, to.lean, share)
	if share > 0.0 and share < 1.0 and key == str(flight.get("from_body", "")):
		half = _straight(sky, key, time_ms, from, to.lean) * half
	return {"lean": half, "base": _base(sky, str(flight.get("from", "")), key) if share < 0.5 else to,
			"whole": absf(share * 2.0 - 1.0)}


## How far the globe has turned at `time_ms` from its lean at the departure of `flight` to that at
## the arrival.
static func _turned(flight: Dictionary, time_ms: float) -> float:
	if bool(flight.get("emerged", false)):
		# The jump hid the turn.
		return 1.0
	var share := inverse_lerp(float(flight.departure_ms), float(flight.arrival_ms), time_ms)
	if flight.get("from_body") == flight.get("to_body"):
		return smoothstep(HOP.x, HOP.y, share)
	# Done far from the body reached: its base stays ahead during the whole descent.
	return smoothstep(0.0, CROSSING, share)


static func _between(from: Basis, to: Basis, share: float) -> Basis:
	return Basis(from.get_rotation_quaternion().slerp(to.get_rotation_quaternion(), share))


## The turn about the vertical of the vessel that makes the ground of `key` slide straight back while
## its lean changes from `from` to `to`, in the frame that turns with the body.
func _straight(sky: SkyState, key: String, time_ms: float, from: Basis, to: Basis) -> Basis:
	var flight := sky.last_flight
	if flight.get("to_body") != key:
		return Basis.IDENTITY
	var above := func(at_ms: float) -> Vector3:
		return _meridians(sky, key, at_ms).inverse() \
				* _up(Motion.minus(sky.course(at_ms), sky.carried(key, at_ms)))
	var step := (float(flight.arrival_ms) - float(flight.departure_ms)) * 0.002
	var under: Array[Vector3] = []
	for time: float in [time_ms - step, time_ms + step]:
		under.append(_between(from, to, _turned(flight, time)).inverse() * (above.call(time) as Vector3))
	var moved := _between(from, to, _turned(flight, time_ms)) * (under[1] - under[0])
	var up: Vector3 = above.call(time_ms)
	var east := moved.dot(Vector3.UP.cross(up))
	return Basis(up, -(-1.0 if east < 0.0 else 1.0) * atan2(moved.y, absf(east)))


## The base `named` when it stands on the ground of `key`: its name, the angle of its meridian in the
## frame that turns with the body, and the lean that puts it on the plane; empty otherwise.
static func _base(sky: SkyState, named: String, key: String) -> Dictionary:
	var dock := sky.dock_named(named)
	if dock.get("body") != key or dock.get("latitude_ndeg") == null or not dock.has("stand"):
		return {}
	var meridian := deg_to_rad(float(dock.stand.angle_ndeg) / 1.0e9)
	var out := Vector3(cos(meridian), 0.0, -sin(meridian))
	return {"name": named, "meridian": meridian, "lean": Basis(Vector3.UP.cross(out),
			deg_to_rad(float(dock.latitude_ndeg) / 1.0e9))}
