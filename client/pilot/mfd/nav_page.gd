extends RefCounted
## NAV (specs/noyau/mfd-pilote.md, 3.3, and specs/noyau/mfd-nav.md): in flight the map, the route
## in figures, the vessel and the schedule; in a jump, the transit; at a berth, the situation there.

const Figures := preload("res://pilot/figures.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const VIEWS := ["system", "route", "approach"]
const MAP := Rect2(8, 96, 584, 402)
## The route indicator: its centre and its radius.
const DIAL := Vector2(84, 178)
const DIAL_RADIUS := 66.0
## Below this route error, in degrees, the vessel is on course.
const ON_COURSE_DEG := 0.05
## From this distance on, in metres, tenths of a kilometre tell nothing.


## What the page can show as things stand.
static func subs(screen: Control) -> Array:
	if jumping(screen):
		return ["transit"]
	if not display_flight(screen).is_empty():
		return ["map", "route", "vessel", "schedule"]
	return ["map", "vessel"] if str(_berth_of(screen)).is_empty() else ["map", "berth"]


static func jumping(screen: Control) -> bool:
	var jump: Dictionary = screen.vessel().get("jump", {})
	return not jump.is_empty() and screen.time_ms() < float(jump.get("emerges_ms", 0))


static func _berth_of(screen: Control) -> String:
	var berth = screen.vessel().get("berth")
	return "" if berth == null else str(berth)


static func can_surface_reference(screen: Control) -> bool:
	var flight: Dictionary = display_flight(screen)
	return Flight.is_surface_flight(screen.sky, flight)


## The active flight, or the last completed one kept for post-arrival analysis.
static func display_flight(screen: Control) -> Dictionary:
	return screen.sky.displayed_flight(screen.subject, screen.time_ms())


static func completed(screen: Control, flight: Dictionary) -> bool:
	return screen.sky.flight_completed(flight, screen.time_ms())


static func paint(screen: Control) -> void:
	var shown: float = screen.time_ms()
	var flight: Dictionary = display_flight(screen)
	match screen.sub():
		"transit":
			_transit(screen, screen.vessel().jump, shown)
			return
		"map":
			screen.title(_title(screen, flight))
			if flight.is_empty():
				# After a clearance, the vessel drifts near the place it left until the jump.
				var waiting: bool = screen.sky.cleared()
				var orbiting: bool = not screen.sky.orbiting().is_empty()
				_map(screen, screen.sky.last_flight if waiting else flight, shown, "route" if waiting
						or orbiting and view_of(screen) != 0 else "system")
				screen.row(MAP.end.y + 34, screen.t("nav.speed"), Figures.speed(screen.texts,
						_seen(screen, Flight.vessel(screen.sky, shown)).velocity.length()))
				return
			_map(screen, flight, shown, VIEWS[view_of(screen)])
			var next := Flight.next_point(screen.sky, flight, shown)
			var y: float = screen.row(MAP.end.y + 34,
				screen.t("nav.completed") if completed(screen, flight) else _status(screen, flight, shown),
					screen.t("none") if next.point == "drift"
					else screen.span(maxf(float(next.time_ms) - shown, 0.0)), screen.YELLOW)
			var near := _approach(screen, flight, shown)
			screen.row(y, screen.t("nav.distance"), Figures.kilometres(screen.texts, near.distance))
		"route":
			screen.title(_title(screen, flight))
			_route(screen, flight, shown)
		"vessel":
			screen.title(_title(screen, flight))
			var vessel := Flight.vessel(screen.sky, shown)
			if Flight.is_surface_flight(screen.sky, flight):
				vessel = Flight.surface_course_state(screen.sky, str(flight.from_body), shown) \
						if screen.surface_reference else Flight.body_relative_course_state(
							screen.sky, str(flight.from_body), shown)
			_vessel(screen, vessel, shown)
		"schedule":
			screen.title(_title(screen, flight))
			_schedule(screen, flight, shown)
		"berth":
			screen.title(_title(screen, flight))
			_berth(screen, _berth_of(screen))


## Where the vessel is or goes, on the line under the header.
static func _title(screen: Control, flight: Dictionary) -> String:
	if not screen.sky.orbiting().is_empty():
		return PlanPage.position(screen)
	if not flight.is_empty():
		return screen.trip(flight.from, flight.to)
	if not _berth_of(screen).is_empty():
		return PlanPage.position(screen)
	var circle: Dictionary = screen.sky.circling()
	return screen.texts.text("client.pilot.no_flight") if circle.is_empty() \
			else screen.t("nav.circle", {"to": circle.registration})


## The view a key chose; before that, the route of the flight or the orbit, or else the system.
static func view_of(screen: Control) -> int:
	if screen.view >= 0:
		return screen.view
	var flight: Dictionary = screen.sky.operational(screen.subject).get("flight", {})
	return 0 if flight.is_empty() and screen.sky.orbiting().is_empty() \
			else VIEWS.find("route")


static func _approach(screen: Control, flight: Dictionary, shown: float) -> Dictionary:
	if Flight.is_surface_flight(screen.sky, flight):
		return Flight.surface_approach(screen.sky, flight, shown) if screen.surface_reference \
				else Flight.body_relative_approach(screen.sky, flight, shown)
	return Flight.approach(screen.sky, flight, shown)


## In a jump the position is not defined: the transit is all there is to show
## (specs/noyau/mfd-nav.md, 3.3).
static func _transit(screen: Control, jump: Dictionary, shown: float) -> void:
	var to: String = str(jump.get("to", ""))
	var started := float(jump.get("started_ms", 0))
	var emerges := float(jump.get("emerges_ms", 0))
	var done := clampf((shown - started) / maxf(emerges - started, 1.0), 0.0, 1.0)
	screen.title(screen.t("nav.jump_title", {"to": screen.texts.place(to)}))
	screen.centred(300, 200, screen.span(emerges - shown), screen.GREEN, screen.BIG)
	screen.bar(Rect2(12, 232, 576, 34), done, screen.GREEN)
	var y: float = screen.row(320, screen.t("nav.transit"),
			screen.t("unit.pct_value", {"v": "%d" % floori(done * 100.0)}))
	y = screen.row(y, screen.t("nav.point.emergence"), screen.clock(emerges))
	if not screen.sky.bodies.has(to):
		screen.row(y, screen.t("nav.control"), screen.t("nav.control_name",
				{"station": screen.texts.place(to)}), screen.YELLOW)


## At a berth (specs/noyau/mfd-nav.md, 3.4). Every station with a dock is taken as controlled
## (simplification, until the control zone of each place is in the data).
static func _berth(screen: Control, station: String) -> void:
	var body := ""
	for dock: Dictionary in screen.sky.docks:
		if str(dock.get("name", "")) == station:
			body = screen.texts.text(str(dock.get("body", "")))
	var offered := PlanPage.clearance_distances(screen)
	var vessel: Dictionary = screen.vessel()
	var y: float = screen.TOP
	for line: Array in [
		[screen.t("nav.body"), body if not body.is_empty() else screen.t("none")],
		[screen.t("nav.control"), screen.t("nav.control_name", {"station": station})],
		[screen.t("nav.clearance"), screen.t("nav.clearance_value", {
				"km": PlanPage.clearance_distance(screen) / 1000,
				"min": offered[0] / 1000}) if not offered.is_empty() else screen.t("none")],
		[screen.t("nav.reserve"), screen.t("nav.reserve_value", {
				"au": Figures.decimal(float(vessel.get("jump_reserve_m", 0)) / Flight.AU_M, 2),
				"n": "%d" % floori(PlanPage.charge(screen) * 100.0)})],
	]:
		y = screen.row(y, line[0], line[1])


static func _status(screen: Control, flight: Dictionary, time_ms: float) -> String:
	if time_ms >= float(flight.end_ms):
		return screen.t("dry") if flight.runs_dry \
				else screen.t("nav.arrived")
	if not screen.sky.orbiting().is_empty():
		return screen.t("nav.insertion")
	if flight.has("manual"):
		return screen.t("nav.by_hand")
	return screen.t("nav.first_thrust" if time_ms < float(flight.switch_at_ms)
			else "nav.second_thrust")


## The indicator with the route error, then the distance left, the closing speed and the next point
## (specs/noyau/mfd-nav.md, 3.2).
static func _route(screen: Control, flight: Dictionary, shown: float) -> void:
	var near := _approach(screen, flight, shown)
	var none: String = screen.t("none")
	var error: float = Flight.route_error(near)
	_dial(screen, near)
	screen.text(180, 140, screen.t("nav.error"), screen.LABEL)
	screen.text(180, 172, _error(screen, error), screen.GREEN)
	screen.text(180, 212, screen.t("nav.correction"), screen.LABEL)
	screen.text(180, 244, _error(screen, -error), screen.YELLOW)
	var next := Flight.next_point(screen.sky, flight, shown)
	var drifting: bool = next.point == "drift"
	var y := 300.0
	for line: Array in [
		[screen.t("nav.distance"), Figures.kilometres(screen.texts, near.distance)],
		[screen.t("nav.closing"), Figures.speed(screen.texts, near.closing) if near.has("closing") else none],
		[screen.t("nav.miss"), none if is_nan(error) else (screen.t("nav.receding")
				if absf(error) >= PI / 2.0 else Figures.kilometres(screen.texts, near.distance * sin(absf(error))))],
		[screen.t("nav.next"), screen.t("nav.point." + str(next.point)) if not drifting
				else none if shown < float(flight.end_ms) else screen.t("dry"), screen.YELLOW],
	]:
		y = screen.row(y, line[0], line[1], line[2] if line.size() > 2 else screen.GREEN)
	if drifting:
		return
	y = screen.row(y, screen.t("nav.in"), screen.span(maxf(float(next.time_ms) - shown, 0.0)),
			screen.YELLOW)
	y = screen.row(y, screen.t("nav.distance"), Figures.kilometres(screen.texts, next.distance), screen.YELLOW)
	screen.row(y, screen.t("nav.aimed"), Figures.speed(screen.texts, next.speed), screen.YELLOW)


## The route indicator: the line of sight to the target, up, and the relative velocity
## against it; the angle between the two is the route error.
static func _dial(screen: Control, near: Dictionary) -> void:
	screen.draw_arc(DIAL, DIAL_RADIUS, 0.0, TAU, 48, screen.GREEN_DIM, 2.0, true)
	screen.draw_line(DIAL, DIAL + Vector2(0, -DIAL_RADIUS), screen.GREY, 2.0, true)
	var sight: Vector2 = near.sight if near.has("closing") else Vector2.ZERO
	var velocity: Vector2 = near.velocity
	if sight.is_zero_approx() or velocity.is_zero_approx():
		return
	_arrow(DIAL, velocity.rotated(PI / 2.0 - sight.angle()), DIAL_RADIUS - 4.0, screen.GREEN,
			screen)


## An angle with its side; a positive angle is to the left.
static func _error(screen: Control, angle: float) -> String:
	if is_nan(angle):
		return screen.t("none")
	var degrees := rad_to_deg(absf(angle))
	if degrees < ON_COURSE_DEG:
		return screen.t("nav.on_course")
	return screen.t("nav.left" if angle > 0.0 else "nav.right", {"v": Figures.decimal(degrees, 1)})


## The vessel seen from the body it orbits, if any.
static func _seen(screen: Control, own: Dictionary) -> Dictionary:
	var orbited := str(screen.sky.orbiting().get("body", ""))
	if orbited.is_empty():
		return own
	var centre := Flight.body_state(screen.sky, orbited, screen.time_ms())
	return {"position": own.position - centre.position, "velocity": own.velocity
			- centre.velocity, "thrust": own.thrust}


## Seen from the central body, or from the one orbited.
static func _vessel(screen: Control, state: Dictionary, shown: float) -> void:
	var own := _seen(screen, state)
	var frame := str(screen.sky.orbiting().get("body",
			screen.sky.operational(screen.subject).get("frame", "")))
	var altitude: float = own.position.length() - Flight.radius(screen.sky, frame)
	var reference := str(screen.settings.get("light_reference", ""))
	var y: float = screen.TOP
	for line: Array in [
		[screen.t("nav.speed"), Figures.speed(screen.texts, own.velocity.length())],
		[screen.t("nav.velocity_heading"), _heading(screen, own.velocity)],
		[screen.t("nav.thrust_heading"), _heading(screen, own.thrust)],
		[screen.t("nav.acceleration"), screen.t("unit.m_s2_value",
				{"v": Figures.decimal(own.thrust.length(), 2)})],
		[screen.t("nav.centre", {"body": screen.texts.text(frame)}),
				Figures.kilometres(screen.texts, own.position.length())],
		[screen.t("nav.altitude"), Figures.kilometres(screen.texts, altitude) if altitude > 0.0
				else screen.t("nav.below_ground")],
		[screen.t("nav.light", {"body": screen.texts.text(reference)}), _delay(screen,
				Flight.delay(screen.sky, state.position, reference, shown)), screen.YELLOW],
	]:
		y = screen.row(y, line[0], line[1], line[2] if line.size() > 2 else screen.GREEN)


## The times of the flight, then the watch on the body passed nearest.
static func _schedule(screen: Control, flight: Dictionary, time: float) -> void:
	var y: float = screen.TOP
	var lines := [
		[screen.t("nav.departure"), screen.clock(float(flight.departure_ms))],
		[screen.t("nav.switch"), screen.clock(float(flight.switch_at_ms))],
		[screen.t("nav.arrival"), screen.clock(float(flight.arrival_ms))],
		[screen.t("nav.arrival_in"), screen.span(float(flight.end_ms) - time)
				if time < float(flight.end_ms) else screen.t("nav.over"), screen.YELLOW],
	]
	if flight.has("manual"):
		# By hand, the only time ahead is that of the braking the autopilot will do.
		var braking := float(flight.manual.get("braking_ms", 0))
		var ahead := time < braking
		lines = [
			[screen.t("nav.by_hand"), screen.clock(float(flight.departure_ms))],
			[screen.t("prog.braking"), screen.clock(braking) if ahead else screen.t("none")],
			[screen.t("nav.in"), screen.span(braking - time) if ahead else screen.t("none"),
					screen.YELLOW],
		]
	for line: Array in lines:
		y = screen.row(y, line[0], line[1], line[2] if line.size() > 2 else screen.GREEN)
	var other := Flight.closest_pass(screen.sky, flight)
	if other.is_empty():
		return
	var own: Vector2 = Flight.state(flight, time).position
	var now: float = own.distance_to(Flight.body_state(screen.sky, other.body, time).position)
	y += 24.0
	screen.text(12, y, screen.t("nav.watch", {"body": screen.texts.text(other.body).to_upper()}),
			screen.GREY)
	y += screen.LINE
	for line: Array in [
		[screen.t("nav.distance"), Figures.kilometres(screen.texts, now)],
		[screen.t("nav.closest"), Figures.kilometres(screen.texts, other.distance)],
		[screen.t("nav.pass"), screen.span(other.time_ms - time) if time < other.time_ms
				else screen.t("nav.passed")],
	]:
		y = screen.row(y, line[0], line[1])


## North up. SYSTEM and ROUTE are centred on the central body; APPROACH follows the destination
## and zooms with the distance left. ROUTE follows the body orbited, in orbit.
static func _map(screen: Control, flight: Dictionary, shown: float, view: String) -> void:
	var sky = screen.sky
	var relative := view == "approach"
	var same_body: bool = view == "route" and Flight.is_surface_flight(sky, flight)
	var surface: bool = screen.surface_reference and same_body
	var own: Dictionary = Flight.vessel(sky, shown)
	if same_body:
		own = Flight.surface_course_state(sky, str(flight.from_body), shown) if surface \
				else Flight.body_relative_course_state(sky, str(flight.from_body), shown)
	var near := {} if flight.is_empty() else (_approach(screen, flight, shown)
			if same_body else Flight.approach(sky, flight, shown))
	var orbited := str(sky.orbiting().get("body", "")) if view == "route" else ""
	# The point of the map for a position at a time.
	var seen := func(position: Vector2, time: float) -> Vector2:
		if same_body:
			return position
		if not orbited.is_empty():
			return position - Flight.body_state(sky, orbited, time).position
		if not relative:
			return position
		return position - Flight.target(sky, flight, time).position

	var path := PackedVector2Array()
	var times := PackedFloat64Array()
	var end := 0.0 if flight.is_empty() else Flight.shown_end(sky, flight)
	var by_hand: bool = flight.has("manual")
	if not flight.is_empty():
		var steps := 240
		for step in steps + 1:
			# Closer steps near the arrival, where the approach view zooms in.
			var left := 1.0 - float(step) / steps
			var time := lerpf(end, float(flight.departure_ms), left * left)
			times.append(time)
			var path_point: Vector2 = seen.call(Flight.state(flight, time).position, time)
			if same_body:
				var state := Flight.surface_flight_state(sky, str(flight.from_body), flight, time) if surface \
						else Flight.body_relative_flight_state(sky, str(flight.from_body), flight, time)
				path_point = state.position
			path.append(path_point)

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
			if same_body:
				var extent := 1000.0
				for point in path:
					extent = maxf(extent, point.length())
				bounds = Rect2(-extent, -extent, 2.0 * extent, 2.0 * extent).grow(extent * 0.12)
			elif orbited.is_empty():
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
	var middle := Vector2.ZERO if same_body else bounds.get_center()
	# Enlarged, the map follows the vessel.
	if screen.map_zoom > 1.0:
		middle = seen.call(own.position, shown)
	# North up: the y axis of the screen points down.
	var place := func(point: Vector2) -> Vector2:
		return MAP.get_center() + (point - middle) * Vector2(factor, -factor)
	screen.draw_rect(MAP, screen.GREEN_DIM, false)
	# The names, written last, the ends of the route first: one that would cover another is left out.
	var names := []
	var taken: Array[Rect2] = []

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
			_body(screen, key, place.call(Vector2.ZERO if same_body and key == str(flight.from_body)
					else seen.call(Flight.body_state(sky, key, shown).position, shown)),
					Flight.radius(sky, key) * factor, names)
		if not flight.is_empty():
			# Where the destination will be when the vessel gets there.
			if by_hand:
				if flight.manual.has("braking_ms"):
					_mark(screen, place.call(path[path.size() - 1]), screen.t("nav.braking_mark"),
							screen.YELLOW, names)
			elif shown < end:
				_mark(screen, place.call(path[path.size() - 1]), screen.t("nav.arrival_mark"), screen.YELLOW, names)
			_mark(screen, place.call(path[0]), screen.t("nav.departure_mark"),
					screen.GREY, names)
	else:
		var to := str(flight.get("to_body", ""))
		if Flight.in_frame(sky, to):
			_body(screen, to, place.call(Vector2.ZERO), Flight.radius(sky, to) * factor, names)
		var from := str(flight.get("from_body", ""))
		if from != to and Flight.in_frame(sky, from):
			_body(screen, from, place.call(seen.call(Flight.body_state(sky, from, shown).position,
					shown)), Flight.radius(sky, from) * factor, names)

	var here: Vector2 = place.call(seen.call(own.position, shown))
	if not flight.is_empty():
		var behind := PackedVector2Array()
		var ahead := PackedVector2Array()
		for step in path.size():
			if times[step] < shown:
				behind.append(place.call(path[step]))
			elif times[step] > shown:
				ahead.append(place.call(path[step]))
		if shown < end:
			behind.append(here)
			ahead.insert(0, here)
			# Sight line to where the destination is now.
			_line(screen, PackedVector2Array([here, place.call(seen.call(near.target.position,
					shown))]), Color(screen.GREY_DIM, 0.4), 1.0)
		_line(screen, behind, Color(screen.GREEN, 0.5), 2.5)
		_line(screen, ahead, screen.GREEN, 2.5)
		var switch := float(flight.switch_at_ms)
		var flip_point: Vector2 = seen.call(Flight.state(flight, switch).position, switch)
		if same_body:
			var switch_state := Flight.surface_flight_state(sky, str(flight.from_body), flight, switch) if surface \
					else Flight.body_relative_flight_state(sky, str(flight.from_body), flight, switch)
			flip_point = switch_state.position
		var flip: Vector2 = place.call(flip_point)
		if MAP.has_point(flip) and not by_hand:
			screen.draw_line(flip - Vector2(8, 0), flip + Vector2(8, 0), screen.GREY, 2.0)
			screen.draw_line(flip - Vector2(0, 8), flip + Vector2(0, 8), screen.GREY, 2.0)
	if MAP.has_point(here):
		screen.draw_circle(here, 6.0, screen.GREY)
		if not flight.is_empty() and shown < end and screen.show_vectors:
			_arrow(here, near.velocity if relative or surface else own.velocity, 64.0, screen.GREEN, screen)
			_arrow(here, own.thrust, 44.0, screen.YELLOW, screen)
	_scale_bar(screen, factor, taken)
	if screen.show_vectors:
		_label(screen, Vector2(MAP.position.x + 8, MAP.position.y + 28), screen.t(
				"nav.legend_relative" if relative else "nav.legend_speed"), screen.GREEN, taken)
		_label(screen, Vector2(MAP.position.x + 8, MAP.position.y + 58), screen.t("nav.legend_thrust"),
				screen.YELLOW, taken)
	for name: Array in names:
		_label(screen, name[0], name[1], name[2], taken)


## An orbit around `centre`, `place` giving the point of the screen for a position.
static func _ring(screen: Control, place: Callable, radius: float, centre := Vector2.ZERO,
		colour := Color8(38, 116, 92)) -> void:
	var circle := PackedVector2Array()
	for step in 181:
		circle.append(place.call(centre + Vector2.from_angle(TAU * step / 180.0) * radius))
	_line(screen, circle, Color(colour, 0.6), 1.5)


## Screen pixels per metre for `bounds`. Bounds without area (no body known yet, the vessel at the
## origin) are widened to a kilometre, so the factor stays finite.
static func scale(bounds: Rect2, zoom: float) -> float:
	if not bounds.has_area():
		bounds = bounds.grow(1000.0)
	return minf(MAP.size.x / bounds.size.x, MAP.size.y / bounds.size.y) * zoom


## A body at its true size, or a dot where it would be too small to be seen.
static func _body(screen: Control, key: String, at: Vector2, true_size: float,
		names: Array) -> void:
	var colour := Color(screen.settings.colours.get(key, screen.settings.neutral))
	var size := maxf(true_size, 5.0)
	var disc := PackedVector2Array()
	for step in 72:
		disc.append(at + Vector2.from_angle(TAU * step / 72.0) * size)
	for part in Geometry2D.intersect_polygons(disc, _frame()):
		screen.draw_colored_polygon(part, Color(colour, 0.7))
	if MAP.grow(-4.0).has_point(at):
		names.append([Vector2(at.x + minf(size, 60.0) + 6, at.y + 22), screen.texts.text(key),
				colour.lightened(0.3)])


static func _mark(screen: Control, at: Vector2, label: String, colour: Color,
		names: Array) -> void:
	if MAP.has_point(at):
		screen.draw_arc(at, 10.0, 0.0, TAU, 24, colour, 2.0, true)
		names.push_front([Vector2(at.x + 14, at.y - 6), label, colour])


## A name on the map, kept inside it, left out where it would cover one already written.
static func _label(screen: Control, at: Vector2, label: String, colour: Color,
		taken: Array[Rect2]) -> void:
	var room: float = screen.width_of(label)
	at.x = clampf(at.x, MAP.position.x + 4.0, MAP.end.x - room - 4.0)
	at.y = clampf(at.y, MAP.position.y + 24.0, MAP.end.y - 8.0)
	var covered := Rect2(at.x, at.y - 20.0, room, 26.0)
	for other in taken:
		if covered.intersects(other):
			return
	taken.append(covered)
	screen.text(at.x, at.y, label, colour)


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
static func _scale_bar(screen: Control, factor: float, taken: Array[Rect2]) -> void:
	var most := MAP.size.x / 4.0 / factor
	var step := pow(10.0, floorf(log(most) / log(10.0)))
	var length := step
	for times in [2.0, 5.0]:
		if step * times <= most:
			length = step * times
	var from := Vector2(MAP.position.x + 8, MAP.end.y - 14)
	var to := from + Vector2(length * factor, 0)
	screen.draw_line(from, to, screen.GREY, 2.0)
	for end in [from, to]:
		screen.draw_line(end - Vector2(0, 6), end + Vector2(0, 6), screen.GREY, 2.0)
	_label(screen, from - Vector2(0, 14), Figures.kilometres(screen.texts, length),
			screen.GREY, taken)


static func _arrow(from: Vector2, vector: Vector2, length: float, colour: Color,
		screen: Control) -> void:
	if vector.is_zero_approx():
		return
	var towards := vector.normalized() * Vector2(1, -1)
	var tip := from + towards * length
	screen.draw_line(from, tip, colour, 2.5, true)
	for turn in [2.6, -2.6]:
		screen.draw_line(tip, tip + towards.rotated(turn) * 14.0, colour, 2.5, true)


static func _delay(screen: Control, seconds: float) -> String:
	if seconds < 0.0:
		return screen.t("none")
	if seconds < 60.0:
		return screen.t("unit.s", {"v": Figures.decimal(seconds, 3)})
	return screen.t("unit.min_s", {"min": int(seconds) / 60, "s": "%02d" % (int(seconds) % 60)})


## Counter-clockwise from the x axis of the common plane.
static func _heading(screen: Control, vector: Vector2) -> String:
	if vector.is_zero_approx():
		return screen.t("none")
	return screen.t("unit.deg", {"v": Figures.decimal(
			fposmod(rad_to_deg(vector.angle()), 360.0), 1)})


