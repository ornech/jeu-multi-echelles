extends RefCounted
## Reads and checks the world export (specs/noyau/carte-stations-et-vaisseaux.md, 2).
## Returns {"world": ...} or {"refusal": translation key, "args": ...}.
## A world is {"keys": [display order], "entries": {key: entry}}.

const EMPTY := {"keys": [], "entries": {}}


## A missing file is an empty world: the map then shows the bodies alone.
static func load_file(path: String, model: Dictionary) -> Dictionary:
	if not FileAccess.file_exists(path):
		return {"world": EMPTY}
	var content := FileAccess.get_file_as_string(path)
	if FileAccess.get_open_error() != OK:
		return _refuse("refusal.world_unreadable", {"path": path})
	var json := JSON.new()
	if json.parse(content) != OK:
		return _refuse("refusal.world_invalid_json", {"line": json.get_error_line() + 1})
	return _check(json.data, model)


static func _check(data: Variant, model: Dictionary) -> Dictionary:
	if not data is Dictionary:
		return _invalid("version_format")
	var version: Variant = data.get("version_format")
	if not (version is float and version == 1.0):
		return _refuse("refusal.world_version", {"version": version})
	for field in ["stations", "vaisseaux"]:
		var rows: Variant = data.get(field)
		if not (rows is Array and rows.all(_is_named_row)):
			return _invalid(field)

	var stations := {}
	for row in data.stations:
		var id := int(row.id)
		if stations.has(id) or not row.get("corps") is String:
			return _invalid("stations")
		if not model.bodies.has(row.corps):
			return _refuse("refusal.world_unknown_body", {"station": row.nom, "body": row.corps})
		stations[id] = {"kind": "station", "name": row.nom, "body": row.corps}

	var moored := {}
	var seen := {}
	for row in data.vaisseaux:
		var id := int(row.id)
		if seen.has(id) or not row.get("immatriculation") is String \
				or not row.get("station") is float:
			return _invalid("vaisseaux")
		seen[id] = true
		var station := int(row.station)
		if not stations.has(station):
			return _refuse("refusal.world_unknown_station", {"vessel": row.nom, "station": station})
		if not moored.has(station):
			moored[station] = []
		moored[station].append([id, {
			"kind": "vessel", "name": row.nom, "body": stations[station].body,
			"station": _key("station", station), "registration": row.immatriculation,
		}])

	var keys: Array[String] = []
	var entries := {}
	var ids: Array = stations.keys()
	ids.sort()
	for id in ids:
		keys.append(_key("station", id))
		entries[keys[-1]] = stations[id]
		var vessels: Array = moored.get(id, [])
		vessels.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0])
		for vessel in vessels:
			keys.append(_key("vessel", vessel[0]))
			entries[keys[-1]] = vessel[1]
	return {"world": {"keys": keys, "entries": entries}}


static func _is_named_row(row: Variant) -> bool:
	if not (row is Dictionary and row.get("id") is float and row.get("nom") is String):
		return false
	return not row.nom.is_empty()


static func _key(kind: String, id: int) -> String:
	return "%s:%d" % [kind, id]


static func _invalid(field: String) -> Dictionary:
	return _refuse("refusal.world_field", {"field": field})


static func _refuse(key: String, args: Dictionary = {}) -> Dictionary:
	return {"refusal": key, "args": args}
