extends SceneTree

const Aboard := preload("res://deck/aboard_view.gd")

class SilentShot extends "res://deck/shot_sound.gd":
	func play_shot() -> void:
		pass

	func play_impact(_kind: int, _distance: float) -> void:
		pass

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func key(code: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.physical_keycode = code
	event.pressed = true
	root.push_input(event)
	event = event.duplicate()
	event.pressed = false
	root.push_input(event)


## A real mouse event, through the window: what the player's mouse sends.
func mouse(code: MouseButton, at: Vector2) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = code
		event.pressed = pressed
		event.position = at
		event.global_position = at
		root.push_input(event)


func point_at(at: Vector2, moved := Vector2(100.0, 0.0)) -> void:
	var event := InputEventMouseMotion.new()
	event.position = at
	event.global_position = at
	event.relative = moved
	root.push_input(event)


## The radial menu follows the mouse in the running game, whatever holds the focus.
func check_radial_mouse(app: Node, aboard: Node, button: Button) -> void:
	button.grab_focus()
	var centre := Vector2(root.size) * 0.5
	mouse(MOUSE_BUTTON_LEFT, centre)
	check(aboard._radial_open, "a left click opens the radial menu")
	var used: Array = []
	var note := func(id: String, _screen: String, _index: int, _page: String,
			_subject: String) -> void: used.append(id)
	aboard.interaction_used.connect(note)
	point_at(aboard._radial_centre() + Vector2(0.0, -80.0))
	check(aboard._radial_pick == 0, "the mouse points the first sector")
	mouse(MOUSE_BUTTON_LEFT, aboard._radial_centre() + Vector2(0.0, -80.0))
	check(not aboard._radial_open and used.size() == 1, "a left click runs the pointed action")
	mouse(MOUSE_BUTTON_LEFT, centre)
	mouse(MOUSE_BUTTON_RIGHT, centre)
	check(not aboard._radial_open, "a right click closes the radial menu")
	mouse(MOUSE_BUTTON_WHEEL_DOWN, centre)
	check(aboard._radial_open and aboard._radial_pick == 0,
			"the wheel opens the radial menu on the proposed action")
	mouse(MOUSE_BUTTON_WHEEL_DOWN, centre)
	var count: int = aboard._radial_actions.size()
	check(aboard._radial_pick == 1 % count, "the wheel points the next action")
	mouse(MOUSE_BUTTON_WHEEL_UP, centre)
	point_at(centre + Vector2(3.0, 0.0), Vector2(3.0, 0.0))
	check(aboard._radial_pick == 0, "a shake of the mouse keeps the action the wheel points")
	used.clear()
	mouse(MOUSE_BUTTON_MIDDLE, centre)
	check(not aboard._radial_open and used.size() == 1, "a click of the wheel runs the pointed action")
	var overlay := Control.new()
	app.add_child(overlay)
	app.port_information = overlay
	app._sync_game_controls()
	mouse(MOUSE_BUTTON_LEFT, centre)
	check(not aboard._radial_open, "no radial menu under a covering view")
	app._close_port_information()
	app._sync_game_controls()
	aboard.interaction_used.disconnect(note)


## Sitting in a pilot seat opens the cockpit, and the seated pilot can come back to it, even with
## the console broken. Any other seat stays a plain seat.
func check_pilot_seats(aboard: Node) -> void:
	var seats: Array = aboard.plan.props.filter(func(prop: Dictionary) -> bool:
		return prop.kind == "pilot_seat")
	check(seats.size() == 2, "the Polo has two pilot seats")
	var room: String = aboard.shown_room
	var place: Vector2 = aboard.position_m
	var screens: Array = []
	var note := func(_id: String, screen: String, _index: int, _page: String,
			_subject: String) -> void: screens.append(screen)
	aboard.interaction_used.connect(note)
	for seat: Dictionary in seats:
		screens.clear()
		aboard.shown_room = str(seat.piece)
		aboard.position_m = seat.rect.get_center()
		key(KEY_E)
		check(aboard.sitting and screens == ["pilot"], "sitting in a pilot seat opens the cockpit")
		var offered: Array = aboard.actions_near()
		check(offered.map(func(action: Dictionary) -> String: return action.action)
				== ["stand", "screen"], "the seated pilot is offered to stand up or the cockpit")
		aboard._selected_action = str(offered[-1].key)
		key(KEY_E)
		check(aboard.sitting and screens == ["pilot", "pilot"], "the seated pilot returns to the cockpit")
		aboard._selected_action = ""
		key(KEY_E)
		check(not aboard.sitting and screens.size() == 2, "E stands the pilot up")
	aboard.interaction_used.disconnect(note)
	aboard.shown_room = room
	aboard.position_m = place


func _run() -> void:
	# The real scene, stretched over the window: a root that stops the mouse is seen here.
	root.size = Vector2i(1100, 700)
	var app: Control = (load("res://main.tscn") as PackedScene).instantiate()
	root.add_child(app)
	app.set_process(false)
	# The connection screen leaves before the view aboard comes, as in the game.
	app.connection_background.free()
	app.connection_background = null
	var aboard := Aboard.new()
	aboard.texts = app.texts
	app.add_child(aboard)
	aboard.set_process_unhandled_input(false)
	aboard.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	app.aboard = aboard
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var plan: Dictionary = interior.aboard_plan()
	interior.free()
	aboard.receive({"state": "aboard", "vessel_class": "vessel_class.polo", "plan": plan,
		"me": {"room": "airlock", "items": [{"item": 1, "actions": ["shoot"]}]}, "crew": []})
	aboard._shot_sound.queue_free()
	aboard._shot_sound = SilentShot.new()
	aboard.add_child(aboard._shot_sound)
	var button := Button.new()
	button.text = "focus"
	app.add_child(button)
	await process_frame
	for cycle in 12:
		button.grab_focus()
		var before := aboard.pistol_drawn
		key(KEY_G)
		check(aboard.pistol_drawn != before, "G after button focus, cycle %d" % cycle)
		var overlay := Control.new()
		app.add_child(overlay)
		app.port_information = overlay
		app._sync_game_controls()
		before = aboard.pistol_drawn
		key(KEY_G)
		check(aboard.pistol_drawn == before, "G blocked under kiosk")
		button.grab_focus()
		key(KEY_ESCAPE)
		check(app.port_information == null and not aboard.frozen, "Escape restores gameplay")
		key(KEY_G)
		check(aboard.pistol_drawn != before, "G restored after closing kiosk")
	# Space must reach the weapon before a focused button consumes it.
	if not aboard.pistol_drawn:
		key(KEY_G)
	button.grab_focus()
	var rounds := aboard.pistol_loaded
	key(KEY_SPACE)
	check(aboard.pistol_loaded == rounds - 1, "Space fires with button focus")
	aboard._shot_sound._fire.stop()
	aboard._shot_flash_left = 0.0
	var used: Array = []
	aboard.interaction_used.connect(func(id: String, _screen: String, _index: int,
			_page: String, _subject: String) -> void: used.append(id))
	aboard.plan.props.append({"piece": aboard.shown_room, "kind": "console",
		"solid": false,
		"rect": Rect2(aboard.position_m - Vector2.ONE * 0.1, Vector2.ONE * 0.2),
		"interaction_id": "test_console", "screen": "port_information"})
	button.grab_focus()
	key(KEY_E)
	check(used == ["test_console"], "E interacts exactly once with button focus")
	check_radial_mouse(app, aboard, button)
	check_pilot_seats(aboard)
	var terminal = preload("res://scripts/port_information.tscn").instantiate()
	terminal.texts = app.texts
	terminal.configure({"modules": [{"id": 0, "rect": [0, 0, 32000, 28000], "function": "hall"}]},
		[], "port_0_room", 0, Vector2(8, 6))
	app.add_child(terminal)
	app.port_information = terminal
	terminal.closed.connect(app._close_port_information)
	app._sync_game_controls()
	await process_frame
	terminal._map.grab_focus()
	terminal._map.zoom_at(2, terminal._map.size * 0.5)
	terminal._map.pan_by(Vector2(50, 20))
	rounds = aboard.pistol_loaded
	key(KEY_SPACE)
	check(aboard.pistol_loaded == rounds, "map controls keep weapon blocked under terminal")
	key(KEY_ESCAPE)
	check(app.port_information == null and not aboard.frozen, "real terminal releases controls after map navigation")
	aboard._shot_cooldown_left = 0.0
	key(KEY_SPACE)
	check(aboard.pistol_loaded == rounds - 1, "Space works after closing real terminal")
	var field := LineEdit.new()
	app.add_child(field)
	field.grab_focus()
	field.hide()
	app._sync_game_controls()
	check(aboard.has_focus_in_tree(), "hidden field cannot block walking")
	if not app.patience.is_inside_tree():
		app.patience.free()
	app.queue_free()
	await process_frame
	await create_timer(0.1).timeout
	print("game controls: %d failures" % failures)
	quit(1 if failures else 0)
