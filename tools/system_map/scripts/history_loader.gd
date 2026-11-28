extends RefCounted
## Reads and checks the history file (specs/noyau/prehistoire-histoire-et-carte.md,
## 3.2 and 3.4). Returns {"history": ...}, {"refusal": translation key, "args": ...},
## or nothing when there is no file.
## A history is {"end_ms", "stations": {id: name}, "goods": {id: designation},
## "categories": {id: designation}, "markets": {station: {good: series}},
## "residents": {station: {category: series}}, "accounts": {station: series},
## "facts": [{"t_ms", "type", "category", "station", "fields"}], "fact_categories"}.
## A series is {"t_ms": times in order, value name: values}. A fact without a
## station has station -1.

const VERSION := 1
const NO_STATION := -1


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
			"faits"]:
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
				and (station == null or _is_whole(station))):
			return _invalid("faits")
		var time := int(row.t_ms)
		if time < previous or time > history.end_ms:
			return _refuse("refusal.history_time", {"time": time})
		previous = time
		if station != null and not history.stations.has(int(station)):
			return _unknown("refusal.history_unknown_station", int(station))
		var category: String = row.type.get_slice(".", 0)
		present[category] = true
		history.facts.append({
			"t_ms": time, "type": row.type, "category": category,
			"station": NO_STATION if station == null else int(station), "fields": row.champs,
		})
	var categories: Array = present.keys()
	categories.sort()
	history.fact_categories = categories
	return {"history": history}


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
