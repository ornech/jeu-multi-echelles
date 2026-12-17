extends RefCounted
## The faction's maintenance technician of a broken door (specs/noyau/portes-maintenance-et-vie-du-port.md).
## The server decides everything (repair duration, interruption, health); this only draws the walk:
## he goes to the door, announces his arrival until the server accepts it, flees from shots and
## counters fist attacks. Interrupted work resumes after a calm period. The view forwards events.

signal event_requested(action: String, door: Node2D, side: int)
signal counter_requested(door: Node2D, room: String)

const Walker := preload("res://deck/walker.gd")
const Avatar := preload("res://deck/avatar.gd")
const ShotResponse := preload("res://deck/shot_response.gd")

const PX := 96.0
const SPAWN_DELAY := 15.0
## Seconds between two announcements of his arrival while the server has not accepted it.
const ANNOUNCE_EVERY := 1.0

var _plan
var _crowd
var _make_avatar: Callable
var _workers := {}
var _spawn_waits := {}
var _contacts: Array = []
var _contact_tick := 0
var _player_id := 0


class Worker:
	extends RefCounted
	var door: Node2D
	var avatar: Node2D
	var walker
	var home := Vector2.ZERO
	var stand := Vector2.ZERO
	var phase := "going"
	var timer := 0.0
	var counter_left := 0.0
	var counter_tick := -1
	var was_fighting := false
	var shot_response = ShotResponse.new()


func configure(plan, crowd, make_avatar: Callable) -> void:
	_plan = plan
	_crowd = crowd
	_make_avatar = make_avatar


func set_contacts(states: Array, tick: int, player_id: int) -> void:
	_contacts = states
	_contact_tick = tick
	_player_id = player_id


func _contact_for(key: int) -> Dictionary:
	for state: Dictionary in _contacts:
		if int(state.get("kind", 0)) == 6 and int(state.get("target", -1)) == key:
			return state
	return {}


func clear() -> void:
	for worker: Worker in _workers.values():
		if is_instance_valid(worker.avatar):
			worker.avatar.queue_free()
	_workers.clear()


## The door a technician avatar works on, or null.
func door_of_avatar(shown: Node2D) -> Node2D:
	for worker: Worker in _workers.values():
		if worker.avatar == shown:
			return worker.door
	return null


## The technician avatars that can be hit.
func avatars() -> Array:
	var found := []
	for worker: Worker in _workers.values():
		found.append(worker.avatar)
	return found


## A shot was fired nearby: whoever works leaves, and the calm period starts over.
func shot_fired() -> void:
	for worker: Worker in _workers.values():
		if worker.phase == "at_door":
			event_requested.emit("worker-flee", worker.door, 0)
		if worker.phase in ["going", "at_door", "fleeing", "waiting"]:
			worker.shot_response.start()
			worker.phase = "fleeing"
			worker.walker.go_to(worker.home)


func advance(delta: float, doors: Array, openness: Array, player: Vector2,
		player_room: String = "") -> void:
	for door: Node2D in doors:
		var server: Dictionary = door.server
		var worker: Worker = _workers.get(door.key)
		var broken: bool = door.broken != 0
		if worker == null:
			if broken and bool(server.get("worker_active", false)):
				if not _spawn_waits.has(door.key):
					_spawn_waits[door.key] = SPAWN_DELAY
				_spawn_waits[door.key] = maxf(0.0, float(_spawn_waits[door.key]) - delta)
				if float(_spawn_waits[door.key]) <= 0.0:
					_spawn_waits.erase(door.key)
					_spawn(door, player)
			else:
				_spawn_waits.erase(door.key)
			continue
		_spawn_waits.erase(door.key)
		if not bool(server.get("worker_active", false)):
			_remove(door.key)
			continue
		if not broken and worker.phase != "leaving":
			worker.phase = "leaving"
			worker.walker.go_to(worker.home)
	for key: int in _workers.keys():
		var worker: Worker = _workers[key]
		var contact := _contact_for(key)
		var actor: Avatar = worker.avatar as Avatar
		var knocked_out := int(contact.get("until", 0)) > _contact_tick
		if actor != null:
			actor.knocked_out = knocked_out
		if knocked_out:
			if not worker.was_fighting:
				event_requested.emit("worker-flee", worker.door, 0)
			worker.was_fighting = true
			worker.walker.stop()
			worker.avatar.advance(delta, Vector2.ZERO)
			continue
		var fighting := int(contact.get("hits", 0)) > 0 \
				and int(contact.get("until", 0)) == 0 \
				and int(contact.get("attacker", -1)) == _player_id
		if fighting and str(_plan.piece_at(worker.walker.position_m).get("piece", "")) != player_room:
			fighting = false
		if fighting:
			if not worker.was_fighting:
				event_requested.emit("worker-flee", worker.door, 0)
			worker.was_fighting = true
			var here: Vector2 = worker.walker.position_m
			var here_room := str(_plan.piece_at(here).get("piece", ""))
			if here_room == player_room:
				if here.distance_to(player) > 0.8:
					worker.walker.go_to(player.move_toward(here, 0.8))
				elif _plan.clear_melee(here, player, openness):
					worker.walker.stop()
					worker.counter_left = maxf(0.0, worker.counter_left - delta)
					if worker.counter_left <= 0.0:
						worker.counter_left = 1.0
						if actor != null:
							actor.punch()
						if worker.counter_tick != _contact_tick:
							worker.counter_tick = _contact_tick
							counter_requested.emit(worker.door, here_room)
			worker.walker.advance(delta, _crowd.grid, openness, [])
			worker.avatar.position = worker.walker.position_m * PX
			if actor != null:
				actor.facing = (player - worker.walker.position_m).normalized()
			worker.avatar.advance(delta, worker.walker.heading)
			continue
		if worker.was_fighting:
			worker.was_fighting = false
			worker.shot_response.start()
			worker.phase = "fleeing"
			worker.walker.go_to(worker.home)
		worker.walker.advance(delta, _crowd.grid, openness, [])
		worker.avatar.position = worker.walker.position_m * PX
		worker.avatar.advance(delta, worker.walker.heading)
		var home_reached: bool = not worker.walker.walking()
		match worker.phase:
			"going":
				if home_reached and not worker.walker.stopped_short \
						and worker.walker.position_m.distance_to(worker.stand) <= Walker.REACHED:
					worker.phase = "at_door"
					worker.timer = 0.0
			"at_door":
				_announce(worker, delta)
			"fleeing":
				if home_reached:
					worker.shot_response.reached_safety()
					worker.phase = "waiting"
			"waiting":
				if worker.shot_response.advance(delta):
					worker.phase = "going"
					worker.walker.go_to(worker.stand)
			"leaving":
				if home_reached:
					_remove(key)


func _announce(worker: Worker, delta: float) -> void:
	if bool(worker.door.server.get("repairing", false)):
		return
	worker.timer -= delta
	if worker.timer <= 0.0:
		worker.timer = ANNOUNCE_EVERY
		event_requested.emit("worker-arrived", worker.door, 0)


func _spawn(door: Node2D, player: Vector2) -> void:
	var rooms: Array = [door.get_meta("between_first"), door.get_meta("between_second")]
	var home := Vector2.ZERO
	var stand := Vector2.ZERO
	var far := -1.0
	for room: String in rooms:
		var centre: Vector2 = _plan.centre_of(room)
		if centre == Vector2.ZERO or centre.distance_to(player) <= far:
			continue
		var normal := Vector2.DOWN.rotated(door.rotation)
		if (centre - door.centre).dot(normal) < 0.0:
			normal = -normal
		var approach: Vector2 = door.centre + normal * 0.7
		if not _crowd.grid.is_free(centre) or not _crowd.grid.is_free(approach):
			continue
		var route: PackedVector2Array = _crowd.grid.path(centre, approach)
		if route.is_empty() or route[route.size() - 1].distance_to(approach) > Walker.REACHED:
			continue
		far = centre.distance_to(player)
		home = centre
		stand = approach
	# Neither side is reachable: leave the repair pending until an approach becomes available.
	if far < 0.0:
		return
	var worker := Worker.new()
	worker.door = door
	worker.home = home
	worker.stand = stand
	worker.walker = Walker.new(0, home, _crowd.settings)
	worker.walker.go_to(worker.stand)
	worker.avatar = _make_avatar.call()
	worker.avatar.position = home * PX
	var technician := worker.avatar as Avatar
	if technician != null:
		technician.helmet_color = Color("fff000")
		technician.pose = "toolbox"
	_workers[door.key] = worker


func _remove(key: int) -> void:
	var worker: Worker = _workers[key]
	if is_instance_valid(worker.avatar):
		worker.avatar.queue_free()
	_workers.erase(key)
