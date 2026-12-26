extends RefCounted
## The vessel on the orbit it takes around a body without station (specs/noyau/mise-en-orbite.md,
## 3.3), from the `orbit` of the `pilot` message. Display only: the kernel decides. Everything is
## seen from the centre of the body, in metres, m/s and world ms.

const Motion := preload("res://pilot/motion.gd")
const DAY_S := 86400.0


## The turn of the orbit, in radians a second; negative when retrograde.
static func rate(orbit: Dictionary) -> float:
	return deg_to_rad(float(orbit.mean_motion_ndeg_per_day) / 1.0e9) / DAY_S


static func radius(orbit: Dictionary) -> float:
	return start(orbit).length()


## Where the vessel joins the circle.
static func start(orbit: Dictionary) -> Vector2:
	return Vector2(float(orbit.x_m), float(orbit.y_m))


## On the circle at `time_ms`, as a motion of motion.gd.
static func circle(orbit: Dictionary, time_ms: float) -> PackedFloat64Array:
	var turn := rate(orbit)
	var joined := atan2(float(orbit.y_m), float(orbit.x_m))
	var wide := sqrt(float(orbit.x_m) * float(orbit.x_m) + float(orbit.y_m) * float(orbit.y_m))
	return Motion.turning(joined + turn * (time_ms - float(orbit.start_ms)) / 1000.0, wide, turn)


## The time of a lap, in ms, at `radius_m` from the centre of a body whose gravitational parameter
## is `gm_micro_km3_s2`, in millionths of km³/s².
static func lap_ms(radius_m: float, gm_micro_km3_s2: float) -> float:
	return TAU * sqrt(radius_m ** 3 / (gm_micro_km3_s2 * 1000.0)) * 1000.0 \
			if gm_micro_km3_s2 > 0.0 else 0.0
