extends Control

## The thin band at the bottom of the view aboard: the face of the character, the gauges of its
## health, food and sleep, its money and the keys that serve now.

const ActionIcons := preload("res://deck/action_icons.gd")
const KeyCap := preload("res://deck/key_cap.gd")
const Texts := preload("res://scripts/texts.gd")

const HEIGHT := 62.0
const MARGIN := 10.0
const PAD := 12.0
const PORTRAIT := 46.0
const FONT_SIZE := 13
const ICON := 17.0
const BAR := Vector2(62.0, 8.0)
const GAP := 18.0
const TINT := Color("c8d2dd")
const FINE := Color(0.42, 0.78, 0.62)
const FELT := Color(0.93, 0.76, 0.42)
const PRESSING := Color(0.92, 0.38, 0.3)
## The gauges in the order shown, each with the need whose state gives its colour.
const GAUGES := {"health": "", "satiety": "hunger", "vigour": "tiredness"}

var suit := Color.DIM_GRAY:
	set(value):
		if suit != value:
			suit = value
			queue_redraw()
var accent := Color.GRAY:
	set(value):
		if accent != value:
			accent = value
			queue_redraw()
## The keys that serve now: `{key, label}`, in the order shown.
var keys: Array[Dictionary] = []:
	set(value):
		if keys != value:
			keys = value
			queue_redraw()
var balance := "":
	set(value):
		if balance != value:
			balance = value
			queue_redraw()
## The gauges the server gives, 0 to 100 by name; one it does not give is not shown.
var gauges: Dictionary = {}

var _tints: Dictionary = {}
var _texts: Texts


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_preset(Control.PRESET_FULL_RECT)
	resized.connect(queue_redraw)


func configure(texts: Texts) -> void:
	_texts = texts


## Shows `values`, coloured by what the character feels: `needs` gives the state of each need.
func show_gauges(values: Dictionary, needs: Dictionary, wounded: bool) -> void:
	gauges = values
	for gauge: String in GAUGES:
		var need := str(needs.get(GAUGES[gauge], ""))
		var tint := FINE if need.is_empty() else (PRESSING if need == "critical" else FELT)
		if gauge == "health" and wounded:
			tint = PRESSING if float(values.get(gauge, 100)) < 35.0 else FELT
		_tints[gauge] = tint
	queue_redraw()


## The part of the view the band covers.
func covered() -> Rect2:
	var wide := minf(maxf(_gauges_width(), _second_row_width()) + PORTRAIT + PAD * 3.0, size.x)
	return Rect2((size.x - wide) * 0.5, size.y - MARGIN - HEIGHT, wide, HEIGHT)


func _gauges_width() -> float:
	var wide := 0.0
	for gauge: String in GAUGES:
		if gauges.has(gauge):
			wide += _gauge_width(gauge) + GAP
	return maxf(wide - GAP, 0.0)


func _gauge_width(gauge: String) -> float:
	return ICON + 5.0 + _wide(_name(gauge)) + 7.0 + BAR.x


func _second_row_width() -> float:
	var wide := 0.0 if balance.is_empty() else _wide(balance) + GAP
	for entry in keys:
		wide += KeyCap.width(ThemeDB.fallback_font, FONT_SIZE, entry.key, entry.label) + GAP
	return wide - GAP


func _name(gauge: String) -> String:
	return _texts.text("client.band." + gauge)


func _wide(text: String) -> float:
	return ThemeDB.fallback_font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_SIZE).x


func _draw() -> void:
	var box := covered()
	draw_rect(box, Color(0.02, 0.05, 0.08, 0.82))
	draw_line(box.position, Vector2(box.end.x, box.position.y), Color(0.35, 0.6, 0.68, 0.7), 1.5)
	_draw_portrait(Rect2(box.position + Vector2(PAD, (HEIGHT - PORTRAIT) * 0.5),
			Vector2.ONE * PORTRAIT))
	var font := ThemeDB.fallback_font
	var left := box.position.x + PAD * 2.0 + PORTRAIT
	var at := Vector2(left, box.position.y + 19.0)
	for gauge: String in GAUGES:
		if gauges.has(gauge):
			_draw_gauge(gauge, at)
			at.x += _gauge_width(gauge) + GAP
	at = Vector2(left, box.position.y + 44.0)
	if not balance.is_empty():
		draw_string(font, at + Vector2(0.0, FONT_SIZE * 0.36), balance, HORIZONTAL_ALIGNMENT_LEFT, -1,
				FONT_SIZE, Color("f0d890"))
		at.x += _wide(balance) + GAP
	for entry in keys:
		KeyCap.paint(self, at, font, FONT_SIZE, entry.key, entry.label, TINT)
		at.x += KeyCap.width(font, FONT_SIZE, entry.key, entry.label) + GAP


func _draw_gauge(gauge: String, at: Vector2) -> void:
	var tint: Color = _tints.get(gauge, FINE)
	var icon := at + Vector2(ICON * 0.5, 0.0)
	match gauge:
		"health":
			ActionIcons.cross(self, icon, ICON, tint)
		"satiety":
			ActionIcons.bowl(self, icon, ICON, tint)
		"vigour":
			ActionIcons.moon(self, icon, ICON, tint)
	at.x += ICON + 5.0
	draw_string(ThemeDB.fallback_font, at + Vector2(0.0, FONT_SIZE * 0.36), _name(gauge),
			HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_SIZE, TINT)
	at.x += _wide(_name(gauge)) + 7.0
	var bar := Rect2(at - Vector2(0.0, BAR.y * 0.5), BAR)
	draw_rect(bar, Color(0.12, 0.17, 0.21))
	bar.size.x *= clampf(float(gauges[gauge]) / 100.0, 0.0, 1.0)
	draw_rect(bar, tint)


func _draw_portrait(box: Rect2) -> void:
	draw_rect(box, Color(0.1, 0.16, 0.2))
	var mid := box.get_center()
	var u := box.size.x * 0.5
	var bust := PackedVector2Array([Vector2(box.position.x + u * 0.15, box.end.y),
			mid + Vector2(-0.7, 0.55) * u, mid + Vector2(-0.3, 0.3) * u, mid + Vector2(0.3, 0.3) * u,
			mid + Vector2(0.7, 0.55) * u, Vector2(box.end.x - u * 0.15, box.end.y)])
	draw_colored_polygon(bust, suit)
	draw_line(mid + Vector2(-0.3, 0.36) * u, mid + Vector2(0, 0.62) * u, accent, 2.5, true)
	draw_line(mid + Vector2(0.3, 0.36) * u, mid + Vector2(0, 0.62) * u, accent, 2.5, true)
	draw_circle(mid + Vector2(0, -0.15) * u, u * 0.44, Color("d9b08c"))
	draw_circle(mid + Vector2(0, -0.15) * u, u * 0.46, Color("3a2c24"), false, 2.0, true)
	var hair := PackedVector2Array()
	for step in 13:
		hair.append(mid + Vector2(0, -0.15) * u + Vector2.from_angle(PI + PI * step / 12.0) * u * 0.48)
	hair.append(mid + Vector2(0.2, -0.32) * u)
	draw_colored_polygon(hair, Color("3a2c24"))
	draw_rect(box, Color(0.35, 0.6, 0.68, 0.7), false, 1.0)
