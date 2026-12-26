extends SubViewportContainer
## What is close to our vessel, over the sky: the attacker, the projectiles and what they light
## up, in the frame of the vessel, and, when the player sits at the turret, its barrels, its canopy
## and our own hull below.

const Hull := preload("res://pilot/hull.gd")
const Structure := preload("res://pilot/structure.gd")
const Impact := preload("res://pilot/impact.gd")
const Stations := preload("res://pilot/stations.gd")
const SkyState := preload("res://pilot/sky_state.gd")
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
## The nearest thing drawn, from the turret, then from the cockpit: the farther, the finer the depths.
const NEAREST_M := Vector2(0.3, 2.0)
## The shadows of what is close are drawn up to this far, and no nearer than the first of these.
const SHADOWS_M := Vector2(60.0, 1500.0)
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
const GUN_STEEL := Color(0.42, 0.44, 0.47)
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

## The stations in orbit around us.
var stations: Stations
var _light := DirectionalLight3D.new()
## The weak light that shapes what is turned away from the Sun, without a shadow.
var _fill := DirectionalLight3D.new()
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
var _gun_carriage: Node3D
var _muzzle_flash: MeshInstance3D
var _muzzle_light := OmniLight3D.new()
var _canopy := Node3D.new()


## `light` is that of the hulls (pilote.json, hull_light), `bases` what the goods of a station look like (pilote.json).
func _init(light: Dictionary, bases: Dictionary) -> void:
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
	environment.ambient_light_color = Color(str(light.shade))
	environment.ambient_light_energy = float(light.shade_energy)
	camera.environment = environment
	camera.keep_aspect = Camera3D.KEEP_WIDTH
	camera.near = NEAREST_M.x
	camera.far = Stations.SEEN_M.y
	viewport.add_child(camera)
	stations = Stations.new(bases)
	viewport.add_child(stations)
	_light.shadow_enabled = true
	_light.directional_shadow_mode = DirectionalLight3D.SHADOW_ORTHOGONAL
	_light.shadow_blur = 0.6
	_light.light_color = Color(str(light.sun))
	_light.light_energy = float(light.sun_energy)
	viewport.add_child(_light)
	_fill.light_color = Color(str(light.fill))
	_fill.light_energy = float(light.fill_energy)
	_fill.light_specular = 0.0
	viewport.add_child(_fill)
	var over_view := QuadMesh.new()
	over_view.size = Vector2(2.0, 2.0)
	for index in BOLTS:
		var molten := ShaderMaterial.new()
		molten.shader = BOLT
		_bolts.append(_hidden(over_view, molten))
		_bolts[index].extra_cull_margin = TRAIL_M
	var halo := Impact.halo_texture()
	var flash := QuadMesh.new()
	flash.size = Vector2.ONE
	_blast = Impact.new(halo, BLAST_M)
	viewport.add_child(_blast)
	for index in IMPACTS:
		_impacts.append(Impact.new(halo, 2.2))
		viewport.add_child(_impacts[index])
	for index in DECK_IMPACTS:
		_deck_impacts.append(Impact.new(halo, 0.6))
		viewport.add_child(_deck_impacts[index])
	_muzzle_flash = _hidden(flash, Impact.glowing(halo))
	_muzzle_light.light_color = Color(1.0, 0.76, 0.48)
	_muzzle_light.omni_range = 3.0
	camera.add_child(_muzzle_light)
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


## Places the stations around for `scene`, the scene of the windshield, our vessel having `attitude` in it.
func show_stations(combat: Node, sky: SkyState, now_ms: int, scene: Dictionary, attitude: Basis,
		delta: float) -> void:
	if not sky.on() or scene.is_empty():
		return
	stations.follow(sky, now_ms, attitude,
			combat.hull_from_turret() if combat.at_turret else Vector3.ZERO,
			Hull.dimensions(combat.our_class).x / 2.0, delta)


## Shows `combat` seen by a camera turned by `look`, `sun` being the way the light goes, both in
## the frame of the vessel.
func show_fight(combat: Node, look: Basis, sun: Vector3, field_of_view: float, delta: float) -> void:
	var in_sight: bool = combat.showing() and not combat.approaching()
	visible = combat.at_turret or in_sight or not combat.bolts.is_empty() \
			or not beside.is_empty() or stations.any()
	_place_beside(combat)
	viewport.render_target_update_mode = \
			SubViewport.UPDATE_WHEN_VISIBLE if visible else SubViewport.UPDATE_DISABLED
	if not visible:
		return
	camera.basis = look
	camera.near = NEAREST_M.x if combat.at_turret else NEAREST_M.y
	if not is_equal_approx(camera.fov, field_of_view):
		camera.fov = field_of_view
		_build_canopy()
	_light_from(sun)
	if in_sight:
		_place_hull(combat, delta)
	elif _hull != null:
		_hull.hide()
	_place_own(combat)
	_place_barrels(combat)
	_light.directional_shadow_max_distance = _shaded_m()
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


## The Sun lights along `sun`; the fill comes from the other side, always from above.
func _light_from(sun: Vector3) -> void:
	_light.basis = Basis.looking_at(sun, Vector3.UP if absf(sun.y) < 0.99 else Vector3.BACK)
	_fill.basis = Basis.looking_at(Vector3(-sun.x, -0.7, -sun.z + 0.01))


## How far the shadows are drawn, to the far end of the hulls shown.
func _shaded_m() -> float:
	var far := maxf(SHADOWS_M.x, stations.reach_m())
	for part: Array in [[_own, _own_of], [_hull, _hull_of], [_beside, _beside_of]]:
		var hull: Node3D = part[0]
		if hull != null and hull.visible:
			far = maxf(far, hull.position.length() + Hull.dimensions(part[1]).z * 0.6)
	return minf(far, SHADOWS_M.y)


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
		_gun_carriage = _carriage(combat.muzzle(1.0))
	_gun_carriage.visible = combat.at_turret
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
	var kit := Structure.new(3)
	kit.tiles = [0.8, 0.6, 48.0, 1.0, 12.0, 32.0]
	for line: Array in CANOPY:
		for index in line.size() - 1:
			var from := Vector3(line[index].x * reach.x, line[index].y * reach.y, -CANOPY_M)
			var to := Vector3(line[index + 1].x * reach.x, line[index + 1].y * reach.y, -CANOPY_M)
			kit.frame = Transform3D(Basis.looking_at(to - from, Vector3.BACK), (from + to) / 2.0)
			kit.block(Vector3.ZERO, Vector3(0.05, 0.075, from.distance_to(to) + 0.03), Structure.PLATING,
					Color(0.24, 0.25, 0.27), 0.008)
			for bolt in 5:
				kit.block(Vector3(0, 0.039, (bolt / 4.0 - 0.5) * from.distance_to(to) * 0.92), Vector3(0.012, 0.006, 0.012),
						Structure.PLATING, Color(0.45, 0.45, 0.45))
	_canopy.add_child(_made_of(kit))


## A gun barrel whose mouth is at `mouth`: the tube, its sleeves, its rings and its muzzle brake.
func _barrel(mouth: Vector3) -> Node3D:
	var kit := Structure.new(7)
	kit.tiles = [1.6, 1.1, 48.0, 1.0, 12.0, 32.0]
	# The radius, then where the part begins and ends behind the mouth.
	for part: Vector3 in [Vector3(0.075, 0.0, 4.0), Vector3(0.115, 0.0, 0.5),
			Vector3(0.10, 0.62, 0.68), Vector3(0.095, 1.5, 1.56), Vector3(0.13, 1.9, 4.0),
			Vector3(0.155, 1.9, 2.0), Vector3(0.155, 2.4, 2.5)]:
		kit.tube(mouth + Vector3(0, 0, part.z), mouth + Vector3(0, 0, part.y), part.x, part.x,
				Structure.PLATING, GUN_STEEL, 20)
	kit.tube(mouth - Vector3(0, 0, 0.004), mouth + Vector3(0, 0, 0.3), 0.07, 0.06, Structure.CELLS,
			Structure.DARK * 0.3, 16)
	for side: float in [-1.0, 1.0]:
		kit.tube(mouth + Vector3(side * 0.12, -0.09, 4.0), mouth + Vector3(side * 0.12, -0.09, 1.7),
				0.028, 0.028, Structure.PLATING, GUN_STEEL * 0.7, 8)
	var holder := _made_of(kit)
	camera.add_child(holder)
	return holder


## What the two barrels slide in: a shield with a sleeve around each of them, the trunnion across,
## the recoil brakes and the arms which go down to the ring of the turret. `mouth` is that of the
## barrel on the right.
func _carriage(mouth: Vector3) -> Node3D:
	var kit := Structure.new(11)
	kit.tiles = [1.6, 1.1, 48.0, 1.0, 12.0, 32.0]
	var axis := Vector3(0, mouth.y, mouth.z + 3.0)
	var paint := Color(0.40, 0.42, 0.44)
	kit.block(axis + Vector3(0, -0.12, 0.35), Vector3(0.95, 0.34, 1.1), Structure.MACHINERY,
			GUN_STEEL, 0.05)
	kit.block(axis + Vector3(0, 0.08, 0.35), Vector3(0.5, 0.08, 0.9), Structure.PLATING, paint, 0.02)
	kit.tube(axis + Vector3(-1.3, -0.12, 0.4), axis + Vector3(1.3, -0.12, 0.4), 0.13, 0.13,
			Structure.PLATING, GUN_STEEL * 0.8, 16)
	kit.tube(axis + Vector3(0, -0.02, 0.0), axis + Vector3(0, -0.02, -0.9), 0.09, 0.07,
			Structure.PLATING, GUN_STEEL * 1.2, 14)
	for side: float in [-1.0, 1.0]:
		var barrel := Vector3(side * mouth.x, axis.y, axis.z)
		kit.block(barrel + Vector3(0, -0.02, 0.35), Vector3(0.46, 0.42, 1.0), Structure.PLATING, paint,
				0.06)
		kit.tube(barrel + Vector3(0, 0, -0.1), barrel + Vector3(0, 0, -0.45), 0.24, 0.185,
				Structure.PLATING, GUN_STEEL, 18)
		kit.tube(barrel + Vector3(0, 0, -0.45), barrel + Vector3(0, 0, -0.52), 0.2, 0.2,
				Structure.PLATING, GUN_STEEL * 0.6, 18)
		for bolt in 4:
			kit.block(barrel + Vector3(side * 0.17, 0.2, 0.02 + bolt * 0.22), Vector3(0.05, 0.03, 0.05),
					Structure.PLATING, GUN_STEEL * 1.3)
		kit.block(barrel + Vector3(side * 0.46, -0.24, 0.4), Vector3(0.14, 0.7, 0.75), Structure.PLATING,
				paint * 0.85, 0.04)
		kit.tube(barrel + Vector3(side * 0.52, -0.12, 0.4), barrel + Vector3(side * 0.6, -0.12, 0.4),
				0.2, 0.2, Structure.PLATING, GUN_STEEL * 1.2, 16)
		kit.tube(barrel + Vector3(side * 0.3, -0.02, 0.9), barrel + Vector3(side * 0.34, -0.3, 2.2),
				0.05, 0.05, Structure.PLATING, GUN_STEEL * 0.55, 8)
	var holder := _made_of(kit)
	camera.add_child(holder)
	return holder


func _made_of(kit: Structure) -> MeshInstance3D:
	var instance := MeshInstance3D.new()
	instance.mesh = kit.mesh()
	instance.material_override = Structure.paint()
	return instance


## Our hull under the turret; at a berth its engines are out and its radiators folded.
func _place_own(combat: Node) -> void:
	var seen: bool = combat.at_turret and Hull.armed(combat.our_class)
	if seen and _own_of != combat.our_class:
		if _own != null:
			_own.queue_free()
		_own_of = combat.our_class
		_own = Hull.build(_own_of, OWN_LIVERY, hash(_own_of))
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
		_beside = Hull.build(beside, OWN_LIVERY, hash(beside))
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
		_hull = Hull.build(of, Color(0.62, 0.16, 0.12), hash(of))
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
