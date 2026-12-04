extends Node2D
## A character seen from above, walking or seated, taken from `tools/deck`. It faces its local -y.

var moving := false
var seated := false
## Whether a meal tray is held.
var carrying := false
## Colours of the suit, of its fittings and of the lamp on the back.
var suit := Color("a7b1bb")
var accent := Color("c8893b")
var lamp := Color("5fe0f0")
var _phase := 0.0
var _time := 0.0


func advance(delta: float, heading: Vector2) -> void:
	_time += delta
	moving = heading != Vector2.ZERO
	if moving:
		_phase += delta * 9.0
		rotation = lerp_angle(rotation, heading.angle() + PI * 0.5, 1.0 - exp(-14.0 * delta))
	queue_redraw()


func _draw() -> void:
	var outline := Color("0b0f13")
	var dark := Color("58636e")
	var stride := sin(_phase) * 11.0 if moving else 0.0
	var breath := sin(_time * 1.7) * 0.6
	if not seated:
		draw_set_transform(Vector2(5, 8).rotated(-rotation))
		draw_circle(Vector2.ZERO, 25.0, Color(0, 0, 0, 0.38))
		draw_set_transform(Vector2.ZERO)
		for side: float in [-1.0, 1.0]:
			var foot := Vector2(side * 9.0, -stride * side)
			_limb(Vector2(side * 8.0, 2), foot, 7.0, outline, dark)
			draw_circle(foot + Vector2(0, -4), 7.0, outline)
			draw_circle(foot + Vector2(0, -4), 5.0, Color("343c44"))
	for side: float in [-1.0, 1.0]:
		var shoulder := Vector2(side * 17.0, 0)
		var hand := Vector2(side * 11.0, -27.0) if seated \
				else Vector2(side * 19.0, -24.0) if carrying \
				else Vector2(side * 23.0, stride * side * 0.9 - 2.0)
		_limb(shoulder, hand, 6.5, outline, suit.darkened(0.12))
		draw_circle(hand, 6.0, outline)
		draw_circle(hand, 4.4, accent)
	if carrying:
		var tray := Rect2(-19, -42, 38, 22)
		draw_rect(tray, Color("aab4bc"))
		draw_rect(tray, outline, false, 2.0)
		draw_circle(Vector2(-5, -31), 7.5, Color("e8ecef"))
		draw_circle(Vector2(-5, -31), 5.5, Color("c9702f"))
		draw_circle(Vector2(10, -31), 4.5, Color("d6dde2"))
	# Backpack, shoulders, helmet.
	_pill(Vector2(0, 12), Vector2(26, 18 + breath), outline, Color("495560"))
	draw_circle(Vector2(-7, 17), 3.0, Color("232a31"))
	draw_circle(Vector2(7, 17), 3.0, Color("232a31"))
	_pill(Vector2(0, 1), Vector2(40 + breath, 23), outline, suit)
	for side: float in [-1.0, 1.0]:
		draw_circle(Vector2(side * 15.0, 1), 6.0, accent)
		draw_circle(Vector2(side * 15.0, 1), 3.2, accent.lightened(0.2))
	draw_circle(Vector2(0, -3), 15.0, outline)
	draw_circle(Vector2(0, -3), 13.2, Color("dde3e8"))
	draw_circle(Vector2(1, -1), 9.0, Color("c3ccd3"))
	draw_arc(Vector2(0, -3), 9.6, -PI * 0.85, -PI * 0.15, 20, Color("16313c"), 7.0, true)
	draw_arc(Vector2(0, -3), 11.0, -PI * 0.78, -PI * 0.52, 8, Color(0.75, 0.95, 1.0, 0.8), 2.0, true)
	draw_circle(Vector2(0, 16), 2.2, lamp)


func _limb(a: Vector2, b: Vector2, width: float, outline: Color, colour: Color) -> void:
	draw_line(a, b, outline, width * 2.0)
	draw_line(a, b, colour, width * 2.0 - 3.5)
	draw_circle(a, width - 1.7, colour)


func _pill(at: Vector2, size: Vector2, outline: Color, colour: Color) -> void:
	var style := StyleBoxFlat.new()
	style.bg_color = colour
	style.border_color = outline
	style.set_border_width_all(2)
	style.set_corner_radius_all(int(size.y * 0.5))
	draw_style_box(style, Rect2(at - size * 0.5, size))
