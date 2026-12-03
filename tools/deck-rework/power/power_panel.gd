extends Control
## Throwaway mock-up: the electrical panel of the bridge. A screen in the manner of the MFDs shows
## the sources, the charge of the battery and the load of the bus as segmented bars; six breakers
## and the guarded switch of the emergency power stand beside it. Keys 1 to 6 or a click work the
## breakers, S or a click the emergency power; E leaves.

const Power := preload("res://power/power.gd")
const PanelButton := preload("res://panel_button.gd")

signal leave

const SIZE := Vector2(1600, 900)
const SCREEN := Rect2(70, 70, 640, 720)
const BREAKERS := Rect2(790, 70, 740, 430)
const SWITCH := Rect2(790, 540, 740, 250)
const BREAKER_STEP := 118.0
const GREEN := Color8(0, 255, 0)
const GREEN_DIM := Color8(0, 128, 0)
const AMBER := Color8(255, 176, 0)
const RED := Color8(255, 96, 96)
const GREY := Color8(224, 224, 224)
const FADED := Color8(95, 95, 95)
const LABEL := Color("c3ced8")
const HINT := Color("6c7985")

var power: Power
var _mono: SystemFont
var _fade := 1.0
var _time := 0.0


func _ready() -> void:
	size = SIZE
	mouse_filter = Control.MOUSE_FILTER_STOP
	_mono = SystemFont.new()
	_mono.font_names = PackedStringArray(["DejaVu Sans Mono", "Liberation Mono", "Noto Mono",
			"monospace"])
	var quit := PanelButton.make(self, "QUITTER LE TABLEAU", func() -> void: leave.emit())
	quit.position = Vector2(SWITCH.get_center().x - 120, 820)
	quit.size = Vector2(240, 40)


## Called each time the character comes to the panel.
func enter() -> void:
	_fade = 1.0


func _process(delta: float) -> void:
	if not is_visible_in_tree():
		return
	_time += delta
	_fade = move_toward(_fade, 0.0, delta * 2.6)
	queue_redraw()


func _unhandled_input(event: InputEvent) -> void:
	if not is_visible_in_tree() or not event is InputEventKey or not event.pressed or event.echo:
		return
	var key: int = event.physical_keycode
	if key >= KEY_1 and key <= KEY_6:
		power.toggle(Power.CIRCUITS[key - KEY_1][0])
	elif key >= KEY_KP_1 and key <= KEY_KP_6:
		power.toggle(Power.CIRCUITS[key - KEY_KP_1][0])
	elif key == KEY_S:
		power.set_emergency(not power.emergency)
	else:
		return
	get_viewport().set_input_as_handled()


func _gui_input(event: InputEvent) -> void:
	if not event is InputEventMouseButton or not event.pressed \
			or event.button_index != MOUSE_BUTTON_LEFT:
		return
	for i in Power.CIRCUITS.size():
		if _breaker(i).grow(10.0).has_point(event.position):
			power.toggle(Power.CIRCUITS[i][0])
	if _lever().grow(30.0).has_point(event.position):
		power.set_emergency(not power.emergency)


func _draw() -> void:
	draw_polygon(PackedVector2Array([Vector2.ZERO, Vector2(SIZE.x, 0), SIZE, Vector2(0, SIZE.y)]),
			PackedColorArray([Color("1c232b"), Color("1c232b"), Color("2b3540"),
			Color("2b3540")]))
	_housing(SCREEN.grow(22.0))
	draw_rect(SCREEN, Color.BLACK)
	_screen()
	_housing(BREAKERS)
	_breakers()
	_housing(SWITCH)
	_emergency()
	draw_string(ThemeDB.fallback_font, Vector2(BREAKERS.position.x, 810),
			"1 à 6 · DISJONCTEURS      S · SECOURS      E · QUITTER", HORIZONTAL_ALIGNMENT_LEFT,
			-1, 12, HINT)
	draw_rect(Rect2(Vector2.ZERO, SIZE), Color(0, 0, 0, _fade))


# ---------------------------------------------------------------- screen

func _screen() -> void:
	var o := SCREEN.position
	var w := SCREEN.size.x
	_text(o + Vector2(20, 32), "ÉNERGIE", 18, GREEN)
	var source := "GÉNÉRATRICE" if power.main_live() \
			else "BATTERIE" if power.on_battery() else "AUCUNE"
	_text(o + Vector2(w - 20, 32), "SOURCE : " + source, 16,
			GREEN if power.main_live() else AMBER if power.on_battery() else RED, true)
	draw_line(o + Vector2(16, 46), o + Vector2(w - 16, 46), GREEN_DIM, 1.0)
	# Generator: what it gives against what it may give.
	_text(o + Vector2(20, 82), "GÉNÉRATRICE", 15, GREY)
	var state: String = {"on": "EN SERVICE", "scram": "ARRÊT D'URGENCE",
			"restart": "REDÉMARRAGE"}[power.reactor]
	_text(o + Vector2(w - 20, 82), state, 15,
			GREEN if power.reactor == "on" else AMBER if power.reactor == "restart" else RED, true)
	var given := power.load_kw() if power.main_live() else 0.0
	_bar(Rect2(o + Vector2(20, 96), Vector2(w - 40, 26)), given / Power.GENERATOR_KW, -1.0,
			GREEN)
	_text(o + Vector2(20, 142), "%s / %s kW" % [_kw(given), _kw(Power.GENERATOR_KW)], 14,
			GREEN)
	# Battery: a tall bar with its figures beside it.
	_text(o + Vector2(20, 196), "BATTERIE DE SECOURS", 15, GREY)
	var share := power.charge_kwh / Power.BATTERY_KWH
	var colour := GREEN if share > 0.5 else AMBER if share > 0.2 else RED
	_bar(Rect2(o + Vector2(20, 212), Vector2(90, 280)), share, -1.0, colour, true)
	var x := o.x + 140
	_text(Vector2(x, o.y + 240), "CHARGE      %3d %%" % roundi(share * 100.0), 16, colour)
	_text(Vector2(x, o.y + 272), "ÉNERGIE  %s / %s kWh" % [_kw(power.charge_kwh),
			_kw(Power.BATTERY_KWH)], 15, GREEN)
	var flow := "EN CHARGE  +%s kW" % _kw(Power.RECHARGE_KW) if power.main_live() \
			and power.charge_kwh < Power.BATTERY_KWH else "DÉCHARGE  −%s kW" % _kw(
			power.load_kw()) if power.on_battery() else "AU REPOS"
	_text(Vector2(x, o.y + 304), "FLUX     " + flow, 15, GREEN)
	var hours := power.autonomy_h()
	_text(Vector2(x, o.y + 336), "AUTONOMIE " + ("—" if hours < 0.0 else "%d h %02d" % [
			int(hours), int(fmod(hours, 1.0) * 60.0)]), 15, GREEN if hours < 0.0 or hours > 2.0
			else AMBER)
	_text(Vector2(x, o.y + 384), "LIMITE DU SECOURS %s kW" % _kw(Power.EMERGENCY_KW), 13,
			GREEN_DIM)
	# Load of the bus against what the live source gives; on the battery, its limit is marked.
	_text(o + Vector2(20, 540), "CHARGE DU BUS", 15, GREY)
	var capacity := power.capacity_kw()
	var load := power.load_kw()
	var scale := Power.GENERATOR_KW if power.main_live() else Power.EMERGENCY_KW * 2.0
	var over := power.on_battery() and load > Power.EMERGENCY_KW
	_bar(Rect2(o + Vector2(20, 554), Vector2(w - 40, 26)), load / scale,
			Power.EMERGENCY_KW / scale if not power.main_live() else -1.0,
			RED if over else GREEN)
	_text(o + Vector2(20, 600), ("%s / %s kW" % [_kw(load), _kw(capacity)]) if capacity > 0.0
			else "HORS TENSION", 14, RED if over or capacity == 0.0 else GREEN)
	# Alerts, the most serious first.
	var y := o.y + 640
	var blink := fmod(_time, 1.0) < 0.6
	for alert: Array in power.alerts().slice(0, 3):
		var tint: Color = RED if alert[0] else AMBER
		_text(Vector2(o.x + 20, y), alert[1], 15, tint if blink or not alert[0] else tint.darkened(0.5))
		y += 24


## A bar of segments, filled to `share`; `limit` marks a share with a tick, below zero for none.
func _bar(area: Rect2, share: float, limit: float, colour: Color, upright := false) -> void:
	var count := 20
	var gap := 3.0
	share = clampf(share, 0.0, 1.0)
	var along := area.size.y if upright else area.size.x
	var cell := (along - gap * (count - 1)) / count
	for i in count:
		var lit := (i + 0.5) / count <= share
		var rect := Rect2(area.position + Vector2(0, area.size.y - (i + 1) * cell - i * gap),
				Vector2(area.size.x, cell)) if upright \
				else Rect2(area.position + Vector2(i * (cell + gap), 0), Vector2(cell, area.size.y))
		draw_rect(rect, colour if lit else Color(colour, 0.12))
	draw_rect(area.grow(4.0), GREEN_DIM, false, 1.0)
	for i in 5:
		var at := i / 4.0
		var tick := Vector2(area.end.x + 6, area.end.y - at * area.size.y) if upright \
				else Vector2(area.position.x + at * area.size.x, area.end.y + 6)
		draw_line(tick, tick + (Vector2(8, 0) if upright else Vector2(0, 6)), GREEN_DIM, 1.0)
	if limit >= 0.0:
		var x := area.position.x + limit * area.size.x
		draw_line(Vector2(x, area.position.y - 8), Vector2(x, area.end.y + 8), AMBER, 3.0)


# ---------------------------------------------------------------- breakers

func _breaker(i: int) -> Rect2:
	return Rect2(BREAKERS.position + Vector2(42 + i * BREAKER_STEP, 120), Vector2(56, 120))


func _breakers() -> void:
	var font := ThemeDB.fallback_font
	draw_string(font, BREAKERS.position + Vector2(0, 40), "DISJONCTEURS",
			HORIZONTAL_ALIGNMENT_CENTER, BREAKERS.size.x, 18, LABEL)
	var blink := fmod(_time, 0.5) < 0.25
	for i in Power.CIRCUITS.size():
		var circuit: Array = Power.CIRCUITS[i]
		var body := _breaker(i)
		var centre := body.get_center().x
		var closed: bool = power.closed[circuit[0]]
		# The lamp: lit while the circuit is fed, red on the shorted one.
		var lamp := Color("1a2026")
		if circuit[0] == "engine" and power.fault:
			lamp = RED if not power.arcing() or blink else Color("3a1414")
		elif power.powered(circuit[0]):
			lamp = Color("57e389")
		draw_circle(Vector2(centre, body.position.y - 34), 11.0, Color("05080a"))
		draw_circle(Vector2(centre, body.position.y - 34), 8.0, lamp)
		draw_string(font, Vector2(body.position.x - 30, body.position.y - 62), str(i + 1),
				HORIZONTAL_ALIGNMENT_CENTER, body.size.x + 60, 14, HINT)
		# The breaker: a dark body, its lever up when closed.
		var box := StyleBoxFlat.new()
		box.bg_color = Color("12171c")
		box.border_color = Color("5a6772")
		box.set_border_width_all(2)
		box.set_corner_radius_all(6)
		draw_style_box(box, body)
		var slot := Rect2(Vector2(centre - 6, body.position.y + 18), Vector2(12, body.size.y - 36))
		draw_rect(slot, Color("05080a"))
		var lever := Rect2(Vector2(centre - 20, body.position.y + (12 if closed
				else body.size.y - 50)), Vector2(40, 38))
		draw_rect(lever, Color("dfe4e8") if closed else Color("8a949c"))
		draw_rect(lever, Color("0b0f13"), false, 2.0)
		draw_string(font, lever.position + Vector2(0, 26), "I" if closed else "O",
				HORIZONTAL_ALIGNMENT_CENTER, lever.size.x, 16, Color("1a2229"))
		draw_multiline_string(font, Vector2(centre - 56, body.end.y + 30), circuit[1],
				HORIZONTAL_ALIGNMENT_CENTER, 112, 13, -1, LABEL)
		draw_string(font, Vector2(centre - 56, body.end.y + 80), "%s kW" % _kw(circuit[2]),
				HORIZONTAL_ALIGNMENT_CENTER, 112, 13, HINT)
		if circuit[3]:
			draw_string(font, Vector2(centre - 56, body.end.y + 100), "VITAL",
					HORIZONTAL_ALIGNMENT_CENTER, 112, 11, AMBER)


# ---------------------------------------------------------------- emergency power

func _lever() -> Rect2:
	return Rect2(SWITCH.position + Vector2(90, 70), Vector2(80, 140))


func _emergency() -> void:
	var font := ThemeDB.fallback_font
	draw_string(font, SWITCH.position + Vector2(0, 40), "ALIMENTATION DE SECOURS",
			HORIZONTAL_ALIGNMENT_CENTER, SWITCH.size.x, 18, LABEL)
	var lever := _lever()
	var on := power.emergency
	# A red guard frames the switch.
	var guard := StyleBoxFlat.new()
	guard.bg_color = Color("12171c")
	guard.border_color = Color("c0392b")
	guard.set_border_width_all(6)
	guard.set_corner_radius_all(8)
	draw_style_box(guard, lever.grow(16.0))
	draw_rect(Rect2(lever.get_center() - Vector2(8, 52), Vector2(16, 104)), Color("05080a"))
	var handle := Rect2(Vector2(lever.position.x + 6, lever.position.y + (4 if on else 84)),
			Vector2(lever.size.x - 12, 52))
	draw_rect(handle, Color("f2c14e") if on else Color("8a949c"))
	draw_rect(handle, Color("0b0f13"), false, 2.0)
	draw_string(font, handle.position + Vector2(0, 34), "I" if on else "O",
			HORIZONTAL_ALIGNMENT_CENTER, handle.size.x, 18, Color("1a2229"))
	var x := lever.end.x + 70
	var lamp := AMBER if power.on_battery() else Color("1a2026")
	draw_circle(Vector2(x + 12, lever.position.y + 20), 12.0, Color("05080a"))
	draw_circle(Vector2(x + 12, lever.position.y + 20), 9.0, lamp)
	var said := "SECOURS EN SERVICE" if power.on_battery() \
			else "EN ATTENTE : LA GÉNÉRATRICE ALIMENTE" if on and power.main_live() \
			else "BATTERIE VIDE" if on and power.charge_kwh <= 0.0 \
			else "DÉCLENCHÉ : SURCHARGE" if power.tripped else "HORS SERVICE"
	draw_string(font, Vector2(x + 36, lever.position.y + 26), said, HORIZONTAL_ALIGNMENT_LEFT,
			-1, 16, RED if power.tripped and not on else LABEL)
	draw_multiline_string(font, Vector2(x, lever.position.y + 72),
			"La batterie ne fournit que %s kW : ouvrir les circuits non vitaux avant de basculer."
			% _kw(Power.EMERGENCY_KW), HORIZONTAL_ALIGNMENT_LEFT, 380, 14, -1, HINT)
	draw_string(font, Vector2(x, lever.end.y), "S · BASCULER", HORIZONTAL_ALIGNMENT_LEFT, -1,
			14, HINT)


# ---------------------------------------------------------------- drawing

func _text(at: Vector2, content: String, font_size: int, colour: Color, right := false) -> void:
	var width := _mono.get_string_size(content, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	draw_string(_mono, at - Vector2(width if right else 0.0, 0.0), content,
			HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, colour)


## A figure in kW or kWh, with a decimal comma.
func _kw(value: float) -> String:
	return ("%.1f" % value).replace(".", ",")


func _housing(area: Rect2) -> void:
	var box := StyleBoxFlat.new()
	box.bg_color = Color("0e1318")
	box.border_color = Color("48545f")
	box.set_border_width_all(2)
	box.set_corner_radius_all(12)
	box.shadow_color = Color(0, 0, 0, 0.45)
	box.shadow_size = 14
	draw_style_box(box, area)
