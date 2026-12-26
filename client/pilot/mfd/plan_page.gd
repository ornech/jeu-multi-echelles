extends RefCounted
## PLAN (specs/noyau/ordre-de-depart.md, 3.4; specs/noyau/saut-et-emergence.md): every station
## with a dock, nearest first. A search and a body filter narrow the list; the other sub-pages
## hold the estimate of the flight of the engines, for a station of the same system, and that of the
## jump. DÉPART makes the station chosen the destination of the vessel: the engines fly there, or
## get clear for the jump; the lever of the cockpit fires the jump whenever the line is free. The
## estimate is a display computation; the kernel alone decides, at the order.
## Active-flight progress is displayed on PROG; PLAN only prepares a departure.
## A body without station is listed too, always reached by a jump that ends on the orbit set with
## ALT and SENS (specs/noyau/mise-en-orbite.md).

const Figures := preload("res://pilot/figures.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const Orbiting := preload("res://pilot/orbiting.gd")

## The altitudes ALT goes through, from the lowest to the highest of the body.
const ALTITUDES := 5

## The list shows this many destinations at once and scrolls with the choice.
const LISTED := 11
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
				"altitude": Figures.kilometres(screen.texts, float(orbit.altitude_m))})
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


## Whether the chosen station is reached by a jump only.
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
	return screen.t("plan.overdrive_x", {"v": Figures.short(pct / 100.0)})


## The altitude set for the orbit chosen, in metres: the highest at the opening, clear of the rings
## of the body.
static func altitude(screen: Control, dock: Dictionary) -> int:
	var lowest := int(dock.lowest_m)
	return lowest + (int(dock.highest_m) - lowest) * screen.altitude_at / (ALTITUDES - 1)


## What the jump asks for at the emergence: {altitude_m, retrograde}; empty for a station.
static func orbit(screen: Control, dock: Dictionary) -> Dictionary:
	return {"altitude_m": altitude(screen, dock), "retrograde": screen.retrograde} \
			if is_orbit(dock) else {}


## The orbit a jump takes around the body `to` when none was set: the highest, the way the bodies
## turn; empty for a station.
static func opening_orbit(sky: RefCounted, to: String) -> Dictionary:
	for entry: Dictionary in sky.orbits:
		if entry.body == to:
			return {"altitude_m": int(entry.highest_m), "retrograde": false}
	return {}


## Whether a full reserve is not enough for the jump over `length_m` at `pct` percent; false when
## the vessel does not tell what it holds.
static func out_of_reach(screen: Control, length_m: float, pct: int) -> bool:
	return float(screen.vessel().get("jump_reserve_capacity_m", INF)) < length_m * pct / 100.0


## Whether DÉPART can send a clearance order towards the chosen station of a jump: from the open it
## goes aside of what hides it, or only sets the course.
static func can_clear(screen: Control) -> bool:
	return can_jump(screen) and acceleration(screen) > 0 \
			and clearance_distance(screen) > 0


## The share of the jump reserve charged, 0 to 1 (specs/noyau/saut-et-emergence.md, rule 3).
static func charge(screen: Control) -> float:
	var vessel: Dictionary = screen.vessel()
	var capacity := float(vessel.get("jump_reserve_capacity_m", 0))
	return clampf(float(vessel.get("jump_reserve_m", 0)) / capacity, 0.0, 1.0) \
			if capacity > 0.0 else 0.0


## A distance for the list: km near, millions of km far.
static func _length(screen: Control, metres: float) -> String:
	if metres >= FAR_M:
		return screen.t("plan.mkm", {"v": Figures.decimal(metres / 1.0e9, 1)})
	return Figures.kilometres(screen.texts, metres)


## A length of time, in days past a day.
static func _duration(screen: Control, length_s: float) -> String:
	var days := int(length_s / 86400.0)
	var rest: String = screen.span(fmod(length_s, 86400.0) * 1000.0)
	return screen.t("plan.days", {"d": days, "time": rest}) if days > 0 else rest


## What the page can show: the destinations, then the trip of the engines, within the system only,
## and the jump to the one chosen.
static func subs(screen: Control) -> Array:
	return ["destinations", "jump"] if can_jump(screen) else ["destinations", "trip", "jump"]


static func paint(screen: Control) -> void:
	match screen.sub():
		"destinations":
			_list(screen)
		"jump":
			_jump_estimate(screen, chosen(screen))
		"trip":
			_estimate(screen, chosen(screen))
	paint_answer(screen)


static func _list(screen: Control) -> void:
	var found := matches(screen)
	if screen.typing or not screen.search.is_empty():
		screen.title(screen.t("plan.search", {"text": screen.search
				+ ("_" if screen.typing else "")}), screen.YELLOW)
	else:
		screen.title(screen.t("plan.filter", {"body": screen.texts.text(screen.body_filter)
				if not screen.body_filter.is_empty() else screen.t("plan.every_body"),
				"n": found.size()}))
	if found.is_empty():
		screen.text(12, screen.TOP, screen.t("plan.none"), screen.LABEL)
		return
	var at := chosen_index(screen, found)
	var first := clampi(at - LISTED / 2, 0, maxi(found.size() - LISTED, 0))
	var y: float = screen.TOP
	for index in range(first, mini(first + LISTED, found.size())):
		var listed: Dictionary = found[index]
		var length := _length(screen, float(listed.distance_m))
		if not reachable(screen, listed) and out_of_reach(screen, listed.distance_m, 100):
			length += " " + screen.t("plan.out")
		y = screen.choice(y, screen.texts.place(str(listed.name)), length, index == at)
	var forbidden := PackedStringArray()
	for good: String in found[at].get("prohibited", []):
		forbidden.append(screen.texts.text(good))
	if not forbidden.is_empty():
		screen.row(screen.SIDE - 14 - screen.LINE, screen.t("plan.prohibited"),
				", ".join(forbidden), screen.AMBER)
	screen.row(screen.SIDE - 14, title(screen, found[at]).body, "%d/%d" % [at + 1, found.size()])


## The answer to the last order, at the bottom of the page.
static func paint_answer(screen: Control) -> void:
	var answer: Dictionary = screen.answer
	if not answer.is_empty():
		var accepted: bool = answer.get("type") == "intent.result" \
				and answer.get("outcome") == "accepted"
		screen.note(screen.t("plan.accepted") if accepted
				else screen.texts.text(str(answer.get("reason", "client.feed_failed")),
				answer.get("params", {})), screen.GREEN if accepted else screen.RED)


## The distance, one line per profile with its duration, then what the one set takes: the top speed,
## the fuel burnt, the Δv left at the arrival, the way back (specs/noyau/profils-de-trajet.md, 3.2).
## A dry tank or no way back warns without blocking DÉPART.
static func _estimate(screen: Control, dock: Dictionary) -> void:
	if dock.is_empty():
		screen.title(screen.t("plan.none"))
		if not screen.search.is_empty():
			screen.text(12, screen.TOP, screen.t("plan.search", {"text": screen.search}),
					screen.YELLOW)
		return
	var length := float(dock.distance_m)
	var named := title(screen, dock)
	screen.title(screen.t("plan.station", named))
	var y: float = screen.row(screen.TOP, screen.t("plan.distance"), _length(screen, length))
	var vessel: Dictionary = screen.vessel()
	var ceiling := float(vessel.get("max_acceleration_mm_s2", 0))
	var flow := float(vessel.get("fuel_flow_g_s", 0))
	var fuel := float(vessel.get("fuel_kg", 0))
	var set_at := step_index(screen)
	var offered := profiles(screen)
	y += 12.0
	for at in offered.size():
		var thrust := float(offered[at].acceleration)
		y = screen.choice(y, screen.t("profile." + offered[at].key), _duration(screen, trip(length,
				thrust, fuel, ceiling, flow).duration_s) if thrust > 0.0 else screen.t("none"),
				at == set_at)
	if acceleration(screen) <= 0:
		return
	y += 12.0
	var found := trip(length, float(acceleration(screen)), fuel, ceiling, flow)
	y = screen.row(y, screen.t("plan.thrust"), screen.t("unit.m_s2_value",
			{"v": Figures.decimal(acceleration(screen) / 1000.0, 2)}))
	y = screen.row(y, screen.t("plan.col.top_speed"), Figures.speed(screen.texts, found.top_m_s))
	y = screen.row(y, screen.t("plan.col.burned"), Figures.mass(screen.texts, found.burned_kg))
	y = screen.row(y, screen.t("plan.col.delta_v"), screen.t("plan.dry") if found.dry
			else Figures.speed(screen.texts, delta_v(found.left_kg, ceiling, flow)),
			screen.RED if found.dry else screen.GREEN)
	screen.row(y, screen.t("plan.col.back"), screen.t("plan.back_yes" if found.back
			else "plan.back_no"), screen.GREEN if found.back else screen.AMBER)


## The station chosen and the jump to it: the distance and the
## time in transit at the overdrive set, and the reserve the jump burns, the distance times the
## overdrive (specs/noyau/saut-et-emergence.md, rule 4). For an orbit, its altitude, its direction
## and its lap too.
static func _jump_estimate(screen: Control, dock: Dictionary) -> void:
	if dock.is_empty():
		screen.title(screen.t("plan.none"))
		return
	screen.title(screen.t("plan.station", title(screen, dock)))
	var length := float(dock.distance_m)
	var pct := overdrive(screen)
	var y: float = screen.row(screen.TOP, screen.t("plan.distance"), _length(screen, length))
	y = screen.row(y, screen.t("plan.overdrive"), factor(screen, pct))
	var speed := float(screen.settings.get("jump_speed_m_s", 0))
	if speed > 0.0:
		y = screen.row(y, screen.t("plan.transit"), screen.t("plan.about",
				{"v": _duration(screen, length / (speed * pct / 100.0))}))
	if is_orbit(dock):
		var height := float(altitude(screen, dock))
		y = screen.row(y, screen.t("plan.altitude"), Figures.kilometres(screen.texts, height))
		y = screen.row(y, screen.t("plan.direction"), direction(screen))
		y = screen.row(y, screen.t("plan.lap"), _duration(screen, Orbiting.lap_ms(height
				+ Flight.radius(screen.sky, dock.body), float(dock.gm_micro_km3_s2)) / 1000.0))
	y += 12.0
	var vessel: Dictionary = screen.vessel()
	var need := length * pct / 100.0
	y = screen.row(y, screen.t("plan.reserve"), screen.t("plan.charge",
			{"n": "%d" % floori(charge(screen) * 100.0)}))
	var never := out_of_reach(screen, length, pct)
	var enough := float(vessel.get("jump_reserve_m", 0)) >= need
	y = screen.row(y, screen.t("plan.reserve_need"), screen.t("plan.reserve_never", {
			"need": Figures.decimal(need / Flight.AU_M, 1),
			"max": Figures.decimal(
			float(vessel.get("jump_reserve_capacity_m", 0)) / Flight.AU_M, 1)})
			if never else screen.t("plan.reserve_enough" if enough else "plan.reserve_short"),
			screen.RED if never else (screen.GREEN if enough else screen.AMBER))
	var bound: Dictionary = vessel.get("destination", {})
	if bound.get("name", "") == dock.name:
		var hidden := str(bound.get("obstacle", ""))
		y = screen.row(y, screen.t("plan.line"), screen.t("plan.line_free") if hidden.is_empty()
				else screen.texts.place(hidden), screen.GREEN if hidden.is_empty() else screen.AMBER)
	var at := step_index(screen)
	if moored(screen) and can_clear(screen):
		y = screen.row(y, screen.t("plan.clearance"), Figures.kilometres(screen.texts,
				clearance_distance(screen)))
		screen.row(y, screen.t("plan.col.profile"), screen.t("profile." + profiles(screen)[at].key))


## The direction set for the orbit: that of the turn of the bodies, or against it.
static func direction(screen: Control) -> String:
	return screen.t("plan.retrograde" if screen.retrograde else "plan.prograde")


