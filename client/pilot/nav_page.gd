extends Control
## The NAV page of the pilot view (specs/noyau/vue-pilote.md, section 3.5), after the NAV page of
## the prototype, for what the messages give: a map, north up, with the vessel, the bodies and, in
## flight, the line to the point of arrival; then the flight in figures, or "no flight".

const SkyState := preload("res://pilot/sky_state.gd")

const GREEN := Color8(0, 255, 0)
const GREEN_DIM := Color8(0, 128, 0)
const YELLOW := Color8(255, 255, 0)
const GREY := Color8(224, 224, 224)
## Line height and font size, as shares of the side of the screen.
const LINE := 0.042
const FONT_SIZE := 0.032

var sky: SkyState
var texts: RefCounted
var settings: Dictionary
## The real time the page is drawn at; the clock of the scene otherwise.
var now_ms := -1
## The agent has ended: the time shown stops at the last message.
var ended := false


func _init() -> void:
	clip_contents = true
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(_delta: float) -> void:
	if is_visible_in_tree():
		queue_redraw()


func _now() -> int:
	return now_ms if now_ms >= 0 else Time.get_ticks_msec()


## The lines of text the page shows at `at_ms`, in order.
func lines(at_ms: int) -> Array[String]:
	var found: Array[String] = []
	if ended:
		found.append(texts.text("client.feed_ended"))
	if sky == null or not sky.on():
		found.append(texts.text("client.pilot.waiting"))
		return found
	var time := sky.world_ms(at_ms)
	found.append(texts.text("client.pilot.time", {"clock": clock(time)}))
	var flight: Dictionary = sky.pilot.get("flight", {})
	if flight.is_empty():
		found.append(texts.text("client.pilot.no_flight"))
		return found
	var vessel := sky.vessel(at_ms)
	var arrival := Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m))
	var velocity: Array = sky.pilot.get("velocity_mm_s", [0, 0])
	found.append(texts.text("client.pilot.route", {"from": flight.from, "to": flight.to}))
	found.append(texts.text("client.pilot.remaining",
			{"km": _grouped(vessel.distance_to(arrival) / 1000.0)}))
	found.append(texts.text("client.pilot.speed",
			{"km_s": "%.3f" % (Vector2(float(velocity[0]), float(velocity[1])).length() / 1.0e6)}))
	found.append(texts.text("client.pilot.switch_at", {"clock": clock(float(flight.switch_at_ms))}))
	found.append(texts.text("client.pilot.arrival", {"clock": clock(float(flight.arrival_ms))}))
	if flight.get("runs_dry", false):
		found.append(texts.text("client.pilot.runs_dry"))
	return found


## A world time as day and hour.
func clock(time_ms: float) -> String:
	var seconds := int(maxf(time_ms, 0.0) / 1000.0)
	return texts.text("client.pilot.clock", {"day": seconds / 86400,
			"time": "%02d:%02d:%02d" % [seconds / 3600 % 24, seconds / 60 % 60, seconds % 60]})


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color.BLACK)
	var font := ThemeDB.fallback_font
	var at := _now()
	var map := Rect2(8, 8, size.x - 16, size.y * 0.5)
	var line := maxf(size.y * LINE, 11.0)
	var font_size := maxi(int(size.y * FONT_SIZE), 9)
	draw_rect(map, GREEN_DIM, false)
	if sky != null and sky.on():
		_map(map, at, font)
	var y := map.end.y + line + 4.0
	var shown := lines(at)
	for row in shown.size():
		var colour := GREY if row == 0 else GREEN
		draw_string(font, Vector2(10, y), shown[row], HORIZONTAL_ALIGNMENT_LEFT, size.x - 20,
				font_size, colour)
		y += line


## North up: the y axis of the screen points down.
func _map(map: Rect2, at: int, font: Font) -> void:
	var time := sky.world_ms(at)
	var vessel := sky.vessel(at)
	var flight: Dictionary = sky.pilot.get("flight", {})
	var widest := vessel.length()
	for key in sky.around():
		widest = maxf(widest, SkyState.orbit_point(sky.bodies[key], time).length()
				+ float(sky.bodies[key].radius_m))
	var arrival := Vector2.ZERO
	if not flight.is_empty():
		arrival = Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m))
		widest = maxf(widest, arrival.length())
	var factor := minf(map.size.x, map.size.y) * 0.5 / maxf(widest * 1.1, 1.0)
	var place := func(point: Vector2) -> Vector2:
		return map.get_center() + point * Vector2(factor, -factor)
	for key in sky.around():
		var body: Dictionary = sky.bodies[key]
		var centre: Vector2 = place.call(SkyState.orbit_point(body, time))
		if body.has("centre"):
			draw_arc(map.get_center(), float(body.orbit_radius_m) * factor, 0.0, TAU, 96,
					Color(GREEN_DIM, 0.6), 1.0, true)
		var colour := Color(settings.colours.get(key, settings.neutral))
		draw_circle(centre, maxf(float(body.radius_m) * factor, 2.5), Color(colour, 0.8))
		draw_string(font, centre + Vector2(6, 14), texts.text(key), HORIZONTAL_ALIGNMENT_LEFT,
				-1, 11, GREY)
	var here: Vector2 = place.call(vessel)
	if not flight.is_empty():
		var there: Vector2 = place.call(arrival)
		draw_line(here, there, GREEN, 1.5, true)
		draw_arc(there, 6.0, 0.0, TAU, 20, YELLOW, 1.0, true)
	draw_circle(here, 3.5, GREY)


func _grouped(value: float) -> String:
	var text := str(roundi(value))
	var i := text.length() - 3
	while i > 0 and text[i - 1] != "-":
		text = text.insert(i, " ")
		i -= 3
	return text
