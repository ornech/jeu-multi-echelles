@tool
extends "res://lieux/module.gd"
## Keep the scene envelope and service props, replace dining groups before assembly.

@export_enum("standard", "compact") var furniture_profile := "standard"
@export_file("*.json") var furniture_layouts := "res://data/canteen_layouts.json"
@export_range(0, 2) var preview_variant := 0
var _variant := -1


## The composer supplies the stable place identity; an explicit variant is for the preview.
func configure_furniture(identity: String, variant: int = -1) -> void:
	var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(furniture_layouts))
	var choices: Array = data[furniture_profile]
	_variant = posmod(identity.hash(), choices.size()) if variant < 0 else posmod(variant, choices.size())


func geometry() -> Dictionary:
	var result: Dictionary = super.geometry()
	var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(furniture_layouts))
	var choices: Array = data[furniture_profile]
	var selected: int = posmod(preview_variant if _variant < 0 else _variant, choices.size())
	for piece: Dictionary in result.pieces:
		var table: Dictionary = {}
		var bench: Dictionary = {}
		var fixed: Array = []
		for prop: Dictionary in piece.props:
			if prop.kind == "dining_table":
				table = prop
			elif prop.kind == "banquette":
				bench = prop
			else:
				if prop.kind == "counter":
					prop["interaction_id"] = "canteen_service"
					prop["action"] = "canteen_order"
				fixed.append(prop)
		if table.is_empty() or bench.is_empty():
			continue
		for placement: Array in choices[selected].tables:
			var centre := Vector2(float(placement[0]), float(placement[1]))
			var turns := int(placement[2])
			var normal := Vector2.LEFT if turns % 2 else Vector2.DOWN
			var entry: Dictionary = table.duplicate(true)
			entry.centre = centre
			entry.quarter_turns = turns
			fixed.append(entry)
			for direction: float in [-1.0, 1.0]:
				entry = bench.duplicate(true)
				entry.centre = centre + normal * direction * float(data.bench_offset_m)
				entry.quarter_turns = turns
				fixed.append(entry)
		piece.props = fixed
		piece.furnished = true
	return result
