extends Control
## Throwaway trial: the display, the buttons of its pages under it, and those of
## the trial on both sides.

const FlightData := preload("res://scripts/flight_data.gd")
const MfdScreen := preload("res://scripts/mfd_screen.gd")
## World seconds by real second.
const SPEEDS := [1, 10, 60, 600]
const PAGE_KEYS := [KEY_F1, KEY_F2, KEY_F3, KEY_F4]

var data := FlightData.new()
var screen := MfdScreen.new()
var playing := false
var speed_at := 2
var play_button: Button
var speed_button: Button
## Page -> its button.
var page_buttons := {}


func _ready() -> void:
	var root := ProjectSettings.globalize_path("res://")
	screen.message = data.load_files(
			root.path_join("../../data/astronomy/map_history.json").simplify_path(),
			root.path_join("../../data/astronomy/map_export.json").simplify_path())
	screen.data = data

	var row := HBoxContainer.new()
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(row)
	var left := _bezel(row)
	var middle := VBoxContainer.new()
	middle.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(middle)
	screen.size_flags_vertical = Control.SIZE_EXPAND_FILL
	middle.add_child(screen)
	var under := HBoxContainer.new()
	under.alignment = BoxContainer.ALIGNMENT_CENTER
	under.add_theme_constant_override("separation", 24)
	middle.add_child(under)
	var right := _bezel(row)
	if not screen.message.is_empty():
		return

	var at := 0
	for page in MfdScreen.PAGES:
		var button := _button(under, "%s\n[F%d]" % [page, at + 1], PAGE_KEYS[at],
				_show_page.bind(page))
		button.custom_minimum_size.x = 100
		button.toggle_mode = true
		# Only the page shown stays lit, also after its key.
		button.shortcut_feedback = false
		page_buttons[page] = button
		at += 1
	_button(left, "< VOL\n[←]", KEY_LEFT, _step_flight.bind(-1))
	_button(left, "VOL >\n[→]", KEY_RIGHT, _step_flight.bind(1))
	_button(left, "DEB\n[D]", KEY_D, _step_flight.bind(0))
	play_button = _button(right, "", KEY_SPACE, func() -> void: playing = not playing)
	speed_button = _button(right, "", KEY_S, func() -> void:
		speed_at = (speed_at + 1) % SPEEDS.size())
	_button(right, "RÉEL\n[R]", KEY_R, func() -> void: screen.reveal = not screen.reveal)
	_button(right, "VUE\n[V]", KEY_V, screen.next_view)
	_button(right, "POLICE\n[F]", KEY_F, screen.next_font)
	screen.vessel = data.vessels[0]
	screen.time_ms = screen.vessel.vols[0].depart_ms
	_show_page("NAV")


func _process(delta: float) -> void:
	if play_button == null:
		return
	if playing:
		screen.time_ms = minf(screen.time_ms + delta * 1000.0 * SPEEDS[speed_at], data.end_ms)
		screen.queue_redraw()
	play_button.text = "%s\n[espace]" % ("PAUSE" if playing else "LECT.")
	speed_button.text = "x%d\n[S]" % SPEEDS[speed_at]


func _bezel(row: HBoxContainer) -> VBoxContainer:
	var column := VBoxContainer.new()
	column.custom_minimum_size.x = 90
	column.alignment = BoxContainer.ALIGNMENT_CENTER
	column.add_theme_constant_override("separation", 24)
	row.add_child(column)
	return column


func _button(box: BoxContainer, label: String, key: Key, action: Callable) -> Button:
	var button := Button.new()
	button.text = label
	button.custom_minimum_size.y = 56
	button.focus_mode = Control.FOCUS_NONE
	var shortcut := Shortcut.new()
	var event := InputEventKey.new()
	event.keycode = key
	shortcut.events = [event]
	button.shortcut = shortcut
	button.pressed.connect(func() -> void:
		action.call()
		screen.queue_redraw())
	box.add_child(button)
	return button


func _show_page(page: String) -> void:
	screen.page = page
	for each in page_buttons:
		page_buttons[each].set_pressed_no_signal(each == page)
	screen.queue_redraw()


## Goes to the departure of the flight before (-1), after (1) or shown (0).
func _step_flight(by: int) -> void:
	var flights: Array = screen.vessel.vols
	var index := clampi(FlightData.flight_index(screen.vessel, int(screen.time_ms)) + by,
			0, flights.size() - 1)
	screen.time_ms = flights[index].depart_ms
	screen.board.reset()
