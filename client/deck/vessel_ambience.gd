extends Node
## What is heard while walking about the vessel, each genre of room mixing the same recorded layers
## its own way (submarine recordings, client/audio/usc): the engines through the structure, as
## strong as they push, the steady breath of the hull, the machinery next to the reactor. Calm and
## informative: coasting, the engines are silent.

const Synth := preload("res://audio/synth.gd")
const HULL := preload("res://audio/usc/hull.ogg")
const ENGINES := preload("res://audio/usc/engines.ogg")
const SILENT_DB := -70.0
## The machinery plays the recording of the engines from another place, so that both together do
## not sound as one.
const MACHINERY_FROM_S := 38.0

@export_file("*.json") var settings_path := "res://data/vessel_audio.json"

var _settings: Dictionary
var _players: Dictionary[String, AudioStreamPlayer] = {}
## Loudness of each layer, from 0 to 1, thrust left out.
var _levels: Dictionary[String, float] = {}
var _door: AudioStreamPlayer
var _drive := 0.0
var _heard := false


func _ready() -> void:
	_settings = JSON.parse_string(FileAccess.get_file_as_string(settings_path))
	for layer: Array in [["hull", HULL], ["engines", ENGINES], ["machinery", ENGINES]]:
		var recorded: AudioStreamOggVorbis = layer[1].duplicate()
		recorded.loop = true
		_players[layer[0]] = _player(recorded)
		_levels[layer[0]] = 0.0
	_door = _player(Synth.once(_breath(0.6), 0.45))
	_door.max_polyphony = 3



## Follows the listener each frame: the genre of the room, the part of the highest thrust given,
## and `heard`, false outside the vessel and at the pilot seat.
func follow(genre: String, thrust: float, heard: bool, delta: float) -> void:
	_heard = heard
	var speed := float(_settings.fade_per_s)
	# The ear hears small thrusts too: the root lifts them.
	_drive = move_toward(_drive, sqrt(clampf(thrust, 0.0, 1.0)), delta * speed * 0.2)
	var mix: Dictionary = _settings.rooms.get(genre, _settings.default) if heard else {}
	for layer in _players:
		var wanted := db_to_linear(float(mix[layer])) if mix.has(layer) else 0.0
		_levels[layer] = lerpf(_levels[layer], wanted, 1.0 - exp(-speed * delta))
		var volume := linear_to_db(maxf(_levels[layer] * _share(layer), 0.00001))
		var player := _players[layer]
		if volume <= SILENT_DB:
			player.stop()
			continue
		player.volume_db = volume
		if not player.playing:
			player.play(MACHINERY_FROM_S if layer == "machinery" else 0.0)


## A door of the vessel starts to move, `distance_m` from the listener.
func door_changed(distance_m: float) -> void:
	if not _heard or distance_m > float(_settings.door_reach_m):
		return
	_door.volume_db = float(_settings.door_db) - distance_m * float(_settings.door_db_per_m)
	_door.play()


## The volume in dB of each layer being played.
func mix_state() -> Dictionary:
	var mix := {}
	for layer in _players:
		if _players[layer].playing:
			mix[layer] = _players[layer].volume_db
	return mix


func _share(layer: String) -> float:
	return _drive if layer in _settings.drive else 1.0


func _player(stream: AudioStream) -> AudioStreamPlayer:
	var player := AudioStreamPlayer.new()
	player.stream = stream
	add_child(player)
	return player


## A sliding door: a soft breath of air as the leaves glide, with no knock.
static func _breath(seconds: float) -> PackedFloat32Array:
	var out := Synth.buffer(seconds)
	var noise := Synth.generator(101)
	var low := 0.0
	var lower := 0.0
	for i in out.size():
		low += (noise.randf_range(-1.0, 1.0) - low) * 0.16
		lower += (low - lower) * 0.06
		out[i] = (low - lower) * pow(sin(PI * i / out.size()), 2.0)
	return out
