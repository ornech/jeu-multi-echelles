extends Control
## One MFD of the pilot view (specs/noyau/vue-pilote.md, section 3.5), after the prototype
## (tools/deck/mfd/mfd_unit.gd): a screen, six keys on each side, its page keys below. What the
## screen shows is set by the pilot view; the side keys act on the page shown.

signal page_chosen(page: String)

const KEY := Vector2(52, 40)
const GAP := 5.0
const BAR := 26.0
const LINE := Color("#3f8f74")

## The pages of this MFD, in the order of their keys.
var pages: Array = []
## The page shown.
var page := ""
var screen := Control.new()
var keys: Array[Button] = []
var _actions: Dictionary = {}
var _bar := HBoxContainer.new()


func _init(page_names: Array, texts: RefCounted) -> void:
	pages = page_names
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	screen.clip_contents = true
	add_child(screen)
	var back := ColorRect.new()
	back.color = Color.BLACK
	back.mouse_filter = Control.MOUSE_FILTER_IGNORE
	screen.add_child(back)
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for slot in 12:
		var key := Button.new()
		key.add_theme_font_size_override("font_size", 10)
		key.clip_text = true
		key.focus_mode = Control.FOCUS_NONE
		key.pressed.connect(press.bind(slot))
		add_child(key)
		keys.append(key)
	_bar.alignment = BoxContainer.ALIGNMENT_CENTER
	_bar.add_theme_constant_override("separation", 6)
	add_child(_bar)
	for name: String in pages:
		var button := Button.new()
		button.text = texts.text("client.pilot.page." + name)
		button.focus_mode = Control.FOCUS_NONE
		button.toggle_mode = true
		button.set_meta("page", name)
		button.pressed.connect(func() -> void: page_chosen.emit(name))
		_bar.add_child(button)
	set_keys({})


## Puts the screen on `area`, its keys around it and its page keys below.
func place(area: Rect2) -> void:
	screen.position = area.position
	screen.size = area.size
	var step := area.size.y / 6.0
	for slot in 12:
		keys[slot].position = Vector2(
				area.position.x - GAP - KEY.x if slot < 6 else area.end.x + GAP,
				area.position.y + step * (slot % 6) + (step - KEY.y) * 0.5)
		keys[slot].size = KEY
	_bar.position = Vector2(area.position.x, area.end.y + 8.0)
	_bar.size = Vector2(area.size.x, BAR)


## Shows `content` on the screen, in place of what it showed, as the page `name`.
func show_page(name: String, content: Control) -> void:
	page = name
	for child in screen.get_children().slice(1):
		screen.remove_child(child)
		child.queue_free()
	screen.add_child(content)
	content.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for button: Node in _bar.get_children():
		(button as Button).set_pressed_no_signal(button.get_meta("page") == name)
	set_keys({})


## The side keys of the page: slot (0 to 5 on the left, 6 to 11 on the right) to
## [label, action]. A slot without entry is a blank key.
func set_keys(entries: Dictionary) -> void:
	_actions = entries
	for slot in 12:
		keys[slot].disabled = not entries.has(slot)
		keys[slot].text = entries[slot][0] if entries.has(slot) else ""


func press(slot: int) -> void:
	if _actions.has(slot):
		(_actions[slot][1] as Callable).call()
