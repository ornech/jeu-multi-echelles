extends RefCounted
## Reads and checks the map export (specs/noyau/import-astronomique.md, 3.6).
## Returns {"model": ...} or {"refusal": translation key, "args": ...}.

const BODY_TYPES := [
	"star", "planet", "satellite", "asteroid", "near_earth_asteroid", "comet",
	"jupiter_trojan", "trans_neptunian",
]
const FRAME := "ecliptic_j2000"
const ORBIT_NUMBERS := [
	"epoch_jd_tdb", "a_km", "e", "i_deg", "node_deg", "peri_arg_deg",
	"mean_anomaly_deg", "mean_motion_deg_per_day",
]
## Orientation of a body, all present or all absent.
const ORIENTATION_LISTS := ["pole_ra_deg", "pole_dec_deg", "meridian_deg"]
const OPTIONAL_GROUPS := ["size", "gm", "rotation", "composition", "category"]


static func load_file(path: String) -> Dictionary:
	if not FileAccess.file_exists(path):
		return _refuse("refusal.file_missing", {"path": path})
	var content := FileAccess.get_file_as_string(path)
	if FileAccess.get_open_error() != OK:
		return _refuse("refusal.file_unreadable", {"path": path})
	var json := JSON.new()
	if json.parse(content) != OK:
		# The engine counts lines from zero.
		return _refuse("refusal.invalid_json", {"line": json.get_error_line() + 1})
	return _check(json.data)


static func _check(data: Variant) -> Dictionary:
	if not data is Dictionary:
		return _invalid("version_format")
	var version: Variant = data.get("version_format")
	if not (version is float and version == 4.0):
		return _refuse("refusal.format_version", {"version": version})
	for field in ["sources", "constantes", "provisoire", "corps"]:
		if not _is_list_of_dictionaries(data.get(field)):
			return _invalid(field)

	var au_km := 0.0
	var obliquity: Variant = null
	for constant in data.constantes:
		if constant.get("id") == "au_m":
			var value: Variant = constant.get("valeur")
			if not (value is String and value.is_valid_float() and value.to_float() > 0.0):
				return _invalid("au_m")
			au_km = value.to_float() / 1000.0
		elif constant.get("id") == "obliquity_arcsec":
			var value: Variant = constant.get("valeur")
			if not (value is String and value.is_valid_float()):
				return _invalid("obliquity_arcsec")
			obliquity = value.to_float()
	if au_km == 0.0:
		return _refuse("refusal.au_missing")

	var sources := {}
	for source in data.sources:
		if not source.get("id") is String:
			return _invalid("sources.id")
		sources[source.id] = source
	for entry in data.provisoire:
		if not (entry.get("id") is String and entry.get("remplace_par") is String
				and entry.get("concerne") is Array):
			return _invalid("provisoire")

	var bodies := {}
	for body in data.corps:
		var id: Variant = body.get("id")
		if not (id is String and not id.is_empty()) or bodies.has(id):
			return _invalid("corps.id")
		bodies[id] = body
	var ids := bodies.keys()
	ids.sort()

	var stars: Array = []
	for id in ids:
		var body: Dictionary = bodies[id]
		var type: Variant = body.get("type")
		if not (type is String and type in BODY_TYPES):
			return _refuse("refusal.body_type", {"body": id, "type": type})
		for group in OPTIONAL_GROUPS:
			if body.has(group) and not body[group] is Dictionary:
				return _invalid(id + "." + group)
		if body.has("size") and body.size.has("estimated_from") \
				and not body.size.estimated_from is Dictionary:
			return _invalid(id + ".size.estimated_from")
		if body.has("rotation") and ORIENTATION_LISTS.any(
				func(field: String) -> bool: return body.rotation.has(field)):
			for field in ORIENTATION_LISTS:
				if not _is_polynomial(body.rotation.get(field)):
					return _invalid(id + ".rotation." + field)
			if obliquity == null:
				return _invalid("obliquity_arcsec")
		if body.has("name") and not body.name is String:
			return _invalid(id + ".name")
		if body.has("orbit"):
			var refusal := _check_orbit(id, body.orbit)
			if not refusal.is_empty():
				return refusal
		elif type == "star":
			stars.append(id)

	if stars.size() != 1:
		return _refuse("refusal.star_count", {"count": stars.size()})
	for id in ids:
		var body: Dictionary = bodies[id]
		if not body.has("orbit"):
			if id != stars[0]:
				return _refuse("refusal.missing_orbit", {"body": id})
		if body.has("orbit") or body.has("centre"):
			var centre: Variant = body.get("centre")
			if not (centre is String and bodies.has(centre)):
				return _refuse("refusal.unknown_centre", {"body": id, "centre": centre})
	for id in ids:
		var seen := {}
		var current: String = id
		while current != stars[0]:
			if seen.has(current):
				return _refuse("refusal.centre_cycle", {"body": current})
			seen[current] = true
			current = bodies[current].centre

	var epoch: Variant = null
	for id in ids:
		if bodies[id].type != "planet":
			continue
		if epoch == null:
			epoch = bodies[id].orbit.epoch_jd_tdb
		elif bodies[id].orbit.epoch_jd_tdb != epoch:
			return _refuse("refusal.planet_epochs", {"body": id})
	if epoch == null:
		return _refuse("refusal.no_planet")

	return {"model": {
		"bodies": bodies, "ids": ids, "star_id": stars[0], "planet_epoch_jd": epoch,
		"au_km": au_km, "sources": sources, "provisional": data.provisoire,
		"obliquity_arcsec": 0.0 if obliquity == null else obliquity,
	}}


static func _check_orbit(id: String, orbit: Variant) -> Dictionary:
	if not orbit is Dictionary:
		return _invalid(id + ".orbit")
	var frame: Variant = orbit.get("frame")
	if not (frame is String and frame == FRAME):
		return _refuse("refusal.orbit_frame", {"body": id, "frame": frame})
	for field in ORBIT_NUMBERS:
		var value: Variant = orbit.get(field)
		if not (value is float and is_finite(value)):
			return _invalid(id + ".orbit." + field)
	if orbit.a_km <= 0.0:
		return _invalid(id + ".orbit.a_km")
	if orbit.e < 0.0 or orbit.e >= 1.0:
		return _invalid(id + ".orbit.e")
	return {}


## Three finite coefficients.
static func _is_polynomial(value: Variant) -> bool:
	return value is Array and value.size() == 3 and value.all(
			func(item: Variant) -> bool: return item is float and is_finite(item))


static func _is_list_of_dictionaries(value: Variant) -> bool:
	return value is Array and value.all(func(item: Variant) -> bool: return item is Dictionary)


static func _invalid(field: String) -> Dictionary:
	return _refuse("refusal.invalid_field", {"field": field})


static func _refuse(key: String, args: Dictionary = {}) -> Dictionary:
	return {"refusal": key, "args": args}
