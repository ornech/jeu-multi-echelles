extends RefCounted
## Displayed names, and the list of bodies with its search.


static func display_name(model: Dictionary, texts: RefCounted, id: String) -> String:
	var body: Dictionary = model.bodies[id]
	if body.type == "asteroid" and body.has("name"):
		return body.name
	if texts.has("body." + id):
		return texts.text("body." + id)
	return body.get("name", id)


## Case and accents removed.
static func fold(text: String) -> String:
	# The text server reports an error on an empty string.
	if text.is_empty():
		return text
	return TextServerManager.get_primary_interface().strip_diacritics(text).to_lower()


## Identifiers of the shown bodies matching the search, by type then name.
static func rows(state: RefCounted, texts: RefCounted) -> Array:
	var wanted := fold(state.search)
	var entries: Array = []
	for id in state.model.ids:
		if not state.is_type_shown(id):
			continue
		var name := fold(display_name(state.model, texts, id))
		if wanted.is_empty() or name.contains(wanted):
			var rank: int = state.settings.type_priority.find(state.model.bodies[id].type)
			entries.append({"id": id, "rank": rank, "name": name})
	entries.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		if a.rank != b.rank:
			return a.rank < b.rank
		var order: int = a.name.naturalnocasecmp_to(b.name)
		return order < 0 if order != 0 else a.id < b.id)
	return entries.map(func(entry: Dictionary) -> String: return entry.id)
