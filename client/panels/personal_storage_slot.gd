extends Control
## One drawn item position. Occupied slots drag; empty slots accept a dragged item from the other zone.

signal item_dropped(item_id: String, target: String)
signal equip_requested(item_id: String)
## The pointer rests on or clicks this item: the panel describes it.
signal item_focused(item: Dictionary)

var zone := "carried"
var slot_number := 0
var item: Dictionary = {}
var transfer_pending := false
var _title: Label
var _equip_button: Button
var _icon: TextureRect


func _ready() -> void:
	custom_minimum_size = Vector2(106, 94)
	mouse_filter = Control.MOUSE_FILTER_STOP
	mouse_entered.connect(_focus_item)
	var texture := _sprite_texture()
	if texture != null:
		_icon = TextureRect.new()
		_icon.texture = texture
		_icon.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		_icon.offset_left = 8
		_icon.offset_top = 4
		_icon.offset_right = -8
		_icon.offset_bottom = -40
		_icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		_icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		_icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(_icon)
	_title = Label.new()
	_title.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
	_title.offset_top = -39
	_title.offset_bottom = -20
	_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_title.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_title.add_theme_font_size_override("font_size", 11)
	_title.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_title)
	if zone == "carried" and bool(item.get("equipable", false)):
		_equip_button = Button.new()
		_equip_button.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
		_equip_button.offset_top = -19
		_equip_button.offset_bottom = -2
		_equip_button.text = "Déséquiper" if bool(item.get("equipped", false)) else "Équiper"
		_equip_button.add_theme_font_size_override("font_size", 10)
		_equip_button.disabled = transfer_pending
		_equip_button.pressed.connect(func() -> void:
			equip_requested.emit("" if bool(item.get("equipped", false)) else str(item.get("id", ""))))
		add_child(_equip_button)
	_update_title()


func _update_title() -> void:
	if _title == null:
		return
	_title.text = str(item.get("designation", item.get("type", "Objet"))) \
		if not item.is_empty() else "Emplacement %d" % slot_number
	tooltip_text = str(item.get("description", ""))
	queue_redraw()


func _sprite_texture() -> Texture2D:
	var sprite := str(item.get("sprite", ""))
	if sprite.is_empty():
		return null
	return load("res://assets/personal_items/%s.png" % sprite) as Texture2D


func _focus_item() -> void:
	if not item.is_empty():
		item_focused.emit(item)


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		_focus_item()


func set_pending(pending: bool) -> void:
	transfer_pending = pending
	if is_instance_valid(_equip_button):
		_equip_button.disabled = pending


func _draw() -> void:
	var bounds := Rect2(Vector2(1, 1), size - Vector2(2, 2))
	var fill := Color("30434c") if not item.is_empty() else Color("1b282e")
	var edge := Color("73b7ad") if zone == "carried" else Color("d0a956")
	draw_style_box(_style(fill, edge, not item.is_empty()), bounds)
	if item.is_empty():
		var inset := bounds.grow(-8)
		draw_dashed_line(inset.position, Vector2(inset.end.x, inset.position.y),
			Color(edge, 0.55), 1.0, 4.0)
		draw_dashed_line(Vector2(inset.end.x, inset.position.y), inset.end,
			Color(edge, 0.55), 1.0, 4.0)
		draw_dashed_line(inset.end, Vector2(inset.position.x, inset.end.y),
			Color(edge, 0.55), 1.0, 4.0)
		draw_dashed_line(Vector2(inset.position.x, inset.end.y), inset.position,
			Color(edge, 0.55), 1.0, 4.0)


func _style(fill: Color, edge: Color, occupied: bool) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = fill
	box.border_color = edge if occupied else Color(edge, 0.65)
	box.set_border_width_all(2 if occupied else 1)
	box.set_corner_radius_all(7)
	return box


func _get_drag_data(_at_position: Vector2) -> Variant:
	if transfer_pending or item.is_empty():
		return null
	var preview := PanelContainer.new()
	preview.add_theme_stylebox_override("panel", _style(Color("30434c"), Color("d0a956"), true))
	var icon := TextureRect.new()
	icon.texture = _sprite_texture()
	icon.custom_minimum_size = Vector2(96, 72)
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	preview.add_child(icon)
	preview.custom_minimum_size = Vector2(104, 80)
	set_drag_preview(preview)
	return {"id": str(item.get("id", "")), "source": zone}


func _can_drop_data(_at_position: Vector2, data: Variant) -> bool:
	return not transfer_pending and item.is_empty() and data is Dictionary \
			and str(data.get("id", "")).length() > 0 \
			and str(data.get("source", "")) != zone


func _drop_data(_at_position: Vector2, data: Variant) -> void:
	if _can_drop_data(_at_position, data):
		item_dropped.emit(str(data.id), zone)
