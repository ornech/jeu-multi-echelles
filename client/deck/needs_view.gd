extends Control

## What the player perceives of the hunger, tiredness and wounds of the character
## (specs/noyau/survie-du-personnage.md): discreet pictograms once a need is felt, darkened
## edges when exhausted, and the dark of the sleep. No figure is ever shown.

const ICON := 34.0
const MARGIN := 24.0
const FELT := Color(0.93, 0.76, 0.42, 0.85)
const PRESSING := Color(0.92, 0.38, 0.3, 0.95)

const Texts := preload("res://scripts/texts.gd")

var hunger := ""
var tiredness := ""
var asleep := false
var rested := false
var wounded := false
var hp := -1
var lying := false:
	set(value):
		if lying != value:
			lying = value
			queue_redraw()

var _texts: Texts
var _settings: Dictionary = {}


func configure(texts: Texts, settings: Dictionary) -> void:
	_texts = texts
	_settings = settings


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_preset(Control.PRESET_FULL_RECT)
	resized.connect(queue_redraw)


## Takes what the server says of the character; returns the notice of a need that has just
## worsened, or an empty text.
func ingest(me: Dictionary) -> String:
	var news := ""
	for need: String in ["hunger", "tiredness"]:
		var state := str(me.get(need, ""))
		if state != str(get(need)):
			if state == "critical" or (state == "uneasy" and str(get(need)).is_empty()):
				news = _texts.text("client.needs.%s.%s" % [need, state])
			set(need, state)
	asleep = bool(me.get("asleep", false))
	rested = bool(me.get("rested", false))
	wounded = bool(me.get("wounded", false))
	hp = int(me.get("hp", -1))
	queue_redraw()
	return news


## The share of the walking speed the character keeps.
func walk_factor() -> float:
	if hunger == "critical" or tiredness == "critical":
		return float(_settings.walk_critical)
	return 1.0


## The largest error of the aim, in radians.
func aim_spread() -> float:
	match tiredness:
		"uneasy":
			return deg_to_rad(float(_settings.aim_uneasy_deg))
		"critical":
			return deg_to_rad(float(_settings.aim_critical_deg))
	return 0.0


func aim_error() -> float:
	var spread := aim_spread()
	return randf_range(-spread, spread) if spread > 0.0 else 0.0


func _draw() -> void:
	if lying:
		draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.0, 0.0, float(_settings.dark)))
		var font := get_theme_default_font()
		draw_string(font, Vector2(0.0, size.y * 0.5), _texts.text("client.needs.sleeping"),
				HORIZONTAL_ALIGNMENT_CENTER, size.x, 22, Color(0.75, 0.8, 0.88, 0.8))
	elif tiredness == "critical":
		_draw_heavy_eyes()
	var at := Vector2(MARGIN + ICON * 0.5, size.y - MARGIN - ICON * 0.5)
	if not hunger.is_empty():
		_draw_bowl(at, _tint(hunger))
		at.x += ICON * 1.4
	if not tiredness.is_empty():
		_draw_moon(at, _tint(tiredness))
		at.x += ICON * 1.4
	if wounded:
		_draw_cross(at, FELT)


func _tint(need: String) -> Color:
	return PRESSING if need == "critical" else FELT


func _draw_heavy_eyes() -> void:
	var band := size.y * 0.22
	var dark := Color(0.0, 0.0, 0.0, 0.75)
	var clear := Color(0.0, 0.0, 0.0, 0.0)
	draw_polygon(PackedVector2Array([Vector2.ZERO, Vector2(size.x, 0.0),
			Vector2(size.x, band), Vector2(0.0, band)]),
			PackedColorArray([dark, dark, clear, clear]))
	draw_polygon(PackedVector2Array([Vector2(0.0, size.y - band),
			Vector2(size.x, size.y - band), size, Vector2(0.0, size.y)]),
			PackedColorArray([clear, clear, dark, dark]))


func _draw_bowl(at: Vector2, tint: Color) -> void:
	var bowl := PackedVector2Array()
	for step in 13:
		bowl.append(at + Vector2.from_angle(PI * step / 12.0) * ICON * 0.42)
	draw_colored_polygon(bowl, tint)
	for side: float in [-0.18, 0.18]:
		var foot := at + Vector2(side * ICON, -ICON * 0.12)
		draw_line(foot, foot - Vector2(0.0, ICON * 0.26), tint, 2.5, true)


func _draw_moon(at: Vector2, tint: Color) -> void:
	var moon := PackedVector2Array()
	for step in 17:
		moon.append(at + Vector2.from_angle(PI * 0.5 + PI * step / 16.0) * ICON * 0.42)
	for step in range(1, 16):
		var angle := -PI * 0.5 - PI * step / 16.0
		moon.append(at + Vector2(cos(angle) * 0.18, sin(angle) * 0.42) * ICON)
	draw_colored_polygon(moon, tint)


func _draw_cross(at: Vector2, tint: Color) -> void:
	var arm := Vector2(ICON * 0.7, ICON * 0.24)
	draw_rect(Rect2(at - arm * 0.5, arm), tint)
	draw_rect(Rect2(at - Vector2(arm.y, arm.x) * 0.5, Vector2(arm.y, arm.x)), tint)
