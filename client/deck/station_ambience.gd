extends Node2D
## What is heard in a station, from recordings of real places (client/audio/usc): the crowd of the
## halls, softer in the galleries and absent where people rest, the air that moves everywhere, and
## the machinery of the berths, louder as the listener comes near. No beep and no tone.

const PX := 96.0
const CROWD := preload("res://audio/usc/hall.ogg")
const AIR := preload("res://audio/usc/air.ogg")
const MACHINERY := preload("res://audio/usc/engines.ogg")
const OPEN := preload("res://audio/kenney/doorOpen_000.ogg")
const CLOSE := preload("res://audio/kenney/doorClose_000.ogg")
const SILENT_DB := -70.0

@export_file("*.json") var settings_path := "res://data/station_audio.json"

var _settings: Dictionary
## The function of each room of the station, by the name of its piece.
var _functions: Dictionary[String, String] = {}
var _machines: Array[Vector2] = []
var _listener := AudioListener2D.new()
var _layers: Dictionary[String, AudioStreamPlayer] = {}
## The volume in dB each layer has reached, muffling and fade left out.
var _levels: Dictionary[String, float] = {}
var _machinery := AudioStreamPlayer2D.new()
var _door := AudioStreamPlayer2D.new()
var _duck := 0.0
var _gain := 0.0
var _muffling := 0.0
var _mix := {}


func configure(plan, layout: Dictionary) -> void:
	_settings = JSON.parse_string(FileAccess.get_file_as_string(settings_path))
	_functions.clear()
	_machines.clear()
	for module: Dictionary in layout.get("modules", []):
		var name := "port_%d_room" % int(module.get("id", -1))
		var function := str(module.get("function", ""))
		_functions[name] = function
		var piece: Dictionary = plan.piece_named(name)
		if not piece.is_empty() and (str(module.get("role", "")) == "berth" or function == "moyeu"):
			_machines.append((piece.rect as Rect2).get_center())


func _ready() -> void:
	add_child(_listener)
	_listener.make_current()
	for layer: Array in [["crowd", CROWD], ["air", AIR]]:
		var player := AudioStreamPlayer.new()
		player.stream = _looped(layer[1])
		player.bus = &"Station"
		add_child(player)
		_layers[layer[0]] = player
		_levels[layer[0]] = SILENT_DB
	_machinery.stream = _looped(MACHINERY)
	_machinery.bus = &"Station"
	_machinery.max_distance = float(_settings.distance_m) * PX
	add_child(_machinery)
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
	_muffling = move_toward(_muffling, float(_settings.inside_ship_db) if inside else 0.0,
			delta * 24.0)
	# A shot silences the people, not the machines.
	var duck := float(_settings.shot_duck_db) * minf(1.0, _duck / 0.4)
	var fade := linear_to_db(maxf(_gain, 0.0001)) + _muffling
	_mix = {"inside_ship": inside, "gain": _gain, "duck": _duck}
	var wanted: Dictionary = _settings.rooms.get(_functions.get(room, ""), _settings.default)
	for layer in _layers:
		_levels[layer] = move_toward(_levels[layer], float(wanted.get(layer, SILENT_DB)),
				delta * float(_settings.room_db_per_s))
		var volume := _levels[layer] + fade + (duck if layer == "crowd" else 0.0)
		_mix[layer + "_db"] = volume
		_play(_layers[layer], volume if _gain > 0.0 else SILENT_DB)
	if _machines.is_empty():
		return
	var nearest := _machines[0]
	for machine in _machines:
		if point.distance_squared_to(machine) < point.distance_squared_to(nearest):
			nearest = machine
	_machinery.position = nearest * PX
	_play(_machinery, float(_settings.machinery_db) + fade if _gain > 0.0 else SILENT_DB)


## The recording, played without end.
static func _looped(recorded: AudioStreamOggVorbis) -> AudioStreamOggVorbis:
	var stream: AudioStreamOggVorbis = recorded.duplicate()
	stream.loop = true
	return stream


## `player`: one of the two kinds of players of this node.
static func _play(player: Node, volume_db: float) -> void:
	player.volume_db = volume_db
	if volume_db <= SILENT_DB:
		player.stop()
	elif not player.playing:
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
