extends Node
## The fight between our vessel and the one that attacks it, computed here and nowhere else: the
## kernel says that an attack runs and until when, this node plays it and announces how it ended.
## Frame: our vessel at the origin, nose towards -Z, in metres. No display.

const Hull := preload("res://pilot/hull.gd")
const SETTINGS := "res://data/combat.json"

## The outcomes the kernel knows.
const REPELLED := "repelled"
const ESCAPED := "escaped"
const SURRENDERED := "surrendered"
const DEFEATED := "defeated"

signal began
signal fired(ours: bool)
signal struck(ours: bool, at: Vector3)
signal resolved(outcome: String, damaged: PackedStringArray)

## A bolt in flight.
class Bolt:
	var ours: bool
	var at: Vector3
	var velocity: Vector3
	var life: float
	## Seconds before it strikes our hull; below 0 for one that misses.
	var strikes_in := -1.0

var settings: Dictionary
var rng := RandomNumberGenerator.new()
## The attack as last received, empty when there is none.
var attack: Dictionary = {}
var bolts: Array[Bolt] = []
var attacker := Vector3.ZERO
var attacker_velocity := Vector3.ZERO
var our_hull := 100.0
var their_hull := 100.0
## Real seconds left to hold out.
var left_s := 0.0
## Whether the player sits at the turret, and whether they hold the trigger.
var at_turret := false
var trigger := false
## The aim of the turret, in radians: yaw to the right, pitch upwards.
var yaw := 0.0
var pitch := 0.0
## The systems of our vessel out of order, as last received, and the real seconds before the crew
## has them repaired.
var damage: Dictionary = {}
var repaired_in_s := 0.0

var _our_size := Vector3(8, 8, 16)
var _their_size := Vector3(9, 14, 18)
var _crew_gunner := false
var _outcome := ""
var _elapsed := 0.0
var _since_outcome := 0.0
var _phases := Vector4.ZERO
var _away := 0.0
var _broken_off := 0.0
var _taken_since := 0.0
var _their_wait := 0.0
var _our_wait := 0.0
var _barrel := 1.0


func _init() -> void:
	settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	rng.randomize()


## An `aboard` message; its attack goes on being ignored once we have announced its outcome.
## `time_rate` world seconds pass each real second.
func take(message: Dictionary, time_rate: float) -> void:
	var state: Dictionary = message.get("interception", {})
	var world_ms := float(message.get("world_time_ms", 0))
	var world_ms_per_s := maxf(time_rate, 0.001) * 1000.0
	damage = state.get("damage", {})
	repaired_in_s = maxf((float(damage.get("repaired_ms", world_ms)) - world_ms) / world_ms_per_s, 0.0)
	# The crew received leaves the player out.
	_crew_gunner = message.get("crew", []).any(
			func(member: Dictionary) -> bool: return int(member.get("hp", 1)) > 0)
	var received: Dictionary = state.get("attack", {})
	if received.is_empty():
		# Someone else aboard ended it, or the kernel did.
		if fighting():
			_leave("")
		elif not showing():
			attack = {}
		return
	var anew: bool = received.get("since_ms") != attack.get("since_ms")
	if anew:
		_begin(received, str(message.get("vessel_class", "")))
	attack = received
	left_s = (float(received.until_ms) - world_ms) / world_ms_per_s
	if anew:
		began.emit()


func _begin(received: Dictionary, our_class: String) -> void:
	_our_size = Hull.dimensions(our_class)
	_their_size = Hull.dimensions(str(received.get("vessel_class", "")))
	_outcome = ""
	_elapsed = 0.0
	_since_outcome = 0.0
	_away = 0.0
	_broken_off = 0.0
	_taken_since = 0.0
	our_hull = 100.0
	their_hull = 100.0
	_their_wait = float(settings.arrival_s)
	_our_wait = float(settings.arrival_s) * 0.8
	_phases = Vector4(rng.randf(), rng.randf(), rng.randf(), rng.randf()) * TAU
	bolts.clear()
	attacker = _path()
	attacker_velocity = Vector3.ZERO


## Whether the fight runs, its outcome still open.
func fighting() -> bool:
	return not attack.is_empty() and _outcome == "" and _since_outcome <= 0.0


## Whether the attacker is in sight: during the fight and while it leaves.
func showing() -> bool:
	return not attack.is_empty() and _since_outcome < float(settings.leave_s)


## How the fight ended while the attacker leaves, empty when it is not known here.
func outcome() -> String:
	return _outcome


func their_size() -> Vector3:
	return _their_size


func turret_works() -> bool:
	return not damage.get("turret", false) and our_hull >= float(settings.turret_below)


func radar_works() -> bool:
	return not damage.get("radar", false) and our_hull >= float(settings.radar_below)


## Gives the cargo up.
func surrender() -> void:
	if fighting():
		_end(SURRENDERED)


## Turns the turret by a movement of the mouse, in pixels.
func turn(moved: Vector2) -> void:
	var step := deg_to_rad(float(settings.player.turn_deg_per_px))
	var limits: Array = settings.player.pitch_deg
	yaw = wrapf(yaw + moved.x * step, -PI, PI)
	pitch = clampf(pitch - moved.y * step, deg_to_rad(limits[0]), deg_to_rad(limits[1]))


## The turret in the frame of the vessel.
func aim() -> Basis:
	return Basis(Vector3.UP, -yaw) * Basis(Vector3.RIGHT, pitch)


## Where to shoot for a bolt fired now to meet the attacker.
func lead() -> Vector3:
	var time := attacker.length() / float(settings.bolt_m_s)
	return attacker + attacker_velocity * time


func _process(delta: float) -> void:
	step(delta)


func step(delta: float) -> void:
	repaired_in_s = maxf(repaired_in_s - delta, 0.0)
	if not showing() or delta <= 0.0:
		return
	_elapsed += delta
	var before := attacker
	_broken_off = maxf(_broken_off - delta, 0.0)
	_away = move_toward(_away, 1.0 if _broken_off > 0.0 else 0.0, delta * 0.7)
	if not fighting():
		_since_outcome += delta
	attacker = _path()
	attacker_velocity = attacker_velocity.lerp((attacker - before) / delta, minf(delta * 8.0, 1.0))
	_fly(before, delta)
	if not fighting():
		return
	left_s -= delta
	if left_s <= 0.0:
		_end(ESCAPED)
		return
	_attacker_fires(delta)
	_we_fire(delta)


## The way of the attacker: a smooth weave, mostly ahead of us, nearer and farther.
func _path() -> Vector3:
	var t := _elapsed
	var side := 1.1 * sin(0.13 * t + _phases.x) + 0.35 * sin(0.41 * t + _phases.y)
	var height := 0.24 + 0.2 * sin(0.23 * t + _phases.z)
	var distance := float(settings.distance_m) \
			+ float(settings.sway_m) * sin(0.31 * t + _phases.w)
	distance *= 1.0 + 0.9 * smoothstep(0.0, 1.0, _away)
	var coming := 1.0 - clampf(t / float(settings.arrival_s), 0.0, 1.0)
	distance += (float(settings.arrival_m) - distance) * coming * coming
	distance += 420.0 * _since_outcome * _since_outcome
	return distance * Vector3(sin(side) * cos(height), sin(height), -cos(side) * cos(height))


func _attacker_fires(delta: float) -> void:
	_their_wait -= delta
	if _their_wait > 0.0 or _broken_off > 0.0:
		return
	_their_wait = float(settings.attacker.interval_s) * rng.randf_range(0.7, 1.3)
	var hits := rng.randf() < float(settings.attacker.hit_chance)
	var around := Vector3(rng.randf_range(-1, 1), rng.randf_range(-1, 1), rng.randf_range(-1, 1))
	# One that misses still passes in sight of the windshield.
	var target := around * _our_size * 0.3 if hits \
			else around.normalized() * (_our_size.z * 0.5 + rng.randf_range(8.0, 30.0))
	var bolt := _shoot(false, attacker, target)
	if hits:
		bolt.strikes_in = attacker.distance_to(target) / float(settings.bolt_m_s)
	fired.emit(false)


func _we_fire(delta: float) -> void:
	_our_wait = maxf(_our_wait - delta, 0.0)
	if _our_wait > 0.0 or not turret_works():
		return
	var direction: Vector3
	if at_turret:
		if not trigger:
			return
		direction = -aim().z
		_our_wait = float(settings.player.interval_s)
	else:
		if not _crew_gunner:
			return
		var spread := deg_to_rad(float(settings.crew.spread_deg))
		var wanted := lead().normalized()
		var right := wanted.cross(Vector3.UP).normalized()
		direction = wanted.rotated(right, rng.randfn(0.0, spread)).rotated(Vector3.UP, rng.randfn(0.0, spread))
		_our_wait = float(settings.crew.interval_s) * rng.randf_range(0.7, 1.3)
	_barrel = -_barrel
	var basis := Basis.looking_at(direction, Vector3.UP if absf(direction.y) < 0.99 else Vector3.BACK)
	var muzzle := basis * Vector3(1.6 * _barrel, -1.1, -2.0)
	_shoot(true, muzzle, direction * maxf(attacker.length(), 100.0))
	fired.emit(true)


func _shoot(ours: bool, from: Vector3, target: Vector3) -> Bolt:
	var bolt := Bolt.new()
	bolt.ours = ours
	bolt.at = from
	bolt.velocity = (target - from).normalized() * float(settings.bolt_m_s)
	bolt.life = from.distance_to(target) / float(settings.bolt_m_s) + 1.0
	bolts.append(bolt)
	return bolt


## Moves the bolts; `before` is where the attacker was at the start of the step.
func _fly(before: Vector3, delta: float) -> void:
	var reach := _their_size.z * 0.4 + float(settings.tolerance_m)
	for bolt: Bolt in bolts.duplicate():
		var gone := false
		if bolt.ours:
			# The nearest they come to each other during the step.
			var apart := before - bolt.at
			var closing := (attacker - before) - bolt.velocity * delta
			var share := clampf(-apart.dot(closing) / maxf(closing.length_squared(), 0.0001), 0.0, 1.0)
			if fighting() and (apart + closing * share).length() <= reach:
				gone = true
				_strike_attacker(before + (attacker - before) * share)
		elif bolt.strikes_in >= 0.0:
			bolt.strikes_in -= delta
			if bolt.strikes_in < 0.0:
				gone = true
				if fighting():
					_strike_us(bolt.at + bolt.velocity * (delta + bolt.strikes_in))
		bolt.at += bolt.velocity * delta
		bolt.life -= delta
		if gone or bolt.life <= 0.0:
			bolts.erase(bolt)


func _strike_attacker(at: Vector3) -> void:
	var dealt := float((settings.player if at_turret else settings.crew).damage)
	their_hull = maxf(their_hull - dealt, 0.0)
	_taken_since += dealt
	struck.emit(false, at)
	if their_hull <= 0.0:
		_end(REPELLED)
	elif _taken_since >= float(settings.break_off_damage):
		_taken_since = 0.0
		_broken_off = float(settings.break_off_s)


func _strike_us(at: Vector3) -> void:
	our_hull = maxf(our_hull - float(settings.attacker.damage), 0.0)
	struck.emit(true, at)
	if our_hull <= 0.0:
		_end(DEFEATED)


func _end(ending: String) -> void:
	var damaged := PackedStringArray()
	if ending == DEFEATED:
		damaged.append("propulsion")
	if our_hull < float(settings.turret_below):
		damaged.append("turret")
	if our_hull < float(settings.radar_below):
		damaged.append("radar")
	_leave(ending)
	resolved.emit(ending, damaged)


func _leave(ending: String) -> void:
	_outcome = ending
	_since_outcome = 0.001
	trigger = false
