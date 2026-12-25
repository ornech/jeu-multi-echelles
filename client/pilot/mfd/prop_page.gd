extends RefCounted
## PROP (specs/noyau/mfd-pilote.md, 3.4), after the prototype (tools/deck/mfd/prop_page.gd and
## propulsion.gd): the fuel with what the flight takes of it, then the engine.
## No mass takes part in the game (docs/decisions/2026-12-11-masse-sans-effet.md): the fuel burnt is
## the flow times the share of the acceleration ceiling, times the duration. The server sends the
## fuel, the flow at the ceiling, the ceiling and the flight; every figure here is derived by the
## client, with no extra data from the server.

const Figures := preload("res://pilot/figures.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const Circling := preload("res://pilot/circling.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const TANK := Rect2(12, 112, 576, 56)
const THRUST_AT := Vector2(156, 214)
const ATTITUDE_AT := Vector2(450, 204)
const DIAL := 96.0


static func subs(screen: Control) -> Array:
	return [] if screen.vessel().is_empty() else ["fuel", "engine"]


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
		}, true)
	return found


static func paint(screen: Control) -> void:
	if screen.vessel().is_empty():
		screen.title(screen.t("no_vessel"), screen.AMBER)
		return
	var now := reading(screen)
	if screen.sub() == "engine":
		_thrust(screen, now)
		_attitude(screen, now)
		_engine(screen, now)
	else:
		_fuel(screen, now)


## The tank, the change of speed it allows, then in flight what is spent, still to spend and left.
static func _fuel(screen: Control, now: Dictionary) -> void:
	screen.title(screen.t("prop.tank"))
	var share: float = now.fuel / maxf(now.capacity, 1.0)
	screen.bar(TANK, share, screen.GREEN)
	var by_hand: bool = now.flight.has("manual")
	if now.thrusting and not by_hand:
		var x: float = TANK.position.x + TANK.size.x * clampf(now.arrival_fuel
				/ maxf(now.capacity, 1.0), 0.0, 1.0)
		screen.draw_line(Vector2(x, TANK.position.y - 8), Vector2(x, TANK.end.y + 8),
				screen.YELLOW, 4.0)
	var y: float = screen.row(TANK.end.y + 46, screen.t("prop.fuel"), Figures.mass(screen.texts, now.fuel))
	y = screen.row(y, screen.t("prop.level"), screen.t("unit.pct_value",
			{"v": Figures.decimal(share * 100.0, 1)}))
	y = screen.row(y, screen.t("prop.delta_v"), Figures.speed(screen.texts,
			PlanPage.delta_v(now.fuel, now.ceiling * 1000.0, now.flow_ceiling * 1000.0)))
	if now.flight.is_empty() or by_hand:
		return
	var margin: float = now.fuel - now.to_spend
	y += 16.0
	y = screen.row(y, screen.t("prop.spent"), Figures.mass(screen.texts, now.done))
	y = screen.row(y, screen.t("prop.fuel_left"), Figures.mass(screen.texts, now.to_spend), screen.YELLOW)
	y = screen.row(y, screen.t("prop.arrival_fuel"), Figures.mass(screen.texts, now.arrival_fuel),
			screen.YELLOW)
	screen.row(y, screen.t("prop.trips_left"), str(
			maxi(floori(margin / now.burn), 0) if now.burn > 0.0 else 0))


static func _engine(screen: Control, now: Dictionary) -> void:
	var y := 390.0
	var lines := [
		[screen.t("prop.acceleration"), _acceleration(screen, now.acceleration)],
		[screen.t("prop.acceleration_max"), _acceleration(screen, now.ceiling)],
		[screen.t("prop.flow"), screen.t("unit.kg_s", {"v": Figures.decimal(now.flow, 3)})],
	]
	var hand := Flight.by_hand(now.flight)
	if not hand.is_empty():
		lines.append([screen.t("prop.mode"), screen.t("prop.mode.manual")])
		lines.append([screen.t("prop.setpoint"), screen.t("prop.setpoint_back"
				if bool(hand.get("backward", false)) else "unit.pct_value",
				{"v": "%d" % (int(hand.setpoint) / 100)}), screen.YELLOW])
	elif now.thrusting:
		lines.append([screen.t("prop.mode"), screen.t("prop.mode.auto")])
	# A vessel that declares no engine has no count of them to read.
	if now.engines > 0:
		lines.append([screen.t("prop.engines"), "%d" % now.engines])
	for line: Array in lines:
		y = screen.row(y, line[0], line[1], line[2] if line.size() > 2 else screen.GREEN)


## The share of the ceiling the engines give, or what they burn at it.
static func _thrust(screen: Control, now: Dictionary) -> void:
	var colour: Color = screen.GREEN
	var from := deg_to_rad(150.0)
	var sweep := deg_to_rad(240.0)
	var share: float = now.share
	screen.centred(THRUST_AT.x, 82, screen.t("prop.thrust_dial"), screen.GREY)
	screen.draw_arc(THRUST_AT, DIAL, from, from + sweep, 64, Color(colour, 0.25), 18.0, true)
	if share > 0.0:
		screen.draw_arc(THRUST_AT, DIAL, from, from + sweep * share, 64, colour, 18.0, true)
	screen.centred(THRUST_AT.x, THRUST_AT.y + 12, Figures.decimal(now.flow, 3) if screen.flow_in_kg_s
			else "%d" % roundi(share * 100.0), colour, screen.BIG)
	screen.centred(THRUST_AT.x, THRUST_AT.y + 48, screen.t("unit.kg_s_short"
			if screen.flow_in_kg_s else "unit.pct"), screen.LABEL)


## Direction of the thrust in the common plane, and that of the other phase.
static func _attitude(screen: Control, now: Dictionary) -> void:
	var colour: Color = screen.GREEN
	screen.centred(ATTITUDE_AT.x, 82, screen.t("prop.attitude"), screen.GREY)
	screen.draw_arc(ATTITUDE_AT, DIAL, 0.0, TAU, 64, Color(colour, 0.35), 2.0, true)
	for eighth in 8:
		var towards := Vector2.from_angle(TAU * eighth / 8.0)
		screen.draw_line(ATTITUDE_AT + towards * (DIAL - 10.0), ATTITUDE_AT + towards * DIAL, colour, 2.0,
				true)
	if now.acceleration > 0.0 and not now.thrusting:
		var inwards := Circling.nose(screen.sky.circling(), screen.time_ms())
		_needle(screen, inwards, colour, 5.0)
		screen.centred(ATTITUDE_AT.x, 340, screen.t("prop.heading",
				{"v": Figures.decimal(fposmod(rad_to_deg(inwards.angle()), 360.0), 1)}), colour)
		return
	if now.flight.is_empty() or not now.thrusting or now.acceleration == 0.0:
		screen.centred(ATTITUDE_AT.x, 340, screen.t("prop.engines_off"), colour)
		return
	var flight: Dictionary = now.flight
	# Before the switch, the thrust of the moment: a flight that starts with a turn has two.
	var first: Vector2 = Flight.state(flight, clampf(screen.time_ms(), float(flight.departure_ms),
			float(flight.switch_at_ms) - 1.0)).thrust
	var second: Vector2 = Flight.state(flight, float(flight.arrival_ms) - 1.0).thrust
	var before: bool = screen.time_ms() < float(flight.switch_at_ms)
	if not flight.has("manual"):
		_needle(screen, second if before else first, screen.GREY_DIM, 2.0)
	_needle(screen, first if before else second, colour, 5.0)
	var heading := fposmod(rad_to_deg((first if before else second).angle()), 360.0)
	screen.centred(ATTITUDE_AT.x, 340, screen.t("prop.heading", {"v": Figures.decimal(heading, 1)}), colour)


static func _needle(screen: Control, vector: Vector2, colour: Color, width: float) -> void:
	var towards := vector.normalized() * Vector2(1, -1)
	var tip := ATTITUDE_AT + towards * (DIAL - 14.0)
	screen.draw_line(ATTITUDE_AT, tip, colour, width, true)
	for turn in [2.65, -2.65]:
		screen.draw_line(tip, tip + towards.rotated(turn) * 18.0, colour, width, true)


## An acceleration in m/s², in the unit chosen with the ACC key.
static func _acceleration(screen: Control, metres_per_second2: float) -> String:
	if screen.acceleration_in_g:
		return screen.t("unit.g_value", {"v": Figures.decimal(metres_per_second2 / Flight.STANDARD_G, 3)})
	return screen.t("unit.m_s2_value", {"v": Figures.decimal(metres_per_second2, 2)})
