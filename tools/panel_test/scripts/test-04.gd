extends Control
## Orbital navigation study based on the project's actual flight history and
## orbital model. Arrow keys move the displayed mission time by one minute.

const FlightData := preload("res://scripts/flight_data.gd")
const Navigation := preload("res://scripts/navigation.gd")
const DESIGN := Vector2(1280.0, 800.0)
const BG := Color8(3, 6, 10)
const WHITE := Color8(224, 230, 233)
const LABEL := Color8(144, 161, 170)
const DIM := Color8(81, 97, 107)
const GRID := Color8(31, 45, 55)
const TRACK := Color8(123, 191, 207)
const FUTURE := Color8(193, 197, 208)
const TARGET := Color8(231, 176, 81)
const BURN := Color8(194, 128, 190)
const MARS := Color8(87, 54, 48)

const BODY_NAMES := {"mars": "MARS", "phobos": "PHOBOS", "deimos": "DEIMOS"}

var font: Font
var data := FlightData.new()
var vessel: Dictionary
var flight: Dictionary
var time_ms := 0.0
var error := ""


func _ready() -> void:
	font = ThemeDB.fallback_font
	DisplayServer.window_set_size(Vector2i(1280, 800))
	var root := ProjectSettings.globalize_path("res://")
	error = data.load_files(
		root.path_join("../../data/astronomy/map_history.json").simplify_path(),
		root.path_join("../../data/astronomy/map_export.json").simplify_path())
	if error.is_empty():
		vessel = data.vessels[0]
		flight = vessel.vols[0]
		time_ms = flight.bascule_ms
	queue_redraw()


func _unhandled_key_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo and error.is_empty():
		if event.keycode == KEY_RIGHT:
			time_ms = minf(time_ms + 60000.0, flight.arrivee_ms)
			queue_redraw()
		elif event.keycode == KEY_LEFT:
			time_ms = maxf(time_ms - 60000.0, flight.depart_ms)
			queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BG)
	var s: float = minf(size.x / DESIGN.x, size.y / DESIGN.y)
	draw_set_transform((size - DESIGN * s) * 0.5, 0.0, Vector2.ONE * s)
	if not error.is_empty():
		_text(40, 60, error, TARGET, 18)
		return
	_header()
	_orbital_plot()
	_state_readout()
	_timeline()
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _header() -> void:
	_text(36, 42, "NAVIGATION ORBITALE", WHITE, 21)
	_text(36, 70, "TRAJECTOIRE NOMINALE  /  NAVETTE", LABEL, 14)
	_text(768, 42, _date(time_ms), WHITE, 17)
	_text(768, 70, "ÉPOQUE  ·  TEMPS DU MONDE", LABEL, 13)
	_text(1090, 42, "VUE 1 / 2", LABEL, 14)
	_text(1090, 70, "TEMPS  ± 1 min", TRACK, 13)
	draw_line(Vector2(34, 88), Vector2(1246, 88), DIM, 1.0)


func _orbital_plot() -> void:
	var frame := Rect2(34, 106, 856, 556)
	draw_rect(frame, BG)
	draw_rect(frame, DIM, false, 1.0)
	_text(52, 134, "PLAN COMMUN DES ORBITES  ·  MARS-CENTRÉ", LABEL, 14)
	draw_line(Vector2(50, 147), Vector2(874, 147), GRID, 1.0)

	var plot := Rect2(72, 164, 780, 466)
	var max_radius := 0.0
	for body in data.orbits:
		max_radius = maxf(max_radius, float(data.orbits[body].get("orbit_radius_m", 0.0)))
	var scale_m: float = minf(plot.size.x, plot.size.y) / (max_radius * 2.18)
	var center := plot.get_center()
	var map_point := func(position: Vector2) -> Vector2:
		return center + Vector2(position.x, -position.y) * scale_m

	# Cartesian reference grid and axes; no compass heading or arbitrary range rings.
	for step in range(-2, 3):
		var x: float = center.x + max_radius * scale_m * step / 2.0
		var y: float = center.y - max_radius * scale_m * step / 2.0
		draw_line(Vector2(x, plot.position.y), Vector2(x, plot.end.y),
				Color(GRID, 0.55), 1.0)
		draw_line(Vector2(plot.position.x, y), Vector2(plot.end.x, y),
				Color(GRID, 0.55), 1.0)
	draw_line(Vector2(plot.position.x, center.y), Vector2(plot.end.x, center.y), DIM, 1.0)
	draw_line(Vector2(center.x, plot.position.y), Vector2(center.x, plot.end.y), DIM, 1.0)
	_text(plot.end.x - 52, center.y - 8, "+X", LABEL, 12)
	_text(center.x + 8, plot.position.y + 15, "+Y", LABEL, 12)
	_text(plot.position.x + 8, plot.position.y + 17, "10⁶ km", LABEL, 12)
	var mars_radius: float = Navigation.radius(data, "mars") * scale_m
	draw_circle(center, mars_radius, MARS)
	draw_arc(center, mars_radius, 0.0, TAU, 120, TARGET, 1.0, true)
	_text(center.x + mars_radius + 6, center.y + 18, "MARS", TARGET, 12)

	# Circular reference orbits from the current world model.
	for body in data.orbits:
		var radius: float = float(data.orbits[body].get("orbit_radius_m", 0.0))
		if radius <= 0.0:
			continue
		var radius_px := radius * scale_m
		draw_arc(center, radius_px, 0.0, TAU, 180, Color(DIM, 0.75), 1.0, true)
		var now: Dictionary = Navigation.body_state(data, body, time_ms)
		var at: Vector2 = map_point.call(now.position)
		_draw_body(at, 4.0, TARGET if body == data.places[int(flight.destination)] else LABEL)
		_text(at.x + 8, at.y - 8, BODY_NAMES.get(body, body.to_upper()),
				TARGET if body == data.places[int(flight.destination)] else LABEL, 12)

	# The curve is the actual piecewise-constant-acceleration plan in the history.
	# Past and remaining segments are separated around the displayed mission time.
	var before := PackedVector2Array()
	var after := PackedVector2Array()
	var count := 240
	for i in count + 1:
		var t: float = lerpf(float(flight.depart_ms), float(flight.arrivee_ms), float(i) / count)
		var point: Vector2 = map_point.call(FlightData.state(flight, int(t)).position)
		if t <= time_ms:
			before.append(point)
		if t >= time_ms:
			after.append(point)
	draw_polyline(before, Color(TRACK, 0.75), 2.0, true)
	draw_polyline(after, FUTURE, 1.5, true)

	# Show departure, the actual acceleration-vector switch, and arrival.
	var origin: Vector2 = map_point.call(Vector2(flight.point_depart.x_m,
			flight.point_depart.y_m))
	var arrival: Vector2 = map_point.call(Vector2(flight.point_arrivee.x_m,
			flight.point_arrivee.y_m))
	var switch_state := FlightData.state(flight, int(flight.bascule_ms))
	var switch_at: Vector2 = map_point.call(switch_state.position)
	_draw_cross(origin, WHITE, 6.0)
	_draw_cross(switch_at, BURN, 7.0)
	_draw_cross(arrival, TARGET, 6.0)
	var current := FlightData.state(flight, int(time_ms))
	_draw_ship(map_point.call(current.position), TRACK)
	_text(54, 650, "DÉPART  ×", WHITE, 12)
	_text(180, 650, "BASCULE  +", BURN, 12)
	_text(320, 650, "ARRIVÉE  ◇", TARGET, 12)
	_text(650, 650, "FLÈCHES ← →  AVANCER DANS LE TEMPS", LABEL, 12)


func _state_readout() -> void:
	draw_line(Vector2(910, 106), Vector2(910, 662), DIM, 1.0)
	_text(936, 134, "ÉTAT À L'ÉPOQUE AFFICHÉE", LABEL, 14)
	draw_line(Vector2(934, 147), Vector2(1246, 147), GRID, 1.0)
	var state := FlightData.state(flight, int(time_ms))
	var relative := Navigation.approach(data, flight, time_ms)
	var phase := "AVANT BASCULE" if time_ms < flight.bascule_ms else "APRÈS BASCULE"
	_field(936, 190, "PHASE", phase, BURN)
	_field(936, 249, "TEMPS DEPUIS DÉPART", _duration(time_ms - flight.depart_ms), WHITE)
	_field(936, 308, "POSITION  r  /  km", _vector(state.position / 1000.0), WHITE)
	_field(936, 367, "VITESSE  v  /  km·s⁻¹", _vector(state.velocity / 1000.0), TRACK)
	_field(936, 426, "ACCÉLÉRATION  a  /  m·s⁻²", _vector(state.thrust), WHITE)
	draw_line(Vector2(934, 447), Vector2(1246, 447), GRID, 1.0)
	_text(936, 475, "RELATIF À DEIMOS", LABEL, 13)
	_field(936, 513, "DISTANCE", _distance(relative.distance), WHITE)
	_field(936, 572, "VITESSE RELATIVE", _vector(relative.velocity / 1000.0), TRACK)
	_text(936, 625, "VALEURS DU MODÈLE NOMINAL", LABEL, 12)


func _timeline() -> void:
	draw_line(Vector2(34, 680), Vector2(1246, 680), DIM, 1.0)
	_text(36, 708, "VOL  1 / %d" % vessel.vols.size(), LABEL, 13)
	_text(36, 738, "%s  →  %s" % [data.stations[int(flight.origine)],
			data.stations[int(flight.destination)]], WHITE, 17)
	var bar := Rect2(380, 711, 660, 7)
	draw_rect(bar, GRID)
	var progress: float = clampf((time_ms - flight.depart_ms) /
			maxf(float(flight.arrivee_ms - flight.depart_ms), 1.0), 0.0, 1.0)
	draw_rect(Rect2(bar.position.x, bar.position.y, bar.size.x * progress, bar.size.y), TRACK)
	var switch_fraction: float = (float(flight.bascule_ms - flight.depart_ms)
				/ maxf(float(flight.arrivee_ms - flight.depart_ms), 1.0))
	var switch_x: float = bar.position.x + bar.size.x * switch_fraction
	draw_line(Vector2(switch_x, bar.position.y - 6), Vector2(switch_x, bar.end.y + 6), BURN, 2.0)
	var cursor_x: float = bar.position.x + bar.size.x * progress
	draw_circle(Vector2(cursor_x, bar.get_center().y), 5.0, WHITE)
	_text(380, 744, "DÉPART  %s" % _clock(flight.depart_ms), LABEL, 12)
	_text(666, 744, "BASCULE  %s" % _clock(flight.bascule_ms), BURN, 12)
	_text(951, 744, "ARRIVÉE  %s" % _clock(flight.arrivee_ms), LABEL, 12)

	# State the limits that affect the plotted orbit so the map doesn't overclaim.
	_text(36, 780, "MODÈLE ACTUEL : PLAN 2D · GRAVITÉ IGNORÉE · STATION MARTIENNE PLACÉE AU CENTRE DE MARS",
			TARGET, 11)


func _field(x: float, y: float, label: String, value: String, color: Color) -> void:
	_text(x, y, label, LABEL, 12)
	_text(x, y + 29, value, color, 17)


func _draw_body(at: Vector2, radius: float, color: Color) -> void:
	draw_circle(at, radius, color)


func _draw_cross(at: Vector2, color: Color, radius: float) -> void:
	draw_line(at - Vector2(radius, 0), at + Vector2(radius, 0), color, 1.5)
	draw_line(at - Vector2(0, radius), at + Vector2(0, radius), color, 1.5)


func _draw_ship(at: Vector2, color: Color) -> void:
	var diamond := PackedVector2Array([
		at + Vector2(0, -6), at + Vector2(5, 0), at + Vector2(0, 6), at + Vector2(-5, 0),
	])
	draw_colored_polygon(diamond, color)


func _vector(value: Vector2) -> String:
	return "(%+.2f, %+.2f)" % [value.x, value.y]


func _distance(metres: float) -> String:
	return "%.3f Mkm" % (metres / 1.0e9)


func _duration(milliseconds: float) -> String:
	var total := maxi(int(milliseconds / 1000.0), 0)
	return "%02d:%02d:%02d" % [total / 3600, total / 60 % 60, total % 60]


func _clock(milliseconds: int) -> String:
	return data.date_text(milliseconds).substr(11, 8)


func _date(milliseconds: float) -> String:
	return data.date_text(milliseconds).replace("T", "  ")


func _text(x: float, y: float, content: String, color: Color, font_size: int) -> void:
	draw_string(font, Vector2(x, y), content, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
