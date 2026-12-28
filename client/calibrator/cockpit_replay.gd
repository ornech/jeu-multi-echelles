extends "res://pilot/windshield.gd"
## Offline use of the game's sky renderer. Captures supply the recorded camera and body placement.

var last_index := -1
var source := ""
var replay_signature := ""
var rotation_catalogue := {}


func _init() -> void:
	super(JSON.parse_string(FileAccess.get_file_as_string("res://data/pilote.json")))
	var path := Repository.root().path_join("data/catalogue/corps.json")
	var catalogue: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if catalogue is Array:
		for body: Dictionary in catalogue:
			if body.get("rotation_par_jour") != null and body.get("rotation_initiale") != null:
				rotation_catalogue[str(body.designation)] = {"rotation_ndeg_per_day": body.rotation_par_jour, "rotation_initial_ndeg": body.rotation_initiale}


func present(state: RefCounted) -> void:
	var samples: Array = state.playback_samples()
	if samples.is_empty():
		source = "Calculer un vol ou importer une capture"
		hide()
		return
	show()
	var index: int = clampi(state.current_sample, 0, samples.size() - 1)
	var sample: Dictionary = samples[index]
	var diagnostic: Dictionary = state.current_diagnostic()
	var signature: String = str(state.capture_active) + str(state.data_revision)
	if signature == replay_signature and index == last_index:
		return
	replay_signature = signature
	var placed: Array = []
	var frame: Dictionary = state.visual_frame(index)
	if not frame.has("basis"):
		hide()
		source = "Orientation caméra absente"
		return
	var basis: Basis = frame.basis
	if state.capture_active:
		placed = sample.get("rendered_bodies", [])
		source = "Caméra capturée • placement des astres enregistré"
	else:
		var position := Vector2(float(sample.position_x_m), float(sample.position_y_m))
		var body: Variant = diagnostic.get("body")
		var down := Vector2.ZERO
		if body is Dictionary:
			var radius := float(body.radius_m)
			var radial := position - Vector2(float(body.center_x_m), float(body.center_y_m))
			if radial.length() < radius + float(settings.eye_m):
				radial = radial.normalized() * (radius + float(settings.eye_m))
			down = -radial
			var ratio := float(settings.bounded_m) / (radial.length() + float(settings.bounded_m))
			var offset := in_scene(down * ratio)
			placed.append({"body": body.designation, "scene_offset_xyz_m": [offset.x, offset.y, offset.z], "scene_radius_m": radius * ratio, "scale_ratio": ratio})
		source = "Caméra estimée • direction vitesse et cadrage du jeu"
	camera.basis = basis
	var seen := {}
	var scene_bodies: Array[Dictionary] = []
	var ground := {}
	var nearest := INF
	for item: Dictionary in placed:
		var key := str(item.body)
		var radius := float(item.scene_radius_m)
		if radius <= 0.0:
			continue
		var sphere: MeshInstance3D = spheres.get(key)
		if sphere == null:
			sphere = _sphere(key, radius / maxf(float(item.get("scale_ratio", 1.0)), 1.0e-12))
			spheres[key] = sphere
		var offset: Array = item.scene_offset_xyz_m
		sphere.position = Vector3(float(offset[0]), float(offset[1]), float(offset[2]))
		var time_ms := float(sample.get("simulation_ms", float(diagnostic.get("departure_ms", 0)) + state.elapsed_ms(sample)))
		var spin := SkyState.spin(rotation_catalogue.get(key, {}), time_ms)
		sphere.basis = globe(key, {"spin": spin, "lean": Basis.IDENTITY}).scaled(Vector3.ONE * radius)
		sphere.mesh.material.set_shader_parameter("sunward", (sphere.basis.inverse() * _light.global_basis.z).normalized())
		seen[key] = true
		var ratio := float(item.get("scale_ratio", 1.0))
		if ratio > 0.0:
			var planar := Vector2(float(offset[0]), -float(offset[2]))
			var physical_radius := radius / ratio
			var height := maxf((planar.length() - radius) / ratio, float(settings.eye_m))
			scene_bodies.append({"body": key, "offset": planar, "ratio": ratio})
			if height < nearest and planar.length() > 0.0:
				nearest = height
				ground = {"body": key, "height_m": height, "radius_m": physical_radius,
					"turned": 0.0, "from_base": Vector2(-planar.angle() * physical_radius, 0.0),
					"whole": 0.0, "base": ""}
	for key: String in spheres.keys():
		if not seen.has(key):
			spheres[key].visible = false
		else:
			spheres[key].visible = true
	_show_ground({"ground": ground, "bodies": scene_bodies}, [], int(state.elapsed_ms(sample) / 24.0))
	last_index = index
