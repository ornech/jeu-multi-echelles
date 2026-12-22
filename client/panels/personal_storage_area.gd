extends PanelContainer
## A graphical carried-items or locker zone. The whole area accepts drops.

signal item_dropped(item_id: String, target: String)
signal equip_requested(item_id: String)
signal item_focused(item: Dictionary)

const Slot := preload("res://panels/personal_storage_slot.gd")
const CHARACTER_IMAGE := preload("res://assets/personal_storage_character.png")

var zone := "carried"
var heading := ""
var _items: Array[Dictionary] = []
var _capacity := 0
var _transfer_pending := false
var _slots: GridContainer
var _count: Label


func _ready() -> void:
	focus_mode = Control.FOCUS_ALL
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build()
	_render()


func set_items(items: Array[Dictionary], capacity: int) -> void:
	_items = items.duplicate(true)
	_capacity = capacity
	if is_node_ready():
		_render()


func set_transfer_pending(pending: bool) -> void:
	_transfer_pending = pending
	for child in _slots.get_children():
		child.set_pending(pending)


func _can_drop_data(_at_position: Vector2, data: Variant) -> bool:
	if _transfer_pending or not data is Dictionary:
		return false
	if str(data.get("id", "")).is_empty() or str(data.get("source", "")) == zone:
		return false
	return _capacity == 0 or _items.size() < _capacity


func _drop_data(_at_position: Vector2, data: Variant) -> void:
	if _can_drop_data(_at_position, data):
		item_dropped.emit(str(data.id), zone)


func _build() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	var style := StyleBoxFlat.new()
	style.bg_color = Color("1c2933")
	style.border_color = Color("59727e") if zone == "locker" else Color("477d85")
	style.set_border_width_all(2)
	style.set_corner_radius_all(10)
	style.set_content_margin_all(12)
	add_theme_stylebox_override("panel", style)
	var column := VBoxContainer.new()
	column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_theme_constant_override("separation", 10)
	add_child(column)
	var heading_row := HBoxContainer.new()
	heading_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_child(heading_row)
	var emblem := Label.new()
	emblem.mouse_filter = Control.MOUSE_FILTER_IGNORE
	emblem.text = "▣" if zone == "locker" else "◉"
	emblem.add_theme_font_size_override("font_size", 26)
	emblem.add_theme_color_override("font_color", Color("8fd4cc") if zone == "carried" \
			else Color("e4bb6a"))
	heading_row.add_child(emblem)
	var title_column := VBoxContainer.new()
	title_column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	title_column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	heading_row.add_child(title_column)
	var title := Label.new()
	title.mouse_filter = Control.MOUSE_FILTER_IGNORE
	title.text = heading
	title.add_theme_font_size_override("font_size", 21)
	title_column.add_child(title)
	_count = Label.new()
	_count.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_count.add_theme_color_override("font_color", Color("b8c5ca"))
	title_column.add_child(_count)
	var cabinet := PanelContainer.new()
	cabinet.mouse_filter = Control.MOUSE_FILTER_IGNORE
	cabinet.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cabinet.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var cabinet_style := StyleBoxFlat.new()
	cabinet_style.bg_color = Color("111b21")
	cabinet_style.border_color = Color("8d7651") if zone == "locker" else Color("42626b")
	cabinet_style.set_border_width_all(2)
	cabinet_style.set_corner_radius_all(6)
	cabinet_style.set_content_margin_all(8)
	cabinet.add_theme_stylebox_override("panel", cabinet_style)
	column.add_child(cabinet)
	var contents := HBoxContainer.new()
	contents.mouse_filter = Control.MOUSE_FILTER_IGNORE
	contents.add_theme_constant_override("separation", 8)
	cabinet.add_child(contents)
	if zone == "carried":
		var figure := TextureRect.new()
		figure.texture = CHARACTER_IMAGE
		figure.custom_minimum_size = Vector2(106, 160)
		figure.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		figure.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		figure.mouse_filter = Control.MOUSE_FILTER_IGNORE
		contents.add_child(figure)
	_slots = GridContainer.new()
	_slots.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_slots.columns = 2
	_slots.add_theme_constant_override("h_separation", 8)
	_slots.add_theme_constant_override("v_separation", 8)
	contents.add_child(_slots)


func _render() -> void:
	if not is_instance_valid(_slots):
		return
	for child in _slots.get_children():
		_slots.remove_child(child)
		child.queue_free()
	var stored := "rangés" if zone == "locker" else "portés"
	_count.text = "%d / %d %s" % [_items.size(), _capacity, stored] if _capacity > 0 \
			else "%d objet(s) %s" % [_items.size(), stored]
	# Without a declared capacity, one free slot always remains to receive a drop.
	var slot_count := maxi(_capacity, _items.size()) if _capacity > 0 \
			else maxi(_items.size() + 1, 4)
	for index in slot_count:
		var slot := Slot.new()
		slot.zone = zone
		slot.slot_number = index + 1
		if index < _items.size():
			slot.item = _items[index].duplicate(true)
		slot.transfer_pending = false
		slot.item_dropped.connect(func(item_id: String, target: String) -> void:
			item_dropped.emit(item_id, target))
		slot.equip_requested.connect(func(item_id: String) -> void:
			equip_requested.emit(item_id))
		slot.item_focused.connect(func(item: Dictionary) -> void: item_focused.emit(item))
		_slots.add_child(slot)
