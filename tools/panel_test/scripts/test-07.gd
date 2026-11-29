extends Node3D
## Throwaway trial: three-quarter 3D inside of a vessel, assembled from the catalogue.
## No world rule is evaluated here and no world fact is produced.
## The assets are CC0 (Quaternius); this scene is a client-side study only.

const ShipDataScript := preload("res://scripts/ship_data.gd")
const CrewScript := preload("res://scripts/crew3d.gd")
const HudScript := preload("res://scripts/hud.gd")

const SCREEN := Color("#59d6e8")
const WARM := Color("#ffcf8a")
const DIM := Color("#7d8a96")

const CLASS_LABELS := {"light_freighter": "Cargo léger"}
const SYSTEM_LABELS := {
	"fusion_reactor": "Réacteur à fusion",
	"thruster": "Propulseur",
	"fuel_tank": "Réservoir",
	"generator": "Générateur",
	"radiator": "Radiateur",
	"recycler": "Recycleur",
	"antenna": "Antenne",
	"flight_computer": "Ordinateur de vol",
	"airlock_control": "Commande de sas",
}
const MODULE_LABELS := {"hold": "Soute", "infirmary": "Infirmerie"}

const ROOM_TINTS := {
	"bridge": Color(1.0, 1.0, 1.05),
	"quarters": Color(1.05, 0.98, 0.92),
	"mess": Color(1.06, 0.98, 0.9),
	"infirmary": Color(0.95, 1.02, 1.0),
	"security": Color(1.02, 0.97, 0.9),
	"life": Color(0.94, 1.0, 1.04),
	"recycler": Color(0.94, 1.03, 0.99),
	"corridor_fore": Color(1.0, 1.0, 1.0),
	"airlock": Color(1.04, 0.96, 0.88),
	"hold": Color(1.05, 1.0, 0.9),
	"reactor": Color(0.94, 1.02, 1.05),
	"tanks": Color(0.94, 0.99, 1.05),
	"corridor_aft": Color(1.0, 1.0, 1.0),
	"engine": Color(1.05, 0.96, 0.9),
}
const ROOM_LIGHTS := {
	"bridge": Color("#cfe9ff"),
	"quarters": Color("#ffd9a8"),
	"mess": Color("#ffd2a0"),
	"infirmary": Color("#d8fff2"),
	"security": Color("#ffd9a8"),
	"life": Color("#bfe6ff"),
	"recycler": Color("#c4ffe0"),
	"corridor_fore": Color("#dceaff"),
	"airlock": Color("#ffc27a"),
	"hold": Color("#ffd39a"),
	"reactor": Color("#9fe8ff"),
	"tanks": Color("#b8d8ff"),
	"corridor_aft": Color("#dceaff"),
	"engine": Color("#ffb27a"),
}

var data
var data_root := ""
var data_error := ""
var avatar
var npc
var camera: Camera3D
var hud
var mfd_layer: CanvasLayer
var mfd_root: Control
var mfd_vbox: VBoxContainer
var mfd_open := false
var near := -1
var interactables: Array = []
var rooms: Array = []
var walls: Array = []
var doors: Array = []
var elapsed := 0.0
var shot_path := ""
var shot_done := false
var spawn := Vector2(8.6, 9.0)
var open_at_start := ""
var clock0 := 22 * 3600 + 41 * 60
var room_name := ""
var room_detail := ""
var cam_zoom := 1.0
var demo := false
var demo_waypoints: Array = []
var demo_i := 0
var demo_done := false
var mfd_opened_at := -1.0
var demo_log_t := 0.0
var demo_start_at := 0.0
var phys_ticks := 0
var shot_at := 1.4
var frames_dir := ""
var frames_every := 0.1
var frame_t := 0.0
var frame_i := 0
var last_step := 0
var kit_cache := {}
var wall_by_body := {}
var step_player: AudioStreamPlayer
var beep_player: AudioStreamPlayer
var steps: Array = []
var core_light: OmniLight3D
var core_mesh: MeshInstance3D
var drone: Node3D
var drone_t := 0.0
var npc_route: Array = []
var npc_i := 0
var _mats := {}
var _screen_shader: Shader
var _screen_mats: Array = []
var rng := RandomNumberGenerator.new()
var verbose := false
var quick := false
var no_props := false
var no_post := false
var top_view := false
var _build_t0 := 0
var _last_frame_ms := 0


func _ready() -> void:
	_parse_args()
	if demo:
		demo_start_at = 1.0
		demo_waypoints = [Vector2(12.0, 9.0), Vector2(20.0, 9.0), Vector2(29.0, 9.0), Vector2(31.2, 9.0), Vector2(32.35, 8.55)]
		if (shot_path != "" or frames_dir != "") and shot_at <= 1.4:
			shot_at = 30.0
	get_window().size = Vector2i(960, 600) if frames_dir != "" else Vector2i(1280, 800)
	get_viewport().msaa_3d = Viewport.MSAA_4X
	get_viewport().screen_space_aa = Viewport.SCREEN_SPACE_AA_FXAA
	if frames_dir != "":
		Engine.max_physics_steps_per_frame = 240
		print("physics cap=", Engine.max_physics_steps_per_frame, " ticks=", Engine.physics_ticks_per_second, " max_fps=", Engine.max_fps)
	_setup_input()
	rng.seed = 20261129
	_build_t0 = Time.get_ticks_msec()
	data = ShipDataScript.new()
	data_error = data.load_files(data_root)
	if data_error != "":
		push_error(data_error)
	_make_screen_shader()
	_stage("environment") ; _build_environment()
	_stage("rooms") ; _build_rooms()
	_stage("layout") ; _build_layout()
	_stage("floors") ; _build_floors()
	_stage("ceilings") ; _build_ceilings()
	_stage("walls") ; _build_walls()
	_stage("doors") ; _build_doors()
	_stage("hull") ; _build_hull_extras()
	_stage("lights") ; _build_lights()
	_stage("props") ; if not no_props: _build_props()
	_stage("terminals") ; _build_terminals()
	_stage("screens") ; _build_screens()
	_stage("avatar") ; _build_avatar()
	_stage("npc") ; _build_npc()
	_stage("drone") ; _build_drone()
	_stage("camera") ; _build_camera()
	_stage("audio") ; _build_audio()
	_stage("hud") ; _build_hud()
	_stage("post") ; if not no_post: _build_post()
	_stage("mfd") ; _build_mfd()
	_stage("done")
	_update_room()
	if open_at_start != "":
		open_mfd(open_at_start)
	print("deck3d ready · systems=", data.systems.size(), " modules=", data.modules.size(), " error=", data_error)


func _stage(label: String) -> void:
	if verbose:
		print("stage ", label, " +", Time.get_ticks_msec() - _build_t0, " ms")


# ---------------------------------------------------------------- setup

func _parse_args() -> void:
	var project_root := ProjectSettings.globalize_path("res://").simplify_path()
	data_root = project_root.path_join("../..").simplify_path()
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		match args[i]:
			"--data":
				i += 1
				if i < args.size():
					data_root = args[i]
			"--shot":
				i += 1
				if i < args.size():
					shot_path = args[i]
			"--spawn":
				i += 1
				if i < args.size():
					var parts := String(args[i]).split(",")
					if parts.size() == 2:
						spawn = Vector2(float(parts[0]), float(parts[1]))
			"--open":
				i += 1
				if i < args.size():
					open_at_start = String(args[i])
			"--shot-at":
				i += 1
				if i < args.size():
					shot_at = float(args[i])
			"--frames":
				i += 1
				if i < args.size():
					frames_dir = String(args[i])
			"--frames-every":
				i += 1
				if i < args.size():
					frames_every = float(args[i])
			"--demo":
				demo = true
			"--verbose":
				verbose = true
			"--quick":
				quick = true
			"--no-props":
				no_props = true
			"--nopost":
				no_post = true
			"--top":
				top_view = true
		i += 1


func _setup_input() -> void:
	_action("move_left", [KEY_A, KEY_LEFT])
	_action("move_right", [KEY_D, KEY_RIGHT])
	_action("move_up", [KEY_W, KEY_UP])
	_action("move_down", [KEY_S, KEY_DOWN])
	_action("interact", [KEY_E])


func _action(action_name: String, keys: Array) -> void:
	if not InputMap.has_action(action_name):
		InputMap.add_action(action_name)
	for k in keys:
		var ev := InputEventKey.new()
		ev.physical_keycode = k
		InputMap.action_add_event(action_name, ev)


# ---------------------------------------------------------------- layout

func _build_rooms() -> void:
	var crew: Dictionary = data.class_data.get("informations", {}).get("equipage", {})
	var cmin := int(crew.get("minimum", 1))
	var cmax := int(crew.get("maximum", 1))
	rooms = [
		{"id": "bridge", "name": "PASSERELLE", "detail": "COMMANDE DU VAISSEAU", "rect": Rect2(2.5, 4.0, 7.5, 10.0)},
		{"id": "quarters", "name": "ÉQUIPAGE", "detail": "COUCHAGES · %d–%d" % [cmin, cmax], "rect": Rect2(10.5, 2.0, 7.5, 5.5)},
		{"id": "mess", "name": "MESS", "detail": "CUISINE · TABLE", "rect": Rect2(10.5, 10.5, 7.5, 5.5)},
		{"id": "infirmary", "name": "MÉDICAL", "detail": "INFIRMERIE · 2 POSTES", "rect": Rect2(18.5, 2.0, 6.5, 5.5)},
		{"id": "security", "name": "SÉCURITÉ", "detail": "ARMURERIE", "rect": Rect2(18.5, 10.5, 6.5, 5.5)},
		{"id": "life", "name": "SUPPORT VIE", "detail": "O2 · SCRUBBERS", "rect": Rect2(25.5, 2.0, 4.5, 5.5)},
		{"id": "recycler", "name": "RECYCLAGE", "detail": "EAU · FILTRES", "rect": Rect2(25.5, 10.5, 4.5, 5.5)},
		{"id": "corridor_fore", "name": "COURSIVE", "detail": "PONT PRINCIPAL", "rect": Rect2(10.0, 7.5, 20.5, 3.0)},
		{"id": "airlock", "name": "SAS", "detail": "ENTRÉE · SORTIE", "rect": Rect2(30.5, 12.5, 3.0, 3.5)},
		{"id": "hold", "name": "SOUTE", "detail": "CARGO · %d CAISSONS" % int(data.cabinets), "rect": Rect2(30.5, 2.0, 14.5, 14.0)},
		{"id": "reactor", "name": "RÉACTEUR", "detail": "PROPULSION · 1/1", "rect": Rect2(45.0, 2.0, 5.0, 5.5)},
		{"id": "tanks", "name": "RÉSERVOIRS", "detail": "PROPULSION · %d/2" % data.qty("fuel_tank"), "rect": Rect2(45.0, 10.5, 5.0, 5.5)},
		{"id": "corridor_aft", "name": "COURSIVE", "detail": "PONT PRINCIPAL", "rect": Rect2(45.0, 7.5, 5.5, 3.0)},
		{"id": "engine", "name": "MOTEURS", "detail": "PROPULSION · %d/4" % data.qty("thruster"), "rect": Rect2(50.5, 2.0, 7.5, 14.0)},
	]


func _build_layout() -> void:
	# hull perimeter
	_wall_v(2.5, 2.0, 4.0, 0.7, [], "hull")
	_wall_v(2.5, 4.0, 14.0, 0.7, [], "window")
	_wall_v(2.5, 14.0, 16.0, 0.7, [], "hull")
	_wall_v(58.0, 2.0, 16.0, 0.7, [], "hull")
	_wall_h(2.0, 2.5, 58.0, 0.7, [], "hull")
	_wall_h(16.0, 2.5, 58.0, 0.7, [], "hull")
	# bridge
	_wall_h(4.0, 2.5, 10.0, 0.3, [], "partition")
	_wall_h(14.0, 2.5, 10.0, 0.3, [], "partition")
	_wall_v(10.0, 4.0, 14.0, 0.3, [[8.4, 9.6]], "partition")
	_wall_v(10.5, 2.0, 7.5, 0.3, [], "partition")
	_wall_v(10.5, 10.5, 16.0, 0.3, [], "partition")
	# corridor fore
	_wall_h(7.5, 10.0, 30.5, 0.3, [[13.6, 14.8], [21.1, 22.3], [27.1, 28.3]], "partition")
	_wall_h(10.5, 10.0, 30.5, 0.3, [[13.6, 14.8], [21.1, 22.3], [27.1, 28.3]], "partition")
	# room partitions
	_wall_v(18.25, 2.0, 7.5, 0.3, [], "partition")
	_wall_v(25.25, 2.0, 7.5, 0.3, [], "partition")
	_wall_v(18.25, 10.5, 16.0, 0.3, [], "partition")
	_wall_v(25.25, 10.5, 16.0, 0.3, [], "partition")
	# hold
	_wall_v(30.5, 2.0, 16.0, 0.4, [[8.2, 9.8]], "partition")
	_wall_v(45.0, 2.0, 16.0, 0.4, [[8.2, 9.8]], "partition")
	# airlock
	_wall_v(33.5, 12.5, 16.0, 0.25, [[13.7, 14.9]], "partition")
	_wall_h(12.5, 30.5, 33.5, 0.25, [], "partition")
	# reactor and tanks
	_wall_h(7.5, 45.0, 50.5, 0.3, [[47.2, 48.4]], "partition")
	_wall_h(10.5, 45.0, 50.5, 0.3, [[47.2, 48.4]], "partition")
	_wall_v(50.5, 2.0, 16.0, 0.4, [[8.2, 9.8]], "partition")


func _wall_h(z: float, x0: float, x1: float, t: float, gaps: Array, kind: String) -> void:
	for span in _spans(x0, x1, gaps):
		walls.append({"rect": Rect2(float(span[0]), z - t * 0.5, float(span[1]) - float(span[0]), t), "horizontal": true, "kind": kind})
	for g in gaps:
		doors.append({"center": Vector2((float(g[0]) + float(g[1])) * 0.5, z), "width": float(g[1]) - float(g[0]), "horizontal": true, "open": 0.0, "target": 0.0})


func _wall_v(x: float, z0: float, z1: float, t: float, gaps: Array, kind: String) -> void:
	for span in _spans(z0, z1, gaps):
		walls.append({"rect": Rect2(x - t * 0.5, float(span[0]), t, float(span[1]) - float(span[0])), "horizontal": false, "kind": kind})
	for g in gaps:
		doors.append({"center": Vector2(x, (float(g[0]) + float(g[1])) * 0.5), "width": float(g[1]) - float(g[0]), "horizontal": false, "open": 0.0, "target": 0.0})


func _spans(a: float, b: float, gaps: Array) -> Array:
	var out: Array = []
	var cursor := a
	for g in gaps:
		if float(g[0]) > cursor:
			out.append([cursor, float(g[0])])
		cursor = maxf(cursor, float(g[1]))
	if cursor < b:
		out.append([cursor, b])
	return out


# ---------------------------------------------------------------- builders

func _build_environment() -> void:
	var world := WorldEnvironment.new()
	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	var sky := Sky.new()
	var sky_mat := ShaderMaterial.new()
	var sh := Shader.new()
	sh.code = """
shader_type sky;
float hash21(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}
void sky() {
	vec3 d = normalize(EYEDIR);
	vec3 col = vec3(0.004, 0.006, 0.012);
	vec2 uv = vec2(atan(d.z, d.x) * 40.0, asin(clamp(d.y, -1.0, 1.0)) * 40.0);
	vec2 id = floor(uv);
	vec2 f = fract(uv) - 0.5;
	float h = hash21(id);
	if (h > 0.985) {
		float b = smoothstep(0.32, 0.0, length(f)) * (h - 0.985) / 0.015;
		col += vec3(0.72, 0.82, 1.0) * b * 0.8;
	}
	float band = exp(-abs(d.y * 2.4)) * 0.5;
	col += vec3(0.035, 0.055, 0.095) * band;
	COLOR = col;
}
"""
	sky_mat.shader = sh
	sky.sky_material = sky_mat
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color("#3f4c59")
	env.ambient_light_energy = 0.75
	env.adjustment_enabled = true
	env.adjustment_brightness = 0.96
	env.adjustment_contrast = 1.06
	env.adjustment_saturation = 0.92
	env.glow_enabled = not quick
	env.glow_intensity = 0.55
	env.glow_bloom = 0.06
	env.glow_hdr_threshold = 1.0
	env.fog_enabled = true
	env.fog_light_color = Color("#0d1620")
	env.fog_light_energy = 0.8
	env.fog_density = 0.012
	env.fog_sky_affect = 0.0
	env.tonemap_mode = Environment.TONE_MAPPER_ACES
	world.environment = env
	add_child(world)

	# a planet far off the starboard side, lit by its own sun
	var planet := MeshInstance3D.new()
	var sphere := SphereMesh.new()
	sphere.radius = 46.0
	sphere.height = 92.0
	sphere.radial_segments = 48
	sphere.rings = 24
	planet.mesh = sphere
	var pm := StandardMaterial3D.new()
	pm.albedo_color = Color("#274b6e")
	pm.roughness = 0.95
	pm.metallic = 0.0
	pm.emission_enabled = true
	pm.emission = Color("#0a1524")
	pm.emission_energy_multiplier = 1.0
	planet.material_override = pm
	planet.position = Vector3(140, 26, -210)
	planet.layers = 2
	add_child(planet)

	var sun := DirectionalLight3D.new()
	sun.light_color = Color("#ffe6c8")
	sun.light_energy = 2.2
	sun.rotation_degrees = Vector3(-28, 62, 0)
	sun.light_cull_mask = 2
	add_child(sun)


func _build_floors() -> void:
	var base := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = Vector3(56.5, 0.6, 14.5)
	base.mesh = bm
	base.material_override = _mat(Color("#1b232b"), 0.75, 0.45)
	base.position = Vector3(30.5, -0.36, 9.0)
	add_child(base)
	var deck := StaticBody3D.new()
	deck.collision_layer = 1
	deck.collision_mask = 0
	var deck_shape := CollisionShape3D.new()
	var deck_box := BoxShape3D.new()
	deck_box.size = Vector3(56.0, 0.6, 14.4)
	deck_shape.shape = deck_box
	deck_shape.position = Vector3(30.5, -0.3, 9.0)
	deck.add_child(deck_shape)
	add_child(deck)
	for r in rooms:
		_floor_room(r)


func _floor_room(r: Dictionary) -> void:
	var rect: Rect2 = r["rect"]
	var base_tint: Color = ROOM_TINTS.get(r["id"], Color.WHITE)
	var tint := Color(base_tint.r * 0.85, base_tint.g * 0.85, base_tint.b * 0.85)
	var nx := maxi(1, int(rect.size.x / 2.0))
	var nz := maxi(1, int(rect.size.y / 2.0))
	var ox := (rect.size.x - nx * 2.0) * 0.5
	var oz := (rect.size.y - nz * 2.0) * 0.5
	for ix in nx:
		for iz in nz:
			var model := "FloorTile_Basic" if (ix + iz) % 2 == 0 else "FloorTile_Basic2"
			var c := Vector3(rect.position.x + ox + (ix + 0.5) * 2.0, -0.0465, rect.position.y + oz + (iz + 0.5) * 2.0)
			_kit_size(model, c, Vector3(2.0, 0.093, 2.0), 0.0, tint)


func _build_ceilings() -> void:
	for r in rooms:
		var rect: Rect2 = r["rect"]
		var nx := maxi(1, int(rect.size.x / 2.0))
		var nz := maxi(1, int(rect.size.y / 2.0))
		var ox := (rect.size.x - nx * 2.0) * 0.5
		var oz := (rect.size.y - nz * 2.0) * 0.5
		for ix in nx:
			for iz in nz:
				var model := "RoofTile_Empty"
				var k := (ix * 7 + iz * 3 + int(rect.position.x)) % 11
				if k == 0:
					model = "RoofTile_Vents"
				elif k == 3:
					model = "RoofTile_Pipes1"
				elif k == 5:
					model = "RoofTile_Plate"
				elif k == 8:
					model = "RoofTile_SmallVents"
				elif k == 10:
					model = "RoofTile_Details"
				var c := Vector3(rect.position.x + ox + (ix + 0.5) * 2.0, 2.6, rect.position.y + oz + (iz + 0.5) * 2.0)
				_kit_flip(model, c, Vector3(2.0, 0.09, 2.0), 0.0, Color("#c9c9c9"))


func _kit_flip(model: String, center: Vector3, size: Vector3, yaw := 0.0, tint := Color.WHITE) -> void:
	var pivot := Node3D.new()
	pivot.position = center
	pivot.rotation = Vector3(PI, 0.0, 0.0)
	add_child(pivot)
	var inst := _kit_size(model, Vector3.ZERO, size, yaw, tint)
	if inst == null:
		return
	var local := inst.position
	inst.reparent(pivot)
	inst.position = local


func _build_walls() -> void:
	for w in walls:
		var rect: Rect2 = w["rect"]
		var horizontal: bool = w["horizontal"]
		var kind: String = w["kind"]
		var body := StaticBody3D.new()
		body.collision_layer = 1
		body.collision_mask = 0
		var cs := CollisionShape3D.new()
		var shape := BoxShape3D.new()
		shape.size = Vector3(rect.size.x, 2.6, rect.size.y)
		cs.shape = shape
		cs.position = Vector3(rect.get_center().x, 1.3, rect.get_center().y)
		body.add_child(cs)
		add_child(body)
		var meshes: Array = []
		var length := rect.size.x if horizontal else rect.size.y
		var thick := rect.size.y if horizontal else rect.size.x
		var n := maxi(1, int(ceil(length / 3.6)))
		var seg := length / n
		var variants := ["Wall_1", "Wall_2", "Wall_3", "Wall_4", "Wall_5", "Wall_Empty"]
		if kind == "window":
			variants = ["Window_Wall_SideA", "Window_Wall_SideB", "ThreeWindows_Wall_SideA"]
		for i in n:
			var along := (i + 0.5) * seg
			var center := Vector3(rect.position.x + along, 1.3, rect.get_center().y)
			var yaw := 0.0
			if not horizontal:
				center = Vector3(rect.get_center().x, 1.3, rect.position.y + along)
				yaw = PI * 0.5
			var model: String = variants[i % variants.size()]
			if kind == "hull" and horizontal:
				yaw = 0.0 if rect.position.y < 9.0 else PI
			elif kind == "hull" and not horizontal:
				yaw = PI * 0.5 if rect.position.x < 30.0 else -PI * 0.5
			var size := Vector3(seg, 2.6, maxf(thick, 0.3))
			var inst := _kit_size(model, center, size, yaw)
			var inst_back := _kit_size(model, center, size, yaw + PI)
			if kind == "window":
				_glassify(inst)
				_glassify(inst_back)
			for part in [inst, inst_back]:
				if part != null:
					for m in _all_meshes(part):
						meshes.append(m)
		w["meshes"] = meshes
		w["transparency"] = 0.0
		wall_by_body[body] = w


func _build_doors() -> void:
	for d in doors:
		var center2: Vector2 = d["center"]
		var horizontal: bool = d["horizontal"]
		var width: float = d["width"]
		var center := Vector3(center2.x, 1.1, center2.y)
		var yaw := 0.0 if horizontal else PI * 0.5
		var slide := Vector3(0, 1, 0)
		var panel := _kit_size("Door_Single", center, Vector3(width * 0.96, 2.2, 0.16), yaw, Color(0.45, 0.5, 0.56))
		d["node"] = panel
		d["base"] = center
		d["slide"] = slide
		var frame_mat := _mat(Color("#2a333b"), 0.8, 0.4)
		var span := Vector3(0.14, 2.6, 0.62) if horizontal else Vector3(0.62, 2.6, 0.14)
		var offset := width * 0.5 + 0.02
		var off := Vector3(offset, 0, 0) if horizontal else Vector3(0, 0, offset)
		_frame_box(center + off + Vector3(0, 0.2, 0), span, frame_mat)
		_frame_box(center - off + Vector3(0, 0.2, 0), span, frame_mat)
		var lintel := Vector3(width + 0.3, 0.22, 0.62) if horizontal else Vector3(0.62, 0.22, width + 0.3)
		_frame_box(Vector3(center2.x, 2.48, center2.y), lintel, frame_mat)
		var light := MeshInstance3D.new()
		var lm := BoxMesh.new()
		lm.size = Vector3(0.12, 0.08, 0.12)
		light.mesh = lm
		light.material_override = _mat(Color("#ffb45a"), 0.2, 0.4, 2.5)
		light.position = Vector3(center2.x, 2.36, center2.y)
		add_child(light)
		d["light"] = light
		var audio := AudioStreamPlayer3D.new()
		audio.stream = load("res://audio/door.wav")
		audio.position = Vector3(center2.x, 1.2, center2.y)
		audio.unit_size = 3.0
		audio.max_distance = 14.0
		audio.volume_db = -6.0
		add_child(audio)
		d["audio"] = audio


func _frame_box(pos: Vector3, size: Vector3, mat: Material) -> void:
	var mi := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = size
	mi.mesh = bm
	mi.material_override = mat
	mi.position = pos
	add_child(mi)


func _glassify(node: Node) -> void:
	if node == null:
		return
	var glass := StandardMaterial3D.new()
	glass.resource_name = "void_glass"
	glass.albedo_color = Color(0.16, 0.28, 0.36, 0.16)
	glass.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	glass.metallic = 0.2
	glass.roughness = 0.06
	glass.emission_enabled = true
	glass.emission = Color(0.05, 0.09, 0.14)
	for m in _all_meshes(node):
		var mi: MeshInstance3D = m
		for i in mi.mesh.get_surface_count():
			var src: Material = mi.get_active_material(i)
			if src != null and src.resource_name.to_lower().contains("glass"):
				mi.set_surface_override_material(i, glass)


func _build_hull_extras() -> void:
	# radiators, running lights and nozzles make the hull read from above
	var rad_mat := _mat(Color("#232b33"), 0.8, 0.45)
	var edge_mat := _mat(Color("#ff8a4a"), 0.3, 0.4, 3.0)
	for k in 2:
		var x := 36.0 + k * 9.0
		var panel := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = Vector3(7.5, 0.12, 2.6)
		panel.mesh = bm
		panel.material_override = rad_mat
		panel.position = Vector3(x, 1.1, 17.9)
		add_child(panel)
		var edge := MeshInstance3D.new()
		var em := BoxMesh.new()
		em.size = Vector3(7.5, 0.06, 0.08)
		edge.mesh = em
		edge.material_override = edge_mat
		edge.position = Vector3(x, 1.18, 17.9)
		add_child(edge)
	for corner in [Vector3(2.5, 2.7, 2.0), Vector3(58.0, 2.7, 2.0), Vector3(2.5, 2.7, 16.0), Vector3(58.0, 2.7, 16.0)]:
		var dot := MeshInstance3D.new()
		var sm := SphereMesh.new()
		sm.radius = 0.09
		sm.height = 0.18
		dot.mesh = sm
		var col := Color("#ff5a4a") if corner.z < 9.0 else Color("#5aff8a")
		dot.material_override = _mat(col, 0.2, 0.3, 3.5)
		dot.position = corner
		add_child(dot)
	var thruster: int = data.qty("thruster")
	for i in thruster:
		var z := 5.0 + i * 8.0
		var nozzle := MeshInstance3D.new()
		var cm := CylinderMesh.new()
		cm.top_radius = 0.95
		cm.bottom_radius = 1.25
		cm.height = 1.6
		nozzle.mesh = cm
		nozzle.material_override = rad_mat
		nozzle.rotation = Vector3(0, 0, PI * 0.5)
		nozzle.position = Vector3(58.9, 1.5, z)
		add_child(nozzle)
		var glow := MeshInstance3D.new()
		var gm := CylinderMesh.new()
		gm.top_radius = 0.85
		gm.bottom_radius = 0.85
		gm.height = 0.05
		glow.mesh = gm
		glow.material_override = _mat(Color("#ff7a3a"), 0.2, 0.3, 4.0)
		glow.rotation = Vector3(0, 0, PI * 0.5)
		glow.position = Vector3(59.72, 1.5, z)
		add_child(glow)


func _build_lights() -> void:
	var fill := DirectionalLight3D.new()
	fill.rotation_degrees = Vector3(-58, 28, 0)
	fill.light_color = Color("#9fb4c8")
	fill.light_energy = 0.35
	fill.shadow_enabled = false
	add_child(fill)
	var shadow_budget := 0 if (quick or frames_dir != "") else 5
	for r in rooms:
		var rect: Rect2 = r["rect"]
		var id: String = r["id"]
		var color: Color = ROOM_LIGHTS.get(id, Color("#dceaff"))
		var shadow := shadow_budget > 0 and id in ["bridge", "corridor_fore", "hold", "reactor", "mess"]
		if shadow:
			shadow_budget -= 1
		var count := 1
		if rect.size.x + rect.size.y > 12.0:
			count = 2
		for i in count:
			var t := (i + 0.5) / count
			var p := Vector3(rect.position.x + rect.size.x * (t if rect.size.x > rect.size.y else 0.5), 2.15, rect.position.y + rect.size.y * (0.5 if rect.size.x > rect.size.y else t))
			var lamp := OmniLight3D.new()
			lamp.position = p
			lamp.light_color = color
			lamp.light_energy = 2.8
			lamp.omni_range = clampf(maxf(rect.size.x, rect.size.y) * 0.65 + 1.5, 4.5, 8.5)
			lamp.omni_attenuation = 1.5
			lamp.shadow_enabled = shadow
			add_child(lamp)
			var sconce := MeshInstance3D.new()
			var bm := BoxMesh.new()
			bm.size = Vector3(0.8, 0.06, 0.16)
			sconce.mesh = bm
			sconce.material_override = _mat(color, 0.2, 0.35, 2.0)
			sconce.position = p + Vector3(0, 0.32, 0)
			add_child(sconce)


func _build_props() -> void:
	_bridge_props()
	_quarters_props()
	_mess_props()
	_infirmary_props()
	_security_props()
	_life_props()
	_hold_props()
	_reactor_props()
	_tank_props()
	_engine_props()
	_corridor_props()


func _bridge_props() -> void:
	# holo table in the fore-port corner
	var ring := MeshInstance3D.new()
	var cm := CylinderMesh.new()
	cm.top_radius = 1.0
	cm.bottom_radius = 1.0
	cm.height = 0.06
	ring.mesh = cm
	ring.material_override = _mat(Color("#222c35"), 0.8, 0.35)
	ring.position = Vector3(5.0, 0.02, 5.2)
	add_child(ring)
	_kit_size("Props_Base", Vector3(5.0, 0.45, 5.2), Vector3(0.9, 0.9, 0.9), 0.0)
	var holo := MeshInstance3D.new()
	var hm := CylinderMesh.new()
	hm.top_radius = 0.42
	hm.bottom_radius = 0.42
	hm.height = 0.03
	holo.mesh = hm
	var holomat := StandardMaterial3D.new()
	holomat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	holomat.albedo_color = Color(0.35, 0.85, 0.95, 0.28)
	holomat.emission_enabled = true
	holomat.emission = Color("#59d6e8")
	holomat.emission_energy_multiplier = 1.1
	holomat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	holo.material_override = holomat
	holo.position = Vector3(5.0, 1.3, 5.2)
	add_child(holo)
	var holo_light := OmniLight3D.new()
	holo_light.position = Vector3(5.0, 1.5, 5.2)
	holo_light.light_color = Color("#59d6e8")
	holo_light.light_energy = 0.7
	holo_light.omni_range = 2.6
	add_child(holo_light)
	# pilot consoles and seats
	for z in [6.3, 11.7]:
		_kit_size("Props_Computer", Vector3(3.6, 0, z), Vector3.ZERO, -PI * 0.5, Color.WHITE, 0.85)
		_seat(Vector3(4.7, 0, z), PI)
	# conn console near the holo table
	_kit_size("Props_ComputerSmall", Vector3(8.4, 0, 6.8), Vector3.ZERO, PI * 0.5, Color.WHITE, 0.9)
	_seat(Vector3(8.9, 0, 7.8), -PI * 0.5)


func _quarters_props() -> void:
	for i in 2:
		var x := 12.2 + i * 2.5
		_bunk(Vector3(x, 0, 3.0))
	_kit_size("Props_Shelf", Vector3(17.4, 0, 5.6), Vector3.ZERO, -PI * 0.5, Color.WHITE, 0.9)
	_kit_size("Props_Chest", Vector3(11.4, 0, 6.6), Vector3.ZERO, 0.0, Color.WHITE, 0.9)
	var rug := MeshInstance3D.new()
	var rm := BoxMesh.new()
	rm.size = Vector3(2.8, 0.015, 1.8)
	rug.mesh = rm
	rug.material_override = _mat(Color("#3b4a5a"), 0.05, 0.95)
	rug.position = Vector3(14.5, 0.012, 5.4)
	add_child(rug)


func _mess_props() -> void:
	var table := MeshInstance3D.new()
	var tm := BoxMesh.new()
	tm.size = Vector3(2.6, 0.08, 0.95)
	table.mesh = tm
	table.material_override = _mat(Color("#4a3b2e"), 0.1, 0.7)
	table.position = Vector3(14.0, 0.76, 13.2)
	add_child(table)
	for dz in [-0.85, 0.85]:
		var bench := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = Vector3(2.4, 0.42, 0.35)
		bench.mesh = bm
		bench.material_override = _mat(Color("#333d46"), 0.4, 0.6)
		bench.position = Vector3(14.0, 0.21, 13.2 + dz)
		add_child(bench)
	_kit_size("Props_Shelf", Vector3(17.4, 0, 12.2), Vector3.ZERO, -PI * 0.5, Color.WHITE, 0.95)
	_kit_size("Props_ComputerSmall", Vector3(11.2, 0, 13.6), Vector3.ZERO, PI * 0.5, Color.WHITE, 0.85)
	var fridge := MeshInstance3D.new()
	var fm := BoxMesh.new()
	fm.size = Vector3(0.8, 1.9, 0.7)
	fridge.mesh = fm
	fridge.material_override = _mat(Color("#8b959c"), 0.6, 0.35)
	fridge.position = Vector3(17.2, 0.95, 14.9)
	add_child(fridge)


func _infirmary_props() -> void:
	if _module("infirmary").is_empty():
		_free_place(Vector3(21.5, 0.05, 4.5), "PLACE LIBRE")
		return
	_kit_size("Props_Pod", Vector3(20.6, 0, 3.0), Vector3.ZERO, 0.0, Color.WHITE, 0.78)
	_kit_size("Props_Pod", Vector3(23.4, 0, 3.0), Vector3.ZERO, 0.0, Color.WHITE, 0.78)
	_kit_size("Props_Shelf", Vector3(24.6, 0, 5.4), Vector3.ZERO, -PI * 0.5, Color.WHITE, 0.85)
	_kit_size("Props_ComputerSmall", Vector3(19.4, 0, 6.9), Vector3.ZERO, 0.0, Color.WHITE, 0.95)


func _security_props() -> void:
	_kit_size("Props_Shelf", Vector3(19.6, 0, 15.2), Vector3.ZERO, PI, Color.WHITE, 1.0)
	_kit_size("Props_Shelf", Vector3(22.0, 0, 15.2), Vector3.ZERO, PI, Color.WHITE, 1.0)
	_kit_size("Props_Chest", Vector3(24.2, 0, 13.0), Vector3.ZERO, 0.0, Color.WHITE, 0.9)
	_kit_size("Props_Crate", Vector3(20.0, 0, 12.0), Vector3.ZERO, 0.0, Color.WHITE, 1.0)


func _life_props() -> void:
	for i in 3:
		_kit_size("Props_Vessel_Tall", Vector3(26.6 + i * 1.3, 0, 3.6), Vector3.ZERO, 0.0, Color.WHITE, 1.15)
	_kit_size("Props_ComputerSmall", Vector3(29.0, 0, 6.8), Vector3.ZERO, -PI * 0.5, Color.WHITE, 0.85)
	_kit_size("Pipes", Vector3(27.5, 0, 6.4), Vector3.ZERO, 0.0, Color.WHITE, 1.0)
	_vent(Vector3(26.2, 2.35, 7.4), 0.0)
	_vent(Vector3(29.2, 2.35, 2.05), PI)


func _hold_props() -> void:
	if _module("hold").is_empty():
		_free_place(Vector3(37.0, 0.05, 6.0), "PLACE LIBRE")
	else:
		var cells := [Vector3(35.0, 0, 5.0), Vector3(37.4, 0, 5.0), Vector3(39.8, 0, 5.0), Vector3(42.2, 0, 5.0)]
		for i in int(data.cabinets):
			var p: Vector3 = cells[i % cells.size()]
			_kit_size("Props_ContainerFull", p, Vector3.ZERO, 0.0, Color.WHITE, 1.0)
			if i % 2 == 0:
				_kit_size("Props_Crate", p + Vector3(0.9, 0, 0.9), Vector3.ZERO, PI * 0.5, Color.WHITE, 1.0)
		for i in 4:
			var p := Vector3(35.2 + i * 2.5, 0, 13.2)
			_kit_size("Props_Crate", p, Vector3.ZERO, 0.0, Color.WHITE, 1.0)
			if i % 2 == 0:
				_kit_size("Props_CrateLong", p + Vector3(0, 0, -1.1), Vector3.ZERO, 0.0, Color.WHITE, 1.0)
	for z in [3.0, 9.0, 15.0]:
		_kit_size("Column_1", Vector3(44.0, 0, z), Vector3.ZERO, 0.0, Color.WHITE, 1.0)


func _reactor_props() -> void:
	var core := MeshInstance3D.new()
	var cm := CylinderMesh.new()
	cm.top_radius = 0.75
	cm.bottom_radius = 0.9
	cm.height = 2.2
	core.mesh = cm
	core.material_override = _mat(Color("#7fe8ff"), 0.2, 0.25, 2.4)
	core.position = Vector3(47.6, 1.1, 4.3)
	add_child(core)
	core_mesh = core
	core_light = OmniLight3D.new()
	core_light.light_color = Color("#7fe8ff")
	core_light.light_energy = 2.2
	core_light.omni_range = 6.0
	core_light.position = Vector3(47.6, 1.6, 4.3)
	add_child(core_light)
	for i in 3:
		_kit_size("Props_Vessel_Tall", Vector3(45.8 + i * 0.9, 0, 5.8), Vector3.ZERO, 0.0, Color.WHITE, 1.0)
	_kit_size("Pipes", Vector3(47.6, 0, 2.6), Vector3.ZERO, 0.0, Color.WHITE, 1.0)
	_vent(Vector3(46.0, 2.35, 7.4), 0.0)
	_vent(Vector3(49.6, 2.35, 2.05), PI)


func _tank_props() -> void:
	var qty: int = data.qty("fuel_tank")
	for i in qty:
		_kit_size("Props_Vessel_Tall", Vector3(47.4, 0, 11.8 + i * 1.6), Vector3.ZERO, 0.0, Color.WHITE, 2.4)
	for i in 2 - qty:
		_free_place(Vector3(47.4, 0.05, 14.4 + i * 1.2), "LIBRE")
	_kit_size("Pipes", Vector3(47.4, 0, 15.4), Vector3.ZERO, 0.0, Color.WHITE, 1.0)


func _engine_props() -> void:
	var qty: int = data.qty("thruster")
	for i in qty:
		var z := 5.0 + i * 8.0
		var body := MeshInstance3D.new()
		var cm := CylinderMesh.new()
		cm.top_radius = 1.0
		cm.bottom_radius = 1.0
		cm.height = 4.2
		body.mesh = cm
		body.material_override = _mat(Color("#3a444d"), 0.85, 0.35)
		body.rotation = Vector3(0, 0, PI * 0.5)
		body.position = Vector3(53.0, 1.3, z)
		add_child(body)
		var cap := MeshInstance3D.new()
		var gm := CylinderMesh.new()
		gm.top_radius = 0.8
		gm.bottom_radius = 0.8
		gm.height = 0.06
		cap.mesh = gm
		cap.material_override = _mat(Color("#ff8a4a"), 0.2, 0.3, 3.5)
		cap.rotation = Vector3(0, 0, PI * 0.5)
		cap.position = Vector3(55.15, 1.3, z)
		add_child(cap)
	for i in 4 - qty:
		_free_place(Vector3(54.0, 0.05, 7.0 + i * 2.6), "LIBRE")
	_kit_size("Props_ComputerSmall", Vector3(56.8, 0, 15.0), Vector3.ZERO, PI * 0.5, Color.WHITE, 0.9)
	_kit_size("Pipes", Vector3(54.0, 0, 3.0), Vector3.ZERO, 0.0, Color.WHITE, 1.2)


func _corridor_props() -> void:
	for x in [13.0, 20.0, 26.0]:
		_vent(Vector3(x, 2.35, 7.55), 0.0)
		_vent(Vector3(x + 2.0, 2.35, 10.45), PI)
	_kit_size("Pipes", Vector3(20.0, 2.25, 7.62), Vector3.ZERO, 0.0, Color.WHITE, 1.0)
	_kit_size("Pipes", Vector3(20.0, 2.25, 10.38), Vector3.ZERO, PI, Color.WHITE, 1.0)
	_kit_size("Props_Crate", Vector3(28.0, 0, 9.9), Vector3.ZERO, 0.0, Color.WHITE, 0.9)
	_kit_size("Props_CrateLong", Vector3(29.4, 0, 9.95), Vector3.ZERO, 0.0, Color.WHITE, 0.8)


func _build_terminals() -> void:
	interactables = []
	interactables.append({"kind": "data", "pos": Vector2(7.4, 10.0), "radius": 2.0, "prompt": "OUVRIR LE MFD · DATA"})
	if not _module("hold").is_empty():
		interactables.append({"kind": "hold", "pos": Vector2(32.35, 6.97), "radius": 1.9, "prompt": "OUVRIR LE MFD · SOUTE"})
	if not _module("infirmary").is_empty():
		interactables.append({"kind": "infirmary", "pos": Vector2(19.4, 6.9), "radius": 1.9, "prompt": "OUVRIR LE MFD · MÉDICAL"})
	for it in interactables:
		_terminal_visual(it)
	_ship_screen(Vector3(7.4, 1.55, 9.94), Vector2(0.55, 0.4), PI, Color("#59d6e8"))


func _terminal_visual(it: Dictionary) -> void:
	var pos: Vector2 = it["pos"]
	var kind: String = it["kind"]
	var yaw := PI if kind == "data" else 0.0
	var ring := MeshInstance3D.new()
	var tm := TorusMesh.new()
	tm.inner_radius = 0.5
	tm.outer_radius = 0.54
	ring.mesh = tm
	var ring_mat := StandardMaterial3D.new()
	ring_mat.albedo_color = Color("#2c6a74")
	ring_mat.emission_enabled = true
	ring_mat.emission = Color("#59d6e8")
	ring_mat.emission_energy_multiplier = 0.55
	ring.material_override = ring_mat
	ring.position = Vector3(pos.x, 0.04, pos.y)
	add_child(ring)
	_kit_size("Props_ComputerSmall", Vector3(pos.x, 0, pos.y), Vector3.ZERO, yaw, Color.WHITE, 0.95)


func _build_screens() -> void:
	_ship_screen(Vector3(4.2, 1.65, 4.06), Vector2(1.5, 0.85), 0.0, Color("#59d6e8"))
	_ship_screen(Vector3(23.0, 1.7, 7.56), Vector2(1.7, 0.95), 0.0, Color("#7fe8ff"))
	_ship_screen(Vector3(44.94, 1.7, 12.0), Vector2(1.4, 0.8), -PI * 0.5, Color("#ffd39a"))


func _ship_screen(pos: Vector3, size: Vector2, yaw: float, tint: Color) -> void:
	var back := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = Vector3(size.x + 0.1, size.y + 0.1, 0.06)
	back.mesh = bm
	back.material_override = _mat(Color("#0b1116"), 0.7, 0.4)
	back.position = pos
	back.rotation.y = yaw
	add_child(back)
	var quad := MeshInstance3D.new()
	var qm := QuadMesh.new()
	qm.size = Vector2(size.x, size.y)
	quad.mesh = qm
	var mat := ShaderMaterial.new()
	mat.shader = _screen_shader
	mat.set_shader_parameter("tint", tint)
	quad.material_override = mat
	quad.position = pos + Vector3(0, 0, 0.04).rotated(Vector3.UP, yaw)
	quad.rotation.y = yaw
	add_child(quad)
	_screen_mats.append(mat)


func _make_screen_shader() -> void:
	_screen_shader = Shader.new()
	_screen_shader.code = """
shader_type spatial;
render_mode unshaded, cull_disabled;
uniform vec3 tint = vec3(0.35, 0.85, 0.95);
float hash21(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}
void fragment() {
	vec2 uv = UV;
	float scan = 0.55 + 0.45 * sin((uv.y + TIME * 0.18) * 210.0);
	float bar = step(0.86, fract(uv.x * 3.0 - TIME * 0.08)) * step(0.5, uv.y) * step(uv.y, 0.9);
	float grid = step(0.975, fract(uv.x * 9.0)) + step(0.975, fract(uv.y * 9.0));
	float blip = step(0.995, hash21(floor(vec2(uv.x * 24.0 + floor(TIME), uv.y * 12.0))));
	vec3 col = tint * (0.12 + 0.28 * scan + 0.55 * bar + 0.18 * grid + 0.8 * blip);
	ALBEDO = col;
	EMISSION = col * 2.4;
}
"""


func _build_avatar() -> void:
	avatar = CrewScript.new()
	avatar.position = Vector3(spawn.x, 0.02, spawn.y)
	avatar.facing = 0.0
	add_child(avatar)


func _build_npc() -> void:
	npc = CrewScript.new()
	npc.suit_color = Color("#8d7a63")
	npc.dark_color = Color("#4a4238")
	npc.accent_color = Color("#59d6e8")
	npc.speed_mps = 1.15
	npc.input_enabled = false
	npc.position = Vector3(14.3, 0.02, 6.2)
	add_child(npc)
	npc.facing = -PI * 0.5
	npc_route = [Vector2(14.3, 5.6), Vector2(14.3, 9.0), Vector2(14.3, 12.6), Vector2(16.2, 12.6), Vector2(16.2, 9.0), Vector2(14.2, 9.0), Vector2(14.2, 5.6)]


func _build_drone() -> void:
	drone = Node3D.new()
	drone.position = Vector3(18.0, 2.28, 9.3)
	add_child(drone)
	var core := MeshInstance3D.new()
	var sm := SphereMesh.new()
	sm.radius = 0.16
	sm.height = 0.28
	core.mesh = sm
	core.material_override = _mat(Color("#39444d"), 0.8, 0.3)
	drone.add_child(core)
	var ring := MeshInstance3D.new()
	var tm := TorusMesh.new()
	tm.inner_radius = 0.24
	tm.outer_radius = 0.28
	ring.mesh = tm
	ring.material_override = _mat(Color("#59d6e8"), 0.1, 0.3, 2.0)
	ring.rotation = Vector3(PI * 0.5, 0, 0)
	drone.add_child(ring)
	var eye := MeshInstance3D.new()
	var em := SphereMesh.new()
	em.radius = 0.045
	em.height = 0.09
	eye.mesh = em
	eye.material_override = _mat(Color("#9ff4ff"), 0.0, 0.2, 4.0)
	eye.position = Vector3(0.14, 0, 0)
	drone.add_child(eye)
	var lamp := OmniLight3D.new()
	lamp.light_color = Color("#7fe8ff")
	lamp.light_energy = 0.7
	lamp.omni_range = 3.2
	drone.add_child(lamp)


func _build_camera() -> void:
	camera = Camera3D.new()
	camera.fov = 52.0
	camera.near = 0.08
	camera.far = 600.0
	camera.position = avatar.position + Vector3(-4.2, 2.2, 0.0)
	if top_view:
		camera.position = Vector3(30.5, 36.0, 9.0)
	add_child(camera)
	camera.make_current()
	camera.look_at(Vector3(30.5, 0.0, 9.0) if top_view else avatar.position + Vector3(0, 1.1, 0))


func _build_audio() -> void:
	steps = [load("res://audio/step-a.wav"), load("res://audio/step-b.wav"), load("res://audio/step-c.wav")]
	step_player = AudioStreamPlayer.new()
	step_player.volume_db = -9.0
	add_child(step_player)
	beep_player = AudioStreamPlayer.new()
	beep_player.stream = load("res://audio/beep.wav")
	beep_player.volume_db = -10.0
	add_child(beep_player)

	var ambient := AudioStreamPlayer.new()
	ambient.stream = _loop_stream(load("res://audio/hum.wav"))
	ambient.volume_db = -27.0
	ambient.pitch_scale = 0.62
	add_child(ambient)
	ambient.play()

	var reactor := AudioStreamPlayer3D.new()
	reactor.stream = _loop_stream(load("res://audio/hum.wav"))
	reactor.position = Vector3(47.6, 1.5, 4.3)
	reactor.unit_size = 4.5
	reactor.max_distance = 30.0
	reactor.volume_db = -5.0
	add_child(reactor)
	reactor.play()

	var engine := AudioStreamPlayer3D.new()
	engine.stream = _loop_stream(load("res://audio/hum.wav"))
	engine.position = Vector3(54.0, 1.5, 9.0)
	engine.unit_size = 6.0
	engine.max_distance = 32.0
	engine.volume_db = -9.0
	engine.pitch_scale = 0.82
	add_child(engine)
	engine.play()


func _loop_stream(s: AudioStream) -> AudioStream:
	var w := s.duplicate() as AudioStreamWAV
	if w != null:
		w.loop_mode = AudioStreamWAV.LOOP_FORWARD
		w.loop_begin = 0
		w.loop_end = int(w.get_length() * w.mix_rate)
		return w
	return s


func _build_hud() -> void:
	var layer := CanvasLayer.new()
	layer.layer = 10
	add_child(layer)
	hud = HudScript.new()
	layer.add_child(hud)
	hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


# ---------------------------------------------------------------- frame loop

func _physics_process(_delta: float) -> void:
	phys_ticks += 1
	if demo and phys_ticks / 60.0 >= demo_start_at:
		_run_demo()


func _process(delta: float) -> void:
	elapsed += delta
	if avatar == null:
		return
	if demo:
		if verbose and elapsed - demo_log_t >= 1.0:
			demo_log_t = elapsed
			print("demo t=%.1f sim=%.1f i=%d pos=%s near=%d" % [elapsed, phys_ticks / 60.0, demo_i, str(avatar.position), near])
	_update_room()
	_update_near()
	_update_doors(delta)
	_update_camera(delta)
	_update_occlusion(delta)
	_update_life(delta)
	if hud != null:
		hud.room = room_name
		hud.detail = room_detail
		hud.prompt = _prompt_text()
		hud.time_text = _clock_text()
		hud.queue_redraw()
	if frames_dir != "" and elapsed >= frame_t:
		frame_t += frames_every
		var fimg := get_viewport().get_texture().get_image()
		var fpath := frames_dir.path_join("frame_%04d.png" % frame_i)
		fimg.save_png(fpath)
		frame_i += 1
	var shot_ready := elapsed >= shot_at
	if demo and mfd_opened_at >= 0.0 and elapsed >= mfd_opened_at + 0.8:
		shot_ready = true
	if shot_path != "" and not shot_done and shot_ready:
		shot_done = true
		var img := get_viewport().get_texture().get_image()
		var err := img.save_png(shot_path)
		print("capture ", shot_path, " err=", err, " room=", room_name, " near=", near, " demo=", demo_i, " pos=", avatar.position, " cam=", camera.global_position, " elapsed=", elapsed, " frames=", Engine.get_frames_drawn(), " wall_ms=", Time.get_ticks_msec() - _build_t0)
		get_tree().quit()
	elif frames_dir != "" and not shot_done and (elapsed >= shot_at or (demo and mfd_opened_at >= 0.0 and elapsed >= mfd_opened_at + 1.6)):
		shot_done = true
		print("frames ", frame_i, " into ", frames_dir, " room=", room_name)
		get_tree().quit()


func _run_demo() -> void:
	for a in ["move_left", "move_right", "move_up", "move_down"]:
		Input.action_release(a)
	if demo_i >= demo_waypoints.size():
		if not demo_done:
			demo_done = true
			if near >= 0:
				open_mfd(String(interactables[near]["kind"]))
				mfd_opened_at = elapsed
		return
	var target: Vector2 = demo_waypoints[demo_i]
	var dv: Vector2 = target - Vector2(avatar.position.x, avatar.position.z)
	if dv.length() < 0.35:
		demo_i += 1
		return
	if absf(dv.x) > 0.12:
		Input.action_press("move_up" if dv.x > 0.0 else "move_down")
	if absf(dv.y) > 0.12:
		Input.action_press("move_right" if dv.y > 0.0 else "move_left")


func _update_room() -> void:
	var p := Vector2(avatar.position.x, avatar.position.z)
	for r in rooms:
		var rect: Rect2 = r["rect"]
		if rect.has_point(p):
			room_name = String(r["name"])
			room_detail = String(r["detail"])
			return
	room_name = "HORS PONT"
	room_detail = ""


func _update_near() -> void:
	near = -1
	if mfd_open:
		return
	var p := Vector2(avatar.position.x, avatar.position.z)
	var best := INF
	for i in interactables.size():
		var it: Dictionary = interactables[i]
		var d: float = p.distance_to(it["pos"])
		if d <= float(it["radius"]) and d < best:
			best = d
			near = i


func _update_doors(delta: float) -> void:
	var pp := Vector2(avatar.position.x, avatar.position.z)
	var np := Vector2(npc.position.x, npc.position.z) if npc != null else Vector2(999, 999)
	for d in doors:
		var c: Vector2 = d["center"]
		var dist: float = minf(pp.distance_to(c), np.distance_to(c))
		d["target"] = 1.0 if dist < 9.0 else 0.0
		var o: float = d["open"]
		var no := move_toward(o, float(d["target"]), delta * 3.5)
		d["open"] = no
		if no > 0.05 and o <= 0.05 and d.has("audio"):
			d["audio"].play()
		var panel: Node3D = d.get("node")
		if panel != null:
			var s: Vector3 = d["slide"]
			panel.position = d["base"] + s * 2.35 * no
		var light: MeshInstance3D = d.get("light")
		if light != null:
			var mat: StandardMaterial3D = light.material_override
			mat.emission = Color("#5affa0") if no > 0.6 else Color("#ffb45a")
			mat.albedo_color = mat.emission


func _update_camera(delta: float) -> void:
	if top_view:
		return
	var look := Vector3.ZERO
	if avatar.moving:
		look = Vector3(cos(avatar.facing), 0, -sin(avatar.facing)) * 0.8
	var base: Vector3 = avatar.position + look + Vector3(-4.2 * cam_zoom, 2.2, 0.0)
	var chest: Vector3 = avatar.global_position + Vector3(0, 1.5, 0)
	var q := PhysicsRayQueryParameters3D.create(chest, base)
	q.exclude = [avatar.get_rid()]
	q.collision_mask = 1
	var hit := get_world_3d().direct_space_state.intersect_ray(q)
	if not hit.is_empty():
		var hp: Vector3 = hit["position"]
		base = hp + (chest - base).normalized() * 0.28
	var k := 1.0 - exp(-delta * 5.0)
	camera.position = camera.position.lerp(base, k)
	camera.look_at(avatar.position + Vector3(0, 1.1, 0) + look)


func _update_occlusion(delta: float) -> void:
	var hits := {}
	var from := camera.global_position
	for h in [0.45, 1.05, 1.7]:
		var q := PhysicsRayQueryParameters3D.create(from, avatar.global_position + Vector3(0, float(h), 0))
		q.exclude = [avatar.get_rid()]
		var res := get_world_3d().direct_space_state.intersect_ray(q)
		if res.is_empty():
			continue
		var col = res.get("collider")
		if wall_by_body.has(col):
			hits[wall_by_body[col]] = true
	for w in walls:
		var target := 0.78 if hits.has(w) else 0.0
		var cur: float = w["transparency"]
		var nxt := lerpf(cur, target, 1.0 - exp(-delta * 9.0))
		w["transparency"] = nxt
		if absf(nxt - cur) > 0.001 or nxt > 0.001:
			for m in w["meshes"]:
				var mi: MeshInstance3D = m
				mi.transparency = nxt


func _update_life(delta: float) -> void:
	# reactor pulse
	if core_light != null:
		var pulse := 0.75 + 0.25 * sin(elapsed * 1.7)
		core_light.light_energy = 1.6 + pulse * 0.9
		if core_mesh != null:
			var m: StandardMaterial3D = core_mesh.material_override
			m.emission_energy_multiplier = 1.8 + pulse * 1.3
	# drone patrol along the corridor
	if drone != null:
		drone_t += delta
		var x := 18.0 + sin(drone_t * 0.18) * 10.0
		drone.position.x = x
		drone.position.y = 1.95 + sin(drone_t * 2.2) * 0.05
		drone.rotation.y = cos(drone_t * 0.18) * PI * 0.5
	# npc walks a loop between quarters, corridor and mess
	if npc != null and not npc_route.is_empty():
		var target: Vector2 = npc_route[npc_i]
		var dv := target - Vector2(npc.position.x, npc.position.z)
		if dv.length() < 0.45:
			npc_i = (npc_i + 1) % npc_route.size()
			npc.auto_dir = Vector3.ZERO
		else:
			npc.auto_dir = Vector3(dv.x, 0, dv.y).normalized()
	# footsteps
	if avatar.moving:
		var idx := int(avatar.walk_phase / PI)
		if idx != last_step:
			last_step = idx
			_play_step()


func _play_step() -> void:
	if steps.is_empty() or step_player == null:
		return
	step_player.stream = steps[rng.randi_range(0, steps.size() - 1)]
	step_player.pitch_scale = rng.randf_range(0.88, 1.12)
	step_player.play()


func _prompt_text() -> String:
	if mfd_open or near < 0:
		return ""
	return String(interactables[near]["prompt"])


func _clock_text() -> String:
	var t := int(clock0 + elapsed)
	var h := int(t / 3600.0) % 24
	var m := int(t / 60.0) % 60
	var s := t % 60
	return "%02d:%02d:%02d" % [h, m, s]


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("interact"):
		if mfd_open:
			close_mfd()
		elif near >= 0:
			open_mfd(String(interactables[near]["kind"]))
		get_viewport().set_input_as_handled()
	elif event.is_action_pressed("ui_cancel"):
		if mfd_open:
			close_mfd()
			get_viewport().set_input_as_handled()
	elif event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			cam_zoom = clampf(cam_zoom * 0.92, 0.62, 1.45)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			cam_zoom = clampf(cam_zoom * 1.08, 0.62, 1.45)


# ---------------------------------------------------------------- MFD overlay


func _build_post() -> void:
	var layer := CanvasLayer.new()
	layer.layer = 15
	add_child(layer)
	var rect := ColorRect.new()
	rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	rect.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var mat := ShaderMaterial.new()
	var sh := Shader.new()
	sh.code = """
shader_type canvas_item;
uniform sampler2D screen_tex : hint_screen_texture, filter_linear_mipmap;
uniform float exposure = 0.92;
uniform float saturation = 0.88;
uniform float vignette = 0.42;
uniform float grain = 0.028;
uniform float aberration = 0.0016;
uniform vec3 lift = vec3(0.004, 0.011, 0.016);
uniform vec3 gain = vec3(1.03, 1.0, 0.97);
void fragment() {
	vec2 uv = SCREEN_UV;
	vec2 p = uv - 0.5;
	vec2 off = p * aberration * dot(p, p) * 4.0;
	vec3 c;
	c.r = texture(screen_tex, uv + off).r;
	c.g = texture(screen_tex, uv).g;
	c.b = texture(screen_tex, uv - off).b;
	c *= exposure;
	float l = dot(c, vec3(0.299, 0.587, 0.114));
	c = mix(vec3(l), c, saturation);
	c = c * gain + lift;
	c *= 1.0 - vignette * smoothstep(0.30, 0.85, length(p));
	float n = fract(sin(dot(uv * vec2(1280.0, 800.0) + vec2(TIME * 37.0, TIME * 53.0), vec2(12.9898, 78.233))) * 43758.5453);
	c += (n - 0.5) * grain;
	COLOR = vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
"""
	mat.shader = sh
	rect.material = mat
	layer.add_child(rect)


func _build_mfd() -> void:
	mfd_layer = CanvasLayer.new()
	mfd_layer.layer = 20
	add_child(mfd_layer)
	mfd_root = Control.new()
	mfd_root.visible = false
	mfd_root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	mfd_layer.add_child(mfd_root)
	mfd_root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)

	var dim := ColorRect.new()
	dim.color = Color(0, 0, 0, 0.62)
	dim.mouse_filter = Control.MOUSE_FILTER_IGNORE
	mfd_root.add_child(dim)
	dim.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)

	var center := CenterContainer.new()
	center.mouse_filter = Control.MOUSE_FILTER_IGNORE
	mfd_root.add_child(center)
	center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)

	var panel := PanelContainer.new()
	panel.custom_minimum_size = Vector2(800, 560)
	panel.add_theme_stylebox_override("panel", _mfd_style())
	center.add_child(panel)

	var margin := MarginContainer.new()
	margin.add_theme_constant_override("margin_left", 32)
	margin.add_theme_constant_override("margin_right", 32)
	margin.add_theme_constant_override("margin_top", 24)
	margin.add_theme_constant_override("margin_bottom", 18)
	panel.add_child(margin)

	mfd_vbox = VBoxContainer.new()
	mfd_vbox.add_theme_constant_override("separation", 3)
	margin.add_child(mfd_vbox)


func _mfd_style() -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = Color(0.035, 0.06, 0.08, 0.97)
	s.border_color = Color(0.25, 0.65, 0.72, 0.75)
	s.set_border_width_all(1)
	s.set_corner_radius_all(6)
	s.shadow_color = Color(0, 0, 0, 0.5)
	s.shadow_size = 18
	return s


func _label(text: String, size: int, color: Color) -> Label:
	var l := Label.new()
	l.text = text
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", color)
	return l


func _rule() -> ColorRect:
	var sep := ColorRect.new()
	sep.custom_minimum_size = Vector2(0, 1)
	sep.color = Color(0.25, 0.4, 0.45, 0.4)
	return sep


func open_mfd(kind: String) -> void:
	mfd_open = true
	mfd_root.visible = true
	avatar.input_enabled = false
	if beep_player != null:
		beep_player.play()
	_fill_mfd(kind)


func close_mfd() -> void:
	mfd_open = false
	mfd_root.visible = false
	avatar.input_enabled = true


func _fill_mfd(kind: String) -> void:
	for c in mfd_vbox.get_children():
		mfd_vbox.remove_child(c)
		c.queue_free()

	var title := "MFD"
	var subtitle := "ÉCRAN"
	var sections: Array = []
	match kind:
		"data":
			title = "MFD · DATA"
			subtitle = "PASSERELLE · ÉCRAN DE DONNÉES"
			sections = _data_sections()
		"hold":
			title = "MFD · SOUTE"
			subtitle = "SOUTE · ÉCRAN CARGO"
			sections = _hold_sections()
		"infirmary":
			title = "MFD · MÉDICAL"
			subtitle = "INFIRMERIE · MFD PROPRE"
			sections = _infirmary_sections()

	var head := HBoxContainer.new()
	var tl := _label(title, 20, SCREEN)
	tl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(tl)
	var live := _label("● EN LIGNE", 10, Color("#62d69a"))
	live.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	head.add_child(live)
	mfd_vbox.add_child(head)
	mfd_vbox.add_child(_label(subtitle, 10, DIM))
	if data_error != "":
		mfd_vbox.add_child(_label("DONNÉES ILLISIBLES · " + data_error, 12, Color("#e07a6a")))
	mfd_vbox.add_child(_rule())

	for sec in sections:
		mfd_vbox.add_child(_label(String(sec["title"]).to_upper(), 10, SCREEN))
		for row in sec["rows"]:
			var h := HBoxContainer.new()
			h.add_theme_constant_override("separation", 20)
			var a := _label(String(row[0]), 12, Color("#aeb9c4"))
			a.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			var b := _label(String(row[1]), 12, Color("#eef5f8"))
			b.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
			h.add_child(a)
			h.add_child(b)
			mfd_vbox.add_child(h)
		mfd_vbox.add_child(_rule())

	var spacer := Control.new()
	spacer.size_flags_vertical = Control.SIZE_EXPAND_FILL
	mfd_vbox.add_child(spacer)
	var foot := HBoxContainer.new()
	var src := _label("SOURCE · CATALOGUE %s · %s" % [_class_id(), _preset_id()], 9, Color("#5c6a75"))
	src.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	foot.add_child(src)
	foot.add_child(_label("E / ÉCHAP · FERMER", 9, Color("#5c6a75")))
	mfd_vbox.add_child(foot)


func _data_sections() -> Array:
	var crew: Dictionary = data.class_data.get("informations", {}).get("equipage", {})
	var dims: Dictionary = data.class_data.get("dimensions_m", {})
	var rows := [
		["Type", String(CLASS_LABELS.get(_class_id(), _class_id()))],
		["Dimensions", "%d × %d × %d m" % [int(dims.get("longueur", 0)), int(dims.get("largeur", 0)), int(dims.get("hauteur", 0))]],
		["Équipage", "%d–%d" % [int(crew.get("minimum", 1)), int(crew.get("maximum", 1))]],
		["Masse à vide", _kg(int(data.class_data.get("masse_a_vide_kg", 0)))],
		["Modules installés", "%d / %d" % [data.modules.size(), int(data.module_places)]],
		["Caissons de soute", "%d" % int(data.cabinets)],
	]
	var out: Array = [{"title": "CLASSE", "rows": rows}]

	var sys_rows: Array = []
	for s in data.systems:
		var val := "%d / %d" % [int(s["qty"]), int(data.slots.get(s["sorte"], 0))]
		if int(s["mass"]) > 0:
			val += " · " + _kg(int(s["mass"]))
		var scr := String(s["screen"])
		if scr != "":
			val += " · " + scr.to_upper()
		sys_rows.append([_label_system(String(s["label"])), val])
	out.append({"title": "SYSTÈMES EMBARQUÉS", "rows": sys_rows})

	var mod_rows: Array = []
	for m in data.modules:
		var val := _kg(int(m["mass"]))
		var scr := String(m["screen"])
		if scr != "":
			val += " · ÉCRAN " + scr.to_upper()
		else:
			val += " · MFD PROPRE"
		mod_rows.append([_label_module(String(m["id"])), val])
	out.append({"title": "MODULES", "rows": mod_rows})

	out.append({"title": "PROPULSION", "rows": [
		["Propulseurs", "%d / %d" % [data.qty("thruster"), int(data.slots.get("thruster", 0))]],
		["Réservoirs", "%d / %d" % [data.qty("fuel_tank"), int(data.slots.get("fuel_tank", 0))]],
	]})
	return out


func _hold_sections() -> Array:
	var m := _module("hold")
	if m.is_empty():
		return [{"title": "INSTALLATION", "rows": [["État", "place libre"]]}]
	return [
		{"title": "INSTALLATION", "rows": [
			["Module", "Soute (hold)"],
			["Masse", _kg(int(m["mass"]))],
			["Capacité", _num(int(m["capacity"]))],
			["Caissons", "%d" % int(data.cabinets)],
			["Écran", "CARGO"],
		]},
		{"title": "CONTENU", "rows": [["Cargaison", "non perçue"]]},
	]


func _infirmary_sections() -> Array:
	var m := _module("infirmary")
	if m.is_empty():
		return [{"title": "INSTALLATION", "rows": [["État", "place libre"]]}]
	return [
		{"title": "INSTALLATION", "rows": [
			["Module", "Infirmerie (infirmary)"],
			["Masse", _kg(int(m["mass"]))],
			["MFD", "propre à l'installation"],
		]},
		{"title": "ÉTAT", "rows": [["État perçu", "non perçu"]]},
	]


# ---------------------------------------------------------------- data helpers

func _module(id: String) -> Dictionary:
	for m in data.modules:
		if String(m["id"]) == id:
			return m
	return {}


func _class_id() -> String:
	return String(data.class_data.get("id", ""))


func _preset_id() -> String:
	return String(data.preset.get("id", ""))


func _label_system(key: String) -> String:
	return String(SYSTEM_LABELS.get(key, key))


func _label_module(id: String) -> String:
	return String(MODULE_LABELS.get(id, id))


func _num(n: int) -> String:
	var s := str(n)
	var out := ""
	var count := 0
	for i in range(s.length() - 1, -1, -1):
		out = s[i] + out
		count += 1
		if count % 3 == 0 and i > 0:
			out = " " + out
	return out


func _kg(n: int) -> String:
	return _num(n) + " kg"


# ---------------------------------------------------------------- kit helpers

func _kit_scene(model: String) -> PackedScene:
	if not kit_cache.has(model):
		kit_cache[model] = load("res://assets3d/%s.glb" % model)
	return kit_cache[model]


func _kit_size(model: String, center: Vector3, size: Vector3, yaw := 0.0, tint := Color.WHITE, factor := 1.0) -> Node3D:
	var ps := _kit_scene(model)
	if ps == null:
		push_error("modèle absent : " + model)
		return null
	var inst: Node3D = ps.instantiate()
	add_child(inst)
	var box := _aabb(inst)
	var target := size
	if target == Vector3.ZERO:
		target = box.size * factor
	var s := Vector3(
		target.x / maxf(box.size.x, 0.0001),
		target.y / maxf(box.size.y, 0.0001),
		target.z / maxf(box.size.z, 0.0001))
	inst.scale = s
	inst.rotation.y = yaw
	var c := box.get_center() * s
	inst.position = center - Basis(Vector3.UP, yaw) * c
	if tint != Color.WHITE:
		_tint_mesh(inst, tint)
	return inst


func _tint_mesh(node: Node, tint: Color) -> void:
	for m in _all_meshes(node):
		var mi: MeshInstance3D = m
		for i in mi.mesh.get_surface_count():
			var src: Material = mi.get_active_material(i)
			if src is StandardMaterial3D:
				var d: StandardMaterial3D = src.duplicate()
				d.albedo_color = Color(d.albedo_color.r * tint.r, d.albedo_color.g * tint.g, d.albedo_color.b * tint.b, d.albedo_color.a)
				mi.set_surface_override_material(i, d)


func _all_meshes(node: Node) -> Array:
	var out: Array = []
	var stack: Array[Node] = [node]
	while stack.size() > 0:
		var n: Node = stack.pop_back()
		for c in n.get_children():
			stack.append(c)
		if n is MeshInstance3D:
			out.append(n)
	return out


func _aabb(node: Node) -> AABB:
	var out := AABB()
	var first := true
	var stack: Array[Node] = [node]
	while stack.size() > 0:
		var n: Node = stack.pop_back()
		for c in n.get_children():
			stack.append(c)
		if n is MeshInstance3D:
			var mi: MeshInstance3D = n
			if mi.mesh == null:
				continue
			var a: AABB = mi.global_transform * mi.mesh.get_aabb()
			if first:
				out = a
				first = false
			else:
				out = out.merge(a)
	return out


func _mat(color: Color, metallic := 0.4, roughness := 0.6, emission := 0.0) -> StandardMaterial3D:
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


func _seat(pos: Vector3, yaw: float) -> void:
	var base := _kit_size("Props_Base", pos, Vector3(0.9, 0.45, 0.9), yaw, Color.WHITE, 1.0)
	if base == null:
		return
	var seat := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = Vector3(0.5, 0.12, 0.5)
	seat.mesh = bm
	seat.material_override = _mat(Color("#2f3941"), 0.2, 0.85)
	var dir := Vector3(cos(yaw), 0, -sin(yaw))
	seat.position = pos + dir * -0.12 + Vector3(0, 0.62, 0)
	add_child(seat)
	var back := MeshInstance3D.new()
	var bm2 := BoxMesh.new()
	bm2.size = Vector3(0.12, 0.6, 0.5)
	back.mesh = bm2
	back.material_override = seat.material_override
	back.position = pos + dir * -0.42 + Vector3(0, 0.95, 0)
	back.rotation.y = yaw
	add_child(back)


func _bunk(pos: Vector3) -> void:
	var frame := _mat(Color("#39434b"), 0.7, 0.4)
	var mattress := _mat(Color("#5a6f80"), 0.05, 0.95)
	for level in 2:
		var y := 0.38 + level * 1.05
		_frame_box(pos + Vector3(0, y, 0), Vector3(2.0, 0.12, 0.9), frame)
		_frame_box(pos + Vector3(0, y + 0.1, 0), Vector3(1.85, 0.14, 0.78), mattress)
		_frame_box(pos + Vector3(0.82, y + 0.17, 0), Vector3(0.3, 0.1, 0.6), _mat(Color("#c9d2d8"), 0.0, 0.9))
	for corner in [Vector3(-0.95, 0, -0.42), Vector3(0.95, 0, -0.42), Vector3(-0.95, 0, 0.42), Vector3(0.95, 0, 0.42)]:
		_frame_box(pos + corner + Vector3(0, 1.0, 0), Vector3(0.08, 2.0, 0.08), frame)


func _free_place(pos: Vector3, text: String) -> void:
	var ring := MeshInstance3D.new()
	var tm := TorusMesh.new()
	tm.inner_radius = 0.85
	tm.outer_radius = 0.92
	ring.mesh = tm
	ring.material_override = _mat(Color("#ffb45a"), 0.1, 0.4, 1.4)
	ring.position = pos
	add_child(ring)
	var label := Label3D.new()
	label.text = text
	label.font_size = 40
	label.pixel_size = 0.007
	label.modulate = Color("#d7a05e")
	label.outline_size = 6
	label.outline_modulate = Color(0, 0, 0, 0.6)
	label.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	label.position = pos + Vector3(0, 1.6, 0)
	add_child(label)


func _vent(pos: Vector3, yaw: float) -> void:
	_kit_size("Details_Vent_1", pos, Vector3(0.52, 0.31, 0.06), yaw)
