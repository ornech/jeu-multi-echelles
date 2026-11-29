extends Node2D
## Throwaway trial: a walkable deck, assembled from the vessel catalogue.
## The client draws what the character can see; the counts come from the data.
## No world rule is evaluated here, and no world fact is produced.

const PX := 56.0
const ShipDataScript := preload("res://scripts/ship_data.gd")
const AvatarScript := preload("res://scripts/avatar.gd")
const DoorsScript := preload("res://scripts/doors.gd")
const StarfieldScript := preload("res://scripts/starfield.gd")
const HudScript := preload("res://scripts/hud.gd")
const PulseScript := preload("res://scripts/pulse.gd")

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

var data
var data_root := ""
var data_error := ""
var avatar
var camera: Camera2D
var doors_layer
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
var light_tex: GradientTexture2D
var font: Font
var rng := RandomNumberGenerator.new()
var elapsed := 0.0
var shot_path := ""
var shot_done := false
var spawn := Vector2(8.6, 9.0)
var open_at_start := ""
var clock0 := 22 * 3600 + 41 * 60
var room_name := ""
var room_detail := ""
var cam_zoom := 1.0
var walls_body: StaticBody2D
var demo := false
var demo_waypoints: Array = []
var demo_i := 0
var demo_done := false
var shot_at := 1.4
var frames_dir := ""
var frames_every := 0.1
var frame_t := 0.0
var frame_i := 0


func _ready() -> void:
	_parse_args()
	if demo:
		demo_waypoints = [Vector2(12.0, 9.0), Vector2(20.0, 9.0), Vector2(29.0, 9.0), Vector2(31.2, 9.0), Vector2(32.35, 8.55)]
		if (shot_path != "" or frames_dir != "") and shot_at <= 1.4:
			shot_at = 15.0
	get_window().size = Vector2i(1280, 800)
	if frames_dir != "":
		Engine.max_physics_steps_per_frame = 30
	_setup_input()
	rng.seed = 20261129
	font = ThemeDB.fallback_font
	light_tex = _make_light_texture()
	data = ShipDataScript.new()
	data_error = data.load_files(data_root)
	if data_error != "":
		push_error(data_error)
	_build_rooms()
	_build_walls()
	walls_body = StaticBody2D.new()
	add_child(walls_body)
	_add_wall_collisions()
	_build_avatar()
	_build_doors()
	_build_camera()
	_build_interactables()
	_add_prop_collisions()
	_build_background()
	_build_hud()
	_build_mfd()
	_add_pulse(Vector2(47.6, 4.3), 1.8, Color(0.4, 0.9, 1.0, 0.12), 1.6)
	_add_pulse(Vector2(5.8, 9.0), 1.0, Color(0.4, 0.9, 1.0, 0.07), 2.2)
	_update_room()
	queue_redraw()
	if open_at_start != "":
		open_mfd(open_at_start)
	print("deck ready · systems=", data.systems.size(), " modules=", data.modules.size(), " error=", data_error)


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
		i += 1


func _setup_input() -> void:
	_action("move_left", [KEY_A, KEY_LEFT])
	_action("move_right", [KEY_D, KEY_RIGHT])
	_action("move_up", [KEY_W, KEY_UP])
	_action("move_down", [KEY_S, KEY_DOWN])
	_action("interact", [KEY_E])


func _action(name: String, keys: Array) -> void:
	if not InputMap.has_action(name):
		InputMap.add_action(name)
	for k in keys:
		var ev := InputEventKey.new()
		ev.physical_keycode = k
		InputMap.action_add_event(name, ev)


func _make_light_texture() -> GradientTexture2D:
	var g := Gradient.new()
	g.set_color(0, Color(1, 1, 1, 1))
	g.set_color(1, Color(1, 1, 1, 0))
	g.add_point(0.45, Color(1, 1, 1, 0.55))
	var t := GradientTexture2D.new()
	t.gradient = g
	t.width = 128
	t.height = 128
	t.fill = GradientTexture2D.FILL_RADIAL
	t.fill_from = Vector2(0.5, 0.5)
	t.fill_to = Vector2(1.0, 0.5)
	return t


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


func _build_walls() -> void:
	# hull perimeter
	_wall_v(2.5, 2.0, 16.0, 0.7, [], "hull")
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
		var a: float = span[0]
		var b: float = span[1]
		walls.append({"rect": _mrect(a, z - t * 0.5, b, z + t * 0.5), "horizontal": true, "kind": kind})
	for g in gaps:
		doors.append({
			"center": Vector2((float(g[0]) + float(g[1])) * 0.5, z) * PX,
			"width": (float(g[1]) - float(g[0])) * PX,
			"horizontal": true,
			"open": 0.0,
		})


func _wall_v(x: float, z0: float, z1: float, t: float, gaps: Array, kind: String) -> void:
	for span in _spans(z0, z1, gaps):
		var a: float = span[0]
		var b: float = span[1]
		walls.append({"rect": _mrect(x - t * 0.5, a, x + t * 0.5, b), "horizontal": false, "kind": kind})
	for g in gaps:
		doors.append({
			"center": Vector2(x, (float(g[0]) + float(g[1])) * 0.5) * PX,
			"width": (float(g[1]) - float(g[0])) * PX,
			"horizontal": false,
			"open": 0.0,
		})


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


func _add_wall_collisions() -> void:
	for w in walls:
		_solid_px(w["rect"])


func _solid(rect: Rect2) -> void:
	_solid_px(_rrect(rect))


func _solid_px(rect: Rect2) -> void:
	var shape := RectangleShape2D.new()
	shape.size = rect.size
	var cs := CollisionShape2D.new()
	cs.shape = shape
	cs.position = rect.get_center()
	walls_body.add_child(cs)


# ---------------------------------------------------------------- characters and views

func _build_avatar() -> void:
	avatar = AvatarScript.new()
	avatar.position = spawn * PX
	var shape := CircleShape2D.new()
	shape.radius = 15.0
	var cs := CollisionShape2D.new()
	cs.shape = shape
	avatar.add_child(cs)
	avatar.z_index = 5
	add_child(avatar)


func _build_doors() -> void:
	doors_layer = DoorsScript.new()
	doors_layer.doors = doors
	doors_layer.avatar = avatar
	doors_layer.z_index = 3
	add_child(doors_layer)


func _build_camera() -> void:
	camera = Camera2D.new()
	camera.position = avatar.position
	camera.zoom = Vector2(cam_zoom, cam_zoom)
	camera.limit_left = int(-3.0 * PX)
	camera.limit_top = int(-3.0 * PX)
	camera.limit_right = int(63.0 * PX)
	camera.limit_bottom = int(21.0 * PX)
	camera.position_smoothing_enabled = true
	camera.position_smoothing_speed = 8.0
	add_child(camera)
	camera.make_current()


func _build_interactables() -> void:
	interactables = []
	interactables.append({"kind": "data", "pos": Vector2(7.4, 9.0) * PX, "radius": 2.0 * PX, "prompt": "OUVRIR LE MFD · DATA"})
	if not _module("hold").is_empty():
		interactables.append({"kind": "hold", "pos": Vector2(32.35, 6.97) * PX, "radius": 1.9 * PX, "prompt": "OUVRIR LE MFD · SOUTE"})
	if not _module("infirmary").is_empty():
		interactables.append({"kind": "infirmary", "pos": Vector2(19.5, 6.92) * PX, "radius": 1.9 * PX, "prompt": "OUVRIR LE MFD · MÉDICAL"})


func _add_pulse(pos_m: Vector2, radius_m: float, color: Color, speed: float) -> void:
	var p = PulseScript.new()
	p.position = pos_m * PX
	p.radius = radius_m * PX
	p.color = color
	p.speed = speed
	p.tex = light_tex
	p.z_index = 1
	add_child(p)


func _build_background() -> void:
	var layer := CanvasLayer.new()
	layer.layer = -1
	add_child(layer)
	var sf = StarfieldScript.new()
	layer.add_child(sf)
	sf.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


func _build_hud() -> void:
	var layer := CanvasLayer.new()
	layer.layer = 10
	add_child(layer)
	hud = HudScript.new()
	layer.add_child(hud)
	hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


# ---------------------------------------------------------------- frame loop

func _process(delta: float) -> void:
	elapsed += delta
	if avatar == null:
		return
	if demo:
		_run_demo()
	_update_room()
	_update_near()
	_follow_camera()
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
	if shot_path != "" and not shot_done and elapsed >= shot_at:
		shot_done = true
		var img := get_viewport().get_texture().get_image()
		var err := img.save_png(shot_path)
		print("capture ", shot_path, " err=", err, " room=", room_name, " near=", near, " demo=", demo_i, " pos=", avatar.position / PX)
		get_tree().quit()
	elif frames_dir != "" and not shot_done and elapsed >= shot_at:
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
		return
	var target: Vector2 = demo_waypoints[demo_i] * PX
	var dv: Vector2 = target - avatar.position
	if dv.length() < 0.3 * PX:
		demo_i += 1
		return
	if absf(dv.x) > 0.1 * PX:
		Input.action_press("move_right" if dv.x > 0.0 else "move_left")
	if absf(dv.y) > 0.1 * PX:
		Input.action_press("move_down" if dv.y > 0.0 else "move_up")


func _update_room() -> void:
	var p: Vector2 = avatar.position / PX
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
	var best := INF
	for i in interactables.size():
		var it: Dictionary = interactables[i]
		var pos: Vector2 = it["pos"]
		var d: float = avatar.position.distance_to(pos)
		if d <= float(it["radius"]) and d < best:
			best = d
			near = i


func _follow_camera() -> void:
	var look := Vector2.ZERO
	if avatar.moving:
		look = Vector2.from_angle(avatar.facing) * PX * 0.8
	camera.position = avatar.position + look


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
			cam_zoom = clampf(cam_zoom * 0.92, 0.65, 1.4)
			camera.zoom = Vector2(cam_zoom, cam_zoom)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			cam_zoom = clampf(cam_zoom * 1.08, 0.65, 1.4)
			camera.zoom = Vector2(cam_zoom, cam_zoom)


# ---------------------------------------------------------------- MFD overlay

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


func _mrect(x0: float, z0: float, x1: float, z1: float) -> Rect2:
	return Rect2(Vector2(x0, z0) * PX, Vector2(x1 - x0, z1 - z0) * PX)


func _rrect(rect: Rect2) -> Rect2:
	return Rect2(rect.position * PX, rect.size * PX)


# ---------------------------------------------------------------- collisions of furniture

func _add_prop_collisions() -> void:
	# bridge
	_solid(_mrect(3.4, 5.2, 4.7, 7.3))
	_solid(_mrect(3.4, 10.7, 4.7, 12.8))
	_solid(_mrect(6.9, 8.35, 7.9, 9.65))
	_solid(_mrect(5.32, 8.52, 6.28, 9.48))
	_solid(_mrect(9.1, 4.3, 9.85, 6.2))
	_solid(_mrect(9.1, 11.8, 9.85, 13.7))
	# quarters
	_solid(_mrect(11.2, 2.55, 13.4, 3.85))
	_solid(_mrect(14.0, 2.55, 16.2, 3.85))
	_solid(_mrect(10.8, 6.7, 12.4, 7.3))
	_solid(_mrect(12.6, 6.7, 14.2, 7.3))
	_solid(_mrect(16.7, 2.5, 17.8, 3.6))
	_solid(_mrect(14.4, 5.2, 16.6, 6.4))
	# mess
	_solid(_mrect(10.8, 14.9, 15.0, 15.7))
	_solid(_mrect(16.4, 14.6, 17.6, 15.7))
	_solid(_mrect(12.4, 12.2, 14.9, 14.0))
	_solid(_mrect(15.4, 10.8, 17.4, 11.5))
	# infirmary (only if installed)
	if not _module("infirmary").is_empty():
		_solid(_mrect(20.2, 2.5, 22.1, 3.6))
		_solid(_mrect(22.6, 2.5, 24.5, 3.6))
		_solid(_mrect(18.9, 6.55, 20.1, 7.3))
		_solid(_mrect(18.7, 4.2, 19.25, 5.8))
	# security
	_solid(_mrect(19.0, 15.0, 21.4, 15.65))
	_solid(_mrect(21.6, 15.0, 24.0, 15.65))
	_solid(_mrect(23.0, 12.0, 24.6, 13.8))
	_solid(_mrect(19.0, 10.9, 20.8, 11.7))
	_solid(_mrect(21.8, 13.2, 22.8, 14.2))
	# life support
	_solid(_mrect(25.9, 2.55, 28.4, 3.45))
	_solid(_mrect(26.0, 6.6, 27.4, 7.3))
	_solid(_mrect(27.8, 6.6, 29.2, 7.3))
	# recycler
	_solid(_mrect(26.0, 12.5, 27.4, 13.9))
	_solid(_mrect(27.85, 13.75, 28.95, 14.85))
	_solid(_mrect(26.0, 11.0, 27.2, 11.7))
	_solid(_mrect(28.6, 11.2, 29.6, 12.0))
	# hold (only if installed)
	if not _module("hold").is_empty():
		var hold_rects := [_mrect(34.8, 2.9, 38.2, 5.5), _mrect(38.9, 2.9, 42.3, 5.5), _mrect(34.8, 10.6, 38.2, 13.2), _mrect(38.9, 10.6, 42.3, 13.2)]
		for i in 4:
			if i < int(data.cabinets):
				_solid_px(hold_rects[i])
		_solid(_mrect(31.8, 6.6, 32.9, 7.35))
		_solid(_mrect(43.0, 2.6, 44.2, 3.6))
		_solid(_mrect(43.0, 14.2, 44.2, 15.2))
	# airlock
	_solid(_mrect(31.0, 15.0, 32.2, 15.6))
	# reactor
	if data.qty("reactor") > 0:
		_solid(_mrect(46.55, 3.25, 48.65, 5.35))
	_solid(_mrect(45.6, 5.9, 46.6, 6.6))
	# tanks
	var tanks: int = data.qty("fuel_tank")
	if tanks >= 1:
		_solid(_mrect(45.9, 12.3, 47.7, 14.1))
	if tanks >= 2:
		_solid(_mrect(48.0, 12.3, 49.8, 14.1))
	_solid(_mrect(45.4, 10.9, 46.4, 11.6))
	# engine
	for z in [4.0, 6.8, 11.2, 14.0]:
		_solid(_mrect(54.8, z - 1.0, 56.8, z + 1.0))
	if data.qty("generator") > 0:
		_solid(_mrect(52.2, 2.8, 53.8, 4.2))
	_solid(_mrect(52.0, 11.6, 54.0, 13.6))
	_solid(_mrect(51.2, 6.0, 52.1, 7.0))
	_solid(_mrect(51.4, 14.6, 53.2, 15.5))


# ---------------------------------------------------------------- deck drawing

func _draw() -> void:
	_draw_hull()
	for r in rooms:
		_draw_floor(r)
	_draw_floor_labels()
	_draw_voids()
	_draw_bridge()
	_draw_quarters()
	_draw_mess()
	_draw_infirmary()
	_draw_security()
	_draw_life()
	_draw_recycler()
	_draw_hold()
	_draw_airlock()
	_draw_reactor()
	_draw_tanks()
	_draw_engine()
	_draw_walls()
	_draw_wall_details()
	_draw_lights()


func _draw_floor(r: Dictionary) -> void:
	var rect := _rrect(r["rect"])
	var id := String(r["id"])
	var base := Color("#20262d")
	var grid := Color(1, 1, 1, 0.04)
	var step := PX
	match id:
		"bridge":
			base = Color("#1c2732")
			grid = Color(0.55, 0.75, 0.85, 0.05)
		"quarters":
			base = Color("#25212a")
			grid = Color(1, 0.9, 0.8, 0.03)
		"mess":
			base = Color("#272320")
			grid = Color(1, 0.9, 0.75, 0.04)
		"infirmary":
			base = Color("#222b2b")
			grid = Color(0.6, 0.9, 0.9, 0.05)
			step = PX * 0.5
		"security":
			base = Color("#1f2429")
		"life":
			base = Color("#1f2728")
		"recycler":
			base = Color("#1e252a")
		"hold":
			base = Color("#23252a")
			grid = Color(1, 1, 1, 0.045)
		"airlock":
			base = Color("#26262b")
		"reactor":
			base = Color("#1c2026")
			step = PX * 0.5
		"tanks":
			base = Color("#20242a")
		"engine":
			base = Color("#1a1e23")
			step = PX * 0.5
		"corridor_fore", "corridor_aft":
			base = Color("#21262d")

	draw_rect(rect, base)
	var x := rect.position.x
	while x <= rect.end.x + 0.5:
		draw_line(Vector2(x, rect.position.y), Vector2(x, rect.end.y), grid, 1.0)
		x += step
	var y := rect.position.y
	while y <= rect.end.y + 0.5:
		draw_line(Vector2(rect.position.x, y), Vector2(rect.end.x, y), grid, 1.0)
		y += step
	draw_rect(rect.grow(-3.0), Color(0, 0, 0, 0.20), false, 8.0)

	var rr := RandomNumberGenerator.new()
	rr.seed = hash(id)
	for i in 18:
		var a := rect.position + Vector2(rr.randf() * rect.size.x, rr.randf() * rect.size.y)
		var b := a + Vector2(rr.randf_range(-24, 24), rr.randf_range(-24, 24))
		draw_line(a, b, Color(0, 0, 0, 0.10), rr.randf_range(1, 2))

	match id:
		"corridor_fore", "corridor_aft":
			var strip := Rect2(rect.position.x, rect.position.y + rect.size.y * 0.38, rect.size.x, rect.size.y * 0.24)
			draw_rect(strip, Color(1, 1, 1, 0.025))
			var xx := rect.position.x + 20
			while xx < rect.end.x - 20:
				var cy := rect.position.y + rect.size.y * 0.5
				draw_polyline(PackedVector2Array([Vector2(xx, cy - 9), Vector2(xx + 12, cy), Vector2(xx, cy + 9)]), Color(0.5, 0.8, 0.9, 0.08), 2.0)
				xx += 140
		"quarters":
			draw_rect(_mrect(13.6, 4.3, 17.3, 6.8), Color("#3a2f33"))
			draw_rect(_mrect(13.6, 4.3, 17.3, 6.8), Color("#6a5548"), false, 2.0)
		"infirmary":
			_cross(_mrect(21.2, 4.6, 22.4, 5.8), Color(0.7, 0.2, 0.2, 0.14))
		"hold":
			_hazard(_mrect(31.0, 2.4, 44.5, 2.9))
			_hazard(_mrect(31.0, 15.1, 44.5, 15.6))
			for z in [6.0, 10.0]:
				draw_line(Vector2(33.0 * PX, z * PX), Vector2(44.0 * PX, z * PX), Color(1, 0.8, 0.4, 0.10), 2.0)
		"airlock":
			_hazard(_mrect(30.7, 12.7, 33.3, 13.0))
			_hazard(_mrect(30.7, 15.5, 33.3, 15.8))
		"reactor":
			_radiation(_mrect(45.2, 2.2, 49.8, 7.3))
		"engine":
			for i in 6:
				var p := Vector2(rr.randf_range(51.0, 57.5), rr.randf_range(2.5, 15.5)) * PX
				draw_circle(p, rr.randf_range(10, 26), Color(0, 0, 0, 0.10))
		"bridge":
			draw_arc(Vector2(6.2, 9.0) * PX, 3.2 * PX, 0, TAU, 72, Color(0.4, 0.8, 0.9, 0.10), 3.0)


func _draw_floor_labels() -> void:
	for r in rooms:
		var rect := _rrect(r["rect"])
		var id := String(r["id"])
		var text := String(r["name"])
		var size := 20
		var col := Color(1, 1, 1, 0.08)
		var pos := Vector2(rect.position.x + 18, rect.end.y - 16)
		match id:
			"bridge":
				pos = Vector2(rect.position.x + 20, rect.end.y - 18)
				size = 24
			"hold":
				pos = Vector2(rect.position.x + 40, rect.position.y + 70)
				size = 42
				col = Color(1, 1, 1, 0.05)
			"engine":
				pos = Vector2(rect.position.x + 40, rect.end.y - 24)
				size = 22
			"infirmary", "reactor", "tanks":
				pos = Vector2(rect.position.x + 14, rect.end.y - 14)
				size = 16
			"airlock":
				pos = Vector2(rect.position.x + 12, rect.position.y + 30)
				size = 16
			"corridor_fore":
				pos = Vector2(rect.position.x + 18, rect.position.y + 36)
				size = 14
			"corridor_aft":
				pos = Vector2(rect.position.x + 10, rect.position.y + 36)
				size = 12
		draw_string(font, pos, text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, col)


func _draw_voids() -> void:
	for mr in [Rect2(2.9, 2.4, 6.8, 1.3), Rect2(2.9, 14.3, 6.8, 1.3)]:
		var rect := _rrect(mr)
		draw_rect(rect, Color("#0d1116"))
		var x := rect.position.x + 8
		while x < rect.end.x - 8:
			draw_line(Vector2(x, rect.position.y + 6), Vector2(x, rect.end.y - 6), Color(0.3, 0.4, 0.45, 0.15), 2.0)
			x += 9
		draw_rect(rect, Color("#2a333b"), false, 2.0)


func _draw_bridge() -> void:
	_console(_mrect(3.4, 5.2, 4.7, 7.3), Color("#3fa7c0"), "HELM 1")
	_seat(Vector2(5.15, 6.25) * PX, PI)
	_console(_mrect(3.4, 10.7, 4.7, 12.8), Color("#3fa7c0"), "HELM 2")
	_seat(Vector2(5.15, 11.75) * PX, PI)
	_console(_mrect(6.9, 8.35, 7.9, 9.65), SCREEN, "DATA")
	_holo(Vector2(5.8, 9.0) * PX, 0.55 * PX)
	_rack(_mrect(9.1, 4.3, 9.85, 6.2), false)
	_rack(_mrect(9.1, 11.8, 9.85, 13.7), true)


func _draw_quarters() -> void:
	_bunk(_mrect(11.2, 2.55, 13.4, 3.85))
	_bunk(_mrect(14.0, 2.55, 16.2, 3.85))
	_locker(_mrect(10.8, 6.7, 12.4, 7.3), Color("#3a434c"))
	_locker(_mrect(12.6, 6.7, 14.2, 7.3), Color("#3a434c"))
	_locker(_mrect(16.7, 2.5, 17.8, 3.6), Color("#46403a"))
	_table(_mrect(14.4, 5.2, 16.6, 6.4))
	_stool(Vector2(13.9, 5.8) * PX)
	_stool(Vector2(17.1, 5.8) * PX)


func _draw_mess() -> void:
	_galley(_mrect(10.8, 14.9, 15.0, 15.7))
	_fridge(_mrect(16.4, 14.6, 17.6, 15.7))
	_table(_mrect(12.4, 12.2, 14.9, 14.0))
	_stool(Vector2(11.9, 13.1) * PX)
	_stool(Vector2(15.4, 13.1) * PX)
	_stool(Vector2(13.2, 11.7) * PX)
	_stool(Vector2(14.1, 14.5) * PX)
	_bench(_mrect(15.4, 10.8, 17.4, 11.5))


func _draw_infirmary() -> void:
	if _module("infirmary").is_empty():
		_free_place(_mrect(18.8, 2.4, 24.7, 7.2), "MÉDICAL")
		return
	_bed(_mrect(20.2, 2.5, 22.1, 3.6), Color("#6b8f9a"))
	_bed(_mrect(22.6, 2.5, 24.5, 3.6), Color("#6b8f9a"))
	_monitor(Vector2(21.15, 2.55) * PX, Color("#62d69a"))
	_monitor(Vector2(23.55, 2.55) * PX, Color("#62d69a"))
	_console(_mrect(18.9, 6.55, 20.1, 7.3), Color("#5fd0c0"), "MÉDICAL")
	_locker(_mrect(18.7, 4.2, 19.25, 5.8), Color("#3f5a5e"))
	_iv(Vector2(20.7, 4.2) * PX)
	_iv(Vector2(23.2, 4.2) * PX)
	_stool(Vector2(21.4, 5.0) * PX)


func _draw_security() -> void:
	_locker(_mrect(19.0, 15.0, 21.4, 15.65), Color("#4a3f35"))
	_locker(_mrect(21.6, 15.0, 24.0, 15.65), Color("#4a3f35"))
	_cage(_mrect(23.0, 12.0, 24.6, 13.8))
	_console(_mrect(19.0, 10.9, 20.8, 11.7), Color("#d0a24a"), "SÉCURITÉ")
	_crate(_mrect(21.8, 13.2, 22.8, 14.2))


func _draw_life() -> void:
	for x in [26.3, 27.1, 27.9]:
		_tank(Vector2(x, 3.0) * PX, 0.38 * PX, Color("#7d8a96"), "O2")
	_scrubber(_mrect(26.0, 6.6, 27.4, 7.3))
	_scrubber(_mrect(27.8, 6.6, 29.2, 7.3))
	_pipe(Vector2(26.3, 3.4) * PX, Vector2(29.2, 6.6) * PX, Color(0.4, 0.6, 0.55, 0.5), 3.0)


func _draw_recycler() -> void:
	_tank(Vector2(26.7, 13.2) * PX, 0.7 * PX, Color("#4f7f8f"), "H2O")
	_tank(Vector2(28.4, 14.3) * PX, 0.55 * PX, Color("#4f7f8f"), "H2O")
	_filter(_mrect(26.0, 11.0, 27.2, 11.7))
	_pump(_mrect(28.6, 11.2, 29.6, 12.0))
	_pipe(Vector2(27.4, 13.2) * PX, Vector2(28.4, 13.7) * PX, Color(0.3, 0.55, 0.65, 0.6), 3.0)


func _draw_hold() -> void:
	if _module("hold").is_empty():
		_free_place(_mrect(31.0, 2.4, 44.6, 15.6), "CARGO")
		return
	var labels := ["C1", "C2", "C3", "C4"]
	var rects := [
		_mrect(34.8, 2.9, 38.2, 5.5),
		_mrect(38.9, 2.9, 42.3, 5.5),
		_mrect(34.8, 10.6, 38.2, 13.2),
		_mrect(38.9, 10.6, 42.3, 13.2),
	]
	for i in 4:
		if i < int(data.cabinets):
			_container(rects[i], labels[i])
		else:
			_free_place(rects[i], "CAISSON")
	_console(_mrect(31.8, 6.6, 32.9, 7.35), Color("#d0a24a"), "CARGO")
	_crane()
	_crate(_mrect(43.0, 2.6, 44.2, 3.6))
	_crate(_mrect(43.0, 14.2, 44.2, 15.2))


func _draw_airlock() -> void:
	_locker(_mrect(31.0, 15.0, 32.2, 15.6), Color("#3f4a52"))
	draw_circle(Vector2(31.6, 15.3) * PX, 7.0, Color("#1a2228"))
	draw_circle(Vector2(31.6, 15.3) * PX, 5.0, Color("#c9d2d8"))
	draw_rect(Rect2(Vector2(31.6, 15.3) * PX - Vector2(3.5, 1.5), Vector2(7, 3)), Color("#1d3d49"))
	_panel(Vector2(32.95, 13.2) * PX, Color("#d05a4a"))


func _draw_reactor() -> void:
	if data.qty("reactor") > 0:
		_reactor(Vector2(47.6, 4.3) * PX, 1.05 * PX)
	else:
		_empty_mount(Vector2(47.6, 4.3) * PX, 1.05 * PX)
	_console(_mrect(45.6, 5.9, 46.6, 6.6), Color("#d08a4a"), "RÉACTEUR")
	_pipe(Vector2(48.65, 4.3) * PX, Vector2(50.5, 4.3) * PX, Color(0.7, 0.45, 0.3, 0.55), 5.0)


func _draw_tanks() -> void:
	var tanks: int = data.qty("fuel_tank")
	if tanks >= 1:
		_tank(Vector2(46.8, 13.2) * PX, 0.9 * PX, Color("#5c7f8a"), "FUEL")
	else:
		_empty_mount(Vector2(46.8, 13.2) * PX, 0.9 * PX)
	if tanks >= 2:
		_tank(Vector2(48.9, 13.2) * PX, 0.9 * PX, Color("#5c7f8a"), "FUEL")
	else:
		_empty_mount(Vector2(48.9, 13.2) * PX, 0.9 * PX)
	_console(_mrect(45.4, 10.9, 46.4, 11.6), Color("#d0a24a"), "FUEL")
	_pipe(Vector2(47.7, 13.2) * PX, Vector2(50.5, 13.2) * PX, Color(0.55, 0.45, 0.3, 0.55), 5.0)


func _draw_engine() -> void:
	var qty: int = data.qty("thruster")
	var zs := [4.0, 6.8, 11.2, 14.0]
	for i in 4:
		var pos := Vector2(55.8, zs[i]) * PX
		if i < qty:
			_thruster(pos, 1.0 * PX)
		else:
			_empty_mount(pos, 1.0 * PX)
	if data.qty("generator") > 0:
		_generator(_mrect(52.2, 2.8, 53.8, 4.2))
	else:
		_free_place(_mrect(52.2, 2.8, 53.8, 4.2), "GÉNÉRATEUR")
	_exchanger(_mrect(52.0, 11.6, 54.0, 13.6), data.qty("radiator") > 0)
	_console(_mrect(51.2, 6.0, 52.1, 7.0), Color("#c06a4a"), "MOTEURS")
	_workbench(_mrect(51.4, 14.6, 53.2, 15.5))
	_crate(_mrect(54.4, 15.0, 55.4, 15.6))


# ---------------------------------------------------------------- hull and walls

func _draw_hull() -> void:
	var pts := PackedVector2Array([
		Vector2(6, 0) * PX, Vector2(3, 0.4) * PX, Vector2(1.2, 1.4) * PX, Vector2(0.4, 3.2) * PX,
		Vector2(0.2, 6) * PX, Vector2(0.2, 12) * PX, Vector2(0.4, 14.8) * PX, Vector2(1.2, 16.6) * PX,
		Vector2(3, 17.6) * PX, Vector2(6, 18) * PX, Vector2(60, 18) * PX, Vector2(60, 0) * PX,
	])
	draw_colored_polygon(pts, Color("#0f151c"))
	var closed := pts.duplicate()
	closed.append(pts[0])
	draw_polyline(closed, Color(0.35, 0.45, 0.52, 0.7), 3.0)
	_hull_seams()
	_radiators()
	_antenna()
	_sensors()
	_running_lights()
	_nozzles()
	_hull_stencils()


func _hull_seams() -> void:
	for z in [0.55, 1.15, 16.85, 17.45]:
		draw_line(Vector2(6 * PX, z * PX), Vector2(58 * PX, z * PX), Color(0.35, 0.45, 0.5, 0.18), 1.0)
	var x := 8.0
	while x < 58.0:
		draw_line(Vector2(x * PX, 0.15 * PX), Vector2(x * PX, 1.9 * PX), Color(0.35, 0.45, 0.5, 0.10), 1.0)
		draw_line(Vector2(x * PX, 16.1 * PX), Vector2(x * PX, 17.9 * PX), Color(0.35, 0.45, 0.5, 0.10), 1.0)
		draw_circle(Vector2(x * PX, 0.9 * PX), 1.2, Color(0.6, 0.7, 0.75, 0.18))
		draw_circle(Vector2(x * PX, 17.1 * PX), 1.2, Color(0.6, 0.7, 0.75, 0.18))
		x += 3.0


func _radiators() -> void:
	if data.qty("radiator") <= 0:
		return
	for side in [0, 1]:
		for i in 4:
			var x0 := 36.0 + i * 3.4
			var z0 := -1.15
			var z1 := 0.0
			if side == 1:
				z0 = 18.0
				z1 = 19.15
			var r := Rect2(Vector2(x0, minf(z0, z1)) * PX, Vector2(2.9, absf(z1 - z0)) * PX)
			draw_rect(r, Color("#10161b"))
			draw_rect(r.grow(-2), Color("#232d35"))
			for j in 6:
				var xx := r.position.x + 6.0 + j * (r.size.x - 12.0) / 5.0
				draw_line(Vector2(xx, r.position.y + 4), Vector2(xx, r.end.y - 4), Color(0.85, 0.45, 0.2, 0.35), 1.5)
			draw_rect(r, Color(0.5, 0.55, 0.6, 0.4), false, 1.5)
			var base := Vector2((x0 + x0 + 2.9) * 0.5 * PX, (0.0 if side == 0 else 18.0) * PX)
			draw_texture_rect(light_tex, Rect2(base - Vector2(40, 40), Vector2(80, 80)), false, Color(0.95, 0.4, 0.15, 0.10))


func _antenna() -> void:
	if data.qty("antenna") <= 0:
		return
	var base := Vector2(8.0, 0.0) * PX
	draw_line(base, base + Vector2(0, -0.9 * PX), Color(0.5, 0.6, 0.65, 0.8), 3.0)
	var c := base + Vector2(0, -1.35 * PX)
	draw_circle(c, 0.75 * PX, Color("#1a232a"))
	draw_arc(c, 0.75 * PX, 0, TAU, 32, Color(0.6, 0.7, 0.75, 0.7), 2.0)
	draw_line(c + Vector2(-0.5 * PX, 0), c + Vector2(0.5 * PX, 0), Color(0.5, 0.6, 0.65, 0.8), 2.0)
	draw_line(c, c + Vector2(0.5 * PX, -0.3 * PX), Color(0.5, 0.6, 0.65, 0.8), 2.0)
	draw_circle(c, 3.0, Color(0.5, 0.9, 1.0, 0.7))


func _sensors() -> void:
	for i in 3:
		var c := Vector2(4.0 + i * 1.2, 19.0) * PX
		draw_line(Vector2(c.x, 18.0 * PX), c, Color(0.5, 0.6, 0.65, 0.7), 2.0)
		draw_circle(c, 0.35 * PX, Color("#1a232a"))
		draw_arc(c, 0.35 * PX, 0, TAU, 20, Color(0.6, 0.7, 0.75, 0.6), 1.5)


func _running_lights() -> void:
	var lights := [
		[Vector2(1.2, 1.0), Color(0.9, 0.2, 0.2)],
		[Vector2(1.2, 17.0), Color(0.2, 0.9, 0.35)],
		[Vector2(59.4, 1.4), Color(0.9, 0.9, 0.9)],
		[Vector2(59.4, 16.6), Color(0.9, 0.9, 0.9)],
	]
	for l in lights:
		var p: Vector2 = l[0] * PX
		var col: Color = l[1]
		draw_circle(p, 5.0, Color(0, 0, 0, 0.4))
		draw_circle(p, 3.0, col)
		draw_texture_rect(light_tex, Rect2(p - Vector2(16, 16), Vector2(32, 32)), false, Color(col.r, col.g, col.b, 0.25))


func _nozzles() -> void:
	var qty: int = data.qty("thruster")
	var zs := [4.0, 6.8, 11.2, 14.0]
	for i in 4:
		var c := Vector2(59.2, zs[i]) * PX
		draw_circle(c, 1.15 * PX, Color("#0c1116"))
		draw_arc(c, 1.15 * PX, 0, TAU, 40, Color(0.4, 0.5, 0.55, 0.7), 3.0)
		if i < qty:
			draw_circle(c, 0.62 * PX, Color(0.16, 0.3, 0.38))
			draw_circle(c, 0.38 * PX, Color(0.35, 0.8, 1.0, 0.55))
			draw_circle(c, 0.18 * PX, Color(0.8, 1.0, 1.0, 0.9))
			draw_texture_rect(light_tex, Rect2(c - Vector2(60, 60), Vector2(120, 120)), false, Color(0.3, 0.75, 1.0, 0.16))
		else:
			draw_circle(c, 0.55 * PX, Color("#1a2025"))
			draw_line(c - Vector2(0.35 * PX, 0.35 * PX), c + Vector2(0.35 * PX, 0.35 * PX), Color(0.5, 0.5, 0.5, 0.4), 2.0)


func _hull_stencils() -> void:
	draw_string(font, Vector2(10.0 * PX, 1.45 * PX), "SILLAGE · LF-07", HORIZONTAL_ALIGNMENT_LEFT, -1, 24, Color(0.75, 0.8, 0.82, 0.16))
	draw_string(font, Vector2(36.0 * PX, 1.45 * PX), "CARGO", HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color(0.75, 0.8, 0.82, 0.12))


func _draw_walls() -> void:
	for w in walls:
		var rect: Rect2 = w["rect"]
		var kind := String(w["kind"])
		draw_rect(rect.grow(7.0), Color(0, 0, 0, 0.18))
		if kind == "hull":
			_draw_hull_wall(rect)
		else:
			_draw_partition(rect)


func _draw_partition(rect: Rect2) -> void:
	draw_rect(rect, Color("#11161b"))
	draw_rect(rect.grow(-1.5), Color("#2b343d"))
	var horizontal := rect.size.x >= rect.size.y
	if horizontal:
		draw_line(Vector2(rect.position.x + 2, rect.position.y + 2), Vector2(rect.end.x - 2, rect.position.y + 2), Color(0.7, 0.8, 0.85, 0.18), 1.0)
		draw_line(Vector2(rect.position.x + 2, rect.end.y - 2), Vector2(rect.end.x - 2, rect.end.y - 2), Color(0, 0, 0, 0.55), 1.0)
		var x := rect.position.x + PX
		while x < rect.end.x:
			draw_line(Vector2(x, rect.position.y + 2), Vector2(x, rect.end.y - 2), Color(0, 0, 0, 0.25), 1.0)
			x += PX
	else:
		draw_line(Vector2(rect.position.x + 2, rect.position.y + 2), Vector2(rect.position.x + 2, rect.end.y - 2), Color(0.7, 0.8, 0.85, 0.18), 1.0)
		draw_line(Vector2(rect.end.x - 2, rect.position.y + 2), Vector2(rect.end.x - 2, rect.end.y - 2), Color(0, 0, 0, 0.55), 1.0)
		var y := rect.position.y + PX
		while y < rect.end.y:
			draw_line(Vector2(rect.position.x + 2, y), Vector2(rect.end.x - 2, y), Color(0, 0, 0, 0.25), 1.0)
			y += PX


func _draw_hull_wall(rect: Rect2) -> void:
	draw_rect(rect, Color("#0c1116"))
	draw_rect(rect.grow(-2.0), Color("#222b33"))
	var horizontal := rect.size.x >= rect.size.y
	var along := rect.size.x if horizontal else rect.size.y
	var n := int(along / (1.2 * PX))
	for i in n:
		var t := (i + 1) * 1.2 * PX
		if horizontal:
			draw_line(Vector2(rect.position.x + t, rect.position.y + 3), Vector2(rect.position.x + t, rect.end.y - 3), Color(0, 0, 0, 0.30), 2.0)
		else:
			draw_line(Vector2(rect.position.x + 3, rect.position.y + t), Vector2(rect.end.x - 3, rect.position.y + t), Color(0, 0, 0, 0.30), 2.0)
	# pipes and insulation
	if horizontal:
		draw_line(Vector2(rect.position.x, rect.position.y + rect.size.y * 0.35), Vector2(rect.end.x, rect.position.y + rect.size.y * 0.35), Color(0.7, 0.45, 0.25, 0.45), 3.0)
		draw_line(Vector2(rect.position.x, rect.position.y + rect.size.y * 0.68), Vector2(rect.end.x, rect.position.y + rect.size.y * 0.68), Color(0.3, 0.55, 0.65, 0.40), 2.0)
	else:
		draw_line(Vector2(rect.position.x + rect.size.x * 0.35, rect.position.y), Vector2(rect.position.x + rect.size.x * 0.35, rect.end.y), Color(0.7, 0.45, 0.25, 0.45), 3.0)
		draw_line(Vector2(rect.position.x + rect.size.x * 0.68, rect.position.y), Vector2(rect.position.x + rect.size.x * 0.68, rect.end.y), Color(0.3, 0.55, 0.65, 0.40), 2.0)
	draw_rect(rect, Color("#3a4650"), false, 1.0)


func _draw_wall_details() -> void:
	_bridge_window()
	for x in [11.5, 14.5, 22.0, 27.0]:
		_porthole(Vector2(x, 2.0) * PX, 7.0)
	for x in [13.0, 19.0, 26.0, 31.0]:
		_porthole(Vector2(x, 16.0) * PX, 7.0)
	_cargo_door()
	_airlock_outer()
	_wall_screens()


func _bridge_window() -> void:
	var r := _mrect(2.55, 5.0, 3.15, 13.0)
	draw_rect(r.grow(4), Color("#2a3540"))
	draw_rect(r, Color("#091820"))
	var rr := RandomNumberGenerator.new()
	rr.seed = 44
	for i in 26:
		draw_circle(r.position + Vector2(rr.randf() * r.size.x, rr.randf() * r.size.y), rr.randf_range(0.5, 1.4), Color(1, 1, 1, rr.randf_range(0.3, 0.8)))
	draw_circle(r.position + Vector2(r.size.x * 0.5, r.size.y * 0.35), 26.0, Color(0.3, 0.5, 0.65, 0.8))
	draw_circle(r.position + Vector2(r.size.x * 0.5 + 9, r.size.y * 0.35 + 5), 24.0, Color(0.03, 0.06, 0.08, 0.9))
	draw_line(r.position + Vector2(2, r.size.y * 0.7), r.end - Vector2(2, r.size.y * 0.2), Color(0.6, 0.9, 1.0, 0.15), 3.0)
	draw_rect(r, Color(0.4, 0.8, 0.9, 0.35), false, 1.5)


func _porthole(pos: Vector2, r: float) -> void:
	draw_circle(pos, r + 3.0, Color("#2a343c"))
	draw_circle(pos, r, Color("#07141b"))
	draw_circle(pos + Vector2(-r * 0.3, -r * 0.3), r * 0.25, Color(1, 1, 1, 0.5))
	draw_arc(pos, r + 3.0, 0, TAU, 24, Color(0.55, 0.65, 0.7, 0.6), 2.0)


func _cargo_door() -> void:
	var r := _mrect(35.0, 16.35, 43.0, 17.85)
	draw_rect(r, Color("#11171c"))
	draw_rect(r.grow(-4), Color("#2a343c"))
	draw_line(Vector2(r.get_center().x, r.position.y + 4), Vector2(r.get_center().x, r.end.y - 4), Color(0, 0, 0, 0.5), 2.0)
	for i in 3:
		draw_line(Vector2(r.position.x + 8, r.position.y + 10 + i * 14), Vector2(r.end.x - 8, r.position.y + 10 + i * 14), Color(0, 0, 0, 0.3), 2.0)
	draw_string(font, Vector2(r.position.x + 10, r.end.y - 8), "CARGO", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color(0.9, 0.8, 0.4, 0.35))
	draw_rect(r, Color(0.75, 0.6, 0.2, 0.35), false, 2.0)


func _airlock_outer() -> void:
	var r := _mrect(31.0, 16.35, 33.2, 17.85)
	draw_rect(r, Color("#151a1f"))
	draw_rect(r.grow(-3), Color("#303a42"))
	draw_circle(Vector2(r.get_center().x, r.get_center().y), 5.0, Color("#3a2a2a"))
	draw_circle(Vector2(r.get_center().x, r.get_center().y), 3.0, Color(0.9, 0.3, 0.25, 0.8))
	draw_rect(r, Color(0.6, 0.4, 0.3, 0.4), false, 1.5)


func _wall_screens() -> void:
	for p in [Vector2(12.0, 7.7), Vector2(20.0, 7.7), Vector2(28.0, 10.3), Vector2(14.0, 10.3)]:
		_panel(p * PX, Color("#4fb7c8"))
	# fire extinguisher
	var e := Vector2(11.2, 7.9) * PX
	draw_circle(e, 5.0, Color(0.55, 0.15, 0.12))
	draw_rect(Rect2(e - Vector2(2, 4), Vector2(4, 8)), Color(0.7, 0.2, 0.15))


func _draw_lights() -> void:
	var lights := [
		[Vector2(4.5, 9.0), 4.5, Color(0.55, 0.8, 1.0), 0.12],
		[Vector2(7.5, 6.0), 3.5, Color(0.55, 0.8, 1.0), 0.10],
		[Vector2(7.5, 12.0), 3.5, Color(0.55, 0.8, 1.0), 0.10],
		[Vector2(14.0, 5.0), 3.8, Color(1.0, 0.72, 0.45), 0.14],
		[Vector2(14.0, 13.0), 3.8, Color(1.0, 0.72, 0.45), 0.14],
		[Vector2(21.5, 5.0), 3.6, Color(0.6, 0.95, 0.85), 0.11],
		[Vector2(21.5, 13.0), 3.4, Color(0.55, 0.8, 1.0), 0.09],
		[Vector2(27.5, 4.5), 3.0, Color(0.5, 0.9, 0.7), 0.09],
		[Vector2(27.5, 13.0), 3.0, Color(0.4, 0.75, 0.95), 0.09],
		[Vector2(20.0, 9.0), 4.5, Color(0.55, 0.8, 1.0), 0.11],
		[Vector2(33.0, 4.0), 4.5, Color(0.9, 0.75, 0.55), 0.10],
		[Vector2(42.0, 4.0), 4.5, Color(0.9, 0.75, 0.55), 0.10],
		[Vector2(33.0, 14.0), 4.0, Color(0.9, 0.75, 0.55), 0.09],
		[Vector2(42.0, 14.0), 4.0, Color(0.9, 0.75, 0.55), 0.09],
		[Vector2(32.0, 13.5), 2.2, Color(0.95, 0.4, 0.3), 0.10],
		[Vector2(47.5, 5.0), 4.0, Color(1.0, 0.55, 0.3), 0.13],
		[Vector2(47.5, 13.0), 3.0, Color(0.55, 0.75, 0.9), 0.09],
		[Vector2(48.0, 9.0), 3.2, Color(0.55, 0.8, 1.0), 0.09],
		[Vector2(53.0, 4.0), 4.0, Color(1.0, 0.5, 0.25), 0.12],
		[Vector2(53.0, 13.0), 4.0, Color(1.0, 0.5, 0.25), 0.12],
		[Vector2(56.0, 9.0), 4.0, Color(0.35, 0.7, 1.0), 0.10],
	]
	for l in lights:
		var pos: Vector2 = l[0] * PX
		var radius: float = float(l[1]) * PX
		var col: Color = l[2]
		var alpha: float = l[3]
		draw_texture_rect(light_tex, Rect2(pos - Vector2(radius, radius), Vector2(radius * 2.0, radius * 2.0)), false, Color(col.r, col.g, col.b, alpha))


# ---------------------------------------------------------------- props

func _shadow_rect(rect: Rect2) -> void:
	draw_rect(Rect2(rect.position + Vector2(5, 7), rect.size), Color(0, 0, 0, 0.26))


func _console(rect: Rect2, screen_color: Color, text: String) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#20272e"))
	draw_rect(rect.grow(-3), Color("#303a44"))
	var sr := Rect2(rect.position + Vector2(8, 6), Vector2(rect.size.x * 0.58, rect.size.y - 14))
	draw_rect(sr.grow(2), Color("#0a0f13"))
	draw_rect(sr, Color(screen_color.r * 0.25, screen_color.g * 0.35, screen_color.b * 0.4, 1.0))
	for i in 4:
		var y := sr.position.y + 6 + i * 7
		var frac := 0.4 + 0.14 * i
		draw_line(Vector2(sr.position.x + 5, y), Vector2(sr.position.x + sr.size.x * frac, y), Color(screen_color.r, screen_color.g, screen_color.b, 0.8), 1.5)
	for i in 6:
		draw_circle(Vector2(rect.end.x - 10, rect.position.y + 10 + i * 7), 2.0, Color(0.4, 0.5, 0.55))
	draw_string(font, Vector2(rect.position.x + 6, rect.end.y - 5), text, HORIZONTAL_ALIGNMENT_LEFT, -1, 9, Color(1, 1, 1, 0.35))


func _seat(pos: Vector2, angle: float) -> void:
	draw_set_transform(pos, angle + PI * 0.5, Vector2.ONE)
	draw_circle(Vector2(0, 4), 11.0, Color(0, 0, 0, 0.25))
	draw_circle(Vector2.ZERO, 9.0, Color("#39424b"))
	draw_circle(Vector2.ZERO, 6.0, Color("#222930"))
	draw_rect(Rect2(-8, 6, 16, 5), Color("#4a555f"))
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _holo(pos: Vector2, r: float) -> void:
	draw_circle(pos, r + 6.0, Color(0, 0, 0, 0.25))
	draw_circle(pos, r, Color("#1b2a32"))
	draw_arc(pos, r, 0, TAU, 48, Color(0.35, 0.85, 0.95, 0.5), 2.0)
	draw_arc(pos, r * 0.7, 0, TAU, 40, Color(0.35, 0.85, 0.95, 0.25), 1.0)
	var p := pos + Vector2(0, -2)
	draw_polyline(PackedVector2Array([p + Vector2(-18, 0), p + Vector2(-8, -6), p + Vector2(10, -6), p + Vector2(18, 0), p + Vector2(10, 6), p + Vector2(-8, 6), p + Vector2(-18, 0)]), Color(0.4, 0.9, 1.0, 0.7), 1.2)
	draw_circle(pos, 3.0, Color(0.5, 0.9, 1.0, 0.8))


func _rack(rect: Rect2, blink: bool) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#1c2329"))
	draw_rect(rect.grow(-2), Color("#2a343d"))
	var y := rect.position.y + 6
	while y < rect.end.y - 4:
		draw_line(Vector2(rect.position.x + 5, y), Vector2(rect.end.x - 5, y), Color(0, 0, 0, 0.4), 2.0)
		y += 6
	for i in 4:
		var c := Color(0.35, 0.9, 0.55, 0.9)
		if blink and i % 2 == 1:
			c = Color(0.9, 0.45, 0.3, 0.9)
		draw_circle(Vector2(rect.end.x - 7, rect.position.y + 8 + i * 8), 1.6, c)


func _bunk(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#232a30"))
	draw_rect(rect.grow(-3), Color("#3d4a52"))
	draw_rect(Rect2(rect.position + Vector2(4, 4), Vector2(rect.size.x * 0.22, rect.size.y - 8)), Color("#aeb8ba"))
	draw_rect(Rect2(rect.position + Vector2(rect.size.x * 0.30, 4), Vector2(rect.size.x * 0.66, rect.size.y - 8)), Color("#5d6f78"))
	draw_line(Vector2(rect.position.x + rect.size.x * 0.30, 6), Vector2(rect.position.x + rect.size.x * 0.30, rect.end.y - 6), Color(0, 0, 0, 0.3), 2.0)
	draw_circle(Vector2(rect.position.x + 6, rect.position.y + 6), 2.0, Color(1, 0.85, 0.6, 0.7))


func _locker(rect: Rect2, color: Color) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#141a1f"))
	draw_rect(rect.grow(-2), color)
	var y := rect.position.y + 5
	while y < rect.end.y - 4:
		draw_line(Vector2(rect.position.x + 4, y), Vector2(rect.end.x - 4, y), Color(0, 0, 0, 0.28), 1.5)
		y += 5
	draw_rect(Rect2(rect.end.x - 7, rect.get_center().y - 4, 3, 8), Color(0.8, 0.85, 0.9, 0.5))


func _table(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#3a3029"))
	draw_rect(rect.grow(-3), Color("#5a4a3c"))
	draw_rect(rect, Color(0, 0, 0, 0.3), false, 1.5)
	draw_circle(rect.position + Vector2(rect.size.x * 0.3, rect.size.y * 0.4), 5.0, Color("#c9c2b0"))
	draw_circle(rect.position + Vector2(rect.size.x * 0.65, rect.size.y * 0.62), 4.0, Color("#8c9aa0"))
	draw_rect(Rect2(rect.position + Vector2(rect.size.x * 0.45, rect.size.y * 0.2), Vector2(12, 9)), Color("#1c252b"))


func _stool(pos: Vector2) -> void:
	draw_circle(pos + Vector2(2, 3), 7.0, Color(0, 0, 0, 0.25))
	draw_circle(pos, 6.0, Color("#4a555f"))
	draw_circle(pos, 3.0, Color("#2e363d"))


func _bench(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#2a2622"))
	draw_rect(rect.grow(-3), Color("#5a4136"))
	draw_rect(Rect2(rect.position + Vector2(3, 3), Vector2(rect.size.x - 6, rect.size.y * 0.3)), Color("#6d5043"))


func _galley(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#2b2f33"))
	draw_rect(rect.grow(-2), Color("#3b4249"))
	draw_rect(Rect2(rect.position + Vector2(8, 6), Vector2(rect.size.x * 0.25, rect.size.y - 12)), Color("#1a2228"))
	draw_rect(Rect2(rect.position + Vector2(8, 6), Vector2(rect.size.x * 0.25, rect.size.y - 12)), Color("#6a7a82"), false, 1.0)
	var c := rect.position + Vector2(rect.size.x * 0.55, rect.size.y * 0.5)
	draw_circle(c, 9.0, Color("#151a1e"))
	draw_arc(c, 6.0, 0, TAU, 20, Color(0.8, 0.4, 0.2, 0.6), 1.5)
	draw_arc(c, 3.0, 0, TAU, 16, Color(0.8, 0.4, 0.2, 0.6), 1.5)
	draw_rect(Rect2(rect.position + Vector2(rect.size.x * 0.72, 6), Vector2(rect.size.x * 0.2, rect.size.y - 12)), Color("#123039"))


func _fridge(rect: Rect2) -> void:
	_locker(rect, Color("#3d4750"))
	draw_rect(Rect2(rect.position + Vector2(6, 6), Vector2(rect.size.x - 12, rect.size.y - 12)), Color("#2b3a40"), false, 1.0)
	draw_circle(rect.get_center(), 3.0, Color(0.5, 0.85, 0.95, 0.6))


func _bed(rect: Rect2, color: Color) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#2a3238"))
	draw_rect(rect.grow(-3), Color("#4a5a62"))
	draw_rect(Rect2(rect.position + Vector2(6, 4), Vector2(rect.size.x - 12, rect.size.y - 8)), color)
	draw_rect(Rect2(rect.position + Vector2(6, 4), Vector2(rect.size.x * 0.2, rect.size.y - 8)), Color("#c9d2d4"))
	draw_line(Vector2(rect.position.x + rect.size.x * 0.32, 6), Vector2(rect.position.x + rect.size.x * 0.32, rect.end.y - 6), Color(0, 0, 0, 0.25), 1.5)


func _monitor(pos: Vector2, color: Color) -> void:
	draw_rect(Rect2(pos - Vector2(17, 10), Vector2(34, 20)), Color("#0a1014"))
	draw_rect(Rect2(pos - Vector2(15, 8), Vector2(30, 16)), Color(0.05, 0.15, 0.15))
	var pts := PackedVector2Array()
	for i in 15:
		var x := pos.x - 12.0 + i * 1.8
		var y := pos.y + (4.0 if i % 5 == 3 else 0.0)
		pts.append(Vector2(x, y))
	draw_polyline(pts, color, 1.2)


func _iv(pos: Vector2) -> void:
	draw_line(pos + Vector2(0, 10), pos + Vector2(0, -14), Color(0.6, 0.65, 0.7, 0.7), 2.0)
	draw_circle(pos + Vector2(0, -14), 4.0, Color(0.8, 0.9, 0.9, 0.5))
	draw_line(pos + Vector2(0, 4), pos + Vector2(8, 8), Color(0.6, 0.8, 0.8, 0.4), 1.0)


func _cage(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#151a1f"))
	draw_rect(rect.grow(-3), Color("#242b31"))
	var x := rect.position.x + 5
	while x < rect.end.x - 3:
		draw_line(Vector2(x, rect.position.y + 4), Vector2(x, rect.end.y - 4), Color(0.5, 0.55, 0.6, 0.5), 1.5)
		x += 6
	draw_rect(rect, Color(0.6, 0.6, 0.5, 0.4), false, 1.5)


func _crate(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#4a4032"))
	draw_rect(rect.grow(-2), Color("#5c4f3d"))
	draw_line(rect.position, rect.end, Color(0, 0, 0, 0.25), 2.0)
	draw_line(Vector2(rect.position.x, rect.end.y), Vector2(rect.end.x, rect.position.y), Color(0, 0, 0, 0.25), 2.0)
	draw_rect(rect, Color(0, 0, 0, 0.4), false, 1.0)


func _tank(pos: Vector2, r: float, color: Color, text: String) -> void:
	draw_circle(pos + Vector2(4, 6), r * 1.05, Color(0, 0, 0, 0.30))
	draw_circle(pos, r, Color("#11181d"))
	draw_circle(pos, r * 0.92, color)
	draw_arc(pos, r * 0.92, 0, TAU, 40, Color(1, 1, 1, 0.18), 2.0)
	draw_circle(pos, r * 0.62, color.darkened(0.18))
	draw_arc(pos, r * 0.62, -PI * 0.8, PI * 0.2, 20, Color(1, 1, 1, 0.20), 2.0)
	draw_line(pos + Vector2(-r * 0.92, -r * 0.2), pos + Vector2(r * 0.92, -r * 0.2), Color(0, 0, 0, 0.28), 2.0)
	draw_line(pos + Vector2(-r * 0.92, r * 0.3), pos + Vector2(r * 0.92, r * 0.3), Color(0, 0, 0, 0.28), 2.0)
	var gp := pos + Vector2(r * 0.45, -r * 0.45)
	draw_circle(gp, r * 0.18, Color("#0b1013"))
	draw_circle(gp, r * 0.13, Color(0.7, 0.9, 0.8, 0.7))
	draw_string(font, pos + Vector2(-r, r + 12), text, HORIZONTAL_ALIGNMENT_CENTER, r * 2.0, 8, Color(1, 1, 1, 0.30))


func _empty_mount(pos: Vector2, r: float) -> void:
	draw_circle(pos, r, Color("#141a1f"))
	draw_arc(pos, r, 0, TAU, 40, Color(0.6, 0.55, 0.3, 0.5), 2.0)
	draw_arc(pos, r * 0.7, 0, TAU, 32, Color(0.4, 0.4, 0.4, 0.35), 1.0)
	for i in 6:
		var a := i * TAU / 6.0
		draw_circle(pos + Vector2.from_angle(a) * r * 0.85, 2.0, Color(0.5, 0.5, 0.5, 0.5))
	draw_string(font, pos + Vector2(-r, 5), "LIBRE", HORIZONTAL_ALIGNMENT_CENTER, r * 2.0, 8, Color(0.9, 0.8, 0.4, 0.35))


func _thruster(pos: Vector2, r: float) -> void:
	draw_circle(pos, r * 1.08, Color(0, 0, 0, 0.35))
	draw_circle(pos, r, Color("#1b2228"))
	draw_arc(pos, r * 0.95, 0, TAU, 48, Color(0.45, 0.55, 0.6, 0.8), 3.0)
	for i in 3:
		draw_arc(pos, r * (0.75 - i * 0.14), 0, TAU, 40, Color(0.4, 0.5, 0.55, 0.6), 2.0)
	draw_circle(pos, r * 0.42, Color("#0d1216"))
	draw_circle(pos, r * 0.3, Color(0.35, 0.75, 0.9, 0.75))
	draw_circle(pos, r * 0.16, Color(0.7, 0.95, 1.0, 0.9))


func _reactor(pos: Vector2, r: float) -> void:
	draw_circle(pos + Vector2(5, 7), r * 1.15, Color(0, 0, 0, 0.35))
	draw_circle(pos, r * 1.1, Color("#10161b"))
	draw_circle(pos, r, Color("#2a333a"))
	for i in 12:
		var a := i * TAU / 12.0
		draw_line(pos + Vector2.from_angle(a) * r * 0.95, pos + Vector2.from_angle(a) * r * 1.25, Color(0.4, 0.5, 0.55, 0.55), 3.0)
	draw_arc(pos, r * 0.92, 0, TAU, 48, Color(0.5, 0.65, 0.7, 0.7), 3.0)
	draw_circle(pos, r * 0.68, Color("#121a20"))
	draw_circle(pos, r * 0.48, Color(0.25, 0.65, 0.8, 0.35))
	draw_circle(pos, r * 0.3, Color(0.45, 0.9, 1.0, 0.55))
	draw_circle(pos, r * 0.14, Color(0.85, 1.0, 1.0, 0.95))
	draw_arc(pos, r * 0.55, 0, TAU, 40, Color(0.5, 0.9, 1.0, 0.5), 2.0)


func _generator(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#20262c"))
	draw_rect(rect.grow(-2), Color("#333c44"))
	for i in 5:
		draw_line(Vector2(rect.position.x + 5, rect.position.y + 7 + i * 6), Vector2(rect.end.x - 5, rect.position.y + 7 + i * 6), Color(0, 0, 0, 0.3), 1.5)
	draw_rect(Rect2(rect.position + Vector2(6, 6), Vector2(16, 10)), Color("#123039"))
	draw_circle(rect.end - Vector2(10, 10), 2.0, Color(0.4, 0.9, 0.6, 0.8))


func _exchanger(rect: Rect2, active: bool) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#20262c"))
	draw_rect(rect.grow(-3), Color("#2c343b"))
	var x := rect.position.x + 8
	while x < rect.end.x - 6:
		var col := Color(0.9, 0.45, 0.2, 0.65)
		if not active:
			col = Color(0.4, 0.4, 0.4, 0.4)
		draw_line(Vector2(x, rect.position.y + 6), Vector2(x, rect.end.y - 6), col, 3.0)
		x += 10
	if active:
		draw_circle(rect.get_center(), rect.size.x * 0.28, Color(0.95, 0.4, 0.15, 0.12))


func _workbench(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#3a3631"))
	draw_rect(rect.grow(-2), Color("#4b463f"))
	draw_line(rect.position + Vector2(6, 8), rect.position + Vector2(rect.size.x * 0.4, 8), Color(0.6, 0.65, 0.7, 0.7), 1.5)
	draw_circle(rect.position + Vector2(rect.size.x * 0.65, rect.size.y * 0.5), 3.0, Color(0.7, 0.55, 0.3, 0.7))


func _filter(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#253036"))
	draw_rect(rect.grow(-2), Color("#34444b"))
	for i in 4:
		draw_line(Vector2(rect.position.x + 6 + i * 7, rect.position.y + 4), Vector2(rect.position.x + 6 + i * 7, rect.end.y - 4), Color(0.4, 0.7, 0.75, 0.35), 2.0)


func _pump(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#252c33"))
	draw_rect(rect.grow(-2), Color("#333d45"))
	draw_circle(rect.get_center(), rect.size.y * 0.28, Color("#18242a"))
	draw_arc(rect.get_center(), rect.size.y * 0.28, 0, TAU, 20, Color(0.4, 0.7, 0.8, 0.5), 2.0)


func _scrubber(rect: Rect2) -> void:
	_shadow_rect(rect)
	draw_rect(rect, Color("#20282a"))
	draw_rect(rect.grow(-2), Color("#2e3a3b"))
	for i in 3:
		draw_line(Vector2(rect.position.x + 5, rect.position.y + 6 + i * 6), Vector2(rect.end.x - 5, rect.position.y + 6 + i * 6), Color(0, 0, 0, 0.3), 1.5)
	draw_circle(rect.end - Vector2(8, 8), 2.0, Color(0.4, 0.9, 0.55, 0.8))


func _panel(pos: Vector2, color: Color) -> void:
	draw_rect(Rect2(pos - Vector2(9, 6), Vector2(18, 12)), Color("#0a1014"))
	draw_rect(Rect2(pos - Vector2(7, 4), Vector2(14, 8)), Color(color.r, color.g, color.b, 0.7))


func _container(rect: Rect2, id: String) -> void:
	draw_rect(Rect2(rect.position + Vector2(6, 8), rect.size), Color(0, 0, 0, 0.30))
	draw_rect(rect, Color("#26343a"))
	draw_rect(rect.grow(-3), Color("#31434a"))
	var x := rect.position.x + 8
	while x < rect.end.x - 6:
		draw_line(Vector2(x, rect.position.y + 5), Vector2(x, rect.end.y - 5), Color(0, 0, 0, 0.18), 1.5)
		x += 8
	draw_rect(Rect2(rect.position.x + 4, rect.position.y + rect.size.y * 0.45, rect.size.x - 8, 6), Color(0.75, 0.6, 0.18, 0.8))
	draw_rect(Rect2(rect.position.x + 8, rect.position.y + 8, 30, 16), Color("#d9d5c6"))
	draw_string(font, Vector2(rect.position.x + 11, rect.position.y + 20), id, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("#182024"))
	for p in [rect.position, Vector2(rect.end.x - 12, rect.position.y), Vector2(rect.position.x, rect.end.y - 12), rect.end - Vector2(12, 12)]:
		draw_rect(Rect2(p, Vector2(12, 12)), Color("#1a2226"))
	draw_rect(rect, Color(0, 0, 0, 0.55), false, 1.0)


func _free_place(rect: Rect2, label: String) -> void:
	draw_rect(rect, Color(0, 0, 0, 0.10))
	var step := 18.0
	var x := rect.position.x
	while x < rect.end.x:
		draw_line(Vector2(x, rect.position.y), Vector2(minf(x + 10, rect.end.x), rect.position.y), Color(0.8, 0.7, 0.3, 0.35), 2.0)
		draw_line(Vector2(x, rect.end.y), Vector2(minf(x + 10, rect.end.x), rect.end.y), Color(0.8, 0.7, 0.3, 0.35), 2.0)
		x += step
	var y := rect.position.y
	while y < rect.end.y:
		draw_line(Vector2(rect.position.x, y), Vector2(rect.position.x, minf(y + 10, rect.end.y)), Color(0.8, 0.7, 0.3, 0.35), 2.0)
		draw_line(Vector2(rect.end.x, y), Vector2(rect.end.x, minf(y + 10, rect.end.y)), Color(0.8, 0.7, 0.3, 0.35), 2.0)
		y += step
	draw_string(font, rect.get_center() + Vector2(-rect.size.x * 0.5, 8), "PLACE LIBRE · " + label, HORIZONTAL_ALIGNMENT_CENTER, rect.size.x, 14, Color(0.9, 0.8, 0.4, 0.35))


func _pipe(a: Vector2, b: Vector2, color: Color, width: float) -> void:
	draw_line(a, b, Color(0, 0, 0, 0.35), width + 2.0)
	draw_line(a, b, color, width)


func _crane() -> void:
	var z0 := 5.9 * PX
	var z1 := 10.2 * PX
	draw_line(Vector2(33.0 * PX, z0), Vector2(44.0 * PX, z0), Color(0.5, 0.55, 0.6, 0.35), 4.0)
	draw_line(Vector2(33.0 * PX, z1), Vector2(44.0 * PX, z1), Color(0.5, 0.55, 0.6, 0.35), 4.0)
	var x := 37.4 * PX
	draw_line(Vector2(x, z0), Vector2(x, z1), Color(0.45, 0.5, 0.55, 0.30), 8.0)
	draw_rect(Rect2(x - 10, (z0 + z1) * 0.5 - 8, 20, 16), Color(0.55, 0.6, 0.65, 0.30))
	draw_line(Vector2(x, (z0 + z1) * 0.5), Vector2(x, (z0 + z1) * 0.5 + 34), Color(0, 0, 0, 0.35), 2.0)
	draw_circle(Vector2(x, (z0 + z1) * 0.5 + 38), 5.0, Color(0.6, 0.5, 0.2, 0.4))


func _hazard(rect: Rect2) -> void:
	draw_rect(rect, Color("#161616"))
	var poly := PackedVector2Array([rect.position, Vector2(rect.end.x, rect.position.y), rect.end, Vector2(rect.position.x, rect.end.y)])
	var step := 16.0
	var x := rect.position.x - rect.size.y
	while x < rect.end.x + rect.size.y:
		var a := Vector2(x, rect.end.y)
		var b := Vector2(x + rect.size.y, rect.position.y)
		var segs := Geometry2D.clip_polyline_with_polygon(PackedVector2Array([a, b]), poly)
		for seg in segs:
			draw_polyline(seg, Color(0.78, 0.62, 0.18, 0.75), 6.0)
		x += step


func _cross(rect: Rect2, color: Color) -> void:
	var t := minf(rect.size.x, rect.size.y) * 0.28
	draw_rect(Rect2(rect.get_center() - Vector2(t * 0.5, rect.size.y * 0.45), Vector2(t, rect.size.y * 0.9)), color)
	draw_rect(Rect2(rect.get_center() - Vector2(rect.size.x * 0.45, t * 0.5), Vector2(rect.size.x * 0.9, t)), color)


func _radiation(rect: Rect2) -> void:
	var c := rect.get_center()
	var r := minf(rect.size.x, rect.size.y) * 0.34
	draw_circle(c, r * 1.25, Color(0.85, 0.7, 0.2, 0.06))
	for i in 3:
		var a := -PI * 0.5 + i * TAU / 3.0
		var p1 := c + Vector2.from_angle(a - 0.45) * r * 0.35
		var p2 := c + Vector2.from_angle(a - 0.18) * r
		var p3 := c + Vector2.from_angle(a + 0.18) * r
		var p4 := c + Vector2.from_angle(a + 0.45) * r * 0.35
		draw_colored_polygon(PackedVector2Array([p1, p2, p3, p4]), Color(0.85, 0.7, 0.2, 0.16))
	draw_circle(c, r * 0.16, Color(0.85, 0.7, 0.2, 0.2))
