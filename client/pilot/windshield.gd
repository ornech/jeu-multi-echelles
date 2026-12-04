extends SubViewportContainer
## The windshield of the pilot view (specs/noyau/vue-pilote.md, section 3.5): a Godot 3D scene
## seen from the vessel, in the common plane, the normal of the plane up. One sphere per body
## around the central body of the vessel, in a scaled-down scene: see `SkyState.scene`.

const SkyState := preload("res://pilot/sky_state.gd")

var settings: Dictionary
var viewport := SubViewport.new()
var camera := Camera3D.new()
## Body label key to its sphere.
var spheres: Dictionary = {}
var _world := Node3D.new()


func _init(display: Dictionary) -> void:
	settings = display
	stretch = true
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	viewport.own_world_3d = true
	add_child(viewport)
	viewport.add_child(_world)
	var environment := Environment.new()
	environment.background_mode = Environment.BG_SKY
	environment.sky = Sky.new()
	var stars := ShaderMaterial.new()
	stars.shader = preload("res://pilot/stars.gdshader")
	environment.sky.sky_material = stars
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.ambient_light_color = Color(0.08, 0.08, 0.1)
	var world_environment := WorldEnvironment.new()
	world_environment.environment = environment
	_world.add_child(world_environment)
	var light := DirectionalLight3D.new()
	light.rotation = Vector3(-0.5, 0.8, 0.0)
	_world.add_child(light)
	camera.fov = float(settings.get("field_of_view", 60))
	camera.near = 0.01
	camera.far = float(settings.bounded_m) * 4.0
	_world.add_child(camera)


## A point of the common plane in the scene: x along x, y away from the viewer, the normal up.
static func in_scene(point: Vector2) -> Vector3:
	return Vector3(point.x, 0.0, -point.y)


## Places the camera and the spheres for the sky at `now_ms`; returns the scene placed.
func show_sky(sky: SkyState, now_ms: int) -> Dictionary:
	var scene := sky.scene(now_ms, float(settings.bounded_m), float(settings.lowest))
	var seen := {}
	for placed: Dictionary in scene.bodies:
		var sphere: MeshInstance3D = spheres.get(placed.body)
		if sphere == null:
			sphere = _sphere(placed.body)
			spheres[placed.body] = sphere
		sphere.position = in_scene(placed.offset)
		sphere.scale = Vector3.ONE * float(placed.radius)
		seen[placed.body] = true
	for key: String in spheres.keys():
		if not seen.has(key):
			spheres[key].queue_free()
			spheres.erase(key)
	var aim: Vector2 = scene.camera.aim
	camera.look_at_from_position(Vector3.ZERO, in_scene(aim), Vector3.UP)
	return scene


func _sphere(key: String) -> MeshInstance3D:
	var sphere := MeshInstance3D.new()
	var mesh := SphereMesh.new()
	mesh.radius = 1.0
	mesh.height = 2.0
	mesh.radial_segments = 96
	mesh.rings = 48
	var material := StandardMaterial3D.new()
	material.albedo_color = Color(settings.colours.get(key, settings.neutral))
	mesh.material = material
	sphere.mesh = mesh
	_world.add_child(sphere)
	return sphere
