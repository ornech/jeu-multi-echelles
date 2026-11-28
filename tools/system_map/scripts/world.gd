extends RefCounted
## Stations and vessels: list rows, screen markers and sheet. No display node here.

const TITLES := {"station": "group.station", "vessel": "group.vessel"}

const Listing := preload("res://scripts/listing.gd")
const Orbit := preload("res://scripts/orbit.gd")


## Keys of the shown entries matching the search, each station followed by its vessels.
static func rows(state: RefCounted) -> Array:
	if not state.show_world:
		return []
	var wanted := Listing.fold(state.search)
	return state.world.keys.filter(func(key: String) -> bool:
		return wanted.is_empty() or Listing.fold(state.world.entries[key].name).contains(wanted))


static func row_text(state: RefCounted, texts: RefCounted, key: String) -> String:
	var entry: Dictionary = state.world.entries[key]
	return texts.text("format.%s_row" % entry.kind, {"name": entry.name})


## Markers set beside their body, stacked in display order. The shift is a
## display setting, taken from the edge of a body drawn at true size: the
## position itself is the centre of the body.
static func markers(state: RefCounted, view: Dictionary, centre: PackedFloat64Array) -> Array:
	var found: Array = []
	if not state.show_world:
		return found
	var MapView: GDScript = load("res://scripts/map_view.gd")
	var settings: Dictionary = state.settings
	var area := Rect2(Vector2.ZERO, view.size).grow(settings.camera.screen_margin_px)
	var stacked := {}
	for key in state.world.keys:
		var entry: Dictionary = state.world.entries[key]
		var row: int = stacked.get(entry.body, 0)
		stacked[entry.body] = row + 1
		var at := Orbit.position(state.model, entry.body, state.jd)
		var point: PackedFloat64Array = MapView.view_coordinates(
				view, at[0] - centre[0], at[1] - centre[1], at[2] - centre[2])
		if point[2] < view.near:
			continue
		var screen: PackedFloat64Array = MapView.to_screen(view, point)
		var body_position := Vector2(screen[0], screen[1])
		if not area.has_point(body_position):
			continue
		var shift := Vector2(settings.world_offset_px[0],
				settings.world_offset_px[1] + row * settings.world_row_px)
		var body_type: String = state.model.bodies[entry.body].type
		var symbol: float = settings.markers[body_type].diameter_px
		var diameter: float = MapView.apparent_diameter(
				view, state.radius_km(entry.body), point[2])
		if state.shown_types[body_type] and diameter > symbol:
			# Down and right along the radius, as far as the disc exceeds the marker.
			shift += Vector2.ONE.normalized() * (diameter - symbol) / 2.0
		found.append({
			"id": key, "type": entry.kind, "position": body_position + shift,
			"diameter": settings.markers[entry.kind].diameter_px,
			"name_shown": true, "label": entry.name,
		})
	return found


## Sheet of the selected station or vessel, shaped like the sheet of a body.
static func sections(state: RefCounted, texts: RefCounted) -> Array:
	var entry: Dictionary = state.world.entries[state.selected_object]
	var identity: Array = [
		["label.name", entry.name],
		["label.type", texts.text("type." + entry.kind)],
	]
	if entry.kind == "vessel":
		identity.append(["label.registration", entry.registration])
		identity.append(["label.station", state.world.entries[entry.station].name])
	identity.append(["label.body", Listing.display_name(state.model, texts, entry.body)])
	return [
		{"title": TITLES[entry.kind], "rows": identity},
		{"title": "group.simplifications", "rows": [[
			"simplification.place_at_body_centre",
			texts.text("value.place_at_body_centre"),
		]]},
	]
