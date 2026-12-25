extends RefCounted
## The models of the dwellings of a base (ground_base.gd), each around the middle of its block, in
## metres, in white for the colour of the wall it is given; the highest first.

const Structure := preload("res://pilot/structure.gd")
const WALL := Color(1.0, 1.0, 1.0)
## The breadth of a block, that the galleries cross.
const BLOCK_M := 74.0


## The models where no one can breathe outside, `domes`, or for open air.
static func models(domes: bool, dark: Color) -> Array[ArrayMesh]:
	var made: Array[ArrayMesh] = []
	var plans: Array[Callable] = [_spire, _slab, _terraces, _rounds, _court]
	if domes:
		plans = [_spire, _terraces, _garden, _vaults, _cluster]
	for index in plans.size():
		var kit := Structure.new(index + 1)
		kit.plate = 22.0
		kit.thickness = 0.3
		plans[index].call(kit, dark)
		if domes:
			# The gallery from a block to the next.
			kit.tube(Vector3(-BLOCK_M / 2.0, 2.0, 0), Vector3(BLOCK_M / 2.0, 2.0, 0), 2.6, 2.6, Structure.PLATING, WALL * 0.8,
					12, true)
		made.append(kit.mesh())
	return made


## The small works around a base: a relay, two silos and a shelter.
static func outworks(dark: Color, accent: Color) -> Array[ArrayMesh]:
	var relay := Structure.new(11)
	_step(relay, Vector3.ZERO, Vector2(14, 12), Vector2(10, 8), 5, Structure.PLATING, WALL, dark)
	relay.truss(Vector3(0, 5, 0), Vector3(0, 24, 0), 2.2, accent)
	relay.dish(Vector3(0, 23, 1.4), Vector3(0.2, 0.5, 1), 4.5, WALL)
	relay.block(Vector3(11, 1.6, 2), Vector3(6, 3.2, 4), Structure.MACHINERY, dark, 0.4)
	var silos := Structure.new(12)
	for side: float in [-6.5, 6.5]:
		silos.tube(Vector3(side, 0, 0), Vector3(side, 13, 0), 5.0, 5.0, Structure.PLATING, WALL, 18, true)
		silos.dome(Vector3(side, 13, 0), Vector3.UP, 5.0, 3.0, Structure.PLATING, WALL, 18)
		silos.ring(Vector3(side, 9, 0), Vector3.UP, 4.9, 5.4, 1.6,
				[Structure.PLATING, Structure.PLATING, Structure.PLATING], accent, 18)
	silos.tube(Vector3(-6.5, 15.4, 0), Vector3(6.5, 15.4, 0), 0.5, 0.5, Structure.PLATING, dark, 6, true)
	silos.block(Vector3(0, 1.5, 6), Vector3(9, 3, 4), Structure.MACHINERY, dark, 0.4)
	var shelter := Structure.new(13)
	_step(shelter, Vector3.ZERO, Vector2(30, 24), Vector2(16, 11), 5, Structure.PLATING, WALL, dark)
	shelter.block(Vector3(0, 2.0, 10.5), Vector3(8, 4, 4), Structure.PLATING, accent, 0.5)
	shelter.block(Vector3(0, 1.7, 12.6), Vector3(5.5, 3, 0.4), Structure.CELLS, Color(1.0, 0.8, 0.5), 0.0, 0.9)
	shelter.dish(Vector3(-4, 5, 0), Vector3(-0.5, 1, 0.2), 2.5, WALL)
	return [relay.mesh(), silos.mesh(), shelter.mesh()]


## A volume that narrows upwards, its walls in `layer`.
static func _step(kit: Structure, foot: Vector3, low: Vector2, top: Vector2, high: float, layer: int,
		colour: Color, clutter: Color) -> void:
	var lows: Array[Vector3] = []
	var tops: Array[Vector3] = []
	for side: Vector2 in [Vector2(-1, 1), Vector2(1, 1), Vector2(1, -1), Vector2(-1, -1)]:
		lows.append(foot + Vector3(side.x * low.x, 0, side.y * low.y) / 2.0)
		tops.append(foot + Vector3(side.x * top.x / 2.0, high, side.y * top.y / 2.0))
	for index in 4:
		var next := (index + 1) % 4
		kit.face(lows[index], lows[next], tops[next], tops[index], layer, colour)
		# The edges, proud of the walls.
		kit.tube(lows[index], tops[index], 0.55, 0.55, Structure.PLATING, colour * 0.8, 5, true)
	kit.face(tops[0], tops[1], tops[2], tops[3], Structure.SLABS, colour * 0.75)
	kit.strew(tops[0], tops[1], tops[2], tops[3], 4, minf(top.x, top.y) * 0.18, clutter)


static func _spire(kit: Structure, dark: Color) -> void:
	_step(kit, Vector3.ZERO, Vector2(46, 38), Vector2(38, 30), 9, Structure.PLATING, WALL, dark)
	_step(kit, Vector3(0, 9, 0), Vector2(30, 24), Vector2(22, 17), 24, Structure.DECKS, WALL * 0.9, dark)
	_step(kit, Vector3(0, 33, 0), Vector2(24, 19), Vector2(20, 15), 4, Structure.PLATING, WALL, dark)
	_step(kit, Vector3(-2, 37, 0), Vector2(16, 13), Vector2(11, 9), 19, Structure.DECKS, WALL * 0.9, dark)
	for side: float in [-1.0, 1.0]:
		_step(kit, Vector3(side * 14, 9, 0), Vector2(6, 26), Vector2(3, 12), 32, Structure.PLATING, WALL * 0.9, dark)
	kit.tube(Vector3(-2, 56, 0), Vector3(-2, 72, 0), 0.7, 0.15, Structure.PLATING, dark, 6)


static func _slab(kit: Structure, dark: Color) -> void:
	_step(kit, Vector3.ZERO, Vector2(52, 30), Vector2(50, 28), 5, Structure.PLATING, WALL, dark)
	_step(kit, Vector3(-9, 5, 3), Vector2(30, 14), Vector2(30, 14), 26, Structure.DECKS, WALL * 0.9, dark)
	_step(kit, Vector3(14, 5, -5), Vector2(18, 14), Vector2(18, 14), 15, Structure.DECKS, WALL * 0.9, dark)
	_step(kit, Vector3(5, 5, 2), Vector2(5, 17), Vector2(4, 14), 32, Structure.PLATING, WALL * 0.85, dark)


static func _terraces(kit: Structure, dark: Color) -> void:
	_step(kit, Vector3.ZERO, Vector2(56, 40), Vector2(46, 32), 8, Structure.PLATING, WALL, dark)
	_step(kit, Vector3(-4, 8, 0), Vector2(36, 26), Vector2(35, 25), 7.5, Structure.DECKS, WALL * 0.95, dark)
	_step(kit, Vector3(-4, 15.5, 0), Vector2(39, 28), Vector2(30, 20), 2.6, Structure.PLATING, WALL * 0.9, dark)
	kit.tube(Vector3(16, 8, 0), Vector3(16, 24, 0), 6.0, 5.0, Structure.DECKS, WALL * 0.9, 14)
	kit.tube(Vector3(16, 24, 0), Vector3(16, 26.5, 0), 7.2, 4.0, Structure.PLATING, WALL * 0.9, 14)


## A dome of glass over a garden, on its collar.
static func _garden(kit: Structure, dark: Color) -> void:
	const R := 25.0
	kit.tube(Vector3.ZERO, Vector3(0, 5, 0), R + 3, R + 0.6, Structure.PLATING, WALL, 24, true)
	kit.ring(Vector3(0, 5, 0), Vector3.UP, R - 1.0, R + 1.2, 1.4,
			[Structure.PLATING, Structure.PLATING, Structure.PLATING], dark, 24)
	kit.dome(Vector3(0, 5, 0), Vector3.UP, R, 15, Structure.CELLS, Color(0.10, 0.17, 0.12), 24, 1.0, 0.8)
	for rib in 8:
		var way := Vector3.RIGHT.rotated(Vector3.UP, TAU * rib / 8.0)
		var last := way * R + Vector3.UP * 5.0
		for step in 5:
			var angle := PI / 2.0 * (step + 1) / 5.0
			var next := way * R * cos(angle) + Vector3.UP * (5.0 + 15.0 * sin(angle))
			kit.tube(last, next, 0.6, 0.6, Structure.PLATING, WALL * 0.8, 5, true)
			last = next
	kit.tube(Vector3(0, 19.5, 0), Vector3(0, 22, 0), 3.0, 2.4, Structure.MACHINERY, dark, 12)


## Vaults half under the ground, their ends glazed.
static func _vaults(kit: Structure, dark: Color) -> void:
	for lane: float in [-13.0, 13.0]:
		const SIDES := 8
		const R := 10.0
		const HALF := 22.0
		for index in SIDES:
			var a := PI * index / SIDES
			var b := PI * (index + 1) / SIDES
			var p := Vector3(0, sin(a) * R, lane + cos(a) * R)
			var q := Vector3(0, sin(b) * R, lane + cos(b) * R)
			var half := Vector3(HALF, 0, 0)
			kit.armour(p - half, p + half, q + half, q - half, WALL, 0.05)
			for end: float in [-1.0, 1.0]:
				var middle := Vector3(end * (HALF - 1.5), 0, lane)
				var one := p + Vector3(middle.x, 0, 0)
				var two := q + Vector3(middle.x, 0, 0)
				if end > 0.0:
					kit.face(middle, one, two, middle, Structure.DECKS, WALL * 0.8)
				else:
					kit.face(middle, two, one, middle, Structure.DECKS, WALL * 0.8)
		for rib: float in [-14.0, 0.0, 14.0]:
			kit.ring(Vector3(rib, 0, lane), Vector3.RIGHT, R, R + 1.1, 1.8,
					[Structure.PLATING, Structure.PLATING, Structure.PLATING], dark, 20)
	_step(kit, Vector3.ZERO, Vector2(16, 12), Vector2(11, 8), 14, Structure.PLATING, WALL, dark)


static func _cluster(kit: Structure, dark: Color) -> void:
	for spot: Vector4 in [Vector4(-19, 0, 6, 12), Vector4(3, 0, -9, 14), Vector4(21, 0, 8, 10)]:
		var at := Vector3(spot.x, 0, spot.z)
		kit.tube(at, at + Vector3.UP * 5.0, spot.w + 1.5, spot.w, Structure.DECKS, WALL * 0.9, 16, true)
		kit.dome(at + Vector3.UP * 5.0, Vector3.UP, spot.w, spot.w * 0.62, Structure.PLATING, WALL, 16)
		kit.tube(at + Vector3.UP * (4.4 + spot.w * 0.62), at + Vector3.UP * (7.0 + spot.w * 0.62), 2.2, 1.8,
				Structure.MACHINERY, dark, 10)


static func _rounds(kit: Structure, dark: Color) -> void:
	for spot: Vector4 in [Vector4(-13, 26, 3, 10), Vector4(13, 18, -3, 11)]:
		var at := Vector3(spot.x, 0, spot.z)
		kit.tube(at, at + Vector3.UP * 4.0, spot.w + 2.0, spot.w + 1.0, Structure.PLATING, WALL, 18)
		kit.tube(at + Vector3.UP * 4.0, at + Vector3.UP * spot.y, spot.w, spot.w - 1.0, Structure.DECKS, WALL * 0.9, 18)
		kit.tube(at + Vector3.UP * spot.y, at + Vector3.UP * (spot.y + 2.4), spot.w + 0.6, spot.w - 2.0, Structure.PLATING,
				WALL * 0.9, 18)
		kit.tube(at + Vector3.UP * (spot.y + 2.4), at + Vector3.UP * (spot.y + 4.0), 3.0, 2.4, Structure.MACHINERY, dark, 10)
	kit.tube(Vector3(-13, 14, 3), Vector3(13, 14, -3), 2.0, 2.0, Structure.PLATING, WALL * 0.8, 10, true)


static func _court(kit: Structure, dark: Color) -> void:
	for side: float in [-1.0, 1.0]:
		_step(kit, Vector3(side * 19, 0, 0), Vector2(14, 38), Vector2(12, 34), 13, Structure.DECKS, WALL * 0.9, dark)
	_step(kit, Vector3(0, 0, 11), Vector2(26, 14), Vector2(24, 10), 9, Structure.PLATING, WALL, dark)
	_step(kit, Vector3(0, 0, -12), Vector2(12, 10), Vector2(8, 7), 5, Structure.PLATING, WALL * 0.85, dark)
