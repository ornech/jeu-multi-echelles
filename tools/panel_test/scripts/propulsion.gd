extends RefCounted
## Throwaway trial: what the engines do at a time. No display node here.
## Fuel burnt follows specs/noyau/vol-et-carburant.md, 3.5; the rest is textbook
## rocket physics on the values of the history. Nothing is made up. In the game
## the server would give these values: the client computes no consequence.

const FlightData := preload("res://scripts/flight_data.gd")
## Standard gravity, m/s².
const STANDARD_G := 9.80665


## Kilograms burnt after elapsed_ms of a flight leaving with mass_kg.
static func burnt(mass_kg: float, acceleration_mm_s2: float, elapsed_ms: float,
		exhaust_m_s: float) -> float:
	return mass_kg * (1.0 - exp(-acceleration_mm_s2 * elapsed_ms / (exhaust_m_s * 1000000.0)))


static func cargo_at(vessel: Dictionary, time_ms: int) -> float:
	var containers: Array = []
	for point in vessel.points:
		if point.t_ms > time_ms:
			break
		containers = point.caissons
	var mass := 0.0
	for each in containers:
		mass += each.quantite
	return mass


## Masses in kg, thrust in N, speeds in m/s, times in ms unless said otherwise.
static func reading(data: FlightData, vessel: Dictionary, time_ms: int) -> Dictionary:
	var values := {}
	for each in vessel.caracteristiques:
		values[each.propriete] = float(each.valeur)
	var exhaust: float = values.exhaust_velocity
	var found := {"dry": values.mass, "exhaust": exhaust, "thrust_max": values.thrust,
			"capacity": float(vessel.capacite_reservoir), "flight": {},
			"isp": exhaust / STANDARD_G}
	var fuel := float(FlightData.fuel_at(vessel, time_ms))
	var cargo := cargo_at(vessel, time_ms)
	var mass: float = values.mass + cargo + fuel
	var thrusting := false
	var acceleration := 0.0
	var index := FlightData.flight_index(vessel, time_ms)
	if index >= 0:
		var flight: Dictionary = vessel.vols[index]
		var departure := int(flight.depart_ms)
		var fuel_0 := float(FlightData.fuel_at(vessel, departure))
		var mass_0: float = values.mass + cargo_at(vessel, departure) + fuel_0
		var programmed := data.acceleration(int(vessel.id), departure)
		var duration: float = flight.arrivee_ms - departure
		var elapsed: float = minf(time_ms, flight.fin_ms) - departure
		thrusting = time_ms < flight.fin_ms
		# Until the history records the end of the flight, the tank is computed.
		if time_ms < _recorded_end(vessel, int(flight.fin_ms)):
			var used := minf(burnt(mass_0, programmed, elapsed, exhaust), fuel_0)
			fuel = maxf(fuel_0 - ceilf(used), 0.0)
			cargo = cargo_at(vessel, departure)
			mass = mass_0 - used
		acceleration = programmed / 1000.0 if thrusting else 0.0
		found.flight = flight
		found.merge({
			"elapsed": elapsed, "duration": duration,
			"dv_departure": exhaust * log(mass_0 / (mass_0 - fuel_0)),
			"dv_flight": programmed / 1000.0 * duration / 1000.0,
			"dv_done": programmed / 1000.0 * elapsed / 1000.0,
			"dv_left": programmed / 1000.0 * (duration - elapsed) / 1000.0 if thrusting else 0.0,
			"arrival_fuel": maxf(fuel_0 - ceilf(burnt(mass_0, programmed, duration, exhaust)), 0.0),
		})
	var thrust := mass * acceleration
	found.merge({
		"fuel": fuel, "cargo": cargo, "mass": mass, "thrusting": thrusting,
		"acceleration": acceleration, "thrust": thrust, "flow": thrust / exhaust,
		"power": 0.5 * thrust * exhaust,
		"acceleration_max": values.thrust / mass,
		"dv_available": exhaust * log(mass / (mass - fuel)),
	})
	return found


## Time of the first point of the history at or after the end of a flight.
static func _recorded_end(vessel: Dictionary, end_ms: int) -> int:
	for point in vessel.points:
		if point.t_ms >= end_ms:
			return int(point.t_ms)
	return end_ms + 1000000000
