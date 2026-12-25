extends SubViewportContainer
## What is close to our vessel, over the sky: the attacker, the projectiles and what they light
## up, in the frame of the vessel, and, when the player sits at the turret, its barrels, its canopy
## and our own hull below.

const Hull := preload("res://pilot/hull.gd")
const Impact := preload("res://pilot/impact.gd")
const OWN_LIVERY := Color(0.17, 0.33, 0.50)
const BOLT := preload("res://pilot/bolt.gdshader")
## The light of the molten metal around its white heart.
const OUR_TRACER := Color(1.0, 0.62, 0.2)
const THEIR_TRACER := Color(1.0, 0.4, 0.12)
## The drive of a torpedo, how much wider than a tracer it looks, and the size of its burst.
const TORPEDO := Color(0.45, 0.75, 1.0)
const TORPEDO_WIDTH := 2.2
const BLAST_M := 9.0
const IMPACTS := 10
const DECK_IMPACTS := 4
const BOLTS := 48
## The gap between our hull and that of a vessel alongside, sideways and lengthways: far enough
## ahead to be whole in the windshield.
const BESIDE_GAP_M := 15.0
const BESIDE_AHEAD_M := 45.0
## The molten matter a bolt leaves behind it, never further back than the mouth it came from.
const TRAIL_M := 100.0
## How wide a tracer looks from TRACER_NEAR_M, in radians; further it dwindles and dims, but slower
## than a real one, which would vanish.
const TRACER_RAD := 0.0046
const TRACER_NEAR_M := 30.0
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
## The class of the vessel held alongside ours, empty without one, and its hull.
var beside := ""
## While we go around it: how far it is ahead, in metres, the radius of the circle, and how far we
## have turned, in radians, counter-clockwise; empty when it is held alongside.
var around := {}
var _beside: Node3D
var _beside_of := ""
var _bolts: Array[MeshInstance3D] = []
var _impacts: Array[Impact] = []
var _blast: Impact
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
	var over_view := QuadMesh.new()
	over_view.size = Vector2(2.0, 2.0)
	for index in BOLTS:
		var molten := ShaderMaterial.new()
		molten.shader = BOLT
		_bolts.append(_hidden(over_view, molten))
		_bolts[index].extra_cull_margin = TRAIL_M
	var halo := Impact.halo_texture()
	var light := QuadMesh.new()
	light.size = Vector2.ONE
	_blast = Impact.new(halo, BLAST_M)
	viewport.add_child(_blast)
	for index in IMPACTS:
		_impacts.append(Impact.new(halo, 2.2))
		viewport.add_child(_impacts[index])
	for index in DECK_IMPACTS:
		_deck_impacts.append(Impact.new(halo, 0.6))
		viewport.add_child(_deck_impacts[index])
	_muzzle_flash = _hidden(light, Impact.glowing(halo))
	_muzzle_light.light_color = Color(1.0, 0.76, 0.48)
	_muzzle_light.omni_range = 3.0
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


## A torpedo blows up on the attacker, at `at`.
func blast(at: Vector3) -> void:
	_blast.strike(at, -at)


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
	var in_sight: bool = combat.showing() and not combat.approaching()
	visible = combat.at_turret or in_sight or not combat.bolts.is_empty() \
			or not beside.is_empty()
	_place_beside(combat)
	viewport.render_target_update_mode = \
			SubViewport.UPDATE_WHEN_VISIBLE if visible else SubViewport.UPDATE_DISABLED
	if not visible:
		return
	camera.basis = look
	if not is_equal_approx(camera.fov, field_of_view):
		camera.fov = field_of_view
		_build_canopy()
	_light.basis = Basis.looking_at(sun, Vector3.UP if absf(sun.y) < 0.99 else Vector3.BACK)
	if in_sight:
		_place_hull(combat, delta)
	elif _hull != null:
		_hull.hide()
	_place_own(combat)
	_place_barrels(combat)
	for index in BOLTS:
		var shown: bool = index < combat.bolts.size()
		_bolts[index].visible = shown
		if shown:
			var bolt: RefCounted = combat.bolts[index]
			var away: float = bolt.at.length()
			var molten: ShaderMaterial = _bolts[index].material_override
			_bolts[index].position = bolt.at
			molten.set_shader_parameter("head", bolt.at)
			molten.set_shader_parameter("tail",
					bolt.at - bolt.velocity.normalized() * minf(bolt.flown, TRAIL_M))
			molten.set_shader_parameter("angle",
					tracer_angle(away) * (TORPEDO_WIDTH if bolt.torpedo else 1.0))
			molten.set_shader_parameter("light", tracer_light(away))
			molten.set_shader_parameter("hot", TORPEDO if bolt.torpedo
					else OUR_TRACER if bolt.ours else THEIR_TRACER)


## The half angle a tracer is seen under from `away` metres.
static func tracer_angle(away: float) -> float:
	return TRACER_RAD * pow(minf(TRACER_NEAR_M / maxf(away, 0.1), 1.0), 0.42)


## The share of its light a tracer keeps at `away` metres.
static func tracer_light(away: float) -> float:
	return pow(minf(TRACER_NEAR_M / maxf(away, 0.1), 1.0), 0.12)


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
	_muzzle_flash.scale = Vector3.ONE * (0.3 + 0.3 * burst)
	(_muzzle_flash.material_override as StandardMaterial3D).albedo_color = Color(1.0, 0.84, 0.6, burst)
	_muzzle_light.visible = burst > 0.0
	_muzzle_light.position = mouth
	_muzzle_light.light_energy = 0.5 * burst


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


## The vessel alongside keeps its place, ahead on our starboard side, its engines out; the one we go
## around is right ahead.
func _place_beside(combat: Node) -> void:
	if beside.is_empty():
		if _beside != null:
			_beside.hide()
		return
	var theirs := Hull.dimensions(beside)
	if _beside_of != beside:
		if _beside != null:
			_beside.queue_free()
		_beside_of = beside
		_beside = Hull.build(theirs, OWN_LIVERY, hash(beside))
		Hull.moor(_beside, true)
		viewport.add_child(_beside)
	var ours := Hull.dimensions(combat.our_class)
	var held := Vector3((ours.x + theirs.x) / 2.0 + BESIDE_GAP_M, 0.0,
			-(ours.z + theirs.z) / 2.0 - BESIDE_AHEAD_M)
	_beside.position = held
	_beside.rotation = Vector3.ZERO
	if not around.is_empty():
		# From its side to right ahead, as the circle widens; we turn, it does not.
		_beside.position = held.lerp(Vector3.FORWARD * float(around.distance),
				clampf(float(around.distance) / float(around.radius), 0.0, 1.0))
		_beside.rotation.y = -float(around.turned)
	_beside.show()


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
