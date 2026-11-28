extends RefCounted
## What the user chose: time and its flow, selected and measured bodies, filters,
## camera.

const Calendar := preload("res://scripts/calendar.gd")
const MapView := preload("res://scripts/map_view.gd")
const WorldLoader := preload("res://scripts/world_loader.gd")

const SETTINGS_PATH := "res://display_settings.json"

var model: Dictionary
var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS_PATH))
var jd: float
## Julian day of world time zero: the date the map opens on.
var opening_jd: float
var playing := false
## Base 10 logarithm of the playback speed.
var speed_exponent: float
## The selected body is also the centred body.
var selected_id: String
## Stations and vessels; empty without a world export.
var world: Dictionary = WorldLoader.EMPTY
## Selected station or vessel; empty when the body itself is selected.
var selected_object := ""
var show_world := true
## Empty when no distance is measured.
var measured_id := ""
var shown_types := {}
var all_asteroid_orbits := false
var major_names := true
var asteroid_names := false
var search := ""
var distance_au: float
var yaw_deg: float
var pitch_deg: float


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
## the supported years.
func advance(seconds: float) -> bool:
	if not playing:
		return false
	var end := Calendar.to_jd({"year": 9999, "month": 12, "day": 31}) + 1439.0 / 1440.0
	var target := jd + seconds * speed() / 86400.0
	jd = minf(target, end)
	if target >= end:
		playing = false
	return true


## Signed days between the displayed date and the epoch of a body with an orbit.
func epoch_offset(id: String) -> float:
	return jd - model.bodies[id].orbit.epoch_jd_tdb


## A station or a vessel stands for the body that carries it.
func activate(key: String, measure: bool) -> void:
	var entry: Variant = world.entries.get(key)
	var id: String = key if entry == null else entry.body
	if measure:
		measured_id = id
	else:
		selected_id = id
		selected_object = "" if entry == null else key
		frame()


## Sets the camera distance that suits the selected body.
func frame() -> void:
	var body: Dictionary = model.bodies[selected_id]
	if selected_id == model.star_id:
		_set_distance(settings.camera.initial_distance_au)
		return
	var widest := 0.0
	for id in model.ids:
		var other: Dictionary = model.bodies[id]
		if other.type == "satellite" and other.centre == selected_id:
			widest = maxf(widest, other.orbit.a_km)
	if widest == 0.0 and body.type == "satellite":
		widest = body.orbit.a_km
	_set_distance(settings.framing.default_au if widest == 0.0
			else settings.framing.orbit_factor * widest / model.au_km)


## Mean radius in km of a body; zero when the export gives no size.
func radius_km(id: String) -> float:
	var size: Variant = model.bodies[id].get("size")
	if not size is Dictionary:
		return 0.0
	var radii: Variant = size.get("radii_km")
	if radii is Array and not radii.is_empty():
		return radii.reduce(func(sum: float, radius: float) -> float: return sum + radius, 0.0) \
				/ radii.size()
	var mean: Variant = size.get("mean_radius_km")
	return mean if mean is float else 0.0


## The camera stays outside the centred body.
func _set_distance(au: float) -> void:
	var camera: Dictionary = settings.camera
	var radius := radius_km(selected_id)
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
