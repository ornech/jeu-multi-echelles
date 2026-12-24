extends RefCounted
## Sounds synthesised without any audio file, shared by the ramp and the cockpit: buffers of mono
## samples turned into streams, played once or looped without a click.

const RATE := 22050


## Pressure release when the locks let go: a short breath of filtered noise.
static func hiss(seconds: float) -> PackedFloat32Array:
	var out := buffer(seconds)
	var noise := generator(223)
	var low := 0.0
	var lower := 0.0
	for i in out.size():
		var t := float(i) / RATE
		low += (noise.randf_range(-1.0, 1.0) - low) * 0.3
		lower += (low - lower) * 0.04
		out[i] = (low - lower) * pow(sin(PI * t / seconds), 2.0) * exp(-t * 2.5)
	return out


## Damped stop against the end of travel: a low decaying tone, no metallic ring.
static func thud(seconds: float) -> PackedFloat32Array:
	var out := buffer(seconds)
	var noise := generator(227)
	var low := 0.0
	for i in out.size():
		var t := float(i) / RATE
		low += (noise.randf_range(-1.0, 1.0) - low) * 0.05
		var attack := minf(t / 0.012, 1.0)
		out[i] = attack * exp(-t * 11.0) * (sin(TAU * 52.0 * t) + sin(TAU * 78.0 * t) * 0.35 + low * 0.6)
	return out


static func buffer(seconds: float) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	out.resize(int(seconds * RATE))
	return out


static func generator(seed_value: int) -> RandomNumberGenerator:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	return rng


## The samples repeated without end, the loudest at `peak`. Noise does not close by itself: its
## last `fade_s` seconds fade into its start; 0 for tones that end on whole periods. `pitches` gives
## the tones added once the noise is closed, on whole periods of what remains.
static func loop(samples: PackedFloat32Array, peak: float, fade_s := 0.3,
		pitches := Callable()) -> AudioStreamWAV:
	var fade := int(fade_s * RATE)
	var length := samples.size() - fade
	for i in fade:
		var k := float(i) / fade
		samples[i] = samples[i] * sqrt(k) + samples[length + i] * sqrt(1.0 - k)
	samples.resize(length)
	if pitches.is_valid():
		for i in length:
			samples[i] += pitches.call(float(i) / RATE)
	var stream := once(samples, peak)
	stream.loop_mode = AudioStreamWAV.LOOP_FORWARD
	stream.loop_begin = 0
	stream.loop_end = length
	return stream


static func once(samples: PackedFloat32Array, peak: float) -> AudioStreamWAV:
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
