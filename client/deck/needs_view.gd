extends Control

## What the player perceives of the hunger, tiredness and wounds of the character
## (specs/noyau/survie-du-personnage.md): darkened edges when exhausted and the dark of the
## sleep. The gauges are drawn by the band of the player.

const Texts := preload("res://scripts/texts.gd")

var hunger := ""
var tiredness := ""
var asleep := false
var rested := false
var wounded := false
var hp := -1
## What is left of each need, 0 to 100, as the server gives it.
var gauges: Dictionary = {}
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
	gauges = me.get("gauges", {})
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
