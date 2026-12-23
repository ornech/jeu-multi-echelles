extends RefCounted
## The outside of a vessel seen from space, built from the dimensions of its class: a lofted hull
## of plates, its dark belly, a few lit windows, two nacelles and their nozzles, and the wings that
## shed the heat of its engines. Nose towards -Z.

const Interior := preload("res://deck/interior.gd")
const FLAME := preload("res://pilot/flame.gdshader")
const PLATES := preload("res://pilot/hull_plates.gdshader")
## Points around a section, and sections along the hull: nose to stern, the share of the length,
## then that of the half width and of the half height.
const AROUND := 16
## How square a section is: 1 for an ellipse, 0 for a rectangle.
const SQUARED := 0.62
## The name of the part of a hull that is folded away at a dock.
const RADIATORS := "Radiators"
## The name of the part that burns when the engines run.
const FLAMES := "Flames"
const SECTIONS := [
	[0.0, 0.10, 0.10], [0.03, 0.26, 0.24], [0.10, 0.44, 0.42], [0.20, 0.58, 0.60],
	[0.24, 0.60, 0.72], [0.36, 0.62, 0.74], [0.40, 0.56, 0.64], [0.52, 0.58, 0.66],
	[0.56, 0.66, 0.74], [0.72, 0.66, 0.74], [0.76, 0.60, 0.66], [0.88, 0.56, 0.60],
	[0.95, 0.46, 0.48], [1.0, 0.40, 0.42],
]

static var _dimensions: Dictionary[String, Vector3] = {}
## Where the post to fire from stands on the plan, from the middle of the hull: starboard, then aft.
static var _posts: Dictionary[String, Vector2] = {}


## Width, height and length of the class whose `id` or designation is `vessel_class`, in metres.
static func dimensions(vessel_class: String) -> Vector3:
	_read_classes()
	return _dimensions.get(vessel_class, Vector3(9, 9, 20))


## Whether that class has a post to fire from.
static func armed(vessel_class: String) -> bool:
	_read_classes()
	return _posts.has(vessel_class)


## Where its post to fire from stands, from the middle of the hull: metres to starboard, then aft.
static func post(vessel_class: String) -> Vector2:
	_read_classes()
	return _posts.get(vessel_class, Vector2.ZERO)


static func _read_classes() -> void:
	if _dimensions.is_empty():
		var folder := Interior.repository().path_join(Interior.SHEETS)
		for file in DirAccess.get_files_at(folder):
			var sheet: Variant = null
			if file.ends_with(".json"):
				sheet = JSON.parse_string(FileAccess.get_file_as_string(folder.path_join(file)))
			if sheet is Dictionary and sheet.has("dimensions_m"):
				var size: Dictionary = sheet.dimensions_m
				var metres := Vector3(size.largeur, size.hauteur, size.longueur)
				_dimensions[str(sheet.id)] = metres
				_dimensions[str(sheet.designation)] = metres
				for piece: Dictionary in sheet.plan.pieces:
					if piece.get("categorie") == "security":
						var rect: Array = piece.rect
						var at := Vector2(rect[1] + rect[3] / 2.0 - metres.x / 2.0,
								rect[0] + rect[2] / 2.0 - metres.z / 2.0)
						_posts[str(sheet.id)] = at
						_posts[str(sheet.designation)] = at


## The point of the upper side of a hull of `size` metres `across` to starboard and `along` aft of
## its middle.
static func on_deck(size: Vector3, across: float, along: float) -> Vector3:
	var share := clampf(along / size.z + 0.5, 0.0, 1.0)
	var index := 0
	while index < SECTIONS.size() - 2 and SECTIONS[index + 1][0] < share:
		index += 1
	var front: Array = SECTIONS[index]
	var back: Array = SECTIONS[index + 1]
	var section := _between(front, back, (share - front[0]) / (back[0] - front[0]))
	var out := clampf(absf(across) / (size.x / 2.0 * section[1]), 0.0, 1.0)
	var up := pow(1.0 - pow(out, 2.0 / SQUARED), SQUARED / 2.0)
	return Vector3(across, up * size.y / 2.0 * section[2], along)


## The hull of `size` metres; `livery` tints its bands, `seed_value` its plates and windows.
static func build(size: Vector3, livery: Color, seed_value: int) -> Node3D:
	var hull := Node3D.new()
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	var plates := SurfaceTool.new()
	plates.begin(Mesh.PRIMITIVE_TRIANGLES)
	var lights := SurfaceTool.new()
	lights.begin(Mesh.PRIMITIVE_TRIANGLES)
	var half := size / 2.0
	for index in SECTIONS.size() - 1:
		_plate_ring(plates, lights, SECTIONS[index], SECTIONS[index + 1], half, livery, rng)
	_cap(plates, SECTIONS[0], half, true)
	_cap(plates, SECTIONS[-1], half, false)
	_add(hull, plates, painted(Color.WHITE))
	_add(hull, lights, glow(Color(1.0, 0.83, 0.55), 1.0))
	_nacelles(hull, half, livery)
	_radiators(hull, half)
	return hull


## Folds the radiators and puts the engines out while `moored`.
static func moor(hull: Node3D, moored: bool) -> void:
	(hull.get_node(RADIATORS) as Node3D).visible = not moored
	(hull.get_node(FLAMES) as Node3D).visible = not moored


## What is seen on the upper side from near it: a walkway and its rails along the axis, hatches,
## vents, lockers, whip aerials and marker lights, kept clear of the turret at `post`.
static func fit_deck(hull: Node3D, size: Vector3, post_at: Vector2, seed_value: int) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	var pale := SurfaceTool.new()
	var dark := SurfaceTool.new()
	var lights := SurfaceTool.new()
	for surface: SurfaceTool in [pale, dark, lights]:
		surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	var step := 2.0
	var rows := int(size.z * 0.8 / step)
	for row in rows:
		var along := (row - (rows - 1) / 2.0) * step
		# The rails, on their stanchions, on both sides of the walkway.
		for side: float in [-1.0, 1.0]:
			var foot := _on_deck_frame(size, side * size.x * 0.13, along)
			block(pale, foot, Vector3(0, 0.12, 0), Vector3(0.05, 0.3, 0.05))
			block(pale, foot, Vector3(0, 0.27, 0), Vector3(0.05, 0.05, step * 0.8))
			var place := _on_deck_frame(size, side * size.x * 0.21, along)
			if Vector2(place.origin.x, place.origin.z).distance_to(post_at) < 1.8:
				continue
			match rng.randi_range(0, 4):
				0:
					# A hatch: its coaming, its lid and its handle.
					block(dark, place, Vector3.ZERO, Vector3(1.0, 0.16, 1.0))
					block(pale, place, Vector3(0, 0.08, 0), Vector3(0.84, 0.1, 0.84))
					block(dark, place, Vector3(0, 0.16, 0), Vector3(0.4, 0.05, 0.06))
				1:
					# A vent and its slats.
					block(dark, place, Vector3.ZERO, Vector3(0.8, 0.14, 1.2))
					for slat in 6:
						block(pale, place, Vector3(0, 0.08, (slat - 2.5) * 0.19), Vector3(0.7, 0.05, 0.07))
				2:
					block(pale, place, Vector3(0, 0.1, 0), Vector3(0.5, 0.34, 0.9))
					block(dark, place, Vector3(0, 0.1, 0), Vector3(0.52, 0.04, 0.92))
				3:
					block(dark, place, Vector3.ZERO, Vector3(0.24, 0.2, 0.24))
					block(pale, place, Vector3(0, 0.7, 0), Vector3(0.035, 1.4, 0.035))
	for end: float in [-0.38, 0.38]:
		for side: float in [-1.0, 1.0]:
			var lamp := _on_deck_frame(size, side * size.x * 0.17, end * size.z)
			block(dark, lamp, Vector3.ZERO, Vector3(0.2, 0.16, 0.2))
			block(lights, lamp, Vector3(0, 0.12, 0), Vector3(0.1, 0.1, 0.1))
	_add(hull, pale, painted(Color(0.62, 0.64, 0.67)))
	_add(hull, dark, painted(Color(0.24, 0.25, 0.28)))
	_add(hull, lights, glow(Color(1.0, 0.72, 0.35), 1.0))


## A frame standing on the upper side, its Y axis out of the plates.
static func _on_deck_frame(size: Vector3, across: float, along: float) -> Transform3D:
	var at := on_deck(size, across, along)
	var right := on_deck(size, across + 0.1, along) - on_deck(size, across - 0.1, along)
	var aft := on_deck(size, across, along + 0.1) - on_deck(size, across, along - 0.1)
	var up := aft.cross(right).normalized()
	return Transform3D(Basis(right.normalized(), up, right.normalized().cross(up)), at)


## The paint of the plates, over the colours of their vertices.
static func painted(tint: Color) -> ShaderMaterial:
	var paint := ShaderMaterial.new()
	paint.shader = PLATES
	paint.set_shader_parameter("tint", tint)
	return paint


## A material that shines by itself.
static func glow(colour: Color, alpha: float) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = Color(colour, alpha)
	if alpha < 1.0:
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		material.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	return material


static func _add(hull: Node3D, surface: SurfaceTool, material: Material) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.mesh = surface.commit()
	instance.material_override = material
	hull.add_child(instance)
	return instance


## The point `index` of a section: a squared ellipse, flatter below.
static func _point(section: Array, index: int, half: Vector3) -> Vector3:
	var angle := TAU * (index + 0.5) / AROUND
	var across := signf(cos(angle)) * pow(absf(cos(angle)), SQUARED)
	var up := signf(sin(angle)) * pow(absf(sin(angle)), SQUARED)
	if up < 0.0:
		up *= 0.8
	return Vector3(across * half.x * section[1], up * half.y * section[2],
			(section[0] - 0.5) * 2.0 * half.z)


static func _plate_ring(plates: SurfaceTool, lights: SurfaceTool, front: Array, back: Array,
		half: Vector3, livery: Color, rng: RandomNumberGenerator) -> void:
	# Each long section is cut into plates of about 1.5 m.
	var length: float = (back[0] - front[0]) * half.z * 2.0
	var cuts := clampi(int(length / 1.5), 1, 10)
	for cut in cuts:
		var a := _between(front, back, float(cut) / cuts)
		var b := _between(front, back, float(cut + 1) / cuts)
		for index in AROUND:
			var corners := [_point(a, index, half), _point(a, index + 1, half),
					_point(b, index + 1, half), _point(b, index, half)]
			var up := sin(TAU * (index + 1.0) / AROUND)
			var colour := Color(0.74, 0.76, 0.79)
			if up < -0.5:
				colour = Color(0.42, 0.44, 0.48)
			elif back[0] > 0.56 and back[0] < 0.73 and up > 0.3:
				colour = livery
			colour = colour * rng.randf_range(0.82, 1.08)
			if rng.randf() < 0.07:
				colour = colour * 0.55
			colour.a = 1.0
			_quad(plates, corners, colour)
			# Windows on the sides of the front half.
			if absf(up) < 0.45 and a[0] > 0.08 and a[0] < 0.5 and rng.randf() < 0.3:
				_window(lights, corners)


static func _between(a: Array, b: Array, share: float) -> Array:
	return [lerpf(a[0], b[0], share), lerpf(a[1], b[1], share), lerpf(a[2], b[2], share)]


static func _quad(surface: SurfaceTool, corners: Array, colour: Color) -> void:
	var normal: Vector3 = (corners[2] - corners[0]).cross(corners[1] - corners[3]).normalized()
	var middle: Vector3 = (corners[0] + corners[2]) / 2.0
	# The corners turn clockwise seen from outside, or the light would come from within.
	var order := [0, 1, 2, 0, 2, 3]
	if normal.dot(Vector3(middle.x, middle.y, 0.0)) < 0.0:
		normal = -normal
		order.reverse()
	for index: int in order:
		surface.set_color(colour)
		surface.set_normal(normal)
		surface.add_vertex(corners[index])


static func _window(surface: SurfaceTool, corners: Array) -> void:
	var middle: Vector3 = (corners[0] + corners[1] + corners[2] + corners[3]) / 4.0
	var small := []
	for corner: Vector3 in corners:
		var from := corner - middle
		small.append(middle + Vector3(from.x * 0.3, from.y * 0.3, from.z * 0.4)
				+ Vector3(signf(middle.x) * 0.04, 0, 0))
	_quad(surface, small, Color.WHITE)


static func _cap(surface: SurfaceTool, section: Array, half: Vector3, nose: bool) -> void:
	var middle := Vector3(0, 0, (section[0] - 0.5) * 2.0 * half.z)
	for index in AROUND:
		var corners := [middle, _point(section, index, half), _point(section, index + 1, half)]
		if not nose:
			corners.reverse()
		for corner: Vector3 in corners:
			surface.set_color(Color(0.36, 0.38, 0.42))
			surface.set_normal(Vector3.FORWARD if nose else Vector3.BACK)
			surface.add_vertex(corner)


## Two engines on pylons at the back, a third nozzle on the axis, each with its flame.
static func _nacelles(hull: Node3D, half: Vector3, livery: Color) -> void:
	var dark := StandardMaterial3D.new()
	dark.albedo_color = Color(0.30, 0.31, 0.34)
	dark.roughness = 0.5
	dark.metallic = 0.4
	var stripe := StandardMaterial3D.new()
	stripe.albedo_color = livery
	var radius := minf(half.x, half.y) * 0.24
	var flames := Node3D.new()
	flames.name = FLAMES
	hull.add_child(flames)
	for side: float in [-1.0, 1.0]:
		var at := Vector3(side * (half.x - radius), 0.0, half.z * 0.5)
		_barrel(hull, at, radius, radius * 0.8, half.z * 0.72, dark)
		_barrel(hull, at + Vector3(0, 0, -half.z * 0.2), radius * 1.04, radius * 1.04, half.z * 0.1, stripe)
		var pylon := MeshInstance3D.new()
		var box := BoxMesh.new()
		box.size = Vector3(half.x * 0.6, half.y * 0.1, half.z * 0.4)
		pylon.mesh = box
		pylon.material_override = dark
		pylon.position = Vector3(side * half.x * 0.55, 0.0, half.z * 0.5)
		hull.add_child(pylon)
		_flame(flames, at + Vector3(0, 0, half.z * 0.36), radius * 0.75)
	_flame(flames, Vector3(0, 0, half.z), minf(half.x, half.y) * 0.3)


static func _barrel(hull: Node3D, at: Vector3, back: float, front: float, length: float,
		material: Material) -> void:
	var instance := MeshInstance3D.new()
	var cylinder := CylinderMesh.new()
	cylinder.bottom_radius = back
	cylinder.top_radius = front
	cylinder.height = length
	cylinder.radial_segments = 20
	instance.mesh = cylinder
	instance.material_override = material
	instance.position = at
	# The top of the cylinder towards the nose.
	instance.rotation.x = -PI / 2.0
	hull.add_child(instance)


static func _flame(hull: Node3D, at: Vector3, radius: float) -> void:
	for layer: Array in [[1.0, 0.5, Color(0.75, 0.9, 1.0), 1.0], [1.15, 5.0, Color(0.25, 0.5, 1.0), 0.35]]:
		var instance := MeshInstance3D.new()
		var cone := CylinderMesh.new()
		cone.bottom_radius = radius * layer[0]
		cone.top_radius = radius * 0.2
		cone.height = radius * layer[1]
		cone.radial_segments = 16
		instance.mesh = cone
		var jet := ShaderMaterial.new()
		jet.shader = FLAME
		jet.set_shader_parameter("colour", layer[2])
		jet.set_shader_parameter("strength", layer[3])
		jet.set_shader_parameter("half_length", cone.height / 2.0)
		instance.material_override = jet
		instance.position = at + Vector3(0, 0, cone.height / 2.0)
		instance.rotation.x = PI / 2.0
		hull.add_child(instance)


## The wings that shed the heat of the engines, folded away at a dock: on each side a boom that
## rises outwards and its dark panels, crossed by tubes that glow a dull red.
static func _radiators(hull: Node3D, half: Vector3) -> void:
	var wings := Node3D.new()
	wings.name = RADIATORS
	hull.add_child(wings)
	var panels := SurfaceTool.new()
	var frames := SurfaceTool.new()
	var tubes := SurfaceTool.new()
	for surface: SurfaceTool in [panels, frames, tubes]:
		surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	var root := Vector3(half.x * 0.5, half.y * 0.2, -half.z * 0.05)
	var reach := Vector3(half.x * 3.4, half.y * 0.55, root.z) - root
	var chord := half.z * 0.95
	var pitch := chord / 9.0
	for side: float in [-1.0, 1.0]:
		# X along the wing, Y its upper side.
		var along := Vector3(reach.x * side, reach.y, 0).normalized()
		var frame := Transform3D(Basis(along, Vector3.BACK.cross(along), Vector3.BACK),
				Vector3(root.x * side, root.y, root.z))
		block(frames, frame, Vector3(reach.length() / 2.0, 0, 0), Vector3(reach.length(), 0.22, 0.22))
		var first := half.x * 0.75
		var width := (reach.length() - first) / 4.0
		for index in 4:
			var middle := Vector3(first + (index + 0.5) * width, 0, 0)
			block(panels, frame, middle, Vector3(width - 0.12, 0.05, chord))
			for end: float in [-1.0, 1.0]:
				block(frames, frame, middle + Vector3(0, 0, end * chord / 2.0), Vector3(width - 0.08, 0.1, 0.09))
				block(frames, frame, middle + Vector3(end * (width / 2.0 - 0.06), 0, 0), Vector3(0.05, 0.09, chord))
			for tube in 8:
				var at := (tube - 3.5) * pitch
				block(tubes, frame, middle + Vector3(0, 0, at), Vector3(width - 0.3, 0.075, 0.035))
	_add(wings, panels, painted(Color(0.13, 0.14, 0.17)))
	_add(wings, frames, painted(Color(0.70, 0.72, 0.75)))
	_add(wings, tubes, glow(Color(0.36, 0.09, 0.05), 1.0))


## Adds to `surface` a box of `size` around `at`, both in `frame`.
static func block(surface: SurfaceTool, frame: Transform3D, at: Vector3, size: Vector3) -> void:
	var box := BoxMesh.new()
	box.size = size
	surface.append_from(box, 0, frame.translated_local(at))
