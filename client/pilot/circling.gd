extends RefCounted
## The circle the vessel holds under thrust around the one it joined (specs/noyau/rendez-vous.md,
## 3.4 ter), from the `circle` of the `pilot` message. Display only: the kernel decides. In metres,
## m/s and world ms.

const Orbiting := preload("res://pilot/orbiting.gd")
const Motion := preload("res://pilot/motion.gd")


## The vessel in the frame of the message at `time_ms`, as a motion of motion.gd.
static func course(circle: Dictionary, time_ms: float) -> PackedFloat64Array:
	var centre := PackedFloat64Array([float(circle.centre_x_m), float(circle.centre_y_m),
			float(circle.centre_velocity_x_mm_s) / 1000.0, float(circle.centre_velocity_y_mm_s) / 1000.0])
	return Motion.plus(Motion.on(centre, (time_ms - float(circle.start_ms)) / 1000.0),
			out(circle, time_ms))


## The vessel seen from the centre. The first lap widens the circle; once dry, it goes straight on.
static func out(circle: Dictionary, time_ms: float) -> PackedFloat64Array:
	var start := float(circle.start_ms)
	var held := clampf(time_ms, start, maxf(float(circle.dry_ms), start))
	var lap := float(circle.lap_ms)
	var done := clampf((held - start) / lap, 0.0, 1.0)
	var wide := done * done * (3.0 - 2.0 * done)
	var widening := 6.0 * done * (1.0 - done) / (lap / 1000.0)
	var ring := Motion.turning(turned(circle, held), float(circle.radius_m), Orbiting.rate(circle))
	return Motion.on(PackedFloat64Array([ring[0] * wide, ring[1] * wide,
			ring[2] * wide + ring[0] * widening, ring[3] * wide + ring[1] * widening]),
			(time_ms - held) / 1000.0)


## How far it has turned at `time_ms`, in radians, counter-clockwise.
static func turned(circle: Dictionary, time_ms: float) -> float:
	var start := float(circle.start_ms)
	return Orbiting.rate(circle) * (clampf(time_ms, start, maxf(float(circle.dry_ms), start))
			- start) / 1000.0


## The way the nose points: to the centre, as the thrust.
static func nose(circle: Dictionary, time_ms: float) -> Vector2:
	return Vector2.LEFT.rotated(turned(circle, time_ms))


## The thrust that holds a circle of `radius_m` in laps of `lap_s`, in mm/s², rounded up.
static func acceleration(radius_m: float, lap_s: float) -> int:
	return ceili(4.0 * PI * PI * radius_m * 1000.0 / (lap_s * lap_s))
