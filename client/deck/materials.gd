@tool
extends RefCounted
## Floor, hull and wall materials of the aboard view, generated at start-up from the settings of
## `client/data/bord.json`, each with a normal map so the 2D lights catch the seams, rivets and
## treads. Taken from the `tools/deck` mock-up (specs/noyau/bord-du-vaisseau.md, 3.4). No image
## file is used; a material is made the first time it is asked for.

const TILE := 192

var _settings: Dictionary
var _made := {}


func _init(settings: Dictionary) -> void:
	_settings = settings


## The texture of the material `name`; an unknown name gives the first material of the settings.
func texture(name: String) -> CanvasTexture:
	if not _settings.has(name):
		name = _settings.keys()[0]
	if not _made.has(name):
		var entry: Dictionary = _settings[name]
		var height: Callable
		match str(entry.get("pattern", "plates")):
			"plain":
				height = _height_plain
			"weave":
				height = _height_weave
			"grate":
				height = _height_grate
			"tread":
				height = _height_tread
			_:
				height = _height_plates.bind(int(entry.get("size", 96)), bool(entry.get("offset", false)))
		_made[name] = _make(Color(str(entry.base)), height, float(entry.get("grime", 0.05)),
				int(entry.get("seed", 1)), str(entry.get("pattern", "")) == "plain")
	return _made[name]


func _make(base: Color, height: Callable, grime: float, seed_value: int, flat := false) -> CanvasTexture:
	var noise := FastNoiseLite.new()
	noise.seed = seed_value
	noise.frequency = 0.028
	noise.fractal_octaves = 4
	var heights := PackedFloat32Array()
	heights.resize(TILE * TILE)
	var colour := Image.create(TILE, TILE, true, Image.FORMAT_RGBA8)
	for y in TILE:
		for x in TILE:
			# Sampled on a torus-like blend so the tile repeats without a visible seam.
			var n := _tiling_noise(noise, x, y)
			var h: float = height.call(x, y)
			heights[y * TILE + x] = h + n * (0.0 if flat else 0.12)
			var shade := 1.0 + n * grime * 2.2 + minf(h, 0.0) * 0.14
			colour.set_pixel(x, y, Color(base.r * shade, base.g * shade, base.b * shade))
	var normal := Image.create(TILE, TILE, true, Image.FORMAT_RGBA8)
	for y in TILE:
		for x in TILE:
			var dx := heights[y * TILE + (x + 1) % TILE] - heights[y * TILE + (x + TILE - 1) % TILE]
			var dy := heights[((y + 1) % TILE) * TILE + x] - heights[((y + TILE - 1) % TILE) * TILE + x]
			var v := Vector3(-dx * 1.6, dy * 1.6, 1.0).normalized()
			normal.set_pixel(x, y, Color(v.x * 0.5 + 0.5, v.y * 0.5 + 0.5, v.z * 0.5 + 0.5))
	colour.generate_mipmaps()
	normal.generate_mipmaps()
	var texture := CanvasTexture.new()
	texture.diffuse_texture = ImageTexture.create_from_image(colour)
	texture.normal_texture = ImageTexture.create_from_image(normal)
	texture.specular_color = Color(0.45, 0.5, 0.55)
	texture.specular_shininess = 0.55
	return texture


func _tiling_noise(noise: FastNoiseLite, x: int, y: int) -> float:
	var fx := float(x) / TILE
	var fy := float(y) / TILE
	var a := noise.get_noise_2d(x, y)
	var b := noise.get_noise_2d(x - TILE, y)
	var c := noise.get_noise_2d(x, y - TILE)
	var d := noise.get_noise_2d(x - TILE, y - TILE)
	return lerpf(lerpf(a, b, fx), lerpf(c, d, fx), fy)


## Bevelled square plates with a rivet in each corner.
func _height_plates(x: int, y: int, size: int, offset: bool) -> float:
	var px := x % size
	if offset and (y / (size / 2)) % 2 == 1:
		px = (x + size / 2) % size
	var py := y % (size / 2 if offset else size)
	var tall := size / 2 if offset else size
	var edge := mini(mini(px, size - 1 - px), mini(py, tall - 1 - py))
	var h := clampf((edge - 1.0) / 3.0, 0.0, 1.0) - 1.0
	var rivet := Vector2(mini(px, size - 1 - px) - 8, mini(py, tall - 1 - py) - 8).length()
	if rivet < 3.0:
		h += (3.0 - rivet) * 0.35
	return h


func _height_weave(x: int, y: int) -> float:
	var a := sin(x * TAU / 8.0) if ((x / 8) + (y / 8)) % 2 == 0 else sin(y * TAU / 8.0)
	return a * 0.07


func _height_grate(x: int, y: int) -> float:
	var px := x % 24
	var py := y % 48
	if px >= 5 and px < 19 and py >= 6 and py < 42:
		return -1.3
	return 0.0


## Diamond tread plate: short raised bars, alternately slanted.
func _height_tread(x: int, y: int) -> float:
	var cell := 32
	var local := Vector2(x % cell, y % cell) - Vector2(cell, cell) * 0.5
	var slant := PI / 4.0 if ((x / cell) + (y / cell)) % 2 == 0 else -PI / 4.0
	var p := local.rotated(slant)
	var d := Vector2(maxf(absf(p.x) - 9.0, 0.0), p.y).length()
	var h := clampf((3.2 - d) / 1.6, 0.0, 1.0) * 0.7
	if x % 192 < 2 or y % 192 < 2:
		h = -1.0
	return h


func _height_plain(_x: int, _y: int) -> float:
	return 0.0
