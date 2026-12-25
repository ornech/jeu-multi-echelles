extends "res://scripts/view_panel.gd"
## Panel of the view `logbook`: the entries the character may read, in the order received.


func conforms(view: Dictionary) -> bool:
	return is_view(view, "logbook", ["entries"]) and view.entries is Array \
			and view.entries.all(_is_entry)


func display(view: Dictionary, texts: Texts) -> void:
	if view.entries.is_empty():
		add_line(texts.text("view.logbook.empty"))
	for line: String in entry_lines(view, texts):
		add_line(line)


## One sentence per entry, in the order received; shared by this panel and the Datapad page.
static func entry_lines(view: Dictionary, texts: Texts) -> Array[String]:
	var rows: Array[String] = []
	var entries: Variant = view.get("entries", [])
	if not entries is Array:
		return rows
	for entry: Variant in entries:
		if not entry is Dictionary or not entry.has_all(["index", "category", "tick", "author", "content"]):
			continue
		rows.append(texts.text("view.logbook.entry", {
			"index": int(entry.index),
			"category": texts.text("category." + str(entry.category)),
			"tick": int(entry.tick),
			"author": _author(entry.author, texts),
			"text": _content(entry.content, texts),
		}))
	return rows


static func _author(author: Variant, texts: Texts) -> String:
	if author is Dictionary:
		return texts.text("view.logbook.author.character", {"name": str(author.get("name", ""))})
	return texts.text("view.logbook.author.robot")


static func _content(content: Dictionary, texts: Texts) -> String:
	if content.has("claim"):
		return _sentence("fact." + str(content.claim.get("type", "")), content.claim.get("params", {}), texts)
	return _sentence(str(content.get("message_id", "")), content.get("params", {}), texts)


static func _sentence(id: String, params: Dictionary, texts: Texts) -> String:
	var shown := {}
	for name: String in params:
		shown[name] = _shown(params[name], texts)
	return texts.text(id, shown)


## A parameter: a text as it is, a named entity by its name, a whole number without decimals.
static func _shown(value: Variant, texts: Texts) -> String:
	if value is String:
		return texts.place(value)
	if value is Dictionary and value.get("name") is String:
		return texts.place(value.name)
	if value is float and value == floorf(value):
		return str(int(value))
	return JSON.stringify(value)


func _is_entry(entry: Variant) -> bool:
	return has_exactly(entry, ["index", "category", "tick", "author", "content"]) \
			and is_count(entry.index) and is_name(entry.category) and is_count(entry.tick) \
			and _is_author(entry.author) and _is_content(entry.content)


func _is_author(author: Variant) -> bool:
	if author is String:
		return author == "robot"
	return has_exactly(author, ["character", "name"]) \
			and is_count(author.character) and is_name(author.name)


func _is_content(content: Variant) -> bool:
	if has_exactly(content, ["claim"]):
		var claim: Variant = content.claim
		return has_exactly(claim, ["type", "params"]) and is_name(claim.type) \
				and claim.params is Dictionary and claim.params.values().all(_is_claim_param)
	return has_exactly(content, ["message_id", "params"]) \
			and is_name(content.message_id) and content.params is Dictionary


func _is_claim_param(value: Variant) -> bool:
	if value is String:
		return true
	return has_exactly(value, ["id", "name"]) and is_count(value.id) and is_name(value.name)
