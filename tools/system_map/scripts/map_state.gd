extends RefCounted
## What the user chose: time and its flow, selected and measured bodies, filters,
## camera.

const Calendar := preload("res://scripts/calendar.gd")
const MapView := preload("res://scripts/map_view.gd")
const WorldLoader := preload("res://scripts/world_loader.gd")
const History := preload("res://scripts/history.gd")
const Orbit := preload("res://scripts/orbit.gd")
const Detail := preload("res://scripts/detail.gd")
const Traffic := preload("res://scripts/traffic.gd")
const Listing := preload("res://scripts/listing.gd")
const Surfaces := preload("res://scripts/surfaces.gd")

const SETTINGS_PATH := "res://display_settings.json"

var model: Dictionary
var surfaces := Surfaces.new()
var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS_PATH))
var jd: float
## Julian day of world time zero: the date the map opens on.
var opening_jd: float
var playing := false
## Base 10 logarithm of the playback speed.
var speed_exponent: float
## The selected body is also the centred body, except behind a vessel in flight:
## it is then its destination.
var selected_id: String
## Stations and vessels; empty without a world export.
var world: Dictionary = WorldLoader.EMPTY
## Selected station or vessel; empty when the body itself is selected.
var selected_object := ""
## Empty without a history file.
var history := {}
## Index of the chosen fact in the history; -1 without one.
var selected_fact := -1
## Whether the feed shows the facts of the selected station or vessel only.
var chosen_only := false
var show_world := true
## Empty when no distance is measured.
var measured_id := ""
var shown_types := {}
## Orbits of the moons without a size, and of the small bodies.
var satellite_orbits := false
var small_body_orbits := false
var major_names := true
var small_body_names := false
var search := ""
var distance_au: float
var yaw_deg: float
var pitch_deg: float
## Positions computed for the displayed date, by body.
var positions := {}
var _positions_jd := NAN
## Mean radii already computed, by body.
var _radii := {}
var _by_size := {}
## The last choice of kept bodies, and what it was made from.
var _choice := {}
var _offsets := {}
var _choice_key: Array = []


func _init(loaded_model: Dictionary) -> void:
	model = loaded_model
	opening_jd = Calendar.to_jd(Calendar.from_jd(model.planet_epoch_jd))
	jd = opening_jd
	set_speed_exponent(log(settings.playback.initial_speed) / log(10.0))
	selected_id = model.star_id
	for type in settings.type_priority:
		shown_types[type] = true
	distance_au = settings.camera.initial_distance_au
	yaw_deg = settings.camera.initial_yaw_deg
	pitch_deg = settings.camera.initial_pitch_deg


func date_text() -> String:
	return Calendar.format(Calendar.from_jd(jd))


func set_date_text(text: String) -> bool:
	var date := Calendar.parse(text)
	if date.is_empty():
		return false
	jd = Calendar.to_jd(date)
	return true


func set_speed_exponent(exponent: float) -> void:
	speed_exponent = clampf(exponent, 0.0, settings.playback.max_speed_exponent)


## Displayed seconds per real second, to two significant digits.
func speed() -> int:
	var exact := pow(10.0, speed_exponent)
	var unit := maxf(1.0, pow(10.0, floorf(log(exact) / log(10.0) + 1e-9) - 1.0))
	return int(roundf(exact / unit) * unit)


## Lets real seconds pass; true when the time moved. Playback stops at the end of
## the history, or without one at the end of the supported years.
func advance(seconds: float) -> bool:
	if not playing:
		return false
	var end := Calendar.to_jd({"year": 9999, "month": 12, "day": 31}) + 1439.0 / 1440.0
	if not history.is_empty():
		end = History.jd_of(self, history.end_ms)
		# A date typed beyond the history stays where it is.
		if jd >= end:
			playing = false
			return true
	var target := jd + seconds * speed() / 86400.0
	jd = minf(target, end)
	if target >= end:
		playing = false
	return true


## Position of a body at the displayed date, computed once for it.
func position(id: String) -> PackedFloat64Array:
	if jd != _positions_jd:
		positions.clear()
		_positions_jd = jd
	if not positions.has(id):
		var point := PackedFloat64Array([0.0, 0.0, 0.0])
		if id != model.star_id:
			var body: Dictionary = model.bodies[id]
			var centre := position(body.centre)
			point = Orbit.point_at(body.orbit, Orbit.anomaly_at(body.orbit, jd))
			for axis in 3:
				point[axis] += centre[axis]
		positions[id] = point
	return positions[id]


## Position of a body relative to one it orbits, directly or not, at any date, in
## km. The ends of a flight: computed once for each.
func offset(id: String, centre: String, date: float) -> PackedFloat64Array:
	var key := [id, centre, date]
	if not _offsets.has(key):
		var point := PackedFloat64Array([0.0, 0.0, 0.0])
		var current := id
		while current != centre:
			var body: Dictionary = model.bodies[current]
			var relative := Orbit.point_at(body.orbit, Orbit.anomaly_at(body.orbit, date))
			for axis in 3:
				point[axis] += relative[axis]
			current = body.centre
		_offsets[key] = point
	return _offsets[key]


## Kept bodies of the image (Detail.choose). Turning the view changes nothing.
func choice() -> Dictionary:
	var key := [jd, distance_au, selected_id, selected_object, measured_id,
			shown_types.values(), world.entries.keys(), settings.detail.hash()]
	if key != _choice_key:
		_choice = Detail.choose(self)
		_choice_key = key
	return _choice


## The bodies with an orbit, largest first, then by identifier, those without a
## size last: parallel lists computed once, "id", "type", "centre",
## "diameter_km", "periapsis_km" and "apoapsis_km".
func by_size() -> Dictionary:
	if _by_size.is_empty():
		var ids: Array = model.ids.filter(func(id: String) -> bool:
			return model.bodies[id].has("orbit"))
		ids.sort_custom(func(a: String, b: String) -> bool:
			var first := radius_km(a)
			var second := radius_km(b)
			return a < b if first == second else first > second)
		_by_size = {
			"id": PackedStringArray(ids), "type": PackedStringArray(),
			"centre": PackedStringArray(), "diameter_km": PackedFloat64Array(),
			"periapsis_km": PackedFloat64Array(), "apoapsis_km": PackedFloat64Array(),
		}
		for id in ids:
			var body: Dictionary = model.bodies[id]
			_by_size.type.append(body.type)
			_by_size.centre.append(body.centre)
			_by_size.diameter_km.append(2.0 * radius_km(id))
			_by_size.periapsis_km.append(body.orbit.a_km * (1.0 - body.orbit.e))
			_by_size.apoapsis_km.append(body.orbit.a_km * (1.0 + body.orbit.e))
	return _by_size


## Signed days between the displayed date and the epoch of a body with an orbit.
func epoch_offset(id: String) -> float:
	return jd - model.bodies[id].orbit.epoch_jd_tdb


## A station or a vessel stands for the body that carries it.
func activate(key: String, measure: bool) -> void:
	# A group of stations stands for its body.
	if key.begins_with("group:"):
		key = key.substr(6)
	var entry: Variant = world.entries.get(key)
	var id: String = key if entry == null else entry.body
	if measure:
		var there := _body_of(key)
		measured_id = id if there.is_empty() else there
	else:
		selected_id = id
		selected_object = "" if entry == null else key
		selected_fact = -1
		follow()
		frame()


## Where the selected vessel is at the displayed date (Traffic.situation); empty
## when the selection is not a vessel of the history.
func followed() -> Dictionary:
	var found := History.subject(self)
	if found.get("kind") != "vessel":
		return {}
	return Traffic.situation(history, found.id, History.time_of(self, jd))


## Keeps the selected body that of the selected vessel, the camera outside it.
func follow() -> void:
	if followed().is_empty():
		return
	var there := _body_of(selected_object)
	if not there.is_empty():
		selected_id = there
		_set_distance(distance_au)


## Point of the map at the centre of the view, in km: the vessel followed in
## flight, else the selected body.
func centre() -> PackedFloat64Array:
	var found := followed()
	if found.get("kind") == "flying":
		var at := Traffic.position(self, found.flight, History.time_of(self, jd))
		if not at.is_empty():
			return at
	return position(selected_id)


## Name of what stands at the centre of the view.
func centre_name(texts: RefCounted) -> String:
	if followed().get("kind") == "flying":
		return world.entries[selected_object].name
	return Listing.display_name(model, texts, selected_id)


## The body where a vessel of the history stands, its destination in flight;
## empty for anything else, or when the map does not show the station.
func _body_of(key: String) -> String:
	if history.is_empty() or not key.begins_with("vessel:"):
		return ""
	var found := Traffic.situation(history, int(key.get_slice(":", 1)),
			History.time_of(self, jd))
	var station: int = found.station
	if found.kind == "flying":
		station = found.flight.destination
	var entry: Variant = world.entries.get("station:%d" % station)
	return "" if entry == null else entry.body


## Pauses and places the map at a world time; the selection stays.
func jump(time_ms: int) -> void:
	playing = false
	jd = History.jd_of(self, time_ms)
	follow()


## Pauses, places the map at the instant of the fact and, unless the feed keeps
## to the selection, on its station, if the map shows it.
func choose_fact(index: int) -> void:
	var fact: Dictionary = history.facts[index]
	var keeps := chosen_only and not History.subject(self).is_empty()
	jump(fact.t_ms)
	var key := "station:%d" % fact.station
	if world.entries.has(key) and not keeps:
		activate(key, false)
	selected_fact = index


## Sets the camera distance that suits the selected body, or the track of the
## vessel followed in flight.
func frame() -> void:
	var found := followed()
	if found.get("kind") == "flying":
		var reach := _track_reach_km(found.flight)
		if reach > 0.0:
			_set_distance(settings.framing.orbit_factor * reach / model.au_km)
			return
	var body: Dictionary = model.bodies[selected_id]
	if selected_id == model.star_id:
		_set_distance(settings.camera.initial_distance_au)
		return
	var reference := _reference_axis_km(selected_id)
	if reference == 0.0 and body.type == "satellite":
		reference = body.orbit.a_km
	_set_distance(settings.framing.default_au if reference == 0.0
			else settings.framing.orbit_factor * reference / model.au_km)


## The farthest the track of a flight goes from the vessel, in km.
func _track_reach_km(flight: Dictionary) -> float:
	var track := Traffic.track(self, flight, History.time_of(self, jd))
	if track.is_empty():
		return 0.0
	var here := centre()
	var reach := 0.0
	for part in track.values():
		for index in range(0, part.size(), 3):
			var x: float = part[index] - here[0]
			var y: float = part[index + 1] - here[1]
			var z: float = part[index + 2] - here[2]
			reach = maxf(reach, sqrt(x * x + y * y + z * z))
	return reach


## Semi-major axis of the reference satellite of a body: the farthest major one,
## else the farthest sized one; zero without any.
func _reference_axis_km(centre: String) -> float:
	var major := 0.0
	var sized := 0.0
	for id in model.ids:
		var body: Dictionary = model.bodies[id]
		if body.type != "satellite" or body.centre != centre or not is_sized(id):
			continue
		sized = maxf(sized, body.orbit.a_km)
		if radius_km(id) >= settings.framing.major_radius_km:
			major = maxf(major, body.orbit.a_km)
	return major if major > 0.0 else sized


func is_sized(id: String) -> bool:
	return radius_km(id) > 0.0


func is_small(id: String) -> bool:
	return model.bodies[id].type in settings.small_body_types


## Mean radius in km of a body; zero when the export gives no size.
func radius_km(id: String) -> float:
	if not _radii.has(id):
		_radii[id] = _mean_radius_km(id)
	return _radii[id]


func _mean_radius_km(id: String) -> float:
	var size: Variant = model.bodies[id].get("size")
	if not size is Dictionary:
		return 0.0
	var radii: Variant = size.get("radii_km")
	if radii is Array and not radii.is_empty():
		return radii.reduce(func(sum: float, radius: float) -> float: return sum + radius, 0.0) \
				/ radii.size()
	var mean: Variant = size.get("mean_radius_km")
	return mean if mean is float else 0.0


## The camera stays outside the centred body; a vessel in flight has no size.
func _set_distance(au: float) -> void:
	var camera: Dictionary = settings.camera
	var radius := 0.0 if followed().get("kind") == "flying" else radius_km(selected_id)
	var closest: float = camera.min_distance_au
	if radius > 0.0:
		closest = settings.true_size.min_distance_radii * radius / model.au_km
	distance_au = clampf(au, closest, camera.max_distance_au)


## Key of the selected list row or marker.
func selected_key() -> String:
	return selected_id if selected_object.is_empty() else selected_object


## Click in a view of the given size; a click on no marker changes nothing.
func click(point: Vector2, measure: bool, size: Vector2) -> void:
	var id: String = MapView.pick(MapView.markers(self, size), point)
	if not id.is_empty():
		activate(id, measure)


func is_type_shown(id: String) -> bool:
	return shown_types[model.bodies[id].type]


func set_type_shown(type: String, shown: bool) -> void:
	shown_types[type] = shown
	if not measured_id.is_empty() and not is_type_shown(measured_id):
		measured_id = ""


func rotate(delta_x_px: float, delta_y_px: float) -> void:
	var camera: Dictionary = settings.camera
	yaw_deg = fposmod(yaw_deg - delta_x_px * camera.degrees_per_pixel, 360.0)
	pitch_deg = clampf(pitch_deg + delta_y_px * camera.degrees_per_pixel,
			-camera.max_pitch_deg, camera.max_pitch_deg)


## Positive steps move closer.
func zoom(steps: int) -> void:
	_set_distance(distance_au * pow(settings.camera.zoom_factor, -steps))
