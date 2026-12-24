extends Node2D
## Local presentation of anonymous hall passers. The server owns deaths and the shot history.

signal counter_requested(slot: int, room: String)

const Avatar := preload("res://deck/avatar.gd")
const PathSearch := preload("res://deck/path_search.gd")
const ShotResponse := preload("res://deck/shot_response.gd")
const CanteenActivity := preload("res://deck/canteen_activity.gd")
const BarActivity := preload("res://deck/bar_activity.gd")
const PX := 96.0
const SPEED := 2.8
const TARGET_RADIUS := 0.25
## Out of sight and at peace, a person moves by steps of this many seconds: nobody sees them walk.
const FAR_STEP := 0.1
## People who may choose where to go next in one frame; the others choose in the following ones.
const DEPARTURES := 2

@export var walking_speed := 1.35
@export var pause_seconds := 1.2

var _plan
var _grid
var _map_transform := Transform2D.IDENTITY
var _layout: Dictionary
var _room_neighbors: Dictionary[String, Array] = {}
var _room_steps: Dictionary[String, Dictionary] = {}
## Read once from the plan: the public rooms with something to do, and the service of each room.
var _interest: Array[String] = []
var _services: Dictionary[String, String] = {}
var _weights: Dictionary[String, int] = {}
var _shopfronts: Array[Rect2] = []
## The part of the station the player sees, in pixels of the deck; empty when unknown.
var shown_area := Rect2()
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
var _canteen := CanteenActivity.new()
var _canteen_settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/canteen_activity.json"))
var _bar := BarActivity.new()
var _bar_settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bar_activity.json"))
var _bartenders: Dictionary = {}
var _resting: Dictionary = {}
var _clinic := preload("res://deck/clinic_activity.gd").new()
var _rest_settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/dormitory.json"))


func configure(plan, grid, layout: Dictionary, map_transform := Transform2D.IDENTITY) -> void:
	for slot: int in _people:
		_cancel_meal(slot, _people[slot])
	if _search != null:
		_search.cancel()
	_plan = plan
	_grid = grid
	_layout = layout.duplicate(true)
	_map_transform = map_transform
	_room_neighbors.clear()
	_room_steps.clear()
	_services.clear()
	_weights.clear()
	_read_shopfronts()
	_interest = _read_interest_rooms()
	for door: Dictionary in plan.doors:
		var first := str(door.between[0])
		var second := str(door.between[1])
		if not _room_neighbors.has(first):
			_room_neighbors[first] = []
		if not _room_neighbors.has(second):
			_room_neighbors[second] = []
		if not _room_neighbors[first].has(second):
			_room_neighbors[first].append(second)
		if not _room_neighbors[second].has(first):
			_room_neighbors[second].append(first)
	for portal: Dictionary in plan.portals:
		var first := str(portal.get("piece", ""))
		var second := str(portal.get("target_piece", ""))
		if first.is_empty() or second.is_empty():
			continue
		if not _room_neighbors.has(first):
			_room_neighbors[first] = []
		if not _room_neighbors[first].has(second):
			_room_neighbors[first].append(second)
	for neighbors: Array in _room_neighbors.values():
		neighbors.sort()
	if _clinic.get_parent() == null:
		add_child(_clinic)
	_search = PathSearch.new(plan, float(grid.cell))
	_configure_canteen()


func _configure_canteen() -> void:
	for staff: Avatar in _bartenders.values():
		staff.queue_free()
	_bartenders.clear()
	var rooms: Array[String] = []
	for piece: Dictionary in _plan.pieces:
		var room := str(piece.piece)
		if room.begins_with("port_") and _module_service(room) == "cantine":
			rooms.append(room)
	_canteen.configure(_plan, rooms, _canteen_settings, _public_floor, _grid.grid_path)
	rooms.clear()
	for piece: Dictionary in _plan.pieces:
		var room := str(piece.piece)
		if room.begins_with("port_") and _module_service(room) == "bar":
			rooms.append(room)
	var clinics: Array[String] = []
	for piece: Dictionary in _plan.pieces:
		if str(piece.piece).begins_with("port_") and _module_service(str(piece.piece)) == "clinique":
			clinics.append(str(piece.piece))
	_clinic.configure(_plan, clinics, _grid.grid_path, _public_floor)
	_bar.configure(_plan, rooms, _bar_settings, _public_floor, _grid.grid_path)
	for room: String in rooms:
		for prop: Dictionary in _plan.props:
			if str(prop.piece) != room or prop.kind != "counter":
				continue
			var counter: Rect2 = prop.rect
			var along := Vector2.DOWN if counter.size.y > counter.size.x else Vector2.RIGHT
			var normal := Vector2.LEFT if along == Vector2.DOWN else Vector2.UP
			if (_plan.centre_of(room) - counter.get_center()).dot(normal) < 0.0:
				normal = -normal
			var depth: float = counter.size.x if along == Vector2.DOWN else counter.size.y
			var staff := Avatar.new()
			staff.position = (counter.get_center() - normal * maxf(0.0, depth * 0.5 - 0.2)) * PX
			staff.rotation = normal.angle() + PI * 0.5
			staff.facing = normal
			staff.pose = "busy"
			staff.suit = Color("704638")
			staff.accent = Color("d6b276")
			staff.z_index = 9
			staff.light_mask = 2
			add_child(staff)
			_bartenders[room] = staff
			break


func _exit_tree() -> void:
	for staff: Avatar in _bartenders.values():
		staff.queue_free()
	_bartenders.clear()
	for slot: int in _people:
		_cancel_meal(slot, _people[slot])
	if _search != null:
		_search.cancel()


func paths_pending() -> bool:
	return _search != null and not _search.idle()


func _read_shopfronts() -> void:
	_shopfronts.clear()
	for prop: Dictionary in _plan.props:
		if str(prop.kind) == "shopfront":
			_shopfronts.append(prop.rect)


## Workers retain immutable navigation copies; replace them after furniture changes.
func refresh_navigation() -> void:
	_read_shopfronts()
	for slot: int in _people:
		_cancel_meal(slot, _people[slot])
	if _search != null:
		_search.cancel()
	_search = PathSearch.new(_plan, float(_grid.cell))
	_configure_canteen()
	for slot: int in _people:
		var person: Dictionary = _people[slot]
		if person.alive and not _public_floor((person.avatar as Avatar).position / PX):
			var home := _home(slot, str(person.room))
			if home.is_finite():
				(person.avatar as Avatar).position = home * PX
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
		var position: Vector2 = (person.avatar as Avatar).position
		if _clinic.visits.has(slot):
			var visit: Dictionary = _clinic.visits[slot]
			position = Vector2(visit.bed.approach if not visit.bed.is_empty() else visit.seat.approach) * PX
		if _resting.has(slot):
			position = Vector2(_resting[slot].approach) * PX
		if _canteen.has_visit(slot) and (person.avatar as Avatar).seated:
			position = Vector2(_canteen.state_of(slot).seat.approach) * PX
		people[slot] = {"position": position,
			"canteen_room": person.get("canteen_room", ""),
			"bar_room": person.get("bar_room", ""),
			"path": person.path, "fleeing": person.fleeing,
			"leg": person.leg, "pause": person.pause, "room": person.room,
			"previous_room": person.previous_room,
			"attraction_room": person.get("attraction_room", ""),
			"journey": person.get("journey", 1),
			"portal_target": person.get("portal_target", {})}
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
			var restore_position := _restored.has(slot) \
				and _public_floor(Vector2(_restored[slot].position) / PX)
			if restore_position:
				actor.position = _restored[slot].position
			add_child(actor)
			person = {"avatar": actor, "room": room, "path": PackedVector2Array(),
				"fleeing": false, "alive": true, "slot": slot, "leg": slot * 3,
				"pause": _route_pause(slot, 0), "walking_speed": _passer_speed(slot),
				"attraction_room": _next_interest_room(home, slot, 0, room), "journey": 1,
				"portal_target": {},
				"bar_room": "",
				"previous_room": "", "request": 0, "pending": false,
				"owed": float(slot % 6) * FAR_STEP / 6.0,
				"fighting": false, "counter_left": 0.0, "counter_tick": -1,
				"shot_response": ShotResponse.new()}
			if restore_position:
				person.path = _restored[slot].path
				person.fleeing = bool(_restored[slot].fleeing)
				person.leg = int(_restored[slot].get("leg", slot * 3))
				person.pause = float(_restored[slot].get("pause", 0.0))
				person.room = str(_restored[slot].get("room", room))
				person.previous_room = str(_restored[slot].get("previous_room", ""))
				person.attraction_room = str(_restored[slot].get("attraction_room", person.attraction_room))
				person.journey = int(_restored[slot].get("journey", 1))
				person.portal_target = _restored[slot].get("portal_target", {})
				person.canteen_room = _restored[slot].get("canteen_room", "")
				person.bar_room = _restored[slot].get("bar_room", "")
			_people[slot] = person
		var alive := bool(entry.get("alive", true))
		var actor: Avatar = person.avatar
		person.alive = alive
		actor.dead = not alive
		actor.visible = alive or bool(entry.get("corpse_visible", false))
		if not alive:
			_cancel_meal(slot, person)
			person.request = -1
			person.path = PackedVector2Array()
			if entry.has("x_mm") and entry.has("y_mm"):
				actor.position = point_from_local(room, int(entry.x_mm), int(entry.y_mm)) * PX
			actor.rotation = -PI * 0.16
	for slot: int in _people.keys():
		if not seen.has(slot):
			_cancel_meal(slot, _people[slot])
			(_people[slot].avatar as Avatar).queue_free()
			_people.erase(slot)
	if not shot.is_empty() and int(shot.get("tick", -1)) > _last_shot_tick \
			and (now_tick < 0 or now_tick - int(shot.tick) <= 1):
		_last_shot_tick = int(shot.tick)
		on_shot(point_from_local(str(shot.room), int(shot.x_mm), int(shot.y_mm)),
				str(shot.room))


func set_contacts(states: Array, tick: int, player_knocked_out := false) -> void:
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
		if player_knocked_out and bool(state.get("attacker_is_me", false)) \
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
				and bool(state.get("attacker_is_me", false)) \
				and (_player_room.is_empty() or str(person.room) == _player_room)
		if bool(person.fighting) or actor.knocked_out:
			_cancel_meal(slot, person)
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


## Local presentation status for a preview or an inspector, never a server projection.
func canteen_activity_of(slot: int) -> Dictionary:
	return _canteen.state_of(slot)


## Local presentation status for a preview or an inspector, never a server projection.
func bar_activity_of(slot: int) -> Dictionary:
	return _bar.state_of(slot)


func bartender_of(room: String) -> Avatar:
	return _bartenders.get(room)


## Where the living passers-by are, in metres.
func standing_points() -> PackedVector2Array:
	var found := PackedVector2Array()
	for person: Dictionary in _people.values():
		if person.alive:
			found.append((person.avatar as Avatar).position / PX)
	return found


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
		_cancel_meal(slot, person)
		person.pending = false
		person.request = -1
		person.path = PackedVector2Array()
		person.fleeing = true
		person.portal_target = {}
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


func advance(frame: float, player: Vector2 = Vector2.ZERO, room: String = "",
		openness: Array = []) -> void:
	_clinic.advance_staff(frame)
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
		if person.path.is_empty():
			_cancel_meal(int(result.slot), person)
			person.portal_target = {}
			person.attraction_room = ""
		if person.path.is_empty() and not bool(person.fleeing):
			person.pause = _route_pause(int(result.slot), int(person.leg))
	var departures := 0
	for slot: int in _people:
		var person: Dictionary = _people[slot]
		if not person.alive:
			continue
		var actor: Avatar = person.avatar
		actor.on_screen = not shown_area.has_area() or shown_area.has_point(actor.position)
		var delta := float(person.get("owed", 0.0)) + frame
		if delta < FAR_STEP and _far(person):
			person.owed = delta
			continue
		person.owed = 0.0
		if actor.knocked_out:
			_cancel_meal(slot, person)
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
		var dining := _advance_meal(slot, person, delta)
		var drinking := false if dining else _advance_bar(slot, person, delta)
		var resting := false if dining or drinking else _advance_rest(slot, person, delta)
		var treated := false if dining or drinking or resting else _advance_clinic(slot, person, delta)
		if not dining and not drinking and not resting and not treated and person.path.is_empty() and not person.fleeing and not person.pending:
			person.pause = maxf(0.0, float(person.pause) - delta)
			if person.pause <= 0.0 and departures < DEPARTURES:
				departures += 1
				var goals := _walking_goals(person)
				if goals.is_empty():
					person.pause = _route_pause(slot, int(person.leg))
				else:
					_request_path(slot, person, goals)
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
			# Rooms do not overlap: the search through all of them waits until this one is left.
			var here: Dictionary = person.get("piece", {})
			if here.is_empty() or here.piece != person.room or not (here.rect as Rect2).has_point(next):
				here = _plan.piece_at(next)
				person.piece = here
			if not here.is_empty() and str(here.piece) != person.room:
				_cancel_meal(slot, person)
				person.canteen_room = ""
				person.bar_room = ""
				person.previous_room = person.room
				person.room = str(here.piece)
				if _module_service(str(person.room)) == "clinique" and not person.fleeing:
					person.path = PackedVector2Array()
					person.pending = false
					person.request = -1
					_enter_clinic(slot, person)
					continue
			if next.distance_to(path[0]) < 0.03:
				path.remove_at(0)
				person.path = path
				if path.is_empty():
					var portal: Dictionary = person.get("portal_target", {})
					if not portal.is_empty() and not bool(person.fleeing):
						actor.position = (portal.target as Vector2) * PX
						person.room = str(portal.target_piece)
						person.portal_target = {}
					if person.shot_response.phase == "fleeing":
						person.shot_response.reached_safety()
					elif str(person.room) == str(person.get("attraction_room", "")):
						person.attraction_room = ""
						person.pause = _route_pause(slot, int(person.leg))
		else:
			_cancel_meal(slot, person)
			person.path = PackedVector2Array()


## Nobody watches this person, and nothing hurries them.
func _far(person: Dictionary) -> bool:
	var actor: Avatar = person.avatar
	return not actor.on_screen and not actor.knocked_out and str(person.room) != _player_room \
			and not bool(person.get("fighting", false)) and not bool(person.fleeing) \
			and not person.shot_response.active()


func _cancel_meal(slot: int, person: Dictionary) -> void:
	_clinic.cancel(slot)
	if _resting.has(slot):
		var rest: Dictionary = _resting[slot]
		var sleeper: Avatar = person.avatar
		if sleeper.pose == "rest":
			sleeper.position = Vector2(rest.approach) * PX
		sleeper.pose = ""
		_resting.erase(slot)
	if _bar.has_visit(slot):
		var bar_state := _bar.state_of(slot)
		_bar.cancel(slot)
		var bar_actor: Avatar = person.avatar
		if bar_actor.seated:
			bar_actor.position = Vector2(bar_state.seat.approach) * PX
		bar_actor.seated = false
		bar_actor.holding_glass = false
		bar_actor.pose = ""
		bar_actor.facing = Vector2.ZERO
		bar_actor.inebriated = false
		person.bar_room = str(person.room)
	if not _canteen.has_visit(slot):
		return
	var stand := _canteen.cancel(slot)
	var actor: Avatar = person.avatar
	if actor.seated and stand.is_finite():
		actor.position = stand * PX
	actor.seated = false
	actor.carrying = false
	actor.tray_food = 1.0
	actor.pose = ""
	actor.facing = Vector2.ZERO
	person.path = PackedVector2Array()
	person.pending = false
	person.request = -1
	person.canteen_room = str(person.room)


func _advance_bar(slot: int, person: Dictionary, delta: float) -> bool:
	if person.fleeing or person.fighting or person.shot_response.active():
		if _bar.has_visit(slot):
			_bar.cancel(slot)
			(person.avatar as Avatar).pose = ""
			(person.avatar as Avatar).inebriated = false
		return false
	var room := str(person.room)
	var actor: Avatar = person.avatar
	if not _bar.has_visit(slot) and person.path.is_empty() and not person.pending \
			and str(person.get("bar_room", "")) != room and _bar.supports(room):
		person.bar_room = room
		_bar.start(slot, room, int(person.get("journey", 1)))
	if not _bar.has_visit(slot):
		return false
	var before := _bar.state_of(slot)
	var command := _bar.advance(slot, delta, actor.position / PX, person.path.is_empty() and not person.pending)
	actor.pose = str(command.get("pose", ""))
	var sitting := actor.pose in ["drink", "refill"]
	if actor.seated and not sitting:
		actor.position = Vector2(before.seat.approach) * PX
	actor.seated = sitting
	actor.holding_glass = sitting or bool(command.get("carrying_glass", false))
	actor.facing = Vector2(before.seat.facing) if sitting else Vector2.ZERO
	if sitting:
		actor.position = Vector2(before.seat.sitting) * PX
	actor.inebriated = bool(command.get("drunk", false))
	if bool(command.get("done", false)):
		actor.pose = ""
		actor.facing = Vector2.ZERO
		actor.inebriated = false
		person.pause = _route_pause(slot, int(person.leg))
		return false
	if command.has("goal") and person.path.is_empty() and not bool(person.get("pending", false)):
		_request_path(slot, person, [command.goal])
	return true


func _meal_place_occupied(point: Vector2, slot: int) -> bool:
	if not _player_room.is_empty() and point.distance_to(_player_position) < 0.6:
		return true
	for other: int in _people:
		if other != slot and (_people[other].avatar as Avatar).visible \
				and point.distance_to((_people[other].avatar as Avatar).position / PX) < 0.6:
			return true
	return false


func _advance_meal(slot: int, person: Dictionary, delta: float) -> bool:
	if person.fleeing or person.fighting or person.shot_response.active():
		_cancel_meal(slot, person)
		return false
	var actor: Avatar = person.avatar
	if not _canteen.has_visit(slot) and person.path.is_empty() and not person.pending \
			and str(person.get("canteen_room", "")) != str(person.room) \
			and _canteen.supports(str(person.room)):
		person.canteen_room = str(person.room)
		_canteen.start(slot, str(person.room), func(point: Vector2) -> bool: return _meal_place_occupied(point, slot))
	if not _canteen.has_visit(slot):
		return false
	var command := _canteen.advance(slot, delta, actor.position / PX, person.path.is_empty() and not person.pending)
	if command.has("stand") and Vector2(command.stand).is_finite() and actor.seated:
		actor.position = Vector2(command.stand) * PX
	actor.seated = bool(command.get("seated", false))
	actor.carrying = bool(command.get("carrying", false))
	actor.tray_food = float(command.get("food_left", 1.0))
	actor.pose = "meal" if actor.seated else ""
	actor.facing = Vector2(command.get("facing", Vector2.ZERO))
	if command.has("position"):
		actor.position = Vector2(command.position) * PX
	if actor.seated:
		actor.rotation = actor.facing.angle() + PI * 0.5
		actor.meal_tray_offset = (Vector2(command.tray) * PX - actor.position).rotated(-actor.rotation)
	if bool(command.get("done", false)):
		person.path = PackedVector2Array()
		person.pending = false
		person.request = -1
		return false
	if command.has("goal"):
		_request_path(slot, person, [command.goal])
	return true


func _request_path(slot: int, person: Dictionary, goals: Array, urgent := false) -> void:
	_request_serial += 1
	person.request = _request_serial
	person["goals"] = goals.duplicate()
	person.pending = true
	var variation := {} if person.fleeing else {"amplitude": _route_style.route_variation_m,
		"spacing": _route_style.route_waypoint_spacing_m, "seed": "%d:%d" % [slot, int(person.leg)]}
	_search.submit(slot, int(person.request), (person.avatar as Avatar).position / PX, goals, urgent, variation)


func _walking_goals(person: Dictionary) -> Array:
	var start: Vector2 = (person.avatar as Avatar).position / PX
	var goals: Array = []
	person.leg = int(person.leg) + 1
	var attraction_room := str(person.get("attraction_room", ""))
	if attraction_room not in _interest_rooms():
		attraction_room = _next_interest_room(start, int(person.slot), int(person.get("journey", 1)), str(person.room))
		person.journey = int(person.get("journey", 1)) + 1
		person.attraction_room = attraction_room
	person.portal_target = {}
	if not attraction_room.is_empty():
		var route_edge: Dictionary = _next_edge_toward(str(person.room), attraction_room)
		var target_room := str(route_edge.get("room", ""))
		if target_room.is_empty():
			return goals
		var destination: Vector2
		if bool(route_edge.get("portal", false)):
			destination = _portal_floor(str(person.room), route_edge.get("at", Vector2.INF))
			var landing := _portal_floor(target_room, route_edge.get("target", Vector2.INF))
			if not destination.is_finite() or not landing.is_finite():
				person.attraction_room = ""
				return goals
			person.portal_target = {"target": landing, "target_piece": target_room}
		else:
			destination = _home(int(person.slot) + int(person.leg) * 7, target_room, start)
		if destination.is_finite():
			if not bool(route_edge.get("portal", false)):
				destination = _vary_destination(destination, target_room, int(person.slot), int(person.leg))
			goals.append(destination)
		return goals
	# Fixtures without interest modules keep the existing local circuit.
	var neighbors: Array[String] = []
	for door: Dictionary in _plan.doors:
		if person.room not in door.between:
			continue
		var other := str(door.between[0] if door.between[1] == person.room else door.between[1])
		if other.begins_with("port_") and other != "port_gangway" and not neighbors.has(other):
			neighbors.append(other)
	neighbors.sort()
	for other: String in neighbors:
		if other == person.previous_room and neighbors.size() > 1:
			continue
		var destination := _home(int(person.slot) + int(person.leg) * 7, other)
		if destination.is_finite():
			goals.append(_vary_destination(destination, other, int(person.slot), int(person.leg)))
	if not goals.is_empty():
		return goals
	# A disconnected room can still animate without an interest destination.
	var room: Dictionary = _plan.piece_named(str(person.room))
	if room.is_empty():
		return goals
	var area: Rect2 = (room.rect as Rect2).grow(-0.9)
	for attempt in 12:
		person.leg = int(person.leg) + 1
		var index := int(person.leg)
		var point := area.position + area.size * Vector2(
			float((index * 7) % 17 + 1) / 18.0, float((index * 11) % 19 + 1) / 20.0)
		if point.distance_to(start) < 1.0 or not _public_floor(point):
			continue
		goals.append(point)
	return goals


func _interest_rooms() -> Array[String]:
	return _interest


func _read_interest_rooms() -> Array[String]:
	var public_hall: int = preload("res://deck/port_plan.gd").public_hall(_layout)
	var modules := {}
	for module: Dictionary in _layout.get("modules", []):
		var id := int(module.get("id", -1))
		var is_interest: bool = id == public_hall \
			or str(module.get("role", "")) in ["service", "authority"] \
			or not module.get("places", []).is_empty()
		is_interest = is_interest and str(module.get("module", "")) not in ["sas", "manchon", "ascenseur"] \
			and str(module.get("function", "")) not in ["sas", "manchon", "ascenseur"]
		if is_interest:
			modules[id] = true
	var result: Array[String] = []
	for piece: Dictionary in _plan.pieces:
		var parts := str(piece.get("piece", "")).split("_")
		if parts.size() == 3 and parts[0] == "port" and parts[2] == "room" and modules.has(int(parts[1])):
			result.append(str(piece.piece))
	return result


## Rooms where a quest requester may wait: public rooms reachable from the reception hall,
## never an airlock, a sleeve or a lift; the preferred services (bar, canteen) come first.
func requester_rooms() -> Array[String]:
	var reception := "port_%d_room" % preload("res://deck/port_plan.gd").public_hall(_layout)
	var preferred: Array = _route_style.get("quest_requester_services", [])
	var first: Array[String] = []
	var others: Array[String] = []
	for room: String in _interest_rooms():
		if room == reception or _next_edge_toward(reception, room).is_empty():
			continue
		if _module_service(room) in preferred:
			first.append(room)
		else:
			others.append(room)
	first.sort()
	others.sort()
	return first + others


## The walk from `from` out of the port: to a lift landing of the public hall when it has one,
## else into the hall. Empty when out of reach.
func exit_route(from: Vector2) -> PackedVector2Array:
	var hall := "port_%d_room" % preload("res://deck/port_plan.gd").public_hall(_layout)
	var target := Vector2.INF
	for portal: Dictionary in _plan.portals:
		if str(portal.get("piece", "")) == hall:
			target = _portal_floor(hall, portal.get("at", Vector2.INF))
			if target.is_finite():
				break
	if not target.is_finite():
		target = free_floor_in(hall, func(_point: Vector2) -> bool: return true)
	if not target.is_finite():
		return PackedVector2Array()
	return _grid.path(from, target)


## How many of `rooms` offer a preferred requester service.
func preferred_count(rooms: Array[String]) -> int:
	var preferred: Array = _route_style.get("quest_requester_services", [])
	return rooms.filter(func(room: String) -> bool: return _module_service(room) in preferred).size()


## The free public floor point of `room` nearest its centre that `accept` takes.
func free_floor_in(room: String, accept: Callable) -> Vector2:
	var piece: Dictionary = _plan.piece_named(room)
	if piece.is_empty():
		return Vector2.INF
	var centre: Vector2 = (piece.rect as Rect2).get_center()
	for ring in 41:
		for direction in 16:
			var candidate := centre + Vector2.from_angle(TAU * direction / 16.0) * (ring * 0.1)
			if str(_plan.piece_at(candidate).get("piece", "")) != room or not _public_floor(candidate):
				continue
			if accept.call(candidate):
				return candidate
	return Vector2.INF


func _module_service(room: String) -> String:
	if not _services.has(room):
		_services[room] = _read_module_service(room)
	return _services[room]


func _read_module_service(room: String) -> String:
	var parts := room.split("_")
	if parts.size() != 3 or parts[0] != "port" or not parts[1].is_valid_int():
		return ""
	var module_id := int(parts[1])
	for module: Dictionary in _layout.get("modules", []):
		if int(module.get("id", -1)) == module_id:
			return str(module.get("function", module.get("module", "")))
	return ""


## A lift landing can coincide with furniture; use the nearest free floor in the same room.
func _portal_floor(room: String, preferred: Vector2) -> Vector2:
	if not preferred.is_finite():
		return Vector2.INF
	for ring in 21:
		for direction in 16:
			var candidate := preferred + Vector2.from_angle(TAU * direction / 16.0) * (ring * 0.1)
			if str(_plan.piece_at(candidate).get("piece", "")) == room and _public_floor(candidate):
				return candidate
	return Vector2.INF


## Reproducible weighted choice among reachable public services, independent of route length.
func _next_interest_room(point: Vector2, slot: int, leg: int, previous := "") -> String:
	var origin: String = str(_plan.piece_at(point).get("piece", ""))
	var candidates: Array[String] = []
	for room: String in _interest_rooms():
		if room != previous and not _next_edge_toward(origin, room).is_empty():
			candidates.append(room)
	if candidates.is_empty():
		return previous
	candidates.sort()
	var total := 0
	for room: String in candidates:
		total += _destination_weight(room)
	if total <= 0:
		return previous
	var draw := ("passer-destination:%d:%d" % [slot, leg]).sha256_text().left(8).hex_to_int() % total
	for room: String in candidates:
		draw -= _destination_weight(room)
		if draw < 0:
			return room
	return previous


func _destination_weight(room: String) -> int:
	if not _weights.has(room):
		_weights[room] = _read_destination_weight(room)
	return _weights[room]


func _read_destination_weight(room: String) -> int:
	var attraction: Dictionary = _route_style.get("destination_attraction", {})
	var services: Dictionary = attraction.get("services", {})
	var weights: Dictionary = attraction.get("weights", {})
	var module_id := int(room.split("_")[1])
	var reception: int = preload("res://deck/port_plan.gd").public_hall(_layout)
	for module: Dictionary in _layout.get("modules", []):
		if int(module.get("id", -1)) != module_id:
			continue
		var service := "public_reception" if module_id == reception else str(module.get("module", ""))
		var category := str(services.get(service, attraction.get("default", "work")))
		return maxi(0, int(weights.get(category, 1)))
	return 1


## Room routes include doors and explicit portal transitions.
func _next_room_toward(start: String, target: String) -> String:
	return str(_next_edge_toward(start, target).get("room", ""))


func _next_edge_toward(start: String, target: String) -> Dictionary:
	if start == target:
		return {"room": target}
	if not _room_steps.has(start):
		var queue: Array[String] = [start]
		var steps: Dictionary[String, Dictionary] = {start: {"room": start}}
		while not queue.is_empty():
			var room: String = queue.pop_front()
			for neighbor: String in _room_neighbors.get(room, []):
				if steps.has(neighbor):
					continue
				var edge := {"room": neighbor}
				for portal: Dictionary in _plan.portals:
					if str(portal.get("piece", "")) == room \
							and str(portal.get("target_piece", "")) == neighbor:
						edge = {"room": neighbor, "portal": true,
							"at": portal.get("at", Vector2.ZERO),
							"target": portal.get("target", Vector2.ZERO)}
						break
				steps[neighbor] = edge if room == start else steps[room]
				queue.append(neighbor)
		_room_steps[start] = steps
	return _room_steps[start].get(target, {})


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
	if rect.has_point(shifted) and _public_floor(shifted):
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


func _public_floor(point: Vector2) -> bool:
	if not _grid.is_free(point):
		return false
	for front: Rect2 in _shopfronts:
		if front.has_point(point):
			return false
	return true


func _home(slot: int, room: String, away := Vector2.INF) -> Vector2:
	var piece: Dictionary = _plan.piece_named(room)
	if piece.is_empty():
		return Vector2.INF
	var rect: Rect2 = piece.rect
	var rings := maxi(9, ceili(rect.size.length() * 0.5))
	for ring_index in rings:
		var ring := 1 + (slot + ring_index) % rings
		for angle_index in range(12):
			var angle := TAU * float((slot * 3 + angle_index) % 12) / 12.0
			var candidate := rect.get_center() + Vector2.from_angle(angle) * float(ring)
			if candidate.distance_to(away) < 1.5:
				continue
			if rect.grow(-0.8).has_point(candidate) and _public_floor(candidate):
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
			if not _public_floor(candidate):
				continue
			if candidate.distance_to(origin) > score:
				best = candidate
				score = candidate.distance_to(origin)
	return best


func available_dining_seats(room: String) -> Array:
	return _canteen.available_seats(room).filter(func(seat: Dictionary) -> bool:
		return not _meal_place_occupied(seat.sitting, -1))


func reserve_player_seat(room: String, key: String) -> Dictionary:
	return _canteen.reserve_player_seat(room, key)


func release_player_seat(key: String) -> void:
	_canteen.release_player_seat(key)


func _advance_rest(slot: int, person: Dictionary, delta: float) -> bool:
	if person.fleeing or person.fighting or person.shot_response.active():
		return false
	var actor: Avatar = person.avatar
	var room := str(person.room)
	if not _resting.has(slot):
		if not person.path.is_empty() or person.pending or _module_service(room) != "dortoir" or int(person.get("rest_journey", -1)) == int(person.get("journey", 1)):
			return false
		for prop: Dictionary in _plan.props:
			if str(prop.piece) != room or prop.kind != "dorm_bed":
				continue
			var bed: Rect2 = prop.rect
			var centre := bed.get_center()
			var occupied := false
			for rest: Dictionary in _resting.values():
				occupied = occupied or centre == Vector2(rest.centre)
			if occupied:
				continue
			for normal: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP, Vector2.DOWN]:
				var approach := centre + normal * (bed.size.x * 0.5 + float(_rest_settings.approach_m)) if normal.x != 0 else centre + normal * (bed.size.y * 0.5 + float(_rest_settings.approach_m))
				if not _public_floor(approach) or _grid.grid_path(actor.position / PX, approach).is_empty():
					continue
				_resting[slot] = {"centre": centre, "approach": approach, "remaining": float(_rest_settings.rest_seconds) + float(slot % 5) * float(_rest_settings.variation_seconds) / 4.0, "turns": int(prop.get("turns", 0))}
				person.rest_journey = int(person.get("journey", 1))
				_request_path(slot, person, [approach])
				return true
		return false
	var rest: Dictionary = _resting[slot]
	if actor.pose != "rest":
		if person.pending or not person.path.is_empty():
			return true
		actor.position = Vector2(rest.centre) * PX
		actor.rotation = int(rest.turns) * PI * 0.5
		actor.pose = "rest"
		actor.facing = Vector2.ZERO
	rest.remaining = float(rest.remaining) - delta
	if rest.remaining <= 0.0:
		actor.position = Vector2(rest.approach) * PX
		actor.pose = ""
		_resting.erase(slot)
		return false
	return true


func _enter_clinic(slot: int, person: Dictionary) -> void:
	var room := str(person.room)
	if _module_service(room) != "clinique" or _clinic.visits.has(slot):
		return
	person.clinic_journey = int(person.get("journey", 1))
	person.attraction_room = ""
	if _clinic.start(slot, room, person.avatar):
		return
	var here: Vector2 = (person.avatar as Avatar).position / PX
	var exit_point := _exit_away(here, here, room)
	if exit_point.is_finite():
		_request_path(slot, person, [exit_point])


func _advance_clinic(slot: int, person: Dictionary, delta: float) -> bool:
	if person.fleeing or person.fighting or person.shot_response.active():
		_clinic.cancel(slot)
		return false
	if not _clinic.visits.has(slot) and person.path.is_empty() and not person.pending and int(person.get("clinic_journey", -1)) != int(person.get("journey", 1)):
		if _module_service(str(person.room)) == "clinique":
			_enter_clinic(slot, person)
	return _clinic.advance(slot, delta)


func available_clinic_seats(room: String) -> Array:
	return _clinic.available_player_seats(room)

func reserve_clinic_seat(room: String, key: String, actor: Avatar) -> Dictionary:
	return _clinic.reserve_player_seat(room, key, actor)

func clinic_player_state() -> Dictionary:
	return _clinic.player_state()

func clinic_player_stand() -> Vector2:
	return _clinic.player_stand()

func clinic_player_lie() -> Vector2:
	return _clinic.player_lie()


func cancel_clinic_player() -> void:
	_clinic.cancel(-1)
