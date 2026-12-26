extends Node2D
## A character seen from above, walking or seated, taken from `tools/deck`. It faces its local -y.

## The tip of the drawn barrel, in the avatar's local pixels.
const PISTOL_MUZZLE := Vector2(0.0, -53.0)
## The swing of the limbs of a walk, in radians a second.
const STRIDE := 9.0
const UniformLook := preload("res://deck/uniform_look.gd")

var cuffed := false:
	set(value):
		if cuffed == value:
			return
		cuffed = value
		queue_redraw()

var moving := false
var seated := false
## Local visual wobble after a passer drinks at least three glasses.
var inebriated := false
var holding_glass := false
## Whether a meal tray is held.
var carrying := false
## Local presentation of a dining tray: food disappears while eating, dishes stay for the return.
var tray_food := 1.0
var meal_tray_offset := Vector2(0, -32)
## Drawn only for a character holding the local shooting prototype's pistol.
var pistol_drawn := false:
	set(value):
		if pistol_drawn == value:
			return
		pistol_drawn = value
		queue_redraw()
## A motionless, fallen body using the same suit and insignia as the standing character.
var dead := false:
	set(value):
		if dead == value:
			return
		dead = value
		queue_redraw()
var knocked_out := false:
	set(value):
		if knocked_out == value:
			return
		knocked_out = value
		queue_redraw()
var _punch_left := 0.0


func punch() -> void:
	if dead or knocked_out:
		return
	_punch_left = 0.20
	queue_redraw()
## Colours of the suit, of its fittings and of the lamp on the back.
var suit := Color("a7b1bb")
var accent := Color("c8893b")
var lamp := Color("5fe0f0")
@export var helmet_color := Color("c3ccd3")
## The faction shown by the chest badge, empty for civilian clothing.
var uniform_faction := "":
	set(value):
		if uniform_faction == value:
			return
		uniform_faction = value
		queue_redraw()
var uniform_type := ""
var badge := Color("e2a04b")
var emblem := "none"


func wear_uniform(faction: String, kind: String = "") -> void:
	uniform_faction = faction
	uniform_type = kind
	var look := UniformLook.for_faction(faction, kind)
	suit = Color(str(look.get("suit", "#72828c")))
	accent = Color(str(look.get("accent", "#bbc5c8")))
	badge = Color(str(look.get("badge", "#e2a04b")))
	emblem = str(look.get("emblem", "bar"))
	queue_redraw()
## Whether every colour of this avatar is shown in greyscale. This distinguishes characters who
## do not belong to the player's crew without changing their pose or animation.
var greyscale := false:
	set(value):
		if greyscale == value:
			return
		greyscale = value
		material = _greyscale_material() if value else null
## The pose of its hands when it stands (specs/noyau/marche-de-l-equipage.md, 3.10, 3.11), one of
## the poses of `stroll.gd`, and the way it then faces; zero keeps its heading.
var pose := ""
## Asleep where it stands or sits: its head sinks, then starts up again.
var dozing := false
var facing := Vector2.ZERO
## Whether it can be seen: out of sight, it goes on moving but is not drawn again.
var on_screen := true:
	set(value):
		if value and not on_screen:
			queue_redraw()
		on_screen = value
var _phase := 0.0
var _time := 0.0
## What the last drawing showed: the pose and the quantised swing of the limbs and breath. The
## avatar is drawn again only when one of them changes, not every frame.
var _drawn := []
## The rounded boxes of the body, by corner radius and colour: one per look, shared by everybody.
static var _pills := {}
static var _grey_material: ShaderMaterial


## One shared canvas shader is enough for all non-crew avatars. It desaturates the completed
## drawing, including the suit, lamp and any object held by the character.
static func _greyscale_material() -> ShaderMaterial:
	if _grey_material == null:
		var shader := Shader.new()
		shader.code = """shader_type canvas_item;

void fragment() {
	vec4 source = texture(TEXTURE, UV) * COLOR;
	float grey = dot(source.rgb, vec3(0.299, 0.587, 0.114));
	COLOR = vec4(vec3(grey), source.a);
}
"""
		_grey_material = ShaderMaterial.new()
		_grey_material.shader = shader
	return _grey_material


func advance(delta: float, heading: Vector2) -> void:
	_time += delta
	_punch_left = maxf(0.0, _punch_left - delta)
	moving = heading != Vector2.ZERO and not knocked_out
	if moving:
		_phase += delta * STRIDE
		rotation = lerp_angle(rotation, heading.angle() + PI * 0.5, 1.0 - exp(-14.0 * delta))
	elif facing != Vector2.ZERO:
		rotation = lerp_angle(rotation, facing.angle() + PI * 0.5, 1.0 - exp(-6.0 * delta))
	if inebriated and moving:
		rotation += sin(_time * 4.0) * 0.12
	if not on_screen:
		return
	var look := _look()
	if look != _drawn:
		_drawn = look
		queue_redraw()


## Everything `_draw` depends on, the breath rounded to a tenth of a pixel, the walk to thirty images
## a second and the animated poses to twenty: while it is unchanged the drawing is too.
func _look() -> Array:
	return [dead, knocked_out, _punch_left > 0.0, cuffed, moving, seated, carrying, holding_glass, inebriated, pistol_drawn, pose, suit, accent, lamp, helmet_color, uniform_faction,
			badge, emblem, roundi(tray_food * 100.0), meal_tray_offset,
			floori(_phase * 30.0 / STRIDE) if moving else 0, roundi(sin(_time * 1.7) * 6.0),
			floori(_time * 20.0) if dozing or not pose.is_empty() else 0, dozing]


## How far the head has sunk forward and swayed, in pixels.
func _nod() -> Vector2:
	if not dozing:
		return Vector2.ZERO
	var beat := fposmod(_time / 3.2, 1.0)
	var sunk := smoothstep(0.0, 0.8, beat) if beat < 0.8 else 1.0 - smoothstep(0.8, 0.92, beat)
	return Vector2(sin(_time * 1.3) * 3.5, -10.0 * sunk)


func _draw() -> void:
	if pose == "patient" and not dead and not knocked_out:
		draw_circle(Vector2(0, -58), 14, Color("b9b29a"))
		draw_line(Vector2(-9, -59), Vector2(-3, -59), Color("544e43"), 2)
		draw_line(Vector2(3, -59), Vector2(9, -59), Color("544e43"), 2)
		draw_style_box(_rest_blanket(), Rect2(-25, -36, 50, 100))
		for side: float in [-1, 1]:
			draw_line(Vector2(side * 20, -32), Vector2(side * 25, -7), Color("d3c8ad"), 7, true)
		for index in 3:
			var angle := _time * 2.0 + index * TAU / 3.0
			var centre := Vector2(cos(angle) * 25, -86 + sin(angle) * 9)
			var points := PackedVector2Array()
			for tip in 10:
				points.append(centre + Vector2.from_angle(-PI * 0.5 + tip * PI / 5) * (6.0 if tip % 2 == 0 else 2.6))
			draw_colored_polygon(points, Color("ffdf70"))
		return
	if pose == "rest" and not dead and not knocked_out:
		draw_circle(Vector2(0, -55), 17, Color("17232b"))
		draw_circle(Vector2(0, -55), 14, helmet_color)
		draw_line(Vector2(-10, -53), Vector2(10, -53), Color("435562"), 3)
		draw_style_box(_rest_blanket(), Rect2(-28, -32, 56, 95))
		return
	var outline := Color("0b0f13")
	var dark := Color("58636e")
	var fallen := dead or knocked_out
	var stride := sin(_phase) * 11.0 if moving and not fallen else 0.0
	var breath := sin(_time * 1.7) * 0.6 if not fallen else sin(_time * 2.2) * 1.4 if knocked_out else 0.0
	if knocked_out:
		draw_set_transform(Vector2.ZERO, -0.48)
	if not seated:
		draw_set_transform(Vector2(5, 8).rotated(-rotation))
		draw_circle(Vector2.ZERO, 28.0 if fallen else 25.0, Color(0, 0, 0, 0.38))
		draw_set_transform(Vector2.ZERO, -0.48 if knocked_out else 0.0)
		for side: float in [-1.0, 1.0]:
			var foot := Vector2(side * 18.0, -20.0 if side < 0.0 else 17.0) if knocked_out \
					else Vector2(side * 20.0, -11.0 if side < 0.0 else 15.0) if dead \
					else Vector2(side * 9.0, -stride * side)
			_limb(Vector2(side * 8.0, 2), foot, 7.0, outline, dark)
			draw_circle(foot + Vector2(0, -4), 7.0, outline)
			draw_circle(foot + Vector2(0, -4), 5.0, Color("343c44"))
	if not fallen and (carrying or (pose == "meal" and not moving)):
		_draw_meal_tray(outline)
	if not fallen and pose == "vomit" and not moving:
		var puddle := Color("8b9b45")
		draw_set_transform(Vector2(0, 27), 0.0, Vector2(1.7, 0.7))
		draw_circle(Vector2.ZERO, 10.0, outline)
		draw_circle(Vector2(0, -1), 8.0, puddle)
		draw_set_transform(Vector2.ZERO, 0.0)
		draw_circle(Vector2(-10, 23), 3.0, puddle.lightened(0.1))
	for side: float in [-1.0, 1.0]:
		var shoulder := Vector2(side * 17.0, 0)
		var hand := Vector2(-31.0, -28.0) if knocked_out and side < 0.0 \
				else Vector2(30.0, 24.0) if knocked_out \
				else Vector2(-33.0, -17.0) if dead and side < 0.0 \
				else Vector2(31.0, 17.0) if dead \
				else Vector2(side * 3.0, -52.0) if _punch_left > 0.0 and side > 0.0 \
				else Vector2(side * 7.0, -28.0) if cuffed \
				else _glass_hand() if holding_glass and side > 0.0 \
				else _seated_hand(side) if seated \
				else Vector2(side * 19.0, -24.0) if carrying \
				else Vector2(side * 8.0, -29.0) if pistol_drawn \
				else Vector2(26.0, 15.0) if pose == "toolbox" and side > 0.0 \
				else _posed_hand(side) if pose == "toolbox" \
				else _posed_hand(side) if not moving and not pose.is_empty() \
				else Vector2(side * 23.0, stride * side * 0.9 - 2.0)
		if fallen:
			var elbow := Vector2(-24.0, -7.0) if side < 0.0 else Vector2(23.0, 5.0)
			_limb(shoulder, elbow, 6.5, outline, suit.darkened(0.12))
			_limb(elbow, hand, 6.0, outline, suit.darkened(0.12))
		else:
			_limb(shoulder, hand, 6.5, outline, suit.darkened(0.12))
		draw_circle(hand, 6.0, outline)
		draw_circle(hand, 4.4, accent)
	if cuffed and not fallen:
		for side: float in [-1.0, 1.0]:
			draw_arc(Vector2(side * 7, -28), 5, 0, TAU, 18, outline, 4, true)
			draw_arc(Vector2(side * 7, -28), 5, 0, TAU, 18, Color("cbd9df"), 2, true)
		draw_line(Vector2(-3, -28), Vector2(3, -28), Color("a2b9c5"), 3, true)
	if pistol_drawn and not cuffed and not fallen and not seated and not carrying:
		# The barrel points along the avatar's local -y, between both hands.
		draw_rect(Rect2(-5.0, PISTOL_MUZZLE.y + 1.0, 10.0, 27.0), outline)
		draw_rect(Rect2(-3.0, PISTOL_MUZZLE.y + 4.0, 6.0, 20.0), Color("59646d"))
		draw_rect(Rect2(-4.0, PISTOL_MUZZLE.y, 8.0, 5.0), Color("9daab2"))
	if not fallen and not moving and pose == "tablet":
		var pad := Rect2(-10, -40, 20, 13)
		draw_rect(pad, Color("1c2630"))
		draw_rect(pad, outline, false, 2.0)
		draw_rect(pad.grow(-3), Color("4fb8c8").darkened(0.2 - 0.1 * sin(_time * 2.0)))
	if not fallen and not moving and pose == "coffee":
		draw_circle(Vector2(0, -34), 8.0, outline)
		draw_circle(Vector2(0, -34), 6.4, Color("e8ecef"))
		draw_circle(Vector2(0, -34), 4.2, Color("4a2c1a"))
		draw_arc(Vector2(8, -34), 3.5, -PI * 0.5, PI * 0.5, 8, outline, 2.0)
		for i in 4:
			var rise := fposmod(_time * 0.6 + i * 0.25, 1.0)
			var puff := Vector2(sin(_time * 2.0 + i * 1.7) * 3.0 + (i - 1.5) * 2.5, -42.0 - rise * 18.0)
			draw_circle(puff, 2.0 + rise * 2.5, Color(0.95, 0.97, 1.0, 0.8 * (1.0 - rise)))
	if not fallen and not moving and pose == "newspaper":
		draw_rect(Rect2(-20, -40, 40, 17), Color("eee7d2"))
		for line in 3:
			draw_line(Vector2(-16, -36 + line * 4), Vector2(16, -36 + line * 4),
					Color("59616a"), 1.0)
	if not fallen and not moving and pose == "waiting":
		# A small parcel held in front, both hands on it: someone waiting to hand it over.
		var parcel := Rect2(-11, -42, 22, 15)
		draw_rect(parcel, Color("b98b55"))
		draw_rect(parcel, outline, false, 2.0)
		draw_line(Vector2(0, -42), Vector2(0, -27), Color("e6d3a3"), 2.0)
	if not fallen and pose == "toolbox":
		draw_rect(Rect2(24, 5, 23, 19), Color("c45b32"))
		draw_rect(Rect2(30, 0, 11, 6), Color("d98b42"), false, 3.0)
		draw_line(Vector2(27, 11), Vector2(44, 11), Color("f0b34a"), 2.0, true)
	# Backpack, shoulders, helmet.
	_pill(Vector2(0, 12), Vector2(26, 18 + breath), outline, Color("495560"))
	draw_circle(Vector2(-7, 17), 3.0, Color("232a31"))
	draw_circle(Vector2(7, 17), 3.0, Color("232a31"))
	_pill(Vector2(0, 1), Vector2(40 + breath, 23), outline, suit)
	for side: float in [-1.0, 1.0]:
		draw_circle(Vector2(side * 15.0, 1), 6.0, accent)
		draw_circle(Vector2(side * 15.0, 1), 3.2, accent.lightened(0.2))
	var head := Vector2(0, -3) + _nod()
	draw_circle(head, 15.0, outline)
	draw_circle(head, 13.2, helmet_color.lightened(0.10))
	draw_circle(head + Vector2(1, 2), 9.0, helmet_color)
	draw_arc(head, 9.6, -PI * 0.85, -PI * 0.15, 20, Color("16313c"), 7.0, true)
	draw_arc(head, 11.0, -PI * 0.78, -PI * 0.52, 8, Color(0.75, 0.95, 1.0, 0.8), 2.0, true)
	draw_circle(Vector2(0, 16), 2.2, Color("39434b") if fallen else lamp)
	if seated and pose == "meal" and not fallen:
		var hand := _seated_hand(1.0)
		var tip := hand + Vector2(-3, -7)
		draw_line(hand + Vector2(2, 4), tip, outline, 4.0, true)
		draw_line(hand + Vector2(2, 4), tip, Color("e3e9ee"), 2.0, true)
		draw_circle(tip, 3.2, Color("e3e9ee"))
		if tray_food > 0.0:
			draw_circle(tip, 2.0, Color("c9702f"))
	if dead:
		draw_line(Vector2(-4.0, -7.0), Vector2(4.0, 1.0), Color("a9b5b8"), 1.5)
	if knocked_out:
		draw_set_transform(Vector2.ZERO)
		var orbit := _time * 2.6
		for index in 3:
			var angle := orbit + TAU * float(index) / 3.0
			var centre := Vector2(cos(angle) * 22.0, -37.0 + sin(angle) * 6.0)
			var radius := 4.0 + 1.2 * sin(_time * 4.0 + index)
			draw_line(centre + Vector2(-radius, 0), centre + Vector2(radius, 0), Color("f5d55f"), 2.0, true)
			draw_line(centre + Vector2(0, -radius), centre + Vector2(0, radius), Color("f5d55f"), 2.0, true)
	if not uniform_faction.is_empty():
		# Epaulettes and the emblem are drawn last so the helmet cannot hide them.
		draw_line(Vector2(-22.0, 0.0), Vector2(-15.0, 0.0), accent, 5.0)
		draw_line(Vector2(15.0, 0.0), Vector2(22.0, 0.0), accent, 5.0)
		_draw_emblem(Vector2(15.0, 14.0), outline)


	if holding_glass and not fallen:
		var hand := _glass_hand()
		draw_circle(hand, 10.0, Color("10202b"))
		draw_circle(hand, 8.0, Color("d1e4e9"))
		draw_circle(hand, 5.8, Color("e8ac36"))
		draw_arc(hand, 6.0, PI, TAU, 12, Color("fff1bd"), 2.0, true)


func _glass_hand() -> Vector2:
	if not seated:
		return Vector2(22, -9)
	var lift := (0.5 + 0.5 * sin(_time * 2.2)) if pose == "drink" else 0.0
	return Vector2(24, -39).lerp(Vector2(15, -20), lift)


func _draw_emblem(at: Vector2, outline: Color) -> void:
	draw_circle(at, 7.5, outline)
	match emblem:
		"chevron":
			draw_line(at + Vector2(-4.5, -2.0), at + Vector2(0.0, 3.0), badge, 2.5)
			draw_line(at + Vector2(0.0, 3.0), at + Vector2(4.5, -2.0), badge, 2.5)
		"crescent":
			draw_circle(at, 5.0, badge)
			draw_circle(at + Vector2(2.0, -1.0), 4.0, outline)
		"diamond":
			draw_colored_polygon(PackedVector2Array([at + Vector2(0, -5),
				at + Vector2(5, 0), at + Vector2(0, 5), at + Vector2(-5, 0)]), badge)
		"triangle":
			draw_colored_polygon(PackedVector2Array([at + Vector2(0, -5),
				at + Vector2(5, 4), at + Vector2(-5, 4)]), badge)
		"circle":
			draw_circle(at, 4.0, badge)
		"slash":
			draw_line(at + Vector2(-4.0, 4.0), at + Vector2(4.0, -4.0), badge, 3.0)
		_:
			draw_rect(Rect2(at + Vector2(-4.0, -2.0), Vector2(8.0, 4.0)), badge)


## The hand on `side` in the pose: working hands reach forward in turn, stretched arms rise, the
## tablet is held before the chest, one hand moves while talking.
func _posed_hand(side: float) -> Vector2:
	match pose:
		"busy":
			return Vector2(side * 12.0, -30.0 + sin(_time * 4.0 + side * 1.6) * 4.0)
		"stretch":
			var reach := 0.5 + 0.5 * sin(_time * 1.2)
			return Vector2(side * (24.0 + 6.0 * reach), -6.0 - 20.0 * reach)
		"tablet":
			return Vector2(side * 10.0, -32.0)
		"coffee":
			return Vector2(side * 8.0, -30.0)
		"drink":
			return _glass_hand() if side > 0.0 else Vector2(-17, -10)
		"drunk", "vomit":
			return Vector2(13.0, -22.0 + sin(_time * 3.0 + side) * 4.0) if side > 0.0 else Vector2(-17.0, -7.0)
		"newspaper":
			return Vector2(side * 16.0, -31.0)
		"meal":
			return Vector2(side * 10.0, -29.0 + sin(_time * 2.5) * 3.0)
		"toolbox":
			return Vector2(side * 22.0, 17.0 + sin(_time * 3.0) * 1.5)
		"waiting":
			return Vector2(side * 9.0, -30.0)
		"talk":
			if side > 0.0:
				return Vector2(20.0 + sin(_time * 3.1) * 4.0, -20.0 + sin(_time * 4.3) * 6.0)
	return Vector2(side * 22.0, -2.0)


func _seated_hand(side: float) -> Vector2:
	if holding_glass:
		return _glass_hand() if side > 0.0 else Vector2(-17, -10)
	if pose == "coffee":
		return Vector2(side * 8.0, -30.0)
	if pose == "newspaper":
		return Vector2(side * 16.0, -31.0)
	if pose == "meal":
		if side < 0.0:
			return meal_tray_offset + Vector2(-17, 7)
		# Reach into the dish, bring the spoon to the mouth, pause, then return.
		var cycle := fposmod(_time, 2.4) / 2.4
		var lift := smoothstep(0.15, 0.45, cycle) * (1.0 - smoothstep(0.65, 0.95, cycle))
		return (meal_tray_offset + Vector2(1, 7)).lerp(Vector2(7, -15), lift)
	return Vector2(side * 11.0, -27.0)


func _limb(a: Vector2, b: Vector2, width: float, outline: Color, colour: Color) -> void:
	draw_line(a, b, outline, width * 2.0)
	draw_line(a, b, colour, width * 2.0 - 3.5)
	draw_circle(a, width - 1.7, colour)


func _pill(at: Vector2, size: Vector2, outline: Color, colour: Color) -> void:
	var radius := int(size.y * 0.5)
	var key := [radius, colour, outline]
	var style: StyleBoxFlat = _pills.get(key)
	if style == null:
		style = StyleBoxFlat.new()
		style.bg_color = colour
		style.border_color = outline
		style.set_border_width_all(2)
		style.set_corner_radius_all(radius)
		_pills[key] = style
	draw_style_box(style, Rect2(at - size * 0.5, size))


## Rectangle in local pixels; seated trays follow the table anchor, carried trays the hands.
func meal_tray_rect() -> Rect2:
	var centre := meal_tray_offset if seated and pose == "meal" else Vector2(0, -32)
	return Rect2(centre - Vector2(19, 12), Vector2(38, 24))


func _draw_meal_tray(outline: Color) -> void:
	var tray := meal_tray_rect()
	var centre := tray.get_center()
	draw_rect(tray, Color("aab4bc"))
	draw_rect(tray, outline, false, 2.0)
	draw_circle(centre + Vector2(-7, 0), 8.0, Color("e8ecef"))
	draw_circle(centre + Vector2(9, -5), 4.5, Color("d6dde2"))
	draw_circle(centre + Vector2(9, 5), 4.5, Color("e8ecef"))
	if tray_food > 0.0:
		draw_circle(centre + Vector2(-7, 0), 5.8 * sqrt(tray_food), Color("c9702f"))
		draw_circle(centre + Vector2(9, 5), 3.8 * sqrt(tray_food), Color("8fb76a"))


func _rest_blanket() -> StyleBoxFlat:
	var blanket := StyleBoxFlat.new()
	blanket.bg_color = Color("42616b")
	blanket.set_corner_radius_all(8)
	return blanket
