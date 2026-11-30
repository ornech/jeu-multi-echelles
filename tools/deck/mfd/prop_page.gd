extends RefCounted
## Throwaway trial: the engine board. Three instruments, the delta-v budget, the
## two thrust phases, then the figures.

const FlightData := preload("res://mfd/flight_data.gd")
const Propulsion := preload("res://mfd/propulsion.gd")
const SENSOR := "propulsion"
const DOUBT_AREA := Rect2(4, 62, 592, 514)
const TANK := Rect2(52, 94, 70, 140)
const THRUST_AT := Vector2(285, 170)
const ATTITUDE_AT := Vector2(490, 162)
const MODULE_NAMES := {"fusion_reactor": "réacteur", "thruster": "propulseurs",
		"fuel_tank": "réservoir"}


static func paint(screen: Control) -> void:
	var now := Propulsion.reading(screen.data, screen.vessel, screen.shown_ms())
	var real := Propulsion.reading(screen.data, screen.vessel, int(screen.time_ms))
	_modules(screen)
	_tank(screen, now, real)
	_thrust(screen, now, real)
	_attitude(screen, now, screen.shown_ms())
	if not now.flight.is_empty():
		_budget(screen, now)
		_phases(screen, now, real)
	# Once the sensor is lost, the design aid replaces the figures by the real ones.
	var shown: Dictionary = real if screen.revealing() else now
	var red: bool = screen.revealing()
	_figures(screen, 8, "--MOTEUR--", screen.GREEN, red, [
		["Poussée", "%.1f kN" % (shown.thrust / 1000.0)],
		["Accélér.", "%.2f m/s²" % shown.acceleration],
		["Accél. max", "%.2f m/s²" % shown.acceleration_max],
		["Débit", "%.3f kg/s" % shown.flow],
		["Jet", "%.0f GW" % (shown.power / 1e9)],
		["V. éject.", "%.0f km/s" % (shown.exhaust / 1000.0)],
		["Isp", "%.0f s" % shown.isp],
	])
	_figures(screen, 206, "--MASSES--", screen.YELLOW, red, [
		["Vaisseau", "%.3f t" % (shown.dry / 1000.0)],
		["Cargaison", "%.3f t" % (shown.cargo / 1000.0)],
		["Carburant", "%.3f t" % (shown.fuel / 1000.0)],
		["Totale", "%.3f t" % (shown.mass / 1000.0)],
		["Rapport", "%.3f" % (shown.mass / (shown.mass - shown.fuel))],
	])
	var rows: Array = [
		["Δv dispo", "%.1f km/s" % (shown.dv_available / 1000.0)],
		["Autonomie", "N/A" if not shown.thrusting
				else _span(shown.dv_available / shown.acceleration)],
	]
	if not shown.flight.is_empty():
		var margin: float = shown.dv_available - shown.dv_left
		rows.append_array([
			["Reste vol", "%.1f km/s" % (shown.dv_left / 1000.0)],
			["Marge", "%.1f km/s" % (margin / 1000.0)],
			["Carb. arr.", "%.3f t" % (shown.arrival_fuel / 1000.0)],
			["Encore", "%d trajets" % maxi(floori(margin / shown.dv_flight), 0)],
		])
	_figures(screen, 404, "--BILAN--", screen.GREEN, red, rows)


static func _modules(screen: Control) -> void:
	var total := {}
	var working := {}
	for system in screen.vessel.systemes:
		if system.categorie == "propulsion":
			for module in system.modules:
				total[module.modele] = total.get(module.modele, 0) + 1
				if module.etat == "operational":
					working[module.modele] = working.get(module.modele, 0) + 1
	var parts: Array = total.keys().map(func(model: String) -> String:
		return "%s %d/%d" % [MODULE_NAMES.get(model, model), working.get(model, 0),
				total[model]])
	screen.text(8, 38, " · ".join(parts), screen.tone(screen.GREEN_DIM), 12)


static func _tank(screen: Control, now: Dictionary, real: Dictionary) -> void:
	var colour: Color = screen.tone(screen.GREEN)
	_title(screen, TANK.get_center().x, "CARBURANT")
	screen.draw_rect(TANK, colour, false, 2.0)
	var level := func(fuel: float) -> float:
		return TANK.end.y - TANK.size.y * clampf(fuel / now.capacity, 0.0, 1.0)
	var top: float = level.call(now.fuel)
	screen.draw_rect(Rect2(TANK.position.x, top, TANK.size.x, TANK.end.y - top),
			Color(colour, 0.35))
	for tenth in range(1, 10):
		var y := TANK.end.y - TANK.size.y * tenth / 10.0
		screen.draw_line(Vector2(TANK.position.x, y), Vector2(TANK.position.x + 8, y), colour, 1.0)
	if now.thrusting:
		var y: float = level.call(now.arrival_fuel)
		var yellow: Color = screen.tone(screen.YELLOW)
		screen.draw_line(Vector2(TANK.position.x - 6, y), Vector2(TANK.end.x + 6, y), yellow, 1.5)
		screen.text(TANK.end.x + 8, y + 4, "ARR", yellow, 12)
	if screen.revealing():
		var y: float = level.call(real.fuel)
		screen.draw_line(Vector2(TANK.position.x, y), Vector2(TANK.end.x, y), screen.RED, 2.0)
	_centred(screen, TANK.get_center().x, 254, "%.3f t" % (now.fuel / 1000.0), colour, 14)
	_centred(screen, TANK.get_center().x, 270,
			"%.1f %%" % (now.fuel / now.capacity * 100.0), colour, 12)


static func _thrust(screen: Control, now: Dictionary, real: Dictionary) -> void:
	var colour: Color = screen.tone(screen.GREEN)
	var from := deg_to_rad(150.0)
	var sweep := deg_to_rad(240.0)
	var share: float = clampf(now.thrust / now.thrust_max, 0.0, 1.0)
	_title(screen, THRUST_AT.x, "POUSSÉE")
	screen.draw_arc(THRUST_AT, 70.0, from, from + sweep, 64, Color(colour, 0.25), 10.0, true)
	if share > 0.0:
		screen.draw_arc(THRUST_AT, 70.0, from, from + sweep * share, 64, colour, 10.0, true)
	for tenth in 11:
		var towards := Vector2.from_angle(from + sweep * tenth / 10.0)
		screen.draw_line(THRUST_AT + towards * 78.0, THRUST_AT + towards * 84.0, colour, 1.0, true)
	if screen.revealing():
		var angle: float = from + sweep * clampf(real.thrust / real.thrust_max, 0.0, 1.0)
		screen.draw_line(THRUST_AT + Vector2.from_angle(angle) * 58.0,
				THRUST_AT + Vector2.from_angle(angle) * 82.0, screen.RED, 3.0, true)
	var readings := ["%.1f %%" % (share * 100.0), "%.0f kN" % (now.thrust / 1000.0)]
	if screen.thrust_in_kn:
		readings.reverse()
	_centred(screen, THRUST_AT.x, THRUST_AT.y + 2, readings[0], colour, 20)
	_centred(screen, THRUST_AT.x, THRUST_AT.y + 22, readings[1], colour, 12)
	_centred(screen, THRUST_AT.x, 254, "%.3f g" % (now.acceleration / Propulsion.STANDARD_G)
			if screen.acceleration_in_g else "%.2f m/s²" % now.acceleration, colour, 14)
	_centred(screen, THRUST_AT.x, 270, "sur %.0f kN" % (now.thrust_max / 1000.0),
			screen.tone(screen.GREEN_DIM), 12)


## Direction of the thrust in the common plane, and that of the other phase.
static func _attitude(screen: Control, now: Dictionary, time_ms: int) -> void:
	var colour: Color = screen.tone(screen.GREEN)
	_title(screen, ATTITUDE_AT.x, "ORIENTATION")
	screen.draw_arc(ATTITUDE_AT, 66.0, 0.0, TAU, 64, Color(colour, 0.35), 1.0, true)
	for eighth in 8:
		var towards := Vector2.from_angle(TAU * eighth / 8.0)
		screen.draw_line(ATTITUDE_AT + towards * 60.0, ATTITUDE_AT + towards * 66.0, colour, 1.0,
				true)
	if now.flight.is_empty() or not now.thrusting:
		_centred(screen, ATTITUDE_AT.x, 254, "moteurs coupés", colour, 14)
		return
	var flight: Dictionary = now.flight
	var first: Vector2 = FlightData.state(flight, int(flight.depart_ms)).thrust
	var second: Vector2 = FlightData.state(flight, int(flight.arrivee_ms) - 1).thrust
	var before: bool = time_ms < flight.bascule_ms
	_needle(screen, second if before else first, screen.tone(screen.GREY_DIM), 1.0)
	_needle(screen, first if before else second, colour, 3.0)
	if screen.revealing():
		var truth := Propulsion.reading(screen.data, screen.vessel, int(screen.time_ms))
		if truth.thrusting:
			_needle(screen, FlightData.state(truth.flight, int(screen.time_ms)).thrust,
					screen.RED, 2.0)
	var heading := fposmod(rad_to_deg((first if before else second).angle()), 360.0)
	_centred(screen, ATTITUDE_AT.x, 254, "cap %.1f°" % heading, colour, 14)
	var pivot := rad_to_deg(absf(first.angle_to(second)))
	_centred(screen, ATTITUDE_AT.x, 270, "pivot %.1f° %s" % [pivot,
			"à venir" if before else "fait"], screen.tone(screen.GREEN_DIM), 12)


static func _needle(screen: Control, vector: Vector2, colour: Color, width: float) -> void:
	var towards := vector.normalized() * Vector2(1, -1)
	var tip := ATTITUDE_AT + towards * 56.0
	screen.draw_line(ATTITUDE_AT, tip, colour, width, true)
	for turn in [2.65, -2.65]:
		screen.draw_line(tip, tip + towards.rotated(turn) * 11.0, colour, width, true)


## The delta-v held at departure: spent, still to spend, left on arrival.
static func _budget(screen: Control, now: Dictionary) -> void:
	var bar := Rect2(8, 302, 584, 16)
	var total: float = now.dv_departure
	if total <= 0.0:
		return
	var parts := [
		["dépensé", now.dv_done, screen.tone(screen.GREY_DIM)],
		["reste du vol", now.dv_left, screen.tone(screen.YELLOW)],
		["marge à l'arrivée", total - now.dv_done - now.dv_left, screen.tone(screen.GREEN)],
	]
	screen.text(8, 295, "BUDGET Δv au départ : %.1f km/s" % (total / 1000.0),
			screen.tone(screen.GREY), 12)
	var x := bar.position.x
	for at in parts.size():
		var width: float = bar.size.x * parts[at][1] / total
		screen.draw_rect(Rect2(x, bar.position.y, width, bar.size.y),
				Color(parts[at][2], [0.8, 0.7, 0.3][at]))
		screen.draw_line(Vector2(x + width, bar.position.y), Vector2(x + width, bar.end.y),
				screen.tone(screen.GREEN), 1.0)
		x += width
		screen.text(8 + at * 175, 334, "%s %.1f" % [parts[at][0], parts[at][1] / 1000.0],
				parts[at][2], 12)
	screen.draw_rect(bar, screen.tone(screen.GREEN), false, 1.0)


static func _phases(screen: Control, now: Dictionary, real: Dictionary) -> void:
	var flight: Dictionary = now.flight
	var bar := Rect2(8, 352, 584, 10)
	var across := func(time_ms: float) -> float:
		return bar.position.x + bar.size.x * clampf(
				(time_ms - flight.depart_ms) / now.duration, 0.0, 1.0)
	var flip: float = across.call(flight.bascule_ms)
	var colour: Color = screen.tone(screen.GREEN)
	screen.draw_rect(bar, colour, false, 1.0)
	screen.draw_line(Vector2(flip, bar.position.y - 4), Vector2(flip, bar.end.y + 4),
			screen.tone(screen.GREY), 2.0)
	var at: float = across.call(flight.depart_ms + now.elapsed)
	screen.draw_rect(Rect2(bar.position.x, bar.position.y, at - bar.position.x, bar.size.y),
			Color(colour, 0.35))
	if screen.revealing() and real.flight == flight:
		var x: float = across.call(flight.depart_ms + real.elapsed)
		screen.draw_line(Vector2(x, bar.position.y - 4), Vector2(x, bar.end.y + 4), screen.RED,
				2.0)
	screen.text(8, 378, "poussée 1 : %s" % _span((flight.bascule_ms - flight.depart_ms) / 1000.0),
			colour, 12)
	_centred(screen, flip, 378, "bascule", screen.tone(screen.GREY), 12)
	screen.draw_string(screen.font, Vector2(392, 378), "poussée 2 : %s" % _span(
			(flight.arrivee_ms - flight.bascule_ms) / 1000.0), HORIZONTAL_ALIGNMENT_RIGHT, 200,
			12, colour)


static func _figures(screen: Control, x: float, title: String, colour: Color, real: bool,
		rows: Array) -> void:
	var shade: Color = screen.RED if real else screen.tone(colour)
	var y := 408.0
	screen.text(x, y, title, shade)
	for row in rows:
		y += 20.0
		screen.text(x, y, row[0], shade.darkened(0.3), 12)
		screen.draw_string(screen.font, Vector2(x + 70, y), row[1], HORIZONTAL_ALIGNMENT_RIGHT,
				114, 12, shade)


static func _title(screen: Control, x: float, content: String) -> void:
	_centred(screen, x, 82, content, screen.tone(screen.GREY), 12)


static func _centred(screen: Control, x: float, y: float, content: String, colour: Color,
		size: int) -> void:
	screen.draw_string(screen.font, Vector2(x - 100, y), content, HORIZONTAL_ALIGNMENT_CENTER,
			200, size, colour)


static func _span(seconds: float) -> String:
	var whole := int(maxf(seconds, 0.0))
	return "%02d:%02d:%02d" % [whole / 3600, whole / 60 % 60, whole % 60]
