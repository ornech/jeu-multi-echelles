extends RefCounted
## Throwaway mock-up: the second crew member. It lives in the common space, cabin and passage, on a
## fixed round: a walk, a meal, a sleep. In the game its actions would come from the world, not from
## a script.

const Ship := preload("res://ship.gd")

const SPEED := 1.8
## Walking grid over the cabin and the passage.
const CELL := 0.1
const CELLS := Rect2i(50, 20, 40, 50)
## Two characters on foot do not come closer than this, in metres.
const GAP := 0.5
## Real seconds.
const EATING := 8.0
const SLEEPING := 14.0
const START := Vector2(8.2, 5.2)
const BESIDE_TABLE := Vector2(6.5, 3.35)

var ship: Ship
var position_m := START
## What it is doing, in a few words.
var status := ""
var carrying := false
## Lying behind the curtain, out of sight.
var asleep := false
## Seat taken at the table, or below zero.
var seat := -1
var heading := Vector2.ZERO
var _grid := AStarGrid2D.new()
var _steps: Array = []
var _path := PackedVector2Array()
var _wait := 0.0
var _round := 0
var _eaten := 0.0
var _blocked := 0.0
var _slipping := 0.0
var _berth := {}


func _init(vessel: Ship, delay := 0.0) -> void:
	ship = vessel
	_wait = delay
	_grid.region = CELLS
	_grid.cell_size = Vector2(CELL, CELL)
	_grid.diagonal_mode = AStarGrid2D.DIAGONAL_MODE_ONLY_IF_NO_OBSTACLES
	_grid.update()
	var open := []
	open.resize(Ship.DOORS.size())
	open.fill(1.0)
	for x in range(CELLS.position.x, CELLS.end.x):
		for y in range(CELLS.position.y, CELLS.end.y):
			_grid.set_point_solid(Vector2i(x, y), not ship.is_free(Vector2(x, y) * CELL, open))


## On its feet, so in the way of others.
func standing() -> bool:
	return not asleep and seat < 0


## Places to walk through from one point to another, empty if there is no way.
func path(from: Vector2, to: Vector2) -> PackedVector2Array:
	return _grid.get_point_path(_cell(from), _cell(to))


func advance(delta: float, openness: Array, other: Vector2, other_standing: bool) -> void:
	heading = Vector2.ZERO
	_slipping = maxf(_slipping - delta, 0.0)
	if _wait > 0.0:
		_wait -= delta
		return
	if _steps.is_empty():
		_plan()
	var step: Array = _steps[0]
	var done := true
	match step[0]:
		"say":
			status = step[1]
		"wait":
			_wait = step[1]
		"walk":
			done = _walk(delta, step[1], openness, other, other_standing)
		"do":
			# An act that can no longer be done drops the rest of the activity.
			if not (step[1] as Callable).call():
				_steps.clear()
				carrying = false
				return
		"eat":
			_eaten += delta
			_table().meals[seat] = clampf(1.0 - _eaten / EATING, 0.0, 1.0)
			done = _eaten >= EATING
	if done:
		_steps.pop_front()


func _walk(delta: float, to: Vector2, openness: Array, other: Vector2, other_standing: bool) -> bool:
	if _path.is_empty():
		_path = path(position_m, to)
		if _path.is_empty():
			return true
	var next := position_m.move_toward(_path[0], SPEED * delta)
	# A closed door: wait for it to slide away.
	if not ship.is_free(next, openness):
		return false
	var apart := next.distance_to(other)
	if other_standing and _slipping == 0.0 and apart < GAP \
			and apart < position_m.distance_to(other):
		# Give way, then squeeze past rather than wait for ever.
		_blocked += delta
		if _blocked > 1.5:
			_slipping = 1.2
		return false
	_blocked = 0.0
	if not next.is_equal_approx(position_m):
		heading = (next - position_m).normalized()
	position_m = next
	if position_m.distance_to(_path[0]) < 0.01:
		_path.remove_at(0)
	return _path.is_empty()


## The next activity of the round.
func _plan() -> void:
	match _round % 3:
		0:
			_steps = [["say", "va chercher un repas"], ["walk", _station("galley").point],
				["say", "prépare un repas"], ["wait", 1.2], ["do", _take_tray],
				["say", "passe à table"], ["walk", BESIDE_TABLE], ["do", _sit_down],
				["say", "mange"], ["eat"], ["do", _leave_table], ["wait", 0.8]]
		1:
			_steps = [["say", "va se coucher"], ["do", _choose_berth],
				["walk", Vector2.ZERO], ["do", _open_curtain], ["wait", 0.9], ["do", _lie_down],
				["say", "dort"], ["wait", SLEEPING], ["do", _get_up], ["say", "se lève"],
				["wait", 0.9], ["do", _close_curtain]]
		2:
			_steps = [["say", "fait un tour"], ["walk", Vector2(8.2, 5.4)], ["wait", 2.5],
				["walk", Vector2(5.6, 5.2)], ["wait", 2.0]]
	_round += 1


func _take_tray() -> bool:
	carrying = true
	return true


func _sit_down() -> bool:
	var table := _table()
	for i: int in [1, 0]:
		if table.seats[i] == "":
			seat = i
			table.seats[i] = "crew"
			table.meals[i] = 1.0
			table.opened = true
			position_m = ship.table_seats[i]
			carrying = false
			_eaten = 0.0
			return true
	return false


func _leave_table() -> bool:
	var table := _table()
	table.seats[seat] = ""
	table.meals[seat] = -1.0
	seat = -1
	position_m = BESIDE_TABLE
	# Fold the table behind oneself when nobody else is at it.
	table.opened = table.seats.any(func(who: String) -> bool: return who != "")
	return true


## Prefers the second berth, and takes the other one if it is taken.
func _choose_berth() -> bool:
	var found := ship.stations.filter(func(station: Dictionary) -> bool:
		return station.kind == "berth" and ship.props[station.prop].user == "")
	if found.is_empty():
		return false
	_berth = found[-1]
	for step: Array in _steps:
		if step[0] == "walk":
			step[1] = _berth.point
	return true


func _open_curtain() -> bool:
	var prop: Dictionary = ship.props[_berth.prop]
	if prop.user != "":
		return false
	prop.opened = true
	return true


func _lie_down() -> bool:
	var prop: Dictionary = ship.props[_berth.prop]
	if prop.user != "":
		return false
	prop.user = "crew"
	prop.opened = false
	asleep = true
	return true


func _get_up() -> bool:
	var prop: Dictionary = ship.props[_berth.prop]
	prop.user = ""
	prop.opened = true
	asleep = false
	return true


func _close_curtain() -> bool:
	ship.props[_berth.prop].opened = false
	return true


func _station(kind: String) -> Dictionary:
	return ship.stations.filter(func(station: Dictionary) -> bool: return station.kind == kind)[0]


func _table() -> Dictionary:
	return ship.prop_of("table")


## The free cell of the grid closest to a point.
func _cell(point: Vector2) -> Vector2i:
	var centre := Vector2i((point / CELL).round())
	var best := centre
	var distance := INF
	for x in range(-3, 4):
		for y in range(-3, 4):
			var cell := centre + Vector2i(x, y)
			if CELLS.has_point(cell) and not _grid.is_point_solid(cell) \
					and (Vector2(cell) * CELL).distance_to(point) < distance:
				best = cell
				distance = (Vector2(cell) * CELL).distance_to(point)
	return best
