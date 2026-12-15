extends SceneTree

const Main := preload("res://scripts/main.gd")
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


func _run() -> void:
	var app := Main.new()
	root.add_child(app)
	app.set_process(false)
	var aboard := Aboard.new()
	aboard.texts = app.texts
	app.add_child(aboard)
	aboard.set_process_unhandled_input(false)
	app.aboard = aboard
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var plan: Dictionary = interior.aboard_plan()
	interior.free()
	aboard.receive({"state": "aboard", "vessel_class": "vessel_class.polo", "plan": plan,
		"me": {"room": "airlock"}, "crew": []})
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
