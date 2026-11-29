extends RefCounted
## Throwaway trial: where the ship and the places are at a time. No display node
## here. Moons of the common plane follow specs/noyau/positions-orbitales.md, 3.4;
## the Earth and Mars around the Sun follow the two-body orbits of the export, as
## the system map does. In the game the server would give these values.

const FlightData := preload("res://scripts/flight_data.gd")
const DAY_MS := 86400000.0
const FULL_TURN_NDEG := 360.0e9
const LIGHT_M_S := 299792458.0
const UNIX_EPOCH_JD := 2440587.5


## Position (m) and velocity (m/s) of a body in the common plane.
static func body_state(data: FlightData, body: String, time_ms: float) -> Dictionary:
	var orbit: Dictionary = data.orbits.get(body, {})
	if not orbit.has("orbit_radius_m"):
		return {"position": Vector2.ZERO, "velocity": Vector2.ZERO}
	var angle := deg_to_rad(fposmod(orbit.initial_phase_ndeg
			+ orbit.mean_motion_ndeg_per_day * (time_ms / DAY_MS), FULL_TURN_NDEG) * 1e-9)
	var turn := deg_to_rad(orbit.mean_motion_ndeg_per_day * 1e-9) / (DAY_MS / 1000.0)
	var radius: float = orbit.orbit_radius_m
	var towards := Vector2.from_angle(angle)
	return {"position": towards * radius,
			"velocity": Vector2(-towards.y, towards.x) * (radius * turn)}


## The ship at a time: in flight, adrift, or at the place it reached.
static func ship(data: FlightData, flight: Dictionary, time_ms: float) -> Dictionary:
	if time_ms < flight.fin_ms:
		return FlightData.state(flight, int(time_ms))
	if flight.panne:
		var found := FlightData.state(flight, int(flight.fin_ms))
		found.position += found.velocity * ((time_ms - flight.fin_ms) / 1000.0)
		found.thrust = Vector2.ZERO
		return found
	var there := body_state(data, data.places[int(flight.destination)], time_ms)
	there.thrust = Vector2.ZERO
	return there


## The ship as seen from the destination.
static func approach(data: FlightData, flight: Dictionary, time_ms: float) -> Dictionary:
	var own := ship(data, flight, time_ms)
	var target := body_state(data, data.places[int(flight.destination)], time_ms)
	var sight: Vector2 = target.position - own.position
	var velocity: Vector2 = own.velocity - target.velocity
	var distance := sight.length()
	var found := {"own": own, "target": target, "sight": sight, "distance": distance,
			"velocity": velocity}
	# Closer than this the line of sight means nothing.
	if distance > 100.0:
		var towards := sight / distance
		found.closing = velocity.dot(towards)
		found.lateral = absf(velocity.cross(towards))
		found.sight_rate = found.lateral / distance
	return found


## Seconds light takes between two points of the common plane.
static func delay(from: Vector2, to: Vector2) -> float:
	return from.distance_to(to) / LIGHT_M_S


## Seconds light takes from the Earth to the central body of the flight.
static func earth_delay(data: FlightData, time_ms: float) -> float:
	var jd := (data.opening_s + time_ms / 1000.0) / 86400.0 + UNIX_EPOCH_JD
	var earth := _heliocentric(data.sky.earth.orbit, jd)
	var mars := _heliocentric(data.sky.mars.orbit, jd)
	var square := 0.0
	for axis in 3:
		square += (earth[axis] - mars[axis]) ** 2
	return sqrt(square) * 1000.0 / LIGHT_M_S


## Closest pass of the flight by a body that is neither end of it:
## {"body", "distance", "time_ms"}, empty without such a body.
static func closest_pass(data: FlightData, flight: Dictionary) -> Dictionary:
	var ends := [data.places[int(flight.origine)], data.places[int(flight.destination)]]
	var found := {}
	for body in data.orbits:
		if body in ends or not data.orbits[body].has("orbit_radius_m"):
			continue
		var steps := 400
		for step in steps + 1:
			var time: float = lerpf(flight.depart_ms, flight.fin_ms, float(step) / steps)
			var gap: float = FlightData.state(flight, int(time)).position.distance_to(
					body_state(data, body, time).position)
			if found.is_empty() or gap < found.distance:
				found = {"body": body, "distance": gap, "time_ms": time}
	return found


## Mean radius of a body of the export, in metres.
static func radius(data: FlightData, body: String) -> float:
	var radii: Array = data.sky[body].size.radii_km
	return (radii[0] + radii[1] + radii[2]) / 3.0 * 1000.0


## Ecliptic position in km of a body that orbits the Sun.
static func _heliocentric(orbit: Dictionary, jd: float) -> PackedFloat64Array:
	var mean := fposmod(deg_to_rad(orbit.mean_anomaly_deg
			+ orbit.mean_motion_deg_per_day * (jd - orbit.epoch_jd_tdb)), TAU)
	var e: float = orbit.e
	var anomaly := mean
	for _iteration in 30:
		anomaly -= (anomaly - e * sin(anomaly) - mean) / (1.0 - e * cos(anomaly))
	var x: float = orbit.a_km * (cos(anomaly) - e)
	var y: float = orbit.a_km * sqrt(1.0 - e * e) * sin(anomaly)
	var peri := deg_to_rad(orbit.peri_arg_deg)
	var x1 := x * cos(peri) - y * sin(peri)
	var y1 := x * sin(peri) + y * cos(peri)
	var inclination := deg_to_rad(orbit.i_deg)
	var y2 := y1 * cos(inclination)
	var node := deg_to_rad(orbit.node_deg)
	return PackedFloat64Array([x1 * cos(node) - y2 * sin(node),
			x1 * sin(node) + y2 * cos(node), y1 * sin(inclination)])
