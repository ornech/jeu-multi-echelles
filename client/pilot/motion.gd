extends RefCounted
## Motions in the common plane of the world, in doubles: [x, y, vx, vy], in metres and m/s. A
## Vector2 holds seven digits only, thirty metres at the distance of the Moon: motions are added and
## subtracted here, and made a Vector2 once they are seen from something near.


static func still(x: float, y: float) -> PackedFloat64Array:
	return PackedFloat64Array([x, y, 0.0, 0.0])


## At `angle`, in radians, on a circle of `radius_m` covered at `rate` radians a second.
static func turning(angle: float, radius_m: float, rate: float) -> PackedFloat64Array:
	var x := cos(angle) * radius_m
	var y := sin(angle) * radius_m
	return PackedFloat64Array([x, y, -y * rate, x * rate])


static func plus(one: PackedFloat64Array, other: PackedFloat64Array) -> PackedFloat64Array:
	return PackedFloat64Array([one[0] + other[0], one[1] + other[1], one[2] + other[2],
			one[3] + other[3]])


## `one` as seen from `other`.
static func minus(one: PackedFloat64Array, other: PackedFloat64Array) -> PackedFloat64Array:
	return PackedFloat64Array([one[0] - other[0], one[1] - other[1], one[2] - other[2],
			one[3] - other[3]])


## `motion` gone straight on for `seconds`.
static func on(motion: PackedFloat64Array, seconds: float) -> PackedFloat64Array:
	return PackedFloat64Array([motion[0] + motion[2] * seconds, motion[1] + motion[3] * seconds,
			motion[2], motion[3]])


static func position(motion: PackedFloat64Array) -> Vector2:
	return Vector2(motion[0], motion[1])


static func velocity(motion: PackedFloat64Array) -> Vector2:
	return Vector2(motion[2], motion[3])


static func distance(motion: PackedFloat64Array) -> float:
	return sqrt(motion[0] * motion[0] + motion[1] * motion[1])


static func speed(motion: PackedFloat64Array) -> float:
	return sqrt(motion[2] * motion[2] + motion[3] * motion[3])


## The angle of its place, in radians, counter-clockwise from the x axis.
static func angle(motion: PackedFloat64Array) -> float:
	return atan2(motion[1], motion[0])
