extends RefCounted
## PROG: the progress of the trip and what is missing before leaving (specs/noyau/mfd-prog.md).
## Read-only: the route is chosen on PLAN.

const Figures := preload("res://pilot/figures.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")

const PASSED := "●"
const CURRENT := "▶"
const COMING := "∘"
const CHECKED := "✓"
const WARNED := "!"
const UNKNOWN := "·"


static func subs(screen: Control) -> Array:
	return ["checklist"] if _jump(screen).is_empty() and _flight(screen).is_empty() \
			else ["stages", "reserves"]


static func _flight(screen: Control) -> Dictionary:
	return screen.sky.operational(screen.subject).get("flight", {})


## The jump under way, or empty.
static func _jump(screen: Control) -> Dictionary:
	var jump: Dictionary = screen.vessel().get("jump", {})
	return {} if screen.time_ms() >= float(jump.get("emerges_ms", 0)) else jump


static func paint(screen: Control) -> void:
	var now: float = screen.time_ms()
	var jump := _jump(screen)
	var flight := _flight(screen)
	if not jump.is_empty():
		screen.title(screen.t("prog.title_jump",
				{"to": screen.texts.place(str(jump.get("to", "")))}))
		if screen.sub() == "reserves":
			_reserve(screen, screen.TOP)
		else:
			_stages(screen, jump_stages(screen, jump), now)
		return
	if flight.is_empty():
		_checklist(screen)
		return
	var inserting: bool = not screen.sky.orbiting().is_empty()
	screen.title(PlanPage.position(screen) if inserting
			else screen.trip(str(flight.get("from", "")), str(flight.get("to", ""))))
	if screen.sub() == "reserves":
		_reserve(screen, _fuel(screen, flight, now) + 24.0)
	else:
		_stages(screen, insertion_stages(screen, flight) if inserting
				else flight_stages(screen, flight), now)


## The stages of a flight by hand (specs/noyau/pilotage-auto-manuel.md): since when the engines give
## what they give, and the braking point when the vessel is on a way to one.
static func hand_stages(screen: Control, flight: Dictionary) -> Array[Dictionary]:
	var stages: Array[Dictionary] = [
		{"name": screen.t("nav.by_hand"), "at": float(flight.departure_ms)}]
	if flight.manual.has("braking_ms"):
		stages.append({"name": screen.t("prog.braking"), "at": float(flight.manual.braking_ms)})
	elif bool(flight.get("runs_dry", false)):
		stages.append({"name": screen.t("prog.thrust_end"), "at": float(flight.end_ms), "warn": true})
	return stages


## The stages of a flight, in order: {name, at} with `at` in ms, or -1 for a stage that has no time
## (the jump after a clearance depends on the pilot; the one after a braking starts by itself), and `warn` for the end of thrust of a flight
## that runs dry (3.2).
static func flight_stages(screen: Control, flight: Dictionary) -> Array[Dictionary]:
	if flight.has("manual"):
		return hand_stages(screen, flight)
	var stages: Array[Dictionary] = [
		{"name": screen.t("prog.braking" if bool(flight.get("braking", false))
				else "prog.departure"), "at": float(flight.get("departure_ms", 0))},
	]
	if flight.has("turn"):
		stages.append({"name": screen.t("prog.turn_end"), "at": float(flight.turn.end_ms)})
	var switch_at := float(flight.get("switch_at_ms", 0))
	var arrival := float(flight.get("arrival_ms", 0))
	if bool(flight.get("runs_dry", false)):
		var end := float(flight.get("end_ms", arrival))
		if switch_at < end:
			stages.append({"name": screen.t("prog.inversion"), "at": switch_at})
		stages.append({"name": screen.t("prog.thrust_end"), "at": end, "warn": true})
		return stages
	if bool(flight.get("braking", false)):
		stages.append({"name": screen.t("prog.jump"), "at": arrival})
		return stages
	stages.append({"name": screen.t("prog.inversion"), "at": switch_at})
	if bool(flight.get("clearance", false)):
		stages.append({"name": screen.t("prog.clearance_end"), "at": arrival})
		stages.append({"name": screen.t("prog.jump_fire"), "at": -1.0})
	else:
		stages.append({"name": screen.t("prog.arrival"), "at": arrival})
	return stages


## The stages of the way from an emergence to an orbit (specs/noyau/mise-en-orbite.md, 3.3).
static func insertion_stages(screen: Control, flight: Dictionary) -> Array[Dictionary]:
	return [
		{"name": screen.t("prog.emergence"), "at": float(flight.departure_ms)},
		{"name": screen.t("prog.orbit"), "at": float(flight.arrival_ms)},
	]


## The stages of a jump: its start and its emergence (3.2).
static func jump_stages(screen: Control, jump: Dictionary) -> Array[Dictionary]:
	return [
		{"name": screen.t("prog.jump_start"), "at": float(jump.get("started_ms", 0))},
		{"name": screen.t("prog.emergence"), "at": float(jump.get("emerges_ms", 0))},
	]


## The index of the stage in progress: the last whose time has passed, -1 before the first.
static func current_stage(stages: Array[Dictionary], now: float) -> int:
	var current := -1
	for index in stages.size():
		var at := float(stages[index].at)
		if at >= 0.0 and now >= at:
			current = index
	return current


## The stages with their times, then the time left to the next one.
static func _stages(screen: Control, stages: Array[Dictionary], now: float) -> void:
	var current := current_stage(stages, now)
	var y: float = screen.TOP
	for index in stages.size():
		var stage: Dictionary = stages[index]
		var at := float(stage.at)
		var colour: Color = screen.GREEN if index <= current else screen.GREY
		if bool(stage.get("warn", false)):
			colour = screen.AMBER
		var mark := PASSED if index < current else (CURRENT if index == current else COMING)
		y = screen.row(y, mark + " " + str(stage.name),
				screen.clock(at) if at >= 0.0 else screen.t("prog.no_time"), colour)
	if current + 1 < stages.size() and float(stages[current + 1].at) >= 0.0:
		screen.text(12, y + 40, str(stages[current + 1].name), screen.LABEL)
		screen.text(12, y + 96, screen.span(float(stages[current + 1].at) - now), screen.YELLOW,
				screen.BIG)


## The fuel the flight order expects at `now`: thrust and flow are constant while thrusting, so
## the fuel falls linearly from the departure to the end of thrust (3.4).
static func planned_fuel(flight: Dictionary, now: float) -> float:
	var departure := float(flight.get("departure_fuel_kg", 0))
	var end := float(flight.get("end_fuel_kg", departure))
	var start := float(flight.get("departure_ms", 0))
	var stop := float(flight.get("end_ms", flight.get("arrival_ms", start)))
	var part := clampf((now - start) / (stop - start), 0.0, 1.0) if stop > start else 1.0
	return departure - (departure - end) * part


static func _fuel(screen: Control, flight: Dictionary, now: float) -> float:
	var planned := planned_fuel(flight, now)
	var real := float(screen.vessel().get("fuel_kg", planned))
	screen.text(12, screen.TOP, screen.t("prog.fuel"), screen.GREY)
	var y: float = screen.TOP + screen.LINE
	var lines := [
		[screen.t("prog.at_departure"), Figures.mass(screen.texts, float(flight.get("departure_fuel_kg", 0)))],
		[screen.t("prog.planned"), Figures.mass(screen.texts, planned)],
		[screen.t("prog.current"), Figures.mass(screen.texts, real)],
		[screen.t("prog.gap"), Figures.mass(screen.texts, real - planned, true)],
	]
	if not flight.has("manual"):
		lines.append([screen.t("prog.at_arrival"),
				Figures.mass(screen.texts, float(flight.get("end_fuel_kg", 0)))])
	for line: Array in lines:
		y = screen.row(y, line[0], line[1])
	return y


static func _reserve(screen: Control, from: float) -> void:
	screen.text(12, from, screen.t("prog.reserve"), screen.GREY)
	var y: float = screen.row(from + screen.LINE, screen.t("prog.charge"), screen.t("plan.charge",
			{"n": "%d" % floori(PlanPage.charge(screen) * 100.0)}))
	screen.row(y, screen.t("prog.covers"), screen.t("prog.au", {"au": Figures.decimal(
			float(screen.vessel().get("jump_reserve_m", 0)) / Flight.AU_M, 2)}))


## The pre-departure checklist for the station chosen on PLAN (3.3).
static func _checklist(screen: Control) -> void:
	var dock := PlanPage.chosen(screen)
	if dock.is_empty():
		screen.title(screen.t("plan.none"))
		return
	screen.title(screen.t("prog.to", PlanPage.title(screen, dock)))
	var rows := checklist(screen, dock)
	var warnings := rows.filter(func(row: Dictionary) -> bool: return row.state == "warn").size()
	screen.text(12, 146, screen.t("prog.ready") if warnings == 0
			else screen.t("prog.warnings", {"n": warnings}),
			screen.GREEN if warnings == 0 else screen.AMBER, screen.BIG)
	var y := 214.0
	for row: Dictionary in rows:
		var colour: Color = {"ok": screen.GREEN, "warn": screen.AMBER}.get(row.state, screen.GREY)
		y = screen.row(y, "%s %s" % [{"ok": CHECKED, "warn": WARNED}.get(row.state, UNKNOWN),
				row.label], str(row.value), colour) + 8.0


## The checklist rows: {label, value, state} with state "ok", "warn" or "unknown" (3.3).
static func checklist(screen: Control, dock: Dictionary) -> Array[Dictionary]:
	var rows: Array[Dictionary] = []
	var vessel: Dictionary = screen.vessel()
	var length := float(dock.get("distance_m", 0))
	if PlanPage.reachable(screen, dock):
		rows.append(_fuel_row(screen, length))
	else:
		rows.append(_fuel_row(screen, float(PlanPage.clearance_distance(screen)))
				if PlanPage.moored(screen)
				else _row(screen, "prog.check.fuel", screen.t("prog.no_burn"), "ok"))
		var need := length * PlanPage.overdrive(screen) / 100.0
		if float(vessel.get("jump_reserve_m", 0)) >= need:
			rows.append(_row(screen, "prog.check.reserve", screen.t("plan.reserve_enough"), "ok"))
		elif float(vessel.get("jump_reserve_capacity_m", 0)) >= need:
			rows.append(_row(screen, "prog.check.reserve", screen.t("prog.recharge"), "warn"))
		else:
			rows.append(_row(screen, "prog.check.reserve", screen.t("prog.short"), "warn"))
	var aboard: Object = screen.aboard
	if aboard == null or not aboard.has_method("crew_aboard"):
		rows.append(_row(screen, "prog.check.crew", screen.t("prog.unknown"), "unknown"))
	else:
		var crew: Vector2i = aboard.crew_aboard()
		rows.append(_row(screen, "prog.check.crew", screen.t("prog.crew_value",
				{"n": crew.x, "m": crew.y}), "ok" if crew.x == crew.y else "warn"))
	if aboard == null:
		rows.append(_row(screen, "prog.check.cargo", screen.t("prog.unknown"), "unknown"))
	else:
		var loose: int = aboard.cargo.filter(func(item: Dictionary) -> bool:
				return not bool(item.get("locked", false))).size()
		rows.append(_row(screen, "prog.check.cargo", screen.t("prog.stowed"), "ok") if loose == 0
				else _row(screen, "prog.check.cargo", screen.t("prog.loose", {"n": loose}), "warn"))
	return rows


## The fuel row for a flight over `length_m` at the profile chosen on PLAN.
static func _fuel_row(screen: Control, length_m: float) -> Dictionary:
	var acceleration := PlanPage.acceleration(screen)
	if acceleration <= 0 or length_m <= 0.0:
		return _row(screen, "prog.check.fuel", screen.t("prog.unknown"), "unknown")
	var vessel: Dictionary = screen.vessel()
	var trip := PlanPage.trip(length_m, acceleration, float(vessel.get("fuel_kg", 0)),
			float(vessel.get("max_acceleration_mm_s2", 0)), float(vessel.get("fuel_flow_g_s", 0)))
	if bool(trip.dry):
		return _row(screen, "prog.check.fuel", screen.t("prog.dry"), "warn")
	return _row(screen, "prog.check.fuel", screen.t("prog.fuel_left",
			{"v": Figures.mass(screen.texts, float(trip.left_kg))}), "ok")


static func _row(screen: Control, label: String, value: String, state: String) -> Dictionary:
	return {"label": screen.t(label), "value": value, "state": state}


