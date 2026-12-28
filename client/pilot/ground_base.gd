extends Node3D
## A base on the ground seen from a vessel (specs/noyau/arrivees-et-decors.md, section 2): its landing pads
## behind their blast walls, its hall and its tower, its plant, its stocks, as containers and tanks
## counted from what it holds, its dwellings by its inhabitants, and its lights. In metres from the pad
## the vessel lands on: x along the way of the vessels, up, z to the side of the halls. The way itself,
## along x, stays clear.

const Structure := preload("res://pilot/structure.gd")
const Stores := preload("res://pilot/stores.gd")
const PARTS := preload("res://pilot/ground_base.gdshader")
const SHADE := preload("res://pilot/ground_base_shade.gdshader")
const SITE := preload("res://pilot/ground_base_site.gdshader")
const LAMPS := preload("res://pilot/ground_base_lamps.gdshader")
const Dwellings := preload("res://pilot/ground_base_dwellings.gd")
## What a wall shows.
const PLATES := 0
const LIVERY := 1
const WINDOWS := 2
const BARE := 3
const GLASS := 4
## The side of the drawn site, in metres, and how far it goes on the side of the halls.
const SITE_M := 5000.0
const SITE_AT := Vector3(0.0, 0.0, 700.0)
## From a pad to the next, and to the hall.
const PADS_M := 130.0
const HALL_Z := 92.0
## The blast wall around a pad: its inner and outer radii and its height.
const WALL_M := Vector3(47.0, 51.5, 7.0)
## Outer radius of the visible docking ring.
const PAD_RING_RADIUS_M := 43.3
## A container: its length, height and width, and how high they are stacked.
const CONTAINER_M := Vector3(12.2, 2.9, 2.6)
const STACKED := 3
## The most containers and tanks drawn.
const MOST_STORES := Vector2i(600, 24)
## The inhabitants of a block of dwellings, and the most blocks drawn; from one to the next.
const BLOCK_OF := 60.0
const MOST_BLOCKS := 180
const BLOCKS_M := Vector2(74.0, 62.0)
const TOWN_Z := 290.0
## The inhabitants a row of solar panels is for, and the most rows drawn.
const ROW_OF := 25.0
const MOST_ROWS := 120
## The inhabitants a stack of the plant is for, and the most stacks drawn.
const STACK_OF := 1500.0
const MOST_STACKS := 4
const PLANT_AT := Vector3(255.0, 0.0, 180.0)
## The small works along the road around, one from the next, clear of the way of the vessels by so much.
const OUTWORKS_M := 95.0
const CLEAR_M := 110.0
## The approach lights: how far they go from the pad, and one from the next.
const LIGHTS_M := 960.0
const LIGHTS_STEP_M := 60.0
## The shadows on the ground are drawn from nearer than this.
const SHADED_M := 5000.0
const ACCENTS := [Color(0.62, 0.24, 0.10), Color(0.16, 0.30, 0.47), Color(0.63, 0.45, 0.12),
		Color(0.42, 0.10, 0.09), Color(0.17, 0.36, 0.33)]
const WHITE := Color(1.0, 0.93, 0.78)
const COLD := Color(0.62, 0.82, 1.0)
const RED := Color(1.0, 0.12, 0.06)
const GREEN := Color(0.25, 1.0, 0.5)
const AMBER := Color(1.0, 0.62, 0.2)

## The name of the base built, empty before.
var shown := ""
## Whether something was known of it when it was built.
var _told := false
## How many containers and tanks stand for its stocks.
var containers := 0
var tanks := 0
var _settings: Dictionary
## How much air there is over it, from 0 to 1, and the colour of its haze.
var _air := 0.0
var _haze := Color.BLACK
var _materials: Array[ShaderMaterial] = []
var _kit: Structure
var _wall := Color.WHITE
var _dark := Color.WHITE
var _accent := Color.WHITE
var _parts: ShaderMaterial
var _shade: ShaderMaterial
var _lamps: Array[Array] = []


func _init(settings: Dictionary) -> void:
	_settings = settings
	visible = false


## Builds the base `name` of `body` for what is known of it from outside, unless it stands already.
## `known`: `inhabitants`, `docks` and `stocks`, a list of `good` and `stock_kg`. Its stocks change at
## every tick and building takes longer than a frame: it keeps those it was first seen with.
func build(name_of: String, body: String, known: Dictionary) -> void:
	if name_of == shown and (_told or known.is_empty()):
		return
	shown = name_of
	_told = not known.is_empty()
	var site: Dictionary = _settings.sites.get(body, _settings.sites[""])
	_air = float(site.air)
	_haze = Color(str(site.haze))
	for child in get_children():
		remove_child(child)
		child.queue_free()
	_materials.clear()
	_lamps.clear()
	_kit = Structure.new(name_of.hash())
	_kit.plate = 17.0
	_kit.thickness = 0.4
	_wall = _opaque(Color(str(site.wall)) * 0.82)
	_dark = _opaque(_wall * Color(0.5, 0.51, 0.55))
	_accent = _opaque(ACCENTS[_kit.random.randi() % ACCENTS.size()] * 0.78)
	_parts = _painted(PARTS)
	_shade = _material(SHADE)
	_shade.render_priority = 2
	var docks := maxi(int(known.get("docks", 0)), 1)
	var inhabitants := maxf(float(known.get("inhabitants", 0)), 0.0)
	for pad in docks:
		_lay_pad(Vector3(0, 0, -PADS_M * pad), pad == 0)
	_raise_hall()
	_raise_tower(Vector3(118, 0, HALL_Z + 40))
	_raise_masts()
	_raise_hangars(docks)
	_raise_plant(clampi(ceili(inhabitants / STACK_OF), 1, MOST_STACKS))
	_light_way()
	_lay_stocks(Stores.shown(known.get("stocks", []), _settings, MOST_STORES))
	_draw(_kit.mesh())
	var blocks := clampi(ceili(inhabitants / BLOCK_OF), 0, MOST_BLOCKS)
	_lay_dwellings(blocks, bool(site.domes))
	_lay_outworks(docks, blocks)
	_lay_panels(clampi(ceili(inhabitants / ROW_OF), 0, MOST_ROWS), docks)
	_lay_site(docks, blocks, Color(str(site.apron)))
	_light_lamps()
	_kit = null


## Lets go of a base out of sight: the next time, it is built from what is known then.
func leave() -> void:
	visible = false
	shown = ""


## Stands the base at `at`, in the scene, under the light that comes from `sunward`.
func stand(at: Transform3D, sunward: Vector3) -> void:
	transform = at
	visible = true
	var shaded := at.origin.length() < SHADED_M * at.basis.x.length()
	for child: Node in get_children():
		if child is MultiMeshInstance3D and child.material_override == _shade:
			child.visible = shaded
	for material in _materials:
		material.set_shader_parameter("sunward", sunward)
		material.set_shader_parameter("up", at.basis.y.normalized())
		material.set_shader_parameter("air", _air)
		material.set_shader_parameter("haze", _haze)
		material.set_shader_parameter("unit", at.basis.x.length())


static func _opaque(colour: Color) -> Color:
	return Color(colour, 1.0)


## A wall between four corners, counter-clockwise from the foot, seen from outside.
func _face(a: Vector3, b: Vector3, c: Vector3, d: Vector3, what: int, colour: Color) -> void:
	match what:
		PLATES:
			_kit.armour(a, b, c, d, colour, 0.06)
		LIVERY:
			_kit.armour(a, b, c, d, _accent, 0.04)
		WINDOWS:
			_kit.face(a, b, c, d, Structure.DECKS, colour)
		BARE:
			_kit.face(a, b, c, d, Structure.MACHINERY, Structure.STEEL * 1.2)
			_kit.strew(a, b, c, d, 5, 5.0, colour)
		GLASS:
			_kit.face(a, b, c, d, Structure.PLATING, _dark)
			_kit.panes(a, b, c, d, maxi(roundi(a.distance_to(b) / 3.0), 1), 0.2, 0.85)


## A volume of `high` metres that stands on `foot`, `low` across at its foot and `top` at its roof,
## which is set back by `back` along z; `walls` tells what its faces show: +z, +x, -z, -x.
func _mass(foot: Vector3, low: Vector2, top: Vector2, high: float, walls: Array, colour: Color,
		back := 0.0, clutter := 6) -> void:
	var lows: Array[Vector3] = []
	var tops: Array[Vector3] = []
	for sign_of: Vector2 in [Vector2(-1, 1), Vector2(1, 1), Vector2(1, -1), Vector2(-1, -1)]:
		lows.append(foot + Vector3(sign_of.x * low.x, 0, sign_of.y * low.y) / 2.0)
		tops.append(foot + Vector3(sign_of.x * top.x / 2.0, high, sign_of.y * top.y / 2.0 + back))
	for index in 4:
		var next := (index + 1) % 4
		_face(lows[index], lows[next], tops[next], tops[index], walls[index], colour)
	_kit.face(tops[0], tops[1], tops[2], tops[3], Structure.SLABS, _opaque(colour * 0.8))
	if clutter > 0:
		_kit.strew(tops[0], tops[1], tops[2], tops[3], clutter, minf(top.x, top.y) * 0.16, _dark)
	# A parapet, so that the edge of the roof catches the light.
	for index in 4:
		var next := (index + 1) % 4
		_kit.tube(tops[index], tops[next], 0.7, 0.7, Structure.PLATING, _dark, 6, true)


## A drum of `sides` faces around the vertical of `foot`, between two heights and two radii.
func _drum(foot: Vector3, sides: int, radii: Vector2, heights: Vector2, what: int, colour: Color) -> void:
	var half := PI / sides
	for side in sides:
		var turn := TAU * side / sides
		var p := Vector3(sin(turn - half), 0, cos(turn - half))
		var q := Vector3(sin(turn + half), 0, cos(turn + half))
		var low := foot + Vector3.UP * heights.x
		var top := foot + Vector3.UP * heights.y
		_face(low + p * radii.x, low + q * radii.x, top + q * radii.y, top + p * radii.y, what, colour)


## A hangar open towards +z of the frame turned by `turn` at `foot`, lit inside behind its frame.
func _mouth(foot: Vector3, turn: float, wide: float, high: float, deep: float, light: Color) -> void:
	var kept := _kit.frame
	_kit.frame = kept * Transform3D(Basis(Vector3.UP, turn), foot)
	var x := wide / 2.0
	var post := wide * 0.12
	_kit.face(Vector3(-x, 0, 0.4), Vector3(x, 0, 0.4), Vector3(x, high, 0.4), Vector3(-x, high, 0.4),
			Structure.DECKS, _opaque(light * 0.5), 0.10)
	# A bay seen through: its doors, its loads, its floor, its crane and its rows of lamps.
	for door: float in [-0.3, 0.05, 0.34]:
		_kit.block(Vector3(wide * door, high * 0.27, 0.8), Vector3(wide * 0.2, high * 0.54, 1.2), Structure.MACHINERY,
				_opaque(light * 0.6), 0.0, 0.07)
		_kit.block(Vector3(wide * door, high * 0.57, 1.2), Vector3(wide * 0.2, 0.4, 0.8), Structure.CELLS, AMBER, 0.0, 1.6)
	for load in 7:
		var tall := _kit.random.randf_range(1.6, 5.0)
		_kit.stand(Vector3(_kit.random.randf_range(-x, x) * 0.86, 0.4, _kit.random.randf_range(0.2, 0.6) * deep),
				Vector3(_kit.random.randf_range(2.0, 6.0), tall, 3.0), Structure.MACHINERY, _dark, 0.2, 0.05)
	_kit.face(Vector3(-x, 0.4, deep), Vector3(x, 0.4, deep), Vector3(x, 0.4, 0), Vector3(-x, 0.4, 0),
			Structure.SLABS, light, 0.16)
	_kit.block(Vector3(0, high * 0.82, deep * 0.5), Vector3(wide, high * 0.05, 1.6), Structure.PLATING, _accent)
	for row: float in [0.12, 0.37, 0.63, 0.88]:
		_kit.block(Vector3(lerpf(-x, x, row), high * 0.97, deep * 0.5), Vector3(0.9, 0.5, deep * 0.9),
				Structure.CELLS, light, 0.0, 2.6)
	for side: float in [-1.0, 1.0]:
		_kit.block(Vector3(side * (x + post / 2.0), high * 0.56, deep / 2.0), Vector3(post, high * 1.12, deep),
				Structure.PLATING, _wall, post * 0.18)
		_kit.block(Vector3(side * (x + post / 2.0), high * 0.4, deep + 0.3), Vector3(post * 0.5, high * 0.7, 0.8),
				Structure.PLATING, _accent)
		_kit.block(Vector3(side * (x - 0.2), high * 0.5, deep - 0.6), Vector3(0.5, high, 0.7), Structure.CELLS,
				light, 0.0, 2.6)
	_kit.block(Vector3(0, high * 1.09, deep / 2.0), Vector3(wide + post * 2.0, high * 0.18, deep + 1.2),
			Structure.PLATING, _wall, high * 0.05)
	_kit.panes(Vector3(-x, high * 1.02, deep + 0.6), Vector3(x, high * 1.02, deep + 0.6),
			Vector3(x, high * 1.15, deep + 0.6), Vector3(-x, high * 1.15, deep + 0.6), roundi(wide / 3.0))
	_kit.frame = kept


## A pad: its ring of light, its blast walls on either side of the way, and its service towers.
func _lay_pad(centre: Vector3, ours: bool) -> void:
	var glow := GREEN if ours else AMBER
	_kit.ring(centre + Vector3.UP * 0.15, Vector3.UP, 42.4, PAD_RING_RADIUS_M, 0.3,
			[Structure.PLATING, Structure.PLATING, Structure.PLATING], _dark, 48)
	const ARCS := 10
	for half: float in [0.0, PI]:
		for index in ARCS:
			var from := half + lerpf(0.17, 0.83, float(index) / ARCS) * PI
			var to := half + lerpf(0.17, 0.83, float(index + 1) / ARCS) * PI
			var p := Vector3(cos(from), 0, -sin(from))
			var q := Vector3(cos(to), 0, -sin(to))
			var high := Vector3.UP * WALL_M.z
			var brow := Vector3.UP * WALL_M.z * 0.72
			var foot := WALL_M.y + 5.0
			# Outside, a slope of armour; inside, machinery under a hood, and a line of light.
			_kit.armour(centre + p * foot, centre + q * foot, centre + q * WALL_M.y + high,
					centre + p * WALL_M.y + high, _accent if index % 5 == 2 else _wall, 0.05)
			_kit.face(centre + q * WALL_M.x, centre + p * WALL_M.x, centre + p * WALL_M.x + brow,
					centre + q * WALL_M.x + brow, Structure.MACHINERY, Structure.STEEL * 1.5)
			_kit.face(centre + q * WALL_M.x + brow, centre + p * WALL_M.x + brow,
					centre + p * (WALL_M.x + 1.6) + high, centre + q * (WALL_M.x + 1.6) + high, Structure.PLATING, _wall)
			_kit.face(centre + q * (WALL_M.x + 1.6) + high, centre + p * (WALL_M.x + 1.6) + high,
					centre + p * WALL_M.y + high, centre + q * WALL_M.y + high, Structure.PLATING, _dark)
			var low := Vector3.UP * 1.1
			var line := Vector3.UP * 1.7
			var near := WALL_M.x - 0.25
			_kit.face(centre + q * near + low, centre + p * near + low, centre + p * near + line,
					centre + q * near + line, Structure.CELLS, glow, 2.2)
			if index in [0, ARCS]:
				_end_wall(centre, p, true)
			if index == ARCS - 1:
				_end_wall(centre, q, false)
			if index % 3 == 1:
				_lamp(centre + p * WALL_M.y + high + Vector3.UP * 0.8, glow, 0.9)
	for step in 12:
		var out := Vector3.RIGHT.rotated(Vector3.UP, TAU * step / 12.0) * 38.0
		_lamp(centre + out + Vector3.UP * 0.6, glow, 0.8)
	for side: float in [-1.0, 1.0]:
		_raise_gantry(centre + Vector3(60.0 * side, 0, -44), side)


## The end of a blast wall, cut along the ray `way`.
func _end_wall(centre: Vector3, way: Vector3, first: bool) -> void:
	var corners: Array[Vector3] = [way * WALL_M.x, way * (WALL_M.y + 5.0), way * WALL_M.y + Vector3.UP * WALL_M.z,
			way * WALL_M.x + Vector3.UP * WALL_M.z * 0.9]
	if first:
		_kit.face(centre + corners[0], centre + corners[1], centre + corners[2], centre + corners[3],
				Structure.PLATING, _accent)
	else:
		_kit.face(centre + corners[1], centre + corners[0], centre + corners[3], centre + corners[2],
				Structure.PLATING, _accent)


## A service tower beside a pad: a frame, its arm over the edge of the pad, its hoses and its cabin.
func _raise_gantry(foot: Vector3, side: float) -> void:
	_mass(foot, Vector2(17, 15), Vector2(13, 11), 6.0, [BARE, PLATES, BARE, PLATES], _wall, 0.0, 0)
	_kit.truss(foot + Vector3.UP * 6.0, foot + Vector3.UP * 34.0, 6.0, _accent)
	_kit.block(foot + Vector3.UP * 35.0, Vector3(9, 3.2, 9), Structure.MACHINERY, Structure.STEEL * 1.4, 0.8)
	var hand := foot + Vector3(-24.0 * side, 27.0, 5.0)
	_kit.truss(foot + Vector3(-3.0 * side, 27.0, 0), hand, 3.4, _wall)
	_kit.block(hand, Vector3(5.5, 5.0, 5.5), Structure.MACHINERY, Structure.STEEL * 1.5, 1.0)
	_kit.tube(foot + Vector3(0, 35, 0), hand + Vector3.UP * 2.0, 0.25, 0.25, Structure.PLATING, _dark, 5, true)
	for hose: float in [-1.4, 0.0, 1.4]:
		_kit.tube(hand + Vector3(hose, -2, 0), hand + Vector3(hose * 1.6, -9.0 - absf(hose) * 2.0, 0), 0.4, 0.3,
				Structure.PLATING, Structure.DARK, 8)
	var cabin := foot + Vector3(5.5 * side, 17.0, 0)
	_kit.block(cabin, Vector3(6, 4, 7), Structure.PLATING, _wall, 0.7)
	_kit.panes(cabin + Vector3(3, -2, 3.5) * Vector3(-1, 1, 1), cabin + Vector3(3, -2, 3.5), cabin + Vector3(3, 2, 3.5),
			cabin + Vector3(-3, 2, 3.5), 3)
	_lamp(foot + Vector3.UP * 38.0, WHITE, 1.8)
	_lamp(hand + Vector3.DOWN * 3.0, WHITE, 1.4)


## The hall along the pads: a sloped keep, three hangars open on the pads, storeys of windows above.
func _raise_hall() -> void:
	var middle := HALL_Z + 38.0
	_mass(Vector3(0, 0, middle), Vector2(190, 60), Vector2(166, 40), 36.0, [PLATES, PLATES, PLATES, PLATES],
			_wall, 2.0, 0)
	for at: float in [-56.0, 0.0, 56.0]:
		_mouth(Vector3(at, 0, HALL_Z + 7.5), PI, 36.0, 19.0, 17.0, COLD)
		_lamp(Vector3(at, 24, HALL_Z - 10.5), WHITE, 1.6)
	# Buttresses between the hangars, up to the first storey.
	for at: float in [-88.0, -28.0, 28.0, 88.0]:
		_mass(Vector3(at, 0, HALL_Z + 14), Vector2(11, 34), Vector2(7, 12), 41.0, [PLATES, PLATES, LIVERY, PLATES],
				_wall, 8.0, 0)
	_mass(Vector3(0, 36, middle + 3), Vector2(150, 36), Vector2(142, 30), 11.0,
			[WINDOWS, WINDOWS, WINDOWS, WINDOWS], _opaque(_wall * 0.85), 0.0, 0)
	_mass(Vector3(-8, 47, middle + 4), Vector2(118, 28), Vector2(96, 20), 9.0, [PLATES, LIVERY, PLATES, LIVERY],
			_wall, 0.0, 10)
	_mass(Vector3(12, 56, middle + 2), Vector2(44, 16), Vector2(40, 12), 6.0, [GLASS, GLASS, GLASS, GLASS],
			_wall, 0.0, 4)
	# The machinery of the roof: vents, domes and the pipes that run down behind.
	for at: float in [-74.0, 74.0]:
		_mass(Vector3(at, 36, middle + 2), Vector2(18, 26), Vector2(14, 20), 7.0, [BARE, BARE, BARE, BARE], _dark, 0.0, 3)
	_kit.tube(Vector3(-52, 56, middle + 4), Vector3(-52, 60, middle + 4), 9, 9, Structure.PLATING, _dark, 20)
	_kit.dome(Vector3(-52, 60, middle + 4), Vector3.UP, 8.4, 7.0, Structure.PLATING, _wall, 20)
	for at: float in [-60.0, -20.0, 20.0, 60.0]:
		for pipe: float in [-2.6, 0.0, 2.6]:
			_kit.tube(Vector3(at + pipe, 0, HALL_Z + 72), Vector3(at + pipe, 38, HALL_Z + 60), 0.9, 0.9,
					Structure.PLATING, _dark, 8, true)
	# The wings on both sides, lower, with their windows.
	for side: float in [-1.0, 1.0]:
		_mass(Vector3(side * 78.0, 0, middle + 40), Vector2(46, 30), Vector2(40, 24), 16.0,
				[WINDOWS, PLATES, PLATES, PLATES], _wall, 0.0, 6)


## The control tower: a foot of armour, a ribbed shaft, a cab of glass under its roof and its antennas.
func _raise_tower(foot: Vector3) -> void:
	_drum(foot, 8, Vector2(19, 13), Vector2(0, 12), PLATES, _wall)
	_drum(foot, 8, Vector2(13.5, 9), Vector2(12, 20), LIVERY, _wall)
	_drum(foot, 8, Vector2(7.5, 6), Vector2(18, 64), WINDOWS, _opaque(_wall * 0.9))
	for side in 4:
		var way := Vector3.RIGHT.rotated(Vector3.UP, PI / 4 + PI / 2 * side)
		_kit.tube(foot + way * 14.0 + Vector3.UP * 12.0, foot + way * 7.4 + Vector3.UP * 66.0, 1.7, 1.2,
				Structure.PLATING, _wall, 8, true)
	_drum(foot, 8, Vector2(6, 15), Vector2(62, 69), PLATES, _wall)
	_drum(foot, 8, Vector2(15, 16.5), Vector2(69, 71), BARE, _dark)
	_drum(foot, 8, Vector2(14.5, 17), Vector2(71, 76), GLASS, _wall)
	_drum(foot, 8, Vector2(18, 11), Vector2(76, 80), PLATES, _wall)
	_kit.tube(foot + Vector3.UP * 79.0, foot + Vector3.UP * 81.0, 11.3, 9.0, Structure.MACHINERY, Structure.STEEL, 16)
	_kit.dish(foot + Vector3(4, 81, 3), Vector3(0.6, 0.7, -0.4), 5.0, _wall)
	_kit.tube(foot + Vector3(-4, 80, 0), foot + Vector3(-4, 104, 0), 0.6, 0.15, Structure.PLATING, _dark, 6)
	_kit.tube(foot + Vector3(-1, 80, -5), foot + Vector3(-1, 93, -5), 0.4, 0.15, Structure.PLATING, _dark, 6)
	_lamp(foot + Vector3(-4, 105, 0), RED, 2.4)


## The masts and the large dishes that talk with the other worlds.
func _raise_masts() -> void:
	var mast := Vector3(-158, 0, HALL_Z + 118)
	_mass(mast, Vector2(20, 20), Vector2(12, 12), 9.0, [BARE, PLATES, BARE, PLATES], _wall, 0.0, 0)
	_kit.truss(mast + Vector3.UP * 9.0, mast + Vector3.UP * 78.0, 5.0, _accent)
	_kit.truss(mast + Vector3.UP * 78.0, mast + Vector3.UP * 100.0, 2.4, _wall)
	for height: float in [34.0, 56.0, 77.0]:
		_kit.tube(mast + Vector3.UP * height, mast + Vector3.UP * (height + 1.4), 5.5, 5.5, Structure.PLATING, _dark, 12)
		_kit.dish(mast + Vector3(0, height + 3.0, -2.6), Vector3(0.5, 0.1, -1).rotated(Vector3.UP, height), 3.4, _wall)
		_lamp(mast + Vector3(3.2, height, 0), RED, 1.4)
	_lamp(mast + Vector3.UP * 102.0, RED, 2.4)
	for one in 3:
		var foot := Vector3(-232.0 - one * 52.0, 0, HALL_Z + 142.0)
		_drum(foot, 8, Vector2(13, 9), Vector2(0, 10), PLATES if one % 2 == 0 else LIVERY, _wall)
		_kit.tube(foot + Vector3.UP * 10.0, foot + Vector3.UP * 17.0, 4.0, 3.0, Structure.MACHINERY, Structure.STEEL, 12)
		_kit.dish(foot + Vector3.UP * 16.0, Vector3(-0.35, 1.0, -0.55), 20.0, _wall)


## The hangars beyond the last pad, open towards it.
func _raise_hangars(docks: int) -> void:
	var far := -PADS_M * docks - 62.0
	for one in clampi(docks / 2 + 1, 2, 5):
		var at := Vector3(-120.0 + 84.0 * one, 0, far)
		var high := 28.0 + _kit.random.randf_range(0, 7)
		_mass(at, Vector2(72, 72), Vector2(50, 60), high, [PLATES, PLATES, PLATES, PLATES], _wall, -4.0, 8)
		_mass(at + Vector3(0, high, -6), Vector2(24, 48), Vector2(16, 42), 6.0, [GLASS, WINDOWS, BARE, WINDOWS], _dark,
				0.0, 3)
		_mouth(at + Vector3(0, 0, 37.0), 0.0, 40.0, high * 0.62, 10.0, WHITE)


## The plant that feeds the base: its core under a dome, `stacks` cooling towers, and its pipes.
func _raise_plant(stacks: int) -> void:
	var at := PLANT_AT
	_drum(at, 12, Vector2(34, 30), Vector2(0, 14), PLATES, _wall)
	_drum(at, 12, Vector2(31, 27), Vector2(14, 19), BARE, _dark)
	_drum(at, 12, Vector2(28, 26), Vector2(19, 24), LIVERY, _wall)
	_kit.dome(at + Vector3.UP * 24.0, Vector3.UP, 25.5, 17.0, Structure.PLATING, _wall, 24)
	_kit.tube(at + Vector3.UP * 40.0, at + Vector3.UP * 45.0, 6.0, 5.0, Structure.MACHINERY, Structure.STEEL * 1.3, 14)
	for side in 6:
		var way := Vector3.BACK.rotated(Vector3.UP, TAU * (side + 0.5) / 6)
		_kit.tube(at + way * 40.0, at + way * 27.0 + Vector3.UP * 27.0, 2.2, 1.6, Structure.PLATING, _dark, 8, true)
	for one in stacks:
		var foot := at + Vector3(62.0 + 40.0 * (one / 2), 0, -26.0 + 52.0 * (one % 2))
		_kit.tube(foot, foot + Vector3.UP * 34.0, 17.0, 11.0, Structure.PLATING, _wall, 24, true)
		_kit.tube(foot + Vector3.UP * 34.0, foot + Vector3.UP * 52.0, 11.0, 13.0, Structure.PLATING, _wall, 24, true)
		_kit.tube(foot + Vector3.UP * 52.0, foot + Vector3.UP * 30.0, 12.7, 10.5, Structure.MACHINERY, _dark, 24, true,
				0.0, true)
		_kit.ring(foot + Vector3.UP * 52.0, Vector3.UP, 12.4, 14.0, 1.6,
				[Structure.PLATING, Structure.PLATING, Structure.PLATING], _accent, 24)
		_kit.ring(foot + Vector3.UP * 2.0, Vector3.UP, 16.0, 19.0, 4.0,
				[Structure.MACHINERY, Structure.MACHINERY, Structure.PLATING], _dark, 24)
		for rib in 8:
			var way := Vector3.RIGHT.rotated(Vector3.UP, TAU * rib / 8.0)
			_kit.tube(foot + way * 17.4, foot + way * 11.4 + Vector3.UP * 34.0, 0.7, 0.7, Structure.PLATING, _dark, 6, true)
		_kit.tube(at + Vector3.UP * 5.0, foot + Vector3.UP * 5.0, 2.4, 2.4, Structure.PLATING, _dark, 10, true)
		_lamp(foot + Vector3(13, 54, 0), RED, 2.0)
		_lamp(foot + Vector3(-13, 54, 0), RED, 2.0)
	# The pipes to the hall, on their trestles.
	for pipe in 4:
		var z := at.z - 7.0 + pipe * 3.4
		_kit.tube(Vector3(at.x - 30.0, 7.0, z), Vector3(96.0, 7.0, z), 1.2, 1.2, Structure.PLATING,
				_accent if pipe == 1 else _dark, 8, true)
	for trestle in 6:
		_kit.stand(Vector3(112.0 + trestle * 21.0, 0, at.z - 2.0), Vector3(1.6, 5.8, 15.0), Structure.PLATING, _dark)


## The lights of the way in, on both sides: a vessel comes from either.
func _light_way() -> void:
	var out := 90.0
	while out <= LIGHTS_M:
		for side: float in [-1.0, 1.0]:
			_kit.stand(Vector3(out * side, 0, 0), Vector3(1.6, 1.0, 5.0), Structure.PLATING, _dark, 0.3)
			_lamp(Vector3(out * side, 1.5, 0), WHITE, 1.4)
			if int(out) % 240 == 90:
				for across: float in [-18.0, -9.0, 9.0, 18.0]:
					_lamp(Vector3(out * side, 1.5, across), WHITE, 1.1)
		out += LIGHTS_STEP_M


## The stocks: the containers on two yards on either side of the hall, under their cranes; the tanks
## behind, on their pipes.
func _lay_stocks(stores: Array[PackedColorArray]) -> void:
	containers = stores[0].size()
	tanks = stores[1].size()
	var laid: Array[Array] = []
	for one in containers:
		var side := 1.0 if one % 2 == 0 else -1.0
		var place := one / 2
		var level := place % STACKED
		var stack := place / STACKED
		var at := Vector3(side * (108.0 + (stack / 8) * 16.0), (level + 0.5) * CONTAINER_M.y, 50.0 + (stack % 8) * 5.0)
		laid.append([Transform3D(Basis.IDENTITY, at), stores[0][one]])
	var box := Structure.new(0)
	box.container(Vector3.ZERO, CONTAINER_M, Color.WHITE)
	_draw(box.mesh(), laid)
	for side: float in [-1.0, 1.0]:
		_raise_crane(side * (108.0 + 8.0 * clampi(containers / 48, 0, 12)))
		_lamp(Vector3(side * 96.0, 24, 46), WHITE, 2.0)
	for one in tanks:
		var at := Vector3(-190.0 - 25.0 * (one / 4), 0, HALL_Z + 8.0 + 25.0 * (one % 4))
		var colour := _opaque(stores[1][one] * 0.8)
		_kit.tube(at, at + Vector3.UP * 1.6, 10.0, 9.4, Structure.PLATING, _dark, 20)
		_kit.tube(at + Vector3.UP * 1.6, at + Vector3.UP * 16.0, 8.6, 8.6, Structure.PLATING, _wall, 24, true)
		_kit.dome(at + Vector3.UP * 16.0, Vector3.UP, 8.6, 4.2, Structure.PLATING, _wall, 24)
		for band: float in [5.0, 11.5]:
			_kit.ring(at + Vector3.UP * band, Vector3.UP, 8.4, 8.95, 2.4 if band > 6.0 else 1.0,
					[Structure.PLATING, Structure.PLATING, Structure.PLATING], colour, 24)
		_kit.tube(at + Vector3(9.4, 0, 0), at + Vector3(9.4, 19, 0), 0.5, 0.5, Structure.PLATING, _dark, 6, true)
		_kit.tube(at + Vector3(9.4, 19, 0), at + Vector3(0, 20.4, 0), 0.5, 0.5, Structure.PLATING, _dark, 6, true)
		_kit.tube(at + Vector3(9.4, 1.2, 0), at + Vector3(9.4, 1.2, -25.0 if one % 4 > 0 else -9.0), 0.9, 0.9,
				Structure.PLATING, _dark, 8, true)


## A gantry crane over a yard.
func _raise_crane(x: float) -> void:
	for z: float in [44.0, 94.0]:
		for leg: float in [-7.0, 7.0]:
			_kit.tube(Vector3(x + leg, 0, z), Vector3(x + leg * 0.6, 19, z), 0.9, 0.7, Structure.PLATING, _accent, 8, true)
			_kit.stand(Vector3(x + leg, 0, z), Vector3(3.6, 1.6, 2.2), Structure.MACHINERY, _dark)
		_kit.tube(Vector3(x - 5.6, 9, z), Vector3(x + 5.6, 9, z), 0.5, 0.5, Structure.PLATING, _accent, 6, true)
	for rail: float in [-4.2, 4.2]:
		_kit.truss(Vector3(x + rail, 20.4, 40), Vector3(x + rail, 20.4, 98), 2.8, _accent, false)
	_kit.block(Vector3(x, 20.0, 62), Vector3(12, 3.6, 6), Structure.MACHINERY, _dark, 0.6)
	_kit.block(Vector3(x + 7.0, 16.6, 62), Vector3(3, 3, 4), Structure.PLATING, _wall, 0.5)
	for cable: float in [-1.0, 1.0]:
		_kit.tube(Vector3(x + cable * 3.0, 18.5, 62), Vector3(x + cable * 3.0, 11.5, 62), 0.12, 0.12, Structure.PLATING,
				_dark, 4, true)
	_kit.block(Vector3(x, 11.2, 62), Vector3(CONTAINER_M.x, 0.8, CONTAINER_M.z), Structure.PLATING, _accent)


## The dwellings, on streets behind the port, the highest in the middle.
func _lay_dwellings(blocks: int, domes: bool) -> void:
	if blocks == 0:
		return
	var models: Array[ArrayMesh] = Dwellings.models(domes, _dark)
	var laid: Array[Array] = []
	laid.resize(models.size())
	for index in models.size():
		laid[index] = []
	var across := _streets(blocks)
	for one in blocks:
		var column := one % across
		var x := (column - (across - 1) / 2.0) * BLOCKS_M.x
		var z := TOWN_Z + (one / across) * BLOCKS_M.y
		var centred := 1.0 - absf(x) / (across * BLOCKS_M.x / 2.0)
		var random := _kit.random
		# The first models are the highest.
		var model := mini(int(pow(random.randf(), 0.35 + centred * 0.7) * models.size()), models.size() - 1)
		var turned := Basis(Vector3.UP, PI if random.randf() < 0.5 else 0.0)
		var tint := _opaque(_wall * random.randf_range(0.74, 1.08))
		laid[model].append([Transform3D(turned * Basis.from_scale(Vector3(1, random.randf_range(0.85, 1.2), 1)),
				Vector3(x, 0, z)), tint])
		if one % 3 == 0:
			_lamp(Vector3(x + 33, 7, z - 25), AMBER, 1.6)
	for index in models.size():
		_draw(models[index], laid[index])


static func _streets(blocks: int) -> int:
	return maxi(ceili(sqrt(blocks * 1.6)), 4)


## The small works along the road around the site: relays, silos and shelters half under the ground.
func _lay_outworks(docks: int, blocks: int) -> void:
	var models: Array[ArrayMesh] = Dwellings.outworks(_dark, _accent)
	var laid: Array[Array] = [[], [], []]
	var half := maxf(_streets(blocks) * BLOCKS_M.x / 2.0 + 60.0, 330.0) + 30.0
	var near := -PADS_M * (docks - 1) - 360.0
	var far := TOWN_Z + ceilf(blocks / float(_streets(blocks))) * BLOCKS_M.y + 62.0
	var spots: Array[Vector2] = []
	var x := -half
	while x < half:
		spots.append_array([Vector2(x, near), Vector2(x, far)])
		x += OUTWORKS_M
	var z := near
	while z < far:
		if absf(z) > CLEAR_M:
			spots.append_array([Vector2(-half, z), Vector2(half, z)])
		z += OUTWORKS_M
	var random := _kit.random
	for spot in spots:
		if random.randf() < 0.45:
			continue
		var at := Vector3(spot.x + random.randf_range(-24, 24), 0, spot.y + random.randf_range(-24, 24))
		if absf(at.z) < CLEAR_M:
			continue
		laid[random.randi() % 3].append([Transform3D(Basis(Vector3.UP, random.randf() * TAU), at), _wall])
		_lamp(at + Vector3.UP * 9.0, AMBER if random.randf() < 0.7 else RED, 1.3)
	for index in 3:
		_draw(models[index], laid[index])


## The rows of solar panels, on the other side of the pads.
func _lay_panels(rows: int, docks: int) -> void:
	var laid: Array[Array] = []
	for one in rows:
		laid.append([Transform3D(Basis.IDENTITY, Vector3((one % 10 - 4.5) * 46.0, 0,
				-PADS_M * docks - 190.0 - (one / 10) * 15.0)), Color.WHITE])
	var row := Structure.new(0)
	row.tiles[Structure.CELLS] = 7.0
	for post: float in [-15.0, 0.0, 15.0]:
		row.tube(Vector3(post, 0, 0), Vector3(post, 3.0, 0), 0.4, 0.3, Structure.PLATING, _dark, 6, true)
	row.frame = Transform3D(Basis(Vector3.RIGHT, 0.5), Vector3(0, 3.2, 0))
	for wing in 3:
		row.block(Vector3((wing - 1) * 14.2, 0, 0), Vector3(13.6, 0.35, 8), Structure.CELLS, Color(0.10, 0.15, 0.32))
	_draw(row.mesh(), laid)


## The ground of the site: apron, pads and their marks, streets.
func _lay_site(docks: int, blocks: int, apron: Color) -> void:
	var plane := PlaneMesh.new()
	plane.size = Vector2.ONE * SITE_M
	var across := _streets(blocks)
	var material := _painted(SITE)
	material.set_shader_parameter("apron", apron)
	material.set_shader_parameter("docks", docks)
	material.set_shader_parameter("pads_m", PADS_M)
	material.set_shader_parameter("streets", Vector3(across * BLOCKS_M.x / 2.0 + 20.0, TOWN_Z - 28.0,
			TOWN_Z - 28.0 + ceilf(blocks / float(across)) * BLOCKS_M.y))
	material.render_priority = 1
	var ground := MeshInstance3D.new()
	ground.mesh = plane
	ground.position = SITE_AT
	ground.material_override = material
	add_child(ground)


func _lamp(at: Vector3, colour: Color, size: float) -> void:
	_lamps.append([Transform3D(Basis.from_scale(Vector3.ONE * size), at), colour])


func _light_lamps() -> void:
	var lit := _material(LAMPS)
	lit.render_priority = 3
	var quad := QuadMesh.new()
	quad.size = Vector2.ONE * 2.0
	_place(quad, _lamps, lit)


## Draws `mesh` and its shadow on the ground, as it is or at each of the places `laid`, with its colour.
func _draw(mesh: Mesh, laid: Array = [[Transform3D.IDENTITY, Color.WHITE]]) -> void:
	_place(mesh, laid, _parts)
	_place(mesh, laid, _shade)


func _place(mesh: Mesh, laid: Array, material: ShaderMaterial) -> void:
	if laid.is_empty():
		return
	var many := MultiMesh.new()
	many.transform_format = MultiMesh.TRANSFORM_3D
	many.use_colors = true
	many.mesh = mesh
	many.instance_count = laid.size()
	for one in laid.size():
		many.set_instance_transform(one, laid[one][0])
		many.set_instance_color(one, laid[one][1])
	var instance := MultiMeshInstance3D.new()
	instance.multimesh = many
	instance.material_override = material
	instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	# The shadows and the lamps go past the box of their parts.
	instance.custom_aabb = AABB(Vector3(-3000, -100, -3000), Vector3(6000, 400, 7000))
	add_child(instance)


func _painted(shader: Shader) -> ShaderMaterial:
	var material := Structure.paint(shader)
	_materials.append(material)
	return material


func _material(shader: Shader) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = shader
	_materials.append(material)
	return material
