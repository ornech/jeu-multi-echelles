extends RefCounted
## PLAN (specs/noyau/ordre-de-depart.md, 3.4): the search among the stations with a dock, the
## acceleration step, the estimate of the flight and the last answer to an order. The estimate is
## a display computation; the kernel alone decides, at the order.

## At most this many stations listed.
const LISTED := 12
## Step shown at the opening: the largest permitted that does not exceed it.
const OPENING_MM_S2 := 1000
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
	return centre == str(screen.sky.pilot.get("frame", ""))


## Whether DÉPART can send the order.
static func can_depart(screen: Control) -> bool:
	var dock := chosen(screen)
	return not dock.is_empty() and acceleration(screen) > 0 and reachable(screen, dock)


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
