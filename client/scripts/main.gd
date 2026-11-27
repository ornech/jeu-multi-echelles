extends Control
## The list of example views and the screen area that shows the chosen one
## (specs/noyau/client-panneaux.md, section 3.4).

const PanelHost := preload("res://scripts/panel_host.gd")
const Texts := preload("res://scripts/texts.gd")

const LIST_WIDTH := 240

## Folder of the example views, one per JSON file.
var examples := "res://examples"
var texts := Texts.new()
var list := ItemList.new()
var host := PanelHost.new()


func _ready() -> void:
	get_window().title = texts.text("window.title")
	var split := HSplitContainer.new()
	add_child(split)
	split.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	list.custom_minimum_size.x = LIST_WIDTH
	split.add_child(list)
	host.texts = texts
	host.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	split.add_child(host)
	var files := Array(DirAccess.get_files_at(examples))
	files.sort()
	for file: String in files:
		if file.ends_with(".json"):
			list.add_item(file)
	list.item_selected.connect(_show_example)


func _show_example(index: int) -> void:
	host.show_file(examples.path_join(list.get_item_text(index)))
