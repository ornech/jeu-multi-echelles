extends RefCounted
## French display texts, read from the project's own .po file.

const PATH := "res://translations/fr.po"

## Keys asked for and not found, in order.
var missing: Array[String] = []
var _translation: Translation = load(PATH)


func has(key: String) -> bool:
	return not String(_translation.get_message(key)).is_empty()


func text(key: String, args: Dictionary = {}) -> String:
	if not has(key):
		missing.append(key)
		return key
	return String(_translation.get_message(key)).format(args)
