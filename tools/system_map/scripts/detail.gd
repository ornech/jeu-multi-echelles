extends RefCounted
## Which bodies the map computes for an image
## (specs/noyau/carte-paliers-de-detail.md). No display node here.

const Distances := preload("res://scripts/distances.gd")


## Smallest diameter in km shown at a camera distance; zero shows every body.
## The tiers are listed from the farthest to the nearest.
static func min_diameter_km(settings: Dictionary, distance_au: float) -> float:
	for tier in settings.detail.tiers:
		if distance_au >= tier.from_au:
			return tier.min_diameter_km
	return 0.0


## {"kept": set of ids, "ids": the same, sorted, "min_diameter_km", "capped"}.
## Only the positions of kept bodies are computed.
static func choose(state: RefCounted) -> Dictionary:
	var kept := {}
	for id in _always_kept(state):
		_keep_with_centres(state, kept, id)
	var minimum := min_diameter_km(state.settings, state.distance_au)
	var reach_km: float = state.settings.detail.reach_factor * state.distance_au \
			* state.model.au_km
	var budget: int = state.settings.detail.kept_body_budget
	var centred: PackedFloat64Array = state.position(state.selected_id)
	## Distance from each central body to the centred one.
	var away := {}
	var capped := false
	var table: Dictionary = state.by_size()
	var ids_by_size: PackedStringArray = table.id
	var types: PackedStringArray = table.type
	var centres: PackedStringArray = table.centre
	var diameters: PackedFloat64Array = table.diameter_km
	var periapses: PackedFloat64Array = table.periapsis_km
	var apoapses: PackedFloat64Array = table.apoapsis_km
	for index in ids_by_size.size():
		if diameters[index] < minimum:
			break
		var centre := centres[index]
		if not state.shown_types[types[index]] or not kept.has(centre):
			continue
		if not away.has(centre):
			away[centre] = _length(state.position(centre), centred)
		# The closest the orbit may come to the centred body.
		var distance: float = away[centre]
		if maxf(distance - apoapses[index], periapses[index] - distance) >= reach_km:
			continue
		var id := ids_by_size[index]
		if kept.has(id):
			continue
		if kept.size() >= budget:
			capped = true
			break
		kept[id] = true
	var ids := kept.keys()
	ids.sort()
	return {"kept": kept, "ids": ids, "min_diameter_km": minimum, "capped": capped}


## The line that tells which sizes are shown.
static func text(state: RefCounted, texts: RefCounted) -> String:
	var choice: Dictionary = state.choice()
	var line: String = texts.text("detail.all")
	if choice.min_diameter_km > 0.0:
		line = texts.text("detail.min_diameter",
				{"km": Distances.grouped(choice.min_diameter_km)})
	return texts.text("detail.capped", {"tier": line}) if choice.capped else line


static func _always_kept(state: RefCounted) -> Array:
	var found: Array = [state.model.star_id, state.selected_id]
	if not state.measured_id.is_empty():
		found.append(state.measured_id)
	for entry in state.world.entries.values():
		found.append(entry.body)
	var major: float = state.settings.framing.major_radius_km
	for id in state.model.ids:
		var type: String = state.model.bodies[id].type
		if type == "planet" or (type == "satellite" and state.radius_km(id) >= major):
			found.append(id)
	return found


## A body is placed from its central body, up to the star.
static func _keep_with_centres(state: RefCounted, kept: Dictionary, id: String) -> void:
	var current := id
	while not kept.has(current):
		kept[current] = true
		if current == state.model.star_id:
			return
		current = state.model.bodies[current].centre


static func _length(a: PackedFloat64Array, b: PackedFloat64Array) -> float:
	var x := a[0] - b[0]
	var y := a[1] - b[1]
	var z := a[2] - b[2]
	return sqrt(x * x + y * y + z * z)
