extends RefCounted
## Throwaway mock-up: the keys of the ship's panels.


static func make(parent: Control, label: String, action: Callable) -> Button:
	var button := Button.new()
	button.text = label
	button.focus_mode = Control.FOCUS_NONE
	button.add_theme_font_size_override("font_size", 12)
	style(button, false)
	button.pressed.connect(action)
	parent.add_child(button)
	return button


## A lit key shows what is selected.
static func style(button: Button, lit: bool) -> void:
	button.add_theme_color_override("font_color", Color("8ff6d0") if lit else Color("c3ced8"))
	for state: String in ["normal", "hover", "pressed", "disabled"]:
		var box := StyleBoxFlat.new()
		box.bg_color = Color("1d252d")
		if state == "disabled":
			box.bg_color = Color("151b21")
		elif state != "normal":
			box.bg_color = Color("34505c")
		box.border_color = Color("4fd6aa") if lit else Color("414d58")
		box.set_border_width_all(1)
		box.border_width_bottom = 3 if state != "pressed" else 1
		box.set_corner_radius_all(4)
		box.content_margin_left = 4
		box.content_margin_right = 4
		box.content_margin_top = 1
		box.content_margin_bottom = 1
		button.add_theme_stylebox_override(state, box)
