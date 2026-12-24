extends Control
## One MFD (specs/noyau/mfd-pilote.md, 3.2), after the prototype (tools/deck/mfd/mfd_unit.gd): the
## screen under its alert strip, six keys on each side, the page keys below and the key that enlarges it.

const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const AlertStrip := preload("res://pilot/mfd/alert_strip.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")
const KEY := Vector2(52, 44)
const GAP := 5.0
const BAR := 26.0
## The share of the height the alert strip takes above the page.
const STRIP := 0.085
## The room the page keys take at their usual size.
const WIDE_BAR := 620.0

signal page_chosen(page: String)
signal enlarge_asked

var screen := MfdScreen.new()
var strip: AlertStrip
var keys: Array[Button] = []
var _bar := HBoxContainer.new()


## `pages`: the page keys, in order.
func _init(pages: Array, texts: RefCounted) -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	screen.clip_contents = true
	screen.texts = texts
	add_child(screen)
	strip = AlertStrip.new(texts)
	strip.font = screen.font
	add_child(strip)
	for slot in 12:
		var key := PanelButton.make(self, "", press.bind(slot))
		key.add_theme_font_size_override("font_size", 11)
		keys.append(key)
	_bar.alignment = BoxContainer.ALIGNMENT_CENTER
	add_child(_bar)
	for name: String in pages:
		var button := PanelButton.make(_bar, texts.text("client.pilot.page." + name),
				func() -> void: page_chosen.emit(name))
		button.set_meta("page", name)
	PanelButton.make(_bar, texts.text("client.mfd.key.enlarge"),
			func() -> void: enlarge_asked.emit())


## Puts the screen on `area`, its keys around it and its page keys below, closer together when
## their usual size does not hold in `room`.
func place(area: Rect2, room: float, bar_gap := 8.0) -> void:
	strip.position = area.position
	strip.size = Vector2(area.size.x, roundf(area.size.y * STRIP))
	screen.position = area.position + Vector2(0.0, strip.size.y)
	screen.size = area.size - Vector2(0.0, strip.size.y)
	var key := Vector2(KEY.x, minf(KEY.y, area.size.y / 6.0 - 4.0))
	for slot in 12:
		var step := area.size.y / 6.0
		keys[slot].position = Vector2(
				area.position.x - GAP - key.x if slot < 6 else area.end.x + GAP,
				area.position.y + step * (slot % 6) + (step - key.y) * 0.5)
		keys[slot].size = key
	var tight := room < WIDE_BAR
	_bar.add_theme_constant_override("separation", 2 if tight else 6)
	for button: Button in _bar.get_children():
		button.add_theme_font_size_override("font_size", 10 if tight else 12)
		button.custom_minimum_size.x = 58.0 if button.has_meta("page") and not tight else 0.0
	_bar.size = Vector2(minf(room, WIDE_BAR), BAR)
	_bar.position = Vector2(area.get_center().x - _bar.size.x / 2.0, area.end.y + bar_gap)


func press(slot: int) -> void:
	screen.press(slot)
	refresh()


## Labels and lamps of the keys follow the page and what it is set to.
func refresh() -> void:
	var found: Dictionary = screen.keys()
	for slot in 12:
		keys[slot].disabled = not found.has(slot)
		keys[slot].text = found[slot][0] if found.has(slot) else ""
		PanelButton.style(keys[slot], found[slot][1] if found.has(slot) else null)
	for button: Node in _bar.get_children():
		if button.has_meta("page"):
			PanelButton.style(button, button.get_meta("page") == screen.page)
	screen.queue_redraw()
