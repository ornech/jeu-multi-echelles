extends RefCounted
## The loading ground at the foot of a cargo ramp, in metres: the places of the containers to
## load, the pad of the delivered ones, and the ground the character walks on around them. All of
## it follows from the hatch of the vessel and from what stands around it, never from a fixed
## rectangle, so that every container is within reach whatever the vessel and the dock.

const DeckPlan := preload("res://deck/deck_plan.gd")
## Between the ramp and the containers, then between two rows of them.
const FOOT_GAP := 0.6
const ROW_GAP := 1.4
## Between two neighbours, and half the aisle left free in the axis of the ramp.
const SIDE_GAP := 0.4
const HALF_AISLE := 0.6
## Clear ground kept around a container, from walls and gangways.
const CLEARANCE := 0.25
## Ground to walk on around the containers.
const WALK_MARGIN := 1.3
const COLUMNS := 8
const ROWS := 3
const PAD_PLACES := 2

var outward := Vector2.DOWN
var across := Vector2.RIGHT
var crate := Vector2.ONE
## Centres of the places of the containers to load, nearest the ramp first.
var places: Array[Vector2] = []
var pad := Rect2()
## Centres of the places of the pad.
var pad_places: Array[Vector2] = []
var walkable := Rect2()
var _solids: Array[Rect2] = []


## `solids` are the rooms and gangways around; `count` places at least are kept off the pad.
func _init(hatch: Rect2, way: Vector2, ramp_length: float, crate_size: Vector2, count: int,
		solids: Array[Rect2]) -> void:
	outward = way
	across = Vector2(absf(way.y), absf(way.x))
	crate = crate_size
	_solids = solids
	var foot := hatch.get_center() + way * (absf(hatch.size.dot(way)) * 0.5 + ramp_length + FOOT_GAP
			+ _deep() * 0.5)
	var all := _places_from(foot)
	var kept := all.slice(0, maxi(count, 1))
	_find_pad(foot, kept)
	for place in all:
		if not pad.intersects(_rect_at(place).grow(CLEARANCE)):
			places.append(place)
	walkable = Rect2(hatch.get_center() + way * ramp_length * 0.7, Vector2.ZERO).expand(foot)
	_enclose(pad)
	for place in places.slice(0, maxi(count, 1)):
		reach(place)


## The ground walked on goes all around the container that stands at `place`.
func reach(place: Vector2) -> void:
	_enclose(_rect_at(place))


func _enclose(rect: Rect2) -> void:
	walkable = walkable.merge(rect.grow_individual(_margin(Vector2.LEFT), _margin(Vector2.UP),
			_margin(Vector2.RIGHT), _margin(Vector2.DOWN)))


## No margin back towards the hull: the ground starts on the ramp.
func _margin(side: Vector2) -> float:
	return 0.0 if side.dot(outward) < -0.5 else WALK_MARGIN


func _wide() -> float:
	return crate.dot(across)


func _deep() -> float:
	return absf(crate.dot(outward))


func _rect_at(centre: Vector2) -> Rect2:
	return Rect2(centre - crate * 0.5, crate)


func covers(point: Vector2) -> bool:
	if not walkable.has_point(point):
		return false
	for solid in _solids:
		if solid.grow(DeckPlan.RADIUS).has_point(point):
			return false
	return true


func _free(rect: Rect2) -> bool:
	for solid in _solids:
		if solid.intersects(rect.grow(CLEARANCE)):
			return false
	return true


func _places_from(foot: Vector2) -> Array[Vector2]:
	var free: Array[Vector2] = []
	var first: Array[Vector2] = []
	for row in ROWS:
		for column in COLUMNS:
			for side: float in [1.0, -1.0]:
				var centre := foot + outward * row * (_deep() + ROW_GAP) \
						+ across * side * (HALF_AISLE + _wide() * 0.5 + column * (_wide() + SIDE_GAP))
				if first.size() < 2:
					first.append(centre)
				if _free(_rect_at(centre)):
					free.append(centre)
	return free if not free.is_empty() else first


## The pad lies on the nearest free ground beside the places kept, else on the next row.
func _find_pad(foot: Vector2, kept: Array[Vector2]) -> void:
	var span := PAD_PLACES * _wide() + (PAD_PLACES + 1) * SIDE_GAP
	var size := across * span + outward.abs() * (_deep() + SIDE_GAP * 2.0)
	var centre := foot + outward * (_deep() + ROW_GAP + SIDE_GAP * 2.0)
	var found := false
	for row in ROWS:
		for step in 60:
			for side: float in [1.0, -1.0]:
				var tried := foot + outward * row * (_deep() + ROW_GAP + SIDE_GAP * 2.0) \
						+ across * side * step * 0.5
				var rect := Rect2(tried - size * 0.5, size)
				if not found and _free(rect) and not kept.any(func(place: Vector2) -> bool:
						return rect.intersects(_rect_at(place).grow(CLEARANCE * 2.0))) \
						and (row > 0 or absf(step * 0.5) > span * 0.5 + HALF_AISLE):
					centre = tried
					found = true
		if found:
			break
	pad = Rect2(centre - size * 0.5, size)
	for index in PAD_PLACES:
		pad_places.append(centre + across * (index - (PAD_PLACES - 1) * 0.5) * (_wide() + SIDE_GAP))


## Where a vehicle that serves `at` comes from: along the row, on the side with the longest clear
## run, at most `length` away; `side_room` is what it takes across its way beyond the container.
func way_in(at: Vector2, length: float, side_room: float) -> Vector2:
	var body_size := across * _wide() + outward.abs() * (_deep() + side_room)
	var best := at
	for side: float in [1.0, -1.0]:
		var reached := at
		for step in int(length / 0.5):
			var next := at + across * side * (step + 1) * 0.5
			var body := Rect2(next - body_size * 0.5, body_size)
			if _solids.any(func(solid: Rect2) -> bool: return solid.intersects(body)):
				break
			reached = next
		if reached.distance_to(at) > best.distance_to(at) + 0.1:
			best = reached
	return best
