extends RefCounted
## Builds the plates, the machinery, the tubes and the frames that vessels, stations and bases are made
## of, in one mesh. Lengths are in metres; every face names a layer of the surfaces drawn by
## tools/build_structure_textures.py. What is added stands in `frame`.

const PAINT := preload("res://pilot/structure.gdshader")
const TONE := preload("res://pilot/structure_tone.png")
const SHAPE := preload("res://pilot/structure_shape.png")
## The layers.
const PLATING := 0
const MACHINERY := 1
const DECKS := 2
const CONTAINER := 3
const CELLS := 4
const SLABS := 5
const STEEL := Color(0.30, 0.31, 0.33)
const DARK := Color(0.13, 0.135, 0.15)
## The breadth in metres of the widest tube told in its colour.
const BAR_M := 3.0

var frame := Transform3D.IDENTITY
var random := RandomNumberGenerator.new()
## The metres an image of each layer covers.
var tiles := [16.0, 10.0, 48.0, 1.0, 12.0, 32.0]
## The side of the armour plates laid by `armour`, in metres, and how thick they are.
var plate := 4.0
var thickness := 0.18

var _points := PackedVector3Array()
var _normals := PackedVector3Array()
var _tangents := PackedFloat32Array()
var _colours := PackedColorArray()
var _places := PackedVector2Array()
var _layers := PackedVector2Array()
var _order := PackedInt32Array()
var _shift := Vector2.ZERO


func _init(seed_value: int) -> void:
	random.seed = seed_value


func is_empty() -> bool:
	return _points.is_empty()


## The parts so far, as one mesh.
func mesh() -> ArrayMesh:
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = _points
	arrays[Mesh.ARRAY_NORMAL] = _normals
	arrays[Mesh.ARRAY_TANGENT] = _tangents
	arrays[Mesh.ARRAY_COLOR] = _colours
	arrays[Mesh.ARRAY_TEX_UV] = _places
	arrays[Mesh.ARRAY_TEX_UV2] = _layers
	arrays[Mesh.ARRAY_INDEX] = _order
	var built := ArrayMesh.new()
	if not _points.is_empty():
		built.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return built


## The paint of what is built.
static func paint(shader: Shader = PAINT) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = shader
	material.set_shader_parameter("tone", TONE)
	material.set_shader_parameter("shape", SHAPE)
	return material


## A flat face, its corners counter-clockwise seen from outside, `shine` for what shines by itself;
## `fit` lays the whole image on it.
func face(a: Vector3, b: Vector3, c: Vector3, d: Vector3, layer: int, colour: Color, shine := 0.0,
		fit := false) -> void:
	var normal := (c - a).cross(d - b)
	if normal.length_squared() < 1e-12:
		return
	normal = (frame.basis * normal).normalized()
	var corners: Array[Vector3] = [frame * a, frame * b, frame * c, frame * d]
	var along := (corners[1] - corners[0]) + (corners[2] - corners[3])
	along = (along - normal * along.dot(normal)).normalized()
	var up := normal.cross(along)
	# The dirt runs down on both sides.
	if up.y < -0.1 and not fit:
		along = -along
		up = -up
	var tile: float = tiles[layer]
	var first := _points.size()
	for index in 4:
		var at: Vector3 = corners[index]
		_points.append(at)
		_normals.append(normal)
		_tangents.append_array([along.x, along.y, along.z, 1.0])
		_colours.append(colour)
		_layers.append(Vector2(layer, shine))
		if fit:
			_places.append(Vector2(1.0 if index == 1 or index == 2 else 0.0, 1.0 if index < 2 else 0.0))
		else:
			_places.append(Vector2(at.dot(along), -at.dot(up)) / tile + _shift)
	_order.append_array([first, first + 2, first + 1, first, first + 3, first + 2])


## A block of `size` around `at`, its upper edges bevelled by `bevel`.
func block(at: Vector3, size: Vector3, layer: int, colour: Color, bevel := 0.0, shine := 0.0,
		fit := false) -> void:
	var h := size / 2.0
	var low := at - Vector3(0, h.y, 0)
	var high := at + Vector3(0, h.y - bevel, 0)
	var foot: Array[Vector3] = [low + Vector3(-h.x, 0, h.z), low + Vector3(h.x, 0, h.z),
			low + Vector3(h.x, 0, -h.z), low + Vector3(-h.x, 0, -h.z)]
	var brow: Array[Vector3] = [high + Vector3(-h.x, 0, h.z), high + Vector3(h.x, 0, h.z),
			high + Vector3(h.x, 0, -h.z), high + Vector3(-h.x, 0, -h.z)]
	var top := brow
	if bevel > 0.0:
		var x := h.x - bevel
		var z := h.z - bevel
		var peak := at + Vector3(0, h.y, 0)
		top = [peak + Vector3(-x, 0, z), peak + Vector3(x, 0, z), peak + Vector3(x, 0, -z),
				peak + Vector3(-x, 0, -z)]
	for index in 4:
		var next := (index + 1) % 4
		face(foot[index], foot[next], brow[next], brow[index], layer, colour, shine, fit)
		if bevel > 0.0:
			face(brow[index], brow[next], top[next], top[index], layer, colour, shine)
	face(top[0], top[1], top[2], top[3], layer, colour, shine)
	face(foot[3], foot[2], foot[1], foot[0], layer, colour, shine)


## A block that stands on `foot`.
func stand(foot: Vector3, size: Vector3, layer: int, colour: Color, bevel := 0.0, shine := 0.0) -> void:
	block(foot + Vector3(0, size.y / 2.0, 0), size, layer, colour, bevel, shine)


## The face laid with thick plates that leave the machinery under them in sight between them, and
## where one is missing (`bare`, from 0 to 1).
func armour(a: Vector3, b: Vector3, c: Vector3, d: Vector3, colour: Color, bare := 0.07,
		layer := PLATING) -> void:
	var normal := (c - a).cross(d - b)
	if normal.length_squared() < 1e-9:
		return
	normal = normal.normalized()
	face(a, b, c, d, MACHINERY, STEEL * 1.15)
	var across := maxi(roundi((a.distance_to(b) + d.distance_to(c)) / 2.0 / plate), 1)
	var down := maxi(roundi((a.distance_to(d) + b.distance_to(c)) / 2.0 / (plate * 0.7)), 1)
	var gap := thickness * 0.45
	for row in down:
		var column := 0
		while column < across:
			# Some plates are twice as long.
			var span := mini(1 + int(random.randf() < 0.4), across - column)
			var u0 := float(column) / across
			var u1 := float(column + span) / across
			var v0 := float(row) / down
			var v1 := float(row + 1) / down
			column += span
			if random.randf() < bare and across * down > 2:
				continue
			var corners: Array[Vector3] = []
			for uv: Vector2 in [Vector2(u0, v0), Vector2(u1, v0), Vector2(u1, v1), Vector2(u0, v1)]:
				corners.append(a.lerp(b, uv.x).lerp(d.lerp(c, uv.x), uv.y))
			_slab(corners, normal * thickness * random.randf_range(0.6, 1.5), gap,
					colour * random.randf_range(0.86, 1.08), layer)


func _slab(corners: Array[Vector3], rise: Vector3, gap: float, colour: Color, layer: int) -> void:
	var middle := (corners[0] + corners[1] + corners[2] + corners[3]) / 4.0
	var low: Array[Vector3] = []
	var top: Array[Vector3] = []
	for corner in corners:
		var inward := (middle - corner).limit_length(gap * 1.42)
		low.append(corner + inward)
		top.append(corner + inward * 2.0 + rise)
	_shift = Vector2(random.randf(), random.randf())
	face(top[0], top[1], top[2], top[3], layer, colour)
	_shift = Vector2.ZERO
	for index in 4:
		var next := (index + 1) % 4
		face(low[index], low[next], top[next], top[index], layer, colour * 0.85)


## `count` panes of glass in a row along the face, most of them lit.
func panes(a: Vector3, b: Vector3, c: Vector3, d: Vector3, count: int, low := 0.3, high := 0.72) -> void:
	var normal := (c - a).cross(d - b).normalized()
	var out := normal * thickness * 1.6
	for one in count:
		var u0 := (one + 0.1) / count
		var u1 := (one + 0.9) / count
		var lit := random.randf() < 0.75
		var colour := Color(0.24, 0.165, 0.10) if lit else Color(0.04, 0.05, 0.07)
		face(a.lerp(b, u0).lerp(d.lerp(c, u0), low) + out, a.lerp(b, u1).lerp(d.lerp(c, u1), low) + out,
				a.lerp(b, u1).lerp(d.lerp(c, u1), high) + out, a.lerp(b, u0).lerp(d.lerp(c, u0), high) + out,
				CELLS, colour, 1.3 if lit else 0.0)


## The breadth of a tube goes in the alpha of its colour, as a share of `BAR_M`: a shadow too thin for
## the pixels is left out (ground_base_shade.gdshader).
##
## A tube from `from` to `to`, of radius `near` then `far`; closed at its ends unless `open`; seen from
## `within`, open too.
func tube(from: Vector3, to: Vector3, near: float, far: float, layer: int, colour: Color,
		sides := 16, open := false, shine := 0.0, within := false) -> void:
	var axis := (to - from).normalized()
	var side := axis.cross(Vector3.UP if absf(axis.y) < 0.9 else Vector3.RIGHT).normalized()
	var other := axis.cross(side)
	var tile: float = tiles[layer]
	# As many images around as it takes, whole, so they join.
	var turns := maxf(roundf(TAU * maxf(near, far) / tile), 1.0)
	var length := from.distance_to(to)
	var slope := (near - far) / maxf(length, 0.001)
	var first := _points.size()
	for index in sides + 1:
		var angle := TAU * index / sides
		var out := side * cos(angle) + other * sin(angle)
		var normal := (frame.basis * (out + axis * slope)).normalized() * (-1.0 if within else 1.0)
		var along := (frame.basis * (other * cos(angle) - side * sin(angle))).normalized()
		for end in 2:
			_points.append(frame * ((from + out * near) if end == 0 else (to + out * far)))
			_normals.append(normal)
			_tangents.append_array([along.x, along.y, along.z, 1.0])
			_colours.append(Color(colour, minf(2.0 * maxf(near, far) / BAR_M, 1.0)))
			_layers.append(Vector2(layer, shine))
			_places.append(Vector2(turns * index / sides, end * length / tile))
	for index in sides:
		var at := first + index * 2
		if within:
			_order.append_array([at, at + 2, at + 1, at + 2, at + 3, at + 1])
		else:
			_order.append_array([at, at + 1, at + 2, at + 2, at + 1, at + 3])
	if open or within:
		return
	for end in 2:
		var middle := from if end == 0 else to
		var radius := near if end == 0 else far
		if radius > 0.01:
			_disc(middle, side * radius, other * radius * (-1.0 if end == 0 else 1.0), layer, colour, sides, shine)


func _disc(middle: Vector3, right: Vector3, up: Vector3, layer: int, colour: Color, sides: int,
		shine: float) -> void:
	for index in range(0, sides, 2):
		var ways: Array[Vector3] = []
		for step in 3:
			var angle := TAU * (index + step) / sides
			ways.append(middle + right * cos(angle) + up * sin(angle))
		face(middle, ways[0], ways[1], ways[2], layer, colour, shine)


## A ring around the axis `axis` at `middle`: its inner and outer radii and its breadth along the
## axis, each face with its layer: outer, inner, sides. `from` and `to`, in turns, for an arc.
func ring(middle: Vector3, axis: Vector3, inner: float, outer: float, breadth: float, layers: Array,
		colour: Color, sides := 48, from := 0.0, to := 1.0) -> void:
	var side := axis.cross(Vector3.UP if absf(axis.y) < 0.9 else Vector3.RIGHT).normalized()
	var other := axis.cross(side)
	var half := axis * breadth / 2.0
	for index in sides:
		var a := TAU * lerpf(from, to, float(index) / sides)
		var b := TAU * lerpf(from, to, float(index + 1) / sides)
		var p := side * cos(a) + other * sin(a)
		var q := side * cos(b) + other * sin(b)
		face(middle + p * outer - half, middle + q * outer - half, middle + q * outer + half,
				middle + p * outer + half, layers[0], colour)
		face(middle + p * inner + half, middle + q * inner + half, middle + q * inner - half,
				middle + p * inner - half, layers[1], colour)
		face(middle + p * inner + half, middle + p * outer + half, middle + q * outer + half,
				middle + q * inner + half, layers[2], colour)
		face(middle + q * inner - half, middle + q * outer - half, middle + p * outer - half,
				middle + p * inner - half, layers[2], colour)
		if to - from < 1.0 and (index == 0 or index == sides - 1):
			var e := p if index == 0 else q
			var w := half if index == 0 else -half
			face(middle + e * inner - w, middle + e * outer - w, middle + e * outer + w, middle + e * inner + w,
					MACHINERY, STEEL)


## The upper part of a ball that stands on `foot`, out along `axis`: `share` 1 for a half, 2 for a
## whole one around `foot`.
func dome(foot: Vector3, axis: Vector3, radius: float, height: float, layer: int, colour: Color,
		sides := 20, share := 1.0, shine := 0.0) -> void:
	var rows := 5 if share <= 1.0 else 9
	var side := axis.cross(Vector3.UP if absf(axis.y) < 0.9 else Vector3.RIGHT).normalized()
	var other := axis.cross(side)
	for row in rows:
		var low := PI / 2.0 * (1.0 - share * (1.0 - float(row) / rows))
		var top := PI / 2.0 * (1.0 - share * (1.0 - float(row + 1) / rows))
		for index in sides:
			var a := TAU * index / sides
			var b := TAU * (index + 1) / sides
			var p := side * cos(a) + other * sin(a)
			var q := side * cos(b) + other * sin(b)
			face(foot + p * radius * cos(low) + axis * height * sin(low),
					foot + q * radius * cos(low) + axis * height * sin(low),
					foot + q * radius * cos(top) + axis * height * sin(top),
					foot + p * radius * cos(top) + axis * height * sin(top), layer, colour, shine)


## A frame of bars from `from` to `to`, `wide` across: four rails, their braces and a core of pipes.
func truss(from: Vector3, to: Vector3, wide: float, colour: Color, core := true) -> void:
	var length := from.distance_to(to)
	var axis := (to - from) / length
	var side := axis.cross(Vector3.UP if absf(axis.y) < 0.9 else Vector3.RIGHT).normalized() * wide / 2.0
	var other := axis.cross(side.normalized()) * wide / 2.0
	var bays := maxi(roundi(length / wide), 1)
	var bar := wide * 0.055
	var corners: Array[Vector3] = [side + other, -side + other, -side - other, side - other]
	for index in 4:
		var one := corners[index]
		var two := corners[(index + 1) % 4]
		tube(from + one, to + one, bar, bar, PLATING, colour, 6, true)
		for bay in bays:
			var here := from + axis * length * bay / bays
			var next := from + axis * length * (bay + 1) / bays
			tube(here + one, here + two, bar * 0.7, bar * 0.7, PLATING, colour, 4, true)
			if bay % 2 == 0:
				tube(here + one, next + two, bar * 0.6, bar * 0.6, PLATING, colour, 4, true)
			else:
				tube(here + two, next + one, bar * 0.6, bar * 0.6, PLATING, colour, 4, true)
	if core:
		tube(from, to, wide * 0.17, wide * 0.17, MACHINERY, STEEL * 1.3, 10, true)
		tube(from + side * 0.55, to + side * 0.55, wide * 0.07, wide * 0.07, PLATING, colour, 8, true)


## Boxes, pipes and domes strewn over a face, as machinery that did not fit under the plates: `count`
## of them, `most` metres long at most.
func strew(a: Vector3, b: Vector3, c: Vector3, d: Vector3, count: int, most: float, colour: Color) -> void:
	var normal := (c - a).cross(d - b)
	if normal.length_squared() < 1e-9:
		return
	normal = normal.normalized()
	var along := ((b - a) + (c - d)).normalized()
	along = (along - normal * along.dot(normal)).normalized()
	var kept := frame
	for one in count:
		var u := random.randf_range(0.08, 0.92)
		var at := a.lerp(b, u).lerp(d.lerp(c, u), random.randf_range(0.08, 0.92))
		frame = kept * Transform3D(Basis(along, normal, along.cross(normal)), at)
		var long := most * pow(random.randf(), 2.0) * 0.8 + most * 0.2
		var tint := colour * random.randf_range(0.6, 1.1)
		var layer := MACHINERY if random.randf() < 0.6 else PLATING
		match random.randi_range(0, 7):
			0:
				tube(Vector3(-long, long * 0.18, 0), Vector3(long, long * 0.18, 0), long * 0.13, long * 0.13, PLATING, tint, 8)
				for end: float in [-0.7, 0.7]:
					block(Vector3(long * end, long * 0.1, 0), Vector3(long * 0.12, long * 0.36, long * 0.36), PLATING, tint * 0.7)
			1:
				tube(Vector3.ZERO, Vector3(0, long * 0.3, 0), long * 0.4, long * 0.36, MACHINERY, tint, 14)
				tube(Vector3(0, long * 0.3, 0), Vector3(0, long * 0.4, 0), long * 0.22, long * 0.2, PLATING, tint * 0.7, 12)
			2:
				tube(Vector3.ZERO, Vector3(0, long * 1.5, 0), long * 0.03, long * 0.012, PLATING, tint, 5)
				block(Vector3.ZERO, Vector3(long * 0.3, long * 0.16, long * 0.3), PLATING, tint)
			_:
				var high := long * random.randf_range(0.15, 0.4)
				var wide := long * random.randf_range(0.35, 0.8)
				block(Vector3(0, high * 0.4, 0), Vector3(long, high, wide), layer, tint, high * 0.18)
				if random.randf() < 0.5:
					block(Vector3(long * 0.12, high, 0), Vector3(long * 0.5, high * 0.6, wide * 0.6), MACHINERY, tint * 0.9, high * 0.1)
	frame = kept


## A dish on its foot, that looks along `towards`.
func dish(at: Vector3, towards: Vector3, radius: float, colour: Color) -> void:
	var way := towards.normalized()
	tube(at, at + way * radius * 0.5, radius * 0.1, radius * 0.1, PLATING, STEEL, 8)
	var foot := at + way * radius * 0.5
	tube(foot, foot + way * radius * 0.12, radius * 0.25, radius * 0.62, PLATING, colour, 20, true)
	tube(foot + way * radius * 0.12, foot + way * radius * 0.42, radius * 0.62, radius, PLATING, colour, 20, true)
	tube(foot + way * radius * 0.42, foot + way * radius * 0.13, radius * 0.99, radius * 0.6, CELLS,
			colour * 0.8, 20, true, 0.0, true)
	_cup(foot + way * radius * 0.13, way, radius * 0.6, colour * 0.7)
	tube(foot, foot + way * radius * 0.75, radius * 0.03, radius * 0.03, PLATING, STEEL, 6)
	block(foot + way * radius * 0.75, Vector3.ONE * radius * 0.12, MACHINERY, STEEL)


func _cup(at: Vector3, way: Vector3, radius: float, colour: Color) -> void:
	var side := way.cross(Vector3.UP if absf(way.y) < 0.9 else Vector3.RIGHT).normalized()
	_disc(at, side * radius, way.cross(side) * radius, CELLS, colour, 20, 0.0)


## A container `size` metres long, high and wide around `at`.
func container(at: Vector3, size: Vector3, colour: Color) -> void:
	block(at, size, CONTAINER, colour, 0.0, 0.0, true)
