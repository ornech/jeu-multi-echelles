extends RefCounted
## The vessel on the orbit it takes around a body without station (specs/noyau/mise-en-orbite.md,
## 3.3), from the `orbit` of the `pilot` message. Display only: the kernel decides. Everything is
## seen from the centre of the body, in metres, m/s and world ms.

const DAY_S := 86400.0


## The turn of the orbit, in radians a second; negative when retrograde.
static func rate(orbit: Dictionary) -> float:
	return deg_to_rad(float(orbit.mean_motion_ndeg_per_day) / 1.0e9) / DAY_S


static func radius(orbit: Dictionary) -> float:
	return start(orbit).length()


## Where the vessel joins the circle.
static func start(orbit: Dictionary) -> Vector2:
	return Vector2(float(orbit.x_m), float(orbit.y_m))


## On the circle at `time_ms`: {"position", "velocity"}.
static func circle(orbit: Dictionary, time_ms: float) -> Dictionary:
	var turn := rate(orbit)
	var position := start(orbit).rotated(turn * (time_ms - float(orbit.start_ms)) / 1000.0)
	return {"position": position, "velocity": position.orthogonal() * -turn}


## Before the circle: on the straight line from `from`, at `departure_ms`, to where it joins it. The
## kernel gives the ends alone; the pace shown slows down to the speed of the orbit, along which
## the line arrives, so nothing breaks there.
static func insertion(orbit: Dictionary, from: Vector2, departure_ms: float,
		time_ms: float) -> Dictionary:
	var way := start(orbit) - from
	var span_s := maxf(float(orbit.start_ms) - departure_ms, 1.0) / 1000.0
	var left := 1.0 - clampf((time_ms - departure_ms) / 1000.0 / span_s, 0.0, 1.0)
	var even := minf(absf(rate(orbit)) * radius(orbit) * span_s / maxf(way.length(), 1.0), 1.0)
	var done := even * (1.0 - left) + (1.0 - even) * (1.0 - left ** 4)
	var pace := even + (1.0 - even) * 4.0 * left ** 3
	return {"position": from + way * done, "velocity": way * pace / span_s}


## The time of a lap, in ms, at `radius_m` from the centre of a body whose gravitational parameter
## is `gm_micro_km3_s2`, in millionths of km³/s².
static func lap_ms(radius_m: float, gm_micro_km3_s2: float) -> float:
	return TAU * sqrt(radius_m ** 3 / (gm_micro_km3_s2 * 1000.0)) * 1000.0 \
			if gm_micro_km3_s2 > 0.0 else 0.0
