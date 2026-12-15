extends Control
## Reusable port information kiosk. Its owner injects the port image and handles closing.

signal closed

const PortMap := preload("res://scripts/port_map.gd")
const PortPlan := preload("res://deck/port_plan.gd")

var texts
var layout: Dictionary = {}
var vessels: Array = []
var current_room := ""
var own_dock := 0

var _tabs: TabContainer
var _map: Control
var _map_scroll: ScrollContainer
var _traffic_rows: VBoxContainer


func configure(source: Dictionary, ships: Array, room: String, dock: int) -> void:
	layout = source.duplicate(true)
	vessels = ships.duplicate(true)
	current_room = room
	own_dock = dock


func update_vessels(ships: Array) -> void:
	if ships == vessels:
		return
	vessels = ships.duplicate(true)
	if _traffic_rows != null:
		for child in _traffic_rows.get_children():
			child.queue_free()
		_populate_traffic(_traffic_rows)


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	var shade := ColorRect.new()
	shade.color = Color(0.02, 0.04, 0.06, 0.94)
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(shade)
	var frame := PanelContainer.new()
	frame.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	frame.offset_left = 48
	frame.offset_top = 36
	frame.offset_right = -48
	frame.offset_bottom = -36
	add_child(frame)
	var vertical := VBoxContainer.new()
	frame.add_child(vertical)
	var header := HBoxContainer.new()
	vertical.add_child(header)
	var heading := Label.new()
	heading.text = texts.text("client.port_info.title", {
		"port": str(layout.get("name", layout.get("id", "")))})
	heading.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(heading)
	var close := Button.new()
	close.text = texts.text("client.port_info.close")
	close.pressed.connect(func() -> void: closed.emit())
	header.add_child(close)
	_tabs = TabContainer.new()
	_tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	vertical.add_child(_tabs)
	_build_map()
	_build_traffic()
	_build_services()
	_tabs.current_tab = 0


func _build_map() -> void:
	_map_scroll = ScrollContainer.new()
	_map_scroll.name = texts.text("client.port_info.map")
	_map_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_tabs.add_child(_map_scroll)
	_map = PortMap.new()
	_map.configure(layout, current_room)
	_map_scroll.add_child(_map)
	var module := _room_module(current_room)
	if module >= 0:
		call_deferred("_scroll_to", module)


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
	for module: Dictionary in layout.get("modules", []):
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
	_scroll_to(module)


func _scroll_to(module: int) -> void:
	_map.focus_module(module)
	var centre: Vector2 = _map.module_centre(module)
	_map_scroll.scroll_horizontal = maxi(0, roundi(centre.x - _map_scroll.size.x * 0.5))
	_map_scroll.scroll_vertical = maxi(0, roundi(centre.y - _map_scroll.size.y * 0.5))


func _known(value: Variant) -> String:
	var shown := str(value)
	return shown if not shown.is_empty() else texts.text("client.port_info.unknown")
