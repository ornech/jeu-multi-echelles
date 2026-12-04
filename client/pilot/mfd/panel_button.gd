extends RefCounted
## The keys of the MFDs, after the prototype (tools/deck/panel_button.gd).


static func make(parent: Control, label: String, action: Callable) -> Button:
	var button := Button.new()
	button.text = label
	button.focus_mode = Control.FOCUS_NONE
	button.add_theme_font_size_override("font_size", 12)
	style(button)
	button.pressed.connect(action)
	parent.add_child(button)
	return button


## `lit` is true for a setting that is on or selected: its label glows. False for one that is off:
## its label is dark. Null for a key that only acts, with nothing to be on or off.
static func style(button: Button, lit: Variant = null) -> void:
	var on: bool = lit == true
	var label := Color("c3ced8")
	if lit != null:
		label = Color("9dffd9") if on else Color("55626d")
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
