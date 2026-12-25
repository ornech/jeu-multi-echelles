extends RefCounted
## The circle the vessel holds under thrust around the one it joined (specs/noyau/rendez-vous.md,
## 3.4 ter), from the `circle` of the `pilot` message. Display only: the kernel decides. In metres,
## m/s and world ms.

const Orbiting := preload("res://pilot/orbiting.gd")


## The vessel at `time_ms`: {"position", "velocity"} in the frame of the message, and "out", where it
## is from the centre. The first lap widens the circle; once dry, the vessel goes straight on.
static func state(circle: Dictionary, time_ms: float) -> Dictionary:
	var start := float(circle.start_ms)
	var held := clampf(time_ms, start, maxf(float(circle.dry_ms), start))
	var lap := float(circle.lap_ms)
	var done := clampf((held - start) / lap, 0.0, 1.0)
	var wide := done * done * (3.0 - 2.0 * done)
	var widening := 6.0 * done * (1.0 - done) / (lap / 1000.0)
	var ring := Orbiting.circle({"x_m": circle.radius_m, "y_m": 0, "start_ms": start,
			"mean_motion_ndeg_per_day": circle.mean_motion_ndeg_per_day}, held)
	var pace: Vector2 = ring.velocity * wide + ring.position * widening
	var out: Vector2 = ring.position * wide + pace * maxf(time_ms - held, 0.0) / 1000.0
	var drift := Vector2(float(circle.centre_velocity_x_mm_s),
			float(circle.centre_velocity_y_mm_s)) / 1000.0
	var centre := Vector2(float(circle.centre_x_m), float(circle.centre_y_m)) \
			+ drift * (time_ms - start) / 1000.0
	return {"position": centre + out, "velocity": drift + pace, "out": out}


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
