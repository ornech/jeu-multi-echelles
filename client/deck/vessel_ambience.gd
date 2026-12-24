extends Node
## What is heard while walking about the vessel, each genre of room mixing the same layers its own
## way: the engines through the structure, as strong as they push, a deep growl next to them, the
## flow of the reactor, the air of the living rooms, a thin whistle in the hold. Calm and
## informative: coasting, the engines are silent. Synthesised without any audio file, away from the
## main thread, so that boarding does not freeze the picture.

const Synth := preload("res://audio/synth.gd")
const SILENT_DB := -70.0

@export_file("*.json") var settings_path := "res://data/vessel_audio.json"

var _settings: Dictionary
var _streams: Dictionary[String, AudioStreamWAV] = {}
var _task := -1
var _players: Dictionary[String, AudioStreamPlayer] = {}
## Loudness of each layer, from 0 to 1, thrust left out.
var _levels: Dictionary[String, float] = {}
var _door: AudioStreamPlayer
var _drive := 0.0
var _heard := false


func _ready() -> void:
	_settings = JSON.parse_string(FileAccess.get_file_as_string(settings_path))
	_task = WorkerThreadPool.add_task(_make)


func _exit_tree() -> void:
	if _task != -1:
		WorkerThreadPool.wait_for_task_completion(_task)
		_task = -1


## Follows the listener each frame: the genre of the room, the part of the highest thrust given,
## and `heard`, false outside the vessel and at the pilot seat.
func follow(genre: String, thrust: float, heard: bool, delta: float) -> void:
	_heard = heard
	if not _is_made():
		return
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
			player.play()


## A door of the vessel starts to move, `distance_m` from the listener.
func door_changed(distance_m: float) -> void:
	if not _heard or _task != -1 or distance_m > float(_settings.door_reach_m):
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


## Whether the sounds are ready; the players are made on the main thread as soon as they are.
func _is_made() -> bool:
	if _task == -1:
		return true
	if not WorkerThreadPool.is_task_completed(_task):
		return false
	WorkerThreadPool.wait_for_task_completion(_task)
	_task = -1
	for layer in _streams:
		if layer == "door":
			continue
		_players[layer] = _player(_streams[layer])
		_levels[layer] = 0.0
	_door = _player(_streams["door"])
	_door.max_polyphony = 3
	return true


func _player(stream: AudioStreamWAV) -> AudioStreamPlayer:
	var player := AudioStreamPlayer.new()
	player.stream = stream
	add_child(player)
	return player


func _make() -> void:
	_streams["rumble"] = Synth.loop(_rumble(6.5), 0.8, 0.5, func(t: float) -> float:
			return 0.3 * sin(TAU * 36.0 * t) + 0.18 * sin(TAU * 53.5 * t + 1.3) \
					+ 0.1 * sin(TAU * 108.0 * t))
	_streams["throb"] = Synth.loop(_throb(10.0), 0.8, 0.0)
	_streams["reactor"] = Synth.loop(_filtered(4.5, 31, 0.08, 1.0, 0.3), 0.55, 0.5,
			func(t: float) -> float:
				return 0.34 * sin(TAU * 50.0 * t) + 0.3 * sin(TAU * 100.0 * t) \
						+ 0.16 * sin(TAU * 150.0 * t) + 0.08 * sin(TAU * 200.5 * t))
	_streams["whistle"] = Synth.loop(_whistle(9.5), 0.3, 0.5)
	_streams["vent"] = Synth.loop(_filtered(6.5, 53, 0.05, 0.08, 5.0), 0.45, 0.5)
	_streams["door"] = Synth.once(_breath(0.6), 0.45)


## Noise through two low-pass filters in a row.
static func _filtered(seconds: float, seed_value: int, first: float, second: float,
		gain: float) -> PackedFloat32Array:
	var out := Synth.buffer(seconds)
	var noise := Synth.generator(seed_value)
	var low := 0.0
	var lower := 0.0
	for i in out.size():
		low += (noise.randf_range(-1.0, 1.0) - low) * first
		lower += (low - lower) * second
		out[i] = lower * gain
	return out


## The engines through the structure: a very low shudder.
static func _rumble(seconds: float) -> PackedFloat32Array:
	var out := _filtered(seconds, 11, 0.018, 0.03, 9.0)
	for i in out.size():
		out[i] *= 0.85 + 0.15 * sin(TAU * 1.5 * i / Synth.RATE)
	return out


## Next to the engines: a deep growl that swells and ebbs. Close pitches beat against each other;
## every one makes a whole number of cycles in the ten seconds of the loop.
static func _throb(seconds: float) -> PackedFloat32Array:
	var out := Synth.buffer(seconds)
	for i in out.size():
		var t := float(i) / Synth.RATE
		var low := sin(TAU * 38.0 * t) + sin(TAU * 38.7 * t)
		var middle := sin(TAU * 57.2 * t) + sin(TAU * 57.7 * t)
		# Higher partials, so that small loudspeakers give the growl too.
		var high := sin(TAU * 76.3 * t) + sin(TAU * 77.2 * t)
		out[i] = (0.78 + 0.22 * sin(TAU * 0.3 * t)) * (low + 0.6 * middle + 0.3 * high)
	return out


## The hold: a thin whistle of air through a seal, over a hollow draught.
static func _whistle(seconds: float) -> PackedFloat32Array:
	var out := Synth.buffer(seconds)
	var noise := Synth.generator(47)
	var radius := 0.9985
	var y1 := 0.0
	var y2 := 0.0
	var z1 := 0.0
	var z2 := 0.0
	var air := 0.0
	for i in out.size():
		var t := float(i) / Synth.RATE
		var white := noise.randf_range(-1.0, 1.0)
		var wander := sin(TAU * t / 4.5) * 0.012 + sin(TAU * t / 1.8) * 0.005
		# Two narrow resonators fed with noise.
		var y := 2.0 * radius * cos(TAU * 2350.0 * (1.0 + wander) / Synth.RATE) * y1 \
				- radius * radius * y2 + white * 0.0022
		y2 = y1
		y1 = y
		var z := 2.0 * radius * cos(TAU * 3120.0 * (1.0 - wander) / Synth.RATE) * z1 \
				- radius * radius * z2 + white * 0.0011
		z2 = z1
		z1 = z
		air += (white - air) * 0.045
		out[i] = (y + z) * (0.7 + 0.3 * sin(TAU * t / 3.0)) + air * 0.35
	return out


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
