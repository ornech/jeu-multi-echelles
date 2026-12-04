extends Control
## The client: the connection form, then the aboard view and nothing else
## (specs/noyau/bord-du-vaisseau.md, 3.4). The other views open on the screens of the bridge
## console (3.5), one tab each.

const Feed := preload("res://scripts/feed.gd")
const FollowFeed := preload("res://scripts/follow_feed.gd")
const PanelHost := preload("res://scripts/panel_host.gd")
const Texts := preload("res://scripts/texts.gd")
const PositionPanel := preload("res://panels/position_panel.gd")
const AboardView := preload("res://deck/aboard_view.gd")

## The tabs of the console screens, in order, and the catalogue key of each.
const SCREENS := ["radar", "vessel", "logbook", "position"]
const LABELS := {
	"radar": "client.view.radar",
	"vessel": "client.view.vessel",
	"logbook": "client.view.logbook",
	"position": "client.view.position",
}

var texts := Texts.new()
var feed := Feed.new()
var follow_feed := FollowFeed.new()
var host := PanelHost.new()
var aboard: AboardView
## The screens of the console, over the aboard view.
var screens: PanelContainer
var tabs: TabBar
## The tab shown on the screens.
var screen := ""
var connection_fields: Dictionary[String, LineEdit] = {}
var connection_config_path := "res://connection.local.cfg"
var connect_button: Button
var connection_background: Control
## The line under the button: why the connection failed; `refusal` keeps its identifier.
var connection_notice: Label
var refusal := ""
## The arguments after `--`; a test sets them before adding the node.
var arguments := PackedStringArray()
var _move_thread: Thread


func _ready() -> void:
	get_window().title = texts.text("window.title")
	host.texts = texts
	add_child(follow_feed)
	follow_feed.image.connect(_radar_image)
	follow_feed.aboard.connect(_aboard_message)
	follow_feed.ended.connect(_feed_ended)
	if arguments.is_empty():
		arguments = OS.get_cmdline_user_args()
	start()


## With `--agent` among the arguments, connects at once; otherwise shows the form.
func start() -> void:
	feed.configure(arguments)
	_show_connection_form()
	if feed.enabled:
		connection_fields["agent"].text = feed.agent
		if not feed.server.is_empty():
			connection_fields["server"].text = feed.server
		_connect_to_server()


func _show_connection_form() -> void:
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
	card.add_theme_stylebox_override("panel", _style(Color("#192737"), Color("#354c60"), 24))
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
	var options := CheckButton.new()
	options.text = texts.text("client.connection_advanced")
	form.add_child(options)
	var advanced := VBoxContainer.new()
	form.add_child(advanced)
	_connection_field(advanced, "server", "127.0.0.1:8443")
	_connection_field(advanced, "agent",
		ProjectSettings.globalize_path("res://../target/debug/client").simplify_path())
	_load_connection_config()
	advanced.hide()
	options.toggled.connect(advanced.set_visible)
	connect_button = Button.new()
	connect_button.text = texts.text("client.connect")
	connect_button.custom_minimum_size.y = 46
	for colour: String in ["font_color", "font_hover_color", "font_pressed_color"]:
		connect_button.add_theme_color_override(colour, Color("#102b2b"))
	for style: String in ["normal", "hover", "pressed"]:
		var fill := Color("#91e7d2") if style == "hover" else Color("#70d7bd")
		connect_button.add_theme_stylebox_override(style, _style(fill, fill, 8))
	connect_button.pressed.connect(_connect_to_server)
	form.add_child(connect_button)
	connection_notice = Label.new()
	connection_notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	connection_notice.add_theme_color_override("font_color", Color("#ffb3a0"))
	form.add_child(connection_notice)


func _style(fill: Color, outline: Color, margin: int) -> StyleBoxFlat:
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
	var input := LineEdit.new()
	input.text = value
	input.custom_minimum_size.y = 38
	input.add_theme_stylebox_override("normal", _style(Color("#111e2c"), Color("#436077"), 8))
	input.text_submitted.connect(func(_value: String) -> void: _connect_to_server())
	group.add_child(input)
	connection_fields[field] = input


## Checks the connection with the position view, then enters the aboard view.
func _connect_to_server() -> void:
	feed.server = connection_fields["server"].text.strip_edges()
	feed.agent = connection_fields["agent"].text.strip_edges()
	if feed.server.is_empty():
		_refuse_connection("client.connection_address_required")
		return
	if not FileAccess.file_exists(feed.agent):
		_refuse_connection("client.connection_agent_missing")
		return
	var answer := feed.request("position")
	if answer.get("type") == "view" and answer.get("view") == "position":
		var panel := PositionPanel.new()
		var valid := panel.conforms(answer)
		panel.free()
		if valid:
			_save_connection_config()
			_enter_aboard()
		else:
			_refuse_connection(PanelHost.INVALID_VIEW)
	elif answer.get("type") == "refusal":
		_refuse_connection(answer.get("reason"), answer.get("params", {}))
	else:
		_refuse_connection(PanelHost.INVALID_VIEW)


func _refuse_connection(id: String, params: Dictionary = {}) -> void:
	refusal = id
	connection_notice.text = texts.text(id, params)


## After the connection, the only screen: the aboard view, fed by the agent in following mode.
func _enter_aboard() -> void:
	refusal = ""
	if connection_background != null:
		connection_background.queue_free()
		connection_background = null
	aboard = AboardView.new()
	aboard.texts = texts
	add_child(aboard)
	aboard.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	aboard.move_requested.connect(_move)
	aboard.console_used.connect(open_screens)
	_build_screens()
	if not follow_feed.start(feed.agent, feed.follow_arguments()):
		aboard.end()


func _build_screens() -> void:
	screens = PanelContainer.new()
	var style := _style(Color(0.03, 0.06, 0.08, 0.96), Color("#3f8f74"), 14)
	screens.add_theme_stylebox_override("panel", style)
	add_child(screens)
	screens.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 36)
	var column := VBoxContainer.new()
	screens.add_child(column)
	var row := HBoxContainer.new()
	column.add_child(row)
	tabs = TabBar.new()
	tabs.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for name: String in SCREENS:
		tabs.add_tab(texts.text(LABELS[name]))
	tabs.tab_clicked.connect(func(index: int) -> void: show_screen(SCREENS[index]))
	row.add_child(tabs)
	var hint := Label.new()
	hint.text = texts.text("client.aboard.close_screens")
	hint.add_theme_color_override("font_color", Color("#7f9aab"))
	row.add_child(hint)
	host.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.add_child(host)
	screens.hide()


## Opens the screens of the console on their first tab (3.5).
func open_screens() -> void:
	if screens == null:
		return
	screens.show()
	aboard.frozen = true
	show_screen(SCREENS[0] if screen.is_empty() else screen)


func close_screens() -> void:
	if screens == null or not screens.visible:
		return
	screens.hide()
	aboard.frozen = false


## Shows the view `name` on the screens of the console.
func show_screen(name: String) -> void:
	screen = name
	tabs.current_tab = SCREENS.find(name)
	if name == "radar":
		host.show_radar()
		if not follow_feed.running():
			host.radar.end()
		return
	var answer := feed.request(name)
	if answer.get("type") == "view":
		host.show_view(answer)
	else:
		host.refuse(answer.get("reason"), answer.get("params", {}))


func _unhandled_input(event: InputEvent) -> void:
	if screens == null or not screens.visible:
		return
	if event is InputEventKey and event.pressed and not event.echo \
			and (event.keycode == KEY_ESCAPE or event.physical_keycode == KEY_E):
		close_screens()
		get_viewport().set_input_as_handled()


## Asks the agent to move the character, off the main thread; the result goes to the aboard view.
func _move(room: String) -> void:
	if _move_thread != null:
		_move_thread.wait_to_finish()
	_move_thread = Thread.new()
	_move_thread.start(func() -> void: _move_done.call_deferred(feed.move(room)))


func _move_done(answer: Dictionary) -> void:
	if _move_thread != null:
		_move_thread.wait_to_finish()
		_move_thread = null
	if aboard != null:
		aboard.move_result(answer)


func _exit_tree() -> void:
	if _move_thread != null:
		_move_thread.wait_to_finish()
		_move_thread = null


func _aboard_message(message: Dictionary) -> void:
	if aboard != null:
		aboard.receive(message)


func _radar_image(message: Dictionary) -> void:
	if host.radar != null:
		host.radar.receive(message, Time.get_ticks_msec())


func _feed_ended() -> void:
	if aboard != null:
		aboard.end()
	if host.radar != null:
		host.radar.end()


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
