extends RefCounted
## Which surface each body shows (specs/noyau/carte-textures.md, 3.3 and 3.4): a
## real map of the catalog when its file is present and unchanged, else a generic
## one for moons and small bodies, else the plain colour. A surface is
## {"kind": "real", "generic" or "plain", "path", "centre_longitude_deg",
## "refused": "", "missing" or "hash", "entry": the catalog entry of a real map}.

const CATALOG_PATH := "res://textures.json"
## Types that keep their plain colour without a real map.
const PLAIN_TYPES := ["star", "planet"]

var night_brightness := 1.0
var _catalog := {}
var _found := {}


## A missing or damaged catalog leaves every body plain.
func _init(path := CATALOG_PATH) -> void:
	if not FileAccess.file_exists(path):
		return
	var json := JSON.new()
	if json.parse(FileAccess.get_file_as_string(path)) != OK or not json.data is Dictionary:
		return
	_catalog = json.data
	night_brightness = _catalog.night_brightness


func of(model: Dictionary, id: String) -> Dictionary:
	if not _found.has(id):
		_found[id] = _choose(model.bodies[id], id)
	return _found[id]


## Phenomenon that will replace a simplification of the map.
func replacement(simplification: String) -> String:
	return _catalog.get("simplifications", {}).get(simplification, "")


## Status of the generic surfaces.
func generic_status() -> String:
	return _catalog.get("generic", {}).get("status", "")


func generic_path(family: String, variant: int) -> String:
	return _directory(_catalog.generic.directory).path_join("%s_%d.png" % [family, variant])


func _choose(body: Dictionary, id: String) -> Dictionary:
	var refused := ""
	var entry: Variant = _catalog.get("bodies", {}).get(id)
	if entry is Dictionary:
		var path := _directory(_catalog.directory).path_join(entry.file)
		if not FileAccess.file_exists(path):
			refused = "missing"
		elif FileAccess.get_sha256(path) != entry.sha256:
			refused = "hash"
		else:
			return _surface("real", path, entry.centre_longitude_deg, "", entry)
	if _catalog.is_empty() or body.type in PLAIN_TYPES:
		return _surface("plain", "", 0.0, refused, {})
	var generic: Dictionary = _catalog.generic
	var category: Variant = body.get("category", {}).get("value")
	var family: String = generic.family_by_category.get(
			category, generic.family_by_type.get(body.type, ""))
	# The same body keeps the same variant and the same turn from run to run.
	var drawn := id.sha256_buffer()
	var path := generic_path(family, drawn[0] % int(generic.variants))
	if family.is_empty() or not FileAccess.file_exists(path):
		return _surface("plain", "", 0.0, refused, {})
	return _surface("generic", path, (drawn[1] * 256 + drawn[2]) * 360.0 / 65536.0, refused, {})


static func _surface(kind: String, path: String, longitude: float, refused: String,
		entry: Dictionary) -> Dictionary:
	return {"kind": kind, "path": path, "centre_longitude_deg": longitude,
			"refused": refused, "entry": entry}


## A directory of the catalog, absolute or relative to the project.
static func _directory(path: String) -> String:
	if path.is_absolute_path():
		return path
	return ProjectSettings.globalize_path("res://").path_join(path).simplify_path()
