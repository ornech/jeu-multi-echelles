extends RefCounted
## Throwaway mock-up: every sound of the vessel, computed from noise and sines. Hard science
## fiction: nothing is heard from outside; what is heard comes through the air of the rooms and the
## structure of the hull. No sound file, so no licence to track.

const RATE := 22050
## Seconds crossfaded to close a loop without a click.
const SEAM := 0.5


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
		"bridge": _loop(_bridge(12.0 + SEAM), 0.30, func(t: float) -> float:
			return 0.025 * sin(TAU * 235.0 * t)),
		"alarm": _wave(_alarm(1.2), 0.45),
	}


## The sounds heard once: name to stream.
static func shots() -> Dictionary:
	return {
		# Annunciator tones.
		"flip_signal": _once(_tones([[740, 0.22], [0, 0.10], [740, 0.22], [0, 0.10],
				[740, 0.22]]), 0.5),
		"approach_signal": _once(_tones([[587, 0.22], [880, 0.30], [0, 0.18], [587, 0.22],
				[880, 0.45]]), 0.45),
		"cutoff_signal": _once(_tones([[880, 0.22], [587, 0.22], [392, 0.45]]), 0.5),
		"ignition_signal": _once(_tones([[392, 0.18], [523, 0.18], [659, 0.18], [784, 0.40]]), 0.5),
		# Machinery heard through the hull.
		"cutoff": _once(_cutoff(), 0.9),
		"ignite": _once(_ignite(), 0.9),
		"rcs": _once(_rcs(), 0.8),
		"gyro": _once(_gyro(), 0.45),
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


## Bridge: almost silent, a faint fan and a few soft sounds of the instruments.
static func _bridge(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	var rng := _rng(61)
	var a := 0.0
	# [second, pitch, length]
	var blips := [[1.3, 1318.0, 0.07], [1.45, 1760.0, 0.05], [4.8, 988.0, 0.09],
			[7.9, 2093.0, 0.035], [8.0, 2093.0, 0.035], [10.6, 1175.0, 0.12]]
	for i in out.size():
		var t := float(i) / RATE
		a += (rng.randf_range(-1.0, 1.0) - a) * 0.03
		var value := a * 0.9
		for blip: Array in blips:
			var since: float = t - blip[0]
			if since >= 0.0 and since < blip[2]:
				value += 0.22 * sin(TAU * blip[1] * since) * sin(PI * since / blip[2])
		out[i] = value
	return out


## Master alarm: two harsh pitches in turn, then a breath.
static func _alarm(seconds: float) -> PackedFloat32Array:
	var out := _buffer(seconds)
	for i in out.size():
		var t := float(i) / RATE
		var pitch := 960.0 if t < 0.35 else 720.0
		var on := 1.0 if t < 0.7 else 0.0
		var wave := sin(TAU * pitch * t)
		out[i] = on * clampf(wave * 2.2, -1.0, 1.0) \
				* minf(minf(t, absf(0.7 - t)) * 90.0, 1.0)
	return out


# ---------------------------------------------------------------- single sounds

## Soft tones of the annunciator: [[pitch in Hz or 0 for silence, seconds], ...].
static func _tones(notes: Array) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	for note: Array in notes:
		var part := _buffer(note[1])
		if note[0] > 0:
			for i in part.size():
				var t := float(i) / RATE
				var envelope: float = minf(t * 120.0, 1.0) * minf((note[1] - t) * 30.0, 1.0)
				part[i] = envelope * (sin(TAU * note[0] * t) + 0.25 * sin(TAU * 2.0 * note[0] * t))
		out.append_array(part)
	return out


## Drive cutoff: the roar collapses, then the structure rings once as the thrust lets go.
static func _cutoff() -> PackedFloat32Array:
	var out := _buffer(2.4)
	var rng := _rng(71)
	var a := 0.0
	var phase := 0.0
	for i in out.size():
		var t := float(i) / RATE
		var fall := exp(-t * 3.2)
		a += (rng.randf_range(-1.0, 1.0) - a) * (0.01 + 0.2 * fall)
		phase += TAU * (28.0 + 220.0 * fall) / RATE
		var knock := t - 0.65
		var value := a * 1.6 * fall + 0.35 * sin(phase) * exp(-t * 1.8)
		if knock >= 0.0:
			value += 0.9 * sin(TAU * 48.0 * knock) * exp(-knock * 6.0) \
					+ 0.20 * sin(TAU * 273.0 * knock) * exp(-knock * 4.0) \
					+ 0.10 * sin(TAU * 611.0 * knock) * exp(-knock * 5.5)
		out[i] = value
	return out


## Relight: pumps spin up, the drive catches with a bang and swells.
static func _ignite() -> PackedFloat32Array:
	var out := _buffer(3.2)
	var rng := _rng(83)
	var a := 0.0
	var phase := 0.0
	for i in out.size():
		var t := float(i) / RATE
		var spin := clampf(t / 1.3, 0.0, 1.0)
		phase += TAU * (60.0 + 520.0 * spin * spin) / RATE
		var value := 0.22 * sin(phase) * spin * clampf((1.9 - t) * 2.0, 0.0, 1.0)
		var caught := t - 1.3
		if caught >= 0.0:
			var swell := minf(caught * 4.0, 1.0) * clampf((3.2 - t) * 1.2, 0.0, 1.0)
			a += (rng.randf_range(-1.0, 1.0) - a) * (0.03 + 0.25 * exp(-caught * 3.0))
			value += 0.95 * sin(TAU * 42.0 * caught) * exp(-caught * 4.0) + a * 2.2 * swell
		out[i] = value
	return out


## Attitude jets: short valve bursts, each shaking the hull.
static func _rcs() -> PackedFloat32Array:
	var out := _buffer(1.5)
	var rng := _rng(97)
	var low := 0.0
	for i in out.size():
		var t := float(i) / RATE
		var value := 0.0
		var white := rng.randf_range(-1.0, 1.0)
		low += (white - low) * 0.18
		for start: float in [0.0, 0.42, 0.74]:
			var since := t - start
			if since >= 0.0 and since < 0.5:
				value += low * 1.7 * minf(since * 200.0, 1.0) * exp(-since * 11.0) \
						+ 0.7 * sin(TAU * 74.0 * since) * exp(-since * 17.0) \
						+ (white * 0.5 if since < 0.006 else 0.0)
		out[i] = value
	return out


## Reaction wheels while the ship turns: a whine rising then falling.
static func _gyro() -> PackedFloat32Array:
	var out := _buffer(4.2)
	var phase := 0.0
	for i in out.size():
		var t := float(i) / RATE
		var speed := sin(PI * t / 4.2)
		phase += TAU * (110.0 + 390.0 * speed) / RATE
		out[i] = speed * (sin(phase) + 0.4 * sin(phase * 2.01) + 0.2 * sin(phase * 3.0))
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
	var stream := _once(samples, peak)
	stream.loop_mode = AudioStreamWAV.LOOP_FORWARD
	stream.loop_end = samples.size()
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
