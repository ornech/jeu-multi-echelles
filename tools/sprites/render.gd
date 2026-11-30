extends SceneTree
## Renders the Quaternius models of the vessel kit as 2D sprites, outside the game
## (specs/noyau/interieur-du-vaisseau.md, section 3.2). Fixed three-quarter orthographic camera:
## yaw 45 degrees, pitch 30 degrees, 128 pixels per projected unit, 512x512, anchor at (256, 384).
## The models are read from a pack folder given on the command line and never copied into the
## client. Every image is retouched: painted contact shadow, rim light, dark outline, light wear.
##
## Run: godot --path tools/sprites --script res://render.gd -- \
##        --pack /tmp/sillage-pack/glb --out <absolute>/client/assets/deck [--only name]
## The output path is taken from the project folder (tools/sprites/), so give it absolute.

const SIZE := 512
const PX_PER_UNIT := 128.0
const ANCHOR := Vector2(256.0, 384.0)
const ORTHO := float(SIZE) / PX_PER_UNIT
const YAW := 45.0
const PITCH := 30.0
const SIN30 := 0.5
const COS30 := 0.8660254037844386
const SQRT2 := 1.4142135623730951
const WALL_THICKNESS := 0.27
const DOOR_THICKNESS := 0.35
const DOOR_HEIGHT := 2.1

## The sprites of the deck. `kind` says how the model is sized; `axis` is the wall the piece runs
## along; `size` is a floor tile; `height` is kept for walls, doors and props.
const SPECS := [
	{"name": "floor_2m", "model": "primitive deck plate", "kind": "deck", "size": 2.0},
	{"name": "floor_1m", "model": "primitive deck plate", "kind": "deck", "size": 1.0},
	{"name": "wall_x_2m", "model": "Wall_1.glb", "kind": "wall", "axis": "x",
		"width": 2.0, "height": 2.2},
	{"name": "wall_x_1m", "model": "Wall_1.glb", "kind": "wall", "axis": "x",
		"width": 1.0, "height": 2.2},
	{"name": "wall_z_2m", "model": "Wall_1.glb", "kind": "wall", "axis": "z",
		"width": 2.0, "height": 2.2},
	{"name": "wall_z_1m", "model": "Wall_1.glb", "kind": "wall", "axis": "z",
		"width": 1.0, "height": 2.2},
	{"name": "trim_x_2m", "model": "primitive curb", "kind": "curb", "axis": "x",
		"width": 2.0, "height": 0.35},
	{"name": "trim_x_1m", "model": "primitive curb", "kind": "curb", "axis": "x",
		"width": 1.0, "height": 0.35},
	{"name": "trim_z_2m", "model": "primitive curb", "kind": "curb", "axis": "z",
		"width": 2.0, "height": 0.35},
	{"name": "trim_z_1m", "model": "primitive curb", "kind": "curb", "axis": "z",
		"width": 1.0, "height": 0.35},
	{"name": "hull_floor_2m", "model": "primitive deck plate", "kind": "deck", "size": 2.0,
		"tint": "hull"},
	{"name": "hull_floor_1m", "model": "primitive deck plate", "kind": "deck", "size": 1.0,
		"tint": "hull"},
	{"name": "hull_wall_x_2m", "model": "Wall_2.glb", "kind": "wall", "axis": "x",
		"width": 2.0, "height": 2.4, "tint": "hull"},
	{"name": "hull_wall_x_1m", "model": "Wall_2.glb", "kind": "wall", "axis": "x",
		"width": 1.0, "height": 2.4, "tint": "hull"},
	{"name": "hull_wall_z_2m", "model": "Wall_2.glb", "kind": "wall", "axis": "z",
		"width": 2.0, "height": 2.4, "tint": "hull"},
	{"name": "hull_wall_z_1m", "model": "Wall_2.glb", "kind": "wall", "axis": "z",
		"width": 1.0, "height": 2.4, "tint": "hull"},
	{"name": "hull_trim_x_2m", "model": "primitive curb", "kind": "curb", "axis": "x",
		"width": 2.0, "height": 0.4, "tint": "hull"},
	{"name": "hull_trim_x_1m", "model": "primitive curb", "kind": "curb", "axis": "x",
		"width": 1.0, "height": 0.4, "tint": "hull"},
	{"name": "hull_trim_z_2m", "model": "primitive curb", "kind": "curb", "axis": "z",
		"width": 2.0, "height": 0.4, "tint": "hull"},
	{"name": "hull_trim_z_1m", "model": "primitive curb", "kind": "curb", "axis": "z",
		"width": 1.0, "height": 0.4, "tint": "hull"},
	{"name": "door_x_1m", "model": "Door_Single.glb", "kind": "door", "axis": "x",
		"width": 1.0, "height": DOOR_HEIGHT},
	{"name": "door_x_2m", "model": "Door_Double.glb", "kind": "door", "axis": "x",
		"width": 2.0, "height": DOOR_HEIGHT},
	{"name": "door_z_1m", "model": "Door_Single.glb", "kind": "door", "axis": "z",
		"width": 1.0, "height": DOOR_HEIGHT},
	{"name": "door_z_2m", "model": "Door_Double.glb", "kind": "door", "axis": "z",
		"width": 2.0, "height": DOOR_HEIGHT},
	{"name": "console", "model": "Props_ComputerSmall.glb", "kind": "prop", "height": 1.1},
]

const TINTS := {
	"hull": Color(0.72, 0.76, 0.82),
}

var _pack := ""
var _out := ""
var _only := ""
var _viewport: SubViewport
var _stage: Node3D
var _holder: Node3D
var _camera: Camera3D
var _written: Array[String] = []


func _initialize() -> void:
	_run()


func _run() -> void:
	var args := OS.get_cmdline_user_args()
	for i in args.size():
		match args[i]:
			"--pack":
				if i + 1 < args.size():
					_pack = args[i + 1]
			"--out":
				if i + 1 < args.size():
					_out = args[i + 1]
			"--only":
				if i + 1 < args.size():
					_only = args[i + 1]
	if _pack.is_empty() or _out.is_empty():
		printerr("usage: --pack <glb folder> --out <png folder> [--only name]")
		quit(2)
		return
	if DirAccess.make_dir_recursive_absolute(_out) != OK:
		printerr("cannot create ", _out)
		quit(1)
		return
	_build_renderer()
	await process_frame
	await process_frame
	for spec: Dictionary in SPECS:
		if _only.is_empty() or _only == spec.name:
			await _render_spec(spec)
	for direction in 4:
		for step in 2:
			var name := "character_%d_%d" % [direction, step]
			if _only.is_empty() or _only == name:
				await _render_character(direction, step)
	_write_provenance()
	print("sprites: %d image(s) in %s" % [_written.size(), _out])
	quit(0)


func _build_renderer() -> void:
	_viewport = SubViewport.new()
	_viewport.size = Vector2i(SIZE, SIZE)
	_viewport.transparent_bg = true
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	_viewport.msaa_3d = Viewport.MSAA_4X
	root.add_child(_viewport)

	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0, 0, 0, 0)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.60, 0.63, 0.70)
	env.ambient_light_energy = 0.70
	var world := WorldEnvironment.new()
	world.environment = env
	_viewport.add_child(world)

	_stage = Node3D.new()
	_viewport.add_child(_stage)
	_holder = Node3D.new()
	_stage.add_child(_holder)

	var key := DirectionalLight3D.new()
	key.rotation = Vector3(deg_to_rad(-52.0), deg_to_rad(40.0), 0.0)
	key.light_color = Color(1.0, 0.96, 0.90)
	key.light_energy = 1.35
	key.shadow_enabled = true
	_stage.add_child(key)

	var rim := DirectionalLight3D.new()
	rim.rotation = Vector3(deg_to_rad(-24.0), deg_to_rad(148.0), 0.0)
	rim.light_color = Color(0.60, 0.72, 1.0)
	rim.light_energy = 0.55
	_stage.add_child(rim)

	_camera = Camera3D.new()
	_camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	_camera.size = ORTHO
	_camera.near = 0.05
	_camera.far = 100.0
	_stage.add_child(_camera)
	_camera.current = true
	_place_camera()


func _place_camera() -> void:
	# Yaw 45 degrees, pitch 30 degrees: the horizontal share is cos(30) on both axes, so a metre
	# gives the projected ratios of section 3.2 (a 2 m tile is a 2:1 diamond).
	var direction := Vector3(COS30 * 0.7071067811865476, SIN30,
			COS30 * 0.7071067811865476)
	# The anchor is one projected unit below the centre of the view.
	var look_at := Vector3(0.0, 1.0 / COS30, 0.0)
	_camera.look_at_from_position(look_at + direction.normalized() * 12.0, look_at, Vector3.UP)


func _render_spec(spec: Dictionary) -> void:
	_clear()
	if spec.kind == "deck":
		var plate := _deck_plate(float(spec.size))
		_holder.add_child(plate)
		if spec.has("tint"):
			_tint(plate, TINTS[spec.tint])
		await _save(spec.name, spec.model)
		return
	if spec.kind == "curb":
		var curb := _curb(spec)
		_holder.add_child(curb)
		if spec.has("tint"):
			_tint(curb, TINTS[spec.tint])
		await _save(spec.name, spec.model)
		return
	var path := _pack.path_join(spec.model)
	var model := _load_glb(path)
	if model == null:
		printerr("cannot load ", path)
		return
	var pivot := Node3D.new()
	pivot.name = "Model"
	pivot.add_child(model)
	_holder.add_child(pivot)
	var box := _bounds(model, Transform3D.IDENTITY)
	if box.size == Vector3.ZERO:
		printerr("empty model ", path)
		return
	_size_model(pivot, box, spec)
	if spec.has("tint"):
		_tint(model, TINTS[spec.tint])
	_add_shadow(_bounds(pivot, Transform3D.IDENTITY), spec.kind)
	await _save(spec.name, spec.model)


## A deck plate: a 2 m (or 1 m) metal panel whose top is at height 0, with a dark joint all
## around and four bolts. Generated, not photographed: the kit's raised floor tiles leave a gap
## and a painted rim at every seam and do not read as a continuous floor.
func _deck_plate(size: float) -> Node3D:
	var root := Node3D.new()
	root.name = "DeckPlate"
	var joint := _material(Color(0.29, 0.30, 0.32), 0.62, 0.45)
	var plate := _material(Color(0.41, 0.415, 0.42), 0.58, 0.38)
	var bolt := _material(Color(0.17, 0.18, 0.20), 0.50, 0.60)
	var inset := 0.02
	_mesh(root, _box(Vector3(size, 0.06, size)), Vector3(0.0, -0.03, 0.0), joint)
	_mesh(root, _box(Vector3(size - inset * 2.0, 0.012, size - inset * 2.0)),
			Vector3(0.0, 0.004, 0.0), plate)
	var corner := size * 0.5 - 0.13
	for sx in [-1.0, 1.0]:
		for sz in [-1.0, 1.0]:
			_mesh(root, _cylinder(0.028, 0.014), Vector3(sx * corner, 0.012, sz * corner),
					bolt)
	return root


## A low edge: the base of a wall cut away by the view. Grey steel, not the kit's painted rail.
func _curb(spec: Dictionary) -> Node3D:
	var root := Node3D.new()
	root.name = "Curb"
	var width := float(spec.width)
	var height := float(spec.height)
	var thickness := 0.16
	var body := _material(Color(0.33, 0.35, 0.38), 0.60, 0.40)
	var cap := _material(Color(0.46, 0.48, 0.51), 0.55, 0.45)
	var long := Vector3(width, height, thickness) if spec.axis == "x" \
			else Vector3(thickness, height, width)
	_mesh(root, _box(long), Vector3(0.0, height * 0.5, 0.0), body)
	var top := Vector3(width + 0.01, 0.03, thickness + 0.01) if spec.axis == "x" \
			else Vector3(thickness + 0.01, 0.03, width + 0.01)
	_mesh(root, _box(top), Vector3(0.0, height + 0.015, 0.0), cap)
	return root


func _size_model(pivot: Node3D, box: AABB, spec: Dictionary) -> void:
	var centre := box.get_center()
	var scale := Vector3.ONE
	match spec.kind:
		"floor":
			var factor: float = float(spec.size) / maxf(box.size.x, box.size.z)
			scale = Vector3.ONE * factor
		"wall", "door":
			var axis: String = spec.axis
			var thickness := WALL_THICKNESS if spec.kind == "wall" else DOOR_THICKNESS
			# The model's width is its local x; rotate it for a wall that runs along z.
			scale = Vector3(float(spec.width) / box.size.x,
					float(spec.height) / box.size.y,
					thickness / box.size.z)
			pivot.rotation.y = 0.0 if axis == "x" else PI * 0.5
		"prop":
			var factor: float = float(spec.height) / box.size.y
			scale = Vector3.ONE * factor
	pivot.scale = scale
	# The model is centred on its base: scale, rotate about that base, then bring the base to 0.
	var anchor := Vector3(centre.x, box.position.y, centre.z)
	var turn := Basis(Vector3.UP, pivot.rotation.y)
	pivot.position = -(turn * (scale * anchor))


func _render_character(direction: int, step: int) -> void:
	_clear()
	var pivot := Node3D.new()
	pivot.name = "Character"
	pivot.add_child(_character(step))
	pivot.rotation.y = [PI * 0.5, 0.0, -PI * 0.5, PI][direction]
	_holder.add_child(pivot)
	_add_shadow(AABB(Vector3(-0.35, 0.0, -0.25), Vector3(0.7, 1.75, 0.5)), "prop")
	await _save("character_%d_%d" % [direction, step], "primitive astronaut")


func _character(step: int) -> Node3D:
	var root := Node3D.new()
	var suit := _material(Color(0.78, 0.80, 0.84), 0.72, 0.06)
	var accent := _material(Color(0.86, 0.40, 0.13), 0.64, 0.05)
	var dark := _material(Color(0.13, 0.15, 0.18), 0.52, 0.35)
	var glass := _material(Color(0.10, 0.22, 0.30), 0.18, 0.65)
	var metal := _material(Color(0.62, 0.66, 0.72), 0.42, 0.55)

	# Torso and belt.
	_mesh(root, _capsule(0.24, 0.74), Vector3(0.0, 1.06, 0.0), suit)
	_mesh(root, _box(Vector3(0.44, 0.09, 0.30)), Vector3(0.0, 0.84, 0.0), dark)
	_mesh(root, _box(Vector3(0.27, 0.13, 0.04)), Vector3(0.0, 1.21, 0.235), accent)
	# Head and helmet.
	_mesh(root, _sphere(0.175), Vector3(0.0, 1.56, 0.0), metal)
	_mesh(root, _box(Vector3(0.23, 0.13, 0.09)), Vector3(0.0, 1.57, 0.15), glass)
	_mesh(root, _box(Vector3(0.30, 0.09, 0.12)), Vector3(0.0, 1.44, 0.06), dark)
	# Backpack and tanks.
	_mesh(root, _box(Vector3(0.36, 0.44, 0.17)), Vector3(0.0, 1.12, -0.23), dark)
	_mesh(root, _cylinder(0.065, 0.40), Vector3(-0.11, 1.14, -0.34), accent)
	_mesh(root, _cylinder(0.065, 0.40), Vector3(0.11, 1.14, -0.34), accent)
	# Shoulders.
	_mesh(root, _sphere(0.105), Vector3(-0.30, 1.34, 0.0), accent)
	_mesh(root, _sphere(0.105), Vector3(0.30, 1.34, 0.0), accent)
	# Arms: a pivot at the shoulder, the arm hanging below it.
	for side in [-1.0, 1.0]:
		var arm := Node3D.new()
		arm.position = Vector3(0.30 * side, 1.33, 0.0)
		arm.rotation.x = 0.30 * step * side
		root.add_child(arm)
		_mesh(arm, _capsule(0.068, 0.62), Vector3(0.0, -0.31, 0.0), suit)
		_mesh(arm, _sphere(0.075), Vector3(0.0, -0.64, 0.0), dark)
	# Legs: a pivot at the hip, the leg hanging below it.
	for side in [-1.0, 1.0]:
		var leg := Node3D.new()
		leg.position = Vector3(0.13 * side, 0.88, 0.0)
		leg.rotation.x = -0.36 * step * side
		root.add_child(leg)
		_mesh(leg, _capsule(0.09, 0.78), Vector3(0.0, -0.39, 0.0), suit)
		_mesh(leg, _box(Vector3(0.17, 0.10, 0.30)), Vector3(0.0, -0.79, 0.06), dark)
	return root


func _clear() -> void:
	for child in _holder.get_children():
		_holder.remove_child(child)
		child.free()


func _add_shadow(box: AABB, kind: String) -> void:
	if kind == "floor":
		return
	var mesh := CylinderMesh.new()
	mesh.top_radius = 1.0
	mesh.bottom_radius = 1.0
	mesh.height = 0.012
	mesh.radial_segments = 32
	mesh.rings = 1
	var shadow := MeshInstance3D.new()
	shadow.mesh = mesh
	shadow.position = Vector3(0.0, 0.014, 0.0)
	shadow.scale = Vector3(maxf(0.14, box.size.x * 0.56), 1.0,
			maxf(0.16, box.size.z * 0.56))
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.albedo_color = Color(0.0, 0.0, 0.0, 0.38)
	material.cull_mode = BaseMaterial3D.CULL_DISABLED
	shadow.material_override = material
	shadow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_holder.add_child(shadow)


func _save(name: String, source: String) -> void:
	await process_frame
	await RenderingServer.frame_post_draw
	var image := _viewport.get_texture().get_image()
	if image == null:
		printerr("no image for ", name)
		return
	image.convert(Image.FORMAT_RGBA8)
	_retouch(image)
	var path := _out.path_join(name + ".png")
	if image.save_png(path) != OK:
		printerr("cannot save ", path)
		return
	_written.append(name + ".png")
	print("  ", name, ".png  (from ", source, ")")


## Painted retouch (TQ3): a little contrast and saturation, a dark outline around the silhouette,
## and a light deterministic wear. No real-time 3D look survives it.
func _retouch(image: Image) -> void:
	image.adjust_bcs(1.04, 1.09, 1.10)
	var w := image.get_width()
	var h := image.get_height()
	var data := image.get_data()
	var alpha := PackedByteArray()
	alpha.resize(w * h)
	for i in w * h:
		alpha[i] = data[i * 4 + 3]
	for y in h:
		for x in w:
			var p := y * w + x
			var a := alpha[p]
			if a == 0:
				continue
			var i := p * 4
			var r := float(data[i]) / 255.0
			var g := float(data[i + 1]) / 255.0
			var b := float(data[i + 2]) / 255.0
			# Dark outline on the edge of the silhouette.
			var edge := x == 0 or y == 0 or x == w - 1 or y == h - 1 \
					or alpha[p - 1] < 64 or alpha[p + 1] < 64 \
					or alpha[p - w] < 64 or alpha[p + w] < 64
			if edge and a > 96:
				r *= 0.58
				g *= 0.58
				b *= 0.58
			# Light, deterministic wear.
			var n := sin(float(x) * 12.9898 + float(y) * 78.233) * 43758.5453
			n -= floorf(n)
			var wear := 0.965 + 0.07 * n
			data[i] = clampi(int(r * wear * 255.0), 0, 255)
			data[i + 1] = clampi(int(g * wear * 255.0), 0, 255)
			data[i + 2] = clampi(int(b * wear * 255.0), 0, 255)
	image.set_data(w, h, false, Image.FORMAT_RGBA8, data)


func _load_glb(path: String) -> Node3D:
	var doc := GLTFDocument.new()
	var state := GLTFState.new()
	if doc.append_from_file(path, state) != OK:
		return null
	return doc.generate_scene(state)


func _bounds(node: Node, transform: Transform3D) -> AABB:
	var local := transform
	if node is Node3D:
		local = transform * (node as Node3D).transform
	if node is MeshInstance3D:
		return _xform((node as MeshInstance3D).get_aabb(), local)
	var box := AABB()
	var first := true
	for child in node.get_children():
		var child_box := _bounds(child, local)
		if child_box.size == Vector3.ZERO:
			continue
		if first:
			box = child_box
			first = false
		else:
			box = box.merge(child_box)
	return box


func _xform(box: AABB, transform: Transform3D) -> AABB:
	var result := AABB(transform * box.position, Vector3.ZERO)
	for i in 8:
		var corner := box.position + Vector3(float(i & 1), float((i >> 1) & 1),
				float((i >> 2) & 1)) * box.size
		result = result.expand(transform * corner)
	return result


func _tint(node: Node, tint: Color) -> void:
	for mesh: MeshInstance3D in node.find_children("*", "MeshInstance3D", true, false):
		if mesh.mesh == null:
			continue
		for surface in mesh.mesh.get_surface_count():
			var material := mesh.get_active_material(surface)
			if material is BaseMaterial3D:
				var copy: BaseMaterial3D = material.duplicate()
				copy.albedo_color = copy.albedo_color * tint
				mesh.set_surface_override_material(surface, copy)


func _write_provenance() -> void:
	var lines := PackedStringArray()
	lines.append("# Provenance des sprites du pont")
	lines.append("")
	lines.append("- Auteur : Quaternius")
	lines.append("- Pack : Ultimate Modular Sci-Fi (février 2021)")
	lines.append("- Licence : CC0 1.0 Universal")
	lines.append("- Source : https://quaternius.com/packs/ultimatemodularscifi.html")
	lines.append("- Miroir : https://quaternius.trebeljahr.com/modular_sci_fi_pack")
	lines.append("- Statut : a-verifier (docs/sources.bib, entrée quaternius2021scifi)")
	lines.append("- Rendu : tools/sprites/render.gd, lacet 45°, site 30°, caméra orthographique,")
	lines.append("  128 pixels par unité projetée, 512 × 512, ancre au pixel (256, 384).")
	lines.append("- Retouche : ombre de contact peinte, lumière de contour, trait sombre, usure.")
	lines.append("- Date de rendu : 2026-11-30")
	lines.append("")
	lines.append("Le plancher et le personnage sont dessinés par le même script à partir de primitives ; ils ne viennent")
	lines.append("pas du pack. Les modèles 3D ne sont pas versionnés : seuls les PNG le sont.")
	lines.append("")
	lines.append("| Fichier | Modèle |")
	lines.append("| --- | --- |")
	for spec: Dictionary in SPECS:
		if _written.has(spec.name + ".png"):
			lines.append("| `%s.png` | `%s` |" % [spec.name, spec.model])
	for direction in 4:
		for step in 2:
			var name := "character_%d_%d.png" % [direction, step]
			if _written.has(name):
				lines.append("| `%s` | personnage, primitives |" % name)
	var path := _out.path_join("PROVENANCE.md")
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		printerr("cannot write ", path)
		return
	file.store_string("\n".join(lines) + "\n")
	file.close()


func _material(color: Color, roughness: float, metallic: float) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	material.roughness = roughness
	material.metallic = metallic
	return material


func _mesh(parent: Node3D, mesh: Mesh, position: Vector3, material: Material) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	instance.position = position
	instance.material_override = material
	parent.add_child(instance)
	return instance


func _box(size: Vector3) -> BoxMesh:
	var mesh := BoxMesh.new()
	mesh.size = size
	return mesh


func _sphere(radius: float) -> SphereMesh:
	var mesh := SphereMesh.new()
	mesh.radius = radius
	mesh.height = radius * 2.0
	mesh.radial_segments = 24
	mesh.rings = 12
	return mesh


func _capsule(radius: float, height: float) -> CapsuleMesh:
	var mesh := CapsuleMesh.new()
	mesh.radius = radius
	mesh.height = height
	mesh.radial_segments = 16
	mesh.rings = 8
	return mesh


func _cylinder(radius: float, height: float) -> CylinderMesh:
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = height
	mesh.radial_segments = 16
	mesh.rings = 1
	return mesh
