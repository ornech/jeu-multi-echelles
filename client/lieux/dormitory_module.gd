@tool
extends "res://lieux/module.gd"
var _variant := 0
func configure_furniture(identity: String, variant: int = -1) -> void:
	_variant = posmod(identity.hash() if variant < 0 else variant, 2)
func geometry() -> Dictionary:
	var result: Dictionary = super.geometry()
	var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/dormitory.json"))
	for piece: Dictionary in result.pieces:
		var compact: bool = float(piece.rect[2]) < 8.0
		var props: Array = []
		for prop: Dictionary in piece.props:
			if prop.kind != "berth":
				props.append(prop)
		for at: Array in (data.compact if compact else data.standard):
			props.append({"kind": "dorm_bed", "centre": Vector2(float(at[0]), float(at[1])), "size": Vector2(0.85, 2.0), "solid": true, "variant": _variant})
		piece.props = props
		piece.furnished = true
	return result
