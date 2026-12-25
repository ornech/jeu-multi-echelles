extends RefCounted
## The keys of the cockpit, after the prototype (tools/deck/panel_button.gd).

## The one size of a key of the cockpit and of its characters, for a window 900 pixels high.
## Two lines of characters hold in it.
const KEY := Vector2(92, 50)
const FONT_SIZE := 16


static func make(parent: Control, label: String, action: Callable) -> Button:
	var button := Button.new()
	button.text = label
	button.focus_mode = Control.FOCUS_NONE
	button.add_theme_font_size_override("font_size", 12)
	style(button)
	button.pressed.connect(action)
	parent.add_child(button)
	return button


## Gives `button` the size every key of the cockpit has, `zoom` times.
static func fit(button: Button, zoom: float) -> void:
	button.clip_text = true
	button.add_theme_font_size_override("font_size", roundi(FONT_SIZE * zoom))
	button.size = KEY * zoom


## `lit` is true for a setting that is on or selected: its label glows. False for one that is off:
## its label is greyed, still easy to read. Null for a key that only acts, with nothing to be on or off.
static func style(button: Button, lit: Variant = null) -> void:
	var on: bool = lit == true
	var label := Color("c3ced8")
	if lit != null:
		label = Color("9dffd9") if on else Color("93a2ae")
	# The label keeps its light under the pointer and while pressed.
	for name: String in ["font_color", "font_hover_color", "font_pressed_color",
			"font_hover_pressed_color", "font_focus_color"]:
		button.add_theme_color_override(name, label)
	for state: String in ["normal", "hover", "pressed", "disabled"]:
		var box := StyleBoxFlat.new()
		box.bg_color = Color("1d252d")
		if state == "disabled":
			box.bg_color = Color("151b21")
		elif state != "normal":
			box.bg_color = Color("34505c")
		box.border_color = Color("4fd6aa") if on else Color("414d58")
		box.set_border_width_all(1)
		box.border_width_bottom = 3 if state != "pressed" else 1
		box.set_corner_radius_all(4)
		box.content_margin_left = 4
		box.content_margin_right = 4
		box.content_margin_top = 1
		box.content_margin_bottom = 1
		button.add_theme_stylebox_override(state, box)
