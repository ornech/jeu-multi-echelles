extends RefCounted

## The flights the kernel flies (flights.json, written by crates/server/tests/client_flights.rs), as
## the player sees them: each `pilot` image is played at its pace, and the sky looked at in between.

const SkyState := preload("res://pilot/sky_state.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const Motion := preload("res://pilot/motion.gd")
const Windshield := preload("res://pilot/windshield.gd")
const FLIGHTS := "res://tests/flights.json"
const SETTINGS := "res://data/pilote.json"
## An image comes every so many real milliseconds, and the sky is looked at this often.
const IMAGE_MS := 15000
const LOOK_MS := 250

var failures := 0
var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
var _flown: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(FLIGHTS))


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAILED: " + label)


func run() -> int:
	check(_flown.trips.size() > 5, "no flight to play")
	for named: String in _flown.trips:
		_check_followed(named)
		_check_cut(named)
		_check_departure(named)
	for named: String in ["hop", "to_the_moon", "on_the_moon", "resumed", "jump_to_a_base"]:
		_check_landing(named)
	_check_through_the_jump()
	_check_adrift()
	return failures


## The names of the trips.
func trips() -> Array:
	return _flown.trips.keys()


## The images of a trip, each with its whole flight: the file says `true` for the one of the image before.
func images(named: String) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	var flight := {}
	for image: Dictionary in _flown.trips[named]:
		var whole := image.duplicate()
		if image.has("flight"):
			if image.flight is Dictionary:
				flight = image.flight
			whole.flight = flight
		found.append(whole)
	return found


## The sky of the kernel, before any image.
func sky() -> SkyState:
	var found := SkyState.new()
	found.aim_settings = settings.aim
	found.take_sky((_flown.sky as Dictionary).duplicate(true))
	return found


## The sky once the images of a trip came up to `count`; the last came at the real time returned by
## `came_ms`.
func sky_after(named: String, count: int) -> SkyState:
	var found := sky()
	var all := images(named)
	for index in count:
		found.take_pilot(all[index], came_ms(index))
	return found


static func came_ms(index: int) -> int:
	return index * IMAGE_MS


## The index of the image that moors the vessel at the end of a trip.
func moored_at(named: String) -> int:
	var all := images(named)
	var index := all.size() - 1
	while index > 0 and all[index - 1].vessel.get("berth") != null:
		index -= 1
	return index


## The vessel is where the kernel has it, never in a body; its place, its speed and its nose never
## step, neither along its way nor when an image comes.
func _check_followed(named: String) -> void:
	var seen := sky()
	var all := images(named)
	var last := {}
	var worst := {"off": 0.0, "off_index": -1, "step": 0.0, "gap": 0.0, "push": 0.0, "turn": 0.0, "low": INF}
	for index in all.size():
		var now := came_ms(index)
		var cuts := seen.cuts
		var before := _look(seen, now) if index > 0 else {}
		seen.take_pilot(all[index], now)
		if seen.cuts != cuts:
			last = {}
			before = {}
		if index == 0 or all[index].get("flight", {}).get("departure_ms") \
				!= all[index - 1].get("flight", {}).get("departure_ms"):
			# The nose may turn when a flight is ordered: the windshield swings to it.
			last = {}
			before.erase("aim")
		if not _jumping(all[index]):
			var told := Vector2(all[index].x_m, all[index].y_m)
			var off := seen.vessel(now).distance_to(told) - _rounding(told)
			if off > worst.off:
				worst.off = off
				worst.off_index = index
		for ms in range(0, IMAGE_MS, LOOK_MS):
			var look := _look(seen, now + ms)
			if ms == 0 and before.has("own"):
				worst.step = maxf(worst.step, Motion.distance(Motion.minus(look.own, before.own)))
			if ms == 0 and before.has("aim"):
				worst.turn = maxf(worst.turn, absf(look.aim.angle_to(before.aim)))
			if not last.is_empty() and not _jumping(all[index]):
				var seconds := LOOK_MS * seen.time_rate / 1000.0
				var way := Motion.minus(look.own, last.own)
				var told := (Motion.velocity(look.own) + Motion.velocity(last.own)) / 2.0 * seconds
				# What the engines give, and a little more for a place that turns with its body.
				var push := maxf(look.push, last.push) + 2.0
				worst.gap = maxf(worst.gap, Motion.position(way).distance_to(told) / (push * seconds * seconds))
				worst.push = maxf(worst.push, Motion.velocity(way).length() / seconds / push)
				worst.turn = maxf(worst.turn, absf(look.aim.angle_to(last.aim)))
			for key in seen.around():
				var out := Motion.minus(look.own, seen.carried(key, seen.world_ms(now + ms)))
				worst.low = minf(worst.low, Motion.distance(out) - float(seen.bodies[key].radius_m))
			last = look
	check(worst.off < 2.0, "%s: %f m off the kernel at image %d" % [named, worst.off, worst.off_index])
	check(worst.step < 2.0, "%s: the vessel steps by %f m at an image" % [named, worst.step])
	check(worst.gap < 0.3, "%s: the vessel jumps by %f of its push" % [named, worst.gap])
	check(worst.push < 1.1, "%s: the speed breaks by %f of its push" % [named, worst.push])
	check(worst.turn < 0.15, "%s: the nose turns at once by %f" % [named, worst.turn])
	check(worst.low > -2.0, "%s: %f m in a body" % [named, -worst.low])


## A Vector2 holds seven digits.
static func _rounding(place: Vector2) -> float:
	return place.length() * 1.2e-7


static func _look(seen: SkyState, now: int) -> Dictionary:
	var time := seen.world_ms(now)
	var flight: Dictionary = seen.pilot.get("flight", {})
	var push := 0.0
	if not flight.is_empty():
		var flown := Flight.exact(flight, time)
		push = Vector2(flown[4], flown[5]).length()
	return {"own": seen.course(time), "aim": seen.aim(time), "push": push}


static func _jumping(image: Dictionary) -> bool:
	return not (image.vessel.get("jump", {}) as Dictionary).is_empty()


## RESET NAV anywhere on a flight, answered by the kernel: the vessel keeps its place, its speed and its
## nose, then goes straight on.
func _check_cut(named: String) -> void:
	var all := images(named)
	var seen := sky()
	for index in all.size():
		var now := came_ms(index)
		if index > 0 and all[index - 1].has("flight") and all[index].has("flight") and index % 7 == 0:
			var own := seen.course(seen.world_ms(now))
			var looked := seen.aim(seen.world_ms(now))
			var cut := all[index].duplicate()
			cut.erase("flight")
			cut.vessel = {"berth": null}
			var drifting := sky()
			drifting.take_pilot(all[index - 1], came_ms(index - 1))
			drifting.take_pilot(cut, now)
			for later: int in [0, 60, 2400]:
				var time := drifting.world_ms(now + later)
				var there := Motion.minus(drifting.course(time),
						Motion.on(own, later * seen.time_rate / 1000.0))
				check(Motion.distance(there) < 5.0 and Motion.speed(there) < 0.1,
						"%s cut at image %d: %f m and %f m/s off" % [named, index,
						Motion.distance(there), Motion.speed(there)])
				check(drifting.aim(time).dot(looked) > 0.9999, "%s cut at image %d: the nose turns"
						% [named, index])
		seen.take_pilot(all[index], now)


## Out of a berth: even moored the wrong way round, the vessel has turned to its way before it has gone
## anywhere, then climbs with its nose along that way, seen from the place it leaves.
func _check_departure(named: String) -> void:
	var all := images(named)
	var first := 0
	while first < all.size() and not all[first].has("flight"):
		first += 1
	if first == all.size():
		check(false, named + ": no departure")
		return
	var seen := sky_after(named, first + 1)
	var flight: Dictionary = seen.pilot.flight
	var dock := seen.dock_named(str(flight.from))
	var departure := float(flight.departure_ms)
	var leave: Dictionary = settings.camera_leave
	check(seen.leaving(departure, float(leave.for_s) * 1000.0), named + ": does not leave")
	check(not seen.leaving(departure + float(leave.for_s) * 1001.0 * seen.time_rate,
			float(leave.for_s) * 1000.0), named + ": leaves for ever")
	var shown := -seen.aim(departure)
	var rate := 0.0
	var last := minf(12000.0, (float(flight.arrival_ms) - departure) * 0.2 / seen.time_rate)
	for real in range(0, roundi(last), LOOK_MS):
		var time := departure + real * seen.time_rate
		var own := Flight.exact(flight, time)
		var gone := Motion.minus(own, seen.place(dock, time))
		var nose: Vector2 = seen.camera(time, float(settings.eye_m)).aim
		var turn := Windshield.swung(rad_to_deg(shown.angle_to(nose)), rate, LOOK_MS,
				float(leave.turn_deg_s), float(leave.gain_deg_s2))
		shown = shown.rotated(deg_to_rad(turn[0]))
		rate = turn[1]
		var way := Motion.velocity(gone).normalized()
		var what := "%s, %d ms after the berth" % [named, real]
		if real > 3000:
			check(shown.dot(way) > 0.0, what + ": backs out")
		if real > 7000:
			check(shown.dot(way) > cos(deg_to_rad(3.0)), "%s: %.1f degrees off its way" % [what,
					rad_to_deg(shown.angle_to(way))])


## Down on a base: that base straight ahead on the ground, along a gentle slope, ever slower, the last ten
## kilometres long enough to be seen; the clamps close on a vessel that does not turn, which then
## stays with its berth.
func _check_landing(named: String) -> void:
	var end := moored_at(named)
	var seen := sky_after(named, end)
	var flight: Dictionary = seen.pilot.get("flight", seen.last_flight)
	var dock := seen.reached(flight)
	var landed := roundi(came_ms(end - 1) \
			+ (float(flight.arrival_ms) - float(seen.pilot.time_ms)) / seen.time_rate)
	var span := (float(flight.arrival_ms) - float(flight.departure_ms)) / seen.time_rate
	var eye_m := float(settings.eye_m)
	var last := {}
	var near_ms := 0
	for left in range(mini(60000, roundi(span * 0.3)), 0, -LOOK_MS):
		var time := seen.world_ms(landed - left)
		var own := seen.course(time)
		var ground: Dictionary = seen.globes.ground(seen, own, time, eye_m)
		var what := "%s, %d ms before the berth" % [named, left]
		check(ground.body == dock.body and ground.base == dock.name and ground.whole == 1.0,
				"%s: over %s, %s" % [what, ground.body, ground.base])
		check(absf(ground.from_base.y) < 1.0, "%s: the base %f m aside" % [what, ground.from_base.y])
		check(seen.to_dock(dock, time).dot(seen.aim(time)) > 0.0, what + ": the base is behind")
		var away := Motion.distance(Motion.minus(seen.place(dock, time), own))
		if away < 10000.0:
			near_ms += LOOK_MS
		if not last.is_empty() and away > 10.0:
			var pace: float = last.away - away
			check(pace > 0.0 and pace < last.pace * 1.01 + 0.5, "%s: %f m after %f" % [what, pace,
					last.pace])
			last.pace = pace
			last.away = away
		else:
			last = {"away": away, "pace": INF}
	check(near_ms > minf(15000.0, span / 8.0), "%s: the last 10 km last %d ms" % [named, near_ms])
	var at_rest := seen.world_ms(landed + 100)
	var pointed := seen.aim(at_rest)
	check(Motion.distance(Motion.minus(seen.place(dock, at_rest), seen.course(at_rest))) < 0.01,
			named + ": off its berth")
	seen.take_pilot(images(named)[end], came_ms(end))
	check(seen.moored(), named + ": not moored")
	at_rest = seen.world_ms(came_ms(end))
	var turned := seen.bearing(dock, at_rest) - seen.bearing(dock, float(flight.arrival_ms))
	check(absf(seen.aim(at_rest).angle_to(pointed)) < absf(turned) + 0.001, named + ": turns once moored")
	var later := at_rest + 7200000.0
	turned = seen.bearing(dock, later) - seen.bearing(dock, at_rest)
	check(absf(seen.aim(later).angle_to(seen.aim(at_rest).rotated(turned))) < 0.001,
			named + ": turns away from its berth")


## The view holds while the jump charges, and starts anew once it is over.
func _check_through_the_jump() -> void:
	var all := images("jump_to_a_base")
	var start := 0
	while not _jumping(all[start]):
		start += 1
	var over := start
	while _jumping(all[over]):
		over += 1
	var seen := sky_after("jump_to_a_base", start)
	var time := seen.world_ms(came_ms(start))
	var before := seen.camera(time, float(settings.eye_m))
	var cuts := seen.cuts
	seen.take_pilot(all[start], came_ms(start))
	var held := seen.camera(time, float(settings.eye_m))
	check(Motion.distance(Motion.minus(held.eye, before.eye)) < 1000.0,
			"the vessel leaves its place while the jump charges")
	check((held.aim as Vector2).dot(before.aim) > 0.999, "the aim swings while the jump charges")
	check(seen.cuts == cuts, "the view starts anew at the order")
	for index in range(start + 1, over + 1):
		check(seen.cuts == cuts, "the view starts anew in the jump")
		seen.take_pilot(all[index], came_ms(index))
	check(seen.cuts == cuts + 1, "the emergence does not start the view anew")


## Out of a flight the vessel drifts straight on, and the flight taken up again starts from there.
func _check_adrift() -> void:
	var all := images("resumed")
	var found := 0
	for index in range(1, all.size()):
		var seen := sky_after("resumed", index)
		if not seen.adrift() or index > 20:
			continue
		found += 1
		var next: Dictionary = all[index]
		var told := Vector2(next.x_m, next.y_m)
		check(seen.vessel(came_ms(index)).distance_to(told) < 2.0 + _rounding(told),
				"adrift, %f m off the kernel" % seen.vessel(came_ms(index)).distance_to(told))
	check(found > 3, "the vessel is never adrift")
