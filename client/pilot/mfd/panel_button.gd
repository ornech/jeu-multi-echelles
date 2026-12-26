extends RefCounted
## The keys of the cockpit, after the prototype (tools/deck/panel_button.gd).

## The one size of a key of the cockpit and of its characters, for a window 900 pixels high.
## Two lines of characters hold in it.
const KEY := Vector2(92, 50)
const FONT_SIZE := 16
## The image of a key, stretched between its margins.
const CAP := Vector2i(48, 50)
const MARGIN := 12
const ROUND := 6.0
const WELL := Color("050607")
const LIT := Color("5fe0b0")
const LIT_LABEL := Color("a9ffdf")

static var _caps: Dictionary[String, Texture2D] = {}
## The box of each state of a key, shared by all the keys: giving a key new boxes makes it lay itself
## out again.
static var _boxes: Dictionary[String, StyleBoxTexture] = {}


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
	if button.has_meta("lit") and button.get_meta("lit") == str(lit):
		return
	button.set_meta("lit", str(lit))
	var on: bool = lit == true
	var label := Color("d3d6ce")
	if lit != null:
		label = LIT_LABEL if on else Color("98a5a9")
	# The label keeps its light under the pointer and while pressed.
	for name: String in ["font_color", "font_hover_color", "font_pressed_color",
			"font_hover_pressed_color", "font_focus_color"]:
		button.add_theme_color_override(name, label)
	for state: String in ["normal", "hover", "pressed", "disabled"]:
		button.add_theme_stylebox_override(state, _box(state, on))


static func _box(state: String, on: bool) -> StyleBoxTexture:
	var name := "%s%s" % [state, on]
	if not _boxes.has(name):
		var box := StyleBoxTexture.new()
		box.texture = _cap(state, on)
		box.set_texture_margin_all(MARGIN)
		box.content_margin_left = 4
		box.content_margin_right = 4
		box.content_margin_top = 1
		box.content_margin_bottom = 4 if state != "pressed" else 1
		_boxes[name] = box
	return _boxes[name]


## A key: a hollow cap of worn plastic, lit from above, in its dark well; a lamp along its foot when it
## is on.
static func _cap(state: String, on: bool) -> Texture2D:
	var name := "%s%s" % [state, on]
	if _caps.has(name):
		return _caps[name]
	var face: Color = {"normal": Color("2b3135"), "hover": Color("3d474d"),
			"pressed": Color("20262a"), "disabled": Color("1a1e21")}[state]
	var image := Image.create_empty(CAP.x, CAP.y, false, Image.FORMAT_RGBA8)
	var middle := Vector2(CAP) / 2.0
	for y in CAP.y:
		for x in CAP.x:
			var from_middle := (Vector2(x, y) + Vector2(0.5, 0.5) - middle).abs()
			# How far inside the rounded outline, in pixels.
			var out := from_middle - middle + Vector2.ONE * ROUND
			var inside := ROUND - out.max(Vector2.ZERO).length() - minf(maxf(out.x, out.y), 0.0)
			var colour := WELL
			if inside > 2.0:
				var down := float(y) / CAP.y
				colour = face.lightened(0.10 * (1.0 - down)).darkened(0.22 * down)
				if inside < 3.5:
					colour = face.lightened(0.34 if y < middle.y else 0.03) if state != "pressed" \
							else face.darkened(0.4)
				if on and CAP.y - y > 5 and CAP.y - y <= 8 and from_middle.x < middle.x - 9.0:
					colour = LIT
			colour.a = clampf(inside, 0.0, 1.0)
			image.set_pixel(x, y, colour)
	_caps[name] = ImageTexture.create_from_image(image)
	return _caps[name]
