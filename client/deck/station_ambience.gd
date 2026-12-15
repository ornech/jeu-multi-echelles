extends Node2D
## A small positional mix driven by the injected station geometry and listener position.

const PX := 96.0
const VENT := preload("res://audio/station/ventilation.mp3")
const ENGINE := preload("res://audio/kenney/spaceEngineLow_000.ogg")
const COMPUTER := preload("res://audio/kenney/computerNoise_000.ogg")
const OPEN := preload("res://audio/kenney/doorOpen_000.ogg")
const CLOSE := preload("res://audio/kenney/doorClose_000.ogg")

@export_file("*.json") var settings_path := "res://data/station_audio.json"

var _settings: Dictionary
var _sources := {"equipment": [], "computer": []}
var _listener := AudioListener2D.new()
var _vent := AudioStreamPlayer.new()
var _equipment := AudioStreamPlayer2D.new()
var _computer := AudioStreamPlayer2D.new()
var _door := AudioStreamPlayer2D.new()
var _duck := 0.0
var _gain := 0.0
var _muffling := 0.0
var _mix := {}


func configure(plan, layout: Dictionary) -> void:
	_settings = JSON.parse_string(FileAccess.get_file_as_string(settings_path))
	_sources = {"equipment": [], "computer": []}
	for module: Dictionary in layout.get("modules", []):
		var piece: Dictionary = plan.piece_named("port_%d_room" % int(module.get("id", -1)))
		if piece.is_empty():
			continue
		if str(module.get("role", "")) == "berth" or str(module.get("function", "")) == "moyeu":
			_sources.equipment.append((piece.rect as Rect2).get_center())
	for prop: Dictionary in plan.props:
		if str(prop.get("piece", "")).begins_with("port_") and prop.kind == "console":
			_sources.computer.append((prop.rect as Rect2).get_center())


func _ready() -> void:
	add_child(_listener)
	_listener.make_current()
	_vent.stream = VENT.duplicate()
	_vent.stream.loop = true
	_vent.bus = &"Station"
	_vent.volume_db = -70
	add_child(_vent)
	for entry: Array in [[_equipment, ENGINE], [_computer, COMPUTER]]:
		var player: AudioStreamPlayer2D = entry[0]
		player.stream = entry[1].duplicate()
		player.stream.loop = true
		player.bus = &"Station"
		player.max_distance = float(_settings.distance_m) * PX
		player.volume_db = -70
		add_child(player)
	_door.bus = &"Station"
	_door.max_distance = float(_settings.distance_m) * PX
	_door.max_polyphony = 6
	add_child(_door)


func react_to_shot() -> void:
	_duck = float(_settings.shot_duck_seconds)


func follow(point: Vector2, room: String, docked: bool, delta: float) -> void:
	_listener.position = point * PX
	_duck = maxf(0.0, _duck - delta)
	_gain = move_toward(_gain, 1.0 if docked else 0.0, delta * float(_settings.fade_speed))
	var inside := not room.begins_with("port_")
	_muffling = move_toward(_muffling, float(_settings.inside_ship_db) if inside else 0.0, delta * 24.0)
	var muffled := _muffling
	var duck := float(_settings.shot_duck_db) * minf(1.0, _duck / 0.4)
	var fade := linear_to_db(maxf(_gain, 0.0001))
	_vent.volume_db = float(_settings.ventilation_db) + muffled + fade
	if _gain > 0.0 and not _vent.playing:
		_vent.play()
	elif _gain == 0.0:
		_vent.stop()
	_mix = {"inside_ship": inside, "gain": _gain, "duck": _duck,
		"ventilation_db": _vent.volume_db}
	for entry: Array in [["equipment", _equipment, "equipment_db"], ["computer", _computer, "computer_db"]]:
		var sources: Array = _sources[entry[0]]
		var player: AudioStreamPlayer2D = entry[1]
		if sources.is_empty() or _gain == 0.0:
			player.stop()
			continue
		var nearest: Vector2 = sources[0]
		for source: Vector2 in sources:
			if point.distance_squared_to(source) < point.distance_squared_to(nearest):
				nearest = source
		player.position = nearest * PX
		player.volume_db = float(_settings[entry[2]]) + muffled + duck + fade
		if not player.playing:
			player.play()


func door_changed(point: Vector2, opening: bool) -> void:
	if _gain <= 0.0 or point.distance_to(_listener.position / PX) > float(_settings.distance_m):
		return
	_door.position = point * PX
	_door.stream = OPEN if opening else CLOSE
	_door.volume_db = float(_settings.door_db) + (-8.0 if bool(_mix.get("inside_ship", false)) else 0.0)
	_door.play()


func mix_state() -> Dictionary:
	return _mix.duplicate()
