extends Node2D
## Local presentation of anonymous hall passers. The server owns deaths and the shot history.

signal counter_requested(slot: int, room: String)

const Avatar := preload("res://deck/avatar.gd")
const PathSearch := preload("res://deck/path_search.gd")
const ShotResponse := preload("res://deck/shot_response.gd")
const PX := 96.0
const SPEED := 2.8
const TARGET_RADIUS := 0.25

@export var walking_speed := 1.35
@export var pause_seconds := 1.2

var _plan
var _grid
var _map_transform := Transform2D.IDENTITY
var _layout: Dictionary
var _people := {}
var _last_shot_tick := -1
var _session_contact_floor := -1
var _player_knocked_out := false
var _restored := {}
var _search: PathSearch
var _request_serial := 0
var _contact_tick := 0
var _player_position := Vector2.ZERO
var _player_room := ""
var _route_style: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/port_people.json"))


func configure(plan, grid, layout: Dictionary, map_transform := Transform2D.IDENTITY) -> void:
	if _search != null:
		_search.cancel()
	_plan = plan
	_grid = grid
	_layout = layout.duplicate(true)
	_map_transform = map_transform
	_search = PathSearch.new(plan, float(grid.cell))


func _exit_tree() -> void:
	if _search != null:
		_search.cancel()


func paths_pending() -> bool:
	return _search != null and not _search.idle()


## Workers retain immutable navigation copies; replace them after furniture changes.
func refresh_navigation() -> void:
	if _search != null:
		_search.cancel()
	_search = PathSearch.new(_plan, float(_grid.cell))
	for slot: int in _people:
		var person: Dictionary = _people[slot]
		var goals: Array = person.get("goals", []).duplicate()
		if goals.is_empty() and not person.path.is_empty():
			goals.append(person.path[person.path.size() - 1])
		person.pending = false
		person.path = PackedVector2Array()
		if person.alive and not goals.is_empty():
			_request_path(slot, person, goals, bool(person.fleeing))


func snapshot() -> Dictionary:
	var people := {}
	for slot: int in _people:
		var person: Dictionary = _people[slot]
		people[slot] = {"position": (person.avatar as Avatar).position,
			"path": person.path, "fleeing": person.fleeing,
			"leg": person.leg, "pause": person.pause, "room": person.room,
			"previous_room": person.previous_room}
	return {"people": people, "last_shot_tick": _last_shot_tick}


func restore(state: Dictionary) -> void:
	_restored = state.get("people", {})
	_last_shot_tick = int(state.get("last_shot_tick", -1))


func sync(entries: Array, shot: Dictionary, now_tick := -1) -> void:
	if _plan == null or _grid == null:
		return
	var seen := {}
	for entry: Dictionary in entries:
		var slot := int(entry.get("slot", -1))
		if slot < 0:
			continue
		seen[slot] = true
		var room := str(entry.get("room", ""))
		var person: Dictionary = _people.get(slot, {})
		if person.is_empty():
			var home := _home(slot, room)
			if not home.is_finite():
				continue
			var actor := Avatar.new()
			actor.position = home * PX
			actor.z_index = 9
			actor.light_mask = 2
			actor.suit = Color("647483").lerp(Color("a9987c"), float(slot % 4) / 3.0)
			actor.accent = actor.suit.lightened(0.25)
			actor.rotation = -PI * 0.5
			if _restored.has(slot):
				actor.position = _restored[slot].position
			add_child(actor)
			person = {"avatar": actor, "room": room, "path": PackedVector2Array(),
				"fleeing": false, "alive": true, "slot": slot, "leg": slot * 3,
				"pause": _route_pause(slot, 0), "walking_speed": _passer_speed(slot),
				"previous_room": "", "request": 0, "pending": false,
				"fighting": false, "counter_left": 0.0, "counter_tick": -1,
				"shot_response": ShotResponse.new()}
			if _restored.has(slot):
				person.path = _restored[slot].path
				person.fleeing = bool(_restored[slot].fleeing)
				person.leg = int(_restored[slot].get("leg", slot * 3))
				person.pause = float(_restored[slot].get("pause", 0.0))
				person.room = str(_restored[slot].get("room", room))
				person.previous_room = str(_restored[slot].get("previous_room", ""))
			_people[slot] = person
		var alive := bool(entry.get("alive", true))
		var actor: Avatar = person.avatar
		person.alive = alive
		actor.dead = not alive
		actor.visible = alive or bool(entry.get("corpse_visible", false))
		if not alive:
			person.request = -1
			person.path = PackedVector2Array()
			if entry.has("x_mm") and entry.has("y_mm"):
				actor.position = point_from_local(room, int(entry.x_mm), int(entry.y_mm)) * PX
			actor.rotation = -PI * 0.16
	for slot: int in _people.keys():
		if not seen.has(slot):
			(_people[slot].avatar as Avatar).queue_free()
			_people.erase(slot)
	if not shot.is_empty() and int(shot.get("tick", -1)) > _last_shot_tick \
			and (now_tick < 0 or now_tick - int(shot.tick) <= 1):
		_last_shot_tick = int(shot.tick)
		on_shot(point_from_local(str(shot.room), int(shot.x_mm), int(shot.y_mm)),
				str(shot.room))


func set_contacts(states: Array, tick: int, player_id: int,
		player_knocked_out := false) -> void:
	_contact_tick = tick
	if _session_contact_floor < 0:
		_session_contact_floor = tick
	if player_knocked_out:
		_player_knocked_out = true
	elif _player_knocked_out:
		_player_knocked_out = false
	for slot: int in _people:
		var person: Dictionary = _people[slot]
		var state := {}
		for candidate: Dictionary in states:
			if int(candidate.get("kind", 0)) == 3 and int(candidate.get("target", -1)) == slot:
				state = candidate
				break
		var actor: Avatar = person.avatar
		actor.knocked_out = int(state.get("until", 0)) > tick
		if player_knocked_out and int(state.get("attacker", -1)) == player_id \
				and int(state.get("hits", 0)) > 0:
			person.ignored_contact_tick = int(state.get("last_tick", -1))
			person.fighting = false
			person.path = PackedVector2Array()
			person.pending = false
			person.request = -1
			person.fleeing = false
			person.pause = 0.0
		person.fighting = not player_knocked_out \
				and person.alive and not actor.knocked_out \
				and int(state.get("hits", 0)) > 0 and int(state.get("until", 0)) == 0 \
				and int(state.get("last_tick", -1)) >= _session_contact_floor \
				and int(state.get("last_tick", -1)) > int(person.get("ignored_contact_tick", -1)) \
				and int(state.get("last_tick", -1)) > _last_shot_tick \
				and int(state.get("attacker", -1)) == player_id \
				and (_player_room.is_empty() or str(person.room) == _player_room)
		if bool(person.fighting) or actor.knocked_out:
			person.path = PackedVector2Array()
			person.pending = false
			person.request = -1
			person.fleeing = false
		elif player_knocked_out:
			person.fighting = false
		elif int(state.get("hits", 0)) > 0:
			person.fighting = false
			person.path = PackedVector2Array()
			person.pending = false
			person.request = -1
			person.fleeing = false
			person.pause = 0.0


func hit_at(point: Vector2) -> int:
	for slot: int in _people:
		var person: Dictionary = _people[slot]
		if person.alive and (person.avatar as Avatar).visible \
				and point.distance_to((person.avatar as Avatar).position / PX) < TARGET_RADIUS:
			return slot
	return -1


func avatar_of(slot: int) -> Avatar:
	return _people.get(slot, {}).get("avatar")


func anyone_near(point: Vector2, distance: float) -> bool:
	for person: Dictionary in _people.values():
		if person.alive and point.distance_to((person.avatar as Avatar).position / PX) < distance:
			return true
	return false


func slot_of_avatar(actor: Avatar) -> int:
	for slot: int in _people:
		if _people[slot].avatar == actor:
			return slot
	return -1


func room_of_avatar(actor: Avatar) -> String:
	for person: Dictionary in _people.values():
		if person.avatar == actor:
			return str(person.room)
	return ""


func on_shot(origin: Vector2, room: String) -> void:
	_last_shot_tick = maxi(_last_shot_tick, _contact_tick)
	var audible := {room: true}
	for door: Dictionary in _plan.doors:
		if room in door.between:
			audible[str(door.between[0])] = true
			audible[str(door.between[1])] = true
	for slot: int in _people:
		var person: Dictionary = _people[slot]
		if not person.alive or (person.avatar as Avatar).knocked_out \
				or not audible.has(person.room):
			continue
		person.fighting = false
		person.pending = false
		person.request = -1
		person.path = PackedVector2Array()
		person.fleeing = true
		person.shot_response.start()
		var current: Vector2 = (person.avatar as Avatar).position / PX
		var goal := _exit_away(current, origin, str(person.room))
		var goals: Array = []
		if goal.is_finite():
			goals.append(goal)
		for door: Dictionary in _plan.doors:
			if person.room not in door.between:
				continue
			var other := str(door.between[0] if door.between[1] == person.room else door.between[1])
			var exit: Vector2 = (door.centre as Vector2).move_toward(_plan.centre_of(other), 1.0)
			if _grid.is_free(exit) and not goals.has(exit):
				goals.append(exit)
		goals.append(_cover_away(current, origin, str(person.room)))
		person.path = PackedVector2Array()
		person.fleeing = true
		_request_path(slot, person, goals, true)


func advance(delta: float, player: Vector2 = Vector2.ZERO, room: String = "",
		openness: Array = []) -> void:
	_player_position = player
	_player_room = room
	if _search == null:
		return
	for result: Dictionary in _search.collect():
		var person: Dictionary = _people.get(int(result.slot), {})
		if person.is_empty() or not person.alive or int(person.request) != int(result.version):
			continue
		person.pending = false
		person.path = result.path
	for slot: int in _people:
		var person: Dictionary = _people[slot]
		if not person.alive:
			continue
		var actor: Avatar = person.avatar
		if actor.knocked_out:
			actor.advance(delta, Vector2.ZERO)
			continue
		if _player_knocked_out:
			person.fighting = false
		if bool(person.get("fighting", false)) and str(person.room) != _player_room:
			person.fighting = false
		if bool(person.get("fighting", false)):
			var here := actor.position / PX
			if str(person.room) == _player_room:
				var distance := here.distance_to(_player_position)
				actor.facing = (_player_position - here).normalized()
				if distance > 0.85:
					var next := here.move_toward(_player_position, walking_speed * delta)
					if _grid.is_free(next):
						actor.position = next * PX
						actor.advance(delta, (next - here).normalized())
				elif _plan.clear_melee(here, _player_position, openness):
					person.counter_left = maxf(0.0, float(person.counter_left) - delta)
					if person.counter_left <= 0.0:
						person.counter_left = 1.0
						actor.punch()
						if int(person.get("counter_tick", -1)) != _contact_tick:
							person.counter_tick = _contact_tick
							counter_requested.emit(slot, str(person.room))
			actor.advance(delta, Vector2.ZERO)
			continue
		if person.shot_response.active() and person.shot_response.phase == "waiting":
			if person.shot_response.advance(delta):
				person.fleeing = false
				person.path = PackedVector2Array()
				person.pause = 0.0
			else:
				actor.advance(delta, Vector2.ZERO)
				continue
		if person.path.is_empty() and not person.fleeing and not person.pending:
			person.pause = maxf(0.0, float(person.pause) - delta)
			if person.pause <= 0.0:
				_request_path(slot, person, _walking_goals(person))
				person.pause = _route_pause(slot, int(person.leg))
		var path: PackedVector2Array = person.path
		if path.is_empty():
			actor.advance(delta, Vector2.ZERO)
			continue
		var current := actor.position / PX
		var speed := SPEED if person.fleeing else float(person.walking_speed)
		var next := current.move_toward(path[0], speed * delta)
		var heading := (next - current).normalized()
		if _grid.is_free(next):
			actor.position = next * PX
			actor.advance(delta, heading)
			var here: Dictionary = _plan.piece_at(next)
			if not here.is_empty() and str(here.piece) != person.room:
				person.previous_room = person.room
				person.room = str(here.piece)
			if next.distance_to(path[0]) < 0.03:
				path.remove_at(0)
				person.path = path
				if path.is_empty() and person.shot_response.phase == "fleeing":
					person.shot_response.reached_safety()
		else:
			person.path = PackedVector2Array()


func _request_path(slot: int, person: Dictionary, goals: Array, urgent := false) -> void:
	_request_serial += 1
	person.request = _request_serial
	person["goals"] = goals.duplicate()
	person.pending = true
	var variation := {} if person.fleeing else {"amplitude": _route_style.route_variation_m,
		"spacing": _route_style.route_waypoint_spacing_m, "seed": "%d:%d" % [slot, int(person.leg)]}
	_search.submit(slot, int(person.request), (person.avatar as Avatar).position / PX, goals, urgent, variation)


func _walking_goals(person: Dictionary) -> Array:
	var neighbors: Array[String] = []
	for door: Dictionary in _plan.doors:
		if person.room not in door.between:
			continue
		var other := str(door.between[0] if door.between[1] == person.room else door.between[1])
		if other.begins_with("port_") and other != "port_gangway" and not neighbors.has(other):
			neighbors.append(other)
	neighbors.sort_custom(func(a: String, b: String) -> bool:
		return hash("%s:%d:%s" % [str(person.get("slot", 0)), int(person.leg), a]) \
			< hash("%s:%d:%s" % [str(person.get("slot", 0)), int(person.leg), b]))
	var start: Vector2 = (person.avatar as Avatar).position / PX
	var goals: Array = []
	person.leg = int(person.leg) + 1
	# Continue through the next room instead of immediately retracing the last door.
	for allow_return in [false, true]:
		for offset in neighbors.size():
			var other: String = neighbors[(int(person.leg) + offset) % neighbors.size()]
			if not allow_return and other == person.previous_room:
				continue
			var destination := _home(int(person.slot) + int(person.leg) * 7, other)
			if not destination.is_finite():
				continue
			destination = _vary_destination(destination, other, int(person.slot), int(person.leg))
			if not goals.has(destination):
				goals.append(destination)
	if not neighbors.is_empty():
		return goals
	# A disconnected test room can still animate; a connected port always chooses another room.
	var room: Dictionary = _plan.piece_named(str(person.room))
	if room.is_empty():
		return goals
	var area: Rect2 = (room.rect as Rect2).grow(-0.9)
	for attempt in 12:
		person.leg = int(person.leg) + 1
		var index := int(person.leg)
		var point := area.position + area.size * Vector2(
			float((index * 7) % 17 + 1) / 18.0, float((index * 11) % 19 + 1) / 20.0)
		if point.distance_to(start) < 1.0 or not _grid.is_free(point):
			continue
		goals.append(point)
	return goals


## Each passer keeps a deterministic but individual pause, so a shared signal or update cannot
## make the crowd depart as a synchronized line.
func _route_pause(slot: int, leg: int) -> float:
	var phase := float(hash("passer:%d:%d" % [slot, leg]) % 1001) / 1000.0
	return pause_seconds * (0.55 + phase * 1.25)


## Small stable differences between people keep their pace from forming a single moving line.
func _passer_speed(slot: int) -> float:
	var phase := float(hash("passer-speed:%d" % slot) % 1001) / 1000.0
	return walking_speed * (0.88 + phase * 0.24)


## Shift each destination slightly for each passer and leg so traffic does not form a single line.
## The path search checks the shifted point against the room's actual walkable geometry.
func _vary_destination(point: Vector2, room: String, slot: int, leg: int) -> Vector2:
	var piece: Dictionary = _plan.piece_named(room)
	if piece.is_empty():
		return point
	var rect: Rect2 = piece.rect.grow(-1.0)
	var phase := float(hash("%d:%d" % [slot, leg]) % 1001) / 500.0 - 1.0
	var offset := Vector2(phase * 0.3, float(hash("%d:%d:y" % [slot, leg]) % 1001) / 500.0 * 0.3 - 0.15)
	var shifted := point + offset
	if rect.has_point(shifted) and _grid.is_free(shifted):
		return shifted
	return point


func point_from_local(room: String, x_mm: int, y_mm: int) -> Vector2:
	var rect := _module_rect(room)
	if _plan.piece_named(room).is_empty() or rect.size == Vector2.ZERO:
		return Vector2.INF
	return _map_transform * (rect.position + Vector2(x_mm, y_mm) / 1000.0)


func local_from_point(room: String, point: Vector2) -> Vector2i:
	var rect := _module_rect(room)
	if _plan.piece_named(room).is_empty() or rect.size == Vector2.ZERO:
		return Vector2i(-1, -1)
	var local := (_map_transform.affine_inverse() * point - rect.position) * 1000.0
	return Vector2i(clampi(roundi(local.x), 0, roundi(rect.size.x * 1000) - 1),
		clampi(roundi(local.y), 0, roundi(rect.size.y * 1000) - 1))


func _module_rect(room: String) -> Rect2:
	var parts := room.split("_")
	if parts.size() != 3 or parts[0] != "port":
		return Rect2()
	for module: Dictionary in _layout.get("modules", []):
		if int(module.get("id", -1)) == int(parts[1]):
			var r: Array = module.get("rect", [])
			if r.size() == 4:
				return Rect2(float(r[0]) / 1000, float(r[1]) / 1000, float(r[2]) / 1000, float(r[3]) / 1000)
	return Rect2()


func _module_size(room: String) -> Vector2:
	var parts := room.split("_")
	if parts.size() != 3 or parts[0] != "port":
		return Vector2.ZERO
	for module: Dictionary in _layout.get("modules", []):
		if int(module.get("id", -1)) == int(parts[1]):
			var rect: Array = module.get("rect", [])
			if rect.size() == 4:
				return Vector2(float(rect[2]), float(rect[3]))
	return Vector2.ZERO


func _home(slot: int, room: String) -> Vector2:
	var piece: Dictionary = _plan.piece_named(room)
	if piece.is_empty():
		return Vector2.INF
	var rect: Rect2 = piece.rect
	for ring in range(3, 10):
		for angle_index in range(8):
			var angle := TAU * float((slot * 3 + angle_index) % 8) / 8.0
			var candidate := rect.get_center() + Vector2.from_angle(angle) * float(ring)
			if rect.grow(-0.8).has_point(candidate) and _grid.is_free(candidate):
				var clear := true
				for other: Dictionary in _people.values():
					if candidate.distance_to((other.avatar as Avatar).position / PX) < 0.8:
						clear = false
				if clear:
					return candidate
	return Vector2.INF


func _exit_away(current: Vector2, origin: Vector2, room: String) -> Vector2:
	var best := Vector2.INF
	var score := -INF
	for door: Dictionary in _plan.doors:
		if room not in door.between:
			continue
		var other: String = door.between[0] if door.between[1] == room else door.between[1]
		var target := (door.centre as Vector2).move_toward(_plan.centre_of(other), 1.0)
		if not _grid.is_free(target):
			continue
		var value := target.distance_to(origin) - current.distance_to(target) * 0.1
		if value > score:
			best = target
			score = value
	return best


func _cover_away(current: Vector2, origin: Vector2, room: String) -> Vector2:
	var rect: Rect2 = _plan.piece_named(room).rect
	var best := current
	var score := current.distance_to(origin)
	for x in range(1, 8):
		for y in range(1, 8):
			var candidate := rect.position + rect.size * Vector2(float(x) / 8.0, float(y) / 8.0)
			if not _grid.is_free(candidate):
				continue
			if candidate.distance_to(origin) > score:
				best = candidate
				score = candidate.distance_to(origin)
	return best
