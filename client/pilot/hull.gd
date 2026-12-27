extends RefCounted
## The outside of a vessel seen from space, drawn from the sheet of its class: its dimensions, and the
## containers it takes for its size, which make it a hauler on a bare spine, a plated freighter, a
## vessel of war or a small craft. Used plates over machinery, engines that burn, fins that shed
## their heat. Nose towards -Z.

const Interior := preload("res://deck/interior.gd")
const Repository := preload("res://scripts/repository.gd")
const Structure := preload("res://pilot/structure.gd")
const FLAME := preload("res://pilot/flame.gdshader")
## The name of the part of a hull that is folded away at a dock.
const RADIATORS := "Radiators"
## The name of the part that burns when the engines run.
const FLAMES := "Flames"
## A container: its width, height and length, in metres.
const CONTAINER_M := Vector3(2.6, 2.9, 12.2)
const MOST_CONTAINERS := 420
## The kinds of hulls.
const SMALL := 0
const FREIGHTER := 1
const HAULER := 2
const ESCORT := 3
const CRUISER := 4
## Under this length a vessel is a small craft; over that one a vessel of war is a cruiser.
const SMALL_M := 45.0
const CRUISER_M := 200.0
## The share of the volume of a hull its containers fill: over the first it is a hauler, over the second
## it carries them against its sides.
const HAULS := 0.007
const PACKED := 0.02
## What a span of a hull shows: plates, plates of the livery, bare machinery, decks, or a bridge.
const PLAIN := 0
const LIVERY := 1
const BARE := 2
const DECKS := 3
const BRIDGE := 4
## The volumes of each kind of hull. Of each: how far it stands off the axis, then its sections from
## nose to stern: the share of the length, the half width, the top and the bottom in shares of the half
## dimensions, how much of the width the top and the bottom keep flat, the heights where the
## sides start and end in shares of the height, and what is seen from there to the next.
const VOLUMES := {
	SMALL: [
		[0.0, [
			[0.00, 0.20, -0.16, -0.44, 0.6, 0.6, 0.6, 0.3, PLAIN], [0.10, 0.36, 0.02, -0.58, 0.6, 0.6, 0.7, 0.3, BRIDGE],
			[0.26, 0.48, 0.48, -0.66, 0.55, 0.6, 0.6, 0.25, PLAIN], [0.40, 0.50, 0.56, -0.70, 0.6, 0.6, 0.65, 0.25, LIVERY],
			[0.46, 0.50, 0.56, -0.70, 0.6, 0.6, 0.65, 0.25, PLAIN], [0.72, 0.50, 0.52, -0.66, 0.6, 0.6, 0.65, 0.25, BARE],
			[0.90, 0.38, 0.36, -0.48, 0.6, 0.6, 0.65, 0.3, PLAIN]]],
		[0.70, [
			[0.36, 0.10, 0.02, -0.12, 0.5, 0.5, 0.6, 0.4, PLAIN], [0.44, 0.26, 0.22, -0.32, 0.6, 0.6, 0.7, 0.3, PLAIN],
			[0.66, 0.28, 0.24, -0.34, 0.6, 0.6, 0.7, 0.3, BARE], [0.72, 0.26, 0.22, -0.32, 0.6, 0.6, 0.7, 0.3, LIVERY],
			[0.76, 0.26, 0.22, -0.32, 0.6, 0.6, 0.7, 0.3, PLAIN], [0.90, 0.20, 0.16, -0.26, 0.6, 0.6, 0.7, 0.3, PLAIN]]],
	],
	FREIGHTER: [
		[0.0, [
			[0.00, 0.15, -0.04, -0.24, 0.6, 0.6, 0.6, 0.4, PLAIN], [0.05, 0.27, 0.08, -0.36, 0.6, 0.6, 0.6, 0.3, PLAIN],
			[0.15, 0.40, 0.28, -0.48, 0.62, 0.6, 0.62, 0.3, LIVERY], [0.18, 0.42, 0.32, -0.50, 0.62, 0.6, 0.62, 0.3, PLAIN],
			[0.31, 0.50, 0.46, -0.58, 0.62, 0.6, 0.62, 0.3, BARE], [0.32, 0.42, 0.36, -0.46, 0.7, 0.7, 0.7, 0.3, BARE],
			[0.42, 0.42, 0.36, -0.46, 0.7, 0.7, 0.7, 0.3, BARE], [0.43, 0.52, 0.48, -0.62, 0.62, 0.6, 0.66, 0.3, PLAIN],
			[0.62, 0.55, 0.52, -0.64, 0.62, 0.6, 0.66, 0.3, LIVERY], [0.65, 0.55, 0.52, -0.64, 0.62, 0.6, 0.66, 0.3, PLAIN],
			[0.84, 0.50, 0.46, -0.56, 0.62, 0.6, 0.66, 0.3, BARE], [0.85, 0.42, 0.38, -0.46, 0.62, 0.6, 0.66, 0.3, BARE],
			[0.92, 0.38, 0.32, -0.40, 0.62, 0.6, 0.66, 0.3, PLAIN]]],
		[0.0, [
			[0.19, 0.10, 0.30, 0.10, 0.6, 1.0, 0.7, 0.2, PLAIN], [0.235, 0.18, 0.58, 0.10, 0.7, 1.0, 0.8, 0.2, BRIDGE],
			[0.27, 0.21, 0.74, 0.10, 0.72, 1.0, 0.86, 0.2, PLAIN], [0.38, 0.21, 0.75, 0.10, 0.72, 1.0, 0.86, 0.2, BARE],
			[0.40, 0.16, 0.64, 0.10, 0.72, 1.0, 0.86, 0.2, BARE], [0.47, 0.13, 0.50, 0.10, 0.72, 1.0, 0.86, 0.2, PLAIN]]],
		[0.74, [
			[0.46, 0.10, 0.02, -0.16, 0.5, 0.5, 0.6, 0.4, PLAIN], [0.52, 0.22, 0.24, -0.36, 0.62, 0.62, 0.7, 0.3, PLAIN],
			[0.64, 0.24, 0.28, -0.40, 0.62, 0.62, 0.7, 0.3, BARE], [0.67, 0.24, 0.28, -0.40, 0.62, 0.62, 0.7, 0.3, PLAIN],
			[0.82, 0.24, 0.28, -0.40, 0.62, 0.62, 0.7, 0.3, LIVERY], [0.85, 0.22, 0.24, -0.36, 0.62, 0.62, 0.7, 0.3, BARE],
			[0.89, 0.18, 0.20, -0.32, 0.62, 0.62, 0.7, 0.3, PLAIN]]],
	],
	HAULER: [
		[0.0, [
			[0.00, 0.22, 0.02, -0.24, 0.6, 0.6, 0.6, 0.4, PLAIN], [0.025, 0.40, 0.22, -0.42, 0.66, 0.66, 0.66, 0.34, DECKS],
			[0.09, 0.52, 0.42, -0.52, 0.66, 0.66, 0.7, 0.3, LIVERY], [0.10, 0.52, 0.42, -0.52, 0.66, 0.66, 0.7, 0.3, DECKS],
			[0.165, 0.52, 0.42, -0.52, 0.66, 0.66, 0.7, 0.3, BARE], [0.20, 0.34, 0.30, -0.36, 0.66, 0.66, 0.7, 0.3, PLAIN]]],
		[0.0, [
			[0.06, 0.12, 0.40, 0.20, 0.7, 1.0, 0.7, 0.2, PLAIN], [0.075, 0.24, 0.62, 0.20, 0.72, 1.0, 0.8, 0.2, BRIDGE],
			[0.09, 0.28, 0.80, 0.20, 0.76, 1.0, 0.86, 0.2, DECKS], [0.135, 0.28, 0.80, 0.20, 0.76, 1.0, 0.86, 0.2, BARE],
			[0.15, 0.20, 0.44, 0.20, 0.76, 1.0, 0.86, 0.2, PLAIN]]],
		[0.0, [
			[0.655, 0.34, 0.30, -0.34, 0.66, 0.66, 0.7, 0.3, BARE], [0.67, 0.66, 0.56, -0.58, 0.66, 0.66, 0.72, 0.28, PLAIN],
			[0.75, 0.70, 0.60, -0.62, 0.66, 0.66, 0.72, 0.28, LIVERY], [0.76, 0.70, 0.60, -0.62, 0.66, 0.66, 0.72, 0.28, PLAIN],
			[0.84, 0.70, 0.60, -0.62, 0.66, 0.66, 0.72, 0.28, BARE], [0.90, 0.56, 0.48, -0.50, 0.66, 0.66, 0.72, 0.28, BARE],
			[0.93, 0.50, 0.42, -0.44, 0.66, 0.66, 0.72, 0.28, PLAIN]]],
	],
	ESCORT: [
		[0.0, [
			[0.00, 0.10, -0.02, -0.18, 0.5, 0.5, 0.6, 0.4, PLAIN], [0.08, 0.24, 0.14, -0.34, 0.5, 0.5, 0.56, 0.34, PLAIN],
			[0.21, 0.40, 0.32, -0.50, 0.5, 0.5, 0.56, 0.34, LIVERY], [0.225, 0.41, 0.33, -0.51, 0.5, 0.5, 0.56, 0.34, PLAIN],
			[0.40, 0.50, 0.46, -0.58, 0.52, 0.5, 0.58, 0.34, BARE], [0.41, 0.42, 0.38, -0.48, 0.6, 0.6, 0.66, 0.34, BARE],
			[0.47, 0.42, 0.38, -0.48, 0.6, 0.6, 0.66, 0.34, BARE], [0.48, 0.54, 0.50, -0.60, 0.52, 0.5, 0.62, 0.34, PLAIN],
			[0.80, 0.54, 0.50, -0.56, 0.52, 0.5, 0.62, 0.34, BARE], [0.81, 0.44, 0.40, -0.46, 0.6, 0.6, 0.62, 0.34, BARE],
			[0.93, 0.40, 0.34, -0.40, 0.6, 0.6, 0.62, 0.34, PLAIN]]],
		[0.0, [
			[0.25, 0.05, 0.36, 0.10, 0.5, 1.0, 0.7, 0.2, PLAIN], [0.315, 0.13, 0.58, 0.10, 0.6, 1.0, 0.8, 0.2, BRIDGE],
			[0.34, 0.16, 0.72, 0.10, 0.6, 1.0, 0.88, 0.2, DECKS], [0.45, 0.17, 0.78, 0.10, 0.6, 1.0, 0.88, 0.2, LIVERY],
			[0.465, 0.17, 0.78, 0.10, 0.6, 1.0, 0.88, 0.2, PLAIN], [0.52, 0.12, 0.64, 0.10, 0.6, 1.0, 0.88, 0.2, BARE],
			[0.60, 0.08, 0.50, 0.10, 0.6, 1.0, 0.88, 0.2, PLAIN]]],
		[0.62, [
			[0.17, 0.05, -0.04, -0.14, 0.5, 0.5, 0.6, 0.4, PLAIN], [0.23, 0.16, 0.10, -0.26, 0.6, 0.6, 0.7, 0.3, PLAIN],
			[0.38, 0.17, 0.12, -0.28, 0.6, 0.6, 0.7, 0.3, BARE], [0.43, 0.10, 0.04, -0.20, 0.6, 0.6, 0.7, 0.3, PLAIN]]],
		[0.74, [
			[0.53, 0.06, 0.00, -0.14, 0.5, 0.5, 0.6, 0.4, PLAIN], [0.60, 0.20, 0.20, -0.32, 0.6, 0.6, 0.7, 0.3, PLAIN],
			[0.80, 0.24, 0.24, -0.36, 0.6, 0.6, 0.7, 0.3, LIVERY], [0.815, 0.24, 0.24, -0.36, 0.6, 0.6, 0.7, 0.3, BARE],
			[0.89, 0.18, 0.18, -0.30, 0.6, 0.6, 0.7, 0.3, PLAIN]]],
	],
	CRUISER: [
		[0.17, [
			[0.00, 0.03, 0.00, -0.08, 0.5, 0.5, 0.6, 0.4, PLAIN], [0.10, 0.09, 0.06, -0.14, 0.5, 0.5, 0.6, 0.4, PLAIN],
			[0.30, 0.13, 0.12, -0.20, 0.5, 0.5, 0.6, 0.4, PLAIN]]],
		[0.0, [
			[0.20, 0.16, 0.04, -0.10, 0.6, 0.6, 0.6, 0.4, PLAIN], [0.24, 0.34, 0.12, -0.18, 0.6, 0.6, 0.62, 0.42, PLAIN],
			[0.40, 0.50, 0.18, -0.26, 0.6, 0.6, 0.62, 0.42, LIVERY], [0.41, 0.51, 0.18, -0.26, 0.6, 0.6, 0.62, 0.42, PLAIN],
			[0.62, 0.72, 0.24, -0.32, 0.6, 0.6, 0.62, 0.42, PLAIN], [0.82, 0.92, 0.28, -0.36, 0.6, 0.6, 0.62, 0.42, BARE],
			[0.84, 0.86, 0.26, -0.34, 0.6, 0.6, 0.62, 0.42, PLAIN], [0.93, 0.78, 0.24, -0.32, 0.6, 0.6, 0.62, 0.42, PLAIN]]],
		[0.0, [
			[0.36, 0.12, 0.16, 0.05, 0.6, 1.0, 0.8, 0.2, PLAIN], [0.42, 0.26, 0.36, 0.05, 0.7, 1.0, 0.85, 0.2, DECKS],
			[0.66, 0.42, 0.44, 0.05, 0.7, 1.0, 0.85, 0.2, DECKS], [0.86, 0.46, 0.44, 0.05, 0.7, 1.0, 0.85, 0.2, BARE],
			[0.90, 0.38, 0.30, 0.05, 0.7, 1.0, 0.85, 0.2, PLAIN]]],
		[0.0, [
			[0.52, 0.10, 0.42, 0.20, 0.6, 1.0, 0.8, 0.2, PLAIN], [0.56, 0.20, 0.58, 0.20, 0.7, 1.0, 0.85, 0.2, DECKS],
			[0.82, 0.28, 0.62, 0.20, 0.7, 1.0, 0.85, 0.2, BARE], [0.84, 0.22, 0.42, 0.20, 0.7, 1.0, 0.85, 0.2, PLAIN]]],
		[0.0, [
			[0.655, 0.07, 0.60, 0.40, 0.6, 1.0, 0.8, 0.2, PLAIN], [0.67, 0.11, 0.80, 0.40, 0.7, 1.0, 0.9, 0.2, DECKS],
			[0.74, 0.11, 0.80, 0.40, 0.7, 1.0, 0.9, 0.2, BARE], [0.755, 0.08, 0.60, 0.40, 0.7, 1.0, 0.9, 0.2, PLAIN]]],
		[0.0, [
			[0.660, 0.18, 0.84, 0.76, 0.8, 0.9, 0.7, 0.3, BRIDGE], [0.672, 0.24, 0.92, 0.74, 0.8, 0.9, 0.7, 0.3, DECKS],
			[0.715, 0.24, 0.92, 0.74, 0.8, 0.9, 0.7, 0.3, PLAIN], [0.725, 0.20, 0.86, 0.76, 0.8, 0.9, 0.7, 0.3, PLAIN]]],
		[0.0, [
			[0.55, 0.10, -0.26, -0.34, 1.0, 0.6, 0.7, 0.3, PLAIN], [0.60, 0.24, -0.26, -0.56, 1.0, 0.7, 0.8, 0.2, DECKS],
			[0.80, 0.26, -0.26, -0.60, 1.0, 0.7, 0.8, 0.2, BARE], [0.84, 0.20, -0.26, -0.46, 1.0, 0.7, 0.8, 0.2, PLAIN]]],
	],
}
## The engines of each kind: how far off the axis, up, along, and their radius in shares of the half
## height.
const ENGINES := {
	SMALL: [[0.70, -0.05, 0.90, 0.20], [0.0, -0.06, 0.90, 0.26]],
	FREIGHTER: [[0.74, -0.06, 0.89, 0.25], [0.0, -0.04, 0.92, 0.32]],
	HAULER: [[0.27, 0.22, 0.93, 0.22], [0.27, -0.24, 0.93, 0.22]],
	ESCORT: [[0.74, -0.06, 0.89, 0.23], [0.19, -0.03, 0.93, 0.27]],
	CRUISER: [[0.62, -0.04, 0.93, 0.17], [0.32, -0.04, 0.93, 0.21], [0.0, -0.04, 0.93, 0.25]],
}

static var _sheets: Dictionary[String, Dictionary] = {}


## Width, height and length of the class whose `id` or designation is `vessel_class`, in metres.
static func dimensions(vessel_class: String) -> Vector3:
	_read_classes()
	return _sheets.get(vessel_class, {"size": Vector3(9, 9, 20)}).size


## Whether that class has a post to fire from.
static func armed(vessel_class: String) -> bool:
	_read_classes()
	return _sheets.get(vessel_class, {}).has("post")


## Where its post to fire from stands, from the middle of the hull: metres to starboard, then aft.
static func post(vessel_class: String) -> Vector2:
	_read_classes()
	return _sheets.get(vessel_class, {}).get("post", Vector2.ZERO)


## The kind of hull of that class.
static func kind(vessel_class: String) -> int:
	var size := dimensions(vessel_class)
	if size.z < SMALL_M:
		return SMALL
	var held := CONTAINER_M.x * CONTAINER_M.y * CONTAINER_M.z * _containers(vessel_class)
	var share := held / (size.x * size.y * size.z)
	if share > PACKED:
		return FREIGHTER
	if share > HAULS:
		return HAULER
	return CRUISER if size.z > CRUISER_M else ESCORT


static func _containers(vessel_class: String) -> int:
	_read_classes()
	return _sheets.get(vessel_class, {}).get("containers", 0)


static func _read_classes() -> void:
	if not _sheets.is_empty():
		return
	var folder := Repository.root().path_join(Interior.SHEETS)
	for file in DirAccess.get_files_at(folder):
		var sheet: Variant = null
		if file.ends_with(".json"):
			sheet = JSON.parse_string(FileAccess.get_file_as_string(folder.path_join(file)))
		if sheet is not Dictionary or not sheet.has("dimensions_m"):
			continue
		var size: Dictionary = sheet.dimensions_m
		var metres := Vector3(size.largeur, size.hauteur, size.longueur)
		var known := {"size": metres, "containers": int(sheet.soute.get("caissons", 0))}
		for piece: Dictionary in sheet.plan.pieces:
			if piece.get("categorie") == "security":
				var rect: Array = piece.rect
				known.post = Vector2(rect[1] + rect[3] / 2.0 - metres.x / 2.0,
						rect[0] + rect[2] / 2.0 - metres.z / 2.0)
		_sheets[str(sheet.id)] = known
		_sheets[str(sheet.designation)] = known


## The highest point of the hull of that class `across` to starboard and `along` aft of its middle;
## where the hull is narrower, the one nearest its axis.
static func on_deck(vessel_class: String, across: float, along: float) -> Vector3:
	var half := dimensions(vessel_class) / 2.0
	for attempt in 5:
		var up := _top(vessel_class, half, across, along)
		if up > -INF:
			return Vector3(across, up, along)
		across *= 0.5 if attempt < 3 else 0.0
	return Vector3(0.0, _spine_width(half) / 2.0, along)


## Where its turret stands, clear of the hull around it.
static func mount(vessel_class: String) -> Vector3:
	var at := post(vessel_class)
	var size := dimensions(vessel_class)
	var up := on_deck(vessel_class, at.x, at.y).y
	for across: float in [-0.3, -0.15, 0.15, 0.3]:
		for along: float in [-0.06, 0.0, 0.06]:
			up = maxf(up, on_deck(vessel_class, at.x + across * size.x, at.y + along * size.z).y)
	return Vector3(at.x, up, at.y)


## How high the hull is there; nothing is there under -INF.
static func _top(vessel_class: String, half: Vector3, across: float, along: float) -> float:
	var share := clampf(along / half.z / 2.0 + 0.5, 0.0, 1.0)
	var highest := -INF
	for volume: Array in VOLUMES[kind(vessel_class)]:
		var sections: Array = volume[1]
		if share < sections[0][0] or share > sections[-1][0]:
			continue
		var index := 0
		while index < sections.size() - 2 and sections[index + 1][0] < share:
			index += 1
		var here := _between(sections[index], sections[index + 1], share)
		var out := absf(absf(across) / half.x - float(volume[0]))
		if out <= here[1]:
			var shoulder := lerpf(here[3], here[2], here[6])
			var flat: float = here[1] * here[4]
			highest = maxf(highest, here[2] if out <= flat
					else lerpf(here[2], shoulder, (out - flat) / maxf(here[1] - flat, 0.001)))
	return highest * half.y


static func _spine_width(half: Vector3) -> float:
	return minf(half.x, half.y) * 0.34


static func _between(front: Array, back: Array, share: float) -> Array:
	var way := clampf((share - front[0]) / (back[0] - front[0]), 0.0, 1.0)
	var found := []
	for index in 8:
		found.append(lerpf(front[index], back[index], way))
	return found


## The hull of that class; `livery` tints its bands, `seed_value` its plates and what stands on them.
static func build(vessel_class: String, livery: Color, seed_value: int) -> Node3D:
	var hull := Node3D.new()
	var size := dimensions(vessel_class)
	var half := size / 2.0
	var is_a := kind(vessel_class)
	var kit := Structure.new(seed_value)
	kit.plate = clampf(size.z / 15.0, 0.9, 14.0)
	kit.thickness = clampf(size.z / 330.0, 0.03, 0.6)
	var grain := clampf(size.z / 4.0, 5.0, 40.0)
	kit.tiles = [grain, grain * 0.6, clampf(size.z * 0.6, 12.0, 48.0), 1.0, 8.0, 24.0]
	var paint := Color(0.60, 0.60, 0.585).lerp(livery, 0.10)
	for volume: Array in VOLUMES[is_a]:
		for side: float in [-1.0, 1.0] if volume[0] > 0.0 else [1.0]:
			_volume(kit, volume[1], side * volume[0], half, paint, livery)
	if is_a == HAULER:
		_spine(kit, half, _containers(vessel_class))
	elif is_a == FREIGHTER:
		_racks(kit, half, _containers(vessel_class))
	var flames := Node3D.new()
	flames.name = FLAMES
	for engine: Array in ENGINES[is_a]:
		for side: float in [-1.0, 1.0] if engine[0] > 0.0 else [1.0]:
			_engine(kit, flames, Vector3(side * engine[0] * half.x, engine[1] * half.y,
					(engine[2] - 0.5) * size.z), engine[3] * minf(half.y, half.x), size.z)
	_fit(kit, vessel_class, half, paint)
	hull.add_child(_shown(kit))
	hull.add_child(flames)
	hull.add_child(_radiators(half, is_a, seed_value))
	return hull


## Folds the radiators and puts the engines out while `moored`.
static func moor(hull: Node3D, moored: bool) -> void:
	(hull.get_node(RADIATORS) as Node3D).visible = not moored
	(hull.get_node(FLAMES) as Node3D).visible = not moored


static func _shown(kit: Structure) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.mesh = kit.mesh()
	instance.material_override = Structure.paint()
	return instance


## A material that shines by itself.
static func glow(colour: Color, alpha: float) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = Color(colour, alpha)
	if alpha < 1.0:
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		material.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	return material


## The eight points of a section, from the top on starboard round by the bottom.
static func _points(section: Array, off: float, half: Vector3) -> Array[Vector3]:
	var along: float = (section[0] - 0.5) * 2.0 * half.z
	var wide: float = section[1] * half.x
	var top: float = section[2] * half.y
	var low: float = section[3] * half.y
	var upper := lerpf(low, top, section[6])
	var under := lerpf(low, top, section[7])
	var found: Array[Vector3] = []
	for point: Vector2 in [Vector2(wide * section[4], top), Vector2(wide, upper), Vector2(wide, under),
			Vector2(wide * section[5], low), Vector2(-wide * section[5], low), Vector2(-wide, under),
			Vector2(-wide, upper), Vector2(-wide * section[4], top)]:
		found.append(Vector3(off * half.x + point.x, point.y, along))
	return found


static func _volume(kit: Structure, sections: Array, off: float, half: Vector3, paint: Color,
		livery: Color) -> void:
	for index in sections.size() - 1:
		var front := _points(sections[index], off, half)
		var back := _points(sections[index + 1], off, half)
		var shows: int = sections[index][8]
		for side in 8:
			var next := (side + 1) % 8
			var a := back[next]
			var b := front[next]
			var c := front[side]
			var d := back[side]
			var long := a.distance_to(b)
			match shows:
				BARE:
					kit.face(a, b, c, d, Structure.MACHINERY, Structure.STEEL * 1.3)
					kit.strew(a, b, c, d, clampi(int(long * b.distance_to(c) / pow(kit.plate, 2.0) * 1.6), 1, 14),
							minf(kit.plate * 0.7, b.distance_to(c) * 0.3), Structure.STEEL * 1.5)
				DECKS when side in [0, 1, 2, 4, 5, 6]:
					kit.face(a, b, c, d, Structure.DECKS, paint)
				LIVERY:
					kit.armour(a, b, c, d, livery if side != 3 else paint * 0.6)
				BRIDGE when side in [0, 6, 7]:
					kit.armour(a, b, c, d, paint * 0.7, 0.0)
					var count := clampi(int(b.distance_to(a) / 1.6), 1, 5) if side != 7 \
							else clampi(int(c.distance_to(b) / 1.5), 3, 16)
					if side == 7:
						# The windows of the bridge stand across, one beside the other.
						kit.panes(b, c, d, a, count, 0.34, 0.80)
					else:
						kit.panes(a, b, c, d, count, 0.35, 0.78)
				_:
					# The belly is darker.
					kit.armour(a, b, c, d, paint * (0.62 if side in [2, 3, 4] else 1.0))
					if side == 7 and long > kit.plate * 1.4:
						kit.strew(a, b, c, d, clampi(int(long / kit.plate * 1.2), 1, 7), kit.plate * 0.55, paint * 0.8)
	_cap(kit, _points(sections[0], off, half), false, paint)
	_cap(kit, _points(sections[-1], off, half), true, paint)


## Closes a volume at one end.
static func _cap(kit: Structure, points: Array[Vector3], stern: bool, paint: Color) -> void:
	for corners: Array in [[0, 7, 6, 1], [1, 6, 5, 2], [2, 5, 4, 3]]:
		var ends: Array[Vector3] = []
		for index: int in corners:
			ends.append(points[index])
		if stern:
			kit.face(ends[0], ends[1], ends[2], ends[3], Structure.MACHINERY, Structure.STEEL * 1.2)
		else:
			ends.reverse()
			kit.face(ends[0], ends[1], ends[2], ends[3], Structure.PLATING, paint * 0.8)


## The bare spine of a hauler, between its command block and its engines: tanks, then its containers
## in stacks on the four sides, each in its cradle.
static func _spine(kit: Structure, half: Vector3, count: int) -> void:
	var from := -0.30 * 2.0 * half.z
	var to := 0.158 * 2.0 * half.z
	var wide := _spine_width(half)
	kit.truss(Vector3(0, 0, from), Vector3(0, 0, to), wide, Structure.STEEL * 1.7)
	# Its tanks, ahead of the engines.
	var ball := minf(half.x, half.y) * 0.27
	var aft := to - ball * 1.3
	for side: float in [-1.0, 1.0]:
		for up: float in [-1.0, 1.0]:
			var at := Vector3(side * (wide * 0.5 + ball * 0.95), up * ball * 1.08, aft)
			kit.dome(at, Vector3.FORWARD, ball, ball, Structure.PLATING, Color(0.62, 0.60, 0.56), 18, 2.0)
			kit.tube(at - Vector3(0, 0, ball * 0.12), at + Vector3(0, 0, ball * 0.12), ball * 1.03, ball * 1.03,
					Structure.MACHINERY, Structure.STEEL, 18)
	var room := aft - ball * 1.5 - from
	var box := CONTAINER_M
	var rows := maxi(int(room / (box.z + 1.2)), 1)
	count = mini(count, MOST_CONTAINERS)
	var each := ceili(count / float(rows) / 4.0)
	var columns := maxi(ceili(sqrt(each)), 1)
	# A small load is carried on large cradles, so the hauler never looks empty.
	var pitch := room / rows
	var colours: Array[Color] = [Color(0.52, 0.20, 0.13), Color(0.20, 0.31, 0.38), Color(0.55, 0.42, 0.18),
			Color(0.42, 0.43, 0.42), Color(0.25, 0.33, 0.24)]
	var left := count
	for row in rows:
		var along := from + (row + 0.5) * pitch
		for quarter in 4:
			var way := Vector3.RIGHT if quarter == 0 else Vector3.LEFT if quarter == 1 \
					else Vector3.UP if quarter == 2 else Vector3.DOWN
			var side := Vector3.UP if quarter < 2 else Vector3.RIGHT
			var deep := box.x if quarter < 2 else box.y
			var broad := box.y if quarter < 2 else box.x
			var layers := ceili(each / float(columns))
			var reach := wide / 2.0 + layers * deep + 0.8
			for end: float in [-0.5, 0.5]:
				var beam := Vector3(0, 0, along + end * pitch * 0.92)
				kit.block(beam + way * reach / 2.0, way.abs() * reach + side.abs() * 0.5 + Vector3(0, 0, 0.5),
						Structure.PLATING, Structure.STEEL * 1.5)
				kit.block(beam + way * reach, way.abs() * 0.5 + side.abs() * (columns * broad + 1.0) + Vector3(0, 0, 0.5),
						Structure.PLATING, Color(0.55, 0.36, 0.10))
			for one in each:
				if left <= 0:
					return
				left -= 1
				var at := way * (wide / 2.0 + 0.4 + deep * (one / columns + 0.5)) \
						+ side * broad * (one % columns - (columns - 1) / 2.0) + Vector3(0, 0, along)
				_container(kit, at, box, colours[kit.random.randi() % colours.size()])


## The containers of a freighter, held against its sides at its waist.
static func _racks(kit: Structure, half: Vector3, count: int) -> void:
	var box := CONTAINER_M
	for one in mini(count, 8):
		var side := -1.0 if one % 2 == 0 else 1.0
		var row := one / 2
		var at := Vector3(side * (half.x * 0.42 + box.x * 0.5 + 0.35), (0.5 - row) * (box.y + 0.5) - half.y * 0.06,
				(0.37 - 0.5) * 2.0 * half.z)
		_container(kit, at, box, Color(0.50, 0.27, 0.10) if one % 3 == 0 else Color(0.36, 0.38, 0.38))
		for end: float in [-0.36, 0.36]:
			kit.block(at + Vector3(0, 0, end * box.z), Vector3(box.x + 0.3, box.y + 0.25, 0.35), Structure.PLATING,
					Structure.STEEL * 1.3)


static func _container(kit: Structure, at: Vector3, box: Vector3, colour: Color) -> void:
	kit.container(at, box, colour * kit.random.randf_range(0.8, 1.15))


## An engine whose bell starts at `at`: its housing, its pipes, its bell, and its fire in `flames`.
static func _engine(kit: Structure, flames: Node3D, at: Vector3, radius: float, long: float) -> void:
	var back := Vector3(0, 0, minf(radius * 1.5, long * 0.075))
	kit.tube(at - back * 0.8, at, radius * 0.92, radius * 0.80, Structure.MACHINERY, Structure.STEEL * 1.4, 20)
	for hoop: float in [-0.7, -0.3]:
		kit.tube(at + back * hoop, at + back * (hoop + 0.12), radius * 1.0, radius * 0.98, Structure.PLATING,
				Structure.STEEL, 20)
	kit.tube(at, at + back, radius * 0.62, radius, Structure.PLATING, Structure.DARK * 1.5, 24, true)
	kit.tube(at + back * 0.9, at + back, radius * 1.03, radius * 1.05, Structure.PLATING, Structure.STEEL * 1.2, 24, true)
	kit.tube(at + back * 0.1, at + back, radius * 0.5, radius * 0.97, Structure.CELLS, Structure.DARK, 24, false,
			0.0, true)
	for pipe in 6:
		var way := Vector3(cos(TAU * pipe / 6.0), sin(TAU * pipe / 6.0), 0)
		kit.tube(at - back * 0.5 + way * radius, at + back * 0.75 + way * radius * 0.98, radius * 0.06, radius * 0.05,
				Structure.PLATING, Structure.STEEL * 1.3, 6)
	var throat := MeshInstance3D.new()
	var disc := CylinderMesh.new()
	disc.top_radius = radius * 0.86
	disc.bottom_radius = radius * 0.86
	disc.height = radius * 0.02
	disc.radial_segments = 24
	throat.mesh = disc
	throat.material_override = glow(Color(0.80, 0.92, 1.0), 1.0)
	throat.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	throat.rotation.x = PI / 2.0
	throat.position = at + back * 0.72
	flames.add_child(throat)
	_flame(flames, at + back * 0.75, radius * 0.86)


static func _flame(flames: Node3D, at: Vector3, radius: float) -> void:
	for layer: Array in [[0.92, 3.6, Color(0.72, 0.86, 1.0), 0.9], [1.06, 11.0, Color(0.20, 0.42, 1.0), 0.34]]:
		var instance := MeshInstance3D.new()
		var cone := CylinderMesh.new()
		cone.bottom_radius = radius * layer[0]
		cone.top_radius = radius * 0.12
		cone.height = radius * layer[1]
		cone.radial_segments = 20
		instance.mesh = cone
		var jet := ShaderMaterial.new()
		jet.shader = FLAME
		jet.set_shader_parameter("colour", layer[2])
		jet.set_shader_parameter("strength", layer[3])
		jet.set_shader_parameter("half_length", cone.height / 2.0)
		instance.material_override = jet
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		instance.position = at + Vector3(0, 0, cone.height / 2.0)
		instance.rotation.x = PI / 2.0
		flames.add_child(instance)


## What stands on the plates: guns, dishes, masts, docking ports and lights, clear of the post to
## fire from.
static func _fit(kit: Structure, vessel_class: String, half: Vector3, paint: Color) -> void:
	var is_a := kind(vessel_class)
	var scale := clampf(half.z / 30.0, 0.35, 4.0)
	var at_post := post(vessel_class)
	var guns := {SMALL: [], FREIGHTER: [Vector2(0.30, 0.24)], HAULER: [Vector2(0.5, 0.82)],
			ESCORT: [Vector2(0.30, 0.34), Vector2(0.62, 0.32), Vector2(0.34, 0.76), Vector2(0.74, 0.72)],
			CRUISER: [Vector2(0.34, 0.30), Vector2(0.45, 0.38), Vector2(0.56, 0.50), Vector2(0.70, 0.64),
					Vector2(0.84, 0.78), Vector2(0.24, 0.60), Vector2(0.36, 0.78)]}
	if armed(vessel_class):
		for gun: Vector2 in guns[is_a]:
			for side: float in [-1.0, 1.0]:
				var on := Vector2(side * gun.x * half.x, (gun.y - 0.5) * 2.0 * half.z)
				if on.distance_to(at_post) > 5.0 * scale:
					_gun(kit, on_deck(vessel_class, on.x, on.y), scale * 0.85, side)
		# The drum its turret turns on.
		var stands := mount(vessel_class)
		var foot := on_deck(vessel_class, at_post.x, at_post.y) - Vector3(0, 1.0, 0)
		foot.x = stands.x
		kit.tube(foot, stands + Vector3(0, 0.3, 0), 2.6, 2.3, Structure.MACHINERY, Structure.STEEL * 1.4, 20)
		kit.tube(stands + Vector3(0, 0.3, 0), stands + Vector3(0, 0.75, 0), 2.0, 1.9, Structure.PLATING, paint * 0.8, 20)
	# The masts and the dish, on the highest part.
	var top: float = {SMALL: 0.55, FREIGHTER: 0.33, HAULER: 0.115, ESCORT: 0.44, CRUISER: 0.70}[is_a]
	var high := on_deck(vessel_class, 0.0, (top - 0.5) * 2.0 * half.z)
	for mast: Array in [[-0.09, 0.3, 2.6], [0.06, 0.8, 1.9], [0.09, -0.6, 3.2]]:
		var foot := high + Vector3(mast[0] * half.x, -0.05 * scale, mast[1] * scale)
		kit.tube(foot, foot + Vector3(0, mast[2] * scale, 0), 0.07 * scale, 0.025 * scale, Structure.PLATING,
				Structure.STEEL, 5)
		kit.block(foot + Vector3(0, mast[2] * scale * 0.6, 0), Vector3(0.7, 0.05, 0.05) * scale, Structure.PLATING,
				Structure.STEEL)
	kit.dish(high + Vector3(0.02 * half.x, 0, 2.0 * scale), Vector3(0.3, 0.7, -0.6), 1.1 * scale, paint * 0.9)
	# The docking port on the port side, ringed and lit.
	var port := _side(vessel_class, 0.5 if is_a != HAULER else 0.12, half)
	kit.tube(port, port + Vector3(-0.8 * scale, 0, 0), 1.5 * scale, 1.35 * scale, Structure.MACHINERY,
			Structure.STEEL * 1.5, 18)
	kit.tube(port + Vector3(-0.8 * scale, 0, 0), port + Vector3(-0.95 * scale, 0, 0), 1.1 * scale, 1.05 * scale,
			Structure.PLATING, Color(0.62, 0.40, 0.10), 18)
	# Red to port, green to starboard, white fore and aft.
	var widest := 0.0
	for volume: Array in VOLUMES[is_a]:
		for section: Array in volume[1]:
			widest = maxf(widest, volume[0] + section[1])
	for light: Array in [[-1.0, Color(1.0, 0.10, 0.05)], [1.0, Color(0.10, 1.0, 0.35)]]:
		for along: float in [0.70, 0.80]:
			kit.block(Vector3(light[0] * widest * half.x, -0.08 * half.y, (along - 0.5) * 2.0 * half.z),
					Vector3.ONE * 0.28 * scale, Structure.CELLS, light[1], 0.0, 2.0)
	for along: float in [0.14, 0.30, 0.55, 0.88]:
		var on := on_deck(vessel_class, 0.0, (along - 0.5) * 2.0 * half.z)
		kit.block(on, Vector3(0.24, 0.3, 0.24) * scale, Structure.CELLS, Color(1.0, 0.95, 0.85), 0.0, 2.0)


## The outermost point of the port side at that share of the length.
static func _side(vessel_class: String, share: float, half: Vector3) -> Vector3:
	var sections: Array = VOLUMES[kind(vessel_class)][-1 if kind(vessel_class) == CRUISER else 0][1]
	for volume: Array in VOLUMES[kind(vessel_class)]:
		if volume[0] == 0.0 and share >= volume[1][0][0] and share <= volume[1][-1][0]:
			sections = volume[1]
			break
	var index := 0
	while index < sections.size() - 2 and sections[index + 1][0] < share:
		index += 1
	var here := _between(sections[index], sections[index + 1], share)
	return Vector3(-here[1] * half.x, lerpf(here[3], here[2], (here[6] + here[7]) / 2.0) * half.y,
			(share - 0.5) * 2.0 * half.z)


## A gun in its turret, that looks ahead and a little out.
static func _gun(kit: Structure, at: Vector3, scale: float, side: float) -> void:
	kit.frame = Transform3D(Basis(Vector3.UP, -side * 0.5), at)
	kit.tube(Vector3(0, -0.4 * scale, 0), Vector3(0, 0.35 * scale, 0), 1.05 * scale, 0.95 * scale, Structure.MACHINERY,
			Structure.STEEL * 1.3, 14)
	kit.block(Vector3(0, 0.75 * scale, 0.1 * scale), Vector3(1.3, 0.8, 1.5) * scale, Structure.PLATING,
			Color(0.42, 0.42, 0.41), 0.18 * scale)
	for barrel: float in [-0.28, 0.28]:
		kit.tube(Vector3(barrel * scale, 0.82 * scale, -0.5 * scale), Vector3(barrel * scale, 1.0 * scale, -2.6 * scale),
				0.13 * scale, 0.09 * scale, Structure.PLATING, Structure.DARK * 1.6, 8)
	kit.frame = Transform3D.IDENTITY


## The fins that shed the heat of the engines, folded away at a dock: on each side two swept blades that
## open in a cross, dark, their roots a dull red.
static func _radiators(half: Vector3, is_a: int, seed_value: int) -> Node3D:
	var fins := Node3D.new()
	fins.name = RADIATORS
	var kit := Structure.new(seed_value)
	kit.tiles = [half.z / 3.0, half.z / 5.0, 24.0, 1.0, half.z / 4.0, 16.0]
	var root: float = {SMALL: 0.52, FREIGHTER: 0.60, HAULER: 0.42, ESCORT: 0.60, CRUISER: 0.70}[is_a]
	var length := half.z * (0.42 if is_a != CRUISER else 0.26)
	var reach := half.x * (0.80 if is_a != CRUISER else 0.42)
	var start := (0.60 - 0.5) * 2.0 * half.z
	var thick := half.z * 0.008
	for side: float in [-1.0, 1.0]:
		for lean: float in [-0.32, 0.32]:
			var out := Vector3(side * cos(lean), sin(lean), 0.0)
			var up := Vector3.BACK.cross(out) * side
			var foot := Vector3(side * root * half.x, signf(lean) * half.y * 0.10, start)
			var tip := foot + out * reach + Vector3(0, 0, length * 0.55)
			for blade in 3:
				# Three plates one behind the other, each a little shorter.
				var from := float(blade) / 3.0
				var to := from + 0.31
				var a := foot + Vector3(0, 0, length * from)
				var b := foot + Vector3(0, 0, length * to)
				var c := tip.lerp(foot, 0.10 * blade) + Vector3(0, 0, length * to * 0.72)
				var d := tip.lerp(foot, 0.10 * blade) + Vector3(0, 0, length * from * 0.72)
				var rise := up * thick
				for face_of: float in [-1.0, 1.0]:
					var o := rise * face_of
					var flip := (b - a).cross(d - a).dot(o) < 0.0
					var hot := Color(0.42, 0.10, 0.05)
					var cold := Color(0.10, 0.11, 0.13)
					var near: Array[Vector3] = [a + o, b + o, b.lerp(c, 0.18) + o, a.lerp(d, 0.18) + o]
					var far: Array[Vector3] = [a.lerp(d, 0.18) + o, b.lerp(c, 0.18) + o, c + o, d + o]
					if flip:
						near.reverse()
						far.reverse()
					kit.face(near[0], near[1], near[2], near[3], Structure.CELLS, hot, 0.55)
					kit.face(far[0], far[1], far[2], far[3], Structure.CELLS, cold)
				# The edges, of bare metal.
				for edge: Array in [[a, d], [b, c], [d, c]]:
					kit.tube(edge[0], edge[1], thick * 1.8, thick * 1.8, Structure.PLATING, Structure.STEEL * 1.6, 5, true)
			kit.block(foot + Vector3(0, 0, length * 0.48), Vector3(half.x * 0.12, half.y * 0.10, length), Structure.MACHINERY,
					Structure.STEEL * 1.2)
	fins.add_child(_shown(kit))
	return fins
