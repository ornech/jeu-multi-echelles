extends RefCounted
## French display texts, read from the client's own .po file (A12).

const PATH := "res://locale/fr.po"
const MISSING_WARNING := "panel.warning.missing_translation"

var translation: Translation = load(PATH)
## Identifiers asked for and not found, in order.
var missing: Array[String] = []


## The sentence `id`, each `{name}` replaced by its parameter in a single pass: an inserted value
## is never read as a placeholder. An empty identifier gives an empty text. Without translation: the identifier followed by the
## parameters, and a warning on the error output.
func text(id: String, params: Dictionary = {}) -> String:
	if id.is_empty():
		return ""
	var template := String(translation.get_message(id))
	if template.is_empty():
		_report(id)
		var parts := PackedStringArray([id])
		for name: String in params:
			parts.append("%s=%s" % [name, params[name]])
		return " ".join(parts)
	var out := ""
	var from := 0
	var open := template.find("{")
	while open >= 0:
		var close := template.find("}", open)
		var name := template.substr(open + 1, close - open - 1)
		if close >= 0 and params.has(name):
			out += template.substr(from, open - from) + str(params[name])
			from = close + 1
		open = template.find("{", maxi(from, open + 1))
	return out + template.substr(from)


## The name of a place as shown: a body to orbit bears its label key (specs/noyau/mise-en-orbite.md).
func place(name: String) -> String:
	return text(name) if name.begins_with("body.") else name


## Each missing identifier is reported once: a screen redrawn every frame must not flood the
## error output.
func _report(id: String) -> void:
	if missing.has(id):
		return
	missing.append(id)
	var warning := String(translation.get_message(MISSING_WARNING))
	printerr(id if warning.is_empty() else warning.replace("{id}", id))
