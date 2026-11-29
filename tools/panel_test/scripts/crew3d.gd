extends CharacterBody3D
## Throwaway trial: a crew member walks the deck in three-quarter view.
## Movement and appearance are client-side only; no world fact is produced.

signal door_step(side: int)

var input_enabled := true
var speed_mps := 2.35
var auto_dir := Vector3.ZERO
var forward := Vector3(1, 0, 0)
var right := Vector3(0, 0, 1)

var suit_color := Color("#77828d")
var dark_color := Color("#39434b")
var accent_color := Color("#c8a24a")

var facing := 0.0
var walk_phase := 0.0
var moving := false
var step_index := 0

var _visual: Node3D
var _bob: Node3D
var _arm_l: Node3D
var _arm_r: Node3D
var _leg_l: Node3D
var _leg_r: Node3D
var _shadow: MeshInstance3D
var _mats := {}


func _ready() -> void:
	collision_layer = 1
	collision_mask = 1
	var cap := CapsuleShape3D.new()
	cap.radius = 0.3
	cap.height = 1.7
	var cs := CollisionShape3D.new()
	cs.shape = cap
	cs.position = Vector3(0, 0.85, 0)
	add_child(cs)
	_build_visual()
	rotation.y = facing


func _physics_process(delta: float) -> void:
	var dir := Vector3.ZERO
	if input_enabled:
		var v := Input.get_vector("move_left", "move_right", "move_up", "move_down")
		dir = forward * (-v.y) + right * v.x
	else:
		dir = auto_dir
	if dir.length() > 0.01:
		dir = dir.normalized()
		velocity.x = dir.x * speed_mps
		velocity.z = dir.z * speed_mps
		facing = lerp_angle(facing, atan2(-dir.z, dir.x), clampf(delta * 12.0, 0.0, 1.0))
		moving = true
		walk_phase += delta * 9.2
	else:
		velocity.x = move_toward(velocity.x, 0.0, 16.0 * delta)
		velocity.z = move_toward(velocity.z, 0.0, 16.0 * delta)
		moving = velocity.length() > 0.1
		if moving:
			walk_phase += delta * 9.2
	if not is_on_floor():
		velocity.y -= 22.0 * delta
	else:
		velocity.y = 0.0
	move_and_slide()
	rotation.y = facing
	_animate(delta)


func _animate(_delta: float) -> void:
	var swing := sin(walk_phase) if moving else 0.0
	var arm := -swing * 0.55
	var leg := swing * 0.62
	_arm_l.rotation.z = arm
	_arm_r.rotation.z = -arm
	_leg_l.rotation.z = leg
	_leg_r.rotation.z = -leg
	var breathe := 0.0
	if moving:
		breathe = absf(sin(walk_phase)) * 0.035
	else:
		breathe = sin(Time.get_ticks_msec() / 1000.0 * 1.4) * 0.008
	_bob.position.y = breathe
	_shadow.scale = Vector3.ONE * (1.0 - breathe * 1.5)


func _build_visual() -> void:
	_visual = Node3D.new()
	add_child(_visual)
	_shadow = MeshInstance3D.new()
	var quad := QuadMesh.new()
	quad.size = Vector2(0.95, 0.95)
	_shadow.mesh = quad
	_shadow.material_override = _flat(Color(0, 0, 0, 0.42), true)
	_shadow.rotation = Vector3(-PI * 0.5, 0, 0)
	_shadow.position = Vector3(0, 0.035, 0)
	_visual.add_child(_shadow)

	_bob = Node3D.new()
	_visual.add_child(_bob)

	_box(Vector3(0.27, 0.5, 0.42), Vector3(0, 1.18, 0), suit_color, _bob)
	_box(Vector3(0.17, 0.36, 0.3), Vector3(-0.2, 1.2, 0), dark_color, _bob)
	_box(Vector3(0.05, 0.12, 0.2), Vector3(0.15, 1.36, 0), accent_color, _bob, 0.6)
	_box(Vector3(0.02, 0.02, 0.16), Vector3(0.145, 1.15, 0), Color("#59d6e8"), _bob, 1.6)
	_box(Vector3(0.03, 0.03, 0.1), Vector3(0.14, 1.0, 0.12), accent_color, _bob)

	var helmet := _sphere(0.155, Vector3(0.02, 1.6, 0), Color("#c3ccd2"), _bob)
	helmet.material_override = _mat(Color("#c3ccd2"), 0.25, 0.45)
	_box(Vector3(0.09, 0.12, 0.22), Vector3(0.14, 1.61, 0), Color("#1d3d49"), _bob, 0.35)
	_box(Vector3(0.02, 0.03, 0.16), Vector3(0.185, 1.63, 0), Color("#59d6e8"), _bob, 1.4)

	_arm_l = _pivot(Vector3(0, 1.4, 0.27))
	_arm_r = _pivot(Vector3(0, 1.4, -0.27))
	_box(Vector3(0.12, 0.44, 0.13), Vector3(0, -0.22, 0), suit_color, _arm_l)
	_box(Vector3(0.13, 0.1, 0.14), Vector3(0, -0.45, 0), dark_color, _arm_l)
	_box(Vector3(0.12, 0.44, 0.13), Vector3(0, -0.22, 0), suit_color, _arm_r)
	_box(Vector3(0.13, 0.1, 0.14), Vector3(0, -0.45, 0), dark_color, _arm_r)

	_leg_l = _pivot(Vector3(0, 0.94, 0.13))
	_leg_r = _pivot(Vector3(0, 0.94, -0.13))
	_box(Vector3(0.16, 0.88, 0.19), Vector3(0, -0.45, 0), dark_color, _leg_l)
	_box(Vector3(0.26, 0.09, 0.19), Vector3(0.06, -0.9, 0), Color("#242b31"), _leg_l)
	_box(Vector3(0.16, 0.88, 0.19), Vector3(0, -0.45, 0), dark_color, _leg_r)
	_box(Vector3(0.26, 0.09, 0.19), Vector3(0.06, -0.9, 0), Color("#242b31"), _leg_r)


func _pivot(p: Vector3) -> Node3D:
	var n := Node3D.new()
	n.position = p
	_bob.add_child(n)
	return n


func _box(size: Vector3, pos: Vector3, color: Color, parent: Node3D, emission := 0.0) -> MeshInstance3D:
	var mi := MeshInstance3D.new()
	var mesh := BoxMesh.new()
	mesh.size = size
	mi.mesh = mesh
	mi.material_override = _mat(color, 0.35, 0.55, emission)
	mi.position = pos
	parent.add_child(mi)
	return mi


func _sphere(radius: float, pos: Vector3, color: Color, parent: Node3D) -> MeshInstance3D:
	var mi := MeshInstance3D.new()
	var mesh := SphereMesh.new()
	mesh.radius = radius
	mesh.height = radius * 2.0
	mesh.radial_segments = 16
	mesh.rings = 8
	mi.mesh = mesh
	mi.material_override = _mat(color, 0.3, 0.5)
	mi.position = pos
	parent.add_child(mi)
	return mi


func _mat(color: Color, metallic := 0.3, roughness := 0.6, emission := 0.0) -> StandardMaterial3D:
	var key := "%s|%.2f|%.2f|%.2f" % [color.to_html(), metallic, roughness, emission]
	if _mats.has(key):
		return _mats[key]
	var m := StandardMaterial3D.new()
	m.albedo_color = color
	m.metallic = metallic
	m.roughness = roughness
	if emission > 0.0:
		m.emission_enabled = true
		m.emission = color
		m.emission_energy_multiplier = emission
	_mats[key] = m
	return m


func _flat(color: Color, unshaded: bool) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = color
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED if unshaded else BaseMaterial3D.SHADING_MODE_PER_PIXEL
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	return m
