extends RefCounted
## PROP (specs/noyau/mfd-pilote.md, 3.4), after the prototype (tools/deck/mfd/prop_page.gd and
## propulsion.gd): three instruments, the fuel budget, the two thrust phases, then the figures.
## No mass takes part in the game (docs/decisions/2026-12-11-masse-sans-effet.md): the fuel burnt is
## the flow times the share of the acceleration ceiling, times the duration. The server sends the
## fuel, the flow at the ceiling, the ceiling and the flight; every figure here is derived by the
## client, with no extra data from the server.

const Flight := preload("res://pilot/mfd/flight.gd")
const Circling := preload("res://pilot/circling.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const TANK := Rect2(52, 94, 70, 140)
const THRUST_AT := Vector2(285, 170)
const ATTITUDE_AT := Vector2(490, 162)


## What the engines do at the time shown. Fuel in kg, flows in kg/s, accelerations in m/s²,
## times in ms.
static func reading(screen: Control) -> Dictionary:
	var vessel: Dictionary = screen.vessel()
	var time: float = screen.time_ms()
	var flight: Dictionary = screen.sky.operational(screen.subject).get("flight", {})
	var fuel := float(vessel.get("fuel_kg", 0))
	var ceiling := float(vessel.get("max_acceleration_mm_s2", 0)) / 1000.0
	var flow_ceiling := float(vessel.get("fuel_flow_g_s", 0)) / 1000.0
	var thrusting := not flight.is_empty() and time < float(flight.end_ms) \
			and time < float(flight.arrival_ms)
	var acceleration: float = Flight.state(flight, time).thrust.length() if thrusting \
			else Flight.circling_thrust(screen.sky, time)
	var share := clampf(acceleration / ceiling, 0.0, 1.0) if ceiling > 0.0 else 0.0
	var found := {"fuel": fuel, "capacity": float(vessel.get("tank_capacity_kg", 0)),
			"flight": flight, "thrusting": thrusting, "acceleration": acceleration,
			"ceiling": ceiling, "share": share, "flow_ceiling": flow_ceiling,
			"flow": flow_ceiling * share, "engines": vessel.get("propulsion", []).size(),
			"arrival_fuel": 0.0}
	if not flight.is_empty():
		var departure := float(flight.departure_ms)
		var duration := float(flight.arrival_ms) - departure
		var elapsed := minf(time, float(flight.end_ms)) - departure
		var burn := float(flight.departure_fuel_kg) - float(flight.end_fuel_kg)
		var done := burn * clampf(elapsed / maxf(duration, 1.0), 0.0, 1.0)
		found.merge({
			"elapsed": elapsed, "duration": duration, "departure_fuel": float(flight.departure_fuel_kg),
			"burn": burn, "done": done,
			"to_spend": burn - done if thrusting else 0.0,
			"arrival_fuel": float(flight.end_fuel_kg),
		})
	return found


static func paint(screen: Control) -> void:
	if screen.vessel().is_empty():
		screen.text(8, 38, screen.t("no_vessel"), screen.AMBER)
		return
	var now := reading(screen)
	_tank(screen, now)
	_thrust(screen, now)
	_attitude(screen, now)
	if not now.flight.is_empty():
		_budget(screen, now)
		_phases(screen, now)
	_figures(screen, 8, screen.t("prop.engine"), screen.GREEN, [
		[screen.t("prop.engines"), "%d" % now.engines],
		[screen.t("prop.acceleration"), _acceleration(screen, now.acceleration)],
		[screen.t("prop.acceleration_max"), _acceleration(screen, now.ceiling)],
		[screen.t("prop.share"), screen.t("unit.pct_value", {"v": "%.1f" % (now.share * 100.0)})],
		[screen.t("prop.flow"), screen.t("unit.kg_s", {"v": "%.3f" % now.flow})],
		[screen.t("prop.flow_ceiling"), screen.t("unit.kg_s", {"v": "%.3f" % now.flow_ceiling})],
	])
	var rows: Array = [
		[screen.t("prop.fuel"), _tonnes(screen, now.fuel)],
		[screen.t("prop.delta_v"), screen.t("unit.km_s", {"v": "%.1f" % (PlanPage.delta_v(
				now.fuel, now.ceiling * 1000.0, now.flow_ceiling * 1000.0) / 1000.0)})],
	]
	if not now.flight.is_empty():
		var margin: float = now.fuel - now.to_spend
		rows.append_array([
			[screen.t("prop.fuel_left"), _tonnes(screen, now.to_spend)],
			[screen.t("prop.margin"), _tonnes(screen, margin)],
			[screen.t("prop.arrival_fuel"), _tonnes(screen, now.arrival_fuel)],
			[screen.t("prop.trips_left"), screen.t("prop.trips", {"count":
					maxi(floori(margin / now.burn), 0) if now.burn > 0.0 else 0})],
		])
	_figures(screen, 206, screen.t("prop.balance"), screen.GREEN, rows)
	var propulsion: Array = screen.vessel().get("propulsion", [])
	var engine: Dictionary = propulsion[0] if not propulsion.is_empty() else {}
	screen.text(404, 548, screen.t("prop.setpoint"), screen.YELLOW)
	screen.text(404, 568, screen.t("prop.requested",
			{"v": "%.2f" % (float(engine.get("requested", 0)) / 100.0)}), screen.GREEN, 12)
	screen.text(404, 586, screen.t("prop.effective",
			{"v": "%.2f" % (float(engine.get("effective", 0)) / 100.0)}),
			screen.GREEN_DIM, 12)


static func _tank(screen: Control, now: Dictionary) -> void:
	var colour: Color = screen.GREEN
	_title(screen, TANK.get_center().x, screen.t("prop.tank"))
	screen.draw_rect(TANK, colour, false, 2.0)
	var level := func(fuel: float) -> float:
		return TANK.end.y - TANK.size.y * clampf(fuel / maxf(now.capacity, 1.0), 0.0, 1.0)
	var top: float = level.call(now.fuel)
	screen.draw_rect(Rect2(TANK.position.x, top, TANK.size.x, TANK.end.y - top),
			Color(colour, 0.35))
	for tenth in range(1, 10):
		var y := TANK.end.y - TANK.size.y * tenth / 10.0
		screen.draw_line(Vector2(TANK.position.x, y), Vector2(TANK.position.x + 8, y), colour, 1.0)
	if now.thrusting:
		var y: float = level.call(now.arrival_fuel)
		screen.draw_line(Vector2(TANK.position.x - 6, y), Vector2(TANK.end.x + 6, y),
				screen.YELLOW, 1.5)
		screen.text(TANK.end.x + 8, y + 4, screen.t("nav.arrival_mark"), screen.YELLOW, 12)
	screen.centred(TANK.get_center().x, 254, _tonnes(screen, now.fuel), colour, 14)
	screen.centred(TANK.get_center().x, 270, screen.t("unit.pct_value",
			{"v": "%.1f" % (now.fuel / maxf(now.capacity, 1.0) * 100.0)}), colour, 12)


static func _thrust(screen: Control, now: Dictionary) -> void:
	var colour: Color = screen.GREEN
	var from := deg_to_rad(150.0)
	var sweep := deg_to_rad(240.0)
	var share: float = now.share
	_title(screen, THRUST_AT.x, screen.t("prop.thrust_dial"))
	screen.draw_arc(THRUST_AT, 70.0, from, from + sweep, 64, Color(colour, 0.25), 10.0, true)
	if share > 0.0:
		screen.draw_arc(THRUST_AT, 70.0, from, from + sweep * share, 64, colour, 10.0, true)
	for tenth in 11:
		var towards := Vector2.from_angle(from + sweep * tenth / 10.0)
		screen.draw_line(THRUST_AT + towards * 78.0, THRUST_AT + towards * 84.0, colour, 1.0, true)
	var readings := [screen.t("unit.pct_value", {"v": "%.1f" % (share * 100.0)}),
			screen.t("unit.kg_s", {"v": "%.3f" % now.flow})]
	if screen.flow_in_kg_s:
		readings.reverse()
	screen.centred(THRUST_AT.x, THRUST_AT.y + 2, readings[0], colour, 20)
	screen.centred(THRUST_AT.x, THRUST_AT.y + 22, readings[1], colour, 12)
	screen.centred(THRUST_AT.x, 254, _acceleration(screen, now.acceleration), colour, 14)
	screen.centred(THRUST_AT.x, 270, screen.t("prop.out_of",
			{"v": _acceleration(screen, now.ceiling)}), screen.GREEN_DIM, 12)


## Direction of the thrust in the common plane, and that of the other phase.
static func _attitude(screen: Control, now: Dictionary) -> void:
	var colour: Color = screen.GREEN
	_title(screen, ATTITUDE_AT.x, screen.t("prop.attitude"))
	screen.draw_arc(ATTITUDE_AT, 66.0, 0.0, TAU, 64, Color(colour, 0.35), 1.0, true)
	for eighth in 8:
		var towards := Vector2.from_angle(TAU * eighth / 8.0)
		screen.draw_line(ATTITUDE_AT + towards * 60.0, ATTITUDE_AT + towards * 66.0, colour, 1.0,
				true)
	if now.acceleration > 0.0 and not now.thrusting:
		var inwards := Circling.nose(screen.sky.circling(), screen.time_ms())
		_needle(screen, inwards, colour, 3.0)
		screen.centred(ATTITUDE_AT.x, 254, screen.t("prop.heading",
				{"v": "%.1f" % fposmod(rad_to_deg(inwards.angle()), 360.0)}), colour, 14)
		return
	if now.flight.is_empty() or not now.thrusting:
		screen.centred(ATTITUDE_AT.x, 254, screen.t("prop.engines_off"), colour, 14)
		return
	var flight: Dictionary = now.flight
	# Before the switch, the thrust of the moment: a flight that starts with a turn has two.
	var first: Vector2 = Flight.state(flight, clampf(screen.time_ms(), float(flight.departure_ms),
			float(flight.switch_at_ms) - 1.0)).thrust
	var second: Vector2 = Flight.state(flight, float(flight.arrival_ms) - 1.0).thrust
	var before: bool = screen.time_ms() < float(flight.switch_at_ms)
	_needle(screen, second if before else first, screen.GREY_DIM, 1.0)
	_needle(screen, first if before else second, colour, 3.0)
	var heading := fposmod(rad_to_deg((first if before else second).angle()), 360.0)
	screen.centred(ATTITUDE_AT.x, 254, screen.t("prop.heading", {"v": "%.1f" % heading}), colour,
			14)
	# The vessel does not turn over: the engines reverse their thrust, and the nose only corrects
	# its heading by what the two thrusts lack of being opposite (2026-12-04-inversion-des-reacteurs).
	var correction := rad_to_deg(absf(first.angle_to(-second)))
	screen.centred(ATTITUDE_AT.x, 270, screen.t("prop.reversal_ahead" if before
			else "prop.reversal_done", {"v": "%.1f" % correction}), screen.GREEN_DIM, 12)


static func _needle(screen: Control, vector: Vector2, colour: Color, width: float) -> void:
	var towards := vector.normalized() * Vector2(1, -1)
	var tip := ATTITUDE_AT + towards * 56.0
	screen.draw_line(ATTITUDE_AT, tip, colour, width, true)
	for turn in [2.65, -2.65]:
		screen.draw_line(tip, tip + towards.rotated(turn) * 11.0, colour, width, true)


## The fuel held at departure: spent, still to spend, left on arrival.
static func _budget(screen: Control, now: Dictionary) -> void:
	var bar := Rect2(8, 302, 584, 16)
	var total: float = now.departure_fuel
	if total <= 0.0:
		return
	var parts := [
		[screen.t("prop.spent"), now.done, screen.GREY_DIM],
		[screen.t("prop.to_spend"), now.to_spend, screen.YELLOW],
		[screen.t("prop.margin_left"), total - now.done - now.to_spend, screen.GREEN],
	]
	screen.text(8, 295, screen.t("prop.budget", {"v": "%.1f" % (total / 1000.0)}), screen.GREY,
			12)
	var x := bar.position.x
	for at in parts.size():
		var width: float = bar.size.x * clampf(parts[at][1] / total, 0.0, 1.0)
		screen.draw_rect(Rect2(x, bar.position.y, width, bar.size.y),
				Color(parts[at][2], [0.8, 0.7, 0.3][at]))
		screen.draw_line(Vector2(x + width, bar.position.y), Vector2(x + width, bar.end.y),
				screen.GREEN, 1.0)
		x += width
		screen.text(8 + at * 175, 334, "%s %.1f" % [parts[at][0], parts[at][1] / 1000.0],
				parts[at][2], 12)
	screen.draw_rect(bar, screen.GREEN, false, 1.0)


static func _phases(screen: Control, now: Dictionary) -> void:
	var flight: Dictionary = now.flight
	var bar := Rect2(8, 352, 584, 10)
	var departure := float(flight.departure_ms)
	var across := func(time_ms: float) -> float:
		return bar.position.x + bar.size.x * clampf(
				(time_ms - departure) / maxf(now.duration, 1.0), 0.0, 1.0)
	var flip: float = across.call(float(flight.switch_at_ms))
	var colour: Color = screen.GREEN
	screen.draw_rect(bar, colour, false, 1.0)
	screen.draw_line(Vector2(flip, bar.position.y - 4), Vector2(flip, bar.end.y + 4), screen.GREY,
			2.0)
	var at: float = across.call(departure + now.elapsed)
	screen.draw_rect(Rect2(bar.position.x, bar.position.y, at - bar.position.x, bar.size.y),
			Color(colour, 0.35))
	screen.text(8, 378, screen.t("prop.first_phase", {"span": screen.span(
			float(flight.switch_at_ms) - departure)}), colour, 12)
	screen.centred(flip, 378, screen.t("nav.switch"), screen.GREY, 12)
	screen.say(Vector2(392, 378), screen.t("prop.second_phase", {"span":
			screen.span(float(flight.arrival_ms) - float(flight.switch_at_ms))}),
			HORIZONTAL_ALIGNMENT_RIGHT, 200, 12, colour)


static func _figures(screen: Control, x: float, title: String, colour: Color, rows: Array) -> void:
	var y := 408.0
	screen.text(x, y, title, colour)
	for row in rows:
		y += 20.0
		screen.text(x, y, row[0], colour.darkened(0.3), 12)
		screen.say(Vector2(x + 70, y), row[1], HORIZONTAL_ALIGNMENT_RIGHT,
				114, 12, colour)


static func _title(screen: Control, x: float, content: String) -> void:
	screen.centred(x, 82, content, screen.GREY, 12)


static func _tonnes(screen: Control, kilograms: float) -> String:
	return screen.t("unit.t_value", {"v": "%.3f" % (kilograms / 1000.0)})


## An acceleration in m/s², in the unit chosen with the ACC key.
static func _acceleration(screen: Control, metres_per_second2: float) -> String:
	if screen.acceleration_in_g:
		return screen.t("unit.g_value", {"v": "%.3f" % (metres_per_second2 / Flight.STANDARD_G)})
	return screen.t("unit.m_s2_value", {"v": "%.2f" % metres_per_second2})
