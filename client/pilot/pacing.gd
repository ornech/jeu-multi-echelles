extends RefCounted
## How fast a vessel covers the way of its route (route.gd): it gathers speed, then loses it, at an
## even rate, and its last moments are slow. Near the place it comes to, the way left is divided by the
## same number in the same time, from hundreds of kilometres to a few metres, so that the ground, the
## base and the berth each have their time in sight, although the time of the world runs fast. It leaves
## a place in the same way, faster.
##
## Display only. Lengths in metres, times in world seconds.

## The slow part of a short flight: the time its way left takes to be divided by e, as a share of it.
const SHORT := 1.0 / 20.0
## A departure is this much quicker than an arrival.
const LEAVING := 0.5
## The length of the last moment, at most as a share of the way.
const NEAREST := 1.0 / 1000.0
const HALVINGS := 60


## The law of a way of `length` covered in `span`: `fold` is the time, at most, the way left takes to be
## divided by e near the end, `near` the length under which the vessel comes to rest. Without a `slow`
## start the vessel comes at speed, and only slows down.
static func plan(length: float, span: float, fold: float, near: float, slow := true) -> Dictionary:
	var law := {"length": length, "span": span, "near": minf(near, length * NEAREST),
			"fold": minf(fold, span * SHORT), "slow": slow, "push": 0.0}
	if length < 1.0e-3:
		return law
	var least: float = law.near / pow(law.fold, 2.0)
	var low := log(least)
	var high := log(least) + 60.0
	for step in HALVINGS:
		var push := exp((low + high) / 2.0)
		if _covers(law, push) < length:
			low = log(push)
		else:
			high = log(push)
	law.push = exp((low + high) / 2.0)
	_covers(law, law.push)
	return law


## The way covered in the span by a vessel that pushes at `push`, in m/s², which sets the times and the
## speeds of `law` between its parts; infinite when the slow parts leave no time for the others.
static func _covers(law: Dictionary, push: float) -> float:
	var last := _slow(law.near, law.fold, push)
	var first := _slow(law.near, law.fold * LEAVING, push) if law.slow else PackedFloat64Array([0.0, 0.0, 0.0])
	var even: float = law.span - last[0] - first[0]
	var gathering := (even + (last[2] - first[2]) / push) / 2.0 if law.slow else 0.0
	if even <= 0.0 or gathering < 0.0 or gathering > even:
		return INF
	var losing := even - gathering
	law.first = first
	law.last = last
	law.gathering = gathering
	law.losing = losing
	return first[1] + first[2] * gathering + push * gathering * gathering / 2.0 \
			+ last[1] + last[2] * losing + push * losing * losing / 2.0


## The slow part near a place: how long it lasts until the vessel pushes at `push`, how long its way is
## and the speed at its end.
static func _slow(near: float, fold: float, push: float) -> PackedFloat64Array:
	var x := maxf(log(push * fold * fold / near), 0.0)
	return [x * fold, near * (exp(x) - 1.0 - x), near / fold * (exp(x) - 1.0)]


## The way covered `elapsed` seconds after the departure, and the speed: x, then y.
static func at(law: Dictionary, elapsed: float) -> PackedFloat64Array:
	if law.push == 0.0 or elapsed <= 0.0 and law.slow:
		return [0.0, 0.0]
	var left: float = law.span - maxf(elapsed, 0.0)
	if left <= 0.0:
		return [law.length, 0.0]
	if left < law.last[0]:
		var x: float = left / law.fold
		return [law.length - law.near * (exp(x) - 1.0 - x), law.near / law.fold * (exp(x) - 1.0)]
	if left <= law.last[0] + law.losing:
		var t: float = left - law.last[0]
		return [law.length - law.last[1] - law.last[2] * t - law.push * t * t / 2.0,
				law.last[2] + law.push * t]
	if elapsed < law.first[0]:
		var fold: float = law.fold * LEAVING
		var x := elapsed / fold
		return [law.near * (exp(x) - 1.0 - x), law.near / fold * (exp(x) - 1.0)]
	var t: float = elapsed - law.first[0]
	return [law.first[1] + law.first[2] * t + law.push * t * t / 2.0, law.first[2] + law.push * t]
