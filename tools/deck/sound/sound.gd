extends Node
## Throwaway mock-up: the sound of life aboard. Each room mixes the same layers its own way, the
## drive follows the flight, and its moments are announced by a tone before the hull is heard.

const Synth := preload("res://sound/synth.gd")
const Events := preload("res://sound/events.gd")

## Volume of each layer in each room, in decibels; a layer left out is silent there. "drive" layers
## are heard only while the engines push.
## The bridge and the living rooms are quiet.
const ROOMS := {
	"bridge": {"rumble": -24.0, "vent": -44.0, "bridge": -14.0},
	"cabin": {"rumble": -25.0, "vent": -42.0},
	"passage": {"rumble": -23.0, "vent": -40.0},
	"hold": {"rumble": -15.0, "reactor": -26.0, "vent": -34.0, "whistle": -10.0},
	"engine": {"throb": -5.0, "rumble": -14.0, "reactor": -22.0},
}
const DRIVE := ["rumble", "throb"]
## Sounds of the machinery, and how much of them reaches each room, in decibels; tones and the
## rooms left out get QUIET.
const HULL := ["cutoff", "ignite", "rcs", "gyro"]
const REACHES := {"engine": 0.0, "hold": -6.0}
const QUIET := -14.0
const TONE_DB := -10.0
const DOOR_DB := -24.0
const SILENT := -70.0
## Real seconds between the warning tone and the moment it warns of.
const LEAD := {"flip": 5.0, "cutoff": 4.0, "ignition": 4.0}
## Real seconds of the turn between the two relights of a flip.
const TURN := 4.2
## Above this many world seconds by real second (asleep), moments go by too fast to be announced.
const TOO_FAST := 900.0
const CAPTIONS := {
	"flip_soon": "RENVERSEMENT IMMINENT", "flip": "COUPURE DES MOTEURS",
	"turn": "RENVERSEMENT", "relight": "RALLUMAGE", "approach": "APPROCHE",
	"cutoff_soon": "COUPURE IMMINENTE", "cutoff": "COUPURE DES MOTEURS",
	"ignition_soon": "ALLUMAGE IMMINENT", "ignition": "ALLUMAGE", "failure": "PANNE DE PROPULSION",
}

signal announced(text: String)

## The cockpit, which holds the flight.
var flight: Control
var events: Events
## What is heard of the drive, from 0 to 1: the picture follows it.
var drive := 0.0
var _loops := {}
var _shots := {}
var _voices: Array[AudioStreamPlayer] = []
var _levels := {}
var _bus := 0
var _filter := AudioEffectLowPassFilter.new()
## Where the character listens from.
var _room := ""
## Steps of a sequence still to play: [seconds from now, caption, sound, drive on or null].
var _queue: Array = []
## Whether a sequence holds the drive off, whatever the flight says.
var _held := false
var _time_ms := -1.0
var _warned := -1
var _jumps := 0


func _ready() -> void:
	# The ambience goes through its own bus, muffled behind a berth curtain.
	AudioServer.add_bus()
	_bus = AudioServer.bus_count - 1
	AudioServer.set_bus_name(_bus, "Ambience")
	_filter.cutoff_hz = 20000.0
	AudioServer.add_bus_effect(_bus, _filter)
	# Tones over a roaring engine room stay under full scale.
	var limiter := AudioEffectHardLimiter.new()
	limiter.ceiling_db = -1.0
	AudioServer.add_bus_effect(0, limiter)
	var streams := Synth.loops()
	for layer: String in streams:
		var player := AudioStreamPlayer.new()
		player.stream = streams[layer]
		player.bus = "Master" if layer == "alarm" else "Ambience"
		player.volume_db = SILENT
		add_child(player)
		player.play()
		_loops[layer] = player
		_levels[layer] = 0.0
	_shots = Synth.shots()
	for i in 10:
		var voice := AudioStreamPlayer.new()
		add_child(voice)
		_voices.append(voice)
	if flight.message.is_empty():
		events = Events.new(flight.data, flight.vessel)


## Plays one of the single sounds.
func play(sound: String, volume := 0.0, bus := "Master") -> void:
	for voice in _voices:
		if not voice.playing:
			voice.stream = _shots[sound]
			voice.volume_db = volume
			voice.bus = bus
			voice.play()
			return


## `room` is where the character listens from; `asleep` muffles all but the tones.
func advance(delta: float, room: String, asleep: bool) -> void:
	_room = room
	_follow_flight()
	_run_queue(delta)
	var pushing := events != null and events.thrusting(flight.time_ms) and not _held
	drive = move_toward(drive, 1.0 if pushing else 0.0, delta * (0.8 if pushing else 2.2))
	var mix: Dictionary = ROOMS.get(room, ROOMS.passage)
	for layer: String in _loops:
		var wanted := db_to_linear(mix[layer]) if mix.has(layer) else 0.0
		if layer == "alarm":
			wanted = db_to_linear(-12.0) if flight.alarm() else 0.0
		# A room fades in as one walks into it.
		_levels[layer] = lerpf(_levels[layer], wanted, 1.0 - exp(-5.0 * delta))
		var level: float = _levels[layer] * (drive if layer in DRIVE else 1.0)
		_loops[layer].volume_db = maxf(linear_to_db(maxf(level, 0.00001)), SILENT)
	_filter.cutoff_hz = lerpf(_filter.cutoff_hz, 700.0 if asleep else 20000.0,
			1.0 - exp(-3.0 * delta))
	AudioServer.set_bus_volume_db(_bus, -6.0 if asleep else 0.0)


## A door starting to move, `distance` metres away.
func door(distance: float) -> void:
	if distance < 3.5:
		play("door", DOOR_DB - 3.0 * distance, "Ambience")


## Mock-up control: goes to a few seconds before the next moment of the flight.
func skip() -> void:
	if events == null:
		return
	if not flight.playing:
		flight._toggle_play()
	var lead := 7000.0 * maxf(_rate(), 1.0)
	var moment := events.next_after(flight.time_ms + lead + 1000.0)
	if not moment.is_empty():
		flight.jump_to(moment.t_ms - lead)


# ---------------------------------------------------------------- flight

## World seconds by real second at present.
func _rate() -> float:
	if flight.time_rate > 0.0:
		return flight.time_rate
	return float(flight.SPEEDS[flight.speed_at]) if flight.playing else 0.0


## Announces the moments of the flight as world time passes them. A jump in time says nothing.
func _follow_flight() -> void:
	if events == null:
		return
	var now: float = flight.time_ms
	var before := _time_ms
	_time_ms = now
	if before < 0.0 or flight.jumps != _jumps or _rate() > TOO_FAST:
		_jumps = flight.jumps
		_queue.clear()
		_held = false
		_warned = -1
		return
	var coming := events.next_after(now)
	if not coming.is_empty() and LEAD.has(coming.kind) and _warned != coming.t_ms \
			and _rate() > 0.0 and (coming.t_ms - now) / (_rate() * 1000.0) <= LEAD[coming.kind]:
		_warned = coming.t_ms
		_say(coming.kind + "_soon", coming.kind + "_signal")
	# Skip what went by too fast to be heard: only the last moments of a long leap.
	for moment: Dictionary in events.between(before, now).slice(-2):
		_sequence(moment.kind)


func _sequence(kind: String) -> void:
	match kind:
		"flip":
			# The history flips in an instant; the mock-up lets it be heard: cutoff, jets, wheels,
			# jets again, relight.
			_held = true
			_queue = [[0.0, "flip", "cutoff", null], [1.6, "turn", "rcs", null],
				[2.2, "", "gyro", null], [2.2 + TURN, "", "rcs", null],
				[3.6 + TURN, "relight", "ignition_signal", null],
				[4.8 + TURN, "", "ignite", null], [6.1 + TURN, "", "", false]]
		"approach":
			_say("approach", "approach_signal")
		"cutoff":
			_say("cutoff", "cutoff")
			_queue.append([1.0, "", "cutoff_signal", null])
		"failure":
			_say("failure", "cutoff")
		"ignition":
			_held = true
			_queue = [[0.0, "ignition", "ignite", null], [1.3, "", "", false]]


func _run_queue(delta: float) -> void:
	var left: Array = []
	for step: Array in _queue:
		step[0] -= delta
		if step[0] > 0.0:
			left.append(step)
			continue
		_say(step[1], step[2])
		if step[3] != null:
			_held = step[3]
	_queue = left


func _say(caption: String, sound: String) -> void:
	if caption != "":
		announced.emit(CAPTIONS[caption])
	if sound in HULL:
		play(sound, REACHES.get(_room, QUIET))
	elif sound != "":
		play(sound, TONE_DB)
