extends Control
## Information terminal. Its owner injects the port image and handles closing.

signal closed

const PortMap := preload("res://scripts/port_map.gd")
const PortPlan := preload("res://deck/port_plan.gd")

var texts
var layout: Dictionary = {}
var vessels: Array = []
var current_room := ""
var own_dock := 0
var player_position := Vector2.INF

var _tabs: TabContainer
var _map: Control
var _map_body: BoxContainer
var _detail_panel: PanelContainer
var _detail_title: Label
var _detail_meta: Label
var _detail_services: Label
var _detail_route: Label
var _zoom_label: Label
var _position_label: Label
var _port_name: Label
var _traffic_rows: VBoxContainer


func configure(source: Dictionary, ships: Array, room: String, dock: int, point := Vector2.INF) -> void:
	layout = source.duplicate(true)
	vessels = ships.duplicate(true)
	current_room = room
	own_dock = dock
	player_position = point


func update_vessels(ships: Array) -> void:
	if ships == vessels:
		return
	vessels = ships.duplicate(true)
	if _traffic_rows != null:
		for child in _traffic_rows.get_children():
			child.queue_free()
		_populate_traffic(_traffic_rows)


func update_player(room: String, point := Vector2.INF) -> void:
	current_room = room
	player_position = point
	if _map != null:
		_map.update_player(room, point)
		_position_label.text = texts.text("client.port_info.position_line", {
			"location": _map.module_label(_room_module(room)), "place": _place_name()})
		if _map.selected_module >= 0:
			_describe_module(_map.selected_module)


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	theme = _terminal_theme()
	var shade := ColorRect.new()
	shade.color = Color(0.01, 0.025, 0.04, 0.96)
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(shade)
	var frame := PanelContainer.new()
	frame.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	frame.offset_left = 24
	frame.offset_top = 20
	frame.offset_right = -24
	frame.offset_bottom = -20
	add_child(frame)
	var vertical := VBoxContainer.new()
	vertical.add_theme_constant_override("separation", 10)
	frame.add_child(vertical)
	var header := HBoxContainer.new()
	vertical.add_child(header)
	var titles := VBoxContainer.new()
	titles.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(titles)
	var heading := Label.new()
	heading.text = texts.text("client.port_info.title")
	heading.add_theme_font_size_override("font_size", 13)
	heading.add_theme_color_override("font_color", Color("8aabba"))
	titles.add_child(heading)
	_port_name = Label.new()
	_port_name.text = _place_name()
	_port_name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_port_name.add_theme_font_size_override("font_size", 25)
	titles.add_child(_port_name)
	var close := _button("client.port_info.close", func() -> void: closed.emit())
	header.add_child(close)
	_tabs = TabContainer.new()
	_tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	vertical.add_child(_tabs)
	_build_map()
	_build_traffic()
	_build_services()
	_tabs.current_tab = 0
	resized.connect(_responsive)
	call_deferred("_responsive")
	update_player(current_room, player_position)
	close.grab_focus()


func _place_name() -> String:
	return str(layout.get("name", layout.get("id", "")))


func _button(key: String, action: Callable) -> Button:
	var button := Button.new()
	button.text = texts.text(key)
	button.custom_minimum_size = Vector2(36, 34)
	button.pressed.connect(action)
	return button


func _build_map() -> void:
	var page := VBoxContainer.new()
	page.name = texts.text("client.port_info.map")
	page.add_theme_constant_override("separation", 6)
	_tabs.add_child(page)
	var toolbar := HBoxContainer.new()
	toolbar.add_theme_constant_override("separation", 8)
	page.add_child(toolbar)
	toolbar.add_child(_button("client.port_info.zoom_out", func() -> void:
		_map.zoom_at(1.0 / _map.zoom_step, _map.size * 0.5)))
	_zoom_label = Label.new()
	_zoom_label.custom_minimum_size.x = 62
	_zoom_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	toolbar.add_child(_zoom_label)
	toolbar.add_child(_button("client.port_info.zoom_in", func() -> void:
		_map.zoom_at(_map.zoom_step, _map.size * 0.5)))
	toolbar.add_child(_button("client.port_info.fit", func() -> void: _map.fit_all()))
	toolbar.add_child(_button("client.port_info.my_position", func() -> void: _map.centre_player()))
	_map_body = BoxContainer.new()
	_map_body.add_theme_constant_override("separation", 12)
	_map_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	page.add_child(_map_body)
	_map = PortMap.new()
	_map.texts = texts
	_map.custom_minimum_size = Vector2(160, 180)
	_map.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_map.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_map.module_selected.connect(_describe_module)
	_map.zoom_changed.connect(func(ratio: float) -> void:
		_zoom_label.text = "%d %%" % roundi(ratio * 100))
	_map.configure(layout, current_room, player_position)
	_map_body.add_child(_map)
	_build_details()
	_position_label = Label.new()
	_position_label.add_theme_color_override("font_color", Color("69d6e5"))
	page.add_child(_position_label)
	var legend := RichTextLabel.new()
	legend.bbcode_enabled = true
	legend.fit_content = true
	legend.mouse_filter = Control.MOUSE_FILTER_IGNORE
	legend.text = texts.text("client.port_info.legend")
	page.add_child(legend)
	var help := Label.new()
	help.text = texts.text("client.port_info.map_help")
	help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	help.add_theme_font_size_override("font_size", 12)
	help.add_theme_color_override("font_color", Color("8aabba"))
	page.add_child(help)


func _build_details() -> void:
	_detail_panel = PanelContainer.new()
	_detail_panel.custom_minimum_size.x = 230
	_map_body.add_child(_detail_panel)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_detail_panel.add_child(scroll)
	var column := VBoxContainer.new()
	column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	column.add_theme_constant_override("separation", 12)
	scroll.add_child(column)
	var title := Label.new()
	title.text = texts.text("client.port_info.selected_place")
	title.add_theme_font_size_override("font_size", 12)
	title.add_theme_color_override("font_color", Color("8aabba"))
	column.add_child(title)
	_detail_title = Label.new()
	_detail_title.text = texts.text("client.port_info.select_help")
	_detail_title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_detail_title.add_theme_font_size_override("font_size", 20)
	column.add_child(_detail_title)
	_detail_meta = Label.new()
	_detail_meta.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(_detail_meta)
	column.add_child(HSeparator.new())
	_detail_services = Label.new()
	_detail_services.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(_detail_services)
	_detail_route = Label.new()
	_detail_route.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_detail_route.add_theme_color_override("font_color", Color("f6c575"))
	column.add_child(_detail_route)


func _describe_module(id: int) -> void:
	_detail_title.text = _map.module_label(id)
	_detail_meta.text = texts.text("client.port_info.sector", {"number": id})
	var services: Array[String] = []
	if id == PortPlan.public_hall(layout):
		for service: String in layout.get("hall_services", []):
			services.append(service.capitalize())
		for service: String in layout.get("hall_places", []):
			services.append(service.capitalize())
	for module: Dictionary in layout.get("modules", []):
		if int(module.get("id", -1)) == id:
			for service: String in module.get("places", []):
				services.append(service.capitalize())
			if str(module.get("role", "")) in ["service", "authority"]:
				services.append(str(module.get("function", "")).capitalize())
	_detail_services.text = texts.text("client.port_info.available_here", {
		"services": "\n".join(services)}) if not services.is_empty() else ""
	if id == _room_module(current_room):
		_detail_route.text = texts.text("client.port_info.current_place")
	else:
		_detail_route.text = texts.text("client.port_info.route_steps", {"count": maxi(0, _map.route.size() - 1)}) \
			if not _map.route.is_empty() else texts.text("client.port_info.no_route")


func _responsive() -> void:
	if _map_body == null:
		return
	var stacked := size.x < 900
	_map_body.vertical = stacked
	_detail_panel.custom_minimum_size = Vector2(0, 90) if stacked else Vector2(230, 0)


func _terminal_theme() -> Theme:
	var result := Theme.new()
	result.default_font_size = 15
	result.set_color("font_color", "Label", Color("d5e5ee"))
	var panel := _box(Color("102430"), Color("294957"), 12)
	result.set_stylebox("panel", "PanelContainer", panel)
	result.set_stylebox("panel", "TabContainer", _box(Color("0b1c28"), Color("294957"), 10))
	for state: String in ["normal", "hover", "pressed", "focus", "disabled"]:
		var fill := Color("1b3544") if state == "normal" else Color("284b5d")
		result.set_stylebox(state, "Button", _box(fill, Color("69d6e5") if state == "focus" else Color("35596a"), 7))
	result.set_stylebox("tab_selected", "TabContainer", _box(Color("245166"), Color("69d6e5"), 10))
	result.set_stylebox("tab_unselected", "TabContainer", _box(Color("152f40"), Color("294957"), 10))
	return result


func _box(fill: Color, edge: Color, padding: float) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = fill
	box.border_color = edge
	box.set_border_width_all(1)
	box.set_corner_radius_all(4)
	box.content_margin_left = padding
	box.content_margin_right = padding
	box.content_margin_top = padding
	box.content_margin_bottom = padding
	return box


func _build_traffic() -> void:
	var scroll := ScrollContainer.new()
	scroll.name = texts.text("client.port_info.traffic")
	_tabs.add_child(scroll)
	var rows := VBoxContainer.new()
	rows.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(rows)
	_traffic_rows = rows
	_populate_traffic(rows)


func _populate_traffic(rows: VBoxContainer) -> void:
	var head := Label.new()
	head.text = texts.text("client.port_info.traffic_header")
	rows.add_child(head)
	var sorted := vessels.duplicate(true)
	sorted.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a.get("dock", 0)) < int(b.get("dock", 0)))
	for ship: Dictionary in sorted:
		var dock := int(ship.get("dock", 0))
		var item := Button.new()
		item.alignment = HORIZONTAL_ALIGNMENT_LEFT
		item.text = texts.text("client.port_info.traffic_line", {
			"dock": dock,
			"registration": _known(ship.get("registration", "")),
			"origin": _known(ship.get("origin", "")),
			"destination": _known(ship.get("destination", "")),
			"arrival": _known(ship.get("arrival_time", "")),
			"departure": _known(ship.get("departure_time", "")),
		})
		item.pressed.connect(_show_dock.bind(dock))
		rows.add_child(item)
	if sorted.is_empty():
		var empty := Label.new()
		empty.text = texts.text("client.port_info.no_ships")
		rows.add_child(empty)


func _build_services() -> void:
	var scroll := ScrollContainer.new()
	scroll.name = texts.text("client.port_info.services")
	_tabs.add_child(scroll)
	var rows := VBoxContainer.new()
	rows.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(rows)
	var listed := 0
	for service: String in layout.get("hall_services", []):
		_add_service(rows, service, PortPlan.public_hall(layout))
		listed += 1
	for service: String in layout.get("hall_places", []):
		_add_service(rows, service, PortPlan.public_hall(layout))
		listed += 1
	for module: Dictionary in layout.get("modules", []):
		for service: String in module.get("places", []):
			_add_service(rows, service, int(module.get("id", 0)))
			listed += 1
		var function_name := str(module.get("function", ""))
		if function_name.is_empty() or str(module.get("role", "")) not in ["service", "authority"]:
			continue
		_add_service(rows, function_name, int(module.get("id", 0)))
		listed += 1
	if listed == 0:
		var empty := Label.new()
		empty.text = texts.text("client.port_info.no_services")
		rows.add_child(empty)


func _add_service(rows: VBoxContainer, service: String, module: int) -> void:
	var item := Button.new()
	item.alignment = HORIZONTAL_ALIGNMENT_LEFT
	item.text = texts.text("client.port_info.service_line", {
		"service": service, "location": _module_label(module)})
	item.pressed.connect(_focus.bind(module))
	rows.add_child(item)


func _module_label(module_id: int) -> String:
	if module_id == PortPlan.public_hall(layout):
		return texts.text("client.port_info.sign_hall")
	for module: Dictionary in layout.get("modules", []):
		if int(module.get("id", -1)) == module_id:
			return texts.text("client.port_info.module_location", {
				"number": module_id, "area": str(module.get("function", ""))})
	return texts.text("client.port_info.unknown")


func _room_module(room: String) -> int:
	var parts := room.split("_")
	if parts.size() >= 3 and parts[0] == "port" and parts[1].is_valid_int():
		return int(parts[1])
	return -1


func _show_dock(dock: int) -> void:
	for module: Dictionary in layout.get("modules", []):
		if module.get("dock_number") != null and int(module.dock_number) == dock:
			_focus(int(module.get("id", -1)))
			return


func _focus(module: int) -> void:
	_tabs.current_tab = 0
	_map.focus_module(module)


func _known(value: Variant) -> String:
	var shown := str(value)
	return shown if not shown.is_empty() else texts.text("client.port_info.unknown")
