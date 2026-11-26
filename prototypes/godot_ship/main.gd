extends Node2D

const FONT_SIZE := 20
const FLOOR_Y := 520.0

var captain_x := 245.0
var panel_open := false
var thrust_mode := "ÉCONOMIQUE"
var engine_note := "Réacteur nominal"
var elapsed := 0.0

func _process(delta: float) -> void:
	if not panel_open:
		var direction := 0.0
		if Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT):
			direction -= 1.0
		if Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT):
			direction += 1.0
		captain_x = clampf(captain_x + direction * 210.0 * delta, 120.0, 1000.0)
	if Input.is_key_pressed(KEY_ESCAPE):
		panel_open = false
	elapsed += delta
	queue_redraw()

func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		var mouse_event := event as InputEventMouseButton
		var p: Vector2 = mouse_event.position
		if panel_open:
			if Rect2(770, 155, 42, 42).has_point(p):
				panel_open = false
			elif Rect2(395, 405, 210, 58).has_point(p):
				thrust_mode = "ÉCONOMIQUE"
				engine_note = "Poussée réduite · carburant économisé"
			elif Rect2(615, 405, 190, 58).has_point(p):
				thrust_mode = "RAPIDE"
				engine_note = "Poussée maximale · consommation accrue"
		else:
			var console_x := 255.0 if p.x < 520.0 else 865.0
			if absf(captain_x - console_x) < 180.0:
				panel_open = true
		queue_redraw()

func _draw() -> void:
	_draw_background()
	_draw_ship()
	_draw_crew()
	_draw_hud()
	if panel_open:
		_draw_control_panel()

func _draw_background() -> void:
	draw_rect(Rect2(0, 0, 1200, 720), Color("07111d"))
	for i in range(46):
		var x := float((i * 197 + 41) % 1200)
		var y := float((i * 83 + 19) % 220)
		var alpha := 0.25 + 0.35 * absf(sin(elapsed + i))
		draw_circle(Vector2(x, y), 1.2, Color(0.69, 0.81, 0.91, alpha))
	draw_circle(Vector2(1090, 110), 49, Color("b76542"))
	draw_circle(Vector2(1074, 96), 48, Color("07111d"))

func _draw_ship() -> void:
	# Hull silhouette and three connected, walkable compartments.
	draw_colored_polygon(PackedVector2Array([
		Vector2(67, 225), Vector2(1035, 225), Vector2(1115, 305),
		Vector2(1115, 538), Vector2(80, 538), Vector2(48, 492),
		Vector2(48, 292)
	]), Color("243749"))
	draw_rect(Rect2(87, 245, 290, 260), Color("142638"))
	draw_rect(Rect2(384, 245, 280, 260), Color("182b3b"))
	draw_rect(Rect2(671, 245, 408, 260), Color("142638"))
	# Thick bulkheads, floors, and warm indirect lights.
	draw_rect(Rect2(374, 245, 10, 270), Color("5b7180"))
	draw_rect(Rect2(660, 245, 11, 270), Color("5b7180"))
	draw_rect(Rect2(85, FLOOR_Y, 995, 13), Color("738492"))
	draw_rect(Rect2(110, 250, 245, 5), Color(0.92, 0.67, 0.35, 0.62))
	draw_rect(Rect2(405, 250, 235, 5), Color(0.92, 0.67, 0.35, 0.62))
	draw_rect(Rect2(700, 250, 340, 5), Color(0.92, 0.67, 0.35, 0.62))
	# Viewports.
	for wx in [118.0, 191.0, 264.0, 435.0, 508.0, 581.0, 724.0, 797.0, 870.0, 943.0]:
		draw_rect(Rect2(wx, 275, 44, 42), Color("294b61"))
		draw_rect(Rect2(wx + 3, 278, 38, 36), Color("78a9bc"))
	# Bridge stations.
	draw_rect(Rect2(120, 401, 78, 100), Color("354b5a"))
	draw_rect(Rect2(207, 370, 105, 131), Color("405563"))
	draw_rect(Rect2(216, 380, 87, 37), Color("1b3947"))
	draw_rect(Rect2(225, 388, 69, 22), Color("61b8a5"))
	# Crew mess and bunks.
	draw_rect(Rect2(430, 414, 177, 25), Color("59616a"))
	draw_rect(Rect2(453, 439, 15, 44), Color("59616a"))
	draw_rect(Rect2(571, 439, 15, 44), Color("59616a"))
	draw_rect(Rect2(408, 328, 68, 66), Color("354b5a"))
	draw_rect(Rect2(492, 328, 68, 66), Color("354b5a"))
	draw_rect(Rect2(576, 328, 58, 66), Color("354b5a"))
	# Engine room and a functional-looking panel.
	draw_rect(Rect2(730, 330, 205, 138), Color("293e4a"))
	for j in range(4):
		draw_circle(Vector2(761 + j * 43, 392), 19, Color("536b74"))
		draw_circle(Vector2(761 + j * 43, 392), 10, Color("e29d52" if j == 0 else "347f83"))
	draw_rect(Rect2(953, 342, 88, 126), Color("405563"))
	draw_rect(Rect2(964, 355, 66, 42), Color("17323e"))
	draw_rect(Rect2(970, 361, 54, 8), Color("60b8a3"))
	draw_rect(Rect2(970, 376, 37, 8), Color("e2a657"))
	_draw_text(Vector2(111, 352), "PASSERELLE", 15, Color("c9d6dc"))
	_draw_text(Vector2(416, 305), "CARRÉ & COUCHETTES", 15, Color("c9d6dc"))
	_draw_text(Vector2(705, 305), "MACHINES", 15, Color("c9d6dc"))
	_draw_text(Vector2(214, 438), "POSTE DE\nNAVIGATION", 13, Color("d9e4e8"))
	_draw_text(Vector2(950, 428), "PROPULSION", 12, Color("d9e4e8"))

func _draw_crew() -> void:
	# Two simple crew silhouettes give scale and a sense of life.
	_draw_person(Vector2(522, 487), Color("d1a47d"), Color("a85f4f"))
	_draw_person(Vector2(809, 487), Color("d3b69a"), Color("527b91"))
	_draw_person(Vector2(captain_x, 488), Color("f0c59a"), Color("d18b54"))

func _draw_person(pos: Vector2, skin: Color, suit: Color) -> void:
	draw_circle(pos + Vector2(0, -26), 9, skin)
	draw_rect(Rect2(pos.x - 9, pos.y - 17, 18, 23), suit)
	draw_line(pos + Vector2(-5, 6), pos + Vector2(-8, 17), Color("a8b7bd"), 4)
	draw_line(pos + Vector2(5, 6), pos + Vector2(8, 17), Color("a8b7bd"), 4)

func _draw_hud() -> void:
	draw_rect(Rect2(0, 0, 1200, 66), Color(0.025, 0.055, 0.08, 0.96))
	draw_line(Vector2(0, 66), Vector2(1200, 66), Color("3e596a"), 2)
	_draw_text(Vector2(28, 41), "SILLAGE", 25, Color("e7d3b3"))
	_draw_text(Vector2(192, 40), "TRANSIT  ·  PHOBOS → DEIMOS", 17, Color("b9c8ce"))
	_draw_text(Vector2(824, 40), "RÉACTEUR  " + thrust_mode, 16, Color("80d0b2"))
	draw_circle(Vector2(1170, 33), 7, Color("69c99f"))
	_draw_text(Vector2(82, 625), "Déplacement : A / D ou ← / →     ·     Approche d'un poste, puis clique pour l'utiliser", 17, Color("b9c8ce"))
	_draw_text(Vector2(87, 568), "CAPITAINE", 13, Color("e6c69f"))
	_draw_text(Vector2(704, 568), engine_note, 15, Color("9ab6c0"))

func _draw_control_panel() -> void:
	draw_rect(Rect2(0, 0, 1200, 720), Color(0.01, 0.025, 0.04, 0.65))
	draw_rect(Rect2(350, 130, 500, 470), Color("142735"))
	draw_rect(Rect2(350, 130, 500, 54), Color("274352"))
	draw_rect(Rect2(350, 130, 500, 470), Color("617b87"), false, 2)
	_draw_text(Vector2(378, 165), "CONSOLE DE PROPULSION", 22, Color("e7d3b3"))
	draw_rect(Rect2(770, 155, 42, 34), Color("405563"))
	_draw_text(Vector2(783, 180), "×", 23, Color("e7e9e6"))
	_draw_text(Vector2(395, 240), "ÉTAT DU RÉACTEUR", 15, Color("9ab6c0"))
	draw_circle(Vector2(412, 283), 8, Color("69c99f"))
	_draw_text(Vector2(432, 290), engine_note, 18, Color("d5e1e2"))
	_draw_text(Vector2(395, 342), "RÉGIME DE POUSSÉE", 15, Color("9ab6c0"))
	_draw_button(Rect2(395, 405, 210, 58), "ÉCONOMIQUE", thrust_mode == "ÉCONOMIQUE")
	_draw_button(Rect2(615, 405, 190, 58), "RAPIDE", thrust_mode == "RAPIDE")
	_draw_text(Vector2(395, 510), "Le choix met à jour l'état simulé du vaisseau.", 15, Color("a9bdc3"))
	_draw_text(Vector2(395, 540), "Échap ou × pour fermer", 13, Color("718d99"))

func _draw_button(rect: Rect2, label: String, active: bool) -> void:
	var fill := Color("386b68") if active else Color("293f4c")
	draw_rect(rect, fill)
	draw_rect(rect, Color("77969b"), false, 1)
	_draw_text(rect.position + Vector2(18, 36), label, 16, Color("e2ece7"))

func _draw_text(pos: Vector2, text: String, size: int, color: Color) -> void:
	draw_string(ThemeDB.fallback_font, pos, text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, color)
