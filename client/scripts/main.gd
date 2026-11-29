extends Control
## The list of the views to show and the screen area that shows the chosen one. Without
## `--agent`, the views are the example files (specs/noyau/client-panneaux.md, section 3.4);
## with it, the view agent fetches them from the server (specs/noyau/client-connexion.md,
## section 3.2).

const Feed := preload("res://scripts/feed.gd")
const PanelHost := preload("res://scripts/panel_host.gd")
const Texts := preload("res://scripts/texts.gd")

const LIST_WIDTH := 240
## The views the agent can fetch, and the catalogue key of each entry.
const VIEWS := ["position", "logbook", "vessel"]
const LABELS := {
	"position": "client.view.position",
	"logbook": "client.view.logbook",
	"vessel": "client.view.vessel",
}

## Folder of the example views, one per JSON file (without an agent).
var examples := "res://examples"
var texts := Texts.new()
var feed := Feed.new()
var list := ItemList.new()
var host := PanelHost.new()
## The arguments after `--`; a test sets them before adding the node.
var arguments := PackedStringArray()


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
	if arguments.is_empty():
		arguments = OS.get_cmdline_user_args()
	start()


## Fills the list and the area for `arguments`: the view agent, or the example files.
func start() -> void:
	feed.configure(arguments)
	if feed.enabled:
		for view: String in VIEWS:
			list.add_item(texts.text(LABELS[view]))
		list.item_selected.connect(_show_view)
		if not feed.configured():
			host.refuse(Feed.CONFIGURE)
	else:
		var files := Array(DirAccess.get_files_at(examples))
		files.sort()
		for file: String in files:
			if file.ends_with(".json"):
				list.add_item(file)
		list.item_selected.connect(_show_example)


func _show_example(index: int) -> void:
	host.show_file(examples.path_join(list.get_item_text(index)))


func _show_view(index: int) -> void:
	var answer := feed.request(VIEWS[index])
	if answer.get("type") == "view":
		host.show_view(answer)
	else:
		host.refuse(answer.get("reason"), answer.get("params", {}))
