extends RefCounted
## One crew member walking in the view of the deck (specs/noyau/marche-de-l-equipage.md, 3.2 to
## 3.5): it walks at the display speed along a smoothed path to the point it is given, keeps its
## distance from every other person standing, gives way or goes round, and stops at the nearest
## reachable point when its destination is out of reach. The world only knows its room.

const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")

## How near a point counts as reached, in metres.
const REACHED := 0.02

var handle := 0
var position_m := Vector2.ZERO
var target := Vector2.ZERO
## The direction of the last step, zero when it did not move.
var heading := Vector2.ZERO
## Its destination was out of reach: it walks to, or stands at, the nearest reachable point.
var stopped_short := false
var path := PackedVector2Array()
## The walking settings of `client/data/bord.json` (`walk`).
var settings: Dictionary
var _blocked := 0.0
var _hold := 0.0
var _out_of_reach := -1.0
var _retry := 0.0
var _detour := false
## The point last asked by `go_to`; `target` differs when it was out of reach.
var _asked := Vector2.ZERO


func _init(number: int, at: Vector2, walk: Dictionary) -> void:
	handle = number
	position_m = at
	target = at
	_asked = at
	settings = walk


## Walk to `point` from where it stands now.
func go_to(point: Vector2) -> void:
	if point.is_equal_approx(_asked):
		return
	_asked = point
	target = point
	path = PackedVector2Array()
	stopped_short = false
	_out_of_reach = -1.0
	_blocked = 0.0
	_hold = 0.0
	_detour = false


## Goes on from where it stands under the settings of a rebuilt plan: the path is searched again
## on the new grid, the destination kept. Nothing teleports (3.3).
func replan(walk: Dictionary) -> void:
	settings = walk
	path = PackedVector2Array()
	_out_of_reach = -1.0
	_blocked = 0.0
	_hold = 0.0
	_detour = false


## Stops where it stands, forgetting its destination: a crew member hidden by the display waits
## there instead of walking on alone until it comes back.
func stop() -> void:
	path = PackedVector2Array()
	target = position_m
	_asked = position_m
	stopped_short = false
	_out_of_reach = -1.0
	_blocked = 0.0
	_hold = 0.0
	_detour = false


## Whether it is on its way somewhere.
func walking() -> bool:
	return not path.is_empty() or position_m.distance_to(target) > REACHED


## Its right of way (3.5): 3 walking to a door, 2 walking, 1 stopped; the character has 4.
func rank(door_centres: Array) -> int:
	if not walking() or _hold > 0.0:
		return 1
	if not path.is_empty():
		for centre: Vector2 in door_centres:
			if path[0].distance_to(centre) < float(settings.door_near):
				return 3
	return 2


## One frame. `others` are the positions of the other people standing; returns the index of the
## one that blocks the next step, or -1.
func advance(delta: float, grid: WalkGrid, openness: Array, others: Array) -> int:
	heading = Vector2.ZERO
	if _hold > 0.0:
		_hold -= delta
		return -1
	if path.is_empty():
		if position_m.distance_to(target) <= REACHED:
			return -1
		if not _find_path(delta, grid):
			return -1
	var gap := float(settings.gap)
	var next := position_m.move_toward(path[0], float(settings.speed) * delta)
	# A closed door: wait for it to slide away, it opens as one comes near.
	if not grid.plan.is_free(next, openness):
		return -1
	for i in others.size():
		var other: Vector2 = others[i]
		var apart := next.distance_to(other)
		if apart < gap and apart < position_m.distance_to(other):
			_blocked += delta
			if _blocked > float(settings.blocked_seconds):
				# Blocked too long: go round the other, held for an obstacle.
				_blocked = 0.0
				var around := grid.path_around(position_m, target, [other], gap + DeckPlan.RADIUS)
				if not around.is_empty():
					path = around
					_pop_reached()
			return i
	_blocked = 0.0
	heading = (next - position_m).normalized() if not next.is_equal_approx(position_m) else Vector2.ZERO
	position_m = next
	_pop_reached()
	if path.is_empty() and _detour:
		# Stepped aside: let the other pass before going on.
		_detour = false
		_hold = float(settings.give_way_seconds)
	return -1


## Steps aside, out of the way of the person at `from` (3.5): a side step of the settings, or a
## shorter one when the passage is narrow, and if none fits, a step back. It never comes nearer
## than the gap to `others`; it waits when no free point at all is in reach.
func give_way(direction: Vector2, from: Vector2, grid: WalkGrid, others: Array) -> void:
	if _detour or _hold > 0.0 or direction == Vector2.ZERO:
		return
	var gap := float(settings.gap)
	var way := direction.normalized()
	var side := way.orthogonal()
	if side.dot(position_m - from) < 0.0:
		side = -side
	# First the side of the settings, then shorter side steps, then the diagonals back and
	# straight back: a narrow passage may only leave room behind.
	var ways: Array = [side, -side, way.rotated(PI * 0.75), way.rotated(-PI * 0.75), -way]
	var lengths: Array = (settings.side_steps as Array).duplicate()
	var shorter := float(settings.side_steps.max())
	while shorter > 0.15:
		shorter = snappedf(shorter - 0.1, 0.01)
		lengths.append(shorter)
	var apart_now := position_m.distance_to(from)
	for length: float in lengths:
		for one: Vector2 in ways:
			var aside: Vector2 = position_m + one * length
			# A step aside must not walk into the person it avoids, and must leave it when it
			# stands where it is (the call that clears a path gives its own position as `from`).
			if apart_now > 0.05 and aside.distance_to(from) <= apart_now:
				continue
			if not grid.is_clear(position_m, aside):
				continue
			var room := true
			for other: Vector2 in others:
				if aside.distance_to(other) < gap:
					room = false
			if room:
				path = PackedVector2Array([aside])
				_detour = true
				return
	_hold = float(settings.give_way_seconds)


## Whether it stepped aside and waits for the other to pass before going back (3.5).
func waiting_aside() -> bool:
	return _hold > 0.0 and path.is_empty() and position_m.distance_to(target) > REACHED


## Waits aside a while longer: the other has not passed yet.
func keep_aside() -> void:
	_hold = float(settings.give_way_seconds)


func _find_path(delta: float, grid: WalkGrid) -> bool:
	if _out_of_reach >= 0.0:
		_out_of_reach += delta
		_retry -= delta
		if _retry > 0.0:
			return false
	path = grid.path(position_m, target)
	if not path.is_empty():
		_out_of_reach = -1.0
		_pop_reached()
		return not path.is_empty()
	if _out_of_reach < 0.0:
		_out_of_reach = 0.0
	_retry = float(settings.retry_seconds)
	if _out_of_reach < float(settings.give_up_seconds):
		return false
	# Out of reach for good: stop at the reachable point nearest the destination (3.4).
	stopped_short = true
	path = grid.path(position_m, target, true)
	var nearest := path[path.size() - 1] if not path.is_empty() else position_m
	push_warning("crew %d: destination %s out of reach, stopped at %s" % [handle, target, nearest])
	target = nearest
	_out_of_reach = -1.0
	_pop_reached()
	return not path.is_empty()


func _pop_reached() -> void:
	while not path.is_empty() and position_m.distance_to(path[0]) <= REACHED:
		path.remove_at(0)
