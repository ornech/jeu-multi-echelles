extends RefCounted
## Visual templates for visible faction clothing. Organization identifiers remain data.

const PATH := "res://data/uniforms.json"
static var _catalog: Dictionary = {}


static func for_faction(faction: String, kind: String = "") -> Dictionary:
	if _catalog.is_empty():
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(PATH))
		if parsed is Dictionary:
			_catalog = parsed
	if faction.is_empty():
		return _catalog.get("civilian", {})
	var aliases: Dictionary = _catalog.get("aliases", {})
	var key := str(aliases.get(faction, faction))
	var exact: Dictionary = _catalog.get("exact", {})
	if exact.has(key):
		return exact[key]
	var types: Dictionary = _catalog.get("types", {})
	if types.has(kind):
		var template := str(types[kind])
		if exact.has(template):
			return exact[template]
	var prefixes: Dictionary = _catalog.get("prefix", {})
	for prefix: String in prefixes:
		if key.begins_with(prefix):
			return prefixes[prefix]
	return _catalog.get("default", {})
