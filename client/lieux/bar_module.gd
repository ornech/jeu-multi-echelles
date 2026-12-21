@tool
extends "res://lieux/module.gd"
## Tables and chairs belong to this module; the composer supplies place identity.

var _variant := 0

func configure_furniture(identity: String, variant: int = -1) -> void:
	_variant = posmod(identity.hash() if variant < 0 else variant, 2)

func geometry() -> Dictionary:
	var result: Dictionary = super.geometry()
	for piece: Dictionary in result.pieces:
		var compact: bool = float(piece.rect[2]) < 8.0
		var fixed: Array = []
		for prop: Dictionary in piece.props:
			if prop.kind not in ["table", "seat"]:
				if compact and prop.kind == "shelf":
					prop.centre = Vector2(5.85, 2.0)
					prop.size = Vector2(0.2, 3.0)
					prop.quarter_turns = 0
				fixed.append(prop)
		var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bar_layouts.json"))
		var profile: Dictionary = data.compact if compact else data.standard
		for placement: Array in profile.tables:
			var centre := Vector2(float(placement[0]), float(placement[1]))
			fixed.append({"kind": "bar_table", "centre": centre, "size": Vector2.ONE * float(data.table_diameter_m), "solid": true})
			for index in int(profile.stools_per_table):
				var direction := Vector2.from_angle(TAU * float(index) / float(profile.stools_per_table))
				fixed.append({"kind": "bar_stool", "centre": centre + direction * float(data.stool_offset_m), "size": Vector2.ONE * float(data.stool_diameter_m), "solid": true})
		piece.props = fixed
		piece.furnished = true
	return result
