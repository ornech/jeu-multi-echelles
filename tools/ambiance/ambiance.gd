extends Node2D
## Throwaway study: sound and light alone, in a top-down room.
## No world rule is evaluated here and no world fact is produced.
## The ship state is a simulated projection (see _reactor): in the game it
## comes from the server, and the client only displays it.

const PX := 42.0
const ROOM := Vector2(22.0, 12.0)
const WALL := 1.0
const SONS := "res://sons/"

const WARM := Color(1.0, 0.85, 0.64)
const COLD := Color(0.78, 0.85, 0.96)
const SCREEN := Color(0.35, 0.84, 0.92)
const AMBER := Color(1.0, 0.62, 0.18)

const FLOOR := Color("#161b20")
const WALL_COL := Color("#2a3239")

var t := 0.0
var shot_path := ""
var shot_at := 3.0
var movie := false
var stop_at := -1.0
var thumped := false

var pool_l1: Sprite2D
var pool_l2: Sprite2D
var pool_screen: Sprite2D
var pool_alert: Sprite2D

var hum: AudioStreamPlayer
var hum2: AudioStreamPlayer
var elec: AudioStreamPlayer
var choc: AudioStreamPlayer

var e1 := 0.0
var e2 := 0.0
var screen_e := 0.0
var alert := 0.0


func _ready() -> void:
	_parse_args()
	RenderingServer.set_default_clear_color(Color("#07090b"))
	get_window().size = Vector2i(960, 540)
	_build()


func _parse_args() -> void:
	var args := OS.get_cmdline_user_args()
	for i in range(args.size()):
		match args[i]:
			"--shot":
				if i + 1 < args.size():
					shot_path = args[i + 1]
			"--at":
				if i + 1 < args.size():
					shot_at = float(args[i + 1])
			"--movie":
				movie = true
			"--stop":
				if i + 1 < args.size():
					stop_at = float(args[i + 1])


func _build() -> void:
	var cam := Camera2D.new()
	cam.position = Vector2(480.0, 270.0)
	cam.enabled = true
	add_child(cam)

	pool_l1 = _pool(Vector2(6.5, 5.5), 5.5)
	pool_l2 = _pool(Vector2(15.4, 5.2), 5.0)
	pool_screen = _pool(Vector2(2.7, 6.0), 2.6)
	pool_alert = _pool(Vector2(10.7, 10.5), 7.0, Vector2(7.0, 0.9))

	hum = _loop_player("engineCircular_002")
	hum2 = _loop_player("engineCircular_004")
	elec = _loop_player("computerNoise_000")
	choc = AudioStreamPlayer.new()
	choc.stream = load(SONS + "lowFrequency_explosion_000.ogg")
	choc.volume_db = -14.0
	choc.pitch_scale = 0.62
	add_child(choc)


func _pool(pos: Vector2, radius: float, ellipse := Vector2.ONE) -> Sprite2D:
	var grad := Gradient.new()
	grad.offsets = PackedFloat32Array([0.0, 0.16, 0.55, 1.0])
	grad.colors = PackedColorArray([
		Color(1, 1, 1, 0.72), Color(1, 1, 1, 0.42), Color(1, 1, 1, 0.12),
		Color(1, 1, 1, 0.0),
	])
	var tex := GradientTexture2D.new()
	tex.gradient = grad
	tex.width = 256
	tex.height = 256
	tex.fill = GradientTexture2D.FILL_RADIAL
	tex.fill_from = Vector2(0.5, 0.5)
	tex.fill_to = Vector2(1.0, 0.5)
	var s := Sprite2D.new()
	s.texture = tex
	var mat := CanvasItemMaterial.new()
	mat.blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	s.material = mat
	s.position = pos * PX
	s.scale = Vector2(
		radius * 2.0 * PX * ellipse.x / 256.0,
		radius * 2.0 * PX * ellipse.y / 256.0
	)
	s.modulate = Color(0, 0, 0, 0)
	add_child(s)
	return s


func _loop_player(sound: String) -> AudioStreamPlayer:
	var src: AudioStreamOggVorbis = load(SONS + sound + ".ogg")
	var stream: AudioStreamOggVorbis = src.duplicate()
	stream.loop = true
	var p := AudioStreamPlayer.new()
	p.stream = stream
	p.volume_db = -60.0
	add_child(p)
	p.play()
	return p


func _process(delta: float) -> void:
	t += delta
	_update_ambience(delta)
	queue_redraw()
	if shot_path != "" and t >= shot_at:
		_save_shot()
	if movie and t >= (stop_at if stop_at > 0.0 else 30.2):
		get_tree().quit()


func _save_shot() -> void:
	var path := shot_path
	shot_path = ""
	await RenderingServer.frame_post_draw
	var img := get_viewport().get_texture().get_image()
	img.save_png(path)
	get_tree().quit()


## Simulated projection: the reactor falls to 60 % from 10 s to 21.5 s.
## In the game this value comes from the server.
func _reactor() -> float:
	if t < 10.0:
		return 1.0
	if t < 10.8:
		return lerpf(1.0, 0.6, (t - 10.0) / 0.8)
	if t < 21.5:
		return 0.6
	if t < 23.5:
		return lerpf(0.6, 1.0, (t - 21.5) / 2.0)
	return 1.0


func _update_ambience(delta: float) -> void:
	var r := _reactor()
	var cold := clampf(1.0 - r, 0.0, 1.0)
	var fade := clampf(t / 1.0, 0.0, 1.0)

	e1 = (0.12 + 0.88 * pow(r, 1.8)) * _flicker(0.0)
	e2 = (0.10 + 0.90 * pow(r, 1.7)) * _flicker(1.0)
	screen_e = (0.25 + 0.75 * r) * (1.0 - 0.04 * _hash(int(t * 6.0)))

	var tint := WARM.lerp(COLD, cold * 0.9)
	pool_l1.modulate = Color(tint.r, tint.g, tint.b, 0.85 * e1)
	pool_l2.modulate = Color(tint.r, tint.g, tint.b, 0.80 * e2)
	pool_screen.modulate = Color(SCREEN.r, SCREEN.g, SCREEN.b, 0.55 * screen_e)

	alert = 0.0
	if t >= 9.9 and t < 22.0:
		alert = clampf((t - 9.9) / 0.6, 0.0, 1.0)
		alert *= 1.0 - clampf((t - 20.8) / 1.2, 0.0, 1.0)
	pool_alert.modulate = Color(AMBER.r, AMBER.g, AMBER.b, 0.30 * alert)

	hum.volume_db = lerpf(-60.0, -11.0 - 7.0 * cold, fade)
	hum2.volume_db = lerpf(-60.0, -20.0 - 6.0 * cold, fade)
	elec.volume_db = lerpf(-60.0, -26.0 + 5.0 * cold, fade)
	hum.pitch_scale = move_toward(hum.pitch_scale, 1.0 - 0.22 * cold, delta * 0.3)
	hum2.pitch_scale = move_toward(hum2.pitch_scale, 1.0 - 0.18 * cold, delta * 0.3)

	if not thumped and t >= 10.05:
		thumped = true
		choc.play()


func _flicker(seed_offset: float) -> float:
	var step := int(t * 9.0)
	var f := 1.0 - 0.02 * _hash(step * 31 + int(seed_offset) * 7)
	if _reactor() < 0.95:
		if fmod(t + seed_offset * 1.63, 3.7) < 0.12:
			f *= 0.45
	return f


func _hash(n: int) -> float:
	var x := (n * 1103515245 + 12345) & 0x7fffffff
	x = (x ^ (x >> 15)) * 2246822519
	x = x & 0x7fffffff
	return float(x % 10000) / 10000.0


func _draw() -> void:
	var w := ROOM.x * PX
	var h := ROOM.y * PX
	var fx := WALL * PX
	var fw := w - 2.0 * fx
	var fh := h - 2.0 * fx

	draw_rect(Rect2(0, 0, w, h), WALL_COL)
	draw_rect(Rect2(0, 0, w, h), Color("#1a2025"), false, 3.0)
	draw_rect(Rect2(fx, fx, fw, fh), Color("#10151a"))

	for i in range(10):
		for j in range(5):
			var c := FLOOR
			var v := _hash(i * 37 + j * 101 + 5)
			if v > 0.70:
				c = c.lightened(0.025)
			elif v < 0.18:
				c = c.darkened(0.04)
			draw_rect(Rect2(
				(WALL + i * 2.0) * PX + 1.0,
				(WALL + j * 2.0) * PX + 1.0,
				2.0 * PX - 2.0,
				2.0 * PX - 2.0
			), c)

	# Wall panel ribs, and a lighter inner lip.
	for i in range(1, 11):
		var x := (WALL + float(i) * 2.0) * PX
		draw_line(Vector2(x, 0), Vector2(x, fx), Color("#232a30"), 2.0)
		draw_line(Vector2(x, h - fx), Vector2(x, h), Color("#232a30"), 2.0)
	for j in range(1, 5):
		var y := (WALL + float(j) * 2.0) * PX
		draw_line(Vector2(0, y), Vector2(fx, y), Color("#232a30"), 2.0)
		draw_line(Vector2(w - fx, y), Vector2(w, y), Color("#232a30"), 2.0)
	draw_rect(Rect2(fx - 3.0, fx - 3.0, fw + 6.0, fh + 6.0), Color("#333d45"), false, 3.0)

	# Pipe run along the upper wall, with a valve wheel.
	draw_rect(Rect2(4.0 * PX, 1.35 * PX, 14.0 * PX, 0.42 * PX), Color("#414a53"))
	draw_rect(Rect2(4.0 * PX, 1.35 * PX, 14.0 * PX, 0.09 * PX), Color("#59646f"))
	for i in range(8):
		var px := (4.0 + float(i) * 2.0) * PX
		draw_rect(Rect2(px - 1.5, 1.35 * PX, 3.0, 0.42 * PX), Color("#333d45"))
	draw_circle(Vector2(13.0 * PX, 1.56 * PX), 0.22 * PX, Color("#4d5761"))
	draw_circle(Vector2(13.0 * PX, 1.56 * PX), 0.22 * PX, Color("#2c343b"), false, 2.0)
	draw_line(Vector2(12.78 * PX, 1.56 * PX), Vector2(13.22 * PX, 1.56 * PX), Color("#2c343b"), 2.0)

	_crate(16.4, 7.9, 1.8)
	_crate(18.4, 8.0, 1.6)
	_crate(17.2, 9.5, 1.5)

	# Workbench against the right wall.
	draw_rect(Rect2(19.3 * PX, 2.2 * PX, 1.1 * PX, 3.2 * PX), Color("#3c444c"))
	draw_rect(Rect2(19.3 * PX, 2.2 * PX, 1.1 * PX, 3.2 * PX), Color("#262d33"), false, 2.0)
	draw_line(Vector2(19.85 * PX, 2.2 * PX), Vector2(19.85 * PX, 5.4 * PX), Color("#4c565f"), 2.0)
	draw_circle(Vector2(19.85 * PX, 3.0 * PX), 0.12 * PX, Color("#5a646e"))

	# Floor grate under the pool, near the centre.
	draw_rect(Rect2(9.4 * PX, 7.4 * PX, 2.4 * PX, 1.3 * PX), Color("#20262b"))
	for i in range(6):
		draw_line(Vector2((9.55 + float(i) * 0.38) * PX, 7.5 * PX), Vector2((9.55 + float(i) * 0.38) * PX, 8.6 * PX), Color("#333c44"), 3.0)
	draw_rect(Rect2(9.4 * PX, 7.4 * PX, 2.4 * PX, 1.3 * PX), Color("#3b454e"), false, 2.0)

	# Worn safety line along the lower aisle.
	for i in range(9):
		draw_rect(Rect2((4.0 + float(i) * 1.6) * PX, 9.95 * PX, 1.0 * PX, 0.08 * PX), Color(0.62, 0.50, 0.18, 0.35))

	# Console against the left wall, screen facing the room.
	draw_rect(Rect2(1.15 * PX, 4.55 * PX, 1.5 * PX, 2.9 * PX), Color("#333c44"))
	draw_rect(Rect2(1.15 * PX, 4.55 * PX, 1.5 * PX, 2.9 * PX), Color("#232a30"), false, 2.0)
	var sc := SCREEN * (0.35 + 0.65 * screen_e)
	draw_rect(Rect2(2.46 * PX, 4.75 * PX, 0.14 * PX, 2.5 * PX), sc)
	draw_rect(Rect2(2.60 * PX, 4.7 * PX, 0.06 * PX, 2.6 * PX), Color("#181d22"))

	# Door in the lower wall, with a lamp that follows the alarm.
	draw_rect(Rect2(10.2 * PX, 11.0 * PX, 1.7 * PX, 1.0 * PX), Color("#3b444c"))
	draw_line(Vector2(10.25 * PX, 11.06 * PX), Vector2(11.85 * PX, 11.06 * PX), Color("#93a6b1"), 2.0)
	var lamp := Color(0.49, 1.0, 0.64).lerp(AMBER, alert)
	draw_circle(Vector2(11.05 * PX, 11.5 * PX), 4.0, lamp)

	_fixture(6.5, 5.5, e1)
	_fixture(15.4, 5.2, e2)
	_strip()


func _crate(x: float, y: float, size: float) -> void:
	var p := Rect2(x * PX, y * PX, size * PX, size * PX)
	draw_rect(p, Color("#4a4238"))
	draw_rect(p, Color("#2f2a24"), false, 2.0)
	draw_rect(Rect2(p.position + Vector2(3, 3), p.size - Vector2(6, 6)), Color("#544b3f"), false, 1.0)
	draw_line(p.position + Vector2(4, 4), p.end - Vector2(4, 4), Color("#3a332c"), 1.0)
	draw_line(Vector2(p.end.x - 4, p.position.y + 4), Vector2(p.position.x + 4, p.end.y - 4), Color("#3a332c"), 1.0)


func _fixture(x: float, y: float, energy: float) -> void:
	var p := Rect2((x - 0.8) * PX, (y - 0.28) * PX, 1.6 * PX, 0.56 * PX)
	draw_rect(p, Color("#57616b"))
	var c := Color(1.0, 0.93, 0.78).lerp(Color(0.74, 0.82, 0.96), 1.0 - _reactor())
	draw_rect(Rect2(p.position + Vector2(2, 2), p.size - Vector2(4, 4)), c * (0.25 + 0.75 * energy))


func _strip() -> void:
	for i in range(28):
		var on := 0.0
		if alert > 0.01:
			var ph := fmod(t * 0.9 - float(i) * 0.055, 1.0)
			on = smoothstep(0.0, 0.06, ph) * (1.0 - smoothstep(0.30, 0.55, ph)) * alert
		var c := Color("#2b3239").lerp(AMBER, clampf(on, 0.0, 1.0))
		draw_rect(Rect2((4.0 + float(i) * 0.48) * PX, 10.42 * PX, 0.40 * PX, 0.14 * PX), c)
