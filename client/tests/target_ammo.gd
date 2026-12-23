extends SceneTree
## Practice target and finite magazine test.
## Run: godot --headless --path client --script res://tests/target_ammo.gd

const AboardView = preload("res://deck/aboard_view.gd")
const Texts = preload("res://scripts/texts.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var view := AboardView.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.size = Vector2(1200, 800)
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var plan: Dictionary = interior.aboard_plan()
	interior.free()
	view.receive({"type": "aboard", "tick": 1, "state": "aboard",
			"vessel_class": "vessel_class.polo", "plan": plan,
			"me": {"room": "cargo_hold", "items": [{"item": 1, "actions": ["shoot"]}]}, "crew": []})
	var okay := view._training_target != null and view.pistol_loaded == 12 \
			and view.pistol_reserve == 48
	if okay:
		var target: Vector2 = view._training_target.position / view.PX
		var normal: Vector2 = (target - view.plan.centre_of("cargo_hold")).normalized()
		var start: Vector2 = target - normal * 0.8
		view.position_m = start
		view.avatar.position = start * view.PX
		view._toggle_pistol()
		for i in 3:
			view._shot_cooldown_left = 0.0
			view._fire_at(target + normal)
			view._advance_shot(0.3)
			okay = okay and view._training_target.hits == i + 1 \
					and view.pistol_loaded == 11 - i
		okay = okay and not view._training_target.active()
		view.pistol_loaded = 2
		view.pistol_reserve = 3
		var reload_key := InputEventKey.new()
		reload_key.pressed = true
		reload_key.physical_keycode = KEY_T
		view._unhandled_input(reload_key)
		okay = okay and view.pistol_reload_left > 0.0
		view._shot_cooldown_left = 0.0
		view._fire_at(target + normal)
		okay = okay and view.pistol_loaded == 2
		view._process(view.PISTOL_RELOAD_SECONDS)
		okay = okay and view.pistol_loaded == 5 and view.pistol_reserve == 0
	print("practice target and ammunition: ", "OK" if okay else "FAILED")
	view.free()
	quit(0 if okay else 1)
