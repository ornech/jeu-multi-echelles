extends RefCounted
## Local presentation of maintenance for props explicitly marked `repairable`.
## The shared contact state decides whether a prop is broken; the server validates each repair.

signal repair_requested(target: int, room: String, station: bool)
signal status_changed(broken: Dictionary, in_service: Dictionary)

const Walker := preload("res://deck/walker.gd")
const Avatar := preload("res://deck/avatar.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const PX := 96.0
const SPAWN_DELAY := 15.0

var _plan
var _crowd
var _make_avatar: Callable
var _workers := {}
var _waits := {}
var _contacts: Array = []
var _last_broken := {}
var _last_servicing := {}


class Worker:

	var target := 0
	var prop: Dictionary
	var avatar: Node2D
	var walker
	var phase := "going"
	var service_left := 0.0


func configure(plan, crowd, make_avatar: Callable) -> void:
	_plan = plan
	_crowd = crowd
	_make_avatar = make_avatar


func set_contacts(states: Array) -> void:
	_contacts = states


func clear() -> void:
	for worker: Worker in _workers.values():
		if is_instance_valid(worker.avatar):
			worker.avatar.queue_free()
	_workers.clear()
	_waits.clear()


func advance(delta: float, openness: Array) -> void:
	if _plan == null or _crowd == null:
		return
	var broken := {}
	for state: Dictionary in _contacts:
		if int(state.get("kind", 0)) == 7 and bool(state.get("broken", false)):
			broken[int(state.get("target", 0))] = true
	var eligible := {}
	for prop: Dictionary in _plan.props:
		if not bool(prop.get("repairable", false)):
			continue
		var target := DeckPlan.prop_contact_id(prop)
		if broken.has(target):
			eligible[target] = prop
			if not _workers.has(target):
				_waits[target] = float(_waits.get(target, SPAWN_DELAY)) - delta
				if float(_waits[target]) <= 0.0:
					_waits.erase(target)
					_spawn(target, prop)
		else:
			_waits.erase(target)
			if _workers.has(target):
				_remove(target)
	for target: int in _workers:
		if not eligible.has(target):
			continue
		var worker: Worker = _workers[target]
		worker.walker.advance(delta, _crowd.grid, openness, [])
		worker.avatar.position = worker.walker.position_m * PX
		var actor: Avatar = worker.avatar as Avatar
		if actor != null:
			actor.advance(delta, worker.walker.heading)
		if worker.phase == "going" and not worker.walker.walking():
			worker.phase = "waiting_result"
		if worker.phase == "retry":
			worker.service_left -= delta
			if worker.service_left <= 0.0:
				worker.phase = "waiting_result"
		if worker.phase == "waiting_result" and worker.service_left <= 0.0:
			worker.service_left = INF
			var room := str(worker.prop.get("piece", ""))
			repair_requested.emit(target, room, room.begins_with("port_"))
	_emit_status(broken)


func repair_result(target: int, accepted: bool) -> void:
	if not _workers.has(target):
		return
	if accepted:
		var worker: Worker = _workers[target]
		worker.phase = "complete"
	else:
		var worker: Worker = _workers[target]
		worker.phase = "retry"
		worker.service_left = 1.0


func _spawn(target: int, prop: Dictionary) -> void:
	var target_room := str(prop.get("piece", ""))
	var destination: Vector2 = prop.rect.get_center()
	var home := _service_room(target_room)
	var direction := (destination - home).normalized()
	if direction == Vector2.ZERO:
		direction = Vector2.RIGHT
	var half_extent := minf(prop.rect.size.x, prop.rect.size.y) * 0.5
	var stand := destination - direction * (half_extent + 0.28)
	var worker := Worker.new()
	worker.target = target
	worker.prop = prop
	worker.walker = Walker.new(0, home, _crowd.settings)
	worker.walker.go_to(stand)
	worker.avatar = _make_avatar.call()
	worker.avatar.position = home * PX
	worker.avatar.z_index = 9
	var technician := worker.avatar as Avatar
	if technician != null:
		technician.helmet_color = Color("fff000")
		technician.pose = "toolbox"
	_workers[target] = worker


func _service_room(target_room: String) -> Vector2:
	var service_rooms := []
	var other_rooms := []
	for piece: Dictionary in _plan.pieces:
		var name := str(piece.get("piece", ""))
		if name == target_room:
			continue
		var centre: Vector2 = piece.rect.get_center()
		if centre == Vector2.ZERO:
			continue
		other_rooms.append(centre)
		var category := str(piece.get("category", "")).to_lower()
		var kind := str(piece.get("kind", "")).to_lower()
		if category in ["service", "maintenance"] or kind in ["service", "maintenance"]:
			service_rooms.append(centre)
	var candidates: Array = service_rooms if not service_rooms.is_empty() else other_rooms
	if candidates.is_empty():
		return _plan.centre_of(target_room)
	var destination: Vector2 = _plan.centre_of(target_room)
	var home: Vector2 = candidates[0]
	for candidate: Vector2 in candidates:
		if candidate.distance_squared_to(destination) > home.distance_squared_to(destination):
			home = candidate
	return home


func _remove(target: int) -> void:
	var worker: Worker = _workers[target]
	if is_instance_valid(worker.avatar):
		worker.avatar.queue_free()
	_workers.erase(target)


func _emit_status(broken: Dictionary) -> void:
	var servicing := {}
	for target: int in _workers:
		if _workers[target].phase in ["waiting_result", "complete"]:
			servicing[target] = true
	if broken == _last_broken and servicing == _last_servicing:
		return
	_last_broken = broken.duplicate()
	_last_servicing = servicing.duplicate()
	status_changed.emit(broken, servicing)
