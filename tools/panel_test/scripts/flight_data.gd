extends RefCounted
## Throwaway trial: flight parameters read from the files of the system map.
## No display node here.

const DAY_S := 86400.0
const UNIX_EPOCH_JD := 2440587.5

var vessels: Array = []
var stations := {}
var goods: Array = []
var facts: Array = []
## Body of the kernel -> its definition; station -> body.
var orbits := {}
var places := {}
## Body -> its entry in the astronomical export.
var sky := {}
## Vessel -> {departure time: programmed acceleration in mm/s²}.
var accelerations := {}
var end_ms := 0
## Unix time of world time zero; the map opens on the day of the planet epoch.
var opening_s := 0.0


## Returns an empty string, or what is wrong.
func load_files(history_path: String, export_path: String) -> String:
	var history: Variant = _read(history_path)
	if history == null or history.get("version_format") != 3.0:
		return "histoire illisible ou version différente de 3 :\n" + history_path
	var export: Variant = _read(export_path)
	if export == null:
		return "export astronomique illisible :\n" + export_path
	for body in export.corps:
		if body.type == "planet":
			var day := floorf(body.orbit.epoch_jd_tdb + 0.5) - 0.5
			opening_s = (day - UNIX_EPOCH_JD) * DAY_S
			break
	end_ms = int(history.fin_ms)
	goods = history.biens
	facts = history.faits
	for fact in facts:
		if fact.type == "space.body.defined":
			orbits[fact.champs.body] = fact.champs
		elif fact.type == "place.body.declared":
			places[int(fact.champs.place)] = fact.champs.body
		elif fact.type == "vessel.destination.programmed":
			var id := int(fact.champs.vessel_id)
			if not accelerations.has(id):
				accelerations[id] = {}
			accelerations[id][int(fact.t_ms)] = fact.champs.acceleration
	for body in export.corps:
		if body.id == "earth" or orbits.has(body.id):
			sky[body.id] = body
	for station in history.stations:
		stations[int(station.id)] = station.nom
	vessels = history.vaisseaux.filter(func(each: Dictionary) -> bool:
		return not each.vols.is_empty())
	return "" if not vessels.is_empty() else "aucun vol dans l'histoire"


## Index of the last flight that left at time_ms or before; -1 without one.
static func flight_index(vessel: Dictionary, time_ms: int) -> int:
	var found := -1
	var low := 0
	var high: int = vessel.vols.size() - 1
	while low <= high:
		var middle := (low + high) / 2
		if vessel.vols[middle].depart_ms <= time_ms:
			found = middle
			low = middle + 1
		else:
			high = middle - 1
	return found


## State at a time of a flight. Between two points the thrust is constant (the
## switch is a point), so velocity is linear and position quadratic.
## Lengths in metres, speeds in m/s, accelerations in m/s².
static func state(flight: Dictionary, time_ms: int) -> Dictionary:
	var points: Array = flight.points
	var before := 0
	while before < points.size() - 2 and points[before + 1].t_ms <= time_ms:
		before += 1
	var first: Dictionary = points[before]
	var second: Dictionary = points[mini(before + 1, points.size() - 1)]
	var span: float = (second.t_ms - first.t_ms) / 1000.0
	var elapsed := clampf((time_ms - first.t_ms) / 1000.0, 0.0, span)
	var velocity_0 := Vector2(first.vx_mm_s, first.vy_mm_s) / 1000.0
	var velocity_1 := Vector2(second.vx_mm_s, second.vy_mm_s) / 1000.0
	var thrust := (velocity_1 - velocity_0) / span if span > 0.0 else Vector2.ZERO
	return {
		"position": Vector2(first.x_m, first.y_m) + velocity_0 * elapsed
				+ thrust * (0.5 * elapsed * elapsed),
		"velocity": velocity_0 + thrust * elapsed,
		"thrust": thrust,
	}


## Last recorded fuel at a time, in kg; -1 without one.
static func fuel_at(vessel: Dictionary, time_ms: int) -> int:
	var found := -1
	for point in vessel.points:
		if point.t_ms > time_ms:
			break
		if point.carburant != null:
			found = int(point.carburant)
	return found


## Programmed acceleration of the flight of a vessel leaving at a time.
func acceleration(vessel: int, departure_ms: int) -> float:
	return accelerations.get(vessel, {}).get(departure_ms, 0.0)


func date_text(time_ms: float) -> String:
	return Time.get_datetime_string_from_unix_time(int(opening_s + time_ms / 1000.0), true)


static func _read(path: String) -> Variant:
	if not FileAccess.file_exists(path):
		return null
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	return data if data is Dictionary else null
