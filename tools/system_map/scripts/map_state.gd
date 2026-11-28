extends RefCounted
## What the user chose: date, selected and measured bodies, filters, camera.

const Calendar := preload("res://scripts/calendar.gd")
const MapView := preload("res://scripts/map_view.gd")
const WorldLoader := preload("res://scripts/world_loader.gd")

const SETTINGS_PATH := "res://display_settings.json"

var model: Dictionary
var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS_PATH))
var jd: float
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
	jd = Calendar.to_jd(Calendar.from_jd(model.planet_epoch_jd))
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


func step_date(unit: String, amount: int) -> void:
	jd = Calendar.step(jd, unit, amount)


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
	var camera: Dictionary = settings.camera
	distance_au = clampf(distance_au * pow(camera.zoom_factor, -steps),
			camera.min_distance_au, camera.max_distance_au)
