extends RefCounted
## The gestures of a crew member at its place and its breaks in the room
## (specs/noyau/marche-de-l-equipage.md, 3.10, 3.11): it works facing the nearest furniture, after a
## while walks to another place or takes a break, then comes back. Display only; the draws come
## from a generator of its own, seeded by its handle.

## The poses drawn by the avatar: working hands, then the kinds of break of the settings.
const BUSY := "busy"
const TALK := "talk"

## The place of its task, the other places it may walk to and free floor points near its place.
var home := Vector2.ZERO
var spots: Array = []
var floor_points: Array = []
var settings: Dictionary
var activity := ""
var room := ""
var away := false
## The pose and the way it faces when it stands where it was sent.
var pose := ""
var facing := Vector2.ZERO
## The crew member it walked to talk with, by name, until it comes back.
var partner := ""
var _face: Callable
var _rng := RandomNumberGenerator.new()
var _left := 0.0
var _listening := 0.0
var _listen_facing := Vector2.ZERO


## `face` gives the way to the furniture nearest a point, or zero.
func _init(handle: int, at: Vector2, others: Array, near: Array, stroll: Dictionary, face: Callable,
		current_activity := "", current_room := "") -> void:
	_rng.seed = handle
	home = at
	spots = others
	floor_points = near
	settings = stroll
	activity = current_activity
	room = current_room
	_face = face
	_left = _draw(settings.every)
	if not spots.is_empty():
		pose = _activity_pose()
		facing = face.call(at)


## Counts the time spent standing, then sends `walker` to another place, to a break or back home.
## `neighbours` are the positions, by name, of the crew members standing still in the same room.
func advance(delta: float, walker, neighbours: Dictionary) -> void:
	if spots.is_empty() or walker.walking():
		return
	if _listening > 0.0:
		_listening -= delta
		return
	_left -= delta
	if _left > 0.0:
		return
	partner = ""
	if away:
		_send(walker, home, _activity_pose(), _face.call(home))
		_left = _draw(settings.every)
		away = false
		return
	away = true
	if _rng.randf() < float(settings.break_chance) and _take_break(walker, neighbours):
		return
	var free := spots.filter(func(at: Vector2) -> bool: return _clear_of(at, neighbours))
	if free.is_empty():
		free = spots
	var spot: Vector2 = free[_rng.randi() % free.size()]
	_send(walker, spot, BUSY, _face.call(spot))
	_left = _draw(settings.pause)


## Turns to the talker standing at `from`, itself standing at `at`, in the talk pose, for
## `seconds` (3.11).
func listen(from: Vector2, at: Vector2, seconds: float) -> void:
	_listening = maxf(_listening, seconds)
	_listen_facing = (from - at).normalized()


## The pose shown now: the talk pose while it listens.
func shown_pose() -> String:
	return TALK if _listening > 0.0 else pose


func shown_facing() -> Vector2:
	return _listen_facing if _listening > 0.0 else facing


## The time left before its next move.
func time_left() -> float:
	return _left


func _take_break(walker, neighbours: Dictionary) -> bool:
	var kinds: Array = settings.breaks.keys()
	if room not in settings.get("rest_rooms", []):
		kinds = kinds.filter(func(kind: String) -> bool:
			return kind not in settings.get("rest_breaks", []))
	if kinds.is_empty():
		return false
	kinds.sort()
	var kind: String = kinds[_rng.randi() % kinds.size()]
	if kind == TALK:
		var nearest := ""
		for name: String in neighbours:
			if nearest.is_empty() or walker.position_m.distance_to(neighbours[name]) < walker.position_m.distance_to(neighbours[nearest]):
				nearest = name
		if nearest.is_empty():
			return false
		var other: Vector2 = neighbours[nearest]
		var towards: Vector2 = walker.position_m - other
		if towards == Vector2.ZERO:
			towards = Vector2.RIGHT
		var at: Vector2 = other + towards.normalized() * float(settings.talk_distance)
		_send(walker, at, TALK, (other - at).normalized())
		partner = nearest
	else:
		if floor_points.is_empty():
			return false
		var at: Vector2 = floor_points[_rng.randi() % floor_points.size()]
		_send(walker, at, kind, (at - home).normalized())
	_left = _draw(settings.breaks[kind])
	return true


func _send(walker, at: Vector2, shown: String, way: Vector2) -> void:
	walker.go_to(at)
	pose = shown
	facing = way


func _activity_pose() -> String:
	if activity in settings.get("rest_activities", []) \
			and room not in settings.get("rest_rooms", []):
		return BUSY
	var choices: Array = settings.get("activity_poses", {}).get(activity, [BUSY])
	return str(choices[_rng.randi() % choices.size()]) if not choices.is_empty() else BUSY


func _clear_of(at: Vector2, neighbours: Dictionary) -> bool:
	for name: String in neighbours:
		if at.distance_to(neighbours[name]) < float(settings.talk_distance):
			return false
	return true


func _draw(bounds: Array) -> float:
	return _rng.randf_range(float(bounds[0]), float(bounds[1]))
