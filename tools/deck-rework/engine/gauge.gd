extends Control
## Throwaway mock-up: the needle gauge of the fuel tank. Its test drives the needle to zero, then
## lets it climb back to the computed level.

## Seconds of the three stages of the test.
const DOWN := 0.9
const HOLD := 0.8
const UP := 1.8
const CENTRE := Vector2(225, 215)
const RADIUS := 175.0
const FROM := deg_to_rad(150.0)
const SWEEP := deg_to_rad(240.0)

## Computed share of the tank, share at arrival (below zero without flight) and capacity in kg.
var level := 0.0
var arrival := -1.0
var capacity := 1.0
## Time of the last measure once the sensor is lost, or empty.
var lost_since := ""
var doubtful := false
## Share the needle shows.
var shown := 0.0
var _test := -1.0
var _from := 0.0


func testing() -> bool:
	return _test >= 0.0


func start_test() -> void:
	if testing():
		return
	_test = 0.0
	_from = shown


func advance(delta: float) -> void:
	if testing():
		_test += delta
		if _test < DOWN:
			shown = _from * (1.0 - smoothstep(0.0, DOWN, _test))
		elif _test < DOWN + HOLD:
			shown = 0.0
		elif _test < DOWN + HOLD + UP:
			shown = level * smoothstep(0.0, UP, _test - DOWN - HOLD)
		else:
			_test = -1.0
	if not testing():
		shown = level
	queue_redraw()


func _draw() -> void:
	var font := ThemeDB.fallback_font
	var ink := Color("d8e2ea")
	draw_circle(CENTRE, RADIUS + 26.0, Color("232c35"))
	draw_circle(CENTRE, RADIUS + 16.0, Color("05080a"))
	draw_arc(CENTRE, RADIUS + 26.0, 0.0, TAU, 96, Color("5d6b77"), 2.0, true)
	draw_arc(CENTRE, RADIUS, FROM, FROM + SWEEP, 96, Color("3b4752"), 3.0, true)
	for step in 21:
		var major := step % 5 == 0
		var towards := Vector2.from_angle(FROM + SWEEP * step / 20.0)
		draw_line(CENTRE + towards * (RADIUS - (22.0 if major else 11.0)), CENTRE + towards * RADIUS,
				ink if major else Color("8493a0"), 3.0 if major else 1.5, true)
		if major:
			var at := CENTRE + towards * (RADIUS - 44.0)
			draw_string(font, at + Vector2(-30, 6), "%d" % roundi(capacity * step / 20000.0),
					HORIZONTAL_ALIGNMENT_CENTER, 60, 18, ink)
	draw_string(font, CENTRE + Vector2(-100, -50), "CARBURANT · t", HORIZONTAL_ALIGNMENT_CENTER,
			200, 14, Color("8493a0"))
	if arrival >= 0.0:
		var towards := Vector2.from_angle(FROM + SWEEP * arrival)
		var yellow := Color("ffd23c")
		var tip := CENTRE + towards * (RADIUS + 2.0)
		var side := towards.orthogonal() * 8.0
		draw_colored_polygon(PackedVector2Array([tip, tip + towards * 13.0 + side,
				tip + towards * 13.0 - side]), yellow)
		draw_string(font, tip + towards * 30.0 + Vector2(-20, 5), "ARR",
				HORIZONTAL_ALIGNMENT_CENTER, 40, 12, yellow)
	var needle := Color("77818a") if lost_since != "" and not testing() else Color("ff7a2f")
	var along := Vector2.from_angle(FROM + SWEEP * clampf(shown, 0.0, 1.0))
	var across := along.orthogonal() * 6.0
	var points := PackedVector2Array([CENTRE + along * (RADIUS - 8.0), CENTRE + across,
			CENTRE - along * 28.0, CENTRE - across])
	var shadow := PackedVector2Array()
	for p in points:
		shadow.append(p + Vector2(4, 6))
	draw_colored_polygon(shadow, Color(0, 0, 0, 0.5))
	draw_colored_polygon(points, needle)
	draw_circle(CENTRE, 15.0, Color("59646e"))
	draw_circle(CENTRE, 6.0, Color("1a2026"))
	# Figures under the dial.
	var window := Rect2(CENTRE.x - 92, CENTRE.y + 84, 184, 74)
	draw_rect(window, Color("07100c"))
	draw_rect(window, Color("3b4752"), false, 1.5)
	var green := Color("77818a") if lost_since != "" and not testing() else Color("4dff8a")
	draw_string(font, window.position + Vector2(0, 36), "%.3f t" % (shown * capacity / 1000.0),
			HORIZONTAL_ALIGNMENT_CENTER, window.size.x, 30, green)
	draw_string(font, window.position + Vector2(0, 63), "%.1f %%" % (shown * 100.0),
			HORIZONTAL_ALIGNMENT_CENTER, window.size.x, 18, green)
	var status := ""
	if testing():
		status = "TEST EN COURS"
	elif lost_since != "":
		status = "MESURE PERDUE · vu à %s" % lost_since
	elif doubtful:
		status = "MESURE DOUTEUSE"
	draw_string(font, Vector2(0, CENTRE.y + 244), status, HORIZONTAL_ALIGNMENT_CENTER,
			CENTRE.x * 2.0, 17, Color("ffb347"))
