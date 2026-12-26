extends RefCounted
## How low the guns of a turret may point in each direction, for no part of them to enter the hull
## it stands on: read once on the hull as it is drawn, whatever its class. No display.

const Hull := preload("res://pilot/hull.gd")
## The directions told apart, all around.
const BEARINGS := 72
## The side of the squares the hull around the turret is measured by, in metres.
const CELL_M := 0.25

static var _known := {}


## For each bearing, from the nose to starboard, the lowest elevation in radians. The eye the guns
## turn around is `eye_m` above the foot of the turret; `gunner` is the sheet of its post: the parts
## of its guns, its limits and the speed of its motors, which are to follow the stops.
static func around(vessel_class: String, eye_m: float, gunner: Dictionary) -> PackedFloat32Array:
	if not _known.has(vessel_class):
		_known[vessel_class] = _measured(vessel_class, eye_m, gunner)
	return _known[vessel_class]


## The stop at `yaw`, between those of the bearings around it.
static func at(stops: PackedFloat32Array, yaw: float) -> float:
	var place := fposmod(yaw / TAU, 1.0) * BEARINGS
	var index := int(place)
	return lerpf(stops[index % BEARINGS], stops[(index + 1) % BEARINGS], place - index)


static func _measured(vessel_class: String, eye_m: float, gunner: Dictionary) -> PackedFloat32Array:
	var limits: Array = gunner.pitch_deg
	var stops := PackedFloat32Array()
	stops.resize(BEARINGS)
	stops.fill(deg_to_rad(limits[0]))
	var parts: Array = gunner.gun_parts_m
	var reach := 0.0
	for part: Dictionary in parts:
		reach = maxf(reach, Vector2(part.to, part.half_width).length())
	var eye := Hull.mount(vessel_class) + Vector3(0, eye_m, 0)
	var heights := _heights(vessel_class, eye, reach)
	for index in BEARINGS:
		var yaw := TAU * index / BEARINGS
		var ahead := Vector2(sin(yaw), -cos(yaw))
		for cell: Vector2i in heights:
			var on := Vector2(cell) * CELL_M
			var along := on.dot(ahead)
			if along <= 0.0:
				continue
			var up: float = heights[cell]
			var across := absf(on.cross(ahead))
			var away := Vector2(along, up).length()
			for part: Dictionary in parts:
				if across > part.half_width or away < part.from or away > part.to:
					continue
				# Turned that far up, the bottom of the part just clears the point.
				stops[index] = maxf(stops[index],
						atan2(up, along) + asin(minf(part.below / away, 1.0)))
	return _followed(stops, gunner.traverse_deg_s, deg_to_rad(limits[1]))


## Stops the motors can follow while the turret turns at full speed.
static func _followed(stops: PackedFloat32Array, rates: Array,
		highest: float) -> PackedFloat32Array:
	var most := TAU / BEARINGS * float(rates[1]) / float(rates[0])
	for index in 2 * BEARINGS:
		var here := index % BEARINGS
		stops[here] = minf(maxf(stops[here], stops[here - 1] - most), highest)
	for index in range(2 * BEARINGS - 1, -1, -1):
		var here := index % BEARINGS
		stops[here] = maxf(stops[here], stops[(here + 1) % BEARINGS] - most)
	return stops


## The highest point of the hull in each square within `reach` metres of the eye, told from it.
static func _heights(vessel_class: String, eye: Vector3, reach: float) -> Dictionary:
	var heights := {}
	var hull := Hull.build(vessel_class, Color.WHITE, hash(vessel_class))
	hull.get_node(Hull.FLAMES).free()
	var within := AABB(Vector3(-reach, -INF, -reach), Vector3(2.0 * reach, INF, 2.0 * reach))
	within.position.y = -Hull.dimensions(vessel_class).y * 2.0
	within.size.y = -2.0 * within.position.y
	for part: MeshInstance3D in hull.find_children("*", "MeshInstance3D", true, false):
		var place := _in_hull(part, hull)
		var faces := part.mesh.get_faces()
		for index in range(0, faces.size(), 3):
			var a := place * faces[index] - eye
			var b := place * faces[index + 1] - eye
			var c := place * faces[index + 2] - eye
			if within.intersects(AABB(a, Vector3.ZERO).expand(b).expand(c)):
				_cover(heights, a, b, c, reach)
	hull.free()
	return heights


static func _in_hull(part: Node3D, hull: Node3D) -> Transform3D:
	var place := part.transform
	var above := part.get_parent()
	while above != hull:
		place = (above as Node3D).transform * place
		above = above.get_parent()
	return place


## Raises the squares a triangle covers: its corners, its edges, then its inside.
static func _cover(heights: Dictionary, a: Vector3, b: Vector3, c: Vector3, reach: float) -> void:
	for edge: Array in [[a, b], [b, c], [c, a]]:
		var kept := Geometry3D.segment_intersects_sphere(edge[0], edge[1], Vector3.ZERO, reach)
		var from: Vector3 = edge[0]
		var to: Vector3 = edge[1]
		if from.length() > reach and to.length() > reach and kept.is_empty():
			continue
		var steps := ceili(Vector2(to.x - from.x, to.z - from.z).length() / CELL_M)
		for step in steps + 1:
			_raise(heights, from.lerp(to, step / maxf(steps, 1.0)), reach)
	var low := Vector2(minf(a.x, minf(b.x, c.x)), minf(a.z, minf(b.z, c.z))).max(-Vector2.ONE * reach)
	var high := Vector2(maxf(a.x, maxf(b.x, c.x)), maxf(a.z, maxf(b.z, c.z))).min(Vector2.ONE * reach)
	var normal := (b - a).cross(c - a)
	if absf(normal.y) < 0.000001:
		return
	for column in range(ceili(low.x / CELL_M), floori(high.x / CELL_M) + 1):
		for row in range(ceili(low.y / CELL_M), floori(high.y / CELL_M) + 1):
			var on := Vector2(column, row) * CELL_M
			if Geometry2D.point_is_inside_triangle(on, Vector2(a.x, a.z), Vector2(b.x, b.z),
					Vector2(c.x, c.z)):
				var up := a.y - (normal.x * (on.x - a.x) + normal.z * (on.y - a.z)) / normal.y
				_raise(heights, Vector3(on.x, up, on.y), reach)


static func _raise(heights: Dictionary, point: Vector3, reach: float) -> void:
	if Vector2(point.x, point.z).length() > reach:
		return
	var cell := Vector2i(roundi(point.x / CELL_M), roundi(point.z / CELL_M))
	heights[cell] = maxf(heights.get(cell, -INF), point.y)
