extends RefCounted
## Forced walking shares crew navigation. Its owner supplies the plan and relays observations.

signal progressed(module: int, x_mm: int, y_mm: int, arrived: bool)

const Walker := preload("res://deck/walker.gd")

var walker: Walker
var destination := Vector2.INF
var _plan
var _grid
var _coordinates
var _left := 0.0
var _last_room := ""
var _reported_arrival := false


func _init(plan, grid, coordinates, walk: Dictionary, start: Vector2, goal: Vector2) -> void:
	_plan = plan
	_grid = grid
	_coordinates = coordinates
	destination = goal
	walker = Walker.new(0, start, walk)
	walker.go_to(goal)


func advance(delta: float, openness: Array, crowd, detained: bool) -> void:
	if detained or _reported_arrival:
		return
	var before := walker.position_m
	# The restrained character retains the existing pedestrian right of way.
	walker.advance(delta, _grid, openness, [])
	crowd.lets_character_pass(before, walker.position_m)
	_left -= delta
	var room := str(_plan.piece_at(walker.position_m).get("piece", ""))
	var arrived := walker.position_m.distance_to(destination) <= Walker.REACHED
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
