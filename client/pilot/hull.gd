extends RefCounted
## The outside of a vessel seen from space, built from the dimensions of its class: a lofted hull
## of plates, its dark belly, a few lit windows, two nacelles and their nozzles. Nose towards -Z.

const Interior := preload("res://deck/interior.gd")
## Points around a section, and sections along the hull: nose to stern, the share of the length,
## then that of the half width and of the half height.
const AROUND := 16
const SECTIONS := [
	[0.0, 0.10, 0.10], [0.03, 0.26, 0.24], [0.10, 0.44, 0.42], [0.20, 0.58, 0.60],
	[0.24, 0.60, 0.72], [0.36, 0.62, 0.74], [0.40, 0.56, 0.64], [0.52, 0.58, 0.66],
	[0.56, 0.66, 0.74], [0.72, 0.66, 0.74], [0.76, 0.60, 0.66], [0.88, 0.56, 0.60],
	[0.95, 0.46, 0.48], [1.0, 0.40, 0.42],
]

static var _dimensions: Dictionary[String, Vector3] = {}
static var _armed: Dictionary[String, bool] = {}


## Width, height and length of the class whose `id` or designation is `vessel_class`, in metres.
static func dimensions(vessel_class: String) -> Vector3:
	_read_classes()
	return _dimensions.get(vessel_class, Vector3(9, 9, 20))


## Whether that class has a post to fire from.
static func armed(vessel_class: String) -> bool:
	_read_classes()
	return _armed.get(vessel_class, false)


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
				var post: bool = sheet.plan.pieces.any(
						func(piece: Dictionary) -> bool: return piece.get("categorie") == "security")
				_armed[str(sheet.id)] = post
				_armed[str(sheet.designation)] = post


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
	var paint := StandardMaterial3D.new()
	paint.vertex_color_use_as_albedo = true
	paint.roughness = 0.62
	paint.metallic = 0.25
	paint.cull_mode = BaseMaterial3D.CULL_DISABLED
	_add(hull, plates, paint)
	_add(hull, lights, glow(Color(1.0, 0.83, 0.55), 1.0))
	_nacelles(hull, half, livery)
	return hull


## A material that shines by itself.
static func glow(colour: Color, alpha: float) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = Color(colour, alpha)
	if alpha < 1.0:
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		material.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	return material


static func _add(hull: Node3D, surface: SurfaceTool, material: Material) -> void:
	var instance := MeshInstance3D.new()
	instance.mesh = surface.commit()
	instance.material_override = material
	hull.add_child(instance)


## The point `index` of a section: a squared ellipse, flatter below.
static func _point(section: Array, index: int, half: Vector3) -> Vector3:
	var angle := TAU * (index + 0.5) / AROUND
	var across := signf(cos(angle)) * pow(absf(cos(angle)), 0.62)
	var up := signf(sin(angle)) * pow(absf(sin(angle)), 0.62)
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
	if normal.dot(Vector3(middle.x, middle.y, 0.0)) < 0.0:
		normal = -normal
	for index: int in [0, 1, 2, 0, 2, 3]:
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
		for corner: Vector3 in [middle, _point(section, index, half), _point(section, index + 1, half)]:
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
		_flame(hull, at + Vector3(0, 0, half.z * 0.36), radius * 0.75)
	_flame(hull, Vector3(0, 0, half.z), minf(half.x, half.y) * 0.3)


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
		instance.material_override = glow(layer[2], layer[3])
		instance.position = at + Vector3(0, 0, cone.height / 2.0)
		instance.rotation.x = PI / 2.0
		hull.add_child(instance)
