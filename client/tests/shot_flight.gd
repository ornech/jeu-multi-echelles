extends SceneTree
## Regression check for a projectile whose collision is resolved during flight.
## Run: godot --headless --path client --script res://tests/shot_flight.gd

const AboardView = preload("res://deck/aboard_view.gd")
const Avatar = preload("res://deck/avatar.gd")
const Texts = preload("res://scripts/texts.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var view := AboardView.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.size = Vector2(1200, 800)
	var start := "test_room"
	var plan := {"pieces": [{"piece": start, "kind": "corridor", "rect": [0, 0, 8, 6]}],
			"doors": [], "exterior_doors": []}
	view.receive({"type": "aboard", "tick": 1, "state": "aboard",
			"vessel_class": "test_class", "plan": plan,
			"me": {"room": start, "items": [{"item": 1, "actions": ["shoot"]}]}, "crew": [{"handle": 1, "name": "Alma", "room": start}]})
	view._toggle_pistol()
	var crew: Avatar = view.crew_avatars["Alma"]
	var line_y: float = view.position_m.y
	var target_x: float = view.position_m.x + 2.2
	var off_path := Vector2(target_x, line_y + 1.0) * view.PX
	var on_path := Vector2(target_x, line_y) * view.PX
	crew.position = on_path
	view._fire_at(view.position_m + Vector2.RIGHT * 20.0)
	var okay := view._shot_impact_kind == 0 and view._shot_flash_left > 0.0
	view._advance_shot(0.1)
	crew.position = off_path
	view._advance_shot(0.4)
	okay = okay and view._shot_impact_kind == 1 and crew.modulate == Color.WHITE
	view._shot_cooldown_left = 0.0
	view._fire_at(view.position_m + Vector2.RIGHT * 20.0)
	view._advance_shot(0.1)
	crew.position = on_path
	view._advance_shot(0.2)
	okay = okay and view._shot_impact_kind == 2 and view._shot_hit_avatar == crew \
			and crew.modulate != Color.WHITE
	view._tick_shot_reaction(0.2)
	okay = okay and crew.modulate == Color.WHITE and view._shot_hit_avatar == null
	print("projectile collision during flight: ", "OK" if okay else "FAILED")
	view.free()
	quit(0 if okay else 1)
