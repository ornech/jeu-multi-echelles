extends RefCounted
## The faction's maintenance technician of a broken door (specs/noyau/portes-maintenance-et-vie-du-port.md).
## The server decides everything (repair duration, interruption, health); this only draws the walk:
## he goes to the door, announces his arrival until the server accepts it, flees from shots and
## comes back after a calm period. It emits what happened; the view forwards it as intentions.

signal event_requested(action: String, door: Node2D, side: int)

const Walker := preload("res://deck/walker.gd")

const PX := 96.0
## Seconds between two announcements of his arrival while the server has not accepted it.
const ANNOUNCE_EVERY := 1.0
## Seconds without a shot before he returns to the door.
const CALM := 15.0
## How far in front of the door he stands, in metres.
const STAND_OFF := 0.7

var _plan
var _crowd
var _make_avatar: Callable
var _workers := {}


class Worker:
	extends RefCounted
	var door: Node2D
	var avatar: Node2D
	var walker
	var home := Vector2.ZERO
	var stand := Vector2.ZERO
	var phase := "going"
	var timer := 0.0


func configure(plan, crowd, make_avatar: Callable) -> void:
	_plan = plan
	_crowd = crowd
	_make_avatar = make_avatar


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
			worker.phase = "fleeing"
			worker.timer = CALM
			worker.walker.go_to(worker.home)


func advance(delta: float, doors: Array, openness: Array, player: Vector2) -> void:
	for door: Node2D in doors:
		var server: Dictionary = door.server
		var worker: Worker = _workers.get(door.key)
		var broken: bool = door.broken != 0
		if worker == null:
			if broken and bool(server.get("worker_active", false)):
				_spawn(door, player)
			continue
		if not bool(server.get("worker_active", false)):
			_remove(door.key)
			continue
		if not broken and worker.phase != "leaving":
			worker.phase = "leaving"
			worker.walker.go_to(worker.home)
	for key: int in _workers.keys():
		var worker: Worker = _workers[key]
		worker.walker.advance(delta, _crowd.grid, openness, [])
		worker.avatar.position = worker.walker.position_m * PX
		worker.avatar.advance(delta, worker.walker.heading)
		var home_reached: bool = not worker.walker.walking()
		match worker.phase:
			"going":
				if home_reached:
					worker.phase = "at_door"
					worker.timer = 0.0
			"at_door":
				_announce(worker, delta)
			"fleeing":
				if home_reached:
					worker.phase = "waiting"
			"waiting":
				worker.timer -= delta
				if worker.timer <= 0.0:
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
	var home: Vector2 = door.centre
	var far := -1.0
	for room: String in rooms:
		var centre: Vector2 = _plan.centre_of(room)
		if centre != Vector2.ZERO and centre.distance_to(player) > far:
			far = centre.distance_to(player)
			home = centre
	var worker := Worker.new()
	worker.door = door
	worker.home = home
	var normal := Vector2.DOWN.rotated(door.rotation)
	if (home - door.centre).dot(normal) < 0.0:
		normal = -normal
	worker.stand = door.centre + normal * STAND_OFF
	worker.walker = Walker.new(0, home, _crowd.settings)
	worker.walker.go_to(worker.stand)
	worker.avatar = _make_avatar.call()
	worker.avatar.position = home * PX
	_workers[door.key] = worker


func _remove(key: int) -> void:
	var worker: Worker = _workers[key]
	if is_instance_valid(worker.avatar):
		worker.avatar.queue_free()
	_workers.erase(key)
