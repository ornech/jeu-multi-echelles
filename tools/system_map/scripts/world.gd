extends RefCounted
## Stations and vessels: list rows, screen markers and sheet. No display node here.

const TITLES := {"station": "group.station", "vessel": "group.vessel"}

const Listing := preload("res://scripts/listing.gd")
const History := preload("res://scripts/history.gd")
const Traffic := preload("res://scripts/traffic.gd")


## Keys of the shown entries matching the search, each station followed by its vessels.
static func rows(state: RefCounted) -> Array:
	if not state.show_world:
		return []
	var wanted := Listing.fold(state.search)
	return state.world.keys.filter(func(key: String) -> bool:
		return _shown(state, key) and (wanted.is_empty()
				or Listing.fold(state.world.entries[key].name).contains(wanted)))


## A vessel holding near its station is shown only when the filter asks for it.
static func _shown(state: RefCounted, key: String) -> bool:
	return state.show_holding or not state.world.entries[key].get("holding", false)


static func row_text(state: RefCounted, texts: RefCounted, key: String) -> String:
	var entry: Dictionary = state.world.entries[key]
	return texts.text("format.%s_row" % entry.kind, {"name": entry.name})


## Markers of the stations and vessels at the displayed date. A vessel in flight
## stands on its track. The others are set beside their body, stacked in display
## order: the shift is a display setting, taken from the edge of a body and of a
## marker drawn at true size, the position itself being the centre of the body.
static func markers(state: RefCounted, view: Dictionary, centre: PackedFloat64Array) -> Array:
	var found: Array = []
	if not state.show_world:
		return found
	var MapView: GDScript = load("res://scripts/map_view.gd")
	var settings: Dictionary = state.settings
	var area := Rect2(Vector2.ZERO, view.size).grow(settings.camera.screen_margin_px)
	var flying: Array = []
	var beside := {}
	var time := History.time_of(state, state.jd)
	for placed in _placed(state, time):
		var entry: Dictionary = state.world.entries[placed.key]
		var at: PackedFloat64Array = Traffic.position(state, placed.flight, time) \
				if placed.has("flight") else state.position(placed.body)
		if at.is_empty():
			continue
		var point: PackedFloat64Array = MapView.view_coordinates(
				view, at[0] - centre[0], at[1] - centre[1], at[2] - centre[2])
		if point[2] < view.near:
			continue
		var screen: PackedFloat64Array = MapView.to_screen(view, point)
		var position := Vector2(screen[0], screen[1])
		if not area.has_point(position):
			continue
		var symbol: float = settings.markers[entry.kind].diameter_px
		var diameter := maxf(symbol,
				MapView.apparent_diameter(view, _radius_km(entry), point[2]))
		var marker := {
			"id": placed.key, "type": entry.kind, "position": position, "diameter": diameter,
			"name_shown": true, "label": entry.name,
		}
		if placed.has("body"):
			beside.get_or_add(placed.body, []).append([marker, point[2]])
		else:
			flying.append(marker)
	for body in beside:
		var stack: Array = beside[body]
		var type: String = state.model.bodies[body].type
		var symbol: float = settings.markers[type].diameter_px
		var depth: float = stack[0][1]
		var disc: float = MapView.apparent_diameter(view, state.radius_km(body), depth)
		var body_growth := 0.0
		if state.shown_types[type] and disc > symbol:
			body_growth = (disc - symbol) / 2.0
		var down := 0.0
		var previous := 0.0
		for index in stack.size():
			var marker: Dictionary = stack[index][0]
			if index > 0:
				# Rows follow the displayed diameters, so that grown markers never overlap.
				down += maxf(settings.world_row_px,
						(previous + marker.diameter) / 2.0 + settings.world_gap_px)
			previous = marker.diameter
			var own_growth: float = maxf(0.0,
					marker.diameter - settings.markers[marker.type].diameter_px) / 2.0
			# Down and right along the radius, as far as a disc or a marker exceeds its symbol.
			marker.position += Vector2(settings.world_offset_px[0],
					settings.world_offset_px[1] + down) \
					+ Vector2.ONE.normalized() * (body_growth + own_growth)
			found.append(marker)
	# A vessel in flight comes in front.
	flying.append_array(found)
	return flying


## Radius in kilometres of a station or a vessel, from its declared size.
static func _radius_km(entry: Dictionary) -> float:
	if entry.kind == "station":
		return entry.get("diameter_m", 0.0) / 2000.0
	return entry.get("size_m", 0.0) / 2000.0


## What the map shows at a time, in display order: {"key", "body"} beside a body,
## or {"key", "flight"} on a track. Without a history, the initial state; with
## one, each station followed by the vessels there, by identifier.
static func _placed(state: RefCounted, time_ms: int) -> Array:
	var found: Array = []
	if state.history.is_empty():
		for key in state.world.keys:
			if _shown(state, key):
				found.append({"key": key, "body": state.world.entries[key].body})
		return found
	var there := {}
	for key in state.world.keys:
		var entry: Dictionary = state.world.entries[key]
		if entry.kind != "vessel" or not _shown(state, key):
			continue
		var id := int(key.get_slice(":", 1))
		var at := Traffic.situation(state.history, id, time_ms)
		match at.kind:
			"unknown":
				there.get_or_add(entry.station, []).append(id)
			"docked", "arrived":
				there.get_or_add("station:%d" % at.station, []).append(id)
			"flying":
				found.append({"key": key, "flight": at.flight})
	for key in state.world.keys:
		var entry: Dictionary = state.world.entries[key]
		if entry.kind != "station":
			continue
		found.append({"key": key, "body": entry.body})
		var vessels: Array = there.get(key, [])
		vessels.sort()
		for id in vessels:
			found.append({"key": "vessel:%d" % id, "body": entry.body})
	return found


## Sheet of the selected station or vessel, shaped like the sheet of a body.
static func sections(state: RefCounted, texts: RefCounted) -> Array:
	var entry: Dictionary = state.world.entries[state.selected_object]
	var holding: bool = entry.get("holding", false)
	var identity: Array = [
		["label.name", entry.name],
		["label.type", texts.text("type.vessel_holding" if holding else "type." + entry.kind)],
	]
	if entry.kind == "vessel":
		identity.append(["label.registration", entry.registration])
		identity.append(["label.holding_near" if holding else "label.station",
				state.world.entries[entry.station].name])
	identity.append(["label.body", Listing.display_name(state.model, texts, entry.body)])
	return [
		{"title": TITLES[entry.kind], "rows": identity},
		{"title": "group.simplifications", "rows": [[
			"simplification.place_at_body_centre",
			texts.text("value.place_at_body_centre"),
		]]},
	]
