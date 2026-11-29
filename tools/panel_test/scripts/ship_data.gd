extends RefCounted
## Throwaway trial: the vessel plan reads the catalogue files of the world.
## The counts come from the data; no world rule is evaluated here.


const CLASS_FILE := "data/catalogue/vaisseaux/light_freighter.json"
const PRESET_FILE := "data/catalogue/prereglages/light_freighter.standard.json"
const MODULE_DIR := "data/catalogue/modules"
const SYSTEM_DIR := "data/catalogue/equipements"

var class_data := {}
var preset := {}
## {id, sorte, label, qty, mass, screen}
var systems: Array = []
## {id, label, mass, screen, capacity}
var modules: Array = []
var slots := {}
var dimensions := Vector2.ZERO
var module_places := 0
var cabinets := 0
var error := ""


## Returns an empty string, or what is wrong.
func load_files(root: String) -> String:
	var cls: Variant = _read_json(root.path_join(CLASS_FILE))
	if not cls is Dictionary:
		return "classe illisible : " + CLASS_FILE
	class_data = cls
	var preset_data: Variant = _read_json(root.path_join(PRESET_FILE))
	if not preset_data is Dictionary:
		return "préréglage illisible : " + PRESET_FILE
	preset = preset_data
	dimensions = Vector2(float(cls["dimensions_m"]["longueur"]), float(cls["dimensions_m"]["largeur"]))
	slots = cls["emplacements"]
	module_places = int(cls["places_de_module"])
	cabinets = int(cls["soute"]["caissons"])

	var equipment := {}
	for file in DirAccess.get_files_at(root.path_join(SYSTEM_DIR)):
		if not file.ends_with(".json"):
			continue
		var item: Variant = _read_json(root.path_join(SYSTEM_DIR).path_join(file))
		if item is Dictionary:
			equipment[item["id"]] = item

	for entry in preset["systemes"]:
		var id: String = entry["systeme"]
		var item: Variant = equipment.get(id)
		if not item is Dictionary:
			return "équipement absent du catalogue : " + id
		var sorte: String = item["sorte"]
		var qty := int(entry["quantite"])
		if qty > int(slots.get(sorte, 0)):
			return "quantité au-delà des emplacements : " + sorte
		systems.append({
			"id": id,
			"sorte": sorte,
			"label": _label(item["designation"]),
			"qty": qty,
			"mass": _mass(item),
			"screen": _screen(item),
		})

	for id in preset["modules"]:
		var path := root.path_join(MODULE_DIR).path_join(String(id) + ".json")
		var item: Variant = _read_json(path)
		if not item is Dictionary:
			return "module absent du catalogue : " + String(id)
		modules.append({
			"id": id,
			"label": _label(item["designation"]),
			"mass": _mass(item),
			"screen": _screen(item),
			"capacity": int(item["proprietes"].get("container_capacity", 0)),
		})
	return ""


## Mounted units of a sorte, all entries together.
func qty(sorte: String) -> int:
	var total := 0
	for entry in systems:
		if entry.sorte == sorte:
			total += int(entry.qty)
	return total


static func _screen(item: Dictionary) -> String:
	var screen: Variant = item.get("ecran", {})
	if not screen is Dictionary:
		return ""
	return String(screen.get("nom", ""))


static func _mass(item: Dictionary) -> int:
	var mass: Variant = item.get("proprietes", {}).get("mass", 0)
	if mass is Dictionary:
		return int(mass.get("valeur", 0))
	return int(mass)


static func _label(designation: String) -> String:
	return designation.get_slice(".", designation.get_slice_count(".") - 1)


static func _read_json(path: String) -> Variant:
	if not FileAccess.file_exists(path):
		return null
	return JSON.parse_string(FileAccess.get_file_as_string(path))
