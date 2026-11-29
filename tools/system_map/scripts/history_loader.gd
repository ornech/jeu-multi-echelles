extends RefCounted
## Reads and checks the history file (specs/noyau/prehistoire-histoire-et-carte.md,
## 3.2 and 3.4; specs/noyau/carte-tableau-de-bord.md, 3.5;
## specs/noyau/carte-vaisseaux-en-mouvement.md, 3.2). Returns {"history": ...},
## {"refusal": translation key, "args": ...}, or nothing when there is no file.
## A history is {"end_ms", "stations": {id: name}, "goods": {id: designation},
## "categories": {id: designation}, "markets": {station: {good: series}},
## "residents": {station: {category: series}}, "accounts": {station: series},
## "facts": [{"t_ms", "type", "category", "station", "vessel", "step", "fields"}],
## "fact_categories",
## "vessel_classes": {id: designation}, "models": {id: designation},
## "properties": {id: {"designation", "unit"}}, "vessels": {id: vessel}}.
## A series is {"t_ms": times in order, value name: values}. A fact without a
## station has station -1, one without a vessel vessel -1. A step is empty, or
## {"kind", "station" (-1 without one), "good" (-1 without one), "quantity" (-1
## without one)}.
## A vessel is {"name", "registration", "vessel_class", "flag", "owner" (empty without
## one), "tank_capacity", "container_capacity" (-1 without one),
## "characteristics": [{"property", "value"}], "systems": [{"category",
## "modules": [{"model", "state"}]}], "series": {"t_ms", "station", "fuel" (-1
## without one), "containers": [[{"id", "good", "quantity", "owner"}]]}}; an
## empty container has good and owner -1. A vessel also has "departures", the
## times of its "flights", by departure: {"departure", "switch", "arrival" (planned), "end", "origin",
## "destination", "dry", "from", "to" (kernel points [x, y] in metres), "t_ms",
## "x", "y" (metres), "vx", "vy" (mm/s)}, the last five being its points; and
## "step_times", "step_facts" (indexes of the facts of its call steps).

const VERSION := 3
const STEP_KINDS := ["depart", "arrivee", "amarrage", "dechargement", "chargement", "plein",
		"panne"]
const NO_STATION := -1
## A value the history does not give.
const NONE := -1


static func load_file(path: String) -> Dictionary:
	if not FileAccess.file_exists(path):
		return {}
	var content := FileAccess.get_file_as_string(path)
	var json := JSON.new()
	if FileAccess.get_open_error() != OK or json.parse(content) != OK:
		return _refuse("refusal.history_unreadable", {"path": path})
	return _check(json.data)


static func _check(data: Variant) -> Dictionary:
	if not data is Dictionary:
		return _invalid("version_format")
	var version: Variant = data.get("version_format")
	if not (version is float and version == VERSION):
		return _refuse("refusal.history_version", {"version": version})
	if not _is_whole(data.get("fin_ms")):
		return _invalid("fin_ms")
	for field in ["stations", "biens", "categories", "marches", "populations", "caisses",
			"faits", "classes_vaisseau", "modules", "proprietes", "vaisseaux"]:
		var rows: Variant = data.get(field)
		if not (rows is Array and rows.all(func(row: Variant) -> bool: return row is Dictionary)):
			return _invalid(field)

	var history := {"end_ms": int(data.fin_ms), "markets": {}, "residents": {}, "accounts": {},
			"facts": []}
	for part in [["stations", "stations", "nom"], ["goods", "biens", "designation"],
			["categories", "categories", "designation"]]:
		var named := {}
		for row in data[part[1]]:
			if not (_is_whole(row.get("id")) and row.get(part[2]) is String):
				return _invalid(part[1])
			named[int(row.id)] = row[part[2]]
		history[part[0]] = named

	for part in [
			["markets", "marches", "bien", "goods", "refusal.history_unknown_good",
					{"stock": "stock", "prix": "price", "non_servie": "unmet"}],
			["residents", "populations", "categorie", "categories",
					"refusal.history_unknown_category",
					{"adultes": "adults", "enfants": "children"}],
			["accounts", "caisses", "", "", "", {"solde": "balance"}],
	]:
		for row in data[part[1]]:
			if not (_is_whole(row.get("station")) and row.get("points") is Array):
				return _invalid(part[1])
			var station := int(row.station)
			if not history.stations.has(station):
				return _unknown("refusal.history_unknown_station", station)
			var series := _series(row.points, part[5], history.end_ms)
			if series.has("refusal"):
				return series
			if part[2].is_empty():
				history[part[0]][station] = series
				continue
			if not _is_whole(row.get(part[2])):
				return _invalid(part[1])
			var id := int(row[part[2]])
			if not history[part[3]].has(id):
				return _unknown(part[4], id)
			if not history[part[0]].has(station):
				history[part[0]][station] = {}
			history[part[0]][station][id] = series

	var previous := 0
	var present := {}
	for row in data.faits:
		var station: Variant = row.get("station")
		if not (_is_whole(row.get("t_ms")) and row.get("type") is String
				and row.get("champs") is Dictionary
				and (station == null or _is_whole(station))
				and _is_whole_or_null(row.get("vaisseau"))):
			return _invalid("faits")
		var time := int(row.t_ms)
		if time < previous or time > history.end_ms:
			return _refuse("refusal.history_time", {"time": time})
		previous = time
		if station != null and not history.stations.has(int(station)):
			return _unknown("refusal.history_unknown_station", int(station))
		var step := _step(row, history)
		if step.has("refusal"):
			return step
		var category: String = row.type.get_slice(".", 0)
		present[category] = true
		history.facts.append({
			"t_ms": time, "type": row.type, "category": category,
			"station": NO_STATION if station == null else int(station),
			"vessel": _or_none(row.get("vaisseau")), "step": step, "fields": row.champs,
		})
	var categories: Array = present.keys()
	categories.sort()
	history.fact_categories = categories
	var refusal := _read_vessels(data, history)
	if not refusal.is_empty():
		return refusal
	_index_steps(history)
	return {"history": history}


## Gives each vessel the times and the facts of its call steps, in their order.
static func _index_steps(history: Dictionary) -> void:
	for vessel in history.vessels.values():
		vessel.step_times = PackedInt64Array()
		vessel.step_facts = PackedInt32Array()
	for index in history.facts.size():
		var fact: Dictionary = history.facts[index]
		if not fact.step.is_empty() and history.vessels.has(fact.vessel):
			history.vessels[fact.vessel].step_times.append(fact.t_ms)
			history.vessels[fact.vessel].step_facts.append(index)


## The call step of a fact, empty without one, or the refusal.
static func _step(row: Dictionary, history: Dictionary) -> Dictionary:
	if not row.has("etape"):
		return {}
	var step: Variant = row.etape
	if not (step is Dictionary and step.get("genre") in STEP_KINDS
			and _is_whole_or_null(step.get("station")) and _is_whole_or_null(step.get("bien"))
			and _is_whole_or_null(step.get("quantite"))):
		return _invalid("etape")
	var station := _or_none(step.get("station"))
	if station != NONE and not history.stations.has(station):
		return _unknown("refusal.history_unknown_station", station)
	var good := _or_none(step.get("bien"))
	if good != NONE and not history.goods.has(good):
		return _unknown("refusal.history_unknown_good", good)
	return {"kind": step.genre, "station": station, "good": good,
			"quantity": _or_none(step.get("quantite"))}


## Adds the vessels and what labels them to the history; returns the refusal, or
## nothing.
static func _read_vessels(data: Dictionary, history: Dictionary) -> Dictionary:
	for part in [["vessel_classes", "classes_vaisseau"], ["models", "modules"]]:
		var named := {}
		for row in data[part[1]]:
			if not _are_texts(row, ["id", "designation"]):
				return _invalid(part[1])
			named[row.id] = row.designation
		history[part[0]] = named
	history.properties = {}
	for row in data.proprietes:
		if not _are_texts(row, ["id", "designation", "unite"]):
			return _invalid("proprietes")
		history.properties[row.id] = {"designation": row.designation, "unit": row.unite}

	history.vessels = {}
	for row in data.vaisseaux:
		var owner: Variant = row.get("proprietaire")
		if not (_is_whole(row.get("id"))
				and _are_texts(row, ["nom", "immatriculation", "classe", "pavillon"])
				and (owner == null or owner is String)
				and _is_whole_or_null(row.get("capacite_reservoir"))
				and _is_whole_or_null(row.get("capacite_caisson"))
				and _are_rows(row.get("caracteristiques")) and _are_rows(row.get("systemes"))
				and _are_rows(row.get("points")) and _are_rows(row.get("vols"))):
			return _invalid("vaisseaux")
		var characteristics: Array = []
		for each in row.caracteristiques:
			if not (each.get("propriete") is String and _is_whole(each.get("valeur"))):
				return _invalid("caracteristiques")
			characteristics.append({"property": each.propriete, "value": int(each.valeur)})
		var systems: Array = []
		for system in row.systemes:
			if not (system.get("categorie") is String and _are_rows(system.get("modules"))):
				return _invalid("systemes")
			var modules: Array = []
			for module in system.modules:
				if not _are_texts(module, ["modele", "etat"]):
					return _invalid("modules")
				modules.append({"model": module.modele, "state": module.etat})
			systems.append({"category": system.categorie, "modules": modules})
		var series := _vessel_series(row.points, history)
		if series.has("refusal"):
			return series
		var flights: Array = []
		var departures := PackedInt64Array()
		var departed := -1
		for each in row.vols:
			var flight := _flight(each, history, departed)
			if flight.has("refusal"):
				return flight
			departed = flight.departure
			departures.append(departed)
			flights.append(flight)
		history.vessels[int(row.id)] = {
			"name": row.nom, "registration": row.immatriculation, "vessel_class": row.classe,
			"flag": row.pavillon, "owner": "" if owner == null else owner,
			"tank_capacity": _or_none(row.get("capacite_reservoir")),
			"container_capacity": _or_none(row.get("capacite_caisson")),
			"characteristics": characteristics, "systems": systems, "series": series,
			"flights": flights, "departures": departures,
		}
	return {}


## One flight, which leaves after the departure before it, or the refusal.
static func _flight(row: Dictionary, history: Dictionary, after_ms: int) -> Dictionary:
	var times := ["depart_ms", "bascule_ms", "arrivee_ms", "fin_ms"]
	if not (times.all(func(name: String) -> bool: return _is_whole(row.get(name)))
			and _is_whole(row.get("origine")) and _is_whole(row.get("destination"))
			and row.get("panne") is bool and _is_point(row.get("point_depart"))
			and _is_point(row.get("point_arrivee")) and _are_rows(row.get("points"))
			and not row.points.is_empty()):
		return _invalid("vols")
	var departure := int(row.depart_ms)
	var arrival := int(row.arrivee_ms)
	var end := int(row.fin_ms)
	if departure <= after_ms or departure > history.end_ms:
		return _refuse("refusal.history_time", {"time": departure})
	for name in ["bascule_ms", "fin_ms"]:
		if int(row[name]) < departure or int(row[name]) > arrival:
			return _refuse("refusal.history_time", {"time": int(row[name])})
	for station in [int(row.origine), int(row.destination)]:
		if not history.stations.has(station):
			return _unknown("refusal.history_unknown_station", station)
	var from := PackedFloat64Array([row.point_depart.x_m, row.point_depart.y_m])
	var to := PackedFloat64Array([row.point_arrivee.x_m, row.point_arrivee.y_m])
	if from == to:
		return _refuse("refusal.history_flight_points", {"time": departure})
	var flight := {
		"departure": departure, "switch": int(row.bascule_ms), "arrival": arrival, "end": end,
		"origin": int(row.origine), "destination": int(row.destination), "dry": row.panne,
		"from": from, "to": to, "t_ms": PackedInt64Array(),
		"x": PackedFloat64Array(), "y": PackedFloat64Array(),
		"vx": PackedFloat64Array(), "vy": PackedFloat64Array(),
	}
	var previous := departure - 1
	for point in row.points:
		if not (_is_point(point) and _is_whole(point.get("t_ms"))
				and _is_whole(point.get("vx_mm_s")) and _is_whole(point.get("vy_mm_s"))):
			return _invalid("vols.points")
		var time := int(point.t_ms)
		if time <= previous or time > mini(end, history.end_ms):
			return _refuse("refusal.history_time", {"time": time})
		previous = time
		flight.t_ms.append(time)
		flight.x.append(point.x_m)
		flight.y.append(point.y_m)
		flight.vx.append(point.vx_mm_s)
		flight.vy.append(point.vy_mm_s)
	return flight


static func _is_point(value: Variant) -> bool:
	return value is Dictionary and _is_whole(value.get("x_m")) and _is_whole(value.get("y_m"))


static func _vessel_series(points: Array, history: Dictionary) -> Dictionary:
	var series := {"t_ms": PackedInt64Array(), "station": PackedInt64Array(),
			"fuel": PackedInt64Array(), "containers": []}
	var previous := -1
	for point in points:
		if not (_is_whole(point.get("t_ms")) and _is_whole_or_null(point.get("station"))
				and _is_whole_or_null(point.get("carburant"))
				and _are_rows(point.get("caissons"))):
			return _invalid("points")
		var time := int(point.t_ms)
		if time <= previous or time > history.end_ms:
			return _refuse("refusal.history_time", {"time": time})
		previous = time
		var station := _or_none(point.get("station"))
		if station != NONE and not history.stations.has(station):
			return _unknown("refusal.history_unknown_station", station)
		var containers: Array = []
		for each in point.caissons:
			if not (_is_whole(each.get("id")) and _is_whole(each.get("quantite"))
					and _is_whole_or_null(each.get("bien"))
					and _is_whole_or_null(each.get("destinataire"))):
				return _invalid("caissons")
			var good := _or_none(each.get("bien"))
			if good != NONE and not history.goods.has(good):
				return _unknown("refusal.history_unknown_good", good)
			var owner := _or_none(each.get("destinataire"))
			if owner != NONE and not history.stations.has(owner):
				return _unknown("refusal.history_unknown_station", owner)
			containers.append({"id": int(each.id), "good": good,
					"quantity": int(each.quantite), "owner": owner})
		series.t_ms.append(time)
		series.station.append(station)
		series.fuel.append(_or_none(point.get("carburant")))
		series.containers.append(containers)
	return series


static func _are_rows(value: Variant) -> bool:
	return value is Array and value.all(func(row: Variant) -> bool: return row is Dictionary)


static func _are_texts(row: Dictionary, fields: Array) -> bool:
	return fields.all(func(field: String) -> bool: return row.get(field) is String)


static func _is_whole_or_null(value: Variant) -> bool:
	return value == null or _is_whole(value)


static func _or_none(value: Variant) -> int:
	return NONE if value == null else int(value)


## The points of one line as columns, their times within the history and increasing.
static func _series(points: Array, names: Dictionary, end_ms: int) -> Dictionary:
	var series := {"t_ms": PackedInt64Array()}
	for name in names.values():
		series[name] = PackedInt64Array()
	var previous := -1
	for point in points:
		if not (point is Dictionary and _is_whole(point.get("t_ms"))):
			return _invalid("points")
		var time := int(point.t_ms)
		if time <= previous or time > end_ms:
			return _refuse("refusal.history_time", {"time": time})
		previous = time
		series.t_ms.append(time)
		for name in names:
			if not _is_whole(point.get(name)):
				return _invalid("points." + name)
			series[names[name]].append(int(point[name]))
	return series


## JSON numbers are read as floating point.
static func _is_whole(value: Variant) -> bool:
	return value is float and value == floorf(value)


static func _unknown(key: String, id: int) -> Dictionary:
	return _refuse(key, {"id": id})


static func _invalid(field: String) -> Dictionary:
	return _refuse("refusal.history_field", {"field": field})


static func _refuse(key: String, args: Dictionary = {}) -> Dictionary:
	return {"refusal": key, "args": args}
