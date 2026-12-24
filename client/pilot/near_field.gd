extends SubViewportContainer
## What is close to our vessel, over the sky: the attacker, the projectiles and what they light
## up, in the frame of the vessel, and, when the player sits at the turret, its barrels, its canopy
## and our own hull below.

const Hull := preload("res://pilot/hull.gd")
const Impact := preload("res://pilot/impact.gd")
const OWN_LIVERY := Color(0.17, 0.33, 0.50)
const OUR_TRACER := Color(1.0, 0.93, 0.78)
const THEIR_TRACER := Color(1.0, 0.5, 0.3)
const IMPACTS := 10
const DECK_IMPACTS := 4
const BOLTS := 48
const STREAK_RADIUS_M := 0.05
## How wide a tracer looks from TRACER_NEAR_M, in radians; further it dwindles and dims, but slower
## than a real one, which would vanish.
const TRACER_RAD := 0.0016
const TRACER_NEAR_M := 30.0
## The light around a tracer, in widths of the tracer seen.
const TRACER_HALO := 9.0
## The canopy: how far it stands from the eye, and its bars, from one point to the next in halves of
## the view at that distance.
const CANOPY_M := 2.0
const CANOPY := [
	[Vector2(-0.90, 1.04), Vector2(-0.985, 0.62), Vector2(-0.985, -0.62), Vector2(-0.90, -1.04)],
	[Vector2(0.90, 1.04), Vector2(0.985, 0.62), Vector2(0.985, -0.62), Vector2(0.90, -1.04)],
	[Vector2(-1.04, 1.0), Vector2(1.04, 1.0)],
	[Vector2(-1.04, -1.03), Vector2(1.04, -1.03)],
]

var viewport := SubViewport.new()
var camera := Camera3D.new()

var _light := DirectionalLight3D.new()
var _hull: Node3D
var _hull_of := ""
## Our own hull, seen from the turret only.
var _own: Node3D
var _own_of := ""
var _bolts: Array[MeshInstance3D] = []
var _halos: Array[MeshInstance3D] = []
var _impacts: Array[Impact] = []
var _next_impact := 0
## Those on our deck, smaller: they are seen from a few metres.
var _deck_impacts: Array[Impact] = []
var _next_deck_impact := 0
## The barrels follow the camera, which is the eye of the gunner: the left one, then the right one.
var _barrels: Array[Node3D] = []
var _muzzle_flash: MeshInstance3D
var _muzzle_light := OmniLight3D.new()
var _canopy := Node3D.new()
var _steel := StandardMaterial3D.new()


func _init(ambient: Color) -> void:
	stretch = true
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	viewport.own_world_3d = true
	viewport.transparent_bg = true
	# Lights are added to the sky behind, not laid over it.
	var over := CanvasItemMaterial.new()
	over.blend_mode = CanvasItemMaterial.BLEND_MODE_PREMULT_ALPHA
	material = over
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
	streak.radial_segments = 8
	streak.rings = 1
	for index in BOLTS:
		# A tracer that has just left the barrel fades in: seen from so near it would be a bar.
		var burning := Hull.glow(OUR_TRACER, 0.99)
		burning.distance_fade_mode = BaseMaterial3D.DISTANCE_FADE_PIXEL_ALPHA
		burning.distance_fade_min_distance = 6.0
		burning.distance_fade_max_distance = TRACER_NEAR_M
		_bolts.append(_hidden(streak, burning))
	var halo := Impact.halo_texture()
	var light := QuadMesh.new()
	light.size = Vector2.ONE
	for index in BOLTS:
		_halos.append(_hidden(light, Impact.glowing(halo)))
	for index in IMPACTS:
		_impacts.append(Impact.new(halo, 2.2))
		viewport.add_child(_impacts[index])
	for index in DECK_IMPACTS:
		_deck_impacts.append(Impact.new(halo, 0.6))
		viewport.add_child(_deck_impacts[index])
	_muzzle_flash = _hidden(light, Impact.glowing(halo))
	_muzzle_light.light_color = Color(1.0, 0.76, 0.48)
	_muzzle_light.omni_range = 11.0
	camera.add_child(_muzzle_light)
	_steel.albedo_color = Color(0.20, 0.22, 0.25)
	_steel.metallic = 0.4
	_steel.roughness = 0.5
	camera.add_child(_canopy)
	resized.connect(_build_canopy)
	hide()


func _hidden(mesh: Mesh, material: Material) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	instance.material_override = material
	instance.hide()
	viewport.add_child(instance)
	return instance


## A bolt has struck a hull at `at`: ours, or the attacker's, which carries the mark away.
func strike(ours: bool, at: Vector3) -> void:
	if ours and _own != null and _own.visible:
		_deck_impacts[_next_deck_impact].strike(at, Vector3.UP)
		_next_deck_impact = (_next_deck_impact + 1) % _deck_impacts.size()
		return
	var impact := _impacts[_next_impact]
	_next_impact = (_next_impact + 1) % IMPACTS
	var on_hull := not ours and _hull != null
	impact.reparent(_hull if on_hull else viewport as Node, false)
	if on_hull:
		var out := (_hull.basis.inverse() * -at).normalized()
		impact.strike(_surface(_hull.transform.affine_inverse() * at, out), out)
	else:
		impact.strike(at, at)


## The point of the hull of the attacker met when coming from `out` towards `at`, in its frame.
func _surface(at: Vector3, out: Vector3) -> Vector3:
	var from := at + out * 200.0
	var met := at
	var nearest := INF
	for part: MeshInstance3D in _hull.find_children("*", "MeshInstance3D", true, false):
		var place := part.transform
		var above := part.get_parent()
		while above != _hull:
			place = (above as Node3D).transform * place
			above = above.get_parent()
		var inside := place.affine_inverse()
		var hit := part.mesh.generate_triangle_mesh().intersect_ray(inside * from,
				(inside.basis * -out).normalized()) if part.mesh != null else {}
		if not hit.is_empty() and (place * (hit.position as Vector3)).distance_to(from) < nearest:
			met = place * (hit.position as Vector3)
			nearest = met.distance_to(from)
	return met


## Shows `combat` seen by a camera turned by `look`, `sun` being the way the light goes, both in
## the frame of the vessel.
func show_fight(combat: Node, look: Basis, sun: Vector3, field_of_view: float, delta: float) -> void:
	visible = combat.at_turret or combat.showing() or not combat.bolts.is_empty()
	viewport.render_target_update_mode = \
			SubViewport.UPDATE_WHEN_VISIBLE if visible else SubViewport.UPDATE_DISABLED
	if not visible:
		return
	camera.basis = look
	if not is_equal_approx(camera.fov, field_of_view):
		camera.fov = field_of_view
		_build_canopy()
	_light.basis = Basis.looking_at(sun, Vector3.UP if absf(sun.y) < 0.99 else Vector3.BACK)
	if combat.showing():
		_place_hull(combat, delta)
	elif _hull != null:
		_hull.hide()
	_place_own(combat)
	_place_barrels(combat)
	for index in BOLTS:
		var shown: bool = index < combat.bolts.size()
		_bolts[index].visible = shown
		_halos[index].visible = shown
		if shown:
			var bolt: RefCounted = combat.bolts[index]
			var way: Vector3 = bolt.velocity.normalized()
			var away: float = bolt.at.length()
			var light := tracer_light(away)
			(_bolts[index].material_override as StandardMaterial3D).albedo_color = \
					Color(OUR_TRACER if bolt.ours else THEIR_TRACER, light)
			_bolts[index].position = bolt.at
			# The capsule lies along its Y axis.
			_bolts[index].quaternion = Quaternion(Vector3.UP, way) if way.y > -0.999 else Quaternion.IDENTITY
			var width := maxf(away * tracer_angle(away) / STREAK_RADIUS_M, 1.0)
			_bolts[index].scale = Vector3(width, 1.0, width)
			_halos[index].position = bolt.at
			_halos[index].scale = Vector3.ONE * width * STREAK_RADIUS_M * 2.0 * TRACER_HALO
			(_halos[index].material_override as StandardMaterial3D).albedo_color = \
					Color(1.0, 0.86, 0.62, 0.8 * light) if bolt.ours else Color(1.0, 0.42, 0.24, 0.9 * light)


## The half angle a tracer is seen under from `away` metres.
static func tracer_angle(away: float) -> float:
	return TRACER_RAD * pow(minf(TRACER_NEAR_M / maxf(away, 0.1), 1.0), 0.6)


## The share of its light a tracer keeps at `away` metres.
static func tracer_light(away: float) -> float:
	return pow(minf(TRACER_NEAR_M / maxf(away, 0.1), 1.0), 0.35)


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
	_canopy.visible = combat.at_turret
	var mouth: Vector3 = combat.muzzle(combat.barrel) + Vector3(0, 0, -0.35)
	var burst := maxf(combat.recoil - 0.72, 0.0) / 0.28 if combat.at_turret else 0.0
	_muzzle_flash.visible = burst > 0.0
	_muzzle_flash.position = camera.basis * mouth
	_muzzle_flash.scale = Vector3.ONE * (0.7 + 0.7 * burst)
	(_muzzle_flash.material_override as StandardMaterial3D).albedo_color = Color(1.0, 0.84, 0.6, burst)
	_muzzle_light.visible = burst > 0.0
	_muzzle_light.position = mouth
	_muzzle_light.light_energy = 3.0 * burst


## The bars of the canopy stand at the edges of the view, whatever its shape.
func _build_canopy() -> void:
	for bar in _canopy.get_children():
		bar.queue_free()
	if minf(size.x, size.y) < 1.0:
		return
	var half := CANOPY_M * tan(deg_to_rad(camera.fov) / 2.0)
	var reach := Vector2(half, half * size.y / size.x)
	for line: Array in CANOPY:
		for index in line.size() - 1:
			var from := Vector3(line[index].x * reach.x, line[index].y * reach.y, -CANOPY_M)
			var to := Vector3(line[index + 1].x * reach.x, line[index + 1].y * reach.y, -CANOPY_M)
			var bar := BoxMesh.new()
			bar.size = Vector3(0.05, 0.075, from.distance_to(to) + 0.03)
			var instance := MeshInstance3D.new()
			instance.mesh = bar
			instance.material_override = _steel
			instance.transform = Transform3D(Basis.looking_at(to - from, Vector3.BACK), (from + to) / 2.0)
			_canopy.add_child(instance)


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


## Our hull under the turret; at a berth its engines are out and its radiators folded.
func _place_own(combat: Node) -> void:
	var seen: bool = combat.at_turret and Hull.armed(combat.our_class)
	if seen and _own_of != combat.our_class:
		if _own != null:
			_own.queue_free()
		_own_of = combat.our_class
		_own = Hull.build(Hull.dimensions(_own_of), OWN_LIVERY, hash(_own_of))
		Hull.fit_deck(_own, Hull.dimensions(_own_of), Hull.post(_own_of), hash(_own_of))
		viewport.add_child(_own)
	if _own == null:
		return
	_own.visible = seen
	if seen:
		_own.position = combat.hull_from_turret()
		Hull.moor(_own, combat.moored)


func _place_hull(combat: Node, delta: float) -> void:
	var of := str(combat.attack.get("vessel_class", ""))
	if _hull == null or _hull_of != of:
		if _hull != null:
			for impact in _impacts:
				impact.reparent(viewport, false)
				impact.hide()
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
