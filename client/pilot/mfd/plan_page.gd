extends RefCounted
## PLAN (specs/noyau/ordre-de-depart.md, 3.4): the search among the stations with a dock, the
## acceleration step, the estimate of the flight and the last answer to an order. The estimate is
## a display computation; the kernel alone decides, at the order. The lower half also renders the
## active flight plan from the pilot projection (specs/noyau/plan-visuel-du-vol.md).

const Flight := preload("res://pilot/mfd/flight.gd")

## At most this many stations listed.
const LISTED := 12
## Step shown at the opening: the largest permitted that does not exceed it.
const OPENING_MM_S2 := 1000
const ROUTE := Rect2(8, 326, 260, 148)
const TIMELINE := Rect2(8, 504, 584, 54)
const ROUTE_SAMPLES := 48
const INVERSION_PULSE_MS := 1000.0
## Accented letters and what they fold to, for a search without accents.
const FOLDED := {"à": "a", "â": "a", "ä": "a", "á": "a", "ã": "a", "å": "a", "ç": "c",
		"é": "e", "è": "e", "ê": "e", "ë": "e", "í": "i", "ì": "i", "î": "i", "ï": "i", "ñ": "n",
		"ó": "o", "ò": "o", "ô": "o", "ö": "o", "õ": "o", "ú": "u", "ù": "u", "û": "u", "ü": "u",
		"ý": "y", "ÿ": "y", "œ": "oe", "æ": "ae"}


## `text` in lower case, without accents.
static func fold(text: String) -> String:
	var folded := ""
	for letter in text.to_lower():
		folded += FOLDED.get(letter, letter)
	return folded


## The stations whose name or body contains the search, the berth left out, at most `LISTED`.
static func matches(screen: Control) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	var wanted := fold(screen.search)
	var berth := str(screen.vessel().get("berth", ""))
	for dock: Dictionary in screen.sky.docks:
		if dock.name == berth:
			continue
		# An empty search keeps every station: `contains` finds no empty text.
		if wanted.is_empty() or fold(dock.name).contains(wanted) \
				or fold(screen.texts.text(dock.body)).contains(wanted):
			found.append(dock)
			if found.size() == LISTED:
				break
	return found


## The station chosen, or empty.
static func chosen(screen: Control) -> Dictionary:
	var found := matches(screen)
	if found.is_empty():
		return {}
	return found[clampi(screen.choice, 0, found.size() - 1)]


## The steps of `pilote.json` that do not exceed the highest acceleration permitted.
static func steps(screen: Control) -> Array[int]:
	var permitted: Array[int] = []
	var highest := int(screen.vessel().get("max_acceleration_mm_s2", 0))
	for step: Variant in screen.settings.get("accelerations_mm_s2", []):
		if int(step) <= highest:
			permitted.append(int(step))
	return permitted


## The index of the step set, among the permitted ones; -1 when none is.
static func step_index(screen: Control) -> int:
	var permitted := steps(screen)
	if permitted.is_empty():
		return -1
	if screen.step < 0:
		var opening := 0
		for at in permitted.size():
			if permitted[at] <= OPENING_MM_S2:
				opening = at
		return opening
	return mini(screen.step, permitted.size() - 1)


## The acceleration set, in mm/s², or 0.
static func acceleration(screen: Control) -> int:
	var at := step_index(screen)
	return steps(screen)[at] if at >= 0 else 0


## Whether the station turns around the central body the vessel stands around.
static func reachable(screen: Control, dock: Dictionary) -> bool:
	var body: Dictionary = screen.sky.bodies.get(dock.body, {})
	var centre := str(body.get("centre", dock.body))
	return centre == str(screen.sky.operational(screen.subject).get("frame", ""))


## Whether DÉPART can send the order.
static func can_depart(screen: Control) -> bool:
	var dock := chosen(screen)
	return not dock.is_empty() and acceleration(screen) > 0 and reachable(screen, dock)


## The visual phase, derived only from the last pilot projection and its displayed time.
static func phase(screen: Control) -> String:
	var flight: Dictionary = screen.sky.operational(screen.subject).get("flight", {})
	if flight.is_empty():
		return "ready"
	var now: float = screen.time_ms()
	if bool(flight.get("runs_dry", false)) and now >= float(flight.get("end_ms",
			flight.get("arrival_ms", now))):
		return "fuel_exhausted"
	if now >= float(flight.get("arrival_ms", now)):
		return "docked"
	if now < float(flight.get("switch_at_ms", now)):
		return "accelerating"
	return "braking"


static func paint(screen: Control) -> void:
	var y := 46.0
	var cursor := "_" if screen.typing else ""
	screen.text(8, y, screen.t("plan.search", {"text": screen.search + cursor}),
			screen.YELLOW if screen.typing else screen.GREEN)
	var found := matches(screen)
	var dock := chosen(screen)
	if found.is_empty():
		screen.text(16, y + 24, screen.t("plan.none"), screen.GREY_DIM)
	for listed in found:
		y += screen.LINE
		var mine: bool = listed == dock
		screen.text(16, y + 6, screen.t("plan.station", {"name": listed.name,
				"body": screen.texts.text(listed.body)}), screen.YELLOW if mine else screen.GREEN_DIM)
	_estimate(screen, dock)
	_flight_plan(screen)
	var answer: Dictionary = screen.answer
	if not answer.is_empty():
		var accepted: bool = answer.get("type") == "intent.result" \
				and answer.get("outcome") == "accepted"
		screen.text(8, screen.SIDE - 16, screen.t("plan.accepted") if accepted
				else screen.texts.text(str(answer.get("reason", "client.feed_failed")),
				answer.get("params", {})), screen.GREEN if accepted else screen.RED, 12)


## The chosen station, its distance, and the flight at the acceleration set.
static func _estimate(screen: Control, dock: Dictionary) -> void:
	var y := 300.0
	var a := acceleration(screen)
	screen.text(8, y, screen.t("plan.acceleration", {"value": "%.1f" % (a / 1000.0)}),
			screen.GREEN)
	if dock.is_empty():
		return
	y += screen.LINE + 6
	screen.text(8, y, screen.t("plan.destination", {"name": dock.name,
			"body": screen.texts.text(dock.body)}), screen.GREY)
	if not reachable(screen, dock):
		screen.text(8, y + screen.LINE + 6, screen.t("plan.out_of_reach"), screen.AMBER)
		return
	var now := Time.get_ticks_msec()
	var target: Vector2 = screen.sky.orbit_point(screen.sky.bodies[dock.body], screen.time_ms())
	var length: float = screen.sky.vessel(now).distance_to(target)
	var rows := [[screen.t("plan.distance"), screen.t("unit.km",
			{"v": "%d" % roundi(length / 1000.0)})]]
	if a > 0:
		var duration_s := 2.0 * sqrt(length / (a / 1000.0))
		var vessel: Dictionary = screen.vessel()
		var start := float(vessel.get("dry_mass_kg", 0)) + float(vessel.get("load_kg", 0)) \
				+ float(vessel.get("fuel_kg", 0))
		var exhaust := maxf(float(vessel.get("exhaust_m_s", 0)), 1.0)
		var burned := start * (1.0 - exp(-(a / 1000.0) * duration_s / exhaust))
		var left := float(vessel.get("fuel_kg", 0)) - burned
		rows.append([screen.t("plan.duration"), screen.t("plan.about",
				{"v": screen.span(duration_s * 1000.0)})])
		rows.append([screen.t("plan.burned"), screen.t("plan.about",
				{"v": screen.t("plan.kg", {"v": "%d" % roundi(burned)})})])
		rows.append([screen.t("plan.left"), screen.t("plan.about",
				{"v": screen.t("plan.kg", {"v": "%d" % roundi(left)})}) if left >= 0.0
				else screen.t("plan.dry")])
	screen.column(8, y + screen.LINE + 6, screen.t("plan.flight"), screen.GREEN, rows)


## The active flight plan, rendered from the server flight projection. No state is sent back.
static func _flight_plan(screen: Control) -> void:
	var flight: Dictionary = screen.sky.operational(screen.subject).get("flight", {})
	if flight.is_empty():
		return
	var now: float = screen.time_ms()
	_route(screen, flight, now)
	_timeline(screen, flight, now)
	_details(screen, flight, now)


static func _details(screen: Control, flight: Dictionary, now: float) -> void:
	var vessel: Dictionary = screen.vessel()
	var current_fuel := float(vessel.get("fuel_kg", flight.get("departure_fuel_kg", 0)))
	var departure_fuel := float(flight.get("departure_fuel_kg", current_fuel))
	var end_fuel := float(flight.get("end_fuel_kg", current_fuel))
	var burned := maxf(departure_fuel - current_fuel, 0.0)
	screen.text(286, 326, screen.t("plan.state", {"value":
			screen.t("plan.phase." + phase(screen))}), screen.YELLOW)
	screen.column(286, 342, screen.t("plan.schedule"), screen.GREEN, [
		[screen.t("plan.eto_departure"), screen.clock(float(flight.departure_ms))],
		[screen.t("plan.eto_inversion"), screen.clock(float(flight.switch_at_ms))],
		[screen.t("plan.eto_arrival"), screen.clock(float(flight.arrival_ms))],
		[screen.t("plan.remaining"), _remaining(screen, flight, now)],
	])
	screen.column(438, 342, screen.t("plan.fuel"), screen.GREEN, [
		[screen.t("plan.at_departure"), _kg(screen, departure_fuel)],
		[screen.t("plan.burned_now"), _kg(screen, burned)],
		[screen.t("plan.at_arrival"), _kg(screen, end_fuel)],
		[screen.t("plan.current"), _kg(screen, current_fuel)],
	])


static func _remaining(screen: Control, flight: Dictionary, now: float) -> String:
	var current_phase := phase(screen)
	if current_phase == "fuel_exhausted" or current_phase == "docked":
		return screen.t("plan.complete")
	var next := float(flight.switch_at_ms) if now < float(flight.switch_at_ms) \
			else float(flight.arrival_ms)
	return screen.span(next - now)


static func _kg(screen: Control, value: float) -> String:
	return screen.t("plan.kg", {"v": "%d" % roundi(value)})


static func _route(screen: Control, flight: Dictionary, now: float) -> void:
	screen.text(8, ROUTE.position.y - 8, screen.t("plan.route"), screen.GREY, 12)
	screen.draw_rect(ROUTE, screen.GREEN_DIM, false, 1.0)
	var path := PackedVector2Array()
	var bounds := Rect2()
	for index in ROUTE_SAMPLES + 1:
		var at := lerpf(float(flight.departure_ms), float(flight.arrival_ms),
				float(index) / ROUTE_SAMPLES)
		var point: Vector2 = Flight.state(flight, at).position
		path.append(point)
		bounds = Rect2(point, Vector2.ZERO) if index == 0 else bounds.expand(point)
	bounds = bounds.grow(maxf(maxf(bounds.size.x, bounds.size.y) * 0.12, 1.0))
	var scale := minf((ROUTE.size.x - 18.0) / maxf(bounds.size.x, 1.0),
			(ROUTE.size.y - 18.0) / maxf(bounds.size.y, 1.0))
	var centre := bounds.get_center()
	var place := func(point: Vector2) -> Vector2:
		return ROUTE.get_center() + Vector2((point.x - centre.x) * scale,
				-(point.y - centre.y) * scale)
	var drawn_path := PackedVector2Array()
	for point in path:
		drawn_path.append(place.call(point))
	screen.draw_polyline(drawn_path, screen.GREEN, 1.5, true)
	var switch_at: Vector2 = place.call(Flight.state(flight, float(flight.switch_at_ms)).position)
	screen.draw_circle(switch_at, 4.0, screen.GREY)
	screen.text(switch_at.x + 6, switch_at.y - 4, screen.t("plan.inversion_short"),
			screen.GREY, 10)
	var current: Vector2 = place.call(Flight.state(flight, now).position)
	screen.draw_circle(current, 4.0, screen.YELLOW)
	var destination: Vector2 = place.call(Vector2(float(flight.arrival_x_m),
			float(flight.arrival_y_m)))
	screen.draw_circle(destination, 5.0, screen.GREEN, false, 1.0)
	screen.text(destination.x + 6, destination.y + 14, screen.t("plan.arrival_short"),
			screen.GREEN, 10)
	var thrust: Vector2 = Flight.state(flight, now).thrust
	if thrust.length() > 0.0:
		var direction := thrust.normalized() * 18.0 * Vector2(1.0, -1.0)
		screen.draw_line(current, current + direction, screen.YELLOW, 2.0, true)
	if now >= float(flight.switch_at_ms) and now < float(flight.switch_at_ms) \
			+ INVERSION_PULSE_MS:
		screen.draw_circle(switch_at, 8.0, screen.YELLOW, false, 2.0)


static func _timeline(screen: Control, flight: Dictionary, now: float) -> void:
	screen.text(TIMELINE.position.x, TIMELINE.position.y - 8, screen.t("plan.timeline"),
			screen.GREY, 12)
	var line_y := TIMELINE.position.y + 18.0
	screen.draw_line(Vector2(TIMELINE.position.x, line_y),
			Vector2(TIMELINE.end.x, line_y), screen.GREEN_DIM, 1.0)
	var departure := float(flight.departure_ms)
	var arrival := float(flight.arrival_ms)
	var span := maxf(arrival - departure, 1.0)
	var stages: Array[Dictionary] = [
		{"key": "departure", "time": departure},
		{"key": "acceleration", "time": departure},
		{"key": "inversion", "time": float(flight.switch_at_ms)},
		{"key": "braking", "time": float(flight.switch_at_ms)},
		{"key": "arrival", "time": arrival},
		{"key": "docking", "time": arrival},
	]
	for index in stages.size():
		var stage: Dictionary = stages[index]
		var x := lerpf(TIMELINE.position.x + 6.0, TIMELINE.end.x - 6.0,
				clampf((float(stage.time) - departure) / span, 0.0, 1.0))
		var passed := now >= float(stage.time)
		var colour: Color = screen.GREEN if passed else screen.GREEN_DIM
		if index == 2:
			colour = screen.GREY if not passed else screen.YELLOW
		screen.draw_circle(Vector2(x, line_y), 4.0, colour)
		screen.centred(x, line_y + (10.0 if index % 2 == 0 else 28.0),
				screen.t("plan.stage." + str(stage.key)), colour, 10)
	if bool(flight.get("runs_dry", false)) and now >= float(flight.get("end_ms",
			arrival)):
		screen.text(TIMELINE.end.x - 136.0, TIMELINE.position.y + 50.0,
				screen.t("plan.dry_short"), screen.RED, 10)
