extends RefCounted

## Hunger, tiredness, sleep and recovery as the player lives them.

var failures := 0


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAILED: " + label)


func run(tree: SceneTree) -> int:
	var view = load("res://deck/aboard_view.gd").new()
	view.texts = load("res://scripts/texts.gd").new()
	tree.root.add_child(view)
	view.avatar = load("res://deck/avatar.gd").new()
	view.add_child(view.avatar)
	_check_bands(view)
	_check_sleep(view)
	_check_doze(view)
	_check_recovery(view)
	view.free()
	_check_berths()
	return failures


func _check_bands(view) -> void:
	var needs = view._needs
	check(needs.ingest({"hp": 5}).is_empty(), "a fit character is told nothing")
	check(needs.walk_factor() == 1.0 and needs.aim_spread() == 0.0, "nor slowed, nor shaky")
	check(not needs.ingest({"hp": 5, "tiredness": "uneasy"}).is_empty(), "the first tiredness is told")
	check(needs.ingest({"hp": 5, "tiredness": "uneasy"}).is_empty(), "and told once")
	var uneasy: float = needs.aim_spread()
	check(uneasy > 0.0 and needs.walk_factor() == 1.0, "it shakes the aim, not the walk")
	check(not needs.ingest({"hp": 5, "tiredness": "critical"}).is_empty(), "exhaustion is told")
	check(needs.aim_spread() > uneasy and needs.walk_factor() < 1.0, "it slows and shakes more")
	check(needs.ingest({"hp": 5}).is_empty(), "feeling better is not announced")
	needs.ingest({"hp": 5, "hunger": "critical"})
	check(needs.walk_factor() < 1.0 and needs.aim_spread() == 0.0, "starving slows, without shaking")
	needs.ingest({"hp": 5})


func _check_sleep(view) -> void:
	var rests: Array[bool] = []
	view.rest_changed.connect(func(asleep: bool) -> void: rests.append(asleep))
	var up := Vector2(3.0, 4.0)
	var berth := {"action": "sleep", "rect": Rect2(2.0, 2.0, 1.9, 0.74)}
	view.position_m = up
	view._lie_down(berth)
	check(rests == [true] and view.avatar.pose == "rest", "lying down tells the server and shows the sleeper")
	check(view.position_m == Rect2(berth.rect).get_center(), "on the berth")
	view._follow_needs({"hp": 5, "asleep": true})
	check(rests == [true] and not view._lying.is_empty(), "the night goes on until the server ends it")
	view._follow_needs({"hp": 5, "asleep": true, "rested": true})
	check(rests == [true, false] and view._lying.is_empty(), "a rested sleeper wakes")
	check(view.position_m == up and view.avatar.pose == "" and not view.sitting, "and stands where it lay down")
	view._lie_down(berth)
	view._follow_needs({"hp": 3, "asleep": true})
	check(view._lying.is_empty() and rests.back() == false, "a wound wakes the sleeper")
	view._lie_down(berth)
	rests.clear()
	view.need_refused("rest_change", {"reason": "character.asleep"})
	check(view._lying.is_empty() and rests.is_empty(), "a refused rest puts the character up without insisting")
	for message in 3:
		view._follow_needs({"hp": 3, "asleep": true})
	check(rests == [false], "a character found asleep while it is up is woken once")
	view._follow_needs({"hp": 3})


## Exhausted, the character nods off where it stands, never for long and never against the player.
func _check_doze(view) -> void:
	var rests: Array[bool] = []
	view.rest_changed.connect(func(asleep: bool) -> void: rests.append(asleep))
	var state: String = view.state
	view.state = "aboard"
	var spent := {"hp": 5, "tiredness": "critical", "gauges": {"vigour": 0}}
	view._follow_needs(spent)
	view._follow_doze(3.0, Vector2.ZERO)
	view._follow_doze(3.0, Vector2.RIGHT)
	view._follow_doze(3.0, Vector2.ZERO)
	check(rests.is_empty(), "a character that moves does not nod off")
	view._follow_doze(3.0, Vector2.ZERO)
	check(rests == [true] and view.avatar.dozing, "left alone, it nods off")
	for message in 5:
		view._follow_needs(spent.merged({"asleep": true}))
	check(rests == [true], "its doze is taken for a mistake")
	view._follow_doze(0.1, Vector2.RIGHT)
	check(rests == [true, false] and not view.avatar.dozing, "moving does not wake it")
	view._follow_doze(5.0, Vector2.ZERO)
	view._follow_needs({"hp": 5, "asleep": true, "tiredness": "uneasy", "gauges": {"vigour": 9}})
	view._follow_doze(0.1, Vector2.ZERO)
	check(rests.back() == true, "it wakes too early")
	view._follow_needs({"hp": 5, "asleep": true, "tiredness": "uneasy", "gauges": {"vigour": 10}})
	view._follow_doze(0.1, Vector2.ZERO)
	view._follow_doze(9.0, Vector2.ZERO)
	check(rests == [true, false, true, false], "a doze gives more than a tenth: %s" % [rests])
	view._follow_needs(spent)
	view._follow_doze(5.0, Vector2.ZERO)
	var key := InputEventKey.new()
	key.keycode = KEY_E
	key.physical_keycode = KEY_E
	key.pressed = true
	view.handle_game_input(key)
	check(rests.back() == false, "a key does not wake it")
	view._follow_doze(5.0, Vector2.ZERO)
	view.need_refused("rest_change", {"reason": "character.asleep"})
	rests.clear()
	view._follow_doze(5.0, Vector2.ZERO)
	check(rests.is_empty() and not view.avatar.dozing, "a refused doze is asked again at once")
	view._idle_s = 0.0
	view._follow_needs({"hp": 5, "gauges": {"vigour": 100}})
	view.state = state


func _check_recovery(view) -> void:
	var asked: Array[int] = []
	view.recovery_requested.connect(func() -> void: asked.append(1))
	view.dead = true
	view._follow_needs({"hp": 0})
	check(asked.is_empty(), "the character stays down until the server allows it up")
	view._follow_needs({"hp": 0, "can_recover": true})
	view._follow_needs({"hp": 0, "can_recover": true})
	check(asked.size() == 1, "the recovery is asked once")
	view.need_refused("recover", {"reason": "character.still_down"})
	view._follow_needs({"hp": 0, "can_recover": true})
	check(asked.size() == 2, "and asked again after a refusal")
	view.dead = false
	view._follow_needs({"hp": 2, "wounded": true})
	check(view._needs.wounded, "a character up again knows it is wounded")


## Every berth drawn aboard can be slept in.
func _check_berths() -> void:
	var settings: String = FileAccess.get_file_as_string("res://data/bord.json")
	check(JSON.parse_string(settings) is Dictionary, "the settings are readable")
	check(settings.count('"prop": "berth"') == settings.count('"action": "sleep"'), "a berth cannot be slept in")
	var scene := FileAccess.get_file_as_string("res://interieurs/polo.tscn")
	check(scene.count('kind = "berth"') == scene.count('action = "sleep"'), "a berth of the Polo cannot be slept in")
