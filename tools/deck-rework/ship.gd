extends RefCounted
## Throwaway mock-up: the tiny vessel, its walls and what blocks the character.
## The plan has the shape of the `vessel` view (pieces and doors, in metres). Furniture is derived
## from each piece rectangle, so another rectangle gives another layout without new code.

const WALL := 0.24
const RADIUS := 0.26
const DOOR_PASSABLE := 0.6

const PIECES := [
	{"piece": "bridge", "kind": "bridge", "name": "PASSERELLE", "rect": Rect2(0.0, 1.0, 5.0, 6.0)},
	{"piece": "cabin", "kind": "cabin", "name": "CABINE", "rect": Rect2(5.0, 2.0, 4.0, 2.4)},
	{"piece": "passage", "kind": "passage", "name": "COURSIVE", "rect": Rect2(5.0, 4.4, 4.0, 2.6)},
	{"piece": "hold", "kind": "hold", "name": "SOUTE CARGO", "rect": Rect2(9.0, 0.0, 8.0, 8.0)},
	{"piece": "engine", "kind": "engine", "name": "SALLE DES MACHINES",
			"rect": Rect2(17.0, 1.0, 5.0, 6.0)},
]

## `axis` v: the door stands in the vertical wall x = line and spans y; h: the other way round.
const DOORS := [
	{"axis": "v", "line": 5.0, "lo": 5.0, "hi": 6.4},
	{"axis": "h", "line": 4.4, "lo": 6.3, "hi": 7.7},
	{"axis": "v", "line": 9.0, "lo": 5.0, "hi": 6.4},
	{"axis": "v", "line": 17.0, "lo": 3.3, "hi": 4.7},
]

const HULL := [
	Vector2(-2.0, 3.0), Vector2(-1.3, 1.9), Vector2(-0.3, 0.35), Vector2(8.3, 0.35),
	Vector2(8.8, -0.75), Vector2(17.3, -0.75), Vector2(18.1, 0.35), Vector2(22.0, 0.35),
	Vector2(22.9, 1.25), Vector2(22.9, 6.75), Vector2(22.0, 7.65), Vector2(18.1, 7.65),
	Vector2(17.3, 8.75), Vector2(8.8, 8.75), Vector2(8.3, 7.65), Vector2(-0.3, 7.65),
	Vector2(-1.3, 6.1), Vector2(-2.0, 5.0),
]

## The forward bay of the bridge, where the pilot sits: its deck runs from x = 0 into the bow.
const NOSE: Array[Vector2] = [Vector2(0.0, 2.0), Vector2(-0.9, 2.5), Vector2(-1.5, 3.2),
	Vector2(-1.5, 4.8), Vector2(-0.9, 5.5), Vector2(0.0, 6.0)]
## Segments of the bay that are glazed, by index of their first point.
const GLAZED := [1, 2, 3]
const NOSE_WALL := 0.2
## The bow wall of the bridge is open onto the bay.
const OPENING := {"axis": "v", "line": 0.0, "lo": 2.0, "hi": 6.0}
## The pilot's console, which follows the glazing.
const CONSOLE: Array[Vector2] = [Vector2(-0.86, 2.64), Vector2(-1.37, 3.24),
	Vector2(-1.37, 4.76), Vector2(-0.86, 5.36), Vector2(-0.58, 5.1), Vector2(-0.95, 4.62),
	Vector2(-0.95, 3.38), Vector2(-0.58, 2.9)]

var walls: Array[Rect2] = []
var props: Array = []
var pilot_seat := Vector2.ZERO
## Where the character may do something: `{kind, prop, point}`.
var stations: Array = []
## The two seats of the table.
var table_seats: Array[Vector2] = []
var pieces: Array = PIECES
var single_room := false


func _init(room := Rect2()) -> void:
	single_room = room.has_area()
	if single_room:
		pieces = [{"piece": "bridge", "kind": "bridge", "rect": room}]
	_build_walls()
	if single_room:
		return
	for piece: Dictionary in pieces:
		_furnish(piece.kind, piece.rect)


func piece_at(point: Vector2) -> Dictionary:
	if in_nose(point):
		return PIECES[0]
	for piece: Dictionary in pieces:
		if (piece.rect as Rect2).has_point(point):
			return piece
	return {}


func in_nose(point: Vector2) -> bool:
	return Geometry2D.is_point_in_polygon(point, PackedVector2Array(NOSE))


func door_rect(index: int) -> Rect2:
	var door: Dictionary = DOORS[index]
	var length: float = door.hi - door.lo
	if door.axis == "v":
		return Rect2(door.line - WALL * 0.5, door.lo, WALL, length)
	return Rect2(door.lo, door.line - WALL * 0.5, length, WALL)


## Whether the character may stand at `point`; `openness` gives each door from 0 to 1.
func is_free(point: Vector2, openness: Array) -> bool:
	var inside := in_nose(point)
	for i in NOSE.size() - 1:
		if _distance(point, NOSE[i], NOSE[i + 1]) < RADIUS + NOSE_WALL * 0.5:
			return false
	if Geometry2D.is_point_in_polygon(point, PackedVector2Array(CONSOLE)):
		return false
	for i in CONSOLE.size():
		if _distance(point, CONSOLE[i], CONSOLE[(i + 1) % CONSOLE.size()]) < RADIUS:
			return false
	for piece: Dictionary in PIECES:
		if (piece.rect as Rect2).has_point(point):
			inside = true
			break
	if not inside:
		return false
	for wall in walls:
		if _touches(wall, point):
			return false
	for prop: Dictionary in props:
		if prop.solid and _touches(prop.rect, point):
			return false
	for i in DOORS.size():
		if openness[i] < DOOR_PASSABLE and _touches(door_rect(i), point):
			return false
	return true


## One step, axis by axis, so the character slides along what it hits.
func step(from: Vector2, delta: Vector2, openness: Array) -> Vector2:
	var at := from
	if is_free(at + Vector2(delta.x, 0.0), openness):
		at.x += delta.x
	if is_free(at + Vector2(0.0, delta.y), openness):
		at.y += delta.y
	return at


func _distance(point: Vector2, a: Vector2, b: Vector2) -> float:
	return point.distance_to(Geometry2D.get_closest_point_to_segment(point, a, b))


func _touches(rect: Rect2, point: Vector2) -> bool:
	var nearest := point.clamp(rect.position, rect.end)
	return nearest.distance_to(point) < RADIUS


## Walls are the union of the piece edges, minus the doorways.
func _build_walls() -> void:
	var lines := {}
	for piece: Dictionary in pieces:
		var r: Rect2 = piece.rect
		_add_edge(lines, "v", r.position.x, r.position.y, r.end.y)
		_add_edge(lines, "v", r.end.x, r.position.y, r.end.y)
		_add_edge(lines, "h", r.position.y, r.position.x, r.end.x)
		_add_edge(lines, "h", r.end.y, r.position.x, r.end.x)
	for key: String in lines:
		var entry: Dictionary = lines[key]
		var spans: Array = entry.spans
		spans.sort_custom(func(a: Vector2, b: Vector2) -> bool: return a.x < b.x)
		var merged: Array = []
		for span: Vector2 in spans:
			if not merged.is_empty() and span.x <= merged[-1].y + 0.001:
				merged[-1] = Vector2(merged[-1].x, maxf(merged[-1].y, span.y))
			else:
				merged.append(span)
		for door: Dictionary in ([] if single_room else DOORS + [OPENING]):
			if door.axis != entry.axis or not is_equal_approx(door.line, entry.line):
				continue
			var cut: Array = []
			for span: Vector2 in merged:
				if door.hi <= span.x or door.lo >= span.y:
					cut.append(span)
					continue
				if door.lo > span.x:
					cut.append(Vector2(span.x, door.lo))
				if door.hi < span.y:
					cut.append(Vector2(door.hi, span.y))
			merged = cut
		for span: Vector2 in merged:
			var from := span.x - WALL * 0.5
			var length := span.y - span.x + WALL
			if entry.axis == "v":
				walls.append(Rect2(entry.line - WALL * 0.5, from, WALL, length))
			else:
				walls.append(Rect2(from, entry.line - WALL * 0.5, length, WALL))


func _add_edge(lines: Dictionary, axis: String, line: float, lo: float, hi: float) -> void:
	var key := "%s%.3f" % [axis, line]
	if not lines.has(key):
		lines[key] = {"axis": axis, "line": line, "spans": []}
	lines[key].spans.append(Vector2(lo, hi))


func _prop(kind: String, rect: Rect2, solid := true, variant := 0) -> void:
	# `user` is who lies in a berth; `seats` who sits at a table, and `meals` what is left on
	# each tray there, below zero without one.
	props.append({"kind": kind, "rect": rect, "solid": solid, "variant": variant,
			"open": 0.0, "opened": false, "user": "", "seats": ["", ""],
			"meals": [-1.0, -1.0]})


## Lets the character use the last prop from `point`.
func _station(kind: String, point: Vector2) -> void:
	stations.append({"kind": kind, "prop": props.size() - 1, "point": point})


## The first prop of a kind.
func prop_of(kind: String) -> Dictionary:
	for prop: Dictionary in props:
		if prop.kind == kind:
			return prop
	return {}


func _furnish(kind: String, r: Rect2) -> void:
	var left := r.position.x + WALL * 0.5
	var top := r.position.y + WALL * 0.5
	var right := r.end.x - WALL * 0.5
	var bottom := r.end.y - WALL * 0.5
	var mid := r.get_center()
	match kind:
		"bridge":
			pilot_seat = Vector2(-0.3, mid.y)
			_prop("seat", Rect2(pilot_seat - Vector2(0.4, 0.4), Vector2(0.8, 0.8)), false)
			_prop("bank", Rect2(left + 1.3, top, r.size.x - 2.1, 0.6))
			# The electrical panel is part of the upper bank.
			_station("power", Vector2(left + 2.75, top + 0.95))
			_prop("bank", Rect2(left + 1.3, bottom - 0.6, r.size.x - 2.1, 0.6), true, 1)
		"cabin":
			# Six berths in two stacks of three along the outer wall, a fold-down table on the end
			# wall, lockers and a wet unit on either side of the door.
			var half := (right - left) * 0.5
			for i in 2:
				_prop("berth", Rect2(left + i * half, top, half, 0.74), true, i)
				_station("berth", Vector2(left + (i + 0.5) * half, top + 1.05))
			_prop("table", Rect2(left, top + 0.76, 0.72, 0.9), false)
			_station("table", Vector2(left + 0.55, top + 1.2))
			table_seats = [Vector2(left + 0.92, top + 0.97), Vector2(left + 0.92, top + 1.45)]
			_prop("lockers", Rect2(left, bottom - 0.48, 1.05, 0.48))
			_prop("wetcell", Rect2(right - 0.96, bottom - 0.68, 0.96, 0.68))
		"passage":
			_prop("galley", Rect2(left + 0.5, bottom - 0.58, 2.2, 0.58))
			_station("galley", Vector2(left + 1.6, bottom - 0.95))
		"hold":
			_prop("marking", Rect2(left + 0.9, top + 2.35, r.size.x - 2.5, r.size.y - 4.9), false)
			_prop("container", Rect2(left + 0.7, top + 0.2, 2.7, 1.75), true, 0)
			_prop("container", Rect2(left + 3.8, top + 0.2, 2.7, 1.75), true, 1)
			_prop("container", Rect2(left + 1.7, bottom - 1.95, 2.7, 1.75), true, 2)
			_prop("container", Rect2(left + 4.8, bottom - 1.95, 2.7, 1.75), true, 0)
			_prop("crate", Rect2(right - 1.05, top + 0.2, 0.9, 0.9), true)
			_prop("crate", Rect2(right - 0.85, top + 1.2, 0.7, 0.7), true, 1)
		"engine":
			# What the history gives the shuttle: one tank, one reactor, two thrusters.
			_prop("tank", Rect2(left + 0.35, top + 0.1, 3.0, 1.4))
			_prop("reactor", Rect2(right - 2.0, mid.y - 0.7, 1.55, 1.6))
			_prop("thruster", Rect2(right - 0.65, top + 0.15, 0.65, 1.35), true, 0)
			_prop("thruster", Rect2(right - 0.65, bottom - 1.5, 0.65, 1.35), true, 1)
			_prop("post", Rect2(left + 0.55, bottom - 0.66, 1.9, 0.66))
			_station("engine", Vector2(left + 1.5, bottom - 1.05))
