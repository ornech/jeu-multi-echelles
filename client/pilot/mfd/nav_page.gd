extends RefCounted
## NAV (specs/noyau/mfd-pilote.md, 3.3), after the prototype (tools/deck/mfd/nav_page.gd): a map
## with three views, the destination and the vessel in figures, two profiles of the approach, then
## times, light delays and the watch on the other bodies.

const Flight := preload("res://pilot/mfd/flight.gd")
const VIEWS := ["system", "route", "approach"]
const MAP := Rect2(8, 64, 384, 330)


static func paint(screen: Control) -> void:
	var shown: float = screen.time_ms()
	var flight: Dictionary = screen.sky.operational(screen.subject).get("flight", {})
	if flight.is_empty():
		screen.text(8, 38, screen.texts.text("client.pilot.no_flight"), screen.YELLOW)
		_map(screen, flight, shown, "system")
		_vessel(screen, Flight.vessel(screen.sky, shown))
		return
	screen.text(8, 38, screen.t("nav.route", {"from": flight.from, "to": flight.to}),
			screen.YELLOW)
	var view: String = VIEWS[screen.view]
	_map(screen, flight, shown, view)
	screen.text(MAP.position.x + 6, MAP.position.y + 16, screen.t("nav.view",
			{"view": screen.t("nav.view." + view)}), screen.GREY, 12)
	screen.right(MAP.end.x - 6, MAP.end.y - 8, _status(screen, flight, shown), screen.GREEN)
	_figures(screen, flight, shown)
	_profiles(screen, flight, shown)
	_bottom(screen, flight, shown)


static func _status(screen: Control, flight: Dictionary, time_ms: float) -> String:
	if time_ms >= float(flight.end_ms):
		return screen.t("dry") if flight.runs_dry \
				else screen.t("nav.arrived")
	return screen.t("nav.first_thrust" if time_ms < float(flight.switch_at_ms)
			else "nav.second_thrust")


static func _figures(screen: Control, flight: Dictionary, time: float) -> void:
	var near := Flight.approach(screen.sky, flight, time)
	var none: String = screen.t("none")
	var sighted: bool = near.has("closing")
	_rows(screen, 400, 76, 192, screen.t("nav.destination"), screen.YELLOW, [
		[screen.t("nav.distance"), _distance(screen, near.distance)],
		[screen.t("nav.closing"), _speed(screen, near.closing) if sighted else none],
		[screen.t("nav.relative"), _speed(screen, near.velocity.length())],
		[screen.t("nav.lateral"), _speed(screen, near.lateral) if sighted else none],
		[screen.t("nav.sight_rate"), screen.t("unit.deg_min", {"v": "%.3f" % rad_to_deg(
				near.sight_rate * 60.0)}) if sighted else none],
		[screen.t("nav.bearing"), _heading(screen, near.sight) if sighted else none],
	])
	_vessel(screen, near.own)


static func _vessel(screen: Control, own: Dictionary) -> void:
	var frame := str(screen.sky.operational(screen.subject).get("frame", ""))
	var altitude: float = own.position.length() - Flight.radius(screen.sky, frame)
	_rows(screen, 400, 220, 192, screen.t("nav.vessel"), screen.GREEN, [
		[screen.t("nav.speed"), _speed(screen, own.velocity.length())],
		[screen.t("nav.velocity_heading"), _heading(screen, own.velocity)],
		[screen.t("nav.thrust_heading"), _heading(screen, own.thrust)],
		[screen.t("nav.acceleration"), screen.t("unit.m_s2_value",
				{"v": "%.2f" % own.thrust.length()})],
		[screen.t("nav.centre", {"body": screen.texts.text(frame)}),
				_distance(screen, own.position.length())],
		[screen.t("nav.altitude"), _distance(screen, altitude) if altitude > 0.0
				else screen.t("nav.below_ground")],
		["x", _distance(screen, own.position.x)],
		["y", _distance(screen, own.position.y)],
	])


static func _bottom(screen: Control, flight: Dictionary, time: float) -> void:
	var ahead: String = screen.t("nav.over")
	if time < float(flight.switch_at_ms):
		ahead = screen.t("nav.switch_in", {"span": screen.span(float(flight.switch_at_ms) - time)})
	elif time < float(flight.end_ms):
		ahead = screen.t("nav.arrival_in", {"span": screen.span(float(flight.end_ms) - time)})
	_rows(screen, 8, 500, 180, screen.t("nav.schedule"), screen.GREEN, [
		[screen.t("nav.departure"), screen.clock(float(flight.departure_ms))],
		[screen.t("nav.switch"), screen.clock(float(flight.switch_at_ms))],
		[screen.t("nav.arrival"), screen.clock(float(flight.arrival_ms))],
		[screen.t("nav.in"), ahead],
	])
	var own: Vector2 = Flight.state(flight, time).position
	var reference := str(screen.settings.get("light_reference", ""))
	var away := Flight.delay(screen.sky, own, reference, time)
	_rows(screen, 206, 500, 180, screen.t("nav.light"), screen.YELLOW, [
		[screen.t("nav.departure"), _delay(screen,
				Flight.delay(screen.sky, own, str(flight.get("from_body", "")), time))],
		[screen.t("nav.destination_short"), _delay(screen,
				Flight.delay(screen.sky, own, str(flight.get("to_body", "")), time))],
		[screen.texts.text(reference), _delay(screen, away)],
		[screen.t("nav.round_trip"), _delay(screen, away * 2.0 if away >= 0.0 else away)],
	])
	var other := Flight.closest_pass(screen.sky, flight)
	if other.is_empty():
		return
	var now: float = own.distance_to(Flight.body_state(screen.sky, other.body, time).position)
	_rows(screen, 404, 500, 188, screen.t("nav.watch",
			{"body": screen.texts.text(other.body).to_upper()}), screen.GREEN, [
		[screen.t("nav.distance"), _distance(screen, now)],
		[screen.t("nav.closest"), _distance(screen, other.distance)],
		[screen.t("nav.at"), screen.clock(other.time_ms)],
		[screen.t("nav.pass"), screen.t("nav.pass_in", {"span": screen.span(other.time_ms - time)})
				if time < other.time_ms else screen.t("nav.passed")],
	])


## Distance to the destination and speed relative to it, over the whole flight.
static func _profiles(screen: Control, flight: Dictionary, shown: float) -> void:
	var samples: Array = [PackedFloat64Array(), PackedFloat64Array()]
	var steps := 120
	var departure := float(flight.departure_ms)
	var end := float(flight.end_ms)
	for step in steps + 1:
		var near := Flight.approach(screen.sky, flight, lerpf(departure, end, float(step) / steps))
		samples[0].append(near.distance)
		samples[1].append(near.velocity.length())
	var titles := [screen.t("nav.distance_profile"), screen.t("nav.speed_profile")]
	for chart in 2:
		var area := Rect2(8 + chart * 296, 420, 288, 56)
		var values: PackedFloat64Array = samples[chart]
		var top := 0.0
		for value in values:
			top = maxf(top, value)
		var colour: Color = screen.GREEN if chart == 1 else screen.YELLOW
		screen.text(area.position.x, area.position.y - 6, titles[chart], screen.GREY, 12)
		screen.right(area.end.x, area.position.y - 6, screen.t("nav.max", {"v":
				_distance(screen, top) if chart == 0 else _speed(screen, top)}), screen.GREY_DIM)
		screen.draw_rect(area, screen.GREEN_DIM, false)
		var line := PackedVector2Array()
		for step in values.size():
			line.append(Vector2(area.position.x + area.size.x * step / steps,
					area.end.y - area.size.y * 0.95 * values[step] / maxf(top, 1.0)))
		screen.draw_polyline(line, colour, 1.5, true)
		for cursor: Array in [[float(flight.switch_at_ms), screen.GREY_DIM], [shown, screen.GREY]]:
			var x: float = area.position.x + area.size.x * clampf((cursor[0] - departure)
					/ maxf(end - departure, 1.0), 0.0, 1.0)
			screen.draw_line(Vector2(x, area.position.y), Vector2(x, area.end.y), cursor[1], 1.0)


## North up. SYSTEM and ROUTE are centred on the central body; APPROACH follows the destination
## and zooms with the distance left.
static func _map(screen: Control, flight: Dictionary, shown: float, view: String) -> void:
	var sky = screen.sky
	var relative := view == "approach"
	var own: Dictionary = Flight.vessel(sky, shown)
	var near := {} if flight.is_empty() else Flight.approach(sky, flight, shown)
	# The point of the map for a position at a time.
	var seen := func(position: Vector2, time: float) -> Vector2:
		if not relative:
			return position
		return position - Flight.target(sky, flight, time).position

	var path := PackedVector2Array()
	var times := PackedFloat64Array()
	if not flight.is_empty():
		var steps := 240
		for step in steps + 1:
			# Closer steps near the arrival, where the approach view zooms in.
			var left := 1.0 - float(step) / steps
			var time := lerpf(float(flight.end_ms), float(flight.departure_ms), left * left)
			times.append(time)
			path.append(seen.call(Flight.state(flight, time).position, time))

	var bounds := Rect2()
	match view:
		"system":
			var widest := 0.0
			for key: String in sky.around():
				widest = maxf(widest, float(sky.bodies[key].get("orbit_radius_m", 0))
						+ Flight.radius(sky, key))
			widest = maxf(widest, own.position.length())
			bounds = Rect2(-widest, -widest, 2 * widest, 2 * widest).grow(widest * 0.06)
		"route":
			bounds = Rect2(path[0], Vector2.ZERO)
			for point in path:
				bounds = bounds.expand(point)
			bounds = bounds.grow(maxf(maxf(bounds.size.x, bounds.size.y) * 0.12, 1000.0))
		"approach":
			var half: float = maxf(near.distance * 1.25, 20000.0)
			bounds = Rect2(-half, -half, 2 * half, 2 * half)
	var factor: float = minf(MAP.size.x / bounds.size.x, MAP.size.y / bounds.size.y) * screen.map_zoom
	var middle := bounds.get_center()
	# Enlarged, the map follows the vessel.
	if screen.map_zoom > 1.0:
		middle = seen.call(own.position, shown)
	# North up: the y axis of the screen points down.
	var place := func(point: Vector2) -> Vector2:
		return MAP.get_center() + (point - middle) * Vector2(factor, -factor)
	screen.draw_rect(MAP, screen.GREEN_DIM, false)

	if not relative:
		for key: String in sky.around() if screen.show_orbits else []:
			var radius := float(sky.bodies[key].get("orbit_radius_m", 0))
			if radius > 0.0:
				var circle := PackedVector2Array()
				for step in 181:
					circle.append(place.call(Vector2.from_angle(TAU * step / 180.0) * radius))
				_line(screen, circle, Color(screen.GREEN_DIM, 0.6), 1.0)
		for key: String in sky.around():
			_body(screen, key, place.call(Flight.body_state(sky, key, shown).position),
					Flight.radius(sky, key) * factor)
		if not flight.is_empty():
			# Where the destination will be when the vessel gets there.
			if shown < float(flight.end_ms):
				_mark(screen, place.call(Vector2(float(flight.arrival_x_m),
						float(flight.arrival_y_m))), screen.t("nav.arrival_mark"), screen.YELLOW)
			_mark(screen, place.call(Vector2(float(flight.departure_x_m),
					float(flight.departure_y_m))), screen.t("nav.departure_mark"), screen.GREY_DIM)
	else:
		var to := str(flight.get("to_body", ""))
		if Flight.in_frame(sky, to):
			_body(screen, to, place.call(Vector2.ZERO), Flight.radius(sky, to) * factor)
		var from := str(flight.get("from_body", ""))
		if from != to and Flight.in_frame(sky, from):
			_body(screen, from, place.call(seen.call(Flight.body_state(sky, from, shown).position,
					shown)), Flight.radius(sky, from) * factor)

	var here: Vector2 = place.call(seen.call(own.position, shown))
	if not flight.is_empty():
		var behind := PackedVector2Array()
		var ahead := PackedVector2Array()
		for step in path.size():
			if times[step] < shown:
				behind.append(place.call(path[step]))
			elif times[step] > shown:
				ahead.append(place.call(path[step]))
		if shown < float(flight.end_ms):
			behind.append(here)
			ahead.insert(0, here)
			# Sight line to where the destination is now.
			_line(screen, PackedVector2Array([here, place.call(seen.call(near.target.position,
					shown))]), Color(screen.GREY_DIM, 0.4), 1.0)
		_line(screen, behind, Color(screen.GREEN, 0.4), 1.5)
		_line(screen, ahead, screen.GREEN, 1.5)
		var switch := float(flight.switch_at_ms)
		var flip: Vector2 = place.call(seen.call(Flight.state(flight, switch).position, switch))
		if MAP.has_point(flip):
			screen.draw_line(flip - Vector2(5, 0), flip + Vector2(5, 0), screen.GREY, 1.0)
			screen.draw_line(flip - Vector2(0, 5), flip + Vector2(0, 5), screen.GREY, 1.0)
	if MAP.has_point(here):
		screen.draw_circle(here, 3.5, screen.GREY)
		if not flight.is_empty() and shown < float(flight.end_ms) and screen.show_vectors:
			_arrow(here, near.velocity if relative else own.velocity, 38.0, screen.GREEN, screen)
			_arrow(here, own.thrust, 26.0, screen.YELLOW, screen)
	_scale_bar(screen, factor)
	screen.text(MAP.position.x + 6, MAP.position.y + 32, screen.t("nav.legend_relative"
			if relative else "nav.legend_speed"), screen.GREEN, 11)
	screen.text(MAP.position.x + 6, MAP.position.y + 46, screen.t("nav.legend_thrust"),
			screen.YELLOW, 11)
	screen.text(MAP.position.x + 6, MAP.position.y + 60, screen.t("nav.legend_switch"),
			screen.GREY, 11)


## A body at its true size, or a dot where it would be too small to be seen.
static func _body(screen: Control, key: String, at: Vector2, true_size: float) -> void:
	var colour := Color(screen.settings.colours.get(key, screen.settings.neutral))
	var size := maxf(true_size, 3.0)
	var disc := PackedVector2Array()
	for step in 72:
		disc.append(at + Vector2.from_angle(TAU * step / 72.0) * size)
	for part in Geometry2D.intersect_polygons(disc, _frame()):
		screen.draw_colored_polygon(part, Color(colour, 0.7))
	if MAP.grow(-4.0).has_point(at):
		screen.text(at.x + minf(size, 30.0) + 4, at.y + 14, screen.texts.text(key), colour, 11)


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
	screen.draw_line(from, to, screen.GREY, 1.0)
	for end in [from, to]:
		screen.draw_line(end - Vector2(0, 4), end + Vector2(0, 4), screen.GREY, 1.0)
	screen.text(from.x, from.y - 8, screen.t("unit.km", {"v": _grouped(length / 1000.0)}),
			screen.GREY, 11)


static func _arrow(from: Vector2, vector: Vector2, length: float, colour: Color,
		screen: Control) -> void:
	if vector.is_zero_approx():
		return
	var towards := vector.normalized() * Vector2(1, -1)
	var tip := from + towards * length
	screen.draw_line(from, tip, colour, 1.5, true)
	for turn in [2.6, -2.6]:
		screen.draw_line(tip, tip + towards.rotated(turn) * 8.0, colour, 1.5, true)


static func _rows(screen: Control, x: float, y: float, width: float, title: String,
		colour: Color, rows: Array) -> void:
	screen.text(x, y, title, colour, 12)
	for row in rows:
		y += 16.0 if y >= 496.0 else 17.0
		screen.text(x, y, row[0], colour.darkened(0.3), 12)
		screen.say(Vector2(x + 60, y), row[1], HORIZONTAL_ALIGNMENT_RIGHT,
				width - 60, 12, colour)


static func _speed(screen: Control, metres_per_second: float) -> String:
	return screen.t("unit.km_s", {"v": "%.3f" % (metres_per_second / 1000.0)})


static func _distance(screen: Control, metres: float) -> String:
	return screen.t("unit.km", {"v": "%.1f" % (metres / 1000.0)})


static func _delay(screen: Control, seconds: float) -> String:
	if seconds < 0.0:
		return screen.t("none")
	if seconds < 60.0:
		return screen.t("unit.s", {"v": "%.3f" % seconds})
	return screen.t("unit.min_s", {"min": int(seconds) / 60, "s": "%02d" % (int(seconds) % 60)})


## Counter-clockwise from the x axis of the common plane.
static func _heading(screen: Control, vector: Vector2) -> String:
	if vector.is_zero_approx():
		return screen.t("none")
	return screen.t("unit.deg", {"v": "%.1f" % fposmod(rad_to_deg(vector.angle()), 360.0)})


static func _grouped(value: float) -> String:
	var digits := str(roundi(value))
	var i := digits.length() - 3
	while i > 0:
		digits = digits.insert(i, " ")
		i -= 3
	return digits
