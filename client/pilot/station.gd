extends Node3D
## A station in orbit: a core of stacked decks, its docking piers, its dwellings on spokes, what it holds
## in store, its wings and its masts. It is built in metres, in the axes of a vessel at its first berth:
## the hull starts at x = 0, its nose towards -Z, and the whole station stands on the port side of it,
## clear of the plane every vessel comes and goes in.

const Structure := preload("res://pilot/structure.gd")
const Stores := preload("res://pilot/stores.gd")
## The gangway laid on the hull at the berth.
const GANGWAY := "Gangway"
## How large the core is, in metres, for so many inhabitants or fewer, then so many or more.
const CORE_M := Vector2(46.0, 105.0)
const INHABITANTS := Vector2(500.0, 40000.0)
## Where the core stands from the berth, in radii of the core.
const CORE_AT := Vector3(-2.62, -0.1, -4.9)
## The width of the disc the piers leave from, in radii.
const DISC := 1.45
## A pier to so many docks, one dwelling to so many inhabitants.
const DOCKS_A_PIER := 3
const DWELLING_OF := 2600.0
const MOST_STORES := Vector2i(150, 14)
const CONTAINER_M := Vector3(12.2, 2.6, 2.44)
const HULL := Color(0.55, 0.56, 0.57)
const SHADE := Color(0.30, 0.31, 0.34)
const ACCENTS := [Color(0.62, 0.24, 0.10), Color(0.16, 0.30, 0.47), Color(0.63, 0.45, 0.12),
		Color(0.42, 0.10, 0.09), Color(0.17, 0.36, 0.33)]
const WHITE := Color(1.0, 0.93, 0.80)
const RED := Color(1.0, 0.10, 0.05)
const GREEN := Color(0.2, 1.0, 0.45)
const AMBER := Color(1.0, 0.55, 0.14)
## What a storey shows.
const PLATES := 0
const LIVERY := 1
const WINDOWS := 2
const BARE := 3
const BRIDGE := 4

## What it was built from, and how many of each it shows.
var piers := 0
var dwellings := 0
var containers := 0
var tanks := 0
var _kit: Structure
var _radius := 0.0
var _core := Vector3.ZERO
var _accent := Color.WHITE
var _sides := 12


## The station `name_of`, for what is `known` of it from outside: `inhabitants`, `docks` and `stocks`;
## `settings` tells what the goods look like (pilote.json, `bases`).
func _init(name_of: String, known: Dictionary, settings: Dictionary) -> void:
	_kit = Structure.new(name_of.hash())
	var random := _kit.random
	var people := maxf(float(known.get("inhabitants", 0)), 1.0)
	var grown := clampf(log(people / INHABITANTS.x) / log(INHABITANTS.y / INHABITANTS.x), 0.0, 1.0)
	_radius = lerpf(CORE_M.x, CORE_M.y, grown)
	_core = CORE_AT * _radius
	_accent = ACCENTS[random.randi() % ACCENTS.size()]
	_sides = [8, 12, 16][random.randi() % 3]
	_kit.plate = _radius * 0.17
	_kit.thickness = _radius * 0.0045
	var stores := Stores.shown(known.get("stocks", []), settings, MOST_STORES)
	containers = stores[0].size()
	tanks = stores[1].size()
	piers = clampi(ceili(float(known.get("docks", 0)) / DOCKS_A_PIER), 1, 6)
	dwellings = clampi(roundi(people / DWELLING_OF), 0, 6)
	_kit.frame = Transform3D(Basis.IDENTITY, _core)
	_raise_core()
	_hang_tanks(stores[1])
	_lay_dwellings()
	_spread_wings()
	_lay_piers(stores[0])
	_kit.frame = Transform3D.IDENTITY
	add_child(_drawn(_kit))
	add_child(_gangway())
	_kit = null


## How far from the berth the station reaches, in metres.
func reach() -> float:
	return (CORE_AT.length() + 3.2) * _radius


## Lays or takes away the gangway, `off` metres long, to a hull that is there or not.
func berth(taken: bool) -> void:
	get_node(GANGWAY).visible = taken


func _drawn(kit: Structure) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.mesh = kit.mesh()
	instance.material_override = Structure.paint()
	return instance


## One storey of the core: a prism between two heights and two radii, in radii of the core.
func _storey(low: float, high: float, wide: float, wide_high: float, what: int) -> void:
	var half := PI / _sides
	for side in _sides:
		var from := TAU * side / _sides - half
		var p := Vector3(sin(from), 0, cos(from)) * _radius
		var q := Vector3(sin(from + half * 2.0), 0, cos(from + half * 2.0)) * _radius
		var foot := Vector3.UP * low * _radius
		var top := Vector3.UP * high * _radius
		var a := p * wide + foot
		var b := q * wide + foot
		var c := q * wide_high + top
		var d := p * wide_high + top
		match what:
			PLATES, LIVERY:
				_kit.armour(a, b, c, d, _accent if what == LIVERY and side % 4 != 0 else HULL, 0.08)
				if _kit.random.randf() < 0.45:
					_kit.strew(a, b, c, d, 3, _radius * 0.09, HULL * 0.8)
			WINDOWS:
				if _kit.random.randf() < 0.3:
					_buttress(a, b, c, d)
				else:
					_kit.face(a, b, c, d, Structure.DECKS, HULL * 0.85)
				# A rib at each edge.
				_kit.tube(a, d, _radius * 0.018, _radius * 0.018, Structure.PLATING, HULL * 0.9, 6)
			BARE:
				_kit.face(a, b, c, d, Structure.MACHINERY, Structure.STEEL * 1.2)
				_kit.strew(a, b, c, d, 3, _radius * 0.07, HULL * 0.6)
			BRIDGE:
				_kit.face(a, b, c, d, Structure.PLATING, SHADE)
				_kit.panes(a, b, c, d, 7, 0.25, 0.8)


## A face of a storey without windows: bare machinery behind two pillars of armour, and pipes between.
func _buttress(a: Vector3, b: Vector3, c: Vector3, d: Vector3) -> void:
	var out := (b - a).cross(d - a).normalized() * _radius * 0.07
	_kit.face(a, b, c, d, Structure.MACHINERY, Structure.STEEL * 1.2)
	for pillar: float in [0.06, 0.66]:
		var foot := a.lerp(b, pillar)
		var foot_end := a.lerp(b, pillar + 0.28)
		var top := d.lerp(c, pillar)
		var top_end := d.lerp(c, pillar + 0.28)
		var steps := out * (1.0 if pillar < 0.5 else 0.6)
		_kit.face(foot + steps, foot_end + steps, top_end + steps, top + steps, Structure.PLATING, _accent if pillar < 0.5 else HULL)
		_kit.face(foot, foot + steps, top + steps, top, Structure.PLATING, HULL * 0.8)
		_kit.face(foot_end + steps, foot_end, top_end, top_end + steps, Structure.PLATING, HULL * 0.8)
		_kit.face(top + steps, top_end + steps, top_end, top, Structure.PLATING, HULL)
		_kit.face(foot, foot_end, foot_end + steps, foot + steps, Structure.PLATING, SHADE)
	for pipe: float in [0.42, 0.5, 0.58]:
		_kit.tube(a.lerp(b, pipe) + out * 0.3, d.lerp(c, pipe) + out * 0.3, _radius * 0.014, _radius * 0.014,
				Structure.PLATING, HULL * 0.7, 6)


## A hangar open in the rim of the disc, its hall lit behind the frame, `turn` around the core.
func _hangar(turn: float) -> void:
	var r := _radius
	var kept := _kit.frame
	_kit.frame = kept * Transform3D(Basis(Vector3.UP, turn), Vector3.ZERO)
	var from := DISC * cos(PI / _sides) * r
	var wide := 0.25 * r
	var low := -0.05 * r
	var high := 0.17 * r
	var mouth := from + 0.16 * r
	_kit.face(Vector3(-wide, low, from + 0.02 * r), Vector3(wide, low, from + 0.02 * r), Vector3(wide, high, from + 0.02 * r),
			Vector3(-wide, high, from + 0.02 * r), Structure.MACHINERY, Color(0.62, 0.8, 1.0), 0.22)
	_kit.face(Vector3(-wide, low, mouth), Vector3(wide, low, mouth), Vector3(wide, low, from), Vector3(-wide, low, from),
			Structure.SLABS, Color(0.6, 0.75, 0.9), 0.10)
	for side: float in [-1.0, 1.0]:
		_kit.block(Vector3(side * (wide + 0.03 * r), (low + high) / 2.0, (from + mouth) / 2.0),
				Vector3(0.06 * r, high - low + 0.12 * r, mouth - from), Structure.PLATING, _accent, 0.012 * r)
		_kit.block(Vector3(side * (wide - 0.004 * r), (low + high) / 2.0, mouth - 0.01 * r),
				Vector3(0.006 * r, high - low, 0.01 * r), Structure.CELLS, Color(0.6, 0.85, 1.0), 0.0, 3.0)
	_kit.block(Vector3(0, high + 0.03 * r, (from + mouth) / 2.0), Vector3(wide * 2.0, 0.06 * r, mouth - from),
			Structure.PLATING, HULL, 0.012 * r)
	_kit.block(Vector3(0, low - 0.03 * r, (from + mouth) / 2.0), Vector3(wide * 2.0, 0.06 * r, mouth - from),
			Structure.PLATING, SHADE, 0.012 * r)
	_kit.frame = kept


## The roof, or the floor, of a storey, plated.
func _floor(at: float, inner: float, outer: float, upward: bool) -> void:
	for side in _sides:
		var from := TAU * (side - 0.5) / _sides
		var to := TAU * (side + 0.5) / _sides
		var p := Vector3(sin(from), 0, cos(from)) * _radius
		var q := Vector3(sin(to), 0, cos(to)) * _radius
		var up := Vector3.UP * at * _radius
		if upward:
			_kit.armour(p * outer + up, q * outer + up, q * inner + up, p * inner + up, HULL * 0.92, 0.10)
			_kit.strew(p * outer + up, q * outer + up, q * inner + up, p * inner + up, 3, _radius * 0.08, HULL * 0.7)
		else:
			_kit.armour(q * outer + up, p * outer + up, p * inner + up, q * inner + up, HULL * 0.7, 0.16)


## The decks one over the other, around the disc of the docks, with their masts.
func _raise_core() -> void:
	var random := _kit.random
	# The docks.
	_storey(-0.11, 0.02, 1.36, DISC, BARE)
	_storey(0.02, 0.17, DISC, DISC, WINDOWS)
	_storey(0.17, 0.25, DISC, 1.38, LIVERY)
	_floor(0.25, 0.92, 1.38, true)
	_floor(-0.11, 0.80, 1.36, false)
	# A hangar between two piers, on the side of the berth and across from it.
	var toward := atan2(-CORE_AT.x, -CORE_AT.z)
	for one in ([1] if piers < 2 else [0, piers / 2]):
		_hangar(toward + TAU * (one + 0.5) / piers)
	# Above: decks, bare machinery and shoulders of armour, less and less wide.
	var at := 0.25
	var wide := random.randf_range(0.88, 1.0)
	_storey(at, at + 0.10, 0.94, wide, BARE)
	at += 0.10
	for step in 3:
		var tall := random.randf_range(0.26, 0.48) * (1.0 - step * 0.12)
		_storey(at, at + tall, wide, wide, WINDOWS)
		at += tall
		_storey(at, at + 0.07, wide * 0.93, wide * 0.93, BARE)
		at += 0.07
		var next := wide * random.randf_range(0.66, 0.80)
		_storey(at, at + 0.20, wide * 1.03, next, LIVERY if step == 1 else PLATES)
		_floor(at, wide * 0.92, wide * 1.03, false)
		at += 0.20
		wide = next
	_storey(at, at + 0.10, wide * 0.8, wide * 1.12, BARE)
	_storey(at + 0.10, at + 0.24, wide * 1.12, wide * 1.2, BRIDGE)
	_storey(at + 0.24, at + 0.32, wide * 1.2, wide * 0.8, PLATES)
	_floor(at + 0.32, 0.0, wide * 0.8, true)
	at += 0.32
	var top := Vector3.UP * at * _radius
	_mast(top, Vector3.UP, 1.15 * _radius)
	for one in 3:
		var turn := TAU * (one + random.randf() * 0.5) / 3.0
		_kit.dish(top + Vector3(sin(turn), 0, cos(turn)) * wide * 0.52 * _radius,
				Vector3(sin(turn), random.randf_range(0.5, 1.4), cos(turn)), _radius * random.randf_range(0.10, 0.17), HULL)
	# Below: the plant, that narrows to the keel.
	at = -0.11
	wide = 0.84
	_storey(at - 0.34, at, wide * 0.96, wide, WINDOWS)
	at -= 0.34
	_storey(at - 0.24, at, wide * 0.72, wide * 1.02, PLATES)
	at -= 0.24
	wide *= 0.70
	for step in 2:
		_storey(at - 0.24, at, wide * 0.92, wide * 0.92, BARE)
		_storey(at - 0.40, at - 0.24, wide * 0.80, wide * 1.02, LIVERY if step == 0 else PLATES)
		at -= 0.40
		wide *= 0.74
	_storey(at - 0.10, at, wide * 0.5, wide * 1.05, BARE)
	_mast(Vector3.UP * (at - 0.10) * _radius, Vector3.DOWN, 1.3 * _radius)


## A mast on `foot`: its tube, its rings, its needles and the light at its end.
func _mast(foot: Vector3, way: Vector3, tall: float) -> void:
	var r := _radius
	_kit.tube(foot, foot + way * tall * 0.45, r * 0.10, r * 0.07, Structure.MACHINERY, Structure.STEEL * 1.3, 12)
	_kit.tube(foot + way * tall * 0.45, foot + way * tall * 0.8, r * 0.035, r * 0.025, Structure.PLATING, HULL, 8)
	_kit.tube(foot + way * tall * 0.8, foot + way * tall, r * 0.012, r * 0.006, Structure.PLATING, HULL, 5)
	for ring: float in [0.18, 0.44, 0.62]:
		_kit.tube(foot + way * tall * ring, foot + way * tall * (ring + 0.03), r * 0.15, r * 0.15, Structure.PLATING,
				_accent if ring > 0.4 else SHADE, 12)
	for arm: float in [0.52, 0.7]:
		var side := Vector3.RIGHT.rotated(Vector3.UP, arm * 9.0) * r * 0.2
		_kit.tube(foot + way * tall * arm - side, foot + way * tall * arm + side, r * 0.01, r * 0.01, Structure.PLATING, HULL, 5)
	_lamp(foot + way * tall, RED, 0.02)


func _lamp(at: Vector3, colour: Color, size := 0.014) -> void:
	_kit.block(at, Vector3.ONE * _radius * size, Structure.CELLS, colour, 0.0, 4.0)


## The tanks of what flows, in clusters around the foot of the core.
func _hang_tanks(held: PackedColorArray) -> void:
	for one in held.size():
		var turn := TAU * one / maxi(held.size(), 5) + 0.3
		var out := Vector3(sin(turn), 0, cos(turn))
		var size := _radius * 0.155
		var at := out * _radius * 0.90 + Vector3.UP * _radius * (-0.86 - 0.12 * (one % 2))
		var colour := HULL.lerp(held[one], 0.35)
		_kit.dome(at, Vector3.UP, size, size, Structure.PLATING, colour, 16, 2.0)
		_kit.tube(at - Vector3.UP * size * 0.12, at + Vector3.UP * size * 0.12, size * 1.03, size * 1.03, Structure.PLATING,
				held[one], 16, true)
		_kit.tube(at, at - out * _radius * 0.42, size * 0.22, size * 0.22, Structure.MACHINERY, Structure.STEEL * 1.3, 8)
		_kit.tube(at + Vector3.UP * size, at + Vector3.UP * _radius * 0.46, size * 0.07, size * 0.07, Structure.PLATING, HULL, 6)


## The dwellings: drums upright at the end of spokes, held together by a ring.
func _lay_dwellings() -> void:
	if dwellings == 0:
		return
	var r := _radius
	var high := 0.62 * r
	var out := 2.05 * r
	var count := maxi(dwellings, 2)
	# Turned so none stands over the first pier.
	var first := atan2(-CORE_AT.x, -CORE_AT.z) + PI / count
	for one in count:
		var turn := first + TAU * one / count
		var way := Vector3(sin(turn), 0, cos(turn))
		_kit.truss(way * 0.86 * r + Vector3.UP * high, way * (out - 0.24 * r) + Vector3.UP * high, r * 0.12, HULL * 0.8)
		var at := way * out + Vector3.UP * high
		_kit.tube(at - Vector3.UP * 0.42 * r, at + Vector3.UP * 0.42 * r, 0.27 * r, 0.27 * r, Structure.DECKS, HULL * 0.9, 24)
		for end: float in [-1.0, 1.0]:
			var cap := at + Vector3.UP * end * 0.42 * r
			_kit.tube(cap - Vector3.UP * 0.03 * r, cap + Vector3.UP * 0.03 * r, 0.30 * r, 0.30 * r, Structure.PLATING, _accent, 24)
			var from := cap + Vector3.UP * end * 0.03 * r
			var to := from + Vector3.UP * end * 0.13 * r
			if end > 0.0:
				_kit.tube(from, to, 0.28 * r, 0.16 * r, Structure.PLATING, HULL, 24)
			else:
				_kit.tube(to, from, 0.16 * r, 0.28 * r, Structure.PLATING, HULL, 24)
			_kit.tube(to, to + Vector3.UP * end * 0.12 * r, 0.05 * r, 0.02 * r, Structure.MACHINERY, Structure.STEEL * 1.4, 8)
			_lamp(to + Vector3.UP * end * 0.13 * r, RED if end > 0.0 else WHITE)
		_kit.ring(at, Vector3.UP, 0.27 * r, 0.31 * r, 0.10 * r,
				[Structure.MACHINERY, Structure.PLATING, Structure.PLATING], HULL * 0.8, 24)


## The wings that take the light of the Sun, and the fins that give back the heat of the plant.
func _spread_wings() -> void:
	var r := _radius
	var along := Vector3(CORE_AT.x, 0, CORE_AT.z).normalized()
	var across := along.cross(Vector3.UP)
	for side: float in [-1.0, 1.0]:
		var foot := Vector3.UP * -1.72 * r
		var tip := foot + across * side * 2.3 * r
		_kit.truss(foot + across * side * 0.2 * r, tip, r * 0.07, HULL * 0.8, false)
		for panel in 5:
			var from := foot + across * side * (0.62 + panel * 0.34) * r
			var to := from + across * side * 0.31 * r
			for half: float in [-1.0, 1.0]:
				var near := along * half * 0.06 * r
				var far := along * half * 0.62 * r
				var thick := Vector3.UP * 0.006 * r
				_plank(from + near, to + near, to + far, from + far, thick)
		_lamp(tip, RED if side < 0.0 else GREEN, 0.02)
	for one in 4:
		var turn := TAU * (one + 0.5) / 4.0
		var out := Vector3(sin(turn), 0, cos(turn))
		var foot := out * 0.34 * r + Vector3.UP * -1.30 * r
		var thin := out.cross(Vector3.UP) * 0.008 * r
		var corners: Array[Vector3] = [foot, foot + out * 0.62 * r - Vector3.UP * 0.06 * r,
				foot + out * 0.62 * r - Vector3.UP * 0.72 * r, foot - Vector3.UP * 0.62 * r]
		_kit.face(corners[3] + thin, corners[2] + thin, corners[1] + thin, corners[0] + thin, Structure.MACHINERY, SHADE)
		_kit.face(corners[0] - thin, corners[1] - thin, corners[2] - thin, corners[3] - thin, Structure.MACHINERY, SHADE)
		for rib in 6:
			var share := (rib + 0.5) / 6.0
			_kit.tube(corners[0].lerp(corners[3], share), corners[1].lerp(corners[2], share), r * 0.009, r * 0.009,
					Structure.PLATING, HULL, 5)
		_kit.tube(corners[1], corners[2], r * 0.014, r * 0.014, Structure.PLATING, HULL, 6)


## A thin panel of cells, seen from above and below.
func _plank(a: Vector3, b: Vector3, c: Vector3, d: Vector3, thick: Vector3) -> void:
	var blue := Color(0.10, 0.14, 0.26)
	var turned := (c - a).cross(d - b).dot(thick) < 0.0
	if turned:
		_kit.face(d + thick, c + thick, b + thick, a + thick, Structure.CELLS, blue)
		_kit.face(a - thick, b - thick, c - thick, d - thick, Structure.PLATING, HULL * 0.6)
	else:
		_kit.face(a + thick, b + thick, c + thick, d + thick, Structure.CELLS, blue)
		_kit.face(d - thick, c - thick, b - thick, a - thick, Structure.PLATING, HULL * 0.6)
	_kit.tube(a, d, _radius * 0.008, _radius * 0.008, Structure.PLATING, HULL, 5)
	_kit.tube(d, c, _radius * 0.008, _radius * 0.008, Structure.PLATING, HULL, 5)


## The piers around the disc, the first one to our berth; the containers stand on them.
func _lay_piers(stacked: PackedColorArray) -> void:
	var tip := Vector3(-22.0, -7.0, 24.0) - _core
	var flat := Vector3(tip.x, 0, tip.z)
	for one in piers:
		var turned := Basis(Vector3.UP, TAU * one / piers)
		var length := flat.length() if one == 0 else _radius * (DISC + 2.0)
		var way := turned * flat.normalized()
		var hold := PackedColorArray()
		for index in range(one, stacked.size(), piers):
			hold.append(stacked[index])
		_kit.frame = Transform3D(Basis(Vector3.UP.cross(way), Vector3.UP, way), _core + Vector3.UP * tip.y)
		_pier(DISC * _radius * 0.96, length, hold)
	_kit.frame = Transform3D(Basis.IDENTITY, _core)


## A pier along +Z: its passage with its windows, its deck, the containers on both sides, its docking
## heads and the row of its lights.
func _pier(from: float, to: float, stacked: PackedColorArray) -> void:
	var span := to - from
	_kit.truss(Vector3(0, -5.5, from), Vector3(0, -5.5, to), 9.0, HULL * 0.75)
	var bays := maxi(roundi(span / 34.0), 2)
	var bay := span / bays
	for one in bays:
		var middle := from + (one + 0.5) * bay
		_kit.block(Vector3(0, 2.2, middle), Vector3(6.5, 5.2, bay - 2.0), Structure.DECKS, HULL * 0.9, 1.1)
		_kit.block(Vector3(0, 2.2, middle + bay / 2.0), Vector3(8.4, 7.0, 3.0), Structure.PLATING, _accent if one % 2 == 0 else SHADE, 0.8)
		_kit.strew(Vector3(-2.2, 4.8, middle + bay * 0.4), Vector3(2.2, 4.8, middle + bay * 0.4),
				Vector3(2.2, 4.8, middle - bay * 0.4), Vector3(-2.2, 4.8, middle - bay * 0.4), 4, 3.0, HULL * 0.7)
		for side: float in [-1.0, 1.0]:
			_kit.block(Vector3(side * 11.0, -1.1, middle), Vector3(14.0, 0.9, bay - 1.0), Structure.PLATING, SHADE)
			_kit.block(Vector3(side * 18.3, -0.5, middle), Vector3(0.6, 0.8, bay - 1.0), Structure.PLATING, _accent)
			_kit.block(Vector3(side * 18.3, 0.4, middle + bay / 2.0 - 1.5), Vector3(0.7, 0.9, 0.7), Structure.CELLS, WHITE, 0.0, 4.0)
			_kit.tube(Vector3(side * 5.0, -5.5, middle), Vector3(side * 16.5, -1.5, middle), 0.5, 0.5, Structure.PLATING, HULL * 0.7, 6)
	# The stacks, four high, from the core outwards.
	var rows := maxi(int((span - 40.0) / (CONTAINER_M.x + 1.2)), 1)
	for one in stacked.size():
		var level := one % 3
		var column := one / 3
		var side := -1.0 if column % 2 == 0 else 1.0
		var row := (column / 2) % rows
		var line := column / 2 / rows
		if line > 2:
			break
		_kit.frame = _kit.frame * Transform3D(Basis(Vector3.UP, PI / 2.0),
				Vector3(side * (7.6 + line * 3.1), -0.65 + (level + 0.5) * CONTAINER_M.y, from + 12.0 + row * (CONTAINER_M.x + 1.2)))
		_kit.container(Vector3.ZERO, CONTAINER_M, stacked[one])
		_kit.frame = _kit.frame * Transform3D(Basis(Vector3.UP, PI / 2.0),
				Vector3(side * (7.6 + line * 3.1), -0.65 + (level + 0.5) * CONTAINER_M.y, from + 12.0 + row * (CONTAINER_M.x + 1.2))).affine_inverse()
	# The head: a tower over a block of locks, one collar on each side and one at the end.
	_kit.block(Vector3(0, 0, to), Vector3(17, 14, 20), Structure.MACHINERY, Structure.STEEL * 1.3, 2.5)
	for side: float in [-1.0, 1.0]:
		_kit.armour(Vector3(side * 8.7, -6.5, to + side * 9.5), Vector3(side * 8.7, -6.5, to - side * 9.5),
				Vector3(side * 8.7, 3.5, to - side * 9.5), Vector3(side * 8.7, 3.5, to + side * 9.5), HULL, 0.15)
		_kit.tube(Vector3(side * 8.0, -1, to), Vector3(side * 12.0, -1, to), 3.4, 3.0, Structure.PLATING, _accent, 16)
		_kit.tube(Vector3(side * 11.9, -1, to), Vector3(side * 12.2, -1, to), 2.2, 2.2, Structure.CELLS, WHITE * 0.7, 14, false, 1.5)
		_lamp_at(Vector3(side * 8.6, 7.4, to + 9.0), GREEN if side > 0.0 else RED)
	_kit.stand(Vector3(0, 7, to - 2), Vector3(9, 6, 9), Structure.DECKS, HULL * 0.9, 1.2)
	_kit.stand(Vector3(0, 13, to - 2), Vector3(11, 3.4, 11), Structure.PLATING, SHADE, 0.6)
	_kit.panes(Vector3(-5.5, 13.2, to + 3.5), Vector3(5.5, 13.2, to + 3.5), Vector3(5.5, 16.0, to + 3.5), Vector3(-5.5, 16.0, to + 3.5), 6)
	_kit.tube(Vector3(2, 16, to - 3), Vector3(2, 28, to - 3), 0.35, 0.12, Structure.PLATING, HULL, 6)
	_lamp_at(Vector3(2, 28.4, to - 3), RED)


func _lamp_at(at: Vector3, colour: Color) -> void:
	_kit.block(at, Vector3.ONE, Structure.CELLS, colour, 0.0, 4.0)


## The gangway between the head of the first pier and the hull at the berth, and the two arms that hold it.
func _gangway() -> Node3D:
	var kit := Structure.new(5)
	kit.plate = 2.0
	for step in 4:
		kit.tube(Vector3(-10.5 + step * 3.0, -8, 24), Vector3(-8.0 + step * 3.0, -8, 24), 2.3, 2.3, Structure.PLATING, HULL, 14)
		kit.tube(Vector3(-8.0 + step * 3.0, -8, 24), Vector3(-7.5 + step * 3.0, -8, 24), 2.6, 2.6, Structure.PLATING, SHADE, 14)
	for z: float in [13.0, 35.0]:
		kit.truss(Vector3(-16, -8, z), Vector3(1, -6, z), 2.4, _accent, false)
		kit.block(Vector3(1.4, -6, z), Vector3(1.6, 5, 5), Structure.PLATING, SHADE, 0.4)
	var instance := _drawn(kit)
	instance.name = GANGWAY
	return instance
