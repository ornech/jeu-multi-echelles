@tool
extends Node2D
## Root of a place module (specs/noyau/plans-des-lieux.md, 3.1): the function it fills. Its
## children are the pieces and doors of the vessel interiors; an exterior door marks a connection.

@export var module_function := ""


## The geometry owned by this scene, in metres. Callers place and turn the module without
## depending on its child names or hierarchy.
func geometry() -> Dictionary:
	var pieces := []
	var doors := []
	for child: Node in get_children():
		if not child.has_method("metres"):
			continue
		if child.has_method("layout"):
			var props := []
			for prop: Node in child.get_children():
				if prop.has_method("entry"):
					props.append(prop.entry())
			pieces.append({"id": str(child.name), "kind": str(child.genre),
				"rect": child.metres(), "props": props,
				"furnished": bool(child.layout().get("furnished", false))})
		elif child.get("between") is PackedStringArray:
			var between: PackedStringArray = child.between
			if between.size() == 2:
				var door := {"between": Array(between), "rect": child.metres()}
				if str(child.get("service")) not in ["", "<null>"]:
					door["service"] = str(child.service)
				doors.append(door)
	return {"pieces": pieces, "doors": doors}
