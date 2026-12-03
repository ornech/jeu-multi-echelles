extends RefCounted
## Throwaway mock-up: the moments of a flight that are announced aboard, read from the history:
## departure, flip and end of thrust. The approach has no data yet: it is announced when the ship
## enters a sphere around its destination.

const FlightData := preload("res://mfd/flight_data.gd")
const Navigation := preload("res://mfd/navigation.gd")

## Radius of the announced approach, in metres: the control sector of the proposed decision
## `docs/decisions/2026-11-28-approche-et-controle-de-station.md`. To be decided.
const APPROACH_M := 150000.0

var _found: Array = []
var _data: FlightData
var _vessel: Dictionary


func _init(data: FlightData, vessel: Dictionary) -> void:
	_data = data
	_vessel = vessel


## All moments in order: {"t_ms", "kind"}, kind among ignition, flip, approach, cutoff, failure.
func moments() -> Array:
	if not _found.is_empty():
		return _found
	for flight: Dictionary in _vessel.vols:
		var cutoff := int(flight.fin_ms)
		_found.append({"t_ms": int(flight.depart_ms), "kind": "ignition"})
		if int(flight.bascule_ms) < cutoff:
			_found.append({"t_ms": int(flight.bascule_ms), "kind": "flip"})
		if not flight.panne:
			var near := _approach_ms(flight)
			if near > int(flight.bascule_ms) and near < cutoff:
				_found.append({"t_ms": near, "kind": "approach"})
		_found.append({"t_ms": cutoff, "kind": "failure" if flight.panne else "cutoff"})
	return _found


## Whether the drive pushes at a time.
func thrusting(time_ms: float) -> bool:
	var index := FlightData.flight_index(_vessel, int(time_ms))
	return index >= 0 and time_ms < _vessel.vols[index].fin_ms


## The next moment after a time, or an empty dictionary.
func next_after(time_ms: float) -> Dictionary:
	for moment: Dictionary in moments():
		if moment.t_ms > time_ms:
			return moment
	return {}


## The moments after `from_ms` and no later than `to_ms`.
func between(from_ms: float, to_ms: float) -> Array:
	return moments().filter(func(moment: Dictionary) -> bool:
		return moment.t_ms > from_ms and moment.t_ms <= to_ms)


## First time of the braking when the destination is within the approach radius, found by halving.
func _approach_ms(flight: Dictionary) -> int:
	var low := int(flight.bascule_ms)
	var high := int(flight.fin_ms)
	if Navigation.approach(_data, flight, high - 1).distance > APPROACH_M:
		return -1
	while high - low > 500:
		var middle := (low + high) / 2
		if Navigation.approach(_data, flight, middle).distance > APPROACH_M:
			low = middle
		else:
			high = middle
	return high
