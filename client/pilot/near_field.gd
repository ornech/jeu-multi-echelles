extends SubViewportContainer
## What is close to our vessel, over the sky: the attacker, the projectiles and their flashes, in the
## frame of the vessel, and the barrels of the turret when the player sits behind them.

const Hull := preload("res://pilot/hull.gd")
const FLASHES := 8
const BOLTS := 48
const STREAK_RADIUS_M := 0.05
const TRACER_RAD := 0.0016

var viewport := SubViewport.new()
var camera := Camera3D.new()

var _light := DirectionalLight3D.new()
var _hull: Node3D
var _hull_of := ""
var _bolts: Array[MeshInstance3D] = []
var _flashes: Array[MeshInstance3D] = []
var _flash_left: Array[float] = []
var _next_flash := 0
var _ours := Hull.glow(Color(1.0, 0.93, 0.78), 1.0)
var _theirs := Hull.glow(Color(1.0, 0.5, 0.3), 1.0)
## The barrels follow the camera, which is the eye of the gunner: the left one, then the right one.
var _barrels: Array[Node3D] = []
var _muzzle_flash: MeshInstance3D


func _init(ambient: Color) -> void:
	stretch = true
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	viewport.own_world_3d = true
	viewport.transparent_bg = true
	viewport.msaa_3d = Viewport.MSAA_2X
	viewport.render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(viewport)
	var environment := Environment.new()
	environment.background_mode = Environment.BG_CLEAR_COLOR
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.ambient_light_color = ambient
	camera.environment = environment
	camera.keep_aspect = Camera3D.KEEP_WIDTH
	camera.near = 0.3
	camera.far = 20000.0
	viewport.add_child(camera)
	viewport.add_child(_light)
	var streak := CapsuleMesh.new()
	streak.radius = STREAK_RADIUS_M
	streak.height = 11.0
	streak.radial_segments = 6
	streak.rings = 1
	for index in BOLTS:
		_bolts.append(_hidden(streak, _ours))
	var ball := SphereMesh.new()
	ball.radial_segments = 12
	ball.rings = 6
	for index in FLASHES:
		_flashes.append(_hidden(ball, Hull.glow(Color(1.0, 0.72, 0.35), 0.9)))
		_flash_left.append(0.0)
	_muzzle_flash = _hidden(_blast_mesh(), _blast_material())
	hide()


func _hidden(mesh: Mesh, material: Material) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	instance.material_override = material
	instance.hide()
	viewport.add_child(instance)
	return instance


## A bolt has struck a hull at `at`.
func flash(at: Vector3) -> void:
	_flashes[_next_flash].position = at
	_flash_left[_next_flash] = 0.45
	_next_flash = (_next_flash + 1) % FLASHES


## Shows `combat` seen by a camera turned by `look`, `sun` being the way the light goes, both in
## the frame of the vessel.
func show_fight(combat: Node, look: Basis, sun: Vector3, field_of_view: float, delta: float) -> void:
	visible = combat.at_turret or combat.showing() or not combat.bolts.is_empty()
	viewport.render_target_update_mode = \
			SubViewport.UPDATE_WHEN_VISIBLE if visible else SubViewport.UPDATE_DISABLED
	if not visible:
		return
	camera.basis = look
	camera.fov = field_of_view
	_light.basis = Basis.looking_at(sun, Vector3.UP if absf(sun.y) < 0.99 else Vector3.BACK)
	if combat.showing():
		_place_hull(combat, delta)
	elif _hull != null:
		_hull.hide()
	_place_barrels(combat)
	for index in BOLTS:
		var shown: bool = index < combat.bolts.size()
		_bolts[index].visible = shown
		if shown:
			var bolt: RefCounted = combat.bolts[index]
			var way: Vector3 = bolt.velocity.normalized()
			_bolts[index].material_override = _ours if bolt.ours else _theirs
			_bolts[index].position = bolt.at
			# The capsule lies along its Y axis.
			_bolts[index].quaternion = Quaternion(Vector3.UP, way) if way.y > -0.999 else Quaternion.IDENTITY
			# The burning tracer is a point of light: it never looks thinner than TRACER_RAD.
			var width := maxf(bolt.at.length() * TRACER_RAD / STREAK_RADIUS_M, 1.0)
			_bolts[index].scale = Vector3(width, 1.0, width)
	for index in FLASHES:
		_flash_left[index] = maxf(_flash_left[index] - delta, 0.0)
		var left := _flash_left[index] / 0.45
		_flashes[index].visible = left > 0.0
		_flashes[index].scale = Vector3.ONE * (2.0 + 9.0 * (1.0 - left))
		(_flashes[index].material_override as StandardMaterial3D).albedo_color.a = 0.9 * left


## The barrel that has just fired slides back, a short flash at its mouth.
func _place_barrels(combat: Node) -> void:
	if _barrels.is_empty():
		for side: float in [-1.0, 1.0]:
			_barrels.append(_barrel(combat.muzzle(side)))
	for index in _barrels.size():
		var side := -1.0 if index == 0 else 1.0
		_barrels[index].visible = combat.at_turret
		_barrels[index].position.z = \
				0.55 * combat.recoil * combat.recoil if side == combat.barrel else 0.0
	_muzzle_flash.visible = combat.at_turret and combat.recoil > 0.86
	_muzzle_flash.position = 			camera.basis * (combat.muzzle(combat.barrel) + Vector3(0, 0, -0.35))


static func _blast_mesh() -> QuadMesh:
	var quad := QuadMesh.new()
	quad.size = Vector2(0.9, 0.9)
	return quad


## The gas lit at the mouth: a faint light that fades to nothing at its edge.
static func _blast_material() -> StandardMaterial3D:
	var fade := Gradient.new()
	fade.set_color(0, Color(1.0, 0.86, 0.66, 0.55))
	fade.set_color(1, Color(1.0, 0.6, 0.35, 0.0))
	fade.add_point(0.35, Color(1.0, 0.72, 0.46, 0.2))
	var disc := GradientTexture2D.new()
	disc.gradient = fade
	disc.fill = GradientTexture2D.FILL_RADIAL
	disc.fill_from = Vector2(0.5, 0.5)
	disc.fill_to = Vector2(1.0, 0.5)
	disc.width = 64
	disc.height = 64
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	material.billboard_mode = BaseMaterial3D.BILLBOARD_ENABLED
	material.albedo_texture = disc
	return material


## A gun barrel whose mouth is at `mouth`: the tube, its sleeve and its muzzle brake.
func _barrel(mouth: Vector3) -> Node3D:
	var holder := Node3D.new()
	camera.add_child(holder)
	var steel := StandardMaterial3D.new()
	steel.albedo_color = Color(0.42, 0.45, 0.49)
	steel.metallic = 0.3
	steel.roughness = 0.55
	# Radius, then where the part begins and ends behind the mouth.
	for part: Vector3 in [Vector3(0.075, 0.0, 6.0), Vector3(0.115, 0.0, 0.55), Vector3(0.14, 2.2, 6.0)]:
		var tube := CylinderMesh.new()
		tube.top_radius = part.x
		tube.bottom_radius = part.x
		tube.height = part.z - part.y
		tube.radial_segments = 20
		var instance := MeshInstance3D.new()
		instance.mesh = tube
		instance.material_override = steel
		instance.rotation.x = PI / 2.0
		instance.position = mouth + Vector3(0, 0, (part.y + part.z) / 2.0)
		holder.add_child(instance)
	return holder


func _place_hull(combat: Node, delta: float) -> void:
	var of := str(combat.attack.get("vessel_class", ""))
	if _hull == null or _hull_of != of:
		if _hull != null:
			_hull.queue_free()
		_hull = Hull.build(combat.their_size(), Color(0.62, 0.16, 0.12), hash(of))
		_hull_of = of
		viewport.add_child(_hull)
		_hull.basis = Basis.looking_at(-combat.attacker.normalized())
	_hull.show()
	_hull.position = combat.attacker
	# It faces us while it attacks, leaning with its movement, and turns its back when it leaves.
	var facing: Vector3 = -combat.attacker.normalized()
	if not combat.fighting():
		facing = -facing
	var sideways: Vector3 = combat.attacker_velocity / 160.0
	var wanted := (facing + sideways.limit_length(0.9)).normalized()
	var up := (Vector3.UP + sideways.limit_length(0.8)).normalized()
	if absf(wanted.dot(up)) < 0.98:
		_hull.basis = _hull.basis.orthonormalized().slerp(
				Basis.looking_at(wanted, up), minf(delta * 2.0, 1.0))
