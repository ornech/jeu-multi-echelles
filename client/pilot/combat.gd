extends Node
## The fight between our vessel and the one that attacks it, computed here and nowhere else: the
## kernel says that an attack runs and until when, this node plays it and announces how it ended.
## Frame: the eye of the player at the origin, our nose towards -Z, in metres. No display.
## With several players aboard, the captain's game leads the fight and tells it to the others; a
## gunner's game computes its own shots and tells the hits. Without word from the captain's game,
## the others lead.

const Hull := preload("res://pilot/hull.gd")
const TurretStops := preload("res://pilot/turret_stops.gd")
const SETTINGS := "res://data/combat.json"

## The outcomes the kernel knows.
const REPELLED := "repelled"
const ESCAPED := "escaped"
const SURRENDERED := "surrendered"
const DEFEATED := "defeated"

signal began
## The attacker, seen coming, is now in range.
signal reached
signal fired(ours: bool)
signal struck(ours: bool, at: Vector3)
## A torpedo leaves the vessel; `from_here` when this game launched it.
signal launched(from_here: bool)
## A torpedo has struck the attacker.
signal blown(at: Vector3)
signal resolved(outcome: String, damaged: PackedStringArray)
## The fight is over for those aboard, whichever game led it.
signal concluded(outcome: String)
## Something the games of the other players aboard have to know.
signal told(payload: Dictionary)
## A system fails under the hits, during the fight.
signal failed(system: String)
## The crew has put every system back in order.
signal repaired
## The server has drawn the consequences of an attack: bounty, wounded, goods lost.
signal settled(aftermath: Dictionary)

## A bolt in flight.
class Bolt:
	var ours: bool
	var at: Vector3
	var velocity: Vector3
	var life: float
	## Metres covered since it was fired.
	var flown := 0.0
	## Seconds before it strikes our hull; below 0 for one that misses.
	var strikes_in := -1.0
	## Fired in the game of another player, which alone draws the consequences.
	var elsewhere := false
	## One that steers towards the attacker as long as the turret holds the lock.
	var torpedo := false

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
## Real seconds before the attacker, seen from far away, comes in range.
var contact_s := 0.0
## Real seconds the navy leaves before it opens fire, or pirates taken by surprise need to; an
## attacker of another kind gives none.
var warning_s := 0.0
## Whether the player sits at the turret, and whether they hold the trigger.
var at_turret := false
var trigger := false
## Whether another player commands the vessel, whose game leads the fight.
var following := false
## The class of our vessel, as last received.
var our_class := ""
## What the parts of our vessel add to the blows and to the rate of its cannon, in percent, and the
## torpedoes left aboard.
var cannon_power := 0.0
var cannon_rate := 0.0
var torpedoes := 0
## The weapon is locked while the vessel is at its berth.
var moored := false
## Where the turret points, in radians: yaw to the right of the nose, pitch upwards; then where the
## gunner wants it, which it follows at the speed of its motors.
var yaw := 0.0
var pitch := 0.0
var wanted_yaw := 0.0
var wanted_pitch := 0.0
## Whether the turret is asked to follow by itself the target designated, and how far the lock is
## acquired, from 0 to 1.
var tracking := false
var lock := 0.0
## The barrel that fired last, 1 on the right and -1 on the left, and its recoil, from 1 to 0.
var barrel := 1.0
var recoil := 0.0
## The systems of our vessel out of order, as last received, and the real seconds before the crew
## has them repaired.
var damage: Dictionary = {}
var repaired_in_s := 0.0
## Whether our radar only listens.
var passive := false
## The State that summons us to switch the transponder on, empty without one, and the real seconds
## it leaves; then what it fined us, {state, due, paid, decimals}.
var summoned_by := ""
var summons_s := 0.0
var fined: Dictionary = {}
## What the customs found aboard last, {ended_ms, state, seized, fine, closed_until_ms}, as long as
## it is told.
var inspection: Dictionary = {}

## The target designated on the radar: its identifier, where it is, whether it is the attacker.
var _designated: Dictionary = {}
var _our_size := Vector3(8, 8, 16)
var _their_size := Vector3(9, 14, 18)
var _crew_gunner := false
var _armed := true
var _outcome := ""
## The end of the last attack already told, in world time; unknown before the first message.
var _settled_ms := -1.0
## Seconds since the attacker came in range.
var _elapsed := 0.0
## Real seconds from its detection to its coming in range.
var _approach_s := 0.0
var _time_rate := 1.0
var _since_outcome := 0.0
var _phases := Vector4.ZERO
var _away := 0.0
var _broken_off := 0.0
var _taken_since := 0.0
## Whether we have struck the navy, which then no longer waits.
var _provoked := false
var _their_wait := 0.0
var _our_wait := 0.0
var _torpedo_wait := 0.0
## Seconds since the leading game told the fight, and since another player last held the turret.
var _leader_silence := INF
var _gunner_silence := INF
var _telling_in := 0.0

static var _shared_settings := {}


func _init() -> void:
	settings = _read_settings().duplicate(true)
	rng.randomize()


## An `aboard` message; its attack goes on being ignored once we have announced its outcome.
## `time_rate` world seconds pass each real second.
func take(message: Dictionary, time_rate: float) -> void:
	var state: Dictionary = message.get("interception", {})
	var world_ms := float(message.get("world_time_ms", 0))
	var world_ms_per_s := maxf(time_rate, 0.001) * 1000.0
	# Leaving the vessel hides its damage without repairing it.
	var mended := not damage.is_empty() and world_ms >= float(damage.repaired_ms)
	damage = state.get("damage", {})
	if mended and damage.is_empty():
		repaired.emit()
	passive = state.get("passive", false)
	var summons: Dictionary = state.get("summons", {})
	summoned_by = str(summons.get("state", ""))
	summons_s = maxf((float(summons.get("until_ms", world_ms)) - world_ms) / world_ms_per_s, 0.0)
	fined = state.get("fined", {})
	inspection = state.get("inspection", {})
	_take_aftermath(state.get("aftermath", {}))
	repaired_in_s = maxf((float(damage.get("repaired_ms", world_ms)) - world_ms) / world_ms_per_s, 0.0)
	our_class = str(message.get("vessel_class", ""))
	_armed = Hull.armed(our_class)
	_our_size = Hull.dimensions(our_class)
	var armament: Dictionary = message.get("armament", {})
	cannon_power = float(armament.get("cannon_power", 0))
	cannon_rate = float(armament.get("cannon_rate", 0))
	torpedoes = int(armament.get("torpedoes", 0))
	# The crew received leaves the player out.
	_crew_gunner = message.get("crew", []).any(
			func(member: Dictionary) -> bool: return int(member.get("hp", 1)) > 0)
	var received: Dictionary = state.get("attack", {})
	if received.is_empty():
		# Someone else aboard ended it, or the kernel did.
		if fighting():
			_ended_by_kernel(state.get("aftermath", {}))
		elif not showing():
			attack = {}
		return
	var anew: bool = received.get("since_ms") != attack.get("since_ms")
	if anew:
		_begin(received)
	attack = received
	left_s = (float(received.until_ms) - world_ms) / world_ms_per_s
	_time_rate = maxf(time_rate, 0.001)
	var since_ms := float(received.since_ms)
	var contact_ms := float(received.get("contact_ms", since_ms))
	_approach_s = (contact_ms - since_ms) / world_ms_per_s
	var ahead_s := (contact_ms - world_ms) / world_ms_per_s
	# Once in range it stays so, whatever the clock of the messages says.
	if anew or contact_s > 0.0:
		var was_coming := contact_s > 0.0 and not anew
		contact_s = maxf(ahead_s, 0.0)
		if was_coming and contact_s <= 0.0:
			_come_in_range()
	var navy: Dictionary = received.get("navy", {})
	var fires_ms := float(navy.get("fires_ms", received.get("fires_ms", world_ms)))
	warning_s = maxf((fires_ms - world_ms) / world_ms_per_s, 0.0)
	if anew:
		attacker = _path()
		began.emit()


## The attack is over without our word: the vessel jumped away, or someone else aboard ended it.
func _ended_by_kernel(aftermath: Dictionary) -> void:
	var ending := str(aftermath.get("outcome", "")) \
			if float(aftermath.get("ended_ms", -1)) >= float(attack.since_ms) else ""
	_leave(ending)
	if ending != "":
		concluded.emit(ending)


## Tells the end of an attack once. One that ended before the connection is not told again.
func _take_aftermath(aftermath: Dictionary) -> void:
	var ended_ms := float(aftermath.get("ended_ms", 0))
	if _settled_ms >= 0.0 and ended_ms > _settled_ms:
		settled.emit(aftermath)
	_settled_ms = maxf(_settled_ms, ended_ms)


func _begin(received: Dictionary) -> void:
	_their_size = Hull.dimensions(str(received.get("vessel_class", "")))
	_outcome = ""
	_elapsed = 0.0
	_since_outcome = 0.0
	_away = 0.0
	_broken_off = 0.0
	_taken_since = 0.0
	_provoked = false
	our_hull = 100.0
	their_hull = 100.0
	_leader_silence = 0.0
	_their_wait = float(settings.arrival_s)
	if joined(received):
		# We came to them: they are near already, and shoot as soon as they are ready.
		_elapsed = float(settings.arrival_s)
		_their_wait = 0.0
	_our_wait = 0.0
	contact_s = 0.0
	_phases = Vector4(rng.randf(), rng.randf(), rng.randf(), rng.randf()) * TAU
	bolts.clear()
	attacker = _path()
	attacker_velocity = Vector3.ZERO


## Whether the fight runs, its outcome still open.
func fighting() -> bool:
	return not attack.is_empty() and _outcome == "" and _since_outcome <= 0.0


## Whether we came to the pirates, instead of the reverse.
static func joined(received: Dictionary) -> bool:
	return received.has("fires_ms")


## Whether the attacker is still on its way, out of range.
func approaching() -> bool:
	return fighting() and contact_s > 0.0


func _come_in_range() -> void:
	contact_s = 0.0
	attacker_velocity = Vector3.ZERO
	reached.emit()


## The speed the attacker comes closer at, in metres per second of the world while it is on its way:
## its approach follows the time of the world, the fight that of the player.
func closing_m_s() -> float:
	return -attacker_velocity.dot(attacker.normalized()) / (_time_rate if approaching() else 1.0)


## The State whose navy stops the vessel, empty for pirates.
func navy() -> String:
	return str(attack.get("navy", {}).get("state", ""))


## Whether that navy only wants to look into the holds.
func customs() -> bool:
	return attack.get("navy", {}).get("customs", false)


## Whether the attacker still holds its fire: the navy until it is fired at, pirates taken by
## surprise until they have recovered.
func warned() -> bool:
	return warning_s > 0.0 and (navy() == "" or not _provoked)


## The key of a text of the fight, which the navy and the customs word in their own way.
func wording(key: String) -> String:
	return "client.combat." + ("customs." if customs() else "navy." if navy() != "" else "") + key


## Whether the attacker is in sight: during the fight and while it leaves.
func showing() -> bool:
	return not attack.is_empty() and _since_outcome < float(settings.leave_s)


## How the fight ended while the attacker leaves, empty when it is not known here.
func outcome() -> String:
	return _outcome


func their_size() -> Vector3:
	return _their_size


## The middle of our hull seen from the turret, whose eye stands above the deck.
func hull_from_turret() -> Vector3:
	return -Hull.mount(our_class) - Vector3(0, eye_m(), 0)


## How high the eye of our gunner is over the foot of the turret, lower on a small craft, whose hull
## would else be out of sight.
func eye_m() -> float:
	return minf(settings.player.eye_m, _our_size.y * 0.5)


func turret_works() -> bool:
	return _works("turret", float(settings.turret_below))


func radar_works() -> bool:
	return _works("radar", float(settings.radar_below))


## Whether this game decides what happens in the fight.
func leads() -> bool:
	return not following or _leader_silence > float(settings.relay.silence_s)


## Tells the other games where the fight stands: its state from the game that leads it, the
## presence of the gunner from another.
func _tell(delta: float) -> void:
	_telling_in -= delta
	if _telling_in > 0.0 or not fighting():
		return
	_telling_in = float(settings.relay.interval_s)
	if leads():
		told.emit({"what": "state", "at": _listed(attacker), "velocity": _listed(attacker_velocity),
				"our_hull": our_hull, "their_hull": their_hull})
	elif at_turret:
		told.emit({"what": "gunner"})


## What the game of another player aboard tells.
func hear(payload: Dictionary) -> void:
	match str(payload.get("what", "")):
		"state":
			if not following or not fighting():
				return
			_leader_silence = 0.0
			attacker = _vector(payload.get("at"))
			attacker_velocity = _vector(payload.get("velocity"))
			their_hull = float(payload.get("their_hull", their_hull))
			_lower_hull(float(payload.get("our_hull", our_hull)))
		"gunner":
			_gunner_silence = 0.0
		"bolt":
			var bolt := Bolt.new()
			bolt.ours = bool(payload.get("ours", false))
			bolt.at = _vector(payload.get("at"))
			bolt.velocity = _vector(payload.get("velocity"))
			bolt.life = float(payload.get("life", 0.0))
			bolt.strikes_in = float(payload.get("strikes_in", -1.0))
			bolt.elsewhere = true
			bolt.torpedo = bool(payload.get("torpedo", false))
			bolts.append(bolt)
			if bolt.ours:
				_gunner_silence = 0.0
			if bolt.torpedo:
				launched.emit(false)
			else:
				fired.emit(bolt.ours)
		"hit":
			if fighting() and leads():
				_damage_attacker(_blow(settings.player, bool(payload.get("torpedo", false))))
		"end":
			if following and fighting():
				_leave(str(payload.get("outcome", "")))
				concluded.emit(_outcome)


func _listed(vector: Vector3) -> Array:
	return [snappedf(vector.x, 0.01), snappedf(vector.y, 0.01), snappedf(vector.z, 0.01)]


func _vector(listed: Variant) -> Vector3:
	return Vector3(listed[0], listed[1], listed[2]) if listed is Array and listed.size() == 3 \
			else Vector3.ZERO


## The hull counts during an attack only: afterwards the damage received tells what is broken, and
## its end that the crew has repaired it.
func _works(system: String, below: float) -> bool:
	return not damage.get(system, false) and (not showing() or our_hull >= below)


## Whether the trigger has an effect.
func can_fire() -> bool:
	return _armed and turret_works() and not moored


## Gives the cargo up, oneself to the navy, or lets the customs aboard.
func surrender() -> void:
	if fighting():
		_end(SURRENDERED)


## The target selected on the radar, empty when there is none: the lock starts again on another one
## and is lost without any.
func designate(target: Dictionary) -> void:
	if target.get("id", "") != _designated.get("id", ""):
		lock = 0.0
	_designated = target
	if target.is_empty():
		release()


## Locks the target designated, or releases it.
func toggle_lock() -> void:
	if tracking or _designated.is_empty() or not turret_works():
		release()
	else:
		tracking = true


## Gives the turret back to the hand, still where it points.
func release() -> void:
	if tracking:
		wanted_yaw = yaw
		wanted_pitch = pitch
	tracking = false
	lock = 0.0


func locked() -> bool:
	return tracking and lock >= 1.0


## Whether a torpedo would leave now: one aboard, ready, and the lock held on the attacker in range.
func can_launch() -> bool:
	return at_turret and can_fire() and torpedoes > 0 and _torpedo_wait <= 0.0 and fighting() \
			and not approaching() and locked() and bool(_designated.get("hostile", false)) \
			and attacker.length() <= float(settings.torpedo.range_m)


## Launches a torpedo on the attacker locked.
func launch() -> void:
	if not can_launch():
		return
	torpedoes -= 1
	_torpedo_wait = float(settings.torpedo.interval_s)
	var from := aim() * muzzle(0.0)
	var torpedo := _shoot(true, from, from - aim().z)
	torpedo.torpedo = true
	torpedo.velocity = -aim().z * float(settings.torpedo.speed_m_s)
	torpedo.life = float(settings.torpedo.range_m) / float(settings.torpedo.speed_m_s)
	launched.emit(true)
	_tell_bolt(torpedo)


## A torpedo turns towards the point where it meets the attacker, while the gunner holds the lock;
## the game of another player shows it held. It goes on straight ahead otherwise.
func _steer(torpedo: Bolt, delta: float) -> void:
	if not fighting() or not torpedo.elsewhere and not locked():
		return
	var speed := torpedo.velocity.length()
	var to := attacker + attacker_velocity * (attacker - torpedo.at).length() / speed - torpedo.at
	var off := torpedo.velocity.angle_to(to)
	if off < 0.0001:
		return
	var most := deg_to_rad(float(settings.torpedo.turn_deg_s)) * delta
	torpedo.velocity = torpedo.velocity.normalized() \
			.slerp(to.normalized(), minf(most / off, 1.0)).normalized() * speed


## The turret turns by itself towards the target designated, at the full speed of its motors.
func _track(delta: float) -> void:
	if not turret_works():
		release()
		return
	var to: Vector3 = lead() if _designated.get("hostile", false) else _designated.at
	wanted_yaw = atan2(to.x, -to.z)
	wanted_pitch = clampf(atan2(to.y, Vector2(to.x, to.z).length()), lowest_pitch(wanted_yaw),
			highest_pitch())
	var rates: Array = settings.player.traverse_deg_s
	yaw = wrapf(yaw + clampf(angle_difference(yaw, wanted_yaw), -deg_to_rad(rates[0]) * delta,
			deg_to_rad(rates[0]) * delta), -PI, PI)
	pitch = maxf(move_toward(pitch, wanted_pitch, deg_to_rad(rates[1]) * delta), lowest_pitch(yaw))
	if (-aim().z).angle_to(to) <= deg_to_rad(float(settings.lock.within_deg)):
		lock = minf(lock + delta / float(lock_grade(cannon_rate).acquire_s), 1.0)
	else:
		lock = 0.0


## Asks the turret to turn, by a movement of the mouse in pixels. The order never runs far ahead of
## the turret, which would go on turning long after the hand has stopped. A lock ignores the hand.
func turn(moved: Vector2) -> void:
	if tracking:
		return
	var step := deg_to_rad(float(settings.player.turn_deg_per_px))
	var ahead := deg_to_rad(float(settings.player.ahead_deg))
	wanted_yaw = wrapf(yaw + clampf(angle_difference(yaw, wanted_yaw) + moved.x * step, -ahead, ahead),
			-PI, PI)
	wanted_pitch = clampf(clampf(wanted_pitch - moved.y * step, pitch - ahead, pitch + ahead),
			lowest_pitch(wanted_yaw), highest_pitch())


## The motors bring the turret to the wanted aim, slowing down as it gets there.
func _traverse(delta: float) -> void:
	if not turret_works():
		return
	var share := minf(float(settings.player.follow_per_s) * delta, 1.0)
	var rates: Array = settings.player.traverse_deg_s
	var most := Vector2(deg_to_rad(rates[0]), deg_to_rad(rates[1])) * delta
	yaw = wrapf(yaw + clampf(angle_difference(yaw, wanted_yaw) * share, -most.x, most.x), -PI, PI)
	pitch = maxf(pitch + clampf((wanted_pitch - pitch) * share, -most.y, most.y), lowest_pitch(yaw))


## How low the guns may point towards `bearing` without entering our own hull.
func lowest_pitch(bearing: float) -> float:
	if not _armed:
		return deg_to_rad(settings.player.pitch_deg[0])
	return TurretStops.at(TurretStops.around(our_class, eye_m(), settings.player), bearing)


func highest_pitch() -> float:
	return deg_to_rad(settings.player.pitch_deg[1])


## The turret in the frame of the vessel.
func aim() -> Basis:
	return Basis(Vector3.UP, -yaw) * Basis(Vector3.RIGHT, pitch)


## Where to shoot for a bolt fired now to meet the attacker.
func lead() -> Vector3:
	if approaching():
		return attacker
	var time := attacker.length() / float(settings.bolt_m_s)
	return attacker + attacker_velocity * time


func _process(delta: float) -> void:
	step(delta)


func step(delta: float) -> void:
	repaired_in_s = maxf(repaired_in_s - delta, 0.0)
	summons_s = maxf(summons_s - delta, 0.0)
	if delta <= 0.0:
		return
	recoil = maxf(recoil - delta / float(settings.player.recoil_s), 0.0)
	_leader_silence += delta
	_gunner_silence += delta
	if tracking:
		_track(delta)
	else:
		_traverse(delta)
	var before := attacker
	if showing():
		_move_attacker(delta)
	_fly(before, delta)
	if fighting():
		left_s -= delta
		if contact_s > 0.0:
			contact_s -= delta
			if contact_s <= 0.0:
				_come_in_range()
		warning_s = maxf(warning_s - delta, 0.0)
		if leads():
			if left_s <= 0.0:
				_end(ESCAPED)
			else:
				_attacker_fires(delta)
	_we_fire(delta)
	_tell(delta)


func _move_attacker(delta: float) -> void:
	if not approaching():
		_elapsed += delta
	_broken_off = maxf(_broken_off - delta, 0.0)
	_away = move_toward(_away, 1.0 if _broken_off > 0.0 else 0.0, delta * 0.7)
	if not fighting():
		_since_outcome += delta
	if not leads():
		attacker += attacker_velocity * delta
		return
	var before := attacker
	attacker = _path()
	attacker_velocity = attacker_velocity.lerp((attacker - before) / delta, minf(delta * 8.0, 1.0))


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
	if approaching() and _approach_s > 0.0:
		var share := minf(contact_s / _approach_s, 1.0)
		distance += float(settings.detected_km) * 1000.0 * share * share
	return distance * Vector3(sin(side) * cos(height), sin(height), -cos(side) * cos(height))


## Of a bolt of the attacker: a short vessel is missed more often, a long one no less than a limit.
func hit_chance() -> float:
	return minf(float(settings.attacker.hit_chance) * _our_size.z
			/ float(settings.attacker.reference_m), float(settings.attacker.chance_max))


func _attacker_fires(delta: float) -> void:
	if approaching():
		return
	_their_wait -= delta
	if _their_wait > 0.0 or _broken_off > 0.0 or warned():
		return
	_their_wait = float(settings.attacker.interval_s) * rng.randf_range(0.7, 1.3)
	var hits := rng.randf() < hit_chance()
	var around := Vector3(rng.randf_range(-1, 1), rng.randf_range(-1, 1), rng.randf_range(-1, 1))
	# One that misses still passes in sight of the windshield.
	var target := around * _our_size * 0.3 if hits \
			else around.normalized() * (_our_size.z * 0.5 + rng.randf_range(8.0, 30.0))
	if hits and at_turret and _armed:
		target = hull_from_turret() + Hull.on_deck(our_class, around.x * _our_size.x * 0.22,
				around.z * _our_size.z * 0.42)
	var bolt := _shoot(false, attacker, target)
	if hits:
		bolt.strikes_in = attacker.distance_to(target) / float(settings.bolt_m_s)
	fired.emit(false)
	_tell_bolt(bolt)


## The player shoots whenever they hold the trigger, the crew at an attacker only: at the navy, it
## waits for the player to have chosen the fight.
func _we_fire(delta: float) -> void:
	_our_wait = maxf(_our_wait - delta, 0.0)
	_torpedo_wait = maxf(_torpedo_wait - delta, 0.0)
	if _our_wait > 0.0 or not can_fire():
		return
	var wanted: Vector3
	var spread: float
	if at_turret:
		if not trigger:
			return
		wanted = -aim().z
		spread = float((lock_grade(cannon_rate) if tracking else settings.player).spread_deg)
		_our_wait = float(settings.player.interval_s) / _rate()
	else:
		if not _crew_gunner or not fighting() or not leads() or navy() != "" and not _provoked \
				or _gunner_silence < float(settings.relay.silence_s) \
				or _elapsed < float(settings.arrival_s) * 0.8:
			return
		wanted = lead().normalized()
		spread = float(settings.crew.spread_deg)
		_our_wait = float(settings.crew.interval_s) * rng.randf_range(0.7, 1.3) / _rate()
	var right := wanted.cross(Vector3.UP).normalized()
	var direction := wanted.rotated(right, rng.randfn(0.0, deg_to_rad(spread))) \
			.rotated(Vector3.UP, rng.randfn(0.0, deg_to_rad(spread)))
	barrel = -barrel
	recoil = 1.0
	# Both barrels converge on the attacker, or at their usual distance when there is none.
	var converge := maxf(attacker.length(), 100.0) if showing() else float(settings.converge_m)
	var bolt := _shoot(true, Basis.looking_at(direction) * muzzle(barrel), direction * converge)
	bolt.life = float(settings.range_m) / float(settings.bolt_m_s)
	fired.emit(true)
	_tell_bolt(bolt)


## How fast and how precisely a cannon of this rate holds its target.
static func lock_grade(rate: float) -> Dictionary:
	var reached := {}
	for grade: Dictionary in _read_settings().lock.grades:
		if rate >= float(grade.rate):
			reached = grade
	return reached


static func _read_settings() -> Dictionary:
	if _shared_settings.is_empty():
		_shared_settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	return _shared_settings


## How many times faster than the first one our cannon fires.
func _rate() -> float:
	return 1.0 + cannon_rate / 100.0


func _tell_bolt(bolt: Bolt) -> void:
	told.emit({"what": "bolt", "ours": bolt.ours, "at": _listed(bolt.at),
			"velocity": _listed(bolt.velocity), "life": bolt.life, "strikes_in": bolt.strikes_in,
			"torpedo": bolt.torpedo})


## The mouth of the barrel on that side, in the frame of the turret.
func muzzle(side: float) -> Vector3:
	var at: Array = settings.player.muzzle_m
	return Vector3(at[0] * side, at[1], at[2])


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
		if bolt.torpedo:
			_steer(bolt, delta)
		if bolt.ours:
			# The nearest they come to each other during the step.
			var apart := before - bolt.at
			var closing := (attacker - before) - bolt.velocity * delta
			var share := clampf(-apart.dot(closing) / maxf(closing.length_squared(), 0.0001), 0.0, 1.0)
			if fighting() and (apart + closing * share).length() <= reach:
				gone = true
				_strike_attacker(before + (attacker - before) * share, bolt)
		elif bolt.strikes_in >= 0.0:
			bolt.strikes_in -= delta
			if bolt.strikes_in < 0.0:
				gone = true
				if fighting():
					_strike_us(bolt.at + bolt.velocity * (delta + bolt.strikes_in))
		bolt.at += bolt.velocity * delta
		bolt.flown += bolt.velocity.length() * delta
		bolt.life -= delta
		if gone or bolt.life <= 0.0:
			bolts.erase(bolt)


func _strike_attacker(at: Vector3, bolt: Bolt) -> void:
	struck.emit(false, at)
	if bolt.torpedo:
		blown.emit(at)
	if bolt.elsewhere:
		return
	if leads():
		_damage_attacker(_blow(settings.player if at_turret else settings.crew, bolt.torpedo))
	else:
		told.emit({"what": "hit", "torpedo": bolt.torpedo})


## What a hit takes off the hull of the attacker: a bolt of `gunner`, or a torpedo.
func _blow(gunner: Dictionary, torpedo: bool) -> float:
	if torpedo:
		return float(settings.torpedo.damage)
	return float(gunner.damage) * (100.0 + cannon_power) / 100.0


func _damage_attacker(dealt: float) -> void:
	their_hull = maxf(their_hull - dealt, 0.0)
	_taken_since += dealt
	_provoked = true
	if their_hull <= 0.0:
		_end(REPELLED)
	elif _taken_since >= float(settings.break_off_damage):
		_taken_since = 0.0
		_broken_off = float(settings.break_off_s)


func _strike_us(at: Vector3) -> void:
	struck.emit(true, at)
	if not leads():
		return
	_lower_hull(maxf(our_hull - float(settings.attacker.damage)
			* (100.0 - float(attack.get("armor", 0))) / 100.0, 0.0))
	if our_hull <= 0.0:
		_end(DEFEATED)


## Brings our hull to `left` and tells the systems which fail there.
func _lower_hull(left: float) -> void:
	var worked := {"turret": _armed and turret_works(), "radar": radar_works()}
	our_hull = left
	for system: String in worked:
		if worked[system] and not _works(system, float(settings[system + "_below"])):
			failed.emit(system)


func _end(ending: String) -> void:
	var damaged := PackedStringArray()
	if ending == DEFEATED:
		damaged.append("propulsion")
	if _armed and our_hull < float(settings.turret_below):
		damaged.append("turret")
	if our_hull < float(settings.radar_below):
		damaged.append("radar")
	_leave(ending)
	told.emit({"what": "end", "outcome": ending})
	concluded.emit(ending)
	resolved.emit(ending, damaged)


func _leave(ending: String) -> void:
	_outcome = ending
	_since_outcome = 0.001
	trigger = false
