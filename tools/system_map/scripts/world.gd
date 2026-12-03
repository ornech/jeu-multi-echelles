extends RefCounted
## Stations and vessels: list rows, screen markers and sheet. No display node here.

const TITLES := {"station": "group.station", "vessel": "group.vessel"}

const Listing := preload("res://scripts/listing.gd")
const History := preload("res://scripts/history.gd")
const Traffic := preload("res://scripts/traffic.gd")


## Keys of the listed entries: the stations; the vessels of the open station,
## the one selected or carrying the selected vessel; with a search, the matching
## stations and vessels (specs/noyau/carte-monde-de-depart.md, 2.3).
static func rows(state: RefCounted) -> Array:
	if not state.show_world:
		return []
	var wanted := Listing.fold(state.search)
	var open := open_station(state)
	return state.world.keys.filter(func(key: String) -> bool:
		var entry: Dictionary = state.world.entries[key]
		if not wanted.is_empty():
			return Listing.fold(entry.name).contains(wanted)
		return entry.kind == "station" or entry.station == open)


## The station whose vessels are listed: the selected one, or that of the selected vessel.
static func open_station(state: RefCounted) -> String:
	var entry: Variant = state.world.entries.get(state.selected_object)
	if entry == null:
		return ""
	return state.selected_object if entry.kind == "station" else entry.station


static func row_text(state: RefCounted, texts: RefCounted, key: String) -> String:
	var entry: Dictionary = state.world.entries[key]
	return texts.text("format.%s_row" % entry.kind,
			{"name": entry.name, "vessels": entry.get("vessels", 0)})


## Markers of the world at the displayed date. A vessel in flight stands on its
## track. Beside the selected body, its stations with the number of vessels moored
## and holding there, and the selected vessel under its station; beside any other
## body, one marker counting its stations and vessels, whose name is hidden where it
## would cover the name of a more crowded group. They are
## stacked in display order: the shift is a display setting, taken from the edge of
## a body and of a marker drawn at true size, the position itself being the centre
## of the body.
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
		var entry: Dictionary = state.world.entries.get(placed.key, {"kind": "station"})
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
			"name_shown": true,
		}
		if placed.has("label_key"):
			marker.label_key = placed.label_key
			marker.label_args = placed.label_args
		else:
			marker.label = entry.name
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
	_hide_covered_groups(settings, found)
	# A vessel in flight comes in front.
	flying.append_array(found)
	return flying


## Hides the name of a group lying within the name box of a more crowded one.
static func _hide_covered_groups(settings: Dictionary, found: Array) -> void:
	var groups: Array = found.filter(func(marker: Dictionary) -> bool:
		return marker.id.begins_with("group:"))
	groups.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return a.label_args.vessels > b.label_args.vessels \
				or (a.label_args.vessels == b.label_args.vessels and a.id < b.id))
	var named: Array = []
	for group in groups:
		for other in named:
			var gap: Vector2 = (group.position - other.position).abs()
			if gap.x < settings.world_label_width_px and gap.y < settings.world_row_px:
				group.name_shown = false
				break
		if group.name_shown:
			named.append(group)


## Radius in kilometres of a station or a vessel, from its declared size.
static func _radius_km(entry: Dictionary) -> float:
	if entry.kind == "station":
		return entry.get("diameter_m", 0.0) / 2000.0
	return entry.get("size_m", 0.0) / 2000.0


## What the map shows at a time, in display order: {"key", "body"} beside a body,
## or {"key", "flight"} on a track; a station or a group also carries its label
## key and arguments. Without a history, the initial state; with one, where each
## vessel is at that time.
static func _placed(state: RefCounted, time_ms: int) -> Array:
	var found: Array = []
	# Vessels by station: [moored ids, holding ids].
	var there := {}
	for key in state.world.keys:
		var entry: Dictionary = state.world.entries[key]
		if entry.kind != "vessel":
			continue
		var id := int(key.get_slice(":", 1))
		var at := {"kind": "unknown"} if state.history.is_empty() \
				else Traffic.situation(state.history, id, time_ms)
		match at.kind:
			"unknown":
				there.get_or_add(entry.station, [[], []])[1 if entry.holding else 0].append(id)
			"docked", "arrived":
				there.get_or_add("station:%d" % at.station, [[], []])[0].append(id)
			"flying":
				found.append({"key": key, "flight": at.flight})
	var bodies: Array = []
	var stations := {}
	for key in state.world.keys:
		var entry: Dictionary = state.world.entries[key]
		if entry.kind == "station":
			if not stations.has(entry.body):
				bodies.append(entry.body)
			stations.get_or_add(entry.body, []).append(key)
	for body in bodies:
		if body != state.selected_id:
			var vessels := 0
			for key in stations[body]:
				for part in there.get(key, [[], []]):
					vessels += part.size()
			found.append({"key": "group:" + body, "body": body,
					"label_key": "format.body_group",
					"label_args": {"body": body, "stations": stations[body].size(),
							"vessels": vessels}})
			continue
		for key in stations[body]:
			var parts: Array = there.get(key, [[], []])
			found.append({"key": key, "body": body, "label_key": "format.station_counts",
					"label_args": {"name": state.world.entries[key].name,
							"moored": parts[0].size(), "holding": parts[1].size()}})
			var selected: String = state.selected_object
			if selected.begins_with("vessel:"):
				var id := int(selected.get_slice(":", 1))
				if parts[0].has(id) or parts[1].has(id):
					found.append({"key": selected, "body": body})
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
	else:
		var all: int = entry.get("vessels", 0)
		identity.append(["label.moored_count", str(all - entry.get("holding", 0))])
		identity.append(["label.holding_count", str(entry.get("holding", 0))])
	identity.append(["label.body", Listing.display_name(state.model, texts, entry.body)])
	return [
		{"title": TITLES[entry.kind], "rows": identity},
		{"title": "group.simplifications", "rows": [[
			"simplification.place_at_body_centre",
			texts.text("value.place_at_body_centre"),
		]]},
	]
