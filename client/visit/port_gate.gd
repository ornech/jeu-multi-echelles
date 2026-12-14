extends SubViewportContainer
## The way from the ship into the port it is docked at (specs/noyau/visite-d-un-port.md): the visit
## of that establishment, in a viewport of its own so that its camera moves nothing else.

signal closed

const Visit := preload("res://visit/port_visit.tscn")
## Written by `places layout`; never tracked.
const LAYOUT := "res://data/ports.json"

## The berth of the vessel, the name of an establishment of the layout. Set before entering the tree.
var berth := ""


func _ready() -> void:
	stretch = true
	var view := SubViewport.new()
	add_child(view)
	var visit := Visit.instantiate()
	visit.embedded = true
	visit.base = base_named(berth)
	visit.closed.connect(closed.emit)
	view.add_child(visit)


## The establishment called `name` in the layout, empty when there is none.
static func base_named(name: String) -> Dictionary:
	var text := FileAccess.get_file_as_string(LAYOUT)
	var layout: Variant = JSON.parse_string(text) if not text.is_empty() else null
	if layout is Dictionary:
		for base: Dictionary in layout.get("bases", []):
			if str(base.name) == name:
				return base
	push_error("port visit: no plan for '%s' in %s" % [name, LAYOUT])
	return {}
