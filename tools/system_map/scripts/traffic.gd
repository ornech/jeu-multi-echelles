extends RefCounted
## Where the vessels of the history are at the displayed date, and the tracks of
## those in flight (specs/noyau/carte-vaisseaux-en-mouvement.md, 3.3). No display
## node here.
##
## A situation is {"kind", "station", "flight"}: "docked" at a station, "arrived"
## at a station and not yet moored, "flying", "adrift", "away" (neither moored nor
## ever gone), "outside" the history, or "unknown" for a vessel the history does
## not follow at that time. "station" is -1 and "flight" empty when they do not
## apply.

const History := preload("res://scripts/history.gd")
const Loader := preload("res://scripts/history_loader.gd")


static func situation(history: Dictionary, id: int, time_ms: int) -> Dictionary:
	if not History.covers(history, time_ms):
		return _found("outside")
	if not history.vessels.has(id):
		return _found("unknown")
	var vessel: Dictionary = history.vessels[id]
	var at := History.last_at(vessel.series.t_ms, time_ms)
	if at < 0:
		return _found("unknown")
	if vessel.series.station[at] != Loader.NONE:
		return _found("docked", vessel.series.station[at])
	var flight := flight_at(vessel, time_ms)
	if flight.is_empty():
		return _found("away")
	if time_ms < flight.end:
		return _found("flying", Loader.NO_STATION, flight)
	if flight.dry:
		return _found("adrift")
	return _found("arrived", flight.destination)


## The last flight that left at time_ms or before; empty without one.
static func flight_at(vessel: Dictionary, time_ms: int) -> Dictionary:
	var at := History.last_at(vessel.departures, time_ms)
	return {} if at < 0 else vessel.flights[at]


## Position [x, y] in metres and velocity [vx, vy] in mm/s of the common plane of
## the kernel, on straight lines between the points of the flight.
static func motion(flight: Dictionary, time_ms: int) -> PackedFloat64Array:
	var times: PackedInt64Array = flight.t_ms
	var before := maxi(History.last_at(times, time_ms), 0)
	var after := mini(before + 1, times.size() - 1)
	var share := 0.0
	if after > before:
		share = clampf(float(time_ms - times[before]) / (times[after] - times[before]), 0.0, 1.0)
	var found := PackedFloat64Array()
	for column in ["x", "y", "vx", "vy"]:
		found.append(lerpf(flight[column][before], flight[column][after], share))
	return found


## What places a flight on the map: {"centre": body, "start", "chord", "side"},
## the three vectors in km, start being relative to the centre. Empty when the map
## does not show one of its stations.
static func frame(state: RefCounted, flight: Dictionary) -> Dictionary:
	var bodies: Array = []
	for station in [flight.origin, flight.destination]:
		var entry: Variant = state.world.entries.get("station:%d" % station)
		if entry == null:
			return {}
		bodies.append(entry.body)
	var model: Dictionary = state.model
	var centre := _common_centre(model, bodies[0], bodies[1])
	var start: PackedFloat64Array = state.offset(
			bodies[0], centre, History.jd_of(state, flight.departure))
	var end: PackedFloat64Array = state.offset(
			bodies[1], centre, History.jd_of(state, flight.arrival))
	var chord := PackedFloat64Array([end[0] - start[0], end[1] - start[1], end[2] - start[2]])
	# The moon of the trip, the destination when there are two.
	var moon: String = bodies[1] if bodies[1] != centre else bodies[0]
	return {"centre": centre, "start": start, "chord": chord,
			"side": _side(_normal(model.bodies[moon]), chord)}


## A point of the common plane of the kernel, in metres, as a point of the map in
## km at the displayed date: D + a (A - D) + b n x (A - D), on the chord of the map.
static func place(state: RefCounted, flight: Dictionary, placed: Dictionary, x: float,
		y: float) -> PackedFloat64Array:
	var chord_x: float = flight.to[0] - flight.from[0]
	var chord_y: float = flight.to[1] - flight.from[1]
	var from_x: float = x - flight.from[0]
	var from_y: float = y - flight.from[1]
	var square := chord_x * chord_x + chord_y * chord_y
	var along := (from_x * chord_x + from_y * chord_y) / square
	var across := (from_y * chord_x - from_x * chord_y) / square
	var centre: PackedFloat64Array = state.position(placed.centre)
	var point := PackedFloat64Array()
	for axis in 3:
		point.append(centre[axis] + placed.start[axis] + along * placed.chord[axis]
				+ across * placed.side[axis])
	return point


## The point of the map where a flying vessel is; empty when it cannot be placed.
static func position(state: RefCounted, flight: Dictionary, time_ms: int) -> PackedFloat64Array:
	var placed := frame(state, flight)
	if placed.is_empty():
		return PackedFloat64Array()
	var at := motion(flight, time_ms)
	return place(state, flight, placed, at[0], at[1])


## The track of a flight, flat x, y, z in km, split at the vessel: {"travelled",
## "remaining"}. Empty when it cannot be placed.
static func track(state: RefCounted, flight: Dictionary, time_ms: int) -> Dictionary:
	var placed := frame(state, flight)
	if placed.is_empty():
		return {}
	var travelled := PackedFloat64Array()
	var remaining := PackedFloat64Array()
	var at := motion(flight, time_ms)
	var here := place(state, flight, placed, at[0], at[1])
	for index in flight.t_ms.size():
		if flight.t_ms[index] < time_ms:
			travelled.append_array(
					place(state, flight, placed, flight.x[index], flight.y[index]))
	travelled.append_array(here)
	remaining.append_array(here)
	for index in flight.t_ms.size():
		if flight.t_ms[index] > time_ms:
			remaining.append_array(
					place(state, flight, placed, flight.x[index], flight.y[index]))
	return {"travelled": travelled, "remaining": remaining}


static func _found(kind: String, station := Loader.NO_STATION, flight := {}) -> Dictionary:
	return {"kind": kind, "station": station, "flight": flight}


## The nearest body both orbit, or one of them when it is orbited by the other;
## two places of one moon are counted from its central body.
static func _common_centre(model: Dictionary, first: String, second: String) -> String:
	if first == second:
		return model.bodies[first].get("centre", first)
	var above := {}
	var current := first
	while current != model.star_id:
		above[current] = true
		current = model.bodies[current].centre
	current = second
	while current != model.star_id and not above.has(current):
		current = model.bodies[current].centre
	return current


## Unit normal of the orbit of a body; the ecliptic north without one.
static func _normal(body: Dictionary) -> PackedFloat64Array:
	if not body.has("orbit"):
		return PackedFloat64Array([0.0, 0.0, 1.0])
	var inclination := deg_to_rad(body.orbit.i_deg)
	var node := deg_to_rad(body.orbit.node_deg)
	return PackedFloat64Array([sin(inclination) * sin(node), -sin(inclination) * cos(node),
			cos(inclination)])


## n x chord, n being the normal set at a right angle to the chord: a vector as
## long as the chord.
static func _side(normal: PackedFloat64Array, chord: PackedFloat64Array) -> PackedFloat64Array:
	var square := chord[0] * chord[0] + chord[1] * chord[1] + chord[2] * chord[2]
	var side := PackedFloat64Array([0.0, 0.0, 0.0])
	if square == 0.0:
		return side
	var along := (normal[0] * chord[0] + normal[1] * chord[1] + normal[2] * chord[2]) / square
	var upright := PackedFloat64Array()
	for axis in 3:
		upright.append(normal[axis] - along * chord[axis])
	var length := sqrt(upright[0] * upright[0] + upright[1] * upright[1]
			+ upright[2] * upright[2])
	if length == 0.0:
		return side
	for axis in 3:
		upright[axis] /= length
	side[0] = upright[1] * chord[2] - upright[2] * chord[1]
	side[1] = upright[2] * chord[0] - upright[0] * chord[2]
	side[2] = upright[0] * chord[1] - upright[1] * chord[0]
	return side
