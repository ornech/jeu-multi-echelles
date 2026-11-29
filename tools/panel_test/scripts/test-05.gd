extends Control
## Throwaway trial: a vessel deck plan assembled from the catalogue JSON.
## The recipe below belongs to the client; every count and every room comes
## from the data. Nothing here is durable and nothing touches the client
## or the server.

const ShipData := preload("res://scripts/ship_data.gd")

const DESIGN := Vector2(1280, 800)
const HULL := Rect2(140, 250, 1000, 300)
const SHIP_SCALE := 1.12

const HULL_POINTS := [
	Vector2(140, 330), Vector2(230, 250), Vector2(1110, 250), Vector2(1140, 280),
	Vector2(1140, 520), Vector2(1110, 550), Vector2(230, 550), Vector2(140, 470),
]
const DECK_POINTS := [
	Vector2(158, 332), Vector2(238, 268), Vector2(1102, 268), Vector2(1124, 292),
	Vector2(1124, 508), Vector2(1102, 532), Vector2(238, 532), Vector2(158, 468),
]

const C_BG := Color("#050a10")
const C_BG2 := Color("#0b141c")
const C_HULL := Color("#2b333a")
const C_HULL_EDGE := Color("#59666e")
const C_DECK := Color("#0f161c")
const C_ROOM := Color("#1a232b")
const C_ROOM_EDGE := Color("#46545e")
const C_WALL := Color("#4a5a64")
const C_TEXT := Color("#dbe5e9")
const C_MUTED := Color("#82949d")
const C_DIM := Color("#5d6d76")
const C_CYAN := Color("#63c8d8")
const C_AMBER := Color("#e0a34a")
const C_GREEN := Color("#78ce9b")
const C_RED := Color("#d96b5f")
const C_WHITE := Color("#eef5f7")

const SYS_FR := {
	"reactor": "Réacteur à fusion",
	"thruster": "Propulseur",
	"fuel_tank": "Réservoir",
	"generator": "Générateur",
	"radiator": "Radiateur",
	"recycler": "Recycleur",
	"antenna": "Antenne",
	"flight_computer": "Ordinateur de vol",
	"airlock_control": "Contrôle de sas",
}
const MODULE_FR := {"hold": "Soute", "infirmary": "Infirmerie"}
const CLASS_FR := {"light_freighter": "CARGO LÉGER"}
const SCREEN_FR := {
	"propulsion": "PROPULSION",
	"navigation": "NAVIGATION",
	"communications": "COMM",
	"cargo": "CARGO",
}

## Normalised hull anchors per sorte: where the client puts each element.
const RECIPE := {
	"reactor": {"anchors": [Vector2(0.76, 0.50)]},
	"thruster": {"anchors": [
		Vector2(0.94, 0.30), Vector2(0.94, 0.70),
		Vector2(0.94, 0.43), Vector2(0.94, 0.57),
	]},
	"fuel_tank": {"anchors": [Vector2(0.72, 0.30), Vector2(0.72, 0.70)]},
	"generator": {"anchors": [Vector2(0.70, 0.50)]},
	"radiator": {"anchors": [Vector2(0.74, 0.50)]},
	"recycler": {"anchors": [Vector2(0.35, 0.70)]},
	"antenna": {"anchors": [Vector2(0.06, 0.50)]},
	"flight_computer": {"anchors": [Vector2(0.175, 0.50)]},
	"airlock_control": {"anchors": [Vector2(0.55, 0.06)]},
}

const MODULE_RECIPE := {
	"hold": {"anchor": Vector2(0.60, 0.50)},
	"infirmary": {"anchor": Vector2(0.33, 0.30)},
}
const EMPTY_MODULE_PLACES := [Vector2(0.40, 0.82), Vector2(0.46, 0.82)]

const ROOMS := {
	"navigation": {"rect": Rect2(250, 300, 110, 200), "label": "PASSERELLE"},
	"sensors_comms": {"rect": Rect2(250, 272, 110, 22), "label": "CAPTEURS"},
	"medical": {"rect": Rect2(380, 275, 120, 90), "label": "MÉDICAL"},
	"security": {"rect": Rect2(380, 380, 120, 55), "label": "SÉCURITÉ"},
	"life_support": {"rect": Rect2(380, 450, 120, 75), "label": "VIE"},
	"cargo": {"rect": Rect2(520, 285, 250, 230), "label": "SOUTE"},
	"power": {"rect": Rect2(790, 285, 140, 230), "label": "ÉNERGIE"},
	"propulsion": {"rect": Rect2(950, 285, 160, 230), "label": "PROPULSION"},
}

var data := ShipData.new()
var error := ""
var elapsed := 0.0
var shot_path := ""

var show_labels := true
var show_decor := true
var show_grid := true
var show_empty := true

var hits: Array = []
var hot_hit := {}
var hover_override := Vector2(-1, -1)
var stars: Array = []
var wear: Array = []
var floor_marks: Array = []
var grain: Array = []
var dust: Array = []
var rng := RandomNumberGenerator.new()


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	var root := ProjectSettings.globalize_path("res://").path_join("../..").simplify_path()
	var data_at := args.find("--data")
	if data_at >= 0 and data_at + 1 < args.size():
		root = args[data_at + 1]
	error = data.load_files(root)
	rng.seed = hash(String(data.class_data.get("id", "vessel")))
	_make_stars()
	_make_wear()
	_make_dust()
	_make_grain()
	var at := args.find("--shot")
	if at >= 0 and at + 1 < args.size():
		shot_path = args[at + 1]
	var hover := args.find("--hover")
	if hover >= 0 and hover + 1 < args.size():
		var parts := args[hover + 1].split(",")
		if parts.size() == 2:
			hover_override = Vector2(parts[0].to_float(), parts[1].to_float())
	get_window().size = Vector2i(int(DESIGN.x), int(DESIGN.y))
	queue_redraw()


func _process(delta: float) -> void:
	elapsed += delta
	_update_hot()
	if not shot_path.is_empty() and elapsed >= 0.9:
		_save_shot()
	queue_redraw()


func _unhandled_key_input(event: InputEvent) -> void:
	if not event.pressed or event.echo:
		return
	match event.keycode:
		KEY_L:
			show_labels = not show_labels
		KEY_D:
			show_decor = not show_decor
		KEY_G:
			show_grid = not show_grid
		KEY_E:
			show_empty = not show_empty
	queue_redraw()


func _save_shot() -> void:
	var img := get_viewport().get_texture().get_image()
	if img == null:
		push_error("maquette : aucune image de viewport")
		get_tree().quit()
		return
	var err := img.save_png(shot_path)
	print("maquette : capture ", shot_path, " erreur=", err)
	get_tree().quit()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), C_BG)
	var s := minf(size.x / DESIGN.x, size.y / DESIGN.y)
	var off := (size - DESIGN * s) * 0.5
	draw_set_transform(off, 0.0, Vector2.ONE * s)
	hits.clear()
	_background()
	if not error.is_empty():
		_text(Vector2(40, 110), "MAQUETTE : " + error, 18, C_RED)
		draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
		return
	var c := HULL.get_center()
	draw_set_transform(off + c * s * (1.0 - SHIP_SCALE), 0.0, Vector2.ONE * (s * SHIP_SCALE))
	_hull()
	_deck()
	_rooms()
	_props()
	_clutter()
	_systems()
	_modules()
	_effects()
	draw_set_transform(off, 0.0, Vector2.ONE * s)
	_vignette()
	_annotations()
	_hud()
	_tooltip()
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


# --- layers -------------------------------------------------------------

func _background() -> void:
	for i in range(40):
		var t := float(i) / 39.0
		draw_rect(Rect2(0, i * 20, DESIGN.x, 21), C_BG.lerp(C_BG2, t))

	_night_circle(Vector2(340, 180), 260, Color(0.15, 0.25, 0.35, 0.07))
	_night_circle(Vector2(980, 650), 320, Color(0.30, 0.18, 0.12, 0.06))
	_night_circle(Vector2(700, 420), 440, Color(0.10, 0.20, 0.25, 0.04))

	# distant planet, upper right: a lit crescent over a dark disk
	var pc := Vector2(1195, 170)
	_glow(pc + Vector2(-16, -12), 44, Color(0.30, 0.50, 0.55, 0.06))
	draw_circle(pc, 48, Color("#3a5e64"))
	draw_circle(pc + Vector2(8, 6), 47, Color("#0a1218"))
	draw_arc(pc, 49, PI * 0.75, PI * 1.45, 30, Color(0.55, 0.75, 0.80, 0.35), 1.5)

	for i in range(stars.size()):
		var st: Dictionary = stars[i]
		var tw := 0.30 + 0.60 * absf(sin(elapsed * float(st["speed"]) + float(st["phase"])))
		var col := Color(st["color"], float(st["alpha"]) * tw)
		draw_circle(st["pos"], float(st["r"]), col)
		if float(st["r"]) > 1.25:
			var p: Vector2 = st["pos"]
			draw_line(p - Vector2(3, 0), p + Vector2(3, 0), Color(col, col.a * 0.45), 1.0)
			draw_line(p - Vector2(0, 3), p + Vector2(0, 3), Color(col, col.a * 0.45), 1.0)


func _hull() -> void:
	var pts := PackedVector2Array(HULL_POINTS)
	var shadow := PackedVector2Array()
	for p in pts:
		shadow.append(p + Vector2(10, 14))
	draw_colored_polygon(shadow, Color(0, 0, 0, 0.5))
	draw_colored_polygon(pts, C_HULL)
	for i in range(12):
		draw_rect(Rect2(230, 250 + i * 12, 880, 13), Color(1.0, 0.97, 0.92, 0.010 * (1.0 - float(i) / 11.0)))
	for i in range(8):
		draw_rect(Rect2(230, 420 + i * 16, 880, 17), Color(0, 0, 0, 0.018 * float(i) / 7.0))
	var edge := pts.duplicate()
	edge.append(pts[0])
	draw_polyline(edge, C_HULL_EDGE, 2.0, true)
	draw_polyline(PackedVector2Array([pts[0], pts[1], pts[2]]), Color(0.58, 0.66, 0.70, 0.55), 1.5, true)
	draw_polyline(PackedVector2Array([pts[0], pts[7], pts[6]]), Color(0.58, 0.66, 0.70, 0.30), 1.0, true)

	for x in [360, 520, 780, 940]:
		draw_line(Vector2(x, 252), Vector2(x, 548), Color(0.04, 0.06, 0.08, 0.55), 2.0)
	for y in [330, 470]:
		draw_line(Vector2(150, y), Vector2(1135, y), Color(0.04, 0.06, 0.08, 0.45), 1.5)
	for x in [360, 520, 780, 940]:
		for y in range(270, 541, 30):
			draw_circle(Vector2(x + 4, y), 1.4, Color(0.07, 0.09, 0.11, 0.85))

	for w in wear:
		draw_line(w["a"], w["b"], Color(1, 1, 1, w["alpha"]), 1.0)

	# engine glow behind the stern
	if data.qty("thruster") > 0:
		_glow(Vector2(1150, 400), 62, Color(0.95, 0.55, 0.22, 0.05))


func _deck() -> void:
	var pts := PackedVector2Array(DECK_POINTS)
	draw_colored_polygon(pts, C_DECK)
	var edge := pts.duplicate()
	edge.append(pts[0])
	draw_polyline(edge, Color(0.02, 0.03, 0.04, 0.95), 3.0, true)

	if show_grid:
		for x in range(240, 1121, 20):
			draw_line(Vector2(x, 270), Vector2(x, 530), Color(0.12, 0.16, 0.19, 0.50), 1.0)
		for y in range(270, 531, 20):
			draw_line(Vector2(240, y), Vector2(1120, y), Color(0.12, 0.16, 0.19, 0.50), 1.0)

	draw_line(Vector2(238, 270), Vector2(1120, 270), Color(0, 0, 0, 0.55), 7.0)
	draw_line(Vector2(238, 530), Vector2(1120, 530), Color(0, 0, 0, 0.55), 7.0)


func _rooms() -> void:
	var cats: Dictionary = data.class_data.get("categories", {})
	for key in ROOMS:
		if key == "heat_rejection" or key == "structure_armor":
			continue
		if not bool(cats.get(key, false)):
			continue
		var room: Dictionary = ROOMS[key]
		var r: Rect2 = room["rect"]
		var tint := 0.010 * float(abs(hash(key)) % 4)
		_panel(r, C_ROOM.lightened(tint), C_ROOM_EDGE, 3.0)
		for x in range(int(r.position.x) + 12, int(r.end.x) - 6, 16):
			draw_line(Vector2(x, r.position.y + 4), Vector2(x, r.end.y - 4), Color(1, 1, 1, 0.028), 1.0)
		for y in range(int(r.position.y) + 12, int(r.end.y) - 6, 16):
			draw_line(Vector2(r.position.x + 4, y), Vector2(r.end.x - 4, y), Color(1, 1, 1, 0.028), 1.0)
		draw_rect(Rect2(r.position + Vector2(2, 2), Vector2(r.size.x - 4, 9)), Color(1.0, 0.94, 0.84, 0.045))
		draw_rect(Rect2(Vector2(r.position.x + 2, r.end.y - 9), Vector2(r.size.x - 4, 7)), Color(0, 0, 0, 0.14))
		draw_line(r.position + Vector2(2, 2), Vector2(r.end.x - 2, r.position.y + 2), Color(0, 0, 0, 0.40), 2.0)
		draw_line(Vector2(r.position.x + 2, r.position.y + 2), Vector2(r.position.x + 2, r.end.y - 2), Color(0, 0, 0, 0.30), 2.0)
		# doorway on the central spine
		if r.position.y < 390.0 and r.end.y > 410.0:
			draw_rect(Rect2(r.position.x - 3, 394, 6, 12), C_DECK)
			draw_rect(Rect2(r.end.x - 3, 394, 6, 12), C_DECK)
		if show_labels:
			var at := r.position + Vector2(7, 15)
			if r.size.y < 30.0:
				at = r.position + Vector2(0, -5)
			_text(at, String(room["label"]), 9, C_DIM)
		# corner ticks
		var tick := 5.0
		draw_line(r.position, r.position + Vector2(tick, 0), C_WALL, 1.5)
		draw_line(r.position, r.position + Vector2(0, tick), C_WALL, 1.5)
		draw_line(Vector2(r.end.x, r.position.y), Vector2(r.end.x - tick, r.position.y), C_WALL, 1.5)
		draw_line(Vector2(r.end.x, r.position.y), Vector2(r.end.x, r.position.y + tick), C_WALL, 1.5)
		draw_line(Vector2(r.position.x, r.end.y), Vector2(r.position.x + tick, r.end.y), C_WALL, 1.5)
		draw_line(Vector2(r.position.x, r.end.y), Vector2(r.position.x, r.end.y - tick), C_WALL, 1.5)
		draw_line(r.end, r.end - Vector2(tick, 0), C_WALL, 1.5)
		draw_line(r.end, r.end - Vector2(0, tick), C_WALL, 1.5)


## Immersive but cosmetic: furniture, pipes, lights. None of it claims to be
## a world object; the deck plan studies the look.
func _props() -> void:
	# structural frames between compartments
	for x in [370.0, 510.0, 780.0, 940.0]:
		draw_line(Vector2(x, 270), Vector2(x, 530), Color(0, 0, 0, 0.28), 4.0)
		draw_line(Vector2(x + 2, 270), Vector2(x + 2, 530), Color(1, 1, 1, 0.035), 1.0)

	for m in floor_marks:
		draw_line(m["a"], m["b"], Color(1, 1, 1, m["alpha"]), 1.0)

	# warm ceiling lights, one per room
	for p in [
		Vector2(305, 318), Vector2(440, 292), Vector2(440, 470),
		Vector2(600, 305), Vector2(640, 305), Vector2(860, 305), Vector2(1030, 305),
	]:
		_glow(p, 34, Color(1.0, 0.86, 0.60, 0.045))
		draw_circle(p, 2.2, Color(1.0, 0.92, 0.76, 0.90))

	# bridge: cockpit window, consoles, seats
	draw_colored_polygon(PackedVector2Array([
		Vector2(250, 340), Vector2(270, 352), Vector2(270, 448), Vector2(250, 460),
	]), Color(0.12, 0.32, 0.40, 0.55))
	draw_polyline(PackedVector2Array([
		Vector2(250, 340), Vector2(270, 352), Vector2(270, 448), Vector2(250, 460),
	]), Color(0.40, 0.62, 0.68, 0.65), 1.0, true)
	draw_rect(Rect2(256, 392, 13, 16), Color(0.25, 0.70, 0.80, 0.30))
	_glow(Vector2(262, 400), 16, Color(0.30, 0.80, 0.90, 0.10))
	draw_arc(Vector2(262, 400), 5, 0, TAU, 12, Color(0.40, 0.90, 1.00, 0.55), 1.0)
	draw_line(Vector2(262, 400), Vector2(266, 396), Color(0.55, 1.00, 1.00, 0.65), 1.0)
	for i in range(3):
		draw_rect(Rect2(298, 312 + i * 18, 24, 8), Color("#2a363c"))
		draw_rect(Rect2(298, 312 + i * 18, 24, 8), Color("#4d5d66"), false, 1.0)
		draw_rect(Rect2(300, 314 + i * 18, 20, 3), Color(0.30, 0.80, 0.85, 0.55))
	for i in range(2):
		draw_circle(Vector2(292, 380 + i * 34), 7, Color("#232d33"))
		draw_arc(Vector2(292, 380 + i * 34), 7, 0, TAU, 16, Color("#4d5d66"), 1.0, true)

	# medical: two beds and a monitor
	draw_rect(Rect2(452, 284, 20, 7), Color("#1d262b"))
	draw_rect(Rect2(452, 284, 20, 7), Color("#4d5d66"), false, 1.0)
	draw_polyline(PackedVector2Array([
		Vector2(454, 288), Vector2(458, 288), Vector2(460, 286),
		Vector2(462, 290), Vector2(464, 288), Vector2(470, 288),
	]), Color(0.55, 1.0, 0.75, 0.65), 1.0)
	for i in range(2):
		var br := Rect2(390, 292 + i * 32, 42, 14)
		draw_rect(br, Color("#4a5a62"))
		draw_rect(Rect2(br.position, Vector2(9, br.size.y)), Color("#687a82"))
		draw_rect(Rect2(br.position + Vector2(12, 2), Vector2(24, 10)), Color("#8c9ca3"))

	# security: locked cabinet
	draw_rect(Rect2(460, 392, 26, 18), Color("#332a2a"))
	draw_rect(Rect2(460, 392, 26, 18), Color("#6a4b4b"), false, 1.2)
	draw_circle(Vector2(481, 401), 1.8, C_RED)

	# life support: gas bottles
	for i in range(2):
		var c := Vector2(398 + i * 26, 500)
		draw_circle(c, 8, Color("#263732"))
		draw_arc(c, 8, 0, TAU, 16, Color("#6fa07f"), 1.5, true)
		draw_circle(c, 1.8, C_GREEN)
	draw_line(Vector2(424, 500), Vector2(470, 500), Color("#4f7a61"), 2.0)

	# cargo: crates along the wall
	for i in range(3):
		var cr := Rect2(526, 400 + i * 26, 22, 18)
		draw_rect(cr, Color("#35434a"))
		draw_rect(cr, Color("#5d6d76"), false, 1.0)
		draw_line(cr.position + Vector2(4, 4), cr.position + Vector2(18, 4), Color(0.40, 0.48, 0.52, 0.7), 1.0)
	# crane trolley over the hold
	draw_rect(Rect2(676, 332, 16, 10), Color("#5a4a30"))
	draw_line(Vector2(684, 342), Vector2(684, 352), Color("#8a6a3f"), 1.0)
	draw_circle(Vector2(684, 354), 2, Color("#8a6a3f"))

	# power conduits
	draw_polyline(PackedVector2Array([
		Vector2(905, 420), Vector2(935, 420), Vector2(935, 470), Vector2(1064, 470),
	]), Color(0.45, 0.65, 0.65, 0.28), 2.0, true)
	draw_polyline(PackedVector2Array([
		Vector2(905, 380), Vector2(935, 380), Vector2(935, 338), Vector2(1064, 338),
	]), Color(0.45, 0.65, 0.65, 0.22), 2.0, true)

	# propulsion frame, engine feed and engine console
	draw_line(Vector2(1042, 296), Vector2(1042, 504), Color("#3a464d"), 4.0)
	for ey in [340.0, 460.0]:
		draw_line(Vector2(1042, ey), Vector2(1094, ey), Color("#3a464d"), 3.0)
		draw_circle(Vector2(1050, ey), 2.0, Color("#6a7a82"))
	draw_polyline(PackedVector2Array([
		Vector2(880, 470), Vector2(930, 470), Vector2(930, 490), Vector2(1040, 490),
	]), Color(0.55, 0.45, 0.30, 0.55), 2.0, true)
	draw_rect(Rect2(972, 496, 22, 10), Color("#2a363c"))
	draw_rect(Rect2(974, 498, 18, 4), Color(0.30, 0.80, 0.85, 0.50))

	# running lights: red to port, green to starboard, slow blink
	var blink := 0.55 + 0.45 * sin(elapsed * 3.2)
	_glow(Vector2(1128, 258), 12, Color(1.0, 0.30, 0.25, 0.10 * blink))
	draw_circle(Vector2(1128, 258), 2.2, Color(1.0, 0.35, 0.30, 0.85 * blink))
	_glow(Vector2(1128, 542), 12, Color(0.40, 1.0, 0.60, 0.10 * blink))
	draw_circle(Vector2(1128, 542), 2.2, Color(0.45, 1.0, 0.65, 0.85 * blink))


func _clutter() -> void:
	# cargo loading hatch on the top hull band
	var hatch := Rect2(600, 252, 170, 16)
	draw_rect(hatch, Color("#222a2f"))
	draw_rect(hatch, Color("#5a686f"), false, 1.0)
	draw_line(
		Vector2(hatch.get_center().x, hatch.position.y + 1),
		Vector2(hatch.get_center().x, hatch.end.y - 1),
		Color("#12181c"), 2.0
	)
	for cx in [601.0, 768.0]:
		for cy in [253.0, 264.0]:
			draw_circle(Vector2(cx, cy), 1.6, Color("#6d7a80"))
	# airlock hazard band
	for i in range(4):
		var x := 676.0 + i * 6.0
		draw_line(Vector2(x, 264), Vector2(x + 8, 252), Color(0.82, 0.62, 0.22, 0.55), 2.0)
	# hull vents
	for vx in [310.0, 1000.0]:
		for i in range(4):
			draw_line(Vector2(vx, 256 + i * 4), Vector2(vx + 30, 256 + i * 4), Color(0.35, 0.42, 0.46, 0.35), 1.0)

	# pipes along the longitudinal walls
	for y in [276.0, 522.0]:
		draw_line(Vector2(250, y), Vector2(1100, y), Color("#3d4a51"), 3.0)
		draw_line(Vector2(250, y + 3), Vector2(1100, y + 3), Color("#2a343a"), 2.0)
		for x in range(280, 1100, 80):
			draw_rect(Rect2(x, y - 2, 4, 9), Color("#58666e"))
	# central walkway marking
	for x in range(370, 950, 44):
		draw_line(Vector2(x, 400), Vector2(x + 20, 400), Color(0.78, 0.66, 0.34, 0.10), 6.0)
	# vents and lockers
	for p in [Vector2(272, 480), Vector2(1000, 302), Vector2(830, 302)]:
		for i in range(3):
			draw_line(p + Vector2(0, i * 3), p + Vector2(12, i * 3), Color(0.35, 0.42, 0.46, 0.5), 1.0)
	for i in range(3):
		draw_rect(Rect2(253, 322 + i * 24, 9, 17), Color("#334047"))
		draw_rect(Rect2(253, 322 + i * 24, 9, 17), Color("#4d5d66"), false, 1.0)
	_text(Vector2(258, 524), "LF-04", 11, Color(0.58, 0.63, 0.65, 0.30))


func _systems() -> void:
	for sys in data.systems:
		var rec: Dictionary = RECIPE.get(String(sys["sorte"]), {})
		var anchors: Array = rec.get("anchors", [Vector2(0.5, 0.5)])
		var mounted := int(sys["qty"])
		var total := int(data.slots.get(String(sys["sorte"]), 0))
		var title := String(SYS_FR.get(String(sys["sorte"]), sys["label"]))
		var detail := _sys_detail(sys)
		var source := "préréglage %s · %s" % [data.preset.get("id", ""), sys["id"]]
		for i in range(mounted):
			var p := _anchor(anchors[i % anchors.size()])
			_draw_system(sys, p, i)
			if String(sys["sorte"]) == "radiator":
				_add_hit(Rect2(820, 250, 180, 16), title, detail, source)
				_add_hit(Rect2(820, 534, 180, 16), title, detail, source)
			else:
				var hs: float = 17.0 if String(sys["sorte"]) in ["thruster", "fuel_tank"] else 24.0
				_add_hit(Rect2(p - Vector2(hs, hs), Vector2(hs, hs) * 2.0), title, detail, source)
		if show_empty:
			var free := total - mounted
			for i in range(free):
				var p := _anchor(anchors[(mounted + i) % anchors.size()])
				_draw_empty(p)
				_add_hit(
					Rect2(p - Vector2(15, 15), Vector2(30, 30)),
					"Place libre",
					"%s — emplacement non monté" % title,
					"emplacements de la classe : %d" % total
				)
		if show_labels and String(sys["sorte"]) in ["antenna", "flight_computer", "recycler", "airlock_control"]:
			var p := _anchor(anchors[0])
			_text_c(p + Vector2(0, 28), String(SYS_FR.get(String(sys["sorte"]), "")), 8, C_DIM)


func _modules() -> void:
	for m in data.modules:
		var rec: Dictionary = MODULE_RECIPE.get(String(m["id"]), {})
		var p := _anchor(rec.get("anchor", Vector2(0.5, 0.5)))
		var title := String(MODULE_FR.get(String(m["id"]), m["label"]))
		var detail := _module_detail(m)
		var source := "préréglage %s · module %s" % [data.preset.get("id", ""), m["id"]]
		if String(m["id"]) == "hold":
			_draw_hold(p)
			_add_hit(Rect2(556, 316, 198, 168), title, detail, source)
		elif String(m["id"]) == "infirmary":
			_draw_infirmary(p)
			_add_hit(Rect2(p - Vector2(30, 27), Vector2(60, 54)), title, detail, source)
		else:
			draw_circle(p, 14, C_MUTED)
			_add_hit(Rect2(p - Vector2(18, 18), Vector2(36, 36)), title, detail, source)
	if show_empty:
		var used := 0
		for m in data.modules:
			if MODULE_RECIPE.has(String(m["id"])):
				used += 1
		for i in range(int(data.module_places) - used):
			var p := _anchor(EMPTY_MODULE_PLACES[i % EMPTY_MODULE_PLACES.size()])
			_draw_empty(p)
			_add_hit(
				Rect2(p - Vector2(16, 16), Vector2(32, 32)),
				"Place libre",
				"place de module non occupée",
				"places de module de la classe : %d" % int(data.module_places)
			)
			if show_labels:
				_text_c(p + Vector2(0, 22), "LIBRE", 8, C_DIM)


func _effects() -> void:
	if show_decor:
		for d in dust:
			var p: Vector2 = d["pos"] + Vector2(sin(elapsed * float(d["speed"]) + float(d["phase"])) * 6.0, 0)
			draw_circle(p, float(d["r"]), Color(0.75, 0.85, 0.90, float(d["alpha"])))
		var scan_y := 275.0 + fmod(elapsed * 24.0, 250.0)
		draw_line(Vector2(240, scan_y), Vector2(1120, scan_y), Color(0.4, 0.9, 1.0, 0.055), 2.0)
		_glow(Vector2(740, 400), 90, Color(0.90, 0.70, 0.35, 0.035))
		_glow(Vector2(490, 340), 46, Color(0.80, 0.90, 1.00, 0.05))
		_glow(Vector2(300, 300), 240, Color(0.25, 0.45, 0.60, 0.025))
		_glow(Vector2(1050, 420), 210, Color(0.95, 0.55, 0.25, 0.030))


func _vignette() -> void:
	for i in range(10):
		var a := 0.035 * float(10 - i)
		draw_rect(Rect2(0, i * 4, DESIGN.x, 4), Color(0, 0, 0, a))
		draw_rect(Rect2(0, DESIGN.y - (i + 1) * 4, DESIGN.x, 4), Color(0, 0, 0, a))
		draw_rect(Rect2(i * 4, 0, 4, DESIGN.y), Color(0, 0, 0, a))
		draw_rect(Rect2(DESIGN.x - (i + 1) * 4, 0, 4, DESIGN.y), Color(0, 0, 0, a))
	for g in grain:
		draw_rect(Rect2(g["pos"], Vector2(1, 1)), Color(1, 1, 1, g["a"]))


func _annotations() -> void:
	var m10 := HULL.size.x * SHIP_SCALE / data.dimensions.x * 10.0
	draw_line(Vector2(60, 690), Vector2(60 + m10, 690), Color("#8fa0a8"), 2.0)
	draw_line(Vector2(60, 684), Vector2(60, 696), Color("#8fa0a8"), 2.0)
	draw_line(Vector2(60 + m10, 684), Vector2(60 + m10, 696), Color("#8fa0a8"), 2.0)
	_text(Vector2(60, 680), "10 m", 10, C_MUTED)

	draw_line(Vector2(1008, 690), Vector2(1122, 690), Color("#8fa0a8"), 2.0)
	draw_colored_polygon(
		PackedVector2Array([Vector2(1124, 690), Vector2(1111, 684), Vector2(1111, 696)]),
		Color("#8fa0a8")
	)
	_text(Vector2(1028, 680), "AXE DE POUSSÉE", 10, C_MUTED)

	_text(Vector2(60, 650), "TRAME : RECETTE CLIENT · COMPTES : data/catalogue", 10, Color(0.45, 0.52, 0.56, 0.9))


func _hud() -> void:
	draw_rect(Rect2(0, 0, DESIGN.x, 78), Color(0.02, 0.035, 0.05, 0.94))
	draw_line(Vector2(0, 78), Vector2(DESIGN.x, 78), Color(0.18, 0.24, 0.28), 1.0)
	_text_shadow(Vector2(28, 44), "SILLAGE", 26, Color("#e8d4b4"))
	var cls := String(data.class_data.get("id", ""))
	_text(Vector2(160, 42), "PLAN DE PONT · " + String(CLASS_FR.get(cls, "VAISSEAU")), 16, C_TEXT)
	var crew: Dictionary = data.class_data.get("informations", {}).get("equipage", {})
	_text(
		Vector2(160, 62),
		"%d × %d m · équipage %d–%d · %d catégories" % [
			int(data.dimensions.x), int(data.dimensions.y),
			int(crew.get("minimum", 0)), int(crew.get("maximum", 0)),
			(data.class_data.get("categories", {}) as Dictionary).size(),
		],
		10, C_DIM
	)
	_text_r(1252, 38, "T+ " + _clock(), 16, C_TEXT)
	draw_circle(Vector2(1098, 32), 4, C_GREEN)
	_text_r(1252, 60, "COQUE NOMINALE", 10, C_GREEN)

	draw_rect(Rect2(0, 718, DESIGN.x, 82), Color(0.02, 0.035, 0.05, 0.96))
	draw_line(Vector2(0, 718), Vector2(DESIGN.x, 718), Color(0.18, 0.24, 0.28), 1.0)
	var counts := [
		["PROPULSEURS", "%d/%d" % [data.qty("thruster"), int(data.slots.get("thruster", 0))]],
		["RÉSERVOIRS", "%d/%d" % [data.qty("fuel_tank"), int(data.slots.get("fuel_tank", 0))]],
		["MODULES", "%d/%d" % [data.modules.size(), int(data.module_places)]],
		["CAISSONS", "%d" % int(data.cabinets)],
	]
	var x := 28.0
	for c in counts:
		_text(Vector2(x, 744), c[0], 10, C_MUTED)
		_text(Vector2(x, 772), c[1], 20, C_TEXT)
		x += 150.0
	draw_line(Vector2(640, 730), Vector2(640, 788), Color(0.18, 0.24, 0.28), 1.0)
	_text(Vector2(660, 744), "L libellés · D décor · G grille · E places libres", 11, C_MUTED)
	_text(Vector2(660, 768), "Lecture : classe, préréglage, modules, équipements — aucun fichier modifié", 10, C_DIM)
	_text_r(1252, 744, "MAQUETTE JETABLE", 10, C_AMBER)
	_text_r(1252, 768, "SOURCE : data/catalogue", 10, C_DIM)


func _tooltip() -> void:
	if hot_hit.is_empty():
		return
	var p := _mouse_design() + Vector2(18, 18)
	var w := 320.0
	p.x = minf(p.x, DESIGN.x - w - 12)
	p.y = minf(p.y, DESIGN.y - 92)
	draw_rect(Rect2(p, Vector2(w, 74)), Color(0.03, 0.05, 0.07, 0.97))
	draw_rect(Rect2(p, Vector2(w, 74)), Color(0.30, 0.40, 0.46), false, 1.0)
	_text(p + Vector2(10, 21), String(hot_hit["title"]), 13, C_TEXT)
	_text(p + Vector2(10, 40), String(hot_hit["detail"]), 10, C_MUTED)
	_text(p + Vector2(10, 58), String(hot_hit["source"]), 9, C_DIM)


# --- icons --------------------------------------------------------------

func _draw_system(sys: Dictionary, p: Vector2, index: int) -> void:
	match String(sys["sorte"]):
		"reactor":
			_icon_reactor(p)
		"thruster":
			_icon_thruster(p, index)
		"fuel_tank":
			_icon_tank(p)
		"generator":
			_icon_generator(p)
		"radiator":
			_icon_radiator(p)
		"recycler":
			_icon_recycler(p)
		"antenna":
			_icon_antenna(p)
		"flight_computer":
			_icon_computer(p)
		"airlock_control":
			_icon_airlock(p)
		_:
			draw_circle(p, 8, C_MUTED)


func _icon_reactor(p: Vector2) -> void:
	var pulse := 0.5 + 0.5 * sin(elapsed * 2.0)
	_glow(p, 44, Color(0.35, 0.75, 0.85, 0.14 + 0.06 * pulse))
	draw_circle(p, 25, Color("#162329"))
	draw_arc(p, 23, 0, TAU, 40, Color("#4c7c86"), 2.0, true)
	draw_circle(p, 12, Color(0.35, 0.85, 0.95, 0.28))
	draw_circle(p, 6, Color(0.75, 0.95, 1.0, 0.85))
	for i in range(6):
		var a := elapsed * 0.6 + i * TAU / 6.0
		draw_line(p + Vector2(cos(a), sin(a)) * 14, p + Vector2(cos(a), sin(a)) * 20, Color(0.35, 0.75, 0.85, 0.6), 1.5)


func _icon_thruster(p: Vector2, index: int) -> void:
	var body := PackedVector2Array([
		p + Vector2(-14, -12), p + Vector2(6, -8), p + Vector2(6, 8), p + Vector2(-14, 12),
	])
	draw_colored_polygon(body, Color("#2b353b"))
	var edge := body.duplicate()
	edge.append(body[0])
	draw_polyline(edge, Color("#5a6a73"), 1.5, true)
	draw_circle(p, 3, Color("#0d1114"))
	var flicker := 0.75 + 0.25 * sin(elapsed * 18.0 + index)
	var plume := PackedVector2Array([
		p + Vector2(8, -7),
		p + Vector2(8 + 44 * flicker, -18 * flicker),
		p + Vector2(8 + 72 * flicker, 0),
		p + Vector2(8 + 44 * flicker, 18 * flicker),
		p + Vector2(8, 7),
	])
	draw_colored_polygon(plume, Color(0.95, 0.55, 0.20, 0.16))
	draw_colored_polygon(PackedVector2Array([
		p + Vector2(8, -4), p + Vector2(8 + 30 * flicker, 0), p + Vector2(8, 4),
	]), Color(0.85, 0.92, 1.0, 0.70))
	_glow(p + Vector2(10, 0), 24, Color(0.95, 0.60, 0.25, 0.40))


func _icon_tank(p: Vector2) -> void:
	draw_rect(Rect2(p - Vector2(11, 20), Vector2(22, 40)), Color("#243038"))
	draw_rect(Rect2(p - Vector2(11, 20), Vector2(22, 40)), Color("#53646d"), false, 1.5)
	for i in range(3):
		draw_line(p + Vector2(-7, -12 + i * 8), p + Vector2(7, -12 + i * 8), Color(0.30, 0.40, 0.45, 0.65), 1.0)
	draw_line(p + Vector2(-7, 14), p + Vector2(7, 14), Color("#6fb7c4"), 2.0)


func _icon_generator(p: Vector2) -> void:
	draw_rect(Rect2(p - Vector2(15, 15), Vector2(30, 30)), Color("#28343a"))
	draw_rect(Rect2(p - Vector2(15, 15), Vector2(30, 30)), Color("#56676f"), false, 1.5)
	for i in range(4):
		draw_line(p + Vector2(-10, -9 + i * 6), p + Vector2(10, -9 + i * 6), Color(0.20, 0.28, 0.32, 0.85), 1.5)
	draw_circle(p + Vector2(9, -9), 2.2, Color(1.0, 0.72, 0.25, 0.9))


func _icon_radiator(_p: Vector2) -> void:
	for y in [258.0, 542.0]:
		draw_rect(Rect2(820, y - 7, 180, 14), Color("#2a3439"))
		draw_rect(Rect2(820, y - 7, 180, 14), Color("#6b5a45"), false, 1.0)
		for i in range(9):
			var x := 826.0 + i * 20.0
			draw_line(Vector2(x, y - 5), Vector2(x, y + 5), Color(0.85, 0.55, 0.25, 0.55), 1.0)
		for i in range(3):
			var a := 0.06 + 0.04 * sin(elapsed * 2.0 + i)
			draw_line(Vector2(820, y + (i - 1) * 3), Vector2(1000, y + (i - 1) * 3), Color(1.0, 0.55, 0.20, a), 4.0)
	if show_labels:
		_text(Vector2(850, 248), "RADIATEUR", 8, C_DIM)


func _icon_recycler(p: Vector2) -> void:
	draw_circle(p, 13, Color("#22302c"))
	draw_arc(p, 13, 0, TAU, 20, Color("#4f7a61"), 2.0, true)
	draw_arc(p, 8, elapsed, elapsed + 4.2, 16, Color("#7fce9a"), 2.0, true)
	draw_circle(p, 3, Color("#7fce9a"))


func _icon_antenna(p: Vector2) -> void:
	draw_arc(p + Vector2(0, 4), 15, PI + 0.5, TAU - 0.5, 20, Color("#6f8a96"), 2.0, true)
	draw_line(p + Vector2(0, 4), p + Vector2(0, -14), Color("#6f8a96"), 1.5)
	draw_circle(p + Vector2(0, -15), 2, Color("#9fd8e4"))
	var sweep := sin(elapsed * 1.6) * 0.6
	draw_line(
		p + Vector2(0, 4),
		p + Vector2(cos(-PI / 2.0 + sweep) * 15.0, 4.0 + sin(-PI / 2.0 + sweep) * 15.0),
		Color(0.6, 0.9, 1.0, 0.35), 1.0
	)


func _icon_computer(p: Vector2) -> void:
	draw_rect(Rect2(p - Vector2(12, 9), Vector2(24, 18)), Color("#202c33"))
	draw_rect(Rect2(p - Vector2(10, 7), Vector2(20, 10)), Color(0.25, 0.75, 0.80, 0.65))
	draw_line(p + Vector2(-8, 6), p + Vector2(8, 6), Color(0.6, 0.7, 0.75, 0.5), 1.0)


func _icon_airlock(p: Vector2) -> void:
	draw_circle(p, 11, Color("#28333a"))
	draw_arc(p, 11, 0, TAU, 20, Color("#7c8b93"), 2.0, true)
	draw_line(p + Vector2(-7, 0), p + Vector2(7, 0), Color("#a7b4ba"), 2.0)
	draw_line(p + Vector2(0, -7), p + Vector2(0, 7), Color("#a7b4ba"), 2.0)
	draw_circle(p + Vector2(9, -9), 2, Color(0.4, 0.9, 0.6, 0.9))


func _draw_hold(_p: Vector2) -> void:
	var r := Rect2(560, 320, 190, 160)
	draw_rect(Rect2(r.position + Vector2(7, 9), r.size), Color(0, 0, 0, 0.35))
	draw_rect(r, Color("#1b2329"))
	draw_rect(r, Color("#4a5a63"), false, 2.0)
	draw_line(Vector2(r.position.x + 8, r.position.y + 18), Vector2(r.end.x - 8, r.position.y + 18), Color("#8a6a3f"), 3.0)
	for i in range(int(data.cabinets)):
		var col := i % 2
		var row := i / 2
		var cr := Rect2(r.position + Vector2(18 + col * 78, 40 + row * 54), Vector2(66, 42))
		draw_rect(cr, Color("#2a363c"))
		draw_rect(cr, Color("#5c6f78"), false, 1.5)
		for k in range(3):
			draw_line(cr.position + Vector2(8 + k * 20, 6), cr.position + Vector2(8 + k * 20, cr.size.y - 6), Color(0.2, 0.26, 0.3, 0.9), 2.0)
		_text(cr.position + Vector2(6, 14), "C%d" % (i + 1), 9, Color(0.7, 0.8, 0.85, 0.8))
	if show_labels:
		_text(Vector2(r.position.x + 8, r.end.y - 7), "SOUTE · %d CAISSONS" % int(data.cabinets), 8, Color(0.65, 0.74, 0.78, 0.8))


func _draw_infirmary(p: Vector2) -> void:
	var r := Rect2(p - Vector2(26, 22), Vector2(52, 44))
	draw_rect(Rect2(r.position + Vector2(5, 7), r.size), Color(0, 0, 0, 0.30))
	draw_rect(r, Color("#232b2e"))
	draw_rect(r, Color("#6f7f86"), false, 1.5)
	_glow(p, 30, Color(0.85, 0.95, 1.0, 0.16))
	draw_rect(Rect2(p - Vector2(4, 12), Vector2(8, 24)), Color(0.85, 0.95, 1.0, 0.85))
	draw_rect(Rect2(p - Vector2(12, 4), Vector2(24, 8)), Color(0.85, 0.95, 1.0, 0.85))
	draw_rect(Rect2(r.position + Vector2(5, 5), Vector2(16, 9)), Color("#3d4b52"))
	if show_labels:
		_text_c(p - Vector2(0, 32), "INFIRMERIE", 8, C_DIM)


func _draw_empty(p: Vector2) -> void:
	draw_arc(p, 12, 0, TAU, 24, Color(0.45, 0.55, 0.60, 0.42), 1.0, true)
	draw_line(p + Vector2(-5, -5), p + Vector2(5, 5), Color(0.45, 0.55, 0.60, 0.28), 1.0)
	draw_line(p + Vector2(-5, 5), p + Vector2(5, -5), Color(0.45, 0.55, 0.60, 0.28), 1.0)


# --- helpers ------------------------------------------------------------

func _anchor(v: Vector2) -> Vector2:
	return HULL.position + Vector2(v.x * HULL.size.x, v.y * HULL.size.y)


func _add_hit(rect: Rect2, title: String, detail: String, source: String) -> void:
	hits.append({"rect": rect, "title": title, "detail": detail, "source": source})


func _sys_detail(sys: Dictionary) -> String:
	var mounted := int(sys["qty"])
	var total := int(data.slots.get(String(sys["sorte"]), 0))
	var verb := "monté" if mounted == 1 else "montés"
	var out := "%d %s sur %d · %s" % [mounted, verb, total, _kg(int(sys["mass"]))]
	var screen := String(sys["screen"])
	if not screen.is_empty():
		out += " · écran " + String(SCREEN_FR.get(screen, screen.to_upper()))
	return out


func _module_detail(m: Dictionary) -> String:
	var out := _kg(int(m["mass"]))
	if int(m["capacity"]) > 0:
		out += " · capacité " + _group(int(m["capacity"]))
	var screen := String(m["screen"])
	if not screen.is_empty():
		out += " · écran " + String(SCREEN_FR.get(screen, screen.to_upper()))
	return out


func _make_stars() -> void:
	stars.clear()
	var colors := [Color("#9fc7dc"), Color("#e8dcc8"), Color("#ffffff")]
	for i in range(200):
		stars.append({
			"pos": Vector2(rng.randf_range(0, DESIGN.x), rng.randf_range(0, DESIGN.y)),
			"r": rng.randf_range(0.5, 1.8),
			"alpha": rng.randf_range(0.15, 0.70),
			"speed": rng.randf_range(0.3, 1.2),
			"phase": rng.randf_range(0, TAU),
			"color": colors[i % colors.size()],
		})


func _make_wear() -> void:
	wear.clear()
	floor_marks.clear()
	for i in range(28):
		var a := Vector2(rng.randf_range(160, 1120), rng.randf_range(260, 540))
		wear.append({
			"a": a,
			"b": a + Vector2(rng.randf_range(4, 26), rng.randf_range(-3, 3)),
			"alpha": rng.randf_range(0.02, 0.05),
		})
	for i in range(70):
		var a := Vector2(rng.randf_range(250, 1110), rng.randf_range(275, 525))
		floor_marks.append({
			"a": a,
			"b": a + Vector2(rng.randf_range(3, 14), rng.randf_range(-0.5, 0.5)),
			"alpha": rng.randf_range(0.012, 0.035),
		})


func _make_dust() -> void:
	dust.clear()
	for i in range(46):
		dust.append({
			"pos": Vector2(rng.randf_range(240, 1120), rng.randf_range(270, 530)),
			"r": rng.randf_range(0.6, 1.4),
			"alpha": rng.randf_range(0.04, 0.14),
			"speed": rng.randf_range(0.3, 1.5),
			"phase": rng.randf_range(0, TAU),
		})


func _make_grain() -> void:
	grain.clear()
	for i in range(360):
		grain.append({
			"pos": Vector2(rng.randf_range(0, DESIGN.x), rng.randf_range(0, DESIGN.y)),
			"a": rng.randf_range(0.008, 0.024),
		})


func _panel(r: Rect2, fill: Color, edge: Color, c: float) -> void:
	var pts := _chamfer(r, c)
	draw_colored_polygon(pts, fill)
	var line := pts.duplicate()
	line.append(pts[0])
	draw_polyline(line, edge, 1.5, true)


func _chamfer(r: Rect2, c: float) -> PackedVector2Array:
	return PackedVector2Array([
		r.position + Vector2(c, 0), Vector2(r.end.x - c, r.position.y),
		Vector2(r.end.x, r.position.y + c), Vector2(r.end.x, r.end.y - c),
		Vector2(r.end.x - c, r.end.y), Vector2(r.position.x + c, r.end.y),
		Vector2(r.position.x, r.end.y - c), Vector2(r.position.x, r.position.y + c),
	])


func _glow(center: Vector2, radius: float, base: Color) -> void:
	for i in range(7):
		var t := 1.0 - float(i) / 7.0
		draw_circle(center, radius * t, Color(base, base.a * (0.10 + 0.90 * (1.0 - t))))


func _night_circle(center: Vector2, radius: float, color: Color) -> void:
	for i in range(5):
		var t := 1.0 - float(i) / 5.0
		draw_circle(center, radius * t, Color(color, color.a * (1.0 - t * 0.7)))


func _update_hot() -> void:
	var p := _mouse_ship()
	hot_hit = {}
	for h in hits:
		var r: Rect2 = h["rect"]
		if r.has_point(p):
			hot_hit = h


func _mouse_ship() -> Vector2:
	if hover_override.x >= 0.0:
		return hover_override
	var p := _mouse_design()
	var c := HULL.get_center()
	return c + (p - c) / SHIP_SCALE


func _mouse_design() -> Vector2:
	if hover_override.x >= 0.0:
		return HULL.get_center() + (hover_override - HULL.get_center()) * SHIP_SCALE
	var s := minf(size.x / DESIGN.x, size.y / DESIGN.y)
	var off := (size - DESIGN * s) * 0.5
	return (get_local_mouse_position() - off) / s


func _clock() -> String:
	var t := int(elapsed) + 18 * 3600 + 42 * 60 + 16
	var h := int(t / 3600.0) % 24
	var m := int(t / 60.0) % 60
	var s := t % 60
	return "%02d:%02d:%02d" % [h, m, s]


func _kg(n: int) -> String:
	return _group(n) + " kg"


func _group(n: int) -> String:
	var s := str(absi(n))
	var out := ""
	var count := 0
	for i in range(s.length() - 1, -1, -1):
		out = s.substr(i, 1) + out
		count += 1
		if count % 3 == 0 and i > 0:
			out = " " + out
	return out


func _text(pos: Vector2, text: String, font_size: int, color: Color) -> void:
	draw_string(ThemeDB.fallback_font, pos, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)


func _text_shadow(pos: Vector2, text: String, font_size: int, color: Color) -> void:
	draw_string(ThemeDB.fallback_font, pos + Vector2(1, 2), text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, Color(0, 0, 0, 0.6))
	draw_string(ThemeDB.fallback_font, pos, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)


func _text_c(pos: Vector2, text: String, font_size: int, color: Color) -> void:
	var w := ThemeDB.fallback_font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	draw_string(ThemeDB.fallback_font, pos - Vector2(w * 0.5, 0), text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)


func _text_r(right_x: float, y: float, text: String, font_size: int, color: Color) -> void:
	var w := ThemeDB.fallback_font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	draw_string(ThemeDB.fallback_font, Vector2(right_x - w, y), text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
