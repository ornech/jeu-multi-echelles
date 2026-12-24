extends RefCounted
## The course of a contact beside the vessel, prolonged from the last images of the radar
## (specs/noyau/radar-mfd.md, 3.5). Time is counted in images: 0 at the last one, 1 at the next.
## Positions are pairs of floats (64 bits), as on the radar.


## Where `blip` is `n` images after the last one, its thrust kept as it is.
static func place(blip: Dictionary, n: float) -> Array:
	if blip.vector.is_empty():
		return blip.to
	var found := []
	for axis in 2:
		found.append(blip.to[axis] + (blip.vector[axis] + blip.bend[axis] / 2.0) * n
				+ blip.bend[axis] / 2.0 * n * n)
	return found


static func away(at: Array) -> float:
	return sqrt(at[0] * at[0] + at[1] * at[1])


## When `blip` is the closest between the images `first` and `last`, and at how many metres:
## {n, miss_m}.
static func closest(blip: Dictionary, first: float, last: float) -> Dictionary:
	var best := first
	var miss := INF
	for step in ceili(last - first) + 1:
		var n := minf(first + step, last)
		var distance := away(place(blip, n))
		if distance < miss:
			best = n
			miss = distance
	var low := maxf(best - 1.0, first)
	var high := minf(best + 1.0, last)
	for step in 30:
		var third := (high - low) / 3.0
		if away(place(blip, low + third)) <= away(place(blip, high - third)):
			high -= third
		else:
			low += third
	var n := (low + high) / 2.0
	return {"n": n, "miss_m": away(place(blip, n))}


## Whether `blip` may come within `limit_m` before the image `last`: a quick look before `closest`.
static func may_reach(blip: Dictionary, limit_m: float, last: float) -> bool:
	if blip.vector.is_empty():
		return false
	var reach := away(blip.vector) * (last + 1.0) + away(blip.bend) * (last + 1.0) * (last + 1.0)
	return away(blip.to) - reach <= limit_m


## The seconds a vessel takes to join, at rest beside it, one at `at` metres that moves away at
## `velocity` metres per second: a thrust, then another, of the same length and at most `thrust`.
static func meeting_s(at: Array, velocity: Array, thrust: float) -> float:
	if thrust <= 0.0:
		return INF
	var low := 0.0
	var high := 1.0
	while not _joins(at, velocity, thrust, high) and high < 1.0e9:
		low = high
		high *= 2.0
	for step in 30:
		var middle := (low + high) / 2.0
		if _joins(at, velocity, thrust, middle):
			high = middle
		else:
			low = middle
	return high


static func _joins(at: Array, velocity: Array, thrust: float, seconds: float) -> bool:
	var first := []
	var second := []
	for axis in 2:
		first.append(4.0 * at[axis] / seconds / seconds + 3.0 * velocity[axis] / seconds)
		second.append(4.0 * at[axis] / seconds / seconds + velocity[axis] / seconds)
	return maxf(away(first), away(second)) <= thrust
