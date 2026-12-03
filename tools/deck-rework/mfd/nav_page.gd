extends RefCounted
## Throwaway trial: the navigation board. A map with three views, the destination
## and the ship in figures, two profiles of the approach, then times, light delays
## and the watch on the other bodies.

const FlightData := preload("res://mfd/flight_data.gd")
const Navigation := preload("res://mfd/navigation.gd")
const SENSOR := "navigation"
const DOUBT_AREA := Rect2(4, 62, 592, 514)
const VIEWS := ["SYSTÈME", "TRAJET", "APPROCHE"]
const MAP := Rect2(8, 64, 384, 330)
const BODY_NAMES := {"mars": "Mars", "phobos": "Phobos", "deimos": "Deimos"}


static func paint(screen: Control) -> void:
	var shown: int = screen.shown_ms()
	var index := FlightData.flight_index(screen.vessel, shown)
	if index < 0:
		screen.text(8, 38, "Avant le premier départ", screen.YELLOW)
		return
	var flight: Dictionary = screen.vessel.vols[index]
	screen.text(8, 38, "%s > %s" % [screen.data.stations[int(flight.origine)],
			screen.data.stations[int(flight.destination)]], screen.tone(screen.YELLOW))
	_map(screen, flight, shown)
	screen.text(MAP.position.x + 6, MAP.position.y + 16, "VUE %s" % VIEWS[screen.view],
			screen.tone(screen.GREY), 12)
	_right(screen, MAP.end.x - 6, MAP.position.y + 16, "vol %d/%d" % [index + 1,
			screen.vessel.vols.size()], screen.tone(screen.GREY_DIM))
	_right(screen, MAP.end.x - 6, MAP.end.y - 8, _status(flight, shown),
			screen.tone(screen.GREEN))
	# Once the sensor is lost, the design aid replaces the figures by the real ones.
	var red: bool = screen.revealing()
	var time: float = screen.time_ms if red else float(shown)
	var figured: Dictionary = screen.vessel.vols[FlightData.flight_index(screen.vessel,
			int(time))]
	_figures(screen, figured, time, red)
	_profiles(screen, flight, shown)
	_bottom(screen, figured, time, red)


static func _status(flight: Dictionary, time_ms: float) -> String:
	if time_ms >= flight.fin_ms:
		return "PANNE SÈCHE" if flight.panne else "ARRIVÉ"
	return "POUSSÉE 1" if time_ms < flight.bascule_ms else "POUSSÉE 2"


static func _figures(screen: Control, flight: Dictionary, time: float, red: bool) -> void:
	var near := Navigation.approach(screen.data, flight, time)
	var own: Dictionary = near.own
	var sighted: bool = near.has("closing")
	_rows(screen, 400, 76, 192, "--DESTINATION--", screen.YELLOW, red, [
		["Distance", _distance(near.distance)],
		["Rapproch.", _speed(near.closing) if sighted else "N/A"],
		["Vit. rel.", _speed(near.velocity.length())],
		["Vit. latér.", _speed(near.lateral) if sighted else "N/A"],
		["Rot. visée", "%.3f °/min" % rad_to_deg(near.sight_rate * 60.0) if sighted
				else "N/A"],
		["Gisement", _heading(near.sight) if sighted else "N/A"],
	])
	var altitude: float = own.position.length() - Navigation.radius(screen.data, "mars")
	_rows(screen, 400, 220, 192, "--VAISSEAU--", screen.GREEN, red, [
		["Vitesse", _speed(own.velocity.length())],
		["Cap vit.", _heading(own.velocity)],
		["Cap pous.", _heading(own.thrust)],
		["Accélér.", "%.2f m/s²" % own.thrust.length()],
		["Mars centre", _distance(own.position.length())],
		["Altitude", _distance(altitude) if altitude > 0.0 else "sous le sol"],
		["x", _distance(own.position.x)],
		["y", _distance(own.position.y)],
	])


static func _bottom(screen: Control, flight: Dictionary, time: float, red: bool) -> void:
	var ahead := "terminé"
	if time < flight.bascule_ms:
		ahead = "basc. %s" % _span(flight.bascule_ms - time)
	elif time < flight.fin_ms:
		ahead = "arr. %s" % _span(flight.fin_ms - time)
	_rows(screen, 8, 500, 180, "--HORAIRE--", screen.GREEN, red, [
		["Départ", _clock(screen, flight.depart_ms)],
		["Bascule", _clock(screen, flight.bascule_ms)],
		["Arrivée", _clock(screen, flight.arrivee_ms)],
		["Dans", ahead],
	])
	var own := Navigation.ship(screen.data, flight, time)
	var ends: Array = [flight.origine, flight.destination].map(func(station: float) -> float:
		return Navigation.delay(own.position, Navigation.body_state(screen.data,
				screen.data.places[int(station)], time).position))
	var earth := Navigation.earth_delay(screen.data, time)
	_rows(screen, 206, 500, 180, "--LUMIÈRE--", screen.YELLOW, red, [
		["Départ", "%.3f s" % ends[0]],
		["Destin.", "%.3f s" % ends[1]],
		["Terre", "%d min %02d s" % [int(earth) / 60, int(earth) % 60]],
		["Aller-ret.", "%d min %02d s" % [int(earth * 2) / 60, int(earth * 2) % 60]],
	])
	var other := Navigation.closest_pass(screen.data, flight)
	if other.is_empty():
		return
	var now: float = own.position.distance_to(
			Navigation.body_state(screen.data, other.body, time).position)
	_rows(screen, 404, 500, 188, "--VEILLE %s--" % BODY_NAMES[other.body].to_upper(),
			screen.GREEN, red, [
		["Distance", _distance(now)],
		["Au plus près", _distance(other.distance)],
		["À", _clock(screen, other.time_ms)],
		["Passage", "dans %s" % _span(other.time_ms - time) if time < other.time_ms
				else "passé"],
	])


## Distance to the destination and speed relative to it, over the whole flight.
static func _profiles(screen: Control, flight: Dictionary, shown: int) -> void:
	var samples: Array = [PackedFloat64Array(), PackedFloat64Array()]
	var steps := 120
	for step in steps + 1:
		var near := Navigation.approach(screen.data, flight,
				lerpf(flight.depart_ms, flight.fin_ms, float(step) / steps))
		samples[0].append(near.distance)
		samples[1].append(near.velocity.length())
	var titles := ["DISTANCE DESTIN.", "VITESSE RELATIVE"]
	for chart in 2:
		var area := Rect2(8 + chart * 296, 420, 288, 56)
		var values: PackedFloat64Array = samples[chart]
		var top := 0.0
		for value in values:
			top = maxf(top, value)
		var colour: Color = screen.tone(screen.GREEN if chart == 1 else screen.YELLOW)
		screen.text(area.position.x, area.position.y - 6, titles[chart],
				screen.tone(screen.GREY), 12)
		_right(screen, area.end.x, area.position.y - 6, "max %s" % (
				_distance(top) if chart == 0 else _speed(top)), screen.tone(screen.GREY_DIM))
		screen.draw_rect(area, screen.tone(screen.GREEN_DIM), false)
		var line := PackedVector2Array()
		for step in values.size():
			line.append(Vector2(area.position.x + area.size.x * step / steps,
					area.end.y - area.size.y * 0.95 * values[step] / maxf(top, 1.0)))
		screen.draw_polyline(line, colour, 1.5, true)
		var cursors: Array = [[shown, screen.tone(screen.GREY)]]
		if screen.revealing():
			cursors.append([screen.time_ms, screen.RED])
		cursors.push_front([flight.bascule_ms, screen.tone(screen.GREY_DIM)])
		for cursor in cursors:
			var x: float = area.position.x + area.size.x * clampf((cursor[0] - flight.depart_ms)
					/ maxf(flight.fin_ms - flight.depart_ms, 1.0), 0.0, 1.0)
			screen.draw_line(Vector2(x, area.position.y), Vector2(x, area.end.y), cursor[1], 1.0)


## North up. SYSTÈME and TRAJET are centred on the common plane; APPROCHE follows
## the destination and zooms with the distance left.
static func _map(screen: Control, flight: Dictionary, shown: int) -> void:
	var data: FlightData = screen.data
	var relative: bool = VIEWS[screen.view] == "APPROCHE"
	var target: String = data.places[int(flight.destination)]
	var origin: String = data.places[int(flight.origine)]
	var now := Navigation.approach(data, flight, shown)
	# The point of the map for a position at a time.
	var seen := func(position: Vector2, time: float) -> Vector2:
		if not relative:
			return position
		return position - Navigation.body_state(data, target, time).position

	var path := PackedVector2Array()
	var times := PackedFloat64Array()
	var steps := 240
	for step in steps + 1:
		# Closer steps near the arrival, where the approach view zooms in.
		var left := 1.0 - float(step) / steps
		var time: float = lerpf(flight.fin_ms, flight.depart_ms, left * left)
		times.append(time)
		path.append(seen.call(FlightData.state(flight, int(time)).position, time))

	var bounds := Rect2()
	match VIEWS[screen.view]:
		"SYSTÈME":
			var widest := 0.0
			for body in data.orbits:
				widest = maxf(widest, data.orbits[body].get("orbit_radius_m", 0.0))
			bounds = Rect2(-widest, -widest, 2 * widest, 2 * widest).grow(widest * 0.06)
		"TRAJET":
			bounds = Rect2(path[0], Vector2.ZERO)
			for point in path:
				bounds = bounds.expand(point)
			bounds = bounds.grow(maxf(bounds.size.x, bounds.size.y) * 0.12)
		"APPROCHE":
			var half: float = maxf(now.distance * 1.25, 20000.0)
			bounds = Rect2(-half, -half, 2 * half, 2 * half)
	var factor := minf(MAP.size.x / bounds.size.x, MAP.size.y / bounds.size.y)
	factor *= screen.map_zoom
	var middle := bounds.get_center()
	# Enlarged, the map follows the ship.
	if screen.map_zoom > 1.0:
		middle = seen.call(now.own.position, shown)
	# North up: the y axis of the screen points down.
	var place := func(point: Vector2) -> Vector2:
		return MAP.get_center() + (point - middle) * Vector2(factor, -factor)
	screen.draw_rect(MAP, screen.tone(screen.GREEN_DIM), false)

	if not relative:
		for body in data.orbits if screen.show_orbits else {}:
			var radius: float = data.orbits[body].get("orbit_radius_m", 0.0)
			if radius > 0.0:
				var circle := PackedVector2Array()
				for step in 181:
					circle.append(place.call(Vector2.from_angle(TAU * step / 180.0) * radius))
				_line(screen, circle, screen.tone(Color(screen.GREEN_DIM, 0.6)), 1.0)
		for body in data.orbits:
			_body(screen, body, place.call(Navigation.body_state(data, body, shown).position),
					Navigation.radius(data, body) * factor, BODY_NAMES[body])
		# Where the destination will be when the ship gets there.
		if shown < flight.fin_ms:
			var meet: Vector2 = place.call(Vector2(flight.point_arrivee.x_m,
					flight.point_arrivee.y_m))
			_mark(screen, meet, "ARR", screen.tone(screen.YELLOW))
		_mark(screen, place.call(Vector2(flight.point_depart.x_m, flight.point_depart.y_m)),
				"DEP", screen.tone(screen.GREY_DIM))
	else:
		_body(screen, target, place.call(Vector2.ZERO),
				Navigation.radius(data, target) * factor, BODY_NAMES[target])
		if origin != target:
			var from: Vector2 = seen.call(Navigation.body_state(data, origin, shown).position,
					shown)
			_body(screen, origin, place.call(from),
					Navigation.radius(data, origin) * factor, BODY_NAMES[origin])

	var behind := PackedVector2Array()
	var ahead := PackedVector2Array()
	var here: Vector2 = place.call(seen.call(now.own.position, shown))
	for step in path.size():
		if times[step] < shown:
			behind.append(place.call(path[step]))
		elif times[step] > shown:
			ahead.append(place.call(path[step]))
	if shown < flight.fin_ms:
		behind.append(here)
		ahead.insert(0, here)
		# Sight line to where the destination is now.
		_line(screen, PackedVector2Array([here, place.call(seen.call(now.target.position,
				shown))]), screen.tone(Color(screen.GREY_DIM, 0.4)), 1.0)
	_line(screen, behind, screen.tone(Color(screen.GREEN, 0.4)), 1.5)
	_line(screen, ahead, screen.tone(screen.GREEN), 1.5)
	for point in flight.points:
		if point.t_ms == flight.bascule_ms:
			var flip: Vector2 = place.call(seen.call(Vector2(point.x_m, point.y_m), point.t_ms))
			if MAP.has_point(flip):
				var grey: Color = screen.tone(screen.GREY)
				screen.draw_line(flip - Vector2(5, 0), flip + Vector2(5, 0), grey, 1.0)
				screen.draw_line(flip - Vector2(0, 5), flip + Vector2(0, 5), grey, 1.0)
	if MAP.has_point(here):
		screen.draw_circle(here, 3.5, screen.tone(screen.GREY))
		if shown < flight.fin_ms and screen.show_vectors:
			_arrow(screen, here, now.velocity if relative else now.own.velocity, 38.0,
					screen.tone(screen.GREEN))
			_arrow(screen, here, now.own.thrust, 26.0, screen.tone(screen.YELLOW))
	if screen.revealing():
		var real := Navigation.ship(data, screen.vessel.vols[FlightData.flight_index(
				screen.vessel, int(screen.time_ms))], screen.time_ms)
		var there: Vector2 = place.call(seen.call(real.position, screen.time_ms))
		if MAP.has_point(there):
			screen.draw_arc(there, 7.0, 0.0, TAU, 20, screen.RED, 2.0, true)
	_scale_bar(screen, factor)
	screen.text(MAP.position.x + 6, MAP.position.y + 32, "vitesse%s" % (
			" relative" if relative else ""), screen.tone(screen.GREEN), 11)
	screen.text(MAP.position.x + 6, MAP.position.y + 46, "poussée",
			screen.tone(screen.YELLOW), 11)
	screen.text(MAP.position.x + 6, MAP.position.y + 60, "+ bascule",
			screen.tone(screen.GREY), 11)


## A body at its true size, or a dot where it would be too small to be seen.
static func _body(screen: Control, body: String, at: Vector2, true_size: float,
		label: String) -> void:
	var colour: Color = screen.tone(Color8(200, 110, 60) if body == "mars" else screen.GREY_DIM)
	var size := maxf(true_size, 3.0)
	var disc := PackedVector2Array()
	for step in 72:
		disc.append(at + Vector2.from_angle(TAU * step / 72.0) * size)
	for part in Geometry2D.intersect_polygons(disc, _frame()):
		screen.draw_colored_polygon(part, Color(colour, 0.7))
	if MAP.grow(-4.0).has_point(at):
		screen.text(at.x + minf(size, 30.0) + 4, at.y + 14, label, colour, 11)


static func _mark(screen: Control, at: Vector2, label: String, colour: Color) -> void:
	if MAP.has_point(at):
		screen.draw_arc(at, 6.0, 0.0, TAU, 20, colour, 1.0, true)
		screen.text(at.x + 8, at.y - 4, label, colour, 11)


## A line cut at the edges of the map.
static func _line(screen: Control, points: PackedVector2Array, colour: Color,
		width: float) -> void:
	if points.size() < 2:
		return
	for part in Geometry2D.intersect_polyline_with_polygon(points, _frame()):
		if part.size() > 1:
			screen.draw_polyline(part, colour, width, true)


static func _frame() -> PackedVector2Array:
	return PackedVector2Array([MAP.position, Vector2(MAP.end.x, MAP.position.y), MAP.end,
			Vector2(MAP.position.x, MAP.end.y)])


## A bar of a round length, at most a quarter of the map.
static func _scale_bar(screen: Control, factor: float) -> void:
	var most := MAP.size.x / 4.0 / factor
	var step := pow(10.0, floorf(log(most) / log(10.0)))
	var length := step
	for times in [2.0, 5.0]:
		if step * times <= most:
			length = step * times
	var from := Vector2(MAP.position.x + 8, MAP.end.y - 10)
	var to := from + Vector2(length * factor, 0)
	var colour: Color = screen.tone(screen.GREY)
	screen.draw_line(from, to, colour, 1.0)
	for end in [from, to]:
		screen.draw_line(end - Vector2(0, 4), end + Vector2(0, 4), colour, 1.0)
	screen.text(from.x, from.y - 8, "%d km" % roundi(length / 1000.0), colour, 11)


static func _arrow(screen: Control, from: Vector2, vector: Vector2, length: float,
		colour: Color) -> void:
	if vector.is_zero_approx():
		return
	var towards := vector.normalized() * Vector2(1, -1)
	var tip := from + towards * length
	screen.draw_line(from, tip, colour, 1.5, true)
	for turn in [2.6, -2.6]:
		screen.draw_line(tip, tip + towards.rotated(turn) * 8.0, colour, 1.5, true)


static func _rows(screen: Control, x: float, y: float, width: float, title: String,
		colour: Color, real: bool, rows: Array) -> void:
	var shade: Color = screen.RED if real else screen.tone(colour)
	screen.text(x, y, title, shade, 12)
	for row in rows:
		y += 16.0 if y >= 496.0 else 17.0
		screen.text(x, y, row[0], shade.darkened(0.3), 12)
		screen.draw_string(screen.font, Vector2(x + 60, y), row[1], HORIZONTAL_ALIGNMENT_RIGHT,
				width - 60, 12, shade)


static func _right(screen: Control, x: float, y: float, content: String,
		colour: Color) -> void:
	screen.draw_string(screen.font, Vector2(x - 200, y), content, HORIZONTAL_ALIGNMENT_RIGHT,
			200, 12, colour)


static func _clock(screen: Control, at_ms: float) -> String:
	return screen.data.date_text(at_ms).substr(11)


static func _span(length_ms: float) -> String:
	var seconds := int(maxf(length_ms, 0.0) / 1000.0)
	return "%02d:%02d:%02d" % [seconds / 3600, seconds / 60 % 60, seconds % 60]


static func _speed(metres_per_second: float) -> String:
	return "%.3f km/s" % (metres_per_second / 1000.0)


static func _distance(metres: float) -> String:
	return "%.1f km" % (metres / 1000.0)


## Counter-clockwise from the x axis of the common plane.
static func _heading(vector: Vector2) -> String:
	if vector.is_zero_approx():
		return "N/A"
	return "%.1f°" % fposmod(rad_to_deg(vector.angle()), 360.0)
