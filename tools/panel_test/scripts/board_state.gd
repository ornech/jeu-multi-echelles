extends RefCounted
## Throwaway trial: what the ship still receives. No display node here.
## No sensor exists in the world data: their failures are simulated here, and the
## alert levels are choices of this mock-up, not game rules.

const FlightData := preload("res://scripts/flight_data.gd")

enum {FRESH, DOUBTFUL, LOST}
enum {ALARM, CAUTION, ADVISORY}

const SENSORS := {"navigation": "Navigation", "propulsion": "Propulsion", "cargo": "Cargaison"}

## Sensor -> state; absent means fresh.
var states := {}
## Lost sensor -> time of the last reception.
var lost_at := {}


func state_of(sensor: String) -> int:
	return states.get(sensor, FRESH)


## Fresh, doubtful, lost, then fresh again.
func cycle(sensor: String, time_ms: float) -> void:
	states[sensor] = (state_of(sensor) + 1) % 3
	if states[sensor] == LOST:
		lost_at[sensor] = time_ms
	else:
		lost_at.erase(sensor)


func reset() -> void:
	states.clear()
	lost_at.clear()


## The time of what the ship shows for a sensor.
func received_ms(sensor: String, time_ms: float) -> int:
	return int(lost_at.get(sensor, time_ms))


## Alerts as [level, text], the most serious first. They come from what the ship
## receives: a lost sensor hides the failure it watched.
func alerts(vessel: Dictionary, time_ms: int) -> Array:
	var found: Array = []
	var index := FlightData.flight_index(vessel, time_ms)
	if index >= 0 and vessel.vols[index].panne and time_ms >= vessel.vols[index].fin_ms \
			and state_of("propulsion") != LOST:
		found.append([ALARM, "PANNE SÈCHE"])
	for sensor in SENSORS:
		if state_of(sensor) == LOST:
			found.append([CAUTION, "%s : plus de mesure" % SENSORS[sensor]])
	for sensor in SENSORS:
		if state_of(sensor) == DOUBTFUL:
			found.append([ADVISORY, "%s : mesure douteuse" % SENSORS[sensor]])
	return found
