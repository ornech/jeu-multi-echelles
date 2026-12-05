extends RefCounted
## The crew members walking in the view of the deck, and the character among them
## (specs/noyau/marche-de-l-equipage.md, 3.5): each frame every crew member takes its step against
## the positions of all the others already moved, so no two people come nearer than the gap; the
## one without the right of way steps aside.

const WalkGrid := preload("res://deck/walk_grid.gd")
const Walker := preload("res://deck/walker.gd")

## The right of way of the character, above every crew member.
const CHARACTER_RANK := 4

var grid: WalkGrid
var settings: Dictionary
## The crew members by name.
var walkers := {}
var door_centres: Array = []


func _init(walk_grid: WalkGrid, walk: Dictionary, centres: Array) -> void:
	grid = walk_grid
	settings = walk
	door_centres = centres


## The crew member `name`, numbered `handle`: created standing at `start` the first time, then
## sent to `point`.
func send(name: String, handle: int, start: Vector2, point: Vector2) -> Walker:
	var walker: Walker = walkers.get(name)
	if walker == null:
		walker = Walker.new(handle, start, settings)
		walkers[name] = walker
	walker.go_to(point)
	return walker


func forget(name: String) -> void:
	walkers.erase(name)


## One frame for every crew member; `character` is where the character stands, when `with_character`.
func advance(delta: float, openness: Array, character: Vector2, with_character: bool) -> void:
	var names: Array = walkers.keys()
	for name: String in names:
		var walker: Walker = walkers[name]
		var others: Array = []
		var whose: Array = []
		if with_character:
			others.append(character)
			whose.append("")
		for other: String in names:
			if other != name:
				others.append((walkers[other] as Walker).position_m)
				whose.append(other)
		_clear_way(name, walker, character, with_character)
		var blocker := walker.advance(delta, grid, openness, others)
		if blocker < 0:
			continue
		var direction := (walker.path[0] - walker.position_m) if not walker.path.is_empty() else Vector2.ZERO
		var by: String = whose[blocker]
		if not by.is_empty() and _ahead(walker, walkers[by]):
			(walkers[by] as Walker).give_way(direction, walker.position_m, grid, _positions_but(by, character, with_character))
		else:
			walker.give_way(direction, others[blocker], grid, _positions_but(name, character, with_character))


## Whether the character may step from `from` to `to`: not when it comes nearer than the gap to a
## crew member, who then steps aside, the character having the right of way.
func lets_character_pass(from: Vector2, to: Vector2) -> bool:
	var gap := float(settings.gap)
	for name: String in walkers:
		var walker: Walker = walkers[name]
		var apart := to.distance_to(walker.position_m)
		if apart < gap and apart < from.distance_to(walker.position_m):
			walker.give_way(to - from, from, grid, _positions_but(name, from, true))
			return false
	return true


## Asks the crew members standing on the way of `walker`, within `yield_ahead` of it and without
## the right of way, to step aside before it reaches them (3.5).
func _clear_way(name: String, walker: Walker, character: Vector2, with_character: bool) -> void:
	if walker.path.is_empty():
		return
	var way: Vector2 = walker.path[0] - walker.position_m
	if way == Vector2.ZERO:
		return
	var end: Vector2 = walker.position_m + way.limit_length(float(settings.yield_ahead))
	for other: String in walkers:
		var standing: Walker = walkers[other]
		if other == name:
			continue
		var on_way := Geometry2D.get_closest_point_to_segment(standing.position_m, walker.position_m, end)
		var off := on_way.distance_to(standing.position_m)
		if standing.waiting_aside():
			# Stays aside until the other has passed.
			if off < float(settings.gap) + float(settings.side_steps.max()):
				standing.keep_aside()
			continue
		if standing.walking():
			continue
		if off < float(settings.gap) and _ahead(walker, standing):
			standing.give_way(way, on_way, grid, _positions_but(other, character, with_character))


## Every position held by a person other than the crew member `name`.
func _positions_but(name: String, character: Vector2, with_character: bool) -> Array:
	var found: Array = [character] if with_character else []
	for other: String in walkers:
		if other != name:
			found.append((walkers[other] as Walker).position_m)
	return found


## Whether `a` has the right of way over `b` (3.5): the higher rank, then the smaller number.
func _ahead(a: Walker, b: Walker) -> bool:
	var ra := a.rank(door_centres)
	var rb := b.rank(door_centres)
	return ra > rb or (ra == rb and a.handle < b.handle)
