extends SubViewportContainer
## The windshield of the pilot view (specs/noyau/vue-pilote.md, section 3.5): a Godot 3D scene
## seen from the vessel, in the common plane, rolled so the central body stays below. One sphere per body
## around the central body of the vessel, in a scaled-down scene: see `SkyState.scene`.

const HdSurface := preload("res://pilot/hd_surface.gd")
const Repository := preload("res://scripts/repository.gd")
const GROUNDS := {
	"craters": preload("res://pilot/ground_craters.png"),
	"worn": preload("res://pilot/ground_worn.png"),
}
## Tiles of the widest grain of the ground to a radius of the body, under what its real map shows, or
## under what a generic surface does.
const WIDEST := 60.0
const WIDEST_GENERIC := 9.0
const GroundBase := preload("res://pilot/ground_base.gd")
const Rings := preload("res://pilot/rings.gd")
const SkyState := preload("res://pilot/sky_state.gd")
## Under this height, in radii, the ground of a body is drawn on a pane before the camera, exact,
## instead of the facets of its sphere.
const LOW := 0.08
## The nearest the camera sees, in the scene, and from near the ground: at least so many metres, and
## no more than so much of the scene.
const NEAR := 0.01
const NEAR_LOW_M := 3.0
const NEAR_LOW_MOST := 0.5
## No part of a base is higher, nor farther from its middle, in metres.
const BASE_HIGH_M := 250.0
const BASE_WIDE_M := 1800.0
## The time over which what the ground goes by is blurred, in seconds, and that over which the speed
## over it is averaged.
const BLURRED_S := 0.032
const SPEED_OVER_S := 0.3
## How far from the camera, in metres, all that stands on a base is nearer than: the ground and the
## haze over it are drawn behind.
const STANDING_M := 90000.0
## How far the base below is drawn from, in metres.
const BASE_SEEN_M := 60000.0
## The real time between two images past which the camera takes its aim at once.
const PAUSE_MS := 1000.0
## The body stays on the side it was below while the camera looks this near the line to its centre,
## as the sine of the angle.
const LEVEL := 0.05

var settings: Dictionary
var viewport := SubViewport.new()
var camera := Camera3D.new()
## Body label key to its sphere.
var spheres: Dictionary = {}
## Body label key to the material of its atmosphere, for the bodies `pilote.json` gives one.
var atmospheres: Dictionary = {}
## Body label key to its rings, for the bodies `data/rings.json` gives some.
var rings: Dictionary = {}
## The surfaces of the map (tools/system_map/textures.json), or empty without the file.
var surfaces: Dictionary = {}
## The high-definition surface of the body nearby.
var hd: HdSurface
## Body label key to its high-definition files (hd_surface.gd), for the spheres shown that have one.
var _hd_files: Dictionary = {}
## `data/rings.json`.
var _ringed: Dictionary = JSON.parse_string(
		FileAccess.get_file_as_string("res://data/rings.json"))
## Body label key to the light surface of its sphere.
var _light_surfaces: Dictionary = {}
## Body label key to the light slopes of its heights, for the spheres that have some.
var _light_slopes: Dictionary = {}
var _world := Node3D.new()
## The pane the ground is drawn on from near, and the body it shows, empty from afar.
var _pane := MeshInstance3D.new()
var low := ""
## The base the vessel leaves or reaches, on the ground below.
var base: GroundBase
## The base the ground is told from, where the vessel was from it, when, and its speed over the
## ground, in metres a real second.
var _over := ""
var _over_at := Vector2.ZERO
var _over_ms := 0
var _over_m_s := 0.0
var _light := DirectionalLight3D.new()
## The turn of the camera from the nose of the vessel, for a view from the turret.
var turn := Basis.IDENTITY
## The axes of the vessel in the scene.
var attitude := Basis.IDENTITY
var capture_enabled := false
var steering_decision: Dictionary = {}
## In-memory calibrator only; the game leaves this empty and follows its historical rules.
var calibration: Dictionary = {}
## Diagnostic only: the requested camera pose before the existing smoothing.
var capture_target_aim := Vector2.ZERO
var capture_target_basis := Basis.IDENTITY
var capture_target_roll_deg := 0.0
## The way the light of the Sun goes, in the frame of the vessel.
var sunlight := Vector3.FORWARD
## The aim the camera shows, turning towards that of the sky, and the real time it was shown at.
var _shown_aim := Vector2.ZERO
var _shown_ms := 0
## The rate it turns at, in degrees a second.
var _turn_rate := 0.0
## The roll shown about the aim, in degrees: 0 with the body on the right in the plane, 180 with it
## on the left; the rate it rolls at, and the roll wanted.
var _roll := 0.0
var _roll_rate := 0.0
var _level := 0.0
var _cuts := -1


func _init(display: Dictionary) -> void:
	settings = display
	var catalogue := Repository.root().path_join(str(settings.get("textures", "")))
	if FileAccess.file_exists(catalogue):
		surfaces = JSON.parse_string(FileAccess.get_file_as_string(catalogue))
	hd = HdSurface.new(settings.hd_surface)
	stretch = true
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	viewport.own_world_3d = true
	viewport.msaa_3d = Viewport.MSAA_4X
	add_child(viewport)
	viewport.add_child(_world)
	var environment := Environment.new()
	environment.background_mode = Environment.BG_SKY
	environment.sky = Sky.new()
	var stars := ShaderMaterial.new()
	stars.shader = preload("res://pilot/stars.gdshader")
	environment.sky.sky_material = stars
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.ambient_light_color = Color(str(settings.get("ambient_light", "#141419")))
	var world_environment := WorldEnvironment.new()
	world_environment.environment = environment
	_world.add_child(world_environment)
	_light.rotation = Vector3(-0.5, 0.8, 0.0)
	_world.add_child(_light)
	# The windshield is a wide band: a vertical angle would stretch its sides.
	camera.keep_aspect = Camera3D.KEEP_WIDTH
	camera.fov = float(settings.get("field_of_view", 80))
	camera.near = NEAR
	camera.far = float(settings.bounded_m) * 4.0
	_world.add_child(camera)
	var pane := QuadMesh.new()
	pane.size = Vector2.ONE * 8.0
	_pane.mesh = pane
	_pane.position.z = -1.0
	_pane.visible = false
	_pane.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	camera.add_child(_pane)
	base = GroundBase.new(settings.bases)
	_world.add_child(base)


## A point of the common plane in the scene: x along x, y away from the viewer, the normal up.
static func in_scene(point: Vector2) -> Vector3:
	return Vector3(point.x, 0.0, -point.y)


## The turn about the scene's up axis that puts the meridian of longitude 0 of the body at the
## plane angle `spin`. The centre of the map (u = 0.5) faces the plane angle of 90 degrees on the
## sphere unturned; it shows the longitude `centre_longitude_deg` of the surfaces (carte-textures.md).
func facing(key: String, spin: float) -> float:
	if is_nan(spin):
		return 0.0
	var centre := 0.0
	if not surfaces.is_empty():
		centre = float(surfaces.bodies.get(key.trim_prefix("body."), {}).get("centre_longitude_deg", 0.0))
	return spin - PI / 2.0 + deg_to_rad(centre)


## The turn of the globe of `key`, `placed` in the scene (sky_state.gd): its meridians by its rotation,
## then the lean that puts its bases on the common plane; a body with rings keeps its true pole,
## which no ground hides.
func globe(key: String, placed: Dictionary) -> Basis:
	var turned := Basis(Vector3.UP, facing(key, float(placed.spin)))
	if _ringed.bodies.has(key):
		var pole: Array = _ringed.bodies[key].pole
		return Rings.tilt(float(pole[0]), float(pole[1])) * turned
	return (placed.lean as Basis) * turned


## Places the camera and the spheres for the sky at `now_ms`; returns the scene placed.
func show_sky(sky: SkyState, now_ms: int) -> Dictionary:
	var scene := sky.scene(now_ms, float(settings.bounded_m), float(settings.eye_m))
	var seen := {}
	var distances := {}
	for placed: Dictionary in scene.bodies:
		var sphere: MeshInstance3D = spheres.get(placed.body)
		if sphere == null:
			sphere = _sphere(placed.body, float(sky.bodies[placed.body].radius_m))
			spheres[placed.body] = sphere
		sphere.position = in_scene(placed.offset)
		sphere.basis = globe(placed.body, placed).scaled(Vector3.ONE * float(placed.radius))
		seen[placed.body] = true
		distances[placed.body] = (placed.offset as Vector2).length() / float(placed.radius)
	for key: String in spheres.keys():
		if not seen.has(key):
			spheres[key].queue_free()
			spheres.erase(key)
			atmospheres.erase(key)
			rings.erase(key)
			_hd_files.erase(key)
			_light_surfaces.erase(key)
			_light_slopes.erase(key)
	if hd.follow(distances, _hd_files):
		_dress()
	if not (scene.light as Vector2).is_zero_approx():
		_light.look_at_from_position(Vector3.ZERO, in_scene(scene.light), Vector3.UP)
	for key: String in atmospheres.keys():
		var air: ShaderMaterial = atmospheres[key]
		air.set_shader_parameter("sunward", _light.global_basis.z)
	for key: String in spheres:
		var sunward: Vector3 = (spheres[key].basis.inverse() * _light.global_basis.z).normalized()
		spheres[key].mesh.material.set_shader_parameter("sunward", sunward)
		if rings.has(key):
			rings[key].light(sunward)
	var left: Dictionary = settings.get("camera_leave", {})
	var leaves := not left.is_empty() \
			and sky.leaving(sky.world_ms(now_ms), float(left.for_s) * 1000.0)
	if capture_enabled:
		capture_target_aim = scene.camera.aim
	_steer(scene.camera.aim, scene.down, float(now_ms - _shown_ms), sky.cuts != _cuts, leaves)
	if capture_enabled and not capture_target_aim.is_zero_approx():
		capture_target_roll_deg = _level
		capture_target_basis = Basis.looking_at(in_scene(capture_target_aim),
				upright(capture_target_aim, _level))
	_shown_ms = now_ms
	_cuts = sky.cuts
	scene.camera.aim = _shown_aim
	camera.look_at_from_position(Vector3.ZERO, in_scene(_shown_aim), upright(_shown_aim, _roll))
	attitude = camera.basis
	sunlight = attitude.inverse() * -_light.global_basis.z
	camera.basis = camera.basis * turn
	_show_ground(scene, sky.pilot.get("establishments", []), now_ms)
	return scene


## Read-only diagnostic access to the interpolated visual aim.
func capture_shown_aim() -> Vector2:
	return _shown_aim


## Draws the ground of the body below on the pane, when it is near, and the base that stands there, as
## `establishments` tells it.
func _show_ground(scene: Dictionary, establishments: Array, now_ms: int) -> void:
	var ground: Dictionary = scene.ground
	var near := not ground.is_empty() and spheres.has(ground.body) and not rings.has(ground.body) \
			and float(ground.height_m) < float(ground.radius_m) * LOW
	if low != "" and spheres.has(low):
		spheres[low].layers = 1
		spheres[low].mesh.material.set_shader_parameter("low", false)
	if atmospheres.has(low):
		atmospheres[low].set_shader_parameter("clear", 0.0)
	low = str(ground.body) if near else ""
	_pane.visible = near
	base.visible = false
	if not near:
		camera.near = NEAR
		_over_ms = 0
		return
	var placed: Dictionary = scene.bodies.filter(
			func(one: Dictionary) -> bool: return one.body == low)[0]
	var unit := float(placed.ratio)
	var up := in_scene(-(placed.offset as Vector2)).normalized()
	var east := Vector3.UP.cross(up).rotated(up, float(ground.turned))
	var land := Basis(east, up, east.cross(up))
	var sphere: MeshInstance3D = spheres[low]
	sphere.layers = 0
	var material: ShaderMaterial = sphere.mesh.material
	_pane.material_override = material
	material.set_shader_parameter("low", true)
	material.set_shader_parameter("to_land", land.inverse() * camera.basis)
	material.set_shader_parameter("to_body", sphere.basis.orthonormalized().inverse() * land)
	material.set_shader_parameter("height_m", float(ground.height_m))
	material.set_shader_parameter("radius_m", float(ground.radius_m))
	material.set_shader_parameter("from_base", ground.from_base)
	material.set_shader_parameter("whole", smoothstep(0.0, 0.3, float(ground.whole)))
	material.set_shader_parameter("behind", STANDING_M * 1.2 * unit)
	if atmospheres.has(low):
		atmospheres[low].set_shader_parameter("clear", STANDING_M * unit)
	material.set_shader_parameter("travelled", _speed_over(ground, now_ms) * BLURRED_S)
	var away := Vector3(-ground.from_base.x, 0.0, ground.from_base.y)
	camera.near = nearest(float(ground.height_m), away.length()) * unit
	camera.near = clampf(camera.near, NEAR * 0.001, NEAR_LOW_MOST)
	if str(ground.base).is_empty() or float(ground.whole) < 1.0 or away.length() > BASE_SEEN_M:
		base.leave()
		return
	var known: Dictionary = {}
	for one: Dictionary in establishments:
		if one.name == ground.base:
			known = one
	base.build(str(ground.base), low, known)
	base.stand(Transform3D(land, Vector3.ZERO) * on_ground(away, float(ground.radius_m),
			float(ground.height_m)).scaled(Vector3.ONE * unit), _light.global_basis.z)


## Under what distance, in metres, the camera at `height_m` over the ground and `away_m` from the
## middle of a base has nothing to see: the farther, the finer the order of what is far away.
static func nearest(height_m: float, away_m: float) -> float:
	var parts := maxf(height_m - BASE_HIGH_M, away_m - BASE_WIDE_M)
	return maxf(minf(height_m, parts) * 0.5, NEAR_LOW_M)


## The speed over the `ground` shown at `now_ms`, in metres a real second, averaged; 0 until known.
func _speed_over(ground: Dictionary, now_ms: int) -> float:
	var at: Vector2 = ground.from_base
	var elapsed := (now_ms - _over_ms) / 1000.0
	if _over_ms == 0 or elapsed < 0.0 or elapsed > PAUSE_MS / 1000.0:
		_over_m_s = 0.0
	elif elapsed > 0.0 and _over == str(ground.base):
		var speed := at.distance_to(_over_at) / elapsed
		_over_m_s = speed if _over_m_s == 0.0 \
				else lerpf(_over_m_s, speed, 1.0 - exp(-elapsed / SPEED_OVER_S))
	_over = str(ground.base)
	_over_at = at
	_over_ms = now_ms
	return _over_m_s


## Where the ground `away` metres from the vessel, on the horizontal, stands on a body of `radius_m`,
## for an eye at `height_m`, in the axes of the land under the vessel: farther, it dips and leans.
static func on_ground(away: Vector3, radius_m: float, height_m: float) -> Transform3D:
	var angle := away.length() / radius_m
	var towards := away.normalized()
	var turned := Basis.IDENTITY if towards.is_zero_approx() \
			else Basis(Vector3.UP.cross(towards), angle)
	return Transform3D(turned, towards * radius_m * sin(angle)
			+ Vector3.UP * (-2.0 * radius_m * pow(sin(angle / 2.0), 2.0) - height_m))


## Turns the aim shown towards `wanted` and rolls the vessel so the body at offset `down` stays
## below; at once with no rate, after a pause or when `cut`. A vessel that `leaves` its berth turns
## fast, before it has gone any way: it never backs out.
func _steer(wanted: Vector2, down: Vector2, elapsed_ms: float, cut: bool, leaves: bool) -> void:
	var aim_before := _shown_aim
	var roll_before := _roll
	var level_before := _level
	var turn_rate_before := _turn_rate
	var roll_rate_before := _roll_rate
	var rate := float(settings.get("camera_turn_deg_s", 0))
	var gain := float(settings.get("camera_gain_deg_s2", 0))
	if leaves:
		rate = float(settings.camera_leave.turn_deg_s)
		gain = float(settings.camera_leave.gain_deg_s2)
	if not calibration.is_empty():
		rate = float(calibration.get("turn_limit_deg_s", rate))
		gain = float(calibration.get("angular_gain_deg_s2", gain))
	var at_once := cut or rate <= 0.0 or elapsed_ms > PAUSE_MS or _shown_aim.is_zero_approx()
	if at_once:
		_shown_aim = wanted.normalized()
		_turn_rate = 0.0
	else:
		var left := rad_to_deg(_shown_aim.angle_to(wanted))
		var direction := int(calibration.get("turn_direction", 0))
		if direction > 0 and left < 0.0:
			left += 360.0
		elif direction < 0 and left > 0.0:
			left -= 360.0
		var turn := swung(left, _turn_rate, elapsed_ms, rate, gain)
		_shown_aim = _shown_aim.rotated(deg_to_rad(turn[0])).normalized()
		_turn_rate = turn[1]
	_level = level(_shown_aim, down, _level)
	if calibration.has("roll_target_deg"):
		_level = float(calibration.roll_target_deg)
	if at_once:
		_roll = _level
		_roll_rate = 0.0
	else:
		var roll := swung(_level - _roll, _roll_rate, elapsed_ms, rate, gain)
		_roll += roll[0]
		_roll_rate = roll[1]
	if capture_enabled:
		var rotation := rad_to_deg(aim_before.angle_to(_shown_aim)) if not aim_before.is_zero_approx() else 0.0
		var left := _shown_aim.normalized().cross(down)
		var threshold := down.length() * LEVEL
		var level_reason := "horizon_deadband_hold" if absf(left) <= threshold \
				else "body_on_left" if left > 0.0 else "body_on_right"
		var target_changed := _level != level_before
		var motion_significant := at_once or absf(rotation) >= 1.0 or absf(_roll - roll_before) >= 1.0
		steering_decision = {
			"origin": "Windshield._steer",
			"trigger": "cut" if cut else "pause" if elapsed_ms > PAUSE_MS else "departure" if leaves else "continuous",
			"significant_change": motion_significant or target_changed,
			"motion_significant": motion_significant,
			"roll_target_changed": target_changed,
			"roll_target_decision": {
				"origin": "Windshield.level", "reason": level_reason,
				"aim_used_xy": [_shown_aim.x, _shown_aim.y],
				"down_used_xy": [down.x, down.y],
				"cross_scene": left, "threshold_scene": threshold,
				"cross_over_down_length": left / down.length() if down.length() > 0.0 else null,
				"previous_target_deg": level_before, "selected_target_deg": _level,
			},
			"snap": at_once, "elapsed_real_ms": elapsed_ms,
			"target_xy": [wanted.x, wanted.y],
			"aim_before_xy": [aim_before.x, aim_before.y],
			"aim_after_xy": [_shown_aim.x, _shown_aim.y],
			"axis": "view_plane_normal", "rotation_deg": rotation,
			"turn_rate_before_deg_s": turn_rate_before,
			"turn_rate_after_deg_s": _turn_rate,
			"turn_limit_deg_s": rate, "angular_gain_deg_s2": gain,
			"down_xy": [down.x, down.y], "roll_target_deg": _level,
			"calibration": calibration.duplicate(true),
			"roll_before_deg": roll_before, "roll_after_deg": _roll,
			"roll_rate_before_deg_s": roll_rate_before,
			"roll_rate_after_deg_s": _roll_rate, "roll_axis": "camera_forward",
		}


## The roll, in degrees, that keeps the body at offset `down` below a camera looking along `aim`:
## 0 with the body on its right, 180 on its left, `kept` when it stands almost straight ahead or
## behind, so the vessel does not roll back and forth.
static func level(aim: Vector2, down: Vector2, kept: float) -> float:
	var left := aim.normalized().cross(down)
	if absf(left) <= down.length() * LEVEL:
		return kept
	return 180.0 if left > 0.0 else 0.0


## The up of the camera looking along `aim`, rolled by `roll` degrees from the left of the aim.
static func upright(aim: Vector2, roll: float) -> Vector3:
	return in_scene(aim.normalized().rotated(PI / 2.0)).rotated(in_scene(aim).normalized(),
			deg_to_rad(roll))


## The turn made in `elapsed_ms` real milliseconds with `left` degrees to go, from a turn at
## `rate` degrees a second, and the rate after it: at most `most`, gathered and lost at
## `gain` degrees a second squared, so the turn starts and settles without a jolt.
static func swung(left: float, rate: float, elapsed_ms: float, most: float,
		gain: float) -> Array[float]:
	var seconds := maxf(elapsed_ms, 0.0) / 1000.0
	if seconds == 0.0:
		return [0.0, rate]
	var wanted := signf(left) * minf(most, sqrt(gain * absf(left)))
	var reached := move_toward(rate, wanted, gain * seconds)
	var step := (rate + reached) / 2.0 * seconds
	if signf(step) == signf(left) and absf(step) >= absf(left):
		return [left, 0.0]
	return [step, reached]


func _sphere(key: String, radius_m: float) -> MeshInstance3D:
	var sphere := MeshInstance3D.new()
	var mesh := SphereMesh.new()
	mesh.radius = 1.0
	mesh.height = 2.0
	mesh.radial_segments = 256
	mesh.rings = 128
	var material := ShaderMaterial.new()
	material.shader = preload("res://pilot/ground.gdshader")
	material.set_shader_parameter("colour", Color(settings.colours.get(key, settings.neutral)))
	var ground: Dictionary = settings.grounds.get(key, settings.grounds[""])
	if not ground.is_empty():
		material.set_shader_parameter("detail", GROUNDS[ground.detail])
		material.set_shader_parameter("relief", float(ground.relief))
		var known: bool = surfaces.get("bodies", {}).has(key.trim_prefix("body."))
		material.set_shader_parameter("widest", WIDEST if known else WIDEST_GENERIC)
		material.set_shader_parameter("water", bool(ground.get("water", false)))
		material.set_shader_parameter("parcels", bool(ground.get("parcels", false)))
	material.set_shader_parameter("map_tint", Color(str(ground.get("tint", "#ffffff"))))
	material.set_shader_parameter("map_light", float(ground.get("bright", 1.0)))
	material.set_shader_parameter("map_hue", float(ground.get("hue", 1.0)))
	var surface := surface_of(key)
	if surface != null:
		material.set_shader_parameter("map", surface)
		material.set_shader_parameter("mapped", true)
		_light_surfaces[key] = surface
		var file := hd_file(key)
		if file != "":
			_hd_files[key] = PackedStringArray([file, hd_file(key, "relief")])
	var slopes := layer_of(key, "relief")
	if slopes != null:
		material.set_shader_parameter("slopes", slopes)
		material.set_shader_parameter("raised", float(ground.get("raised", 1.0)))
		_light_slopes[key] = slopes
	for layer: Array in [["clouds", "cloudy"], ["lights", "inhabited"]]:
		var over := layer_of(key, layer[0])
		if over != null:
			material.set_shader_parameter(layer[0], over)
			material.set_shader_parameter(layer[1], true)
	mesh.material = material
	sphere.mesh = mesh
	_world.add_child(sphere)
	var air: Dictionary = settings.get("atmospheres", {}).get(key, {})
	if not air.is_empty():
		sphere.add_child(_atmosphere(key, air))
	if _ringed.bodies.has(key):
		rings[key] = Rings.new(_ringed.bodies[key], _ringed.grain_km, radius_m,
				Color(str(settings.get("ambient_light", "#141419"))))
		material.next_pass = rings[key].shadow
		sphere.add_child(rings[key])
	return sphere


## Gives each sphere the surface held for it, and its slopes: the high-definition ones, or its
## light ones.
func _dress() -> void:
	for key: String in _light_surfaces:
		var material: ShaderMaterial = spheres[key].mesh.material
		material.set_shader_parameter("map", hd.texture if hd.key == key and hd.texture != null
				else _light_surfaces[key])
		if _light_slopes.has(key):
			material.set_shader_parameter("slopes", hd.slopes
					if hd.key == key and hd.slopes != null else _light_slopes[key])


## The atmosphere of a body, as `pilote.json` sets it: a shell `thickness_radii` above its surface,
## whose air and dust scatter the sunlight (atmosphere.gdshader).
func _atmosphere(key: String, air: Dictionary) -> MeshInstance3D:
	var shell := MeshInstance3D.new()
	var mesh := SphereMesh.new()
	mesh.radius = 1.0 + float(air.thickness_radii)
	mesh.height = mesh.radius * 2.0
	mesh.radial_segments = 128
	mesh.rings = 64
	var material := ShaderMaterial.new()
	material.shader = preload("res://pilot/atmosphere.gdshader")
	material.set_shader_parameter("colour", Color(str(air.colour)))
	material.set_shader_parameter("depth", float(air.depth))
	material.set_shader_parameter("dust_colour", Color(str(air.dust_colour)))
	material.set_shader_parameter("dust", float(air.dust))
	material.set_shader_parameter("forward_share", float(air.forward))
	material.set_shader_parameter("whitening", float(air.whitening))
	material.set_shader_parameter("strength", float(air.strength))
	material.set_shader_parameter("thickness", float(air.thickness_radii))
	mesh.material = material
	shell.mesh = mesh
	shell.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	atmospheres[key] = material
	return shell


## The surface of a body (specs/noyau/vue-pilote.md, 3.5, after specs/noyau/carte-textures.md):
## its real map when the catalogue of the map names one and the file is there; a generic surface
## of the family set in `pilote.json` when the catalogue names none; null, for a plain colour,
## when the named file is missing. The catalogue names a body by its identifier, the label key
## without its "body." prefix.
func surface_of(key: String) -> Texture2D:
	if surfaces.is_empty():
		return null
	var folder := Repository.root().path_join(str(settings.textures).get_base_dir())
	var entry: Dictionary = surfaces.bodies.get(key.trim_prefix("body."), {})
	var path := ""
	if not entry.is_empty():
		path = folder.path_join(surfaces.directory).path_join(entry.file)
	else:
		var generic: Dictionary = surfaces.generic
		var variant := absi(key.hash()) % int(generic.variants)
		path = folder.path_join(generic.directory).path_join(
				"%s_%d.png" % [settings.generic_family, variant])
	return _read(path)


## What the catalogue of the map lays over a body, "clouds", "lights" or the slopes of its "relief":
## null without it.
func layer_of(key: String, layer: String) -> Texture2D:
	if surfaces.is_empty():
		return null
	var entry: Dictionary = surfaces.bodies.get(key.trim_prefix("body."), {})
	if not entry.has(layer):
		return null
	return _read(Repository.root().path_join(str(settings.textures).get_base_dir()).path_join(
			surfaces.directory).path_join(entry[layer].file))


static func _read(path: String) -> Texture2D:
	var file := path.simplify_path()
	var image := Image.load_from_file(file) if FileAccess.file_exists(file) else null
	if image == null:
		return null
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)


## The high-definition file the catalogue of the map names for a body, or for a `layer` of it, empty
## without one.
func hd_file(key: String, layer := "") -> String:
	var entry: Dictionary = surfaces.bodies.get(key.trim_prefix("body."), {})
	if layer != "":
		entry = entry.get(layer, {})
	if not entry.has("hd"):
		return ""
	var path := Repository.root().path_join(str(settings.textures).get_base_dir()).path_join(
			surfaces.directory).path_join(entry.hd.file).simplify_path()
	return path if FileAccess.file_exists(path) else ""
