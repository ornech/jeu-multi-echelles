extends Control
## Throwaway mock-up: one display with six keys on each side and, where asked, its page keys.

const MfdScreen := preload("res://mfd/mfd_screen.gd")
const PanelButton := preload("res://panel_button.gd")
const KEY := Vector2(52, 44)
const GAP := 5.0

signal key_pressed
signal enlarge_asked

var screen := MfdScreen.new()
var _keys: Array[Button] = []
var _bar: HBoxContainer


func _init(with_pages := true) -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	screen.clip_contents = true
	add_child(screen)
	for slot in 12:
		var key := PanelButton.make(self, "", press.bind(slot))
		key.add_theme_font_size_override("font_size", 11)
		_keys.append(key)
	if not with_pages:
		return
	_bar = HBoxContainer.new()
	_bar.add_theme_constant_override("separation", 6)
	_bar.alignment = BoxContainer.ALIGNMENT_CENTER
	add_child(_bar)
	for page: String in MfdScreen.PAGES:
		var button := PanelButton.make(_bar, page, func() -> void:
			screen.page = page
			key_pressed.emit())
		button.custom_minimum_size.x = 66
		button.set_meta("page", page)
	PanelButton.make(_bar, "AGRANDIR", func() -> void: enlarge_asked.emit())


## Puts the screen on `area`, its keys around it.
func place(area: Rect2, bar_gap := 8.0) -> void:
	screen.position = area.position
	screen.size = area.size
	for slot in 12:
		var step := area.size.y / 6.0
		_keys[slot].position = Vector2(
				area.position.x - GAP - KEY.x if slot < 6 else area.end.x + GAP,
				area.position.y + step * (slot % 6) + (step - KEY.y) * 0.5)
		_keys[slot].size = KEY
	if _bar != null:
		_bar.position = Vector2(area.position.x, area.end.y + bar_gap)
		_bar.size = Vector2(area.size.x, 26)


func press(slot: int) -> void:
	screen.press(slot)
	key_pressed.emit()


## Labels and lamps of the keys follow the page and what it is set to.
func refresh() -> void:
	var found: Dictionary = screen.keys() if screen.message.is_empty() else {}
	for slot in 12:
		_keys[slot].disabled = not found.has(slot)
		_keys[slot].text = found[slot][0] if found.has(slot) else ""
		PanelButton.style(_keys[slot], found[slot][1] if found.has(slot) else null)
	if _bar != null:
		for button: Node in _bar.get_children():
			if button.has_meta("page"):
				PanelButton.style(button, button.get_meta("page") == screen.page)
	screen.queue_redraw()
