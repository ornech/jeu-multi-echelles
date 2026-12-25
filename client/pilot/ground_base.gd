extends Node3D
## A base on the ground seen from a vessel (specs/noyau/vue-pilote.md, section 3.5): its landing pads,
## its hall and its tower, its stocks, as containers and tanks counted from what it holds, its dwellings
## by its inhabitants, and its lights. In metres from the pad the vessel lands on: x along the way of
## the vessels, up, z to the side of the halls. The way itself, along x, stays clear.

const PARTS := preload("res://pilot/ground_base.gdshader")
const SHADE := preload("res://pilot/ground_base_shade.gdshader")
const SITE := preload("res://pilot/ground_base_site.gdshader")
const LAMPS := preload("res://pilot/ground_base_lamps.gdshader")
## What a part is made of (ground_base.gdshader).
const PLAIN := 0.0
const WINDOWS := 1.0
const CONTAINER := 2.0
const TANK := 3.0
const PANEL := 4.0
const DOME := 5.0
## The side of the drawn site, in metres, and how far it goes on the side of the halls.
const SITE_M := 5000.0
const SITE_AT := Vector3(0.0, 0.0, 700.0)
## From a pad to the next, and to the hall.
const PADS_M := 130.0
const HALL_Z := 92.0
## A container: its length, height and width, and how high they are stacked.
const CONTAINER_M := Vector3(12.2, 2.9, 2.6)
const STACKED := 3
## The most containers and tanks drawn.
const MOST_CONTAINERS := 600
const MOST_TANKS := 24
## The inhabitants of a block of dwellings, and the most blocks drawn.
const BLOCK_OF := 60.0
const MOST_BLOCKS := 180
## The inhabitants a row of solar panels is for, and the most rows drawn.
const ROW_OF := 25.0
const MOST_ROWS := 120
## The approach lights: how far they go from the pad, and one from the next.
const LIGHTS_M := 960.0
const LIGHTS_STEP_M := 60.0
const WHITE := Color(1.0, 0.93, 0.78)
const RED := Color(1.0, 0.12, 0.06)
const GREEN := Color(0.25, 1.0, 0.5)
const AMBER := Color(1.0, 0.62, 0.2)

## The name of the base built, empty before, and what it was built from.
var shown := ""
## How many containers and tanks stand for its stocks.
var containers := 0
var tanks := 0
var _settings: Dictionary
var _built_from: Dictionary = {}
## How much air there is over it, from 0 to 1, and the colour of its haze.
var _air := 0.0
var _haze := Color.BLACK
var _materials: Array[ShaderMaterial] = []
## The parts of each shape while the base is built: transforms, colours, kinds.
var _parts: Dictionary = {}
var _lamps: Array[Array] = []


func _init(settings: Dictionary) -> void:
	_settings = settings
	visible = false


## Builds the base `name` of `body` for what is known of it from outside, unless it stands already.
## `known`: `inhabitants`, `docks` and `stocks`, a list of `good` and `stock_kg`.
func build(name_of: String, body: String, known: Dictionary) -> void:
	if name_of == shown and known == _built_from:
		return
	shown = name_of
	_built_from = known.duplicate(true)
	var site: Dictionary = _settings.sites.get(body, _settings.sites[""])
	_air = float(site.air)
	_haze = Color(str(site.haze))
	for child in get_children():
		remove_child(child)
		child.queue_free()
	_materials.clear()
	_lamps.clear()
	_parts = {"box": [], "round": [], "dome": []}
	var random := RandomNumberGenerator.new()
	random.seed = name_of.hash()
	var docks := maxi(int(known.get("docks", 0)), 1)
	var inhabitants := maxf(float(known.get("inhabitants", 0)), 0.0)
	_lay_port(docks, Color(str(site.wall)), random)
	_lay_stocks(known.get("stocks", []))
	var blocks := clampi(ceili(inhabitants / BLOCK_OF), 0, MOST_BLOCKS)
	_lay_dwellings(blocks, bool(site.domes), Color(str(site.wall)), random)
	_lay_panels(clampi(ceili(inhabitants / ROW_OF), 0, MOST_ROWS), docks)
	_lay_site(docks, blocks, Color(str(site.apron)))
	_raise()


## Stands the base at `at`, in the scene, under the light that comes from `sunward`.
func stand(at: Transform3D, sunward: Vector3) -> void:
	transform = at
	visible = true
	for material in _materials:
		material.set_shader_parameter("sunward", sunward)
		material.set_shader_parameter("up", at.basis.y.normalized())
		material.set_shader_parameter("air", _air)
		material.set_shader_parameter("haze", _haze)
		material.set_shader_parameter("unit", at.basis.x.length())


## The pads, the hall along them, the tower, the hangars, the cranes and the lights of the way.
func _lay_port(docks: int, wall: Color, random: RandomNumberGenerator) -> void:
	var dark := wall * Color(0.42, 0.43, 0.46)
	# The hall, in three volumes, and its glazed front.
	_box(Vector3(0, 0, HALL_Z + 18), Vector3(150, 15, 36), wall, WINDOWS)
	_box(Vector3(0, 15, HALL_Z + 24), Vector3(104, 9, 20), wall * Color(0.86, 0.87, 0.9), WINDOWS)
	_box(Vector3(-48, 0, HALL_Z + 44), Vector3(38, 30, 20), dark, PLAIN)
	for at in [-52.0, -18.0, 18.0, 52.0]:
		_box(Vector3(at, 15, HALL_Z + 8), Vector3(7, 3.2, 6), dark, PLAIN)
		_box(Vector3(at, 0, HALL_Z - 6), Vector3(3, 9, 12), dark, PLAIN)
	# The control tower.
	var tower := Vector3(98, 0, HALL_Z + 42)
	_round(tower, Vector3(9, 46, 9), wall, PLAIN)
	_round(tower + Vector3.UP * 46, Vector3(20, 3, 20), dark, PLAIN)
	_round(tower + Vector3.UP * 49, Vector3(17, 5, 17), wall, WINDOWS)
	_round(tower + Vector3.UP * 54, Vector3(19, 1.2, 19), dark, PLAIN)
	_round(tower + Vector3.UP * 55, Vector3(0.9, 21, 0.9), dark, PLAIN)
	_lamp(tower + Vector3.UP * 77, RED, 2.4)
	# A mast with its dishes.
	var mast := Vector3(-150, 0, HALL_Z + 88)
	_round(mast, Vector3(2.2, 74, 2.2), dark, PLAIN)
	for height in [28.0, 46.0, 60.0]:
		_box(mast + Vector3(0, height, 0), Vector3(9, 1.2, 1.2), dark, PLAIN)
		_box(mast + Vector3(0, height, 0), Vector3(1.2, 1.2, 9), dark, PLAIN)
	_lamp(mast + Vector3.UP * 75, RED, 2.4)
	_lamp(mast + Vector3.UP * 40, RED, 1.5)
	# The pads: lamps around, a service arm and its hose beside each.
	for pad in docks:
		var centre := Vector3(0, 0, -PADS_M * pad)
		for step in 12:
			var out := Vector3.RIGHT.rotated(Vector3.UP, TAU * step / 12.0) * 38.0
			_lamp(centre + out + Vector3.UP * 0.6, GREEN if pad == 0 else AMBER, 0.9)
		for side in [-1.0, 1.0]:
			var foot := centre + Vector3(52.0 * side, 0, -46)
			_box(foot, Vector3(5, 26, 5), dark, PLAIN)
			_box(foot + Vector3(-9 * side, 22, 0), Vector3(20, 2.4, 2.4), wall, PLAIN)
			_box(foot + Vector3(4 * side, 0, 9), Vector3(14, 6, 9), wall, WINDOWS)
			_lamp(foot + Vector3.UP * 27, WHITE, 1.8)
	# The hangars, beyond the last pad.
	var last := -PADS_M * docks
	for one in clampi(docks / 2 + 1, 2, 5):
		var at := Vector3(-120.0 + 82.0 * one, 0, last - 62.0)
		var size := Vector3(66, 24 + random.randf_range(0, 7), 72)
		_box(at, size, wall * Color(0.8, 0.81, 0.84), PLAIN)
		_box(at + Vector3(0, size.y, 0), Vector3(26, 3.5, 68), dark, PLAIN)
		_box(at + Vector3(0, 0, 36.5), Vector3(46, 18, 1.2), dark, PLAIN)
	# The lights of the way in, on both sides: a vessel comes from either.
	var out := 90.0
	while out <= LIGHTS_M:
		for side in [-1.0, 1.0]:
			_lamp(Vector3(out * side, 1.5, 0), WHITE, 1.4)
			if int(out) % 240 == 90:
				for across in [-18.0, -9.0, 9.0, 18.0]:
					_lamp(Vector3(out * side, 1.5, across), WHITE, 1.1)
		out += LIGHTS_STEP_M


## The stocks: a container to each started load of a good, in the colour of the good, on two yards on
## either side of the hall; a tank to each started load of those that flow.
func _lay_stocks(stocks: Array) -> void:
	var stacks: Array[Color] = []
	var held: Array[Color] = []
	for stock: Dictionary in stocks:
		var look: Dictionary = _settings.goods.get(str(stock.good), {})
		var colour := Color(str(look.get("colour", "#8a8a86")))
		var flows := bool(look.get("tank", false))
		var load := float(_settings.tank_kg if flows else _settings.container_kg)
		for one in ceili(float(stock.stock_kg) / load):
			(held if flows else stacks).append(colour)
	containers = mini(stacks.size(), MOST_CONTAINERS)
	tanks = mini(held.size(), MOST_TANKS)
	# Beyond the most drawn, every good keeps its share.
	for one in containers:
		var colour: Color = stacks[one * stacks.size() / containers]
		var side := 1.0 if one % 2 == 0 else -1.0
		var place := one / 2
		var level := place % STACKED
		var stack := place / STACKED
		var row := stack % 8
		var line := stack / 8
		_box(Vector3(side * (108.0 + line * 16.0), level * CONTAINER_M.y, 50.0 + row * 5.0),
				CONTAINER_M, colour, CONTAINER)
	for side in [-1.0, 1.0]:
		_crane(side * (108.0 + 8.0 * clampi(containers / 48, 0, 12)))
		_lamp(Vector3(side * 96.0, 19, 46), WHITE, 2.0)
	for one in tanks:
		var at := Vector3(-190.0 - 24.0 * (one / 4), 0, HALL_Z + 20.0 + 24.0 * (one % 4))
		var colour: Color = held[one * held.size() / tanks]
		_round(at, Vector3(17, 13, 17), colour, TANK)
		_dome(at + Vector3.UP * 13, Vector3(17, 4, 17), colour, TANK)


## A gantry crane over a yard.
func _crane(x: float) -> void:
	var paint := Color(0.78, 0.47, 0.12)
	for z in [45.0, 92.0]:
		for leg in [-6.0, 6.0]:
			_box(Vector3(x + leg, 0, z), Vector3(1.1, 17, 1.1), paint, PLAIN)
	for leg in [-6.0, 6.0]:
		_box(Vector3(x + leg, 17, 68.5), Vector3(1.4, 1.8, 54), paint, PLAIN)
	_box(Vector3(x, 15.6, 62), Vector3(13, 2.6, 5), paint * Color(0.6, 0.6, 0.6), PLAIN)


## The dwellings, on streets behind the port: blocks with their windows, or domes and their annexes
## where no one can breathe outside.
func _lay_dwellings(blocks: int, domes: bool, wall: Color, random: RandomNumberGenerator) -> void:
	var across := maxi(ceili(sqrt(blocks * 1.6)), 4)
	for one in blocks:
		var column := one % across
		var x := (column - (across - 1) / 2.0) * 74.0 + random.randf_range(-6, 6)
		var z := 290.0 + (one / across) * 62.0 + random.randf_range(-5, 5)
		var tint := wall * random.randf_range(0.74, 1.05)
		tint.a = 1.0
		if domes:
			var wide := random.randf_range(30, 52)
			_round(Vector3(x, 0, z), Vector3(wide + 3, 3, wide + 3), wall * Color(0.5, 0.5, 0.53), PLAIN)
			_dome(Vector3(x, 3, z), Vector3(wide, wide * 0.36, wide), tint, DOME)
			_box(Vector3(x + 32, 0, z), Vector3(24, 6, 9), tint, WINDOWS)
		else:
			var high := random.randi_range(2, 6) * 3.6
			_box(Vector3(x, 0, z), Vector3(random.randf_range(32, 50), high, 15), tint, WINDOWS)
			if random.randf() < 0.6:
				_box(Vector3(x - 12, 0, z + 17), Vector3(14, high * 0.7, 20), tint, WINDOWS)
			_box(Vector3(x + 8, high, z), Vector3(8, 2.4, 6), tint * Color(0.6, 0.6, 0.62), PLAIN)
		if one % 3 == 0:
			_lamp(Vector3(x + 26, 7, z - 22), AMBER, 1.6)


## The rows of solar panels, on the other side of the pads.
func _lay_panels(rows: int, docks: int) -> void:
	for one in rows:
		var x := (one % 10 - 4.5) * 46.0
		var z := -PADS_M * docks - 190.0 - (one / 10) * 15.0
		_add("box", Transform3D(Basis(Vector3.RIGHT, 0.5) * Basis.from_scale(Vector3(42, 0.4, 8)),
				Vector3(x, 3.0, z)), Color(0.05, 0.08, 0.17), PANEL)


## The ground of the site: apron, pads and their marks, streets.
func _lay_site(docks: int, blocks: int, apron: Color) -> void:
	var plane := PlaneMesh.new()
	plane.size = Vector2.ONE * SITE_M
	var across := maxi(ceili(sqrt(blocks * 1.6)), 4)
	var material := _material(SITE)
	material.set_shader_parameter("apron", apron)
	material.set_shader_parameter("docks", docks)
	material.set_shader_parameter("pads_m", PADS_M)
	material.set_shader_parameter("streets", Vector3(across * 37.0 + 20.0, 262.0,
			262.0 + ceilf(blocks / float(across)) * 62.0))
	material.render_priority = 1
	var ground := MeshInstance3D.new()
	ground.mesh = plane
	ground.position = SITE_AT
	ground.material_override = material
	add_child(ground)


func _box(foot: Vector3, size: Vector3, colour: Color, kind: float) -> void:
	_add("box", Transform3D(Basis.from_scale(size), foot + Vector3.UP * size.y / 2.0), colour, kind)


func _round(foot: Vector3, size: Vector3, colour: Color, kind: float) -> void:
	_add("round", Transform3D(Basis.from_scale(size), foot + Vector3.UP * size.y / 2.0), colour, kind)


func _dome(foot: Vector3, size: Vector3, colour: Color, kind: float) -> void:
	_add("dome", Transform3D(Basis.from_scale(size), foot), colour, kind)


func _add(shape: String, at: Transform3D, colour: Color, kind: float) -> void:
	_parts[shape].append([at, Color(colour, 1.0), kind])


func _lamp(at: Vector3, colour: Color, size: float) -> void:
	_lamps.append([Transform3D(Basis.from_scale(Vector3.ONE * size), at), colour, 0.0])


## Draws what was laid: a mesh to a shape, its shadow on the ground, and the lamps.
func _raise() -> void:
	var box := BoxMesh.new()
	var cylinder := CylinderMesh.new()
	cylinder.top_radius = 0.5
	cylinder.radial_segments = 24
	cylinder.rings = 0
	cylinder.height = 1.0
	var dome := SphereMesh.new()
	dome.is_hemisphere = true
	dome.height = 1.0
	dome.radius = 0.5
	dome.radial_segments = 28
	dome.rings = 8
	var built := _material(PARTS)
	var shade := _material(SHADE)
	shade.render_priority = 2
	for shape: Array in [["box", box], ["round", cylinder], ["dome", dome]]:
		_draw(shape[1], _parts[shape[0]], built)
		_draw(shape[1], _parts[shape[0]], shade)
	var lit := _material(LAMPS)
	lit.render_priority = 3
	var quad := QuadMesh.new()
	quad.size = Vector2.ONE * 2.0
	_draw(quad, _lamps, lit)
	_parts.clear()


func _draw(mesh: Mesh, laid: Array, material: ShaderMaterial) -> void:
	if laid.is_empty():
		return
	var many := MultiMesh.new()
	many.transform_format = MultiMesh.TRANSFORM_3D
	many.use_colors = true
	many.use_custom_data = true
	many.mesh = mesh
	many.instance_count = laid.size()
	for one in laid.size():
		many.set_instance_transform(one, laid[one][0])
		many.set_instance_color(one, laid[one][1])
		many.set_instance_custom_data(one, Color(laid[one][2], fposmod(one * 0.618034, 1.0), 0.0, 0.0))
	var instance := MultiMeshInstance3D.new()
	instance.multimesh = many
	instance.material_override = material
	instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	# The shadows and the lamps go past the box of their parts.
	instance.custom_aabb = AABB(Vector3(-3000, -100, -3000), Vector3(6000, 400, 7000))
	add_child(instance)


func _material(shader: Shader) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = shader
	_materials.append(material)
	return material
