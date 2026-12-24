extends RefCounted
## Forced walking shares crew navigation. Its owner supplies the plan and relays observations.

signal progressed(module: int, x_mm: int, y_mm: int, arrived: bool)
## The prisoner took a lift: the guards stand at `at` from now on.
signal lifted(at: Vector2)

const Walker := preload("res://deck/walker.gd")

var walker: Walker
var destination := Vector2.INF
var _plan
var _grid
var _coordinates
var _left := 0.0
var _last_room := ""
var _reported_arrival := false
var _walk: Dictionary
## The lifts still to take, in order, each a portal of the plan.
var _lifts: Array = []


func _init(plan, grid, coordinates, walk: Dictionary, start: Vector2, goal: Vector2,
		portals: Array = []) -> void:
	_plan = plan
	_grid = grid
	_coordinates = coordinates
	destination = goal
	_walk = walk
	_lifts = _lifts_between(str(plan.piece_at(start).get("piece", "")),
			str(plan.piece_at(goal).get("piece", "")), portals)
	walker = Walker.new(0, start, walk)
	walker.go_to(_next_stop())


func advance(delta: float, openness: Array, crowd, detained: bool) -> void:
	if detained or _reported_arrival:
		return
	var before := walker.position_m
	# The restrained character retains the existing pedestrian right of way.
	walker.advance(delta, _grid, openness, [])
	crowd.lets_character_pass(before, walker.position_m)
	if not _lifts.is_empty() and walker.position_m.distance_to(_lifts[0].at) <= Walker.REACHED:
		var there := Vector2(_lifts.pop_front().target)
		walker = Walker.new(0, there, _walk)
		walker.go_to(_next_stop())
		lifted.emit(there)
	_left -= delta
	var room := str(_plan.piece_at(walker.position_m).get("piece", ""))
	var arrived := _lifts.is_empty() and walker.position_m.distance_to(destination) <= Walker.REACHED
	if room.begins_with("port_") and (room != _last_room or arrived or _left <= 0):
		var local: Vector2i = _coordinates.local_from_point(room, walker.position_m)
		if local.x >= 0:
			progressed.emit(int(room.split("_")[1]), local.x, local.y, arrived)
			_last_room = room
			_left = 1.0
			_reported_arrival = arrived


func retry() -> void:
	_left = 0
	_reported_arrival = false


func _next_stop() -> Vector2:
	return destination if _lifts.is_empty() else Vector2(_lifts[0].at)


## The lifts on the way from one room to another with the fewest rooms; none on the same floor.
func _lifts_between(from: String, to: String, portals: Array) -> Array:
	var ways := {from: []}
	var pending: Array = [from]
	while not pending.is_empty():
		var room: String = pending.pop_front()
		if room == to:
			return ways[room]
		for door: Dictionary in _plan.doors:
			if room in door.between:
				var next := str(door.between[1] if door.between[0] == room else door.between[0])
				if not ways.has(next):
					ways[next] = ways[room]
					pending.append(next)
		for portal: Dictionary in portals:
			var next := str(portal.target_piece)
			if str(portal.piece) == room and not ways.has(next):
				ways[next] = ways[room] + [portal]
				pending.append(next)
	return []
