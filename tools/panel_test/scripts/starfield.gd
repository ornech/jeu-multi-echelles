extends Control
## Throwaway trial: the space background behind the vessel.

var stars: Array = []
var glows: Array = []
var light_tex: GradientTexture2D
var rng := RandomNumberGenerator.new()


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	rng.seed = 1907
	for i in 520:
		var warm := rng.randf() < 0.12
		stars.append({
			"p": Vector2(rng.randf(), rng.randf()),
			"r": rng.randf_range(0.5, 1.7),
			"a": rng.randf_range(0.2, 0.95),
			"c": Color(1.0, 0.85, 0.65) if warm else Color(0.72, 0.85, 1.0),
		})
	for i in 16:
		glows.append({
			"p": Vector2(rng.randf(), rng.randf()),
			"r": rng.randf_range(0.6, 1.4),
			"a": rng.randf_range(0.25, 0.7),
		})
	light_tex = _make_radial()
	resized.connect(_on_resized)
	queue_redraw()


func _on_resized() -> void:
	queue_redraw()


func _make_radial() -> GradientTexture2D:
	var g := Gradient.new()
	g.set_color(0, Color(1, 1, 1, 1))
	g.set_color(1, Color(1, 1, 1, 0))
	g.add_point(0.4, Color(1, 1, 1, 0.5))
	var t := GradientTexture2D.new()
	t.gradient = g
	t.width = 128
	t.height = 128
	t.fill = GradientTexture2D.FILL_RADIAL
	t.fill_from = Vector2(0.5, 0.5)
	t.fill_to = Vector2(1.0, 0.5)
	return t


func _draw() -> void:
	var s := size
	if s.x < 10.0:
		return
	draw_rect(Rect2(Vector2.ZERO, s), Color("#04060b"))
	# faint nebulae
	draw_texture_rect(light_tex, Rect2(s * Vector2(0.18, 0.72) - Vector2(420, 260), Vector2(840, 520)), false, Color(0.25, 0.2, 0.5, 0.10))
	draw_texture_rect(light_tex, Rect2(s * Vector2(0.72, 0.55) - Vector2(380, 220), Vector2(760, 440)), false, Color(0.1, 0.3, 0.4, 0.08))
	# stars
	for st in stars:
		var sp: Vector2 = st["p"]
		var sc: Color = st["c"]
		var p := Vector2(sp.x * s.x, sp.y * s.y)
		draw_circle(p, float(st["r"]), Color(sc.r, sc.g, sc.b, float(st["a"])))
	for g in glows:
		var gp: Vector2 = g["p"]
		var p := Vector2(gp.x * s.x, gp.y * s.y)
		var r := float(g["r"]) * 9.0
		draw_texture_rect(light_tex, Rect2(p - Vector2(r, r), Vector2(r * 2.0, r * 2.0)), false, Color(0.7, 0.85, 1.0, float(g["a"]) * 0.20))
	# planet and moon
	_draw_planet(s * Vector2(0.80, 0.20), 150.0)
	_draw_moon(s * Vector2(0.15, 0.78), 38.0)


func _draw_planet(c: Vector2, r: float) -> void:
	draw_texture_rect(light_tex, Rect2(c - Vector2(r * 1.6, r * 1.6), Vector2(r * 3.2, r * 3.2)), false, Color(0.3, 0.55, 0.7, 0.10))
	draw_circle(c, r, Color("#2b4a63"))
	for i in 6:
		var y := c.y - r * 0.65 + i * r * 0.26
		var dy := y - c.y
		if absf(dy) < r:
			var hw := sqrt(r * r - dy * dy)
			draw_line(Vector2(c.x - hw, y), Vector2(c.x + hw, y), Color(0.55, 0.72, 0.8, 0.07), 4.0)
	# terminator: dark disk offset to the lower right
	draw_circle(c + Vector2(r * 0.42, r * 0.18), r * 0.94, Color("#04060b"))
	# lit atmosphere rim
	draw_arc(c, r + 1.5, PI * 0.72, PI * 1.9, 64, Color(0.45, 0.8, 0.9, 0.32), 2.0)
	# city lights near the terminator
	var rr := RandomNumberGenerator.new()
	rr.seed = 311
	for i in 16:
		var ang := rr.randf_range(-0.5, 1.3)
		var rad := rr.randf_range(0.55, 0.9) * r
		var p := c + Vector2(cos(ang), sin(ang)) * rad + Vector2(r * 0.22, r * 0.08)
		if p.distance_to(c) < r * 0.9:
			draw_circle(p, 1.3, Color(1.0, 0.8, 0.5, 0.55))


func _draw_moon(c: Vector2, r: float) -> void:
	draw_circle(c, r, Color("#5a5f63"))
	draw_circle(c + Vector2(r * 0.38, r * 0.12), r * 0.92, Color("#04060b"))
	draw_arc(c, r + 1.0, PI * 0.6, PI * 1.8, 40, Color(0.7, 0.75, 0.8, 0.18), 1.5)
	for i in 5:
		draw_circle(c + Vector2(cos(i * 1.7) * r * 0.4, sin(i * 1.7) * r * 0.4), 2.0, Color(0, 0, 0, 0.18))
