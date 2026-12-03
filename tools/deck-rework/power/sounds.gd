extends RefCounted
## Throwaway mock-up: the sounds of the electrical system, computed once. The crackle of a shorted
## network: clusters of short sparks of softened noise over a faint arc buzz, a loop played louder
## or softer as the arc wavers. The systems coming back: a soft hum and the breath of the fans
## swelling, then settling.

const RATE := 22050
const SECONDS := 3.0
const PEAK := 0.7


static func crackle() -> AudioStreamWAV:
	var length := int(RATE * SECONDS)
	var samples := PackedFloat32Array()
	samples.resize(length)
	var rng := RandomNumberGenerator.new()
	rng.seed = 11
	var envelope := PackedFloat32Array()
	envelope.resize(length)
	var at := 0
	while at < length:
		# Sparks come in bursts, with a quiet moment now and then.
		at += int(rng.randf_range(0.003, 0.05) * RATE)
		if rng.randf() < 0.1:
			at += int(rng.randf_range(0.12, 0.35) * RATE)
		var spark := int(rng.randf_range(0.002, 0.016) * RATE)
		var strength := rng.randf_range(0.15, 1.0)
		for i in spark:
			if at + i >= length:
				break
			var fade := exp(-5.0 * i / spark)
			samples[at + i] += strength * fade * rng.randf_range(-1.0, 1.0)
			envelope[at + i] = maxf(envelope[at + i], strength * fade)
		at += spark
	# The arc hums at twice a 50 Hz ripple while it sparks.
	var held := 0.0
	for i in length:
		held = maxf(envelope[i], held * 0.9993)
		var t := float(i) / RATE
		samples[i] += 0.18 * held * (sin(TAU * 100.0 * t) + 0.4 * sin(TAU * 300.0 * t))
	# Soften the edges of the sparks.
	var smooth := 0.0
	var top := 0.0
	for i in length:
		smooth += 0.45 * (samples[i] - smooth)
		samples[i] = smooth
		top = maxf(top, absf(smooth))
	var wav := _wav(samples, top, PEAK)
	wav.loop_mode = AudioStreamWAV.LOOP_FORWARD
	wav.loop_end = length
	return wav


## Once: the hum rises from 50 to 100 Hz in a second without sweeping on, the fans' breath grows
## under it; all of it swells softly and fades into the room.
static func power_up() -> AudioStreamWAV:
	var length := int(RATE * 3.2)
	var samples := PackedFloat32Array()
	samples.resize(length)
	var rng := RandomNumberGenerator.new()
	rng.seed = 23
	var phase := 0.0
	var breath := 0.0
	var top := 0.0
	for i in length:
		var t := float(i) / RATE
		var pitch := 100.0 - 50.0 * exp(-t / 0.45)
		phase += TAU * pitch / RATE
		var swell := 0.5 - 0.5 * cos(PI * minf(t / 0.9, 1.0))
		var fade := clampf((3.2 - t) / 1.4, 0.0, 1.0)
		var opening := 0.02 + 0.1 * minf(t / 1.6, 1.0)
		breath += opening * (rng.randf_range(-1.0, 1.0) - breath)
		samples[i] = swell * fade * (0.6 * sin(phase) + 0.2 * sin(phase * 3.0)
				+ 1.6 * minf(t / 1.6, 1.0) * breath)
		top = maxf(top, absf(samples[i]))
	return _wav(samples, top, 0.5)


static func _wav(samples: PackedFloat32Array, top: float, peak: float) -> AudioStreamWAV:
	var bytes := PackedByteArray()
	bytes.resize(samples.size() * 2)
	for i in samples.size():
		bytes.encode_s16(i * 2, int(clampf(samples[i] / top * peak, -1.0, 1.0) * 32767.0))
	var wav := AudioStreamWAV.new()
	wav.format = AudioStreamWAV.FORMAT_16_BITS
	wav.mix_rate = RATE
	wav.stereo = false
	wav.data = bytes
	return wav
