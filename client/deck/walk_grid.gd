extends RefCounted
## The walking grid of a deck plan, every door open (specs/noyau/marche-de-l-equipage.md, 3.4): a
## cell is free when a person may stand at its centre. Paths are found on the grid, then smoothed
## into straight lines that touch no obstacle.

const DeckPlan := preload("res://deck/deck_plan.gd")

## Spacing of the samples checked along a straight line, in metres.
const SAMPLE := 0.05
## Keep obstacle cells off the collision boundary despite float rounding of world coordinates.
const CELL_CLEARANCE := 0.001
## Side of the squares of the obstacle index, in metres.
const BUCKET := 0.5
## No cell.
const NOWHERE := Vector2i(-1073741824, 0)

var plan: DeckPlan
var cell := 0.1
var _grid := AStarGrid2D.new()
var _region := Rect2i()
## The people a path is being searched around, and the distance it keeps from them.
var _people: Array = []
var _people_radius := 0.0
## The walls and solid props near each square of `BUCKET` metres, by square: `is_free` tests only
## these, every door open.
var _near: Dictionary = {}

func _init(deck: DeckPlan, cell_m: float) -> void:
	plan = deck
	cell = cell_m
	var bounds := Rect2()
	for piece: Dictionary in plan.pieces:
		bounds = piece.rect if bounds.size == Vector2.ZERO else bounds.merge(piece.rect)
	_region = Rect2i(_to_cell(bounds.position) - Vector2i.ONE,
			_to_cell(bounds.end) - _to_cell(bounds.position) + Vector2i(3, 3))
	_grid.region = _region
	_grid.cell_size = Vector2(cell, cell)
	_grid.diagonal_mode = AStarGrid2D.DIAGONAL_MODE_ONLY_IF_NO_OBSTACLES
	_grid.update()
	_grid.fill_solid_region(_region, true)
	for piece: Dictionary in plan.pieces:
		_fill(piece.rect, false, 0.0)
	for x in range(_region.position.x, _region.end.x):
		for y in range(_region.position.y, _region.end.y):
			var at := Vector2i(x, y)
			if plan.in_bridge_nose(_centre(at)):
				_grid.set_point_solid(at, false)
	for wall in plan.walls:
		_fill(wall, true, DeckPlan.RADIUS)
	for prop: Dictionary in plan.props:
		if prop.solid:
			_fill(prop.rect, true, DeckPlan.RADIUS)
	_index_obstacles()


func _index_obstacles() -> void:
	_near.clear()
	var obstacles: Array[Rect2] = plan.walls.duplicate()
	for prop: Dictionary in plan.props:
		if prop.solid:
			obstacles.append(prop.rect)
	for rect: Rect2 in obstacles:
		var grown := rect.grow(DeckPlan.RADIUS)
		for x in range(floori(grown.position.x / BUCKET), floori(grown.end.x / BUCKET) + 1):
			for y in range(floori(grown.position.y / BUCKET), floori(grown.end.y / BUCKET) + 1):
				var at := Vector2i(x, y)
				if not _near.has(at):
					_near[at] = []
				_near[at].append(rect)


## A changed room updates its obstacle cells only, preserving the large port grid.
func refresh_obstacles(area: Rect2) -> void:
	_index_obstacles()
	var begin := _to_cell(area.position) - Vector2i.ONE
	var end := _to_cell(area.end) + Vector2i.ONE
	var region := Rect2i(begin, end - begin + Vector2i.ONE).intersection(_region)
	_grid.fill_solid_region(region, true)
	for piece: Dictionary in plan.pieces:
		_fill(piece.rect, false, 0.0, region)
	if not plan.nose_piece.is_empty() and (plan.nose_piece.rect as Rect2).intersects(area):
		for x in range(region.position.x, region.end.x):
			for y in range(region.position.y, region.end.y):
				var at := Vector2i(x, y)
				if plan.in_bridge_nose(_centre(at)):
					_grid.set_point_solid(at, false)
	for wall: Rect2 in plan.walls:
		_fill(wall, true, DeckPlan.RADIUS, region)
	for prop: Dictionary in plan.props:
		if prop.solid:
			_fill(prop.rect, true, DeckPlan.RADIUS, region)



## Whether a person may stand at `point`, every door open.
func is_free(point: Vector2) -> bool:
	if plan.piece_at(point).is_empty():
		return false
	for rect: Rect2 in _near.get(Vector2i(floori(point.x / BUCKET), floori(point.y / BUCKET)), []):
		if point.clamp(rect.position, rect.end).distance_to(point) < DeckPlan.RADIUS:
			return false
	return true


## Whether the straight line from `a` to `b` touches no obstacle, every door open, nor the people
## of a path searched around them.
func is_clear(a: Vector2, b: Vector2) -> bool:
	var steps := maxi(1, ceili(a.distance_to(b) / SAMPLE))
	for i in steps + 1:
		var at := a.lerp(b, float(i) / steps)
		if not is_free(at):
			return false
		for other: Vector2 in _people:
			if at.distance_to(other) < _people_radius and a.distance_to(other) >= _people_radius:
				return false
	return true


## The grid path from `from` to `to`, cell centres in metres; empty when `to` is out of reach.
## `partial` gives instead the path to the reachable cell nearest `to`.
func grid_path(from: Vector2, to: Vector2, partial := false) -> PackedVector2Array:
	var a := _free_cell_near(from)
	var b := _free_cell_near(to) if not partial else _to_cell(to).clamp(_region.position, _region.end - Vector2i.ONE)
	if a == NOWHERE or b == NOWHERE:
		return PackedVector2Array()
	var found := PackedVector2Array()
	for at in _grid.get_id_path(a, b, partial):
		found.append(_centre(at))
	return found


## The smoothed path from `from` to `to`: the grid path, whose intermediate points are dropped
## while the straight line between their neighbours touches no obstacle. Empty when `to` is out
## of reach; `partial` ends instead at the reachable point nearest `to`.
func path(from: Vector2, to: Vector2, partial := false) -> PackedVector2Array:
	var cells := grid_path(from, to, partial)
	if cells.is_empty():
		return cells
	var points := PackedVector2Array([from])
	# Only the cells where the path turns: those of a straight run add nothing to the smoothing,
	# which tests a straight line to every point it may keep.
	for i in cells.size():
		if i == 0 or i == cells.size() - 1 \
				or not (cells[i] - cells[i - 1]).is_equal_approx(cells[i + 1] - cells[i]):
			points.append(cells[i])
	if not partial and is_free(to) and is_clear(cells[cells.size() - 1], to):
		points.append(to)
	return smooth(points)


## `points` with every intermediate point dropped whose neighbours see each other.
func smooth(points: PackedVector2Array) -> PackedVector2Array:
	if points.size() <= 2:
		return points
	var kept := PackedVector2Array([points[0]])
	var i := 0
	while i < points.size() - 1:
		var j := points.size() - 1
		while j > i + 1 and not is_clear(points[i], points[j]):
			j -= 1
		kept.append(points[j])
		i = j
	return kept


## The smoothed path from `from` to `to` going around the people standing at `others`: the cells
## within `radius` of each of them cost much more to cross, so the path avoids them when it can.
## The straight lines of the smoothing keep `radius` from them as well.
func path_around(from: Vector2, to: Vector2, others: Array, radius: float) -> PackedVector2Array:
	var weighted: Array[Vector2i] = []
	for other: Vector2 in others:
		var lo := _to_cell(other - Vector2(radius, radius)).clamp(_region.position, _region.end - Vector2i.ONE)
		var hi := _to_cell(other + Vector2(radius, radius)).clamp(_region.position, _region.end - Vector2i.ONE)
		for x in range(lo.x, hi.x + 1):
			for y in range(lo.y, hi.y + 1):
				var at := Vector2i(x, y)
				if _centre(at).distance_to(other) < radius and not _grid.is_point_solid(at):
					_grid.set_point_weight_scale(at, 100.0)
					weighted.append(at)
	_people = others
	_people_radius = radius
	var found := path(from, to)
	_people = []
	for at in weighted:
		_grid.set_point_weight_scale(at, 1.0)
	return found


func _fill(rect: Rect2, solid: bool, margin: float, limit := Rect2i()) -> void:
	var grown := rect.grow(margin + (CELL_CLEARANCE if solid else 0.0))
	var lo := Vector2i(ceili(grown.position.x / cell - 0.5), ceili(grown.position.y / cell - 0.5))
	var hi := Vector2i(floori(grown.end.x / cell - 0.5), floori(grown.end.y / cell - 0.5))
	lo = lo.clamp(_region.position, _region.end - Vector2i.ONE)
	hi = hi.clamp(_region.position, _region.end - Vector2i.ONE)
	if hi.x < lo.x or hi.y < lo.y:
		return
	var region := Rect2i(lo, hi - lo + Vector2i.ONE)
	if limit.has_area():
		region = region.intersection(limit)
	if region.has_area():
		_grid.fill_solid_region(region, solid)


## The free cell nearest `point`, searched in growing squares; a sentinel when none is close.
func _free_cell_near(point: Vector2) -> Vector2i:
	var start := _to_cell(point)
	for ring in 12:
		var best := NOWHERE
		var best_d := INF
		for dx in range(-ring, ring + 1):
			for dy in range(-ring, ring + 1):
				if maxi(absi(dx), absi(dy)) != ring:
					continue
				var at := start + Vector2i(dx, dy)
				if _region.has_point(at) and not _grid.is_point_solid(at):
					var d := _centre(at).distance_squared_to(point)
					if d < best_d:
						best_d = d
						best = at
		if best_d < INF:
			return best
	return NOWHERE


func _to_cell(point: Vector2) -> Vector2i:
	return Vector2i(floori(point.x / cell), floori(point.y / cell))


func _centre(at: Vector2i) -> Vector2:
	return (Vector2(at) + Vector2(0.5, 0.5)) * cell
