extends Control
## Lists server views or, when explicitly requested, the local examples.

const Feed := preload("res://scripts/feed.gd")
const PanelHost := preload("res://scripts/panel_host.gd")
const Texts := preload("res://scripts/texts.gd")
const PositionPanel := preload("res://panels/position_panel.gd")
const RadarFeed := preload("res://scripts/radar_feed.gd")

const LIST_WIDTH := 240
## The views the agent can fetch, and the catalogue key of each entry.
const VIEWS := ["position", "logbook", "vessel", "radar"]
const LABELS := {
	"position": "client.view.position",
	"logbook": "client.view.logbook",
	"vessel": "client.view.vessel",
	"radar": "client.view.radar",
}

## Optional folder of example views, set explicitly by tests.
var examples := ""
var texts := Texts.new()
var feed := Feed.new()
var radar_feed := RadarFeed.new()
var list := ItemList.new()
var sidebar := VBoxContainer.new()
var host := PanelHost.new()
var connection_fields: Dictionary[String, LineEdit] = {}
var connection_config_path := "res://connection.local.cfg"
var connect_button: Button
var layout := HSplitContainer.new()
var connection_background: Control
## The arguments after `--`; a test sets them before adding the node.
var arguments := PackedStringArray()


func _ready() -> void:
	get_window().title = texts.text("window.title")
	add_child(layout)
	add_child(radar_feed)
	radar_feed.image.connect(_radar_image)
	radar_feed.ended.connect(_radar_ended)
	layout.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	list.custom_minimum_size.x = LIST_WIDTH
	layout.add_child(sidebar)
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	sidebar.add_child(list)
	host.texts = texts
	host.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	layout.add_child(host)
	if arguments.is_empty():
		arguments = OS.get_cmdline_user_args()
	start()


## Fills the list and the area for `arguments`: the view agent, or the example files.
func start() -> void:
	feed.configure(arguments)
	if feed.enabled:
		_show_view_list()
		if not feed.configured():
			host.refuse(Feed.CONFIGURE)
		else:
			_show_connection_result(feed.request("position"))
	elif not examples.is_empty() or arguments.has("--examples"):
		if examples.is_empty():
			examples = "res://examples"
		var files := Array(DirAccess.get_files_at(examples))
		files.sort()
		for file: String in files:
			if file.ends_with(".json"):
				list.add_item(file)
		list.item_selected.connect(_show_example)
	else:
		_show_connection_form()


func _show_connection_form() -> void:
	layout.hide()
	var background := ColorRect.new()
	connection_background = background
	background.color = Color("#101924")
	add_child(background)
	background.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var scroll := ScrollContainer.new()
	background.add_child(scroll)
	scroll.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 24)
	var center := CenterContainer.new()
	center.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	center.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.add_child(center)
	var card := PanelContainer.new()
	card.custom_minimum_size.x = 472
	card.add_theme_stylebox_override("panel", _connection_style(Color("#192737"), Color("#354c60"), 24))
	center.add_child(card)
	var form := VBoxContainer.new()
	form.add_theme_constant_override("separation", 13)
	card.add_child(form)
	var title := Label.new()
	title.text = texts.text("client.connection_title")
	title.add_theme_font_size_override("font_size", 28)
	form.add_child(title)
	var guidance := Label.new()
	guidance.text = texts.text("client.connection_help")
	guidance.add_theme_color_override("font_color", Color("#b7c9da"))
	guidance.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	form.add_child(guidance)
	_connection_field(form, "server", "127.0.0.1:8443")
	_connection_field(form, "key")
	_connection_field(form, "trust")
	var options := CheckButton.new()
	options.text = texts.text("client.connection_advanced")
	form.add_child(options)
	var advanced := VBoxContainer.new()
	form.add_child(advanced)
	_connection_field(advanced, "agent",
		ProjectSettings.globalize_path("res://../target/debug/client").simplify_path())
	_load_connection_config()
	advanced.hide()
	options.toggled.connect(advanced.set_visible)
	connect_button = Button.new()
	connect_button.text = texts.text("client.connect")
	connect_button.custom_minimum_size.y = 46
	connect_button.add_theme_color_override("font_color", Color("#102b2b"))
	connect_button.add_theme_color_override("font_hover_color", Color("#102b2b"))
	connect_button.add_theme_color_override("font_pressed_color", Color("#102b2b"))
	for style: String in ["normal", "hover", "pressed"]:
		var fill := Color("#91e7d2") if style == "hover" else Color("#70d7bd")
		connect_button.add_theme_stylebox_override(style, _connection_style(fill, fill, 8))
	connect_button.pressed.connect(_connect_to_server)
	form.add_child(connect_button)
	host.reparent(form, false)
	host.custom_minimum_size.y = 54
	host.hide()


func _connection_style(fill: Color, outline: Color, margin: int) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.border_color = outline
	style.set_border_width_all(1)
	style.set_corner_radius_all(10)
	for side in [SIDE_LEFT, SIDE_TOP, SIDE_RIGHT, SIDE_BOTTOM]:
		style.set_content_margin(side, margin)
	return style


func _connection_field(parent: VBoxContainer, field: String, value := "") -> void:
	var group := VBoxContainer.new()
	group.add_theme_constant_override("separation", 5)
	parent.add_child(group)
	var label := Label.new()
	label.text = texts.text("client.connection_" + field)
	group.add_child(label)
	var row := HBoxContainer.new()
	group.add_child(row)
	var input := LineEdit.new()
	input.text = value
	input.custom_minimum_size.y = 38
	input.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	input.add_theme_stylebox_override("normal", _connection_style(Color("#111e2c"), Color("#436077"), 8))
	input.text_submitted.connect(func(_value: String) -> void: _connect_to_server())
	row.add_child(input)
	connection_fields[field] = input
	if field == "server":
		return
	input.placeholder_text = texts.text("client.connection_file")
	var browse := Button.new()
	browse.text = texts.text("client.connection_browse")
	row.add_child(browse)
	var files := FileDialog.new()
	files.title = label.text
	files.access = FileDialog.ACCESS_FILESYSTEM
	files.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	if field == "trust":
		files.add_filter("*.der", label.text)
	group.add_child(files)
	browse.pressed.connect(func() -> void: files.popup_centered_ratio(0.7))
	files.file_selected.connect(func(path: String) -> void: input.text = path)


func _connect_to_server() -> void:
	host.show()
	feed.server = connection_fields["server"].text.strip_edges()
	feed.agent = connection_fields["agent"].text.strip_edges()
	feed.key = connection_fields["key"].text.strip_edges()
	feed.trust = connection_fields["trust"].text.strip_edges()
	if feed.server.is_empty():
		host.refuse("client.connection_address_required")
		connection_fields["server"].grab_focus()
		return
	for field: String in ["key", "trust"]:
		if connection_fields[field].text.strip_edges().is_empty():
			host.refuse("client.connection_" + field + "_required")
			connection_fields[field].grab_focus()
			return
	if not FileAccess.file_exists(feed.agent):
		host.refuse("client.connection_agent_missing")
		return
	var answer := feed.request("position")
	if answer.get("type") == "view" and answer.get("view") == "position":
		var panel := PositionPanel.new()
		var valid := panel.conforms(answer)
		panel.free()
		if valid:
			_save_connection_config()
			_show_connection_result(answer)
		else:
			host.refuse(PanelHost.INVALID_VIEW)
	elif answer.get("type") == "refusal":
		host.refuse(answer.get("reason"), answer.get("params", {}))
	else:
		host.refuse(PanelHost.INVALID_VIEW)


func _show_connection_result(answer: Dictionary) -> void:
	if connection_background != null:
		connection_background.queue_free()
		connection_background = null
	if host.get_parent() != layout:
		host.reparent(layout, false)
	_show_view_list()
	layout.show()
	if answer.get("type") == "view":
		host.show_view(answer)
	else:
		host.refuse(answer.get("reason"), answer.get("params", {}))


func _show_view_list() -> void:
	if list.item_count > 0:
		return
	for view: String in VIEWS:
		list.add_item(texts.text(LABELS[view]))
	list.item_selected.connect(_show_view)


func _load_connection_config() -> void:
	var config := ConfigFile.new()
	if config.load(connection_config_path) != OK:
		return
	for field: String in connection_fields:
		var saved: Variant = config.get_value("connection", field, "")
		if saved is String and not saved.is_empty():
			connection_fields[field].text = saved


func _save_connection_config() -> void:
	var config := ConfigFile.new()
	for field: String in connection_fields:
		config.set_value("connection", field, connection_fields[field].text.strip_edges())
	var result := config.save(connection_config_path)
	if result != OK:
		push_warning("Could not save the connection configuration: %s" % error_string(result))


func _show_example(index: int) -> void:
	host.show_file(examples.path_join(list.get_item_text(index)))


func _show_view(index: int) -> void:
	if VIEWS[index] == "radar":
		_show_radar()
		return
	radar_feed.stop()
	var answer := feed.request(VIEWS[index])
	if answer.get("type") == "view":
		host.show_view(answer)
	else:
		host.refuse(answer.get("reason"), answer.get("params", {}))


## Shows the radar panel and starts the agent in following mode if none runs
## (specs/noyau/radar-mfd.md, section 3.2).
func _show_radar() -> void:
	if not feed.configured():
		host.refuse(Feed.CONFIGURE)
		return
	host.show_radar()
	if not radar_feed.running() and not radar_feed.start(feed.agent, feed.radar_arguments()):
		host.radar.end()


func _radar_image(message: Dictionary) -> void:
	if host.radar != null:
		host.radar.receive(message, Time.get_ticks_msec())


func _radar_ended() -> void:
	if host.radar != null:
		host.radar.end()
