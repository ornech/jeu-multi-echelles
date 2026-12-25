extends RefCounted
## NAV (specs/noyau/mfd-pilote.md, 3.3, and specs/noyau/mfd-nav.md), after the prototype
## (tools/deck/mfd/nav_page.gd): in flight, a map with three views, the route indicator, the vessel
## in figures, the next point, two profiles of the approach, then times, light delays and the
## watch on the other bodies; in a jump, the transit; at a berth, the situation there.

const Flight := preload("res://pilot/mfd/flight.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const VIEWS := ["system", "route", "approach"]
const MAP := Rect2(8, 64, 384, 318)
## The route indicator: its centre and its radius.
const DIAL := Vector2(496, 116)
const DIAL_RADIUS := 28.0
## Below this route error, in degrees, the vessel is on course.
const ON_COURSE_DEG := 0.05


static func paint(screen: Control) -> void:
	var shown: float = screen.time_ms()
	var jump: Dictionary = screen.vessel().get("jump", {})
	if not jump.is_empty() and shown < float(jump.get("emerges_ms", 0)):
		_transit(screen, jump, shown)
		return
	var flight: Dictionary = screen.sky.operational(screen.subject).get("flight", {})
	if flight.is_empty():
		var berth = screen.vessel().get("berth")
		# After a clearance, the vessel keeps the orbit it reached until the jump.
		var waiting: bool = not screen.sky.followed(shown, screen.sky.route_settings).is_empty()
		var orbiting: bool = not screen.sky.orbiting().is_empty()
		_map(screen, screen.sky.last_flight if waiting else flight, shown, "route" if waiting
				or orbiting and view_of(screen) != 0 else "system")
		if orbiting:
			screen.text(8, 38, PlanPage.position(screen), screen.YELLOW)
			_vessel(screen, Flight.vessel(screen.sky, shown))
		elif berth == null or str(berth).is_empty():
			var circle: Dictionary = screen.sky.circling()
			screen.text(8, 38, screen.texts.text("client.pilot.no_flight") if circle.is_empty()
					else screen.t("nav.circle", {"to": circle.registration}), screen.YELLOW)
			_vessel(screen, Flight.vessel(screen.sky, shown))
		else:
			screen.text(8, 38, PlanPage.position(screen), screen.YELLOW)
			_berth(screen, str(berth))
		return
	screen.text(8, 38, screen.t("nav.route", {"from": screen.texts.place(flight.from),
			"to": screen.texts.place(flight.to)}) if screen.sky.orbiting().is_empty()
			else PlanPage.position(screen), screen.YELLOW)
	var view: String = VIEWS[view_of(screen)]
	_map(screen, flight, shown, view)
	screen.text(MAP.position.x + 6, MAP.position.y + 16, screen.t("nav.view",
			{"view": screen.t("nav.view." + view)}), screen.GREY, 12)
	screen.right(MAP.end.x - 6, MAP.end.y - 8, _status(screen, flight, shown), screen.GREEN)
	_figures(screen, flight, shown)
	_next(screen, flight, shown)
	_profiles(screen, flight, shown)
	_bottom(screen, flight, shown)


## The view a key chose; before that, the route of a departure, an approach or an orbit, a mere dot
## at the scale of the system, or else the system.
static func view_of(screen: Control) -> int:
	if screen.view >= 0:
		return screen.view
	var flight: Dictionary = screen.sky.operational(screen.subject).get("flight", {})
	return 0 if screen.sky.planned(flight).is_empty() and screen.sky.orbiting().is_empty() \
			else VIEWS.find("route")


## In a jump the position is not defined: the frame of the map holds the transit
## (specs/noyau/mfd-nav.md, 3.3), and the next point is the emergence.
static func _transit(screen: Control, jump: Dictionary, shown: float) -> void:
	var to: String = screen.texts.place(str(jump.get("to", "")))
	var started := float(jump.get("started_ms", 0))
	var emerges := float(jump.get("emerges_ms", 0))
	var done := clampf((shown - started) / maxf(emerges - started, 1.0), 0.0, 1.0)
	screen.text(8, 38, screen.t("nav.jump_title", {"to": to}), screen.YELLOW)
	screen.draw_rect(MAP, screen.GREEN_DIM, false)
	var x := MAP.position.x + 16
	var y := MAP.position.y + 40
	screen.text(x, y, screen.t("nav.transit"), screen.YELLOW, 14)
	screen.text(x, y + 30, screen.t("nav.jump_to", {"to": to}), screen.GREEN)
	var bar := Rect2(x, y + 50, MAP.size.x - 32, 16)
	screen.draw_rect(bar, screen.GREEN_DIM, false)
	screen.draw_rect(Rect2(bar.position, Vector2(bar.size.x * done, bar.size.y)), screen.GREEN)
	screen.right(bar.end.x, y + 90, screen.t("unit.pct_value", {"v": "%d" % floori(done * 100.0)}),
			screen.GREEN, 14)
	screen.text(x, y + 120, screen.t("nav.emerges", {"span": screen.span(emerges - shown),
			"clock": screen.clock(emerges)}), screen.GREEN)
	if not screen.sky.bodies.has(jump.get("to", "")):
		screen.text(x, y + 150, screen.t("nav.emergence_zone", {"to": to}), screen.GREY)
		screen.text(x, y + 180, screen.t("nav.call_control", {"to": to}), screen.YELLOW)
	screen.text(8, MAP.end.y + 18, screen.t("nav.next", {"name": screen.t("nav.point.emergence"),
			"distance": screen.t("none"), "span": screen.span(emerges - shown),
			"speed": screen.t("nav.kept")}), screen.GREEN, 12)


## At a berth (specs/noyau/mfd-nav.md, 3.4). Every station with a dock is taken as controlled
## (simplification, until the control zone of each place is in the data).
static func _berth(screen: Control, station: String) -> void:
	var body := ""
	for dock: Dictionary in screen.sky.docks:
		if str(dock.get("name", "")) == station:
			body = screen.texts.text(str(dock.get("body", "")))
	var offered := PlanPage.clearance_distances(screen)
	var vessel: Dictionary = screen.vessel()
	var title: String = screen.t("nav.holding" if vessel.get("holding", false) else "nav.berth")
	_rows(screen, 400, 76, 192, title, screen.GREEN, [
		[screen.t("nav.station"), station],
		[screen.t("nav.body"), body if not body.is_empty() else screen.t("none")],
		[screen.t("nav.control"), screen.t("nav.control_name", {"station": station})],
		[screen.t("nav.clearance"), screen.t("nav.clearance_value", {
				"km": PlanPage.clearance_distance(screen) / 1000,
				"min": offered[0] / 1000}) if not offered.is_empty() else screen.t("none")],
		[screen.t("nav.reserve"), screen.t("nav.reserve_value", {
				"au": "%.2f" % (float(vessel.get("jump_reserve_m", 0)) / Flight.AU_M),
				"n": "%d" % floori(PlanPage.charge(screen) * 100.0)})],
	])


## The line under the map: the next point, its distance, the time left and the speed aimed at
## there (specs/noyau/mfd-nav.md, 3.2).
static func _next(screen: Control, flight: Dictionary, shown: float) -> void:
	var next := Flight.next_point(screen.sky, flight, shown)
	var line: String = screen.t("nav.next_drift") if next.point == "drift" \
			else screen.t("nav.next", {"name": screen.t("nav.point." + str(next.point)),
			"distance": distance(screen, next.distance),
			"span": screen.span(maxf(float(next.time_ms) - shown, 0.0)),
			"speed": _speed(screen, next.speed)})
	screen.text(8, MAP.end.y + 18, line, screen.GREEN, 12)


static func _status(screen: Control, flight: Dictionary, time_ms: float) -> String:
	if time_ms >= float(flight.end_ms):
		return screen.t("dry") if flight.runs_dry \
				else screen.t("nav.arrived")
	if not screen.sky.orbiting().is_empty():
		return screen.t("nav.insertion")
	if time_ms < Flight.turn_end(flight):
		return screen.t("nav.turning")
	return screen.t("nav.first_thrust" if time_ms < float(flight.switch_at_ms)
			else "nav.second_thrust")


static func _figures(screen: Control, flight: Dictionary, time: float) -> void:
	var near := Flight.approach(screen.sky, flight, time)
	var none: String = screen.t("none")
	var sighted: bool = near.has("closing")
	var error: float = Flight.route_error(near)
	screen.text(400, 76, screen.t("nav.indicator"), screen.YELLOW, 12)
	_dial(screen, near)
	_rows(screen, 400, 148, 192, "", screen.YELLOW, [
		[screen.t("nav.distance"), distance(screen, near.distance)],
		[screen.t("nav.closing"), _speed(screen, near.closing) if sighted else none],
		[screen.t("nav.error"), _error(screen, error)],
		[screen.t("nav.correction"), _error(screen, -error)],
		[screen.t("nav.miss"), none if is_nan(error) else (screen.t("nav.receding")
				if absf(error) >= PI / 2.0 else distance(screen, near.distance * sin(absf(error))))],
	])
	_vessel(screen, near.own, 256)


## The route indicator: the line of sight to the target, up, and the relative velocity
## against it; the angle between the two is the route error.
static func _dial(screen: Control, near: Dictionary) -> void:
	screen.draw_arc(DIAL, DIAL_RADIUS, 0.0, TAU, 32, screen.GREEN_DIM, 1.0, true)
	screen.draw_line(DIAL, DIAL + Vector2(0, -DIAL_RADIUS), screen.GREY, 1.0, true)
	var sight: Vector2 = near.sight if near.has("closing") else Vector2.ZERO
	var velocity: Vector2 = near.velocity
	if sight.is_zero_approx() or velocity.is_zero_approx():
		return
	_arrow(DIAL, velocity.rotated(PI / 2.0 - sight.angle()), DIAL_RADIUS - 2.0, screen.GREEN,
			screen)


## An angle with its side; a positive angle is to the left.
static func _error(screen: Control, angle: float) -> String:
	if is_nan(angle):
		return screen.t("none")
	var degrees := rad_to_deg(absf(angle))
	if degrees < ON_COURSE_DEG:
		return screen.t("nav.on_course")
	return screen.t("nav.left" if angle > 0.0 else "nav.right", {"v": "%.1f" % degrees})


## Seen from the central body, or from the one orbited.
static func _vessel(screen: Control, own: Dictionary, y := 220.0) -> void:
	var frame := str(screen.sky.operational(screen.subject).get("frame", ""))
	var orbited := str(screen.sky.orbiting().get("body", ""))
	if not orbited.is_empty():
		var centre := Flight.body_state(screen.sky, orbited, screen.time_ms())
		own = {"position": own.position - centre.position, "velocity": own.velocity
				- centre.velocity, "thrust": own.thrust}
		frame = orbited
	var altitude: float = own.position.length() - Flight.radius(screen.sky, frame)
	_rows(screen, 400, y, 192, screen.t("nav.vessel"), screen.GREEN, [
		[screen.t("nav.speed"), _speed(screen, own.velocity.length())],
		[screen.t("nav.velocity_heading"), _heading(screen, own.velocity)],
		[screen.t("nav.thrust_heading"), _heading(screen, own.thrust)],
		[screen.t("nav.acceleration"), screen.t("unit.m_s2_value",
				{"v": "%.2f" % own.thrust.length()})],
		[screen.t("nav.centre", {"body": screen.texts.text(frame)}),
				distance(screen, own.position.length())],
		[screen.t("nav.altitude"), distance(screen, altitude) if altitude > 0.0
				else screen.t("nav.below_ground")],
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
	var own: Vector2 = Flight.along(screen.sky, flight, time).position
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
		[screen.t("nav.distance"), distance(screen, now)],
		[screen.t("nav.closest"), distance(screen, other.distance)],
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
				distance(screen, top) if chart == 0 else _speed(screen, top)}), screen.GREY_DIM)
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
## and zooms with the distance left. ROUTE follows the body orbited, in orbit.
static func _map(screen: Control, flight: Dictionary, shown: float, view: String) -> void:
	var sky = screen.sky
	var relative := view == "approach"
	var own: Dictionary = Flight.vessel(sky, shown)
	var near := {} if flight.is_empty() else Flight.approach(sky, flight, shown)
	var orbited := str(sky.orbiting().get("body", "")) if view == "route" else ""
	# The point of the map for a position at a time.
	var seen := func(position: Vector2, time: float) -> Vector2:
		if not orbited.is_empty():
			return position - Flight.body_state(sky, orbited, time).position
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
			path.append(seen.call(Flight.along(sky, flight, time).position, time))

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
			if orbited.is_empty():
				bounds = Rect2(path[0], Vector2.ZERO)
			else:
				var half := Flight.Orbiting.radius(sky.orbiting())
				bounds = Rect2(-half, -half, 2 * half, 2 * half)
			for point in path:
				bounds = bounds.expand(point)
			bounds = bounds.expand(seen.call(own.position, shown))
			bounds = bounds.grow(maxf(maxf(bounds.size.x, bounds.size.y) * 0.12, 1000.0))
		"approach":
			var half: float = maxf(near.distance * 1.25, 20000.0)
			bounds = Rect2(-half, -half, 2 * half, 2 * half)
	var factor := scale(bounds, screen.map_zoom)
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
				_ring(screen, place, radius, seen.call(Vector2.ZERO, shown))
		if not sky.orbiting().is_empty():
			var body := Flight.body_state(sky, str(sky.orbiting().body), shown)
			_ring(screen, place, Flight.Orbiting.radius(sky.orbiting()),
					seen.call(body.position, shown), screen.YELLOW)
		for key: String in sky.around():
			_body(screen, key, place.call(seen.call(Flight.body_state(sky, key, shown).position, shown)),
					Flight.radius(sky, key) * factor)
		if not flight.is_empty():
			var made: Dictionary = sky.planned(flight)
			if made.has("orbit_radius"):
				_ring(screen, place, made.orbit_radius)
			# Where the destination will be when the vessel gets there.
			if shown < float(flight.end_ms):
				_mark(screen, place.call(Vector2(float(flight.arrival_x_m),
						float(flight.arrival_y_m)) if made.is_empty() and orbited.is_empty()
						else path[path.size() - 1]), screen.t("nav.arrival_mark"), screen.YELLOW)
			_mark(screen, place.call(Vector2(float(flight.departure_x_m),
					float(flight.departure_y_m)) if made.is_empty() and orbited.is_empty()
					else path[0]), screen.t("nav.departure_mark"), screen.GREY_DIM)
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
		var flip: Vector2 = place.call(seen.call(Flight.along(sky, flight, switch).position, switch))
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


## An orbit around `centre`, `place` giving the point of the screen for a position.
static func _ring(screen: Control, place: Callable, radius: float, centre := Vector2.ZERO,
		colour := Color(0.0, 0.5, 0.0)) -> void:
	var circle := PackedVector2Array()
	for step in 181:
		circle.append(place.call(centre + Vector2.from_angle(TAU * step / 180.0) * radius))
	_line(screen, circle, Color(colour, 0.6), 1.0)


## Screen pixels per metre for `bounds`. Bounds without area (no body known yet, the vessel at the
## origin) are widened to a kilometre, so the factor stays finite.
static func scale(bounds: Rect2, zoom: float) -> float:
	if not bounds.has_area():
		bounds = bounds.grow(1000.0)
	return minf(MAP.size.x / bounds.size.x, MAP.size.y / bounds.size.y) * zoom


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


static func distance(screen: Control, metres: float) -> String:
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
