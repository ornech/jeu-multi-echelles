extends RefCounted
## PROG: read-only progress of the active flight. Route programming belongs to PLAN.

static func paint(screen: Control) -> void:
	var flight: Dictionary = screen.sky.operational(screen.subject).get("flight", {})
	if flight.is_empty():
		screen.text(8, 80, screen.t("prog.no_flight"), screen.GREY_DIM)
		return
	var now: float = screen.time_ms()
	var current_fuel := float(screen.vessel().get("fuel_kg",
			flight.get("departure_fuel_kg", 0)))
	var departure_fuel := float(flight.get("departure_fuel_kg", current_fuel))
	var end_fuel := float(flight.get("end_fuel_kg", current_fuel))
	screen.text(8, 54, screen.t("prog.state", {"value": _phase(screen, flight, now)}),
			screen.YELLOW)
	screen.column(8, 82, screen.t("prog.navigation"), screen.GREEN, [
		[screen.t("prog.destination"), str(flight.get("destination", ""))],
		[screen.t("prog.departure"), screen.clock(float(flight.get("departure_ms", now)))],
		[screen.t("prog.inversion"), screen.clock(float(flight.get("switch_at_ms", now)))],
		[screen.t("prog.arrival"), screen.clock(float(flight.get("arrival_ms", now)))],
		[screen.t("prog.remaining"), _remaining(screen, flight, now)],
	])
	screen.column(314, 82, screen.t("prog.fuel"), screen.GREEN, [
		[screen.t("prog.at_departure"), _kg(screen, departure_fuel)],
		[screen.t("prog.current"), _kg(screen, current_fuel)],
		[screen.t("prog.burned"), _kg(screen, maxf(departure_fuel - current_fuel, 0.0))],
		[screen.t("prog.at_arrival"), _kg(screen, end_fuel)],
	])
	screen.text(8, 224, screen.t("prog.sequence"), screen.GREEN)
	var stages := [
		[screen.t("plan.stage.departure"), float(flight.get("departure_ms", now))],
		[screen.t("plan.stage.inversion"), float(flight.get("switch_at_ms", now))],
		[screen.t("plan.stage.arrival"), float(flight.get("arrival_ms", now))],
	]
	for index in stages.size():
		var stage: Array = stages[index]
		var passed: bool = now >= float(stage[1])
		screen.text(18, 252 + index * 24, ("● " if passed else "○ ") + str(stage[0]),
				screen.GREEN if passed else screen.GREEN_DIM)
		screen.text(160, 252 + index * 24, screen.clock(float(stage[1])),
				screen.GREY)


static func _phase(screen: Control, flight: Dictionary, now: float) -> String:
	if bool(flight.get("runs_dry", false)) and now >= float(flight.get("end_ms",
			flight.get("arrival_ms", now))):
		return screen.t("plan.phase.fuel_exhausted")
	if now >= float(flight.get("arrival_ms", now)):
		return screen.t("plan.phase.docked")
	if now < float(flight.get("switch_at_ms", now)):
		return screen.t("plan.phase.accelerating")
	return screen.t("plan.phase.braking")


static func _remaining(screen: Control, flight: Dictionary, now: float) -> String:
	var arrival: float = float(flight.get("arrival_ms", now))
	if now >= arrival:
		return screen.t("plan.complete")
	return screen.span(arrival - now)


static func _kg(screen: Control, value: float) -> String:
	return screen.t("plan.kg", {"v": "%d" % roundi(value)})
