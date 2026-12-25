extends Control
## One MFD (specs/noyau/mfd-pilote.md, 3.2): the screen under its alert strip. The keys above and
## below choose the page, those on the sides what the page shows and its settings. Every key has the
## same size and the same characters.

const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const AlertStrip := preload("res://pilot/mfd/alert_strip.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")
const GAP := 6.0
## The height of the alert strip above the page, in shares of the side of the screen.
const STRIP := AlertStrip.HEIGHT / MfdScreen.SIDE

signal page_chosen(page: String)

var screen := MfdScreen.new()
var strip: AlertStrip
## The side keys: six on the left, then six on the right.
var keys: Array[Button] = []
## The page keys, those above the screen then those below.
var page_keys: Array[Button] = []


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
		keys.append(PanelButton.make(self, "", press.bind(slot)))
	for name: String in pages:
		var button := PanelButton.make(self, texts.text("client.pilot.page." + name),
				func() -> void: page_chosen.emit(name))
		button.set_meta("page", name)
		page_keys.append(button)


## Puts the screen as large as `room` allows once its keys are around it, `zoom` times their size.
func place(room: Rect2, zoom: float) -> void:
	var key := PanelButton.KEY * zoom
	var side := floorf(maxf(minf(room.size.x - 2.0 * (key.x + GAP),
			(room.size.y - 2.0 * (key.y + GAP)) / (1.0 + STRIP)), 40.0))
	var strip_height := roundf(side * STRIP)
	var left := roundf(room.get_center().x - side / 2.0)
	var top := roundf(room.get_center().y - (side + strip_height) / 2.0)
	strip.position = Vector2(left, top)
	strip.size = Vector2(side, strip_height)
	screen.position = Vector2(left, top + strip_height)
	screen.size = Vector2(side, side)
	var step := side / 6.0
	for slot in 12:
		PanelButton.fit(keys[slot], zoom)
		keys[slot].position = Vector2(left - GAP - key.x if slot < 6 else left + side + GAP,
				screen.position.y + step * (slot % 6) + (step - key.y) * 0.5)
	var row := ceili(page_keys.size() / 2.0)
	for at in page_keys.size():
		PanelButton.fit(page_keys[at], zoom)
		page_keys[at].position = Vector2(left + side / row * (at % row + 0.5) - key.x / 2.0,
				top - GAP - key.y if at < row else screen.position.y + side + GAP)


func press(slot: int) -> void:
	screen.press(slot)
	refresh()


## Labels and lamps of the keys follow the page and what it is set to; a key without use is hidden.
func refresh() -> void:
	var found: Dictionary = screen.keys()
	for slot in 12:
		keys[slot].visible = found.has(slot)
		if found.has(slot):
			keys[slot].text = found[slot][0]
			PanelButton.style(keys[slot], found[slot][1])
	for button in page_keys:
		PanelButton.style(button, button.get_meta("page") == screen.page)
	screen.queue_redraw()
