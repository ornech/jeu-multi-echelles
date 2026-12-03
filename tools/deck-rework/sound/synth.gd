extends RefCounted
## Throwaway mock-up: every sound of the vessel, computed from noise and sines. Hard science
## fiction: nothing is heard from outside; what is heard comes through the air of the rooms and the
## structure of the hull. Calm and informative: no siren, no jingle, no sound for show. No sound
## file, so no licence to track.

const RATE := 22050
## Seconds crossfaded to close a loop without a click.
const SEAM := 0.5
## Samples kept on each side of the played loop: the player reads a little around the sample it
## plays, and must find there what follows on.
const MARGIN := 8


## The continuous layers of the ambience: name to looping stream.
static func loops() -> Dictionary:
	return {
		# Steady pitches are added once the loop is closed: each makes a whole number of cycles
		# in it.
		"rumble": _loop(_rumble(6.0 + SEAM), 0.80, func(t: float) -> float:
			return 0.30 * sin(TAU * 36.0 * t) + 0.18 * sin(TAU * 53.5 * t + 1.3) \
					+ 0.10 * sin(TAU * 108.0 * t)),
		"throb": _wave(_throb(10.0), 0.80),
		"reactor": _loop(_reactor(4.0 + SEAM), 0.55, func(t: float) -> float:
			return 0.34 * sin(TAU * 50.0 * t) + 0.30 * sin(TAU * 100.0 * t) \
					+ 0.16 * sin(TAU * 150.0 * t) + 0.08 * sin(TAU * 200.5 * t)),
		"whistle": _loop(_whistle(9.0 + SEAM), 0.30),
		"vent": _loop(_vent(6.0 + SEAM), 0.45, func(t: float) -> float:
			return 0.02 * sin(TAU * 117.0 * t)),
		"alarm": _wave(_chimes([[660, 0.0], [660, 0.4], [660, 0.8]], 2.4), 0.5),
	}


## The sounds heard once: name to stream. One soft chime tells what happens by its notes: one for
## a notice, two falling for engines off, two rising for engines on, two alike for the approach.
static func shots() -> Dictionary:
	return {
		"notice": _once(_chimes([[587, 0.0]], 1.4), 0.4),
		"engines_off": _once(_chimes([[659, 0.0], [494, 0.45]], 1.9), 0.45),
		"engines_on": _once(_chimes([[494, 0.0], [659, 0.45]], 1.9), 0.45),
		"approach": _once(_chimes([[587, 0.0], [587, 0.6]], 2.0), 0.45),
		"door": _once(_door(), 0.45),
	}


# ---------------------------------------------------------------- continuous layers

## Main drive: a very low shudder of the structure.
static func _rumble(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	var rng := _rng(11)
	var a := 0.0
	var b := 0.0
	for i in out.size():
		var t := float(i) / RATE
		a += (rng.randf_range(-1.0, 1.0) - a) * 0.018
		b += (a - b) * 0.03
		out[i] = b * 9.0 * (0.85 + 0.15 * sin(TAU * 1.5 * t))
	return out


## Next to the drive: a deep growl that swells and ebbs. Pairs of close pitches beat against each
## other; every pitch and swell makes a whole number of cycles in the loop of ten seconds.
static func _throb(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	for i in out.size():
		var t := float(i) / RATE
		var low := sin(TAU * 38.0 * t) + sin(TAU * 38.7 * t)
		var middle := sin(TAU * 57.2 * t) + sin(TAU * 57.7 * t)
		# Higher partials, so that small loudspeakers give the growl too.
		var high := sin(TAU * 76.3 * t) + sin(TAU * 77.2 * t) + 0.5 * sin(TAU * 114.6 * t) \
				+ 0.5 * sin(TAU * 115.4 * t)
		var swell := 0.78 + 0.22 * sin(TAU * 0.3 * t)
		out[i] = swell * (low + 0.6 * middle + 0.3 * high)
	return out


## Reactor: the flow of the coolant; the hum of the coils is made of pitches.
static func _reactor(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	var rng := _rng(31)
	var low := 0.0
	for i in out.size():
		low += (rng.randf_range(-1.0, 1.0) - low) * 0.08
		out[i] = low * 0.3
	return out


## Cargo hold: a thin whistle of air through a seal, over a hollow draught.
static func _whistle(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	var rng := _rng(47)
	# Two narrow resonators fed with noise.
	var y1 := 0.0
	var y2 := 0.0
	var z1 := 0.0
	var z2 := 0.0
	var air := 0.0
	var radius := 0.9985
	for i in out.size():
		var t := float(i) / RATE
		var white := rng.randf_range(-1.0, 1.0)
		var wander := sin(TAU * t / 4.5) * 0.012 + sin(TAU * t / 1.7) * 0.005
		var y := 2.0 * radius * cos(TAU * 2350.0 * (1.0 + wander) / RATE) * y1 \
				- radius * radius * y2 + white * 0.0022
		y2 = y1
		y1 = y
		var z := 2.0 * radius * cos(TAU * 3120.0 * (1.0 - wander) / RATE) * z1 \
				- radius * radius * z2 + white * 0.0011
		z2 = z1
		z1 = z
		air += (white - air) * 0.045
		out[i] = (y + z) * (0.7 + 0.3 * sin(TAU * t / 3.0)) + air * 0.35
	return out


## Ventilation of the living rooms.
static func _vent(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	var rng := _rng(53)
	var a := 0.0
	var b := 0.0
	for i in out.size():
		a += (rng.randf_range(-1.0, 1.0) - a) * 0.05
		b += (a - b) * 0.08
		out[i] = b * 5.0
	return out


## Soft chimes: [[pitch in Hz, start in seconds], ...] over a buffer of `seconds`. Each note rises
## without a click and dies away; the whole ends in silence.
static func _chimes(notes: Array, seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	for i in out.size():
		var t := float(i) / RATE
		for note: Array in notes:
			var since: float = t - note[1]
			if since >= 0.0:
				out[i] += minf(since * 60.0, 1.0) * exp(-since * 4.5) \
						* (sin(TAU * note[0] * since) + 0.12 * sin(TAU * 2.0 * note[0] * since))
		out[i] *= minf((seconds - t) * 8.0, 1.0)
	return out


## Sliding door: a soft breath of air as the leaves glide, with no knock.
static func _door() -> PackedFloat32Array:
	var out := _buffer(0.6)
	var rng := _rng(101)
	var low := 0.0
	var lower := 0.0
	for i in out.size():
		var t := float(i) / RATE
		low += (rng.randf_range(-1.0, 1.0) - low) * 0.16
		lower += (low - lower) * 0.06
		out[i] = (low - lower) * pow(sin(PI * t / 0.6), 2.0)
	return out


# ---------------------------------------------------------------- streams

static func _buffer(seconds: float) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	out.resize(int(seconds * RATE))
	return out


static func _rng(seed_value: int) -> RandomNumberGenerator:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	return rng


## A looping stream from noise that runs SEAM seconds past the loop: the end fades into the start, so
## that the loop closes without a click. `pitches` gives the steady part at a time.
static func _loop(samples: PackedFloat32Array, peak: float,
		pitches := Callable()) -> AudioStreamWAV:
	var fade := int(SEAM * RATE)
	var length := samples.size() - fade
	for i in fade:
		var t := float(i) / fade
		samples[i] = samples[i] * sqrt(t) + samples[length + i] * sqrt(1.0 - t)
	samples.resize(length)
	if pitches.is_valid():
		for i in length:
			samples[i] += pitches.call(float(i) / RATE)
	return _wave(samples, peak)


## The samples repeated without end, the loudest at `peak`.
static func _wave(samples: PackedFloat32Array, peak: float) -> AudioStreamWAV:
	var padded := samples.duplicate()
	padded.append_array(samples.slice(0, MARGIN * 2))
	var stream := _once(padded, peak)
	stream.loop_mode = AudioStreamWAV.LOOP_FORWARD
	stream.loop_begin = MARGIN
	stream.loop_end = samples.size() + MARGIN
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
