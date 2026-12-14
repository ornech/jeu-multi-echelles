extends RefCounted
## The rooms, walls and doorways of one port of a layout (specs/noyau/visite-d-un-port.md), built
## from the module scenes of `res://lieux`. All lengths are metres.

const PX := 96.0
const WALL := 0.24
const RADIUS := 0.26
## Longest move tried at once, so that no wall is jumped over.
const STRIDE := 0.1
const BUCKET := 4.0
const EPSILON := 0.001

## `{rect: Rect2, role: String}` of each room.
var rooms: Array = []
## `{function: String, centre: Vector2}` of each module, the first being the centre of the port.
var modules: Array = []
var walls: Array[Rect2] = []
## `{axis: "v" | "h", line: float, lo: float, hi: float}` of each open doorway.
var doorways: Array = []
var bounds := Rect2()
var _buckets := {}


## `port` is one entry of the `bases` of a layout.
func _init(port: Dictionary) -> void:
	for placed: Dictionary in port.modules:
		_add_module(placed)
	_build_walls()


func is_free(point: Vector2) -> bool:
	for wall: Rect2 in _buckets.get(Vector2i((point / BUCKET).floor()), []):
		var nearest := point.clamp(wall.position, wall.end)
		if point.distance_squared_to(nearest) < RADIUS * RADIUS:
			return false
	return true


func in_a_room(point: Vector2) -> bool:
	return rooms.any(func(room: Dictionary) -> bool: return (room.rect as Rect2).has_point(point))


## Where a person at `from` ends after moving by `delta`: it slides along the walls.
func step(from: Vector2, delta: Vector2) -> Vector2:
	var at := from
	var count := maxi(ceili(delta.length() / STRIDE), 1)
	var part := delta / count
	for i in count:
		for move: Vector2 in [part, Vector2(part.x, 0.0), Vector2(0.0, part.y)]:
			if is_free(at + move):
				at += move
				break
	return at


func _add_module(placed: Dictionary) -> void:
	var rect := _millimetres(placed.rect)
	var turns := int(placed.turns) % 4
	var scene: PackedScene = load("res://lieux/%s.tscn" % str(placed.module))
	var root := scene.instantiate()
	var size := Vector2(rect.size.y, rect.size.x) if turns % 2 == 1 else rect.size
	var pieces := {}
	var doors: Array = []
	for child in root.get_children():
		if not child is Control:
			continue
		var local := Rect2(child.offset_left, child.offset_top,
				child.offset_right - child.offset_left, child.offset_bottom - child.offset_top)
		local = _turned(Rect2(local.position / PX, local.size / PX), size, turns)
		local.position += rect.position
		if "genre" in child:
			pieces[str(child.name)] = local
			rooms.append({"rect": local, "role": str(placed.role)})
		elif "between" in child:
			doors.append({"rect": local, "between": child.between})
	root.free()
	modules.append({"function": str(placed.function), "centre": rect.get_center()})
	bounds = rect if modules.size() == 1 else bounds.merge(rect)
	var joined: Array = placed.doors.map(func(at: Array) -> Vector2:
		return Vector2(float(at[0]), float(at[1])) / 1000.0)
	for door: Dictionary in doors:
		var names: PackedStringArray = door.between
		if names.size() == 2:
			_open_between(pieces[names[0]], pieces[names[1]], door.rect)
		else:
			_open_outside(rect, door.rect, joined)


## An exterior door is open when its side of the module carries a joined connector.
func _open_outside(module: Rect2, door: Rect2, joined: Array) -> void:
	var centre := door.get_center()
	for side: Array in [["v", module.position.x, door.position.x], ["v", module.end.x, door.end.x],
			["h", module.position.y, door.position.y], ["h", module.end.y, door.end.y]]:
		if absf(side[1] - side[2]) > EPSILON:
			continue
		var vertical: bool = side[0] == "v"
		var connector := Vector2(side[1], centre.y) if vertical else Vector2(centre.x, side[1])
		if joined.any(func(at: Vector2) -> bool: return at.distance_to(connector) < EPSILON):
			_add_doorway(side[0], side[1], door)


## An interior door opens the edge its two pieces share.
func _open_between(a: Rect2, b: Rect2, door: Rect2) -> void:
	for edge: Array in [["v", a.position.x, b.end.x], ["v", a.end.x, b.position.x],
			["h", a.position.y, b.end.y], ["h", a.end.y, b.position.y]]:
		if absf(edge[1] - edge[2]) < EPSILON:
			_add_doorway(edge[0], edge[1], door)


func _add_doorway(axis: String, line: float, door: Rect2) -> void:
	var lo := door.position.y if axis == "v" else door.position.x
	var hi := door.end.y if axis == "v" else door.end.x
	doorways.append({"axis": axis, "line": line, "lo": lo, "hi": hi})


## `local` inside a module of `size`, after `turns` clockwise quarter turns.
func _turned(local: Rect2, size: Vector2, turns: int) -> Rect2:
	for i in turns:
		local = Rect2(size.y - local.end.y, local.position.x, local.size.y, local.size.x)
		size = Vector2(size.y, size.x)
	return local


func _millimetres(values: Array) -> Rect2:
	return Rect2(float(values[0]) / 1000.0, float(values[1]) / 1000.0,
			float(values[2]) / 1000.0, float(values[3]) / 1000.0)


## The edges of the rooms, merged line by line, minus the doorways.
func _build_walls() -> void:
	var lines := {}
	for room: Dictionary in rooms:
		var r: Rect2 = room.rect
		_add_edge(lines, "v", r.position.x, r.position.y, r.end.y)
		_add_edge(lines, "v", r.end.x, r.position.y, r.end.y)
		_add_edge(lines, "h", r.position.y, r.position.x, r.end.x)
		_add_edge(lines, "h", r.end.y, r.position.x, r.end.x)
	for entry: Dictionary in lines.values():
		var spans: Array = entry.spans
		spans.sort_custom(func(a: Vector2, b: Vector2) -> bool: return a.x < b.x)
		var merged: Array = []
		for span: Vector2 in spans:
			if not merged.is_empty() and span.x <= merged[-1].y + EPSILON:
				merged[-1] = Vector2(merged[-1].x, maxf(merged[-1].y, span.y))
			else:
				merged.append(span)
		for door: Dictionary in doorways:
			if door.axis != entry.axis or absf(door.line - entry.line) > EPSILON:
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
				_add_wall(Rect2(entry.line - WALL * 0.5, from, WALL, length))
			else:
				_add_wall(Rect2(from, entry.line - WALL * 0.5, length, WALL))


func _add_edge(lines: Dictionary, axis: String, line: float, lo: float, hi: float) -> void:
	var key := "%s%.3f" % [axis, line]
	if not lines.has(key):
		lines[key] = {"axis": axis, "line": line, "spans": []}
	lines[key].spans.append(Vector2(lo, hi))


func _add_wall(wall: Rect2) -> void:
	walls.append(wall)
	var reach := wall.grow(RADIUS)
	var first := Vector2i((reach.position / BUCKET).floor())
	var last := Vector2i((reach.end / BUCKET).floor())
	for x in range(first.x, last.x + 1):
		for y in range(first.y, last.y + 1):
			if not _buckets.has(Vector2i(x, y)):
				_buckets[Vector2i(x, y)] = []
			_buckets[Vector2i(x, y)].append(wall)
