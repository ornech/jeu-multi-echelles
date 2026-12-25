extends RefCounted
## PLAN (specs/noyau/ordre-de-depart.md, 3.4; specs/noyau/saut-et-emergence.md): every station
## with a dock, nearest first, each with the way to reach it: a flight when it turns around the
## central body of the vessel, a jump otherwise. A search and a body filter narrow the list; the
## estimate of the flight or of the jump follows the station chosen. DÉPART sends a flight order;
## for a jump, DÉGAGER sends the clearance from the berth and CIBLE gives the station to the jump
## lever of the cockpit, which fires the jump. The estimate is a display computation; the kernel alone decides, at the order.
## Active-flight progress is displayed on PROG; PLAN only prepares a departure.
## A body without station is listed too, always reached by a jump that ends on the orbit set with
## ALT and SENS (specs/noyau/mise-en-orbite.md).

const Flight := preload("res://pilot/mfd/flight.gd")
const Orbiting := preload("res://pilot/orbiting.gd")

## The altitudes ALT goes through, from the lowest to the highest of the body.
const ALTITUDES := 5

## At most this many stations shown at once; the list scrolls with the choice.
const LISTED := 12
const ROUTE := Rect2(8, 326, 260, 148)
const TIMELINE := Rect2(8, 504, 584, 54)
const ROUTE_SAMPLES := 48
const INVERSION_PULSE_MS := 1000.0
## Beyond this distance, in metres, the list counts in millions of km.
const FAR_M := 10.0e9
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


## The vessel from the root of the sky, in metres.
static func _here(screen: Control) -> Vector2:
	var frame := str(screen.sky.operational(screen.subject).get("frame", ""))
	return screen.sky.vessel(Time.get_ticks_msec()) + screen.sky.absolute(frame, screen.time_ms())


## The distance from the vessel to the body of `dock`, in metres.
static func distance(screen: Control, dock: Dictionary) -> float:
	return _here(screen).distance_to(screen.sky.absolute(str(dock.body), screen.time_ms()))


## Where the vessel is: on its orbit, moored at its berth or holding near it; otherwise empty.
static func position(screen: Control) -> String:
	var orbit: Dictionary = screen.sky.orbiting()
	if not orbit.is_empty():
		return screen.t("nav.orbit_title", {"body": screen.texts.text(orbit.body),
				"altitude": _km(screen, float(orbit.altitude_m))})
	var vessel: Dictionary = screen.vessel()
	var berth := str(vessel.get("berth", "")) if vessel.get("berth") != null else ""
	if berth.is_empty():
		return ""
	var key := "nav.holding_title" if vessel.get("holding", false) else "nav.berth_title"
	return screen.t(key, {"station": berth})


## The name shown for `dock` and its body, or that it is an orbit.
static func title(screen: Control, dock: Dictionary) -> Dictionary:
	return {"name": screen.texts.place(str(dock.name)), "body": screen.t("plan.orbit")
			if is_orbit(dock) else screen.texts.text(dock.body)}


static func is_orbit(dock: Dictionary) -> bool:
	return dock.has("lowest_m")


## Every station but the berth and every body to orbit but the one orbited, nearest first, then by
## name: {name, body, distance_m}, with {lowest_m, highest_m, gm_micro_km3_s2} for a body.
static func _all(screen: Control) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	var berth := str(screen.vessel().get("berth", ""))
	var here := _here(screen)
	for dock: Dictionary in screen.sky.docks:
		if dock.name == berth:
			continue
		var entry := dock.duplicate()
		entry.distance_m = here.distance_to(screen.sky.absolute(str(dock.body), screen.time_ms()))
		found.append(entry)
	for orbit: Dictionary in screen.sky.orbits:
		if orbit.body == screen.sky.orbiting().get("body"):
			continue
		var entry := orbit.duplicate()
		entry.name = orbit.body
		entry.distance_m = here.distance_to(screen.sky.absolute(str(orbit.body), screen.time_ms()))
		found.append(entry)
	found.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return a.distance_m < b.distance_m or (a.distance_m == b.distance_m
				and str(a.name) < str(b.name)))
	return found


## The bodies with a station or an orbit, nearest first: what the body filter goes through.
static func bodies(screen: Control) -> Array[String]:
	var found: Array[String] = []
	for dock in _all(screen):
		if not str(dock.body) in found:
			found.append(str(dock.body))
	return found


## The stations kept by the search and the body filter, nearest first.
static func matches(screen: Control) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	var wanted := fold(screen.search)
	for dock in _all(screen):
		if not screen.body_filter.is_empty() and dock.body != screen.body_filter:
			continue
		# An empty search keeps every station: `contains` finds no empty text.
		if wanted.is_empty() or fold(screen.texts.place(dock.name)).contains(wanted) \
				or fold(screen.texts.text(dock.body)).contains(wanted):
			found.append(dock)
	return found


## The index of the station chosen among `found`: the one named, or the nearest.
static func chosen_index(screen: Control, found: Array[Dictionary]) -> int:
	for at in found.size():
		if found[at].name == screen.chosen_name:
			return at
	return 0


## The station chosen, or empty.
static func chosen(screen: Control) -> Dictionary:
	var found := matches(screen)
	if found.is_empty():
		return {}
	return found[chosen_index(screen, found)]


## The trip profiles of `pilote.json` (specs/noyau/profils-de-trajet.md, 3.1): {key, acceleration},
## the acceleration in mm/s², the ceiling times the share, rounded down; 0 greys the profile out.
static func profiles(screen: Control) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	var ceiling := int(screen.vessel().get("max_acceleration_mm_s2", 0))
	for profile: Dictionary in screen.settings.get("trip_profiles", []):
		found.append({"key": str(profile.key),
				"acceleration": ceiling * int(profile.share_permille) / 1000})
	return found


## The index of the profile set; at the opening, the one `pilote.json` names. -1 when none is.
static func step_index(screen: Control) -> int:
	var offered := profiles(screen)
	if offered.is_empty():
		return -1
	if screen.step < 0:
		var opening := str(screen.settings.get("trip_profile_opening", ""))
		for at in offered.size():
			if offered[at].key == opening:
				return at
		return 0
	return mini(screen.step, offered.size() - 1)


## The acceleration of the profile set, in mm/s², or 0.
static func acceleration(screen: Control) -> int:
	var at := step_index(screen)
	return int(profiles(screen)[at].acceleration) if at >= 0 else 0


## The change of speed the fuel still allows, in m/s (specs/noyau/profils-de-trajet.md, 5.1):
## at the ceiling the vessel burns the flow each second and gains the ceiling in speed.
static func delta_v(fuel_kg: float, ceiling_mm_s2: float, flow_g_s: float) -> float:
	return maxf(fuel_kg, 0.0) * ceiling_mm_s2 / flow_g_s if flow_g_s > 0.0 else 0.0


## A flight over `length_m` at `a_mm_s2`, by the law of the kernel (specs/noyau/profils-de-trajet.md,
## 4.2): {duration_s, top_m_s, burned_kg, left_kg, dry, back}. `top_m_s`: the speed at the switch;
## `back`: the same flight again, with the fuel
## left at the arrival, does not run dry.
static func trip(length_m: float, a_mm_s2: float, fuel_kg: float, ceiling_mm_s2: float,
		flow_g_s: float) -> Dictionary:
	var duration_s := 2.0 * sqrt(length_m / (a_mm_s2 / 1000.0))
	var share := minf(a_mm_s2 / maxf(ceiling_mm_s2, 1.0), 1.0)
	var burned := ceilf(flow_g_s / 1000.0 * share * duration_s)
	var left := fuel_kg - burned
	return {"duration_s": duration_s, "top_m_s": a_mm_s2 / 1000.0 * duration_s / 2.0,
			"burned_kg": burned, "left_kg": left, "dry": left < 0.0,
			"back": left >= burned}


## Whether a flight reaches the station: it turns around the central body of the vessel.
## Another station, or an orbit, is reached by a jump.
static func reachable(screen: Control, dock: Dictionary) -> bool:
	if is_orbit(dock):
		return false
	var body: Dictionary = screen.sky.bodies.get(dock.body, {})
	var centre := str(body.get("centre", dock.body))
	return centre == str(screen.sky.operational(screen.subject).get("frame", ""))


## Whether DÉPART can send a flight order.
static func can_depart(screen: Control) -> bool:
	var dock := chosen(screen)
	return not dock.is_empty() and acceleration(screen) > 0 and reachable(screen, dock)


## Whether the chosen station is reached by a jump.
static func can_jump(screen: Control) -> bool:
	var dock := chosen(screen)
	return not dock.is_empty() and not reachable(screen, dock)


## Whether the vessel is at a berth: a jump then starts with a clearance
## (specs/noyau/saut-et-emergence.md, rule 1 bis).
static func moored(screen: Control) -> bool:
	return not str(screen.vessel().get("berth", "")).is_empty() \
			and screen.vessel().get("berth") != null


## The clearance distances of `pilote.json`, in metres.
static func clearance_distances(screen: Control) -> Array[int]:
	var offered: Array[int] = []
	for distance: Variant in screen.settings.get("clearance_distances_m", []):
		offered.append(int(distance))
	return offered


## The clearance distance set, in metres, or 0 when none is offered.
static func clearance_distance(screen: Control) -> int:
	var offered := clearance_distances(screen)
	return offered[screen.clearance_at % offered.size()] if not offered.is_empty() else 0


## The overdrives of `pilote.json`, in percent (specs/noyau/saut-et-emergence.md, rule 4).
static func overdrives(screen: Control) -> Array[int]:
	var offered: Array[int] = []
	for level: Variant in screen.settings.get("jump_overdrives_pct", []):
		offered.append(int(level))
	return offered


## The overdrive set, in percent; 100 when none is offered.
static func overdrive(screen: Control) -> int:
	var offered := overdrives(screen)
	return offered[screen.overdrive_at % offered.size()] if not offered.is_empty() else 100


## An overdrive as a factor: ×1, ×1.5, ×2.
static func factor(screen: Control, pct: int) -> String:
	return screen.t("plan.overdrive_x", {"v": "%d" % (pct / 100) if pct % 100 == 0
			else "%.1f" % (pct / 100.0)})


## The altitude set for the orbit chosen, in metres: the highest at the opening, clear of the rings
## of the body.
static func altitude(screen: Control, dock: Dictionary) -> int:
	var lowest := int(dock.lowest_m)
	return lowest + (int(dock.highest_m) - lowest) * screen.altitude_at / (ALTITUDES - 1)


## What the jump asks for at the emergence: {altitude_m, retrograde}; empty for a station.
static func orbit(screen: Control, dock: Dictionary) -> Dictionary:
	return {"altitude_m": altitude(screen, dock), "retrograde": screen.retrograde} \
			if is_orbit(dock) else {}


## Whether a full reserve is not enough for the jump over `length_m` at `pct` percent; false when
## the vessel does not tell what it holds.
static func out_of_reach(screen: Control, length_m: float, pct: int) -> bool:
	return float(screen.vessel().get("jump_reserve_capacity_m", INF)) < length_m * pct / 100.0


## Whether DÉGAGER can send a clearance order towards the chosen station of a jump.
static func can_clear(screen: Control) -> bool:
	return can_jump(screen) and moored(screen) and acceleration(screen) > 0 \
			and clearance_distance(screen) > 0


## The share of the jump reserve charged, 0 to 1 (specs/noyau/saut-et-emergence.md, rule 3).
static func charge(screen: Control) -> float:
	var vessel: Dictionary = screen.vessel()
	var capacity := float(vessel.get("jump_reserve_capacity_m", 0))
	return clampf(float(vessel.get("jump_reserve_m", 0)) / capacity, 0.0, 1.0) \
			if capacity > 0.0 else 0.0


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
		return "holding" if screen.vessel().get("holding", false) else "docked"
	if now < float(flight.get("switch_at_ms", now)):
		return "accelerating"
	return "braking"


## A distance for the list: km near, millions of km far.
static func _length(screen: Control, metres: float) -> String:
	if metres >= FAR_M:
		return screen.t("plan.mkm", {"v": "%.1f" % (metres / 1.0e9)})
	return screen.t("unit.km", {"v": "%d" % roundi(metres / 1000.0)})


## A distance in whole km, its digits in threes.
static func _km(screen: Control, metres: float) -> String:
	var digits := str(roundi(metres / 1000.0))
	for at in range(digits.length() - 3, 0, -3):
		digits = digits.insert(at, " ")
	return screen.t("unit.km", {"v": digits})


## A length of time, in days past a day.
static func _duration(screen: Control, length_s: float) -> String:
	var days := int(length_s / 86400.0)
	var rest: String = screen.span(fmod(length_s, 86400.0) * 1000.0)
	return screen.t("plan.days", {"d": days, "time": rest}) if days > 0 else rest


static func paint(screen: Control) -> void:
	var y := 51.0
	screen.text(8, 34, position(screen), screen.GREY, 12)
	var cursor := "_" if screen.typing else ""
	screen.text(8, y, screen.t("plan.search", {"text": screen.search + cursor}),
			screen.YELLOW if screen.typing else screen.GREEN)
	var found := matches(screen)
	screen.right(screen.SIDE - 8, y, screen.t("plan.filter", {"body":
			screen.texts.text(screen.body_filter) if not screen.body_filter.is_empty()
			else screen.t("plan.every_body"), "n": found.size()}), screen.GREEN_DIM)
	if found.is_empty():
		screen.text(16, y + 24, screen.t("plan.none"), screen.GREY_DIM)
	var at := chosen_index(screen, found)
	var first := clampi(at - LISTED / 2, 0, maxi(found.size() - LISTED, 0))
	for index in range(first, mini(first + LISTED, found.size())):
		var listed: Dictionary = found[index]
		y += screen.LINE
		var colour: Color = screen.YELLOW if index == at else screen.GREEN_DIM
		screen.text(16, y + 6, (">" if index == at else " ") + screen.t("plan.station",
				title(screen, listed)), colour)
		screen.right(500, y + 6, _length(screen, float(listed.distance_m)), colour, 12)
		var mode := "flight" if reachable(screen, listed) else ("out"
				if out_of_reach(screen, listed.distance_m, 100) else "jump")
		screen.right(screen.SIDE - 8, y + 6, screen.t("plan.mode." + mode), colour, 12)
	if first > 0:
		screen.right(screen.SIDE - 8, 63, "▲", screen.GREEN_DIM, 12)
	if first + LISTED < found.size():
		screen.right(screen.SIDE - 8, 51 + screen.LINE * (LISTED + 1), "▼", screen.GREEN_DIM, 12)
	var dock := {} if found.is_empty() else found[at]
	if not dock.is_empty() and not reachable(screen, dock):
		_jump_estimate(screen, dock)
	else:
		_estimate(screen, dock)
	paint_answer(screen)


## The answer to the last order, at the bottom of the page.
static func paint_answer(screen: Control) -> void:
	var answer: Dictionary = screen.answer
	if not answer.is_empty():
		var accepted: bool = answer.get("type") == "intent.result" \
				and answer.get("outcome") == "accepted"
		screen.text(8, screen.SIDE - 16, screen.t("plan.accepted") if accepted
				else screen.texts.text(str(answer.get("reason", "client.feed_failed")),
				answer.get("params", {})), screen.GREEN if accepted else screen.RED, 12)


## The profile set, then the chosen station, its distance, and one line per profile: the time,
## the fuel burnt, the Δv left at the arrival, the way back (specs/noyau/profils-de-trajet.md, 3.2).
## A dry tank or no way back warns without blocking DÉPART.
static func _estimate(screen: Control, dock: Dictionary) -> void:
	var y := 300.0
	_profile_line(screen, y)
	if dock.is_empty():
		return
	y += screen.LINE + 6
	screen.text(8, y, screen.t("plan.destination", title(screen, dock)), screen.GREY)
	var length := float(dock.distance_m)
	y += screen.LINE
	screen.text(8, y, screen.t("plan.distance"), screen.GREEN_DIM, 12)
	screen.right(230, y, _length(screen, length), screen.GREEN, 12)
	y += screen.LINE + 6
	screen.text(8, y, screen.t("plan.flight"), screen.GREEN)
	y += screen.LINE
	for column: Array in [[8, "plan.col.profile"], [175, "plan.col.duration"],
			[275, "plan.col.top_speed"], [360, "plan.col.burned"], [470, "plan.col.delta_v"],
			[screen.SIDE - 8, "plan.col.back"]]:
		if column[0] == 8:
			screen.text(column[0], y, screen.t(column[1]), screen.GREY, 12)
		else:
			screen.right(column[0], y, screen.t(column[1]), screen.GREY, 12)
	var vessel: Dictionary = screen.vessel()
	var ceiling := float(vessel.get("max_acceleration_mm_s2", 0))
	var flow := float(vessel.get("fuel_flow_g_s", 0))
	var fuel := float(vessel.get("fuel_kg", 0))
	var set_at := step_index(screen)
	var offered := profiles(screen)
	for at in offered.size():
		y += screen.LINE
		var profile: Dictionary = offered[at]
		var colour: Color = screen.YELLOW if at == set_at else screen.GREEN_DIM
		var label: String = (">" if at == set_at else " ") + screen.t("profile." + profile.key)
		if int(profile.acceleration) <= 0:
			screen.text(8, y, label, screen.GREY_DIM, 12)
			screen.right(screen.SIDE - 8, y, screen.t("none"), screen.GREY_DIM, 12)
			continue
		var found := trip(length, float(profile.acceleration), fuel, ceiling, flow)
		screen.text(8, y, label, colour, 12)
		screen.right(175, y, _duration(screen, found.duration_s), colour, 12)
		screen.right(275, y, _km_s(screen, found.top_m_s), colour, 12)
		screen.right(360, y, _kg(screen, found.burned_kg), colour, 12)
		if found.dry:
			screen.right(470, y, screen.t("plan.dry"), screen.RED, 12)
		else:
			screen.right(470, y, _km_s(screen, delta_v(found.left_kg, ceiling, flow)), colour, 12)
		screen.right(screen.SIDE - 8, y, screen.t("plan.back_yes" if found.back else "plan.back_no"),
				colour if found.back else screen.AMBER, 12)


## The profile set and its acceleration.
static func _profile_line(screen: Control, y: float) -> void:
	var at := step_index(screen)
	screen.text(8, y, screen.t("plan.profile", {"name": screen.t("profile."
			+ profiles(screen)[at].key) if at >= 0 else screen.t("none"),
			"value": "%.1f" % (acceleration(screen) / 1000.0)}), screen.GREEN)


## A speed in km/s.
static func _km_s(screen: Control, m_s: float) -> String:
	return screen.t("unit.km_s", {"v": "%.1f" % (m_s / 1000.0)})


## The chosen station out of the system of the vessel, and the jump to it: the distance and the
## time in transit at the overdrive set, the emergence at the edge of its control zone, and the
## reserve the jump burns, the distance times the overdrive (specs/noyau/saut-et-emergence.md, rule 4).
## For an orbit, its altitude, its direction and its lap in place of the emergence.
static func _jump_estimate(screen: Control, dock: Dictionary) -> void:
	var y := 300.0
	screen.text(8, y, screen.t("plan.orbit_mode" if is_orbit(dock) else "plan.jump_mode"),
			screen.YELLOW)
	y += screen.LINE + 6
	screen.text(8, y, screen.t("plan.destination", title(screen, dock)), screen.GREY)
	var length := float(dock.distance_m)
	var rows := [[screen.t("plan.distance"), _length(screen, length)]]
	var pct := overdrive(screen)
	rows.append([screen.t("plan.overdrive"), factor(screen, pct)])
	var speed := float(screen.settings.get("jump_speed_m_s", 0))
	if speed > 0.0:
		rows.append([screen.t("plan.transit"), screen.t("plan.about",
				{"v": _duration(screen, length / (speed * pct / 100.0))})])
	var need := length * pct / 100.0
	if is_orbit(dock):
		var height := float(altitude(screen, dock))
		rows.append([screen.t("plan.altitude"), _km(screen, height)])
		rows.append([screen.t("plan.direction"), direction(screen)])
		rows.append([screen.t("plan.lap"), _duration(screen, Orbiting.lap_ms(height
				+ Flight.radius(screen.sky, dock.body), float(dock.gm_micro_km3_s2)) / 1000.0)])
	else:
		rows.append([screen.t("plan.emergence"), screen.t("plan.control_edge")])
	var vessel: Dictionary = screen.vessel()
	var reserve := float(vessel.get("jump_reserve_m", 0))
	rows.append([screen.t("plan.reserve"), screen.t("plan.charge",
			{"n": "%d" % floori(charge(screen) * 100.0)})])
	rows.append([screen.t("plan.reserve_need"), screen.t("plan.reserve_never", {
			"need": "%.1f" % (need / Flight.AU_M),
			"max": "%.1f" % (float(vessel.get("jump_reserve_capacity_m", 0)) / Flight.AU_M)})
			if out_of_reach(screen, length, pct) else screen.t("plan.reserve_enough"
			if reserve >= need else "plan.reserve_short")])
	rows.append([screen.t("plan.clearance"), screen.t("plan.clear_first",
			{"km": clearance_distance(screen) / 1000}) if moored(screen)
			else screen.t("plan.clear_done")])
	y += screen.LINE + 6
	screen.column(8, y, screen.t("plan.jump"), screen.GREEN, rows)
	_profile_line(screen, y + (rows.size() + 1) * (screen.LINE + 4))


## The direction set for the orbit: that of the turn of the bodies, or against it.
static func direction(screen: Control) -> String:
	return screen.t("plan.retrograde" if screen.retrograde else "plan.prograde")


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
