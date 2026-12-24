extends ColorRect
## The connection screen: the server of this machine, or the one of another player, reached with the
## invitation that player's management page gives (`tools/serveur/`). It only collects the choice:
## the main scene connects, and answers with `show_notice` or by removing the form.

signal submitted

const Texts := preload("res://scripts/texts.gd")
## The certificate of the invited server, where the agent reads it.
const INVITED_CERTIFICATE := "user://invited_server.der"
## The first byte of any certificate (DER sequence).
const DER_SEQUENCE := 0x30

var config_path := ""
var fields: Dictionary[String, LineEdit] = {}
var connect_button: Button
## Why the connection failed.
var notice: Label
## True for the server of another player.
var invited := false

var _texts: Texts
var _elsewhere := CheckBox.new()
var _here := CheckBox.new()
var _help := Label.new()
var _invitation := VBoxContainer.new()


## To call once in the tree: the layout measures the screen.
func setup(texts: Texts, saved_choice_path: String) -> void:
	_texts = texts
	config_path = saved_choice_path
	color = Color("#101924")
	_build()
	_load_choice()
	_choose(invited)


## The host and port to reach; empty when the choice is incomplete.
func server() -> String:
	if invited:
		return read_invitation(fields["invitation"].text).get("server", "")
	return fields["server"].text.strip_edges()


func agent() -> String:
	return fields["agent"].text.strip_edges()


## Fills the form from the launch arguments, that name a server to reach directly.
func use_arguments(agent_path: String, address: String) -> void:
	fields["agent"].text = agent_path
	_choose(false)
	if not address.is_empty():
		fields["server"].text = address


## Writes the certificate of the invitation for the agent; its path, or nothing on failure.
func write_certificate() -> String:
	var certificate: PackedByteArray = read_invitation(fields["invitation"].text) \
			.get("certificate", PackedByteArray())
	var file := FileAccess.open(INVITED_CERTIFICATE, FileAccess.WRITE)
	if certificate.is_empty() or file == null:
		return ""
	file.store_buffer(certificate)
	file.close()
	return ProjectSettings.globalize_path(INVITED_CERTIFICATE)


func show_notice(text: String) -> void:
	notice.text = text


func save_choice() -> void:
	var config := ConfigFile.new()
	for field: String in ["server", "agent", "invitation"]:
		config.set_value("connection", field, fields[field].text.strip_edges())
	config.set_value("connection", "invited", invited)
	var result := config.save(config_path)
	if result != OK:
		push_warning("Could not save the connection configuration: %s" % error_string(result))


## The address and certificate of an invitation, `host:port#certificate`; nothing when it is not
## one. Mail and chat may have cut it in lines.
static func read_invitation(text: String) -> Dictionary:
	var joined := "".join(text.split("\n")).replace(" ", "").replace("\r", "").replace("\t", "")
	var parts := joined.split("#")
	if parts.size() != 2 or not parts[0].contains(":") or parts[0].begins_with(":") \
			or not parts[0].get_slice(":", parts[0].get_slice_count(":") - 1).is_valid_int():
		return {}
	var encoded := parts[1].replace("-", "+").replace("_", "/")
	var alphabet := RegEx.create_from_string("^[A-Za-z0-9+/]+$")
	if encoded.length() % 4 == 1 or alphabet.search(encoded) == null:
		return {}
	while encoded.length() % 4 != 0:
		encoded += "="
	var certificate := Marshalls.base64_to_raw(encoded)
	if certificate.is_empty() or certificate[0] != DER_SEQUENCE:
		return {}
	return {"server": parts[0], "certificate": certificate}


func _build() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var scroll := ScrollContainer.new()
	add_child(scroll)
	scroll.set_anchors_and_offsets_preset(
			Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 24)
	var center := CenterContainer.new()
	center.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	center.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.add_child(center)
	var card := PanelContainer.new()
	card.custom_minimum_size.x = 520
	card.add_theme_stylebox_override("panel", _style(Color("#192737"), Color("#354c60"), 24))
	center.add_child(card)
	var form := VBoxContainer.new()
	form.add_theme_constant_override("separation", 13)
	card.add_child(form)
	var title := Label.new()
	title.text = _texts.text("client.connection_title")
	title.add_theme_font_size_override("font_size", 28)
	form.add_child(title)
	form.add_child(_choice())
	_help.add_theme_color_override("font_color", Color("#b7c9da"))
	_help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	form.add_child(_help)
	_invitation.add_theme_constant_override("separation", 13)
	form.add_child(_invitation)
	_field(_invitation, "invitation")
	_field(_invitation, "key")
	fields["key"].editable = false
	fields["key"].add_theme_color_override("font_uneditable_color", Color("#e6eef5"))
	fields["key"].add_theme_stylebox_override(
			"read_only", _style(Color("#15212e"), Color("#354c60"), 8))
	var copy := Button.new()
	copy.text = _texts.text("client.connection_copy_key")
	for style: String in ["normal", "hover", "pressed"]:
		copy.add_theme_stylebox_override(style, _style(
				Color("#22364a"), Color("#70d7bd" if style == "hover" else "#436077"), 8))
	copy.pressed.connect(
			func() -> void: DisplayServer.clipboard_set(fields["key"].text))
	_invitation.add_child(copy)
	var options := CheckButton.new()
	options.text = _texts.text("client.connection_advanced")
	form.add_child(options)
	var advanced := VBoxContainer.new()
	form.add_child(advanced)
	_field(advanced, "server", "127.0.0.1:8443")
	_field(advanced, "agent",
			ProjectSettings.globalize_path("res://../target/debug/client").simplify_path())
	advanced.hide()
	options.toggled.connect(advanced.set_visible)
	connect_button = Button.new()
	connect_button.text = _texts.text("client.connect")
	connect_button.custom_minimum_size.y = 46
	for colour: String in ["font_color", "font_hover_color", "font_pressed_color"]:
		connect_button.add_theme_color_override(colour, Color("#102b2b"))
	for style: String in ["normal", "hover", "pressed"]:
		var fill := Color("#91e7d2") if style == "hover" else Color("#70d7bd")
		connect_button.add_theme_stylebox_override(style, _style(fill, fill, 8))
	connect_button.pressed.connect(submitted.emit)
	form.add_child(connect_button)
	notice = Label.new()
	notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	notice.add_theme_color_override("font_color", Color("#ffb3a0"))
	form.add_child(notice)


func _choice() -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 24)
	var group := ButtonGroup.new()
	_here.text = _texts.text("client.connection_here")
	_elsewhere.text = _texts.text("client.connection_elsewhere")
	for box: CheckBox in [_here, _elsewhere]:
		box.button_group = group
		box.add_theme_color_override("checkbox_unchecked_color", Color("#b7c9da"))
		row.add_child(box)
	_elsewhere.toggled.connect(_choose)
	return row


## Shows what the choice asks for: nothing for this machine, the invitation and the key otherwise.
func _choose(elsewhere: bool) -> void:
	invited = elsewhere
	_elsewhere.set_pressed_no_signal(elsewhere)
	_here.set_pressed_no_signal(not elsewhere)
	_invitation.visible = elsewhere
	_help.text = _texts.text(
			"client.connection_help_elsewhere" if elsewhere else "client.connection_help")
	if elsewhere and fields["key"].text.is_empty():
		fields["key"].text = _own_key()


## The public key of this machine, that the agent makes at its first use.
func _own_key() -> String:
	var output := []
	if not FileAccess.file_exists(agent()) \
			or OS.execute(agent(), ["identity"], output) != 0 or output.is_empty():
		return ""
	var json := JSON.new()
	if json.parse(str(output[0]).strip_edges()) != OK or not json.data is Dictionary:
		return ""
	return str(json.data.get("public_key", ""))


func _load_choice() -> void:
	var config := ConfigFile.new()
	if config.load(config_path) != OK:
		return
	for field: String in ["server", "agent", "invitation"]:
		var saved: Variant = config.get_value("connection", field, "")
		if saved is String and not saved.is_empty():
			fields[field].text = saved
	invited = config.get_value("connection", "invited", false) == true


func _field(parent: VBoxContainer, field: String, value := "") -> void:
	var group := VBoxContainer.new()
	group.add_theme_constant_override("separation", 5)
	parent.add_child(group)
	var label := Label.new()
	label.text = _texts.text("client.connection_" + field)
	group.add_child(label)
	var input := LineEdit.new()
	input.text = value
	input.custom_minimum_size.y = 38
	input.add_theme_stylebox_override("normal", _style(Color("#111e2c"), Color("#436077"), 8))
	input.text_submitted.connect(func(_value: String) -> void: submitted.emit())
	group.add_child(input)
	fields[field] = input


func _style(fill: Color, outline: Color, margin: int) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.border_color = outline
	style.set_border_width_all(1)
	style.set_corner_radius_all(10)
	for side in [SIDE_LEFT, SIDE_TOP, SIDE_RIGHT, SIDE_BOTTOM]:
		style.set_content_margin(side, margin)
	return style
