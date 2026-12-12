extends RefCounted
## The crew members walking in the view of the deck, and the character among them
## (specs/noyau/marche-de-l-equipage.md, 3.5): each frame every crew member takes its step against
## the positions of all the others already moved, so no two people come nearer than the gap; the
## one without the right of way steps aside.

const WalkGrid := preload("res://deck/walk_grid.gd")
const Walker := preload("res://deck/walker.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")

## The right of way of the character, above every crew member.
const CHARACTER_RANK := 4

var grid: WalkGrid
var settings: Dictionary
## The crew members by name.
var walkers := {}
var door_centres: Array = []
## The boxes of the narrow pieces of the plan, found the first time they are needed.
var _narrow_boxes: Array = []
var _narrow_known := false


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
	walker.handle = handle
	walker.go_to(point)
	return walker


## Keeps the walker `walker` of `name` across a rebuild of the plan, where it stands: it goes on
## from there with the new grid, never back to a first place.
func adopt(name: String, walker: Walker) -> void:
	walker.replan(settings)
	walkers[name] = walker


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
		# A passage too narrow for two people: one enters at a time, the others wait outside (3.5).
		var passage := _narrow_ahead(walker)
		if not passage.is_empty() and _room_of(walker.position_m) != str(passage.piece):
			if _passage_taken(name, walker, passage, character, with_character):
				var way: Vector2 = (passage.at as Vector2) - walker.position_m
				if way != Vector2.ZERO:
					walker.give_way(way, passage.at, grid, _positions_but(name, character, with_character))
				walker.advance(delta, grid, openness, others)
				continue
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


## The first narrow piece on the next leg of `walker`, with the point where it enters it; empty
## when the leg crosses none. A piece is narrow when two people cannot pass each other in it.
func _narrow_ahead(walker: Walker) -> Dictionary:
	if walker.path.is_empty():
		return {}
	var to: Vector2 = walker.path[0]
	if not _near_narrow(walker.position_m, to):
		return {}
	var steps := maxi(1, ceili(walker.position_m.distance_to(to) / 0.1))
	for i in steps + 1:
		var at := walker.position_m.lerp(to, float(i) / steps)
		var piece: Dictionary = grid.plan.piece_at(at)
		if _narrow(piece):
			return {"piece": str(piece.piece), "at": at}
	return {}


## Whether the leg from `from` to `to` may touch a narrow piece: most plans have none near it, and
## the leg is then not sampled at all.
func _near_narrow(from: Vector2, to: Vector2) -> bool:
	if not _narrow_known:
		_narrow_known = true
		for piece: Dictionary in grid.plan.pieces:
			if _narrow(piece):
				_narrow_boxes.append((piece.rect as Rect2).grow(0.2))
		if _narrow(grid.plan.nose_piece):
			var nose := Rect2(grid.plan.nose[0], Vector2.ZERO)
			for corner: Vector2 in grid.plan.nose:
				nose = nose.expand(corner)
			_narrow_boxes.append(nose.grow(0.2))
	if _narrow_boxes.is_empty():
		return false
	var leg := Rect2(from, Vector2.ZERO).expand(to)
	for box: Rect2 in _narrow_boxes:
		if box.intersects(leg, true):
			return true
	return false


## Whether `piece` is too narrow for two people to pass each other (3.5).
func _narrow(piece: Dictionary) -> bool:
	if piece.is_empty():
		return false
	var rect: Rect2 = piece.rect
	return minf(rect.size.x, rect.size.y) < 2.0 * float(settings.gap) + 2.0 * DeckPlan.RADIUS


## Whether the narrow `passage` is taken, so that `walker` waits outside: the character is in it,
## another crew member is in it, or another one waits to enter it and has the right of way.
func _passage_taken(name: String, walker: Walker, passage: Dictionary, character: Vector2,
		with_character: bool) -> bool:
	var piece := str(passage.piece)
	if with_character and _room_of(character) == piece:
		return true
	for other: String in walkers:
		if other == name:
			continue
		var mate: Walker = walkers[other]
		if _room_of(mate.position_m) == piece:
			return true
		if _narrow_ahead(mate).get("piece", "") == piece and not _ahead(walker, mate):
			return true
	return false


## The piece under `point`, or an empty name.
func _room_of(point: Vector2) -> String:
	return str(grid.plan.piece_at(point).get("piece", ""))


## Asks the crew members on the character's next step to step aside (3.5): the character has the
## right of way, so it is never stopped by them. In a passage too narrow for a step aside, the
## character still goes; the crew makes way when it can.
func lets_character_pass(from: Vector2, to: Vector2) -> void:
	var gap := float(settings.gap)
	for name: String in walkers:
		var walker: Walker = walkers[name]
		var apart := to.distance_to(walker.position_m)
		if apart < gap and apart < from.distance_to(walker.position_m):
			walker.give_way(to - from, from, grid, _positions_but(name, from, true))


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
