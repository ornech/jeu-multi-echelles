extends Control
## Client-only station test space: a distinct colour and layout for the dockside cargo walk.

signal closed
signal cargo_requested

const SPEED := 260.0
const TERMINAL := Rect2(760, 300, 150, 90)
const LIMIT := Rect2(70, 95, 1050, 620)

var texts: RefCounted
var position_m := Vector2(220, 420)
var avatar := ColorRect.new()
var prompt := Label.new()
var title := Label.new()


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	z_index = 5
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	avatar.color = Color("#d5e7ee")
	avatar.size = Vector2(18, 18)
	add_child(avatar)
	title.text = texts.text("client.station.title")
	title.position = Vector2(64, 34)
	title.add_theme_font_size_override("font_size", 24)
	add_child(title)
	prompt.position = Vector2(64, 760)
	prompt.add_theme_color_override("font_color", Color("#69e4d1"))
	add_child(prompt)
	hide()


func _process(delta: float) -> void:
	if not visible:
		return
	var heading := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	position_m += heading * SPEED * delta
	position_m.x = clampf(position_m.x, LIMIT.position.x, LIMIT.end.x)
	position_m.y = clampf(position_m.y, LIMIT.position.y, LIMIT.end.y)
	avatar.position = position_m
	prompt.text = texts.text("client.station.use_terminal") if TERMINAL.grow(20).has_point(position_m) \
			else texts.text("client.station.close")
	queue_redraw()


func _unhandled_input(event: InputEvent) -> void:
	if not visible or not event.pressed or event.echo:
		return
	if event is InputEventKey and event.physical_keycode == KEY_ESCAPE:
		closed.emit()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.physical_keycode == KEY_E \
			and TERMINAL.grow(20).has_point(position_m):
		cargo_requested.emit()
		get_viewport().set_input_as_handled()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("#101b25"))
	draw_rect(Rect2(54, 80, 1080, 660), Color("#273f4a"))
	draw_rect(Rect2(80, 120, 420, 220), Color("#385c61"))
	draw_rect(Rect2(80, 390, 420, 300), Color("#314b58"))
	draw_rect(Rect2(530, 120, 580, 570), Color("#1c303d"))
	draw_rect(Rect2(560, 150, 520, 70), Color("#213d4a"))
	draw_rect(Rect2(560, 250, 170, 390), Color("#304b55"))
	draw_rect(TERMINAL, Color("#b87945"))
	draw_rect(TERMINAL, Color("#f0c77c"), false, 3.0)
	draw_string(ThemeDB.fallback_font, TERMINAL.position + Vector2(18, 52),
			texts.text("client.station.terminal"), HORIZONTAL_ALIGNMENT_LEFT, -1, 18,
			Color("#fff0c8"))
	for x in range(610, 1060, 90):
		draw_line(Vector2(x, 270), Vector2(x, 620), Color("#416875"), 2.0)
	for y in range(300, 650, 70):
		draw_line(Vector2(580, y), Vector2(1060, y), Color("#416875"), 2.0)
