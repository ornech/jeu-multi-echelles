extends Node
## Sound of the cargo ramp, synthesised at first use like the sounds of the `tools/deck` mock-up
## (no audio file): a soft pressure release when the ramp starts, the low hum of the actuator while
## it moves, and a damped stop when it reaches its end. Calm and informative: no alarm, no clank.

const RATE := 22050
## Loudness of the actuator hum next to the hatch, in dB.
const HUM_DB := -16.0
const RELEASE_DB := -22.0
const STOP_DB := -14.0
## Loss of loudness per metre between the listener and the hatch, in dB.
const DB_PER_M := 1.4
const FADE_SECONDS := 0.25

var _hum: AudioStreamPlayer
var _release: AudioStreamPlayer
var _stop: AudioStreamPlayer
var _moving := false
var _level := 0.0
var _distance_db := 0.0


## Follows the ramp each frame: `moving` while its fraction changes, `opening` for its direction,
## `distance_m` from the listener to the hatch.
func follow(moving: bool, opening: bool, distance_m: float, delta: float) -> void:
	if not is_inside_tree():
		return
	if _hum == null:
		_make()
	_distance_db = -minf(distance_m * DB_PER_M, 30.0)
	if moving and not _moving:
		_release.volume_db = RELEASE_DB + _distance_db
		_release.play()
		_hum.pitch_scale = 1.0 if opening else 0.94
		if not _hum.playing:
			_hum.play()
	elif not moving and _moving:
		_stop.volume_db = STOP_DB + _distance_db
		_stop.play()
	_moving = moving
	_level = move_toward(_level, 1.0 if moving else 0.0, delta / FADE_SECONDS)
	if _level <= 0.0:
		if _hum.playing:
			_hum.stop()
		return
	_hum.volume_db = HUM_DB + _distance_db + linear_to_db(_level)


func _make() -> void:
	_hum = _player(_loop(_actuator(2.0), 0.6))
	_release = _player(_once(_hiss(0.7), 0.5))
	_stop = _player(_once(_thud(0.5), 0.7))


func _player(stream: AudioStreamWAV) -> AudioStreamPlayer:
	var player := AudioStreamPlayer.new()
	player.stream = stream
	add_child(player)
	return player


## Hydraulic actuator: a low motor tone with its first harmonic over filtered flow noise.
static func _actuator(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	var rng := _rng(211)
	var flow := 0.0
	var slow := 0.0
	for i in out.size():
		var t := float(i) / RATE
		flow += (rng.randf_range(-1.0, 1.0) - flow) * 0.08
		slow += (flow - slow) * 0.05
		# Whole numbers of periods over the buffer, so the loop closes without a click.
		var tone := sin(TAU * 58.0 * t) * 0.55 + sin(TAU * 116.0 * t) * 0.2 \
				+ sin(TAU * 174.0 * t) * 0.06
		out[i] = tone * (0.85 + 0.15 * sin(TAU * 3.0 * t)) + (flow - slow) * 1.4
	return out


## Pressure release when the locks let go: a short breath of filtered noise.
static func _hiss(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	var rng := _rng(223)
	var low := 0.0
	var lower := 0.0
	for i in out.size():
		var t := float(i) / RATE
		low += (rng.randf_range(-1.0, 1.0) - low) * 0.3
		lower += (low - lower) * 0.04
		out[i] = (low - lower) * pow(sin(PI * t / seconds), 2.0) * exp(-t * 2.5)
	return out


## Damped stop against the end of travel: a low decaying tone, no metallic ring.
static func _thud(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	var rng := _rng(227)
	var low := 0.0
	for i in out.size():
		var t := float(i) / RATE
		low += (rng.randf_range(-1.0, 1.0) - low) * 0.05
		var attack := minf(t / 0.012, 1.0)
		out[i] = attack * exp(-t * 11.0) * (sin(TAU * 52.0 * t) + sin(TAU * 78.0 * t) * 0.35 + low * 0.6)
	return out


static func _buffer(seconds: float) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	out.resize(int(seconds * RATE))
	return out


static func _rng(seed_value: int) -> RandomNumberGenerator:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	return rng


## The samples repeated without end, the loudest at `peak`.
static func _loop(samples: PackedFloat32Array, peak: float) -> AudioStreamWAV:
	# The flow noise does not close by itself: its end fades into its start.
	var fade := int(0.3 * RATE)
	var length := samples.size() - fade
	for i in fade:
		var k := float(i) / fade
		samples[i] = samples[i] * sqrt(k) + samples[length + i] * sqrt(1.0 - k)
	samples.resize(length)
	var stream := _once(samples, peak)
	stream.loop_mode = AudioStreamWAV.LOOP_FORWARD
	stream.loop_begin = 0
	stream.loop_end = length
	return stream


static func _once(samples: PackedFloat32Array, peak: float) -> AudioStreamWAV:
	var loudest := 0.0001
	for value in samples:
		loudest = maxf(loudest, absf(value))
	var bytes := PackedByteArray()
	bytes.resize(samples.size() * 2)
	for i in samples.size():
		bytes.encode_s16(i * 2, int(samples[i] / loudest * peak * 32767.0))
	var stream := AudioStreamWAV.new()
	stream.format = AudioStreamWAV.FORMAT_16_BITS
	stream.mix_rate = RATE
	stream.data = bytes
	return stream
