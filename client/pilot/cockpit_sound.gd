extends Node
## The sounds heard from the pilot seat, each telling a state of the vessel: the engines at the
## strength they push with, the jump field while it bends the sky, the clamps taken or let go at a
## berth, one soft note for a refused order or a flight cut short, a higher one when the jump
## becomes possible. In a fight: the shots of the turret, a torpedo that leaves and one that
## bursts, a dull blow for each hit taken, a hum that dies away when a system fails. After it: two rising notes
## for a repair or, higher, for a bounty paid, the same low note twice for people hurt, a breath of
## air for the cargo gone. Silence means the vessel coasts. The proximity alarm has a
## sound for each level, told apart by its rhythm as by its pitch: one brief tick for traffic nearby,
## two tones repeated slowly for a conflicting course, three calls of a submarine alarm for a danger,
## after which the red light takes over. The engines, the torpedo and that alarm are recordings
## (client/audio/usc).

## The three calls of the danger alarm are over.
signal danger_told

const Synth := preload("res://audio/synth.gd")
const Alarms := preload("res://pilot/alarms.gd")
## The recorded shot of the turret, present on some machines only: its licence keeps it out of the
## repository.
const CANNON := "res://audio/local/cannon.wav"
const ENGINES := preload("res://audio/usc/engines.ogg")
const DANGER_CALLS := preload("res://audio/usc/alert.ogg")
const TORPEDO := preload("res://audio/usc/torpedo.ogg")
const BLAST := preload("res://audio/usc/blast.ogg")

## Levels in dB and the fade per second, from pilote.json (`sound`).
var _settings: Dictionary
var _engine: AudioStreamPlayer
var _jump: AudioStreamPlayer
var _once: Dictionary[String, AudioStreamPlayer] = {}
var _levels := {"engine": 0.0, "jump": 0.0}
## The alarms by level, and the one that sounds.
var _alarms: Dictionary[int, AudioStreamPlayer] = {}
var _alarm := 0
## The last sound played once.
var _last := ""


func _init(settings: Dictionary) -> void:
	_settings = settings


func _ready() -> void:
	var engines: AudioStreamOggVorbis = ENGINES.duplicate()
	engines.loop = true
	_engine = _player(engines)
	_jump = _player(Synth.loop(_field(4.0), 0.6, 0.0))
	_once = {
		"clamp": _player(Synth.once(Synth.thud(0.6), 0.8)),
		"release": _player(Synth.once(Synth.hiss(0.9), 0.6)),
		"notice": _player(Synth.once(_note(233.0, 1.1), 0.6)),
		"ready": _player(Synth.once(_note(392.0, 1.1), 0.6)),
		"bolt": _player(_cannon(CANNON), 4),
		"impact": _player(Synth.once(Synth.thud(0.9), 0.8), 3),
		"torpedo": _player(TORPEDO),
		"blast": _player(BLAST),
		"traffic": _player(Synth.once(_beeps([1320.0], 0.05, 0.02), 0.7)),
		"failure": _player(Synth.once(_dying(1.6), 0.6)),
		"repaired": _player(Synth.once(_pair(262.0, 330.0), 0.6)),
		"wounded": _player(Synth.once(_pair(196.0, 196.0), 0.6)),
		"lost": _player(Synth.once(Synth.hiss(1.4), 0.6)),
		"bounty": _player(Synth.once(_pair(392.0, 523.0), 0.6)),
	}
	_alarms = {
		Alarms.CAUTION: _player(Synth.loop(_beeps([660.0, 495.0], 0.22, 1.9), 0.8, 0.0)),
		Alarms.DANGER: _player(DANGER_CALLS),
	}
	_alarms[Alarms.DANGER].finished.connect(danger_told.emit)


## Follows the vessel each frame: the part of the highest thrust given and the strength of the
## jump field, both from 0 to 1; both 0 when the pilot view is closed.
func follow(thrust: float, field: float, delta: float) -> void:
	var step := delta * float(_settings.fade_per_s)
	# The ear hears small thrusts too: the root lifts them.
	_fade(_engine, "engine", sqrt(clampf(thrust, 0.0, 1.0)), step)
	_fade(_jump, "jump", clampf(field, 0.0, 1.0), step)


## Sounds the alarm of `level`: a caution without end, a danger three times; 0 stops it.
func warn(level: int) -> void:
	if level == _alarm:
		return
	_alarm = level
	for of: int in _alarms:
		if of == level:
			_alarms[of].volume_db = float(_settings["caution_db" if of == Alarms.CAUTION
					else "danger_db"])
			_alarms[of].play()
		else:
			_alarms[of].stop()


## Plays one of the sounds of `_once`.
func play(sound: String) -> void:
	_last = sound
	var player := _once[sound]
	player.volume_db = float(_settings[sound + "_db"])
	player.play()


## The levels of the loops, whether they play, and the last sound played once.
func mix_state() -> Dictionary:
	return {"engine": _levels.engine, "jump": _levels.jump, "last": _last, "alarm": _alarm,
			"engine_on": _engine.playing, "jump_on": _jump.playing}


func _fade(player: AudioStreamPlayer, key: String, wanted: float, step: float) -> void:
	_levels[key] = move_toward(_levels[key], wanted, step)
	if _levels[key] <= 0.0:
		if player.playing:
			player.stop()
		return
	player.volume_db = float(_settings[key + "_db"]) + linear_to_db(_levels[key])
	if not player.playing:
		player.play()


## `voices`: how many times the sound may be heard at once.
func _player(stream: AudioStream, voices := 1) -> AudioStreamPlayer:
	var player := AudioStreamPlayer.new()
	player.max_polyphony = voices
	player.stream = stream
	add_child(player)
	return player


## The recorded shot when this machine has it, else the made one.
static func _cannon(path: String) -> AudioStreamWAV:
	if FileAccess.file_exists(path):
		var recorded := AudioStreamWAV.load_from_file(path)
		if recorded != null:
			return recorded
	return Synth.once(_shot(1.0), 0.85)


## A shot of the turret, heard through the structure: a muffled blow, deep and round, and the hull
## that swells after it. Nothing sharp and nothing metallic.
static func _shot(seconds: float) -> PackedFloat32Array:
	var out := Synth.buffer(seconds)
	var noise := Synth.generator(911)
	var low := 0.0
	var lower := 0.0
	for i in out.size():
		var t := float(i) / Synth.RATE
		low += (noise.randf_range(-1.0, 1.0) - low) * 0.03
		lower += (low - lower) * 0.03
		var blow := sin(TAU * 44.0 * t + 1.6 * (1.0 - exp(-t * 18.0))) * exp(-t * 6.5)
		var body := sin(TAU * 71.0 * t) * 0.3 * exp(-t * 9.0)
		var swell := lower * 3.0 * exp(-t * 4.0)
		out[i] = (blow + body + swell) * smoothstep(0.0, 0.018, t) * minf((seconds - t) / 0.2, 1.0)
	return out


## Clear tones of `length` seconds one after the other, then `pause` seconds of silence: the odd
## harmonics make them carry over the engines.
static func _beeps(tones: Array[float], length: float, pause: float) -> PackedFloat32Array:
	var out := Synth.buffer(length * tones.size() + pause)
	for i in out.size():
		var t := float(i) / Synth.RATE
		var which := int(t / length)
		if which >= tones.size():
			break
		var inside := t - which * length
		var edge := smoothstep(0.0, 0.006, inside) * smoothstep(length, length - 0.012, inside)
		var turn := TAU * tones[which] * inside
		out[i] = edge * (sin(turn) + sin(turn * 3.0) * 0.28 + sin(turn * 5.0) * 0.12)
	return out


## Two soft notes, the second half a second after the first.
static func _pair(first: float, then: float) -> PackedFloat32Array:
	var out := _note(first, 1.8)
	var second := _note(then, 1.3)
	var from := out.size() - second.size()
	for i in second.size():
		out[from + i] += second[i]
	return out


## A system fails: the low hum of its supply dies away, on a steady pitch.
static func _dying(seconds: float) -> PackedFloat32Array:
	var out := Synth.buffer(seconds)
	for i in out.size():
		var t := float(i) / Synth.RATE
		out[i] = smoothstep(0.0, 0.05, t) * exp(-t * 2.6) * smoothstep(seconds, seconds - 0.2, t) \
				* (sin(TAU * 98.0 * t) + sin(TAU * 196.0 * t) * 0.35 + sin(TAU * 294.0 * t) * 0.12)
	return out


## The jump field: three close low tones that beat slowly against each
## other, on whole periods over the 4 seconds of the loop.
static func _field(seconds: float) -> PackedFloat32Array:
	var out := Synth.buffer(seconds)
	for i in out.size():
		var t := float(i) / Synth.RATE
		out[i] = sin(TAU * 110.0 * t) * 0.5 + sin(TAU * 110.5 * t) * 0.4 \
				+ sin(TAU * 165.0 * t) * 0.2
	return out


## One soft note: a slow rise, then a slow fall.
static func _note(hertz: float, seconds: float) -> PackedFloat32Array:
	var out := Synth.buffer(seconds)
	for i in out.size():
		var t := float(i) / Synth.RATE
		out[i] = smoothstep(0.0, 0.06, t) * exp(-t * 4.5) * smoothstep(seconds, seconds - 0.1, t) \
				* (sin(TAU * hertz * t) + sin(TAU * hertz * 2.0 * t) * 0.15)
	return out
