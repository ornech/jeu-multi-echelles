extends SubViewportContainer
## What fights close to our vessel, over the sky: the attacker, the bolts and their flashes, in the
## frame of the vessel. Draws nothing without a fight.

const Hull := preload("res://pilot/hull.gd")
const FLASHES := 8
const BOLTS := 48

var viewport := SubViewport.new()
var camera := Camera3D.new()

var _light := DirectionalLight3D.new()
var _hull: Node3D
var _hull_of := ""
var _bolts: Array[MeshInstance3D] = []
var _flashes: Array[MeshInstance3D] = []
var _flash_left: Array[float] = []
var _next_flash := 0
var _ours := Hull.glow(Color(0.45, 1.0, 0.75), 1.0)
var _theirs := Hull.glow(Color(1.0, 0.42, 0.2), 1.0)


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
	streak.radius = 0.35
	streak.height = 14.0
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
	visible = combat.showing()
	viewport.render_target_update_mode = \
			SubViewport.UPDATE_WHEN_VISIBLE if visible else SubViewport.UPDATE_DISABLED
	if not visible:
		return
	camera.basis = look
	camera.fov = field_of_view
	_light.basis = Basis.looking_at(sun, Vector3.UP if absf(sun.y) < 0.99 else Vector3.BACK)
	_place_hull(combat, delta)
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
	for index in FLASHES:
		_flash_left[index] = maxf(_flash_left[index] - delta, 0.0)
		var left := _flash_left[index] / 0.45
		_flashes[index].visible = left > 0.0
		_flashes[index].scale = Vector3.ONE * (2.0 + 9.0 * (1.0 - left))
		(_flashes[index].material_override as StandardMaterial3D).albedo_color.a = 0.9 * left


func _place_hull(combat: Node, delta: float) -> void:
	var of := str(combat.attack.get("vessel_class", ""))
	if _hull == null or _hull_of != of:
		if _hull != null:
			_hull.queue_free()
		_hull = Hull.build(combat.their_size(), Color(0.62, 0.16, 0.12), hash(of))
		_hull_of = of
		viewport.add_child(_hull)
		_hull.basis = Basis.looking_at(-combat.attacker.normalized())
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
