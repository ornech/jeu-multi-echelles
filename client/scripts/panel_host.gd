extends Control
## PanelHost: a screen area. It receives a view, loads the panel registered under its name and
## lets it show its data (specs/noyau/client-panneaux.md, sections 3.1 and 3.2). It knows no
## field proper to a view.

const PanelRegistry := preload("res://scripts/panel_registry.gd")
const Texts := preload("res://scripts/texts.gd")
const ViewPanel := preload("res://scripts/view_panel.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")

const UNREADABLE := "panel.error.unreadable"
const UNKNOWN_VIEW := "panel.error.unknown_view"
const INVALID_VIEW := "panel.error.invalid_view"

var texts: Texts
## View name to panel scene.
var registry: Dictionary = PanelRegistry.PANELS.duplicate()
## The panel shown, or null.
var panel: ViewPanel
## The radar panel shown, or null: it is fed by the radar agent, not by a view.
var radar: RadarPanel
## The identifier of the refusal shown, or empty.
var refusal := ""


func _init() -> void:
	clip_contents = true


## Shows the view held by a JSON file.
func show_file(path: String) -> void:
	var file := FileAccess.open(path, FileAccess.READ)
	var json := JSON.new()
	if file == null or json.parse(file.get_as_text()) != OK or not json.data is Dictionary:
		_refuse(UNREADABLE)
		return
	show_view(json.data)


## Replaces what the area shows with the panel of `view`, a `view` message of the protocol.
func show_view(view: Dictionary) -> void:
	var name: Variant = view.get("view")
	if not ViewPanel.is_constant(view.get("type"), "view") or not name is String \
			or not registry.has(name):
		_refuse(UNKNOWN_VIEW)
		return
	var instance: Node = registry[name].instantiate()
	if not instance is ViewPanel:
		instance.free()
		_refuse(UNKNOWN_VIEW)
		return
	var candidate: ViewPanel = instance
	if not candidate.conforms(view):
		candidate.free()
		_refuse(INVALID_VIEW)
		return
	clear()
	panel = candidate
	_fill(panel)
	panel.display(view, texts)


## Replaces what the area shows with the radar panel, waiting for its first image.
func show_radar() -> RadarPanel:
	clear()
	radar = registry["radar"].instantiate()
	radar.texts = texts
	_fill(radar)
	return radar


## Replaces what the area shows with the message of the refusal `id`, its parameters in
## `params` (a failed view agent, for instance).
func refuse(id: String, params: Dictionary = {}) -> void:
	_refuse(id, params)


func _refuse(id: String, params: Dictionary = {}) -> void:
	show_text(texts.text(id, params))
	refusal = id


func show_text(value: String) -> void:
	clear()
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.text = value
	_fill(label)


func _fill(child: Control) -> void:
	add_child(child)
	child.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


func clear() -> void:
	panel = null
	radar = null
	refusal = ""
	for child in get_children():
		remove_child(child)
		child.queue_free()
