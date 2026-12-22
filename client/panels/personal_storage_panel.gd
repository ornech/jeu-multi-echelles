extends Control
## Personal inventory and captain's locker (`specs/noyau/cabine-privee-du-commandant.md`).
## The parent supplies item instances and receives transfer requests; this view never invents them.

signal closed
signal transfer_requested(item_id: String, target: String)
signal equip_requested(item_id: String)

const DETAIL_WIDTH := 250

var carried_items: Array[Dictionary] = []
var stored_items: Array[Dictionary] = []
## How many items each side holds, as the server says it; 0 when it sets no limit.
var _carried_capacity := 0
var _locker_capacity := 0
var _carried_area: PanelContainer
var _locker_area: PanelContainer
var _notice: Label
var _title: Label
var _instructions: Label
var _locker_shown := true
var _detail_id := ""
var _detail_icon: TextureRect
var _detail_name: Label
var _detail_text: Label


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build()
	_render()
	_apply_locker_shown()
	if is_instance_valid(_locker_area):
		_locker_area.grab_focus()


## The inventory opened by I shows only what the character carries; the locker shows both zones.
func set_locker_shown(shown: bool) -> void:
	_locker_shown = shown
	if is_node_ready():
		_apply_locker_shown()


func is_locker_shown() -> bool:
	return _locker_shown


func _apply_locker_shown() -> void:
	_locker_area.visible = _locker_shown
	_title.text = "Effets personnels" if _locker_shown else "Inventaire"
	_instructions.text = "Glissez les objets entre les zones. Équipez un vêtement porté avec son bouton." \
			if _locker_shown else "On s'équipe devant son placard, dans la cabine. [I] ferme l'inventaire."


## Replaces both lists with the authoritative item instances supplied by the caller.
func configure(carried: Array[Dictionary], stored: Array[Dictionary]) -> void:
	carried_items = carried.duplicate(true)
	stored_items = stored.duplicate(true)
	if is_instance_valid(_notice):
		_notice.text = ""
	if is_node_ready():
		_render()


func set_capacities(carried: int, locker: int) -> void:
	_carried_capacity = carried
	_locker_capacity = locker


func show_notice(message: String) -> void:
	if is_instance_valid(_notice):
		_notice.text = message


func set_transfer_pending(pending: bool) -> void:
	if is_instance_valid(_carried_area):
		_carried_area.set_transfer_pending(pending)
	if is_instance_valid(_locker_area):
		_locker_area.set_transfer_pending(pending)


func _build() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var shade := ColorRect.new()
	shade.color = Color(0.015, 0.025, 0.04, 0.78)
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(shade)
	var centre := CenterContainer.new()
	centre.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	centre.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(centre)
	var frame := PanelContainer.new()
	frame.custom_minimum_size = Vector2(760 + DETAIL_WIDTH + 18, 500)
	frame.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	frame.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	centre.add_child(frame)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 14)
	frame.add_child(column)
	var heading := HBoxContainer.new()
	column.add_child(heading)
	_title = Label.new()
	_title.add_theme_font_size_override("font_size", 26)
	_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	heading.add_child(_title)
	var close_button := Button.new()
	close_button.text = "Fermer  [Échap]"
	close_button.focus_mode = Control.FOCUS_ALL
	close_button.pressed.connect(func() -> void: closed.emit())
	heading.add_child(close_button)
	var areas := HBoxContainer.new()
	areas.size_flags_vertical = Control.SIZE_EXPAND_FILL
	areas.add_theme_constant_override("separation", 18)
	column.add_child(areas)
	areas.add_child(_new_detail())
	_carried_area = _new_area("Sur soi", "carried")
	_locker_area = _new_area("Placard", "locker")
	areas.add_child(_carried_area)
	areas.add_child(_locker_area)
	_instructions = Label.new()
	_instructions.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	column.add_child(_instructions)
	_notice = Label.new()
	_notice.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_notice.modulate = Color(1.0, 0.72, 0.42)
	column.add_child(_notice)


func _new_area(title: String, zone: String) -> PanelContainer:
	var area := PanelContainer.new()
	area.set_script(load("res://panels/personal_storage_area.gd"))
	area.zone = zone
	area.heading = title
	area.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	area.size_flags_vertical = Control.SIZE_EXPAND_FILL
	area.item_dropped.connect(_on_item_dropped)
	area.equip_requested.connect(_on_equip_requested)
	area.item_focused.connect(_show_detail)
	return area


## The left column describing the item under the pointer, with everything the view knows of it.
func _new_detail() -> PanelContainer:
	var detail := PanelContainer.new()
	detail.custom_minimum_size = Vector2(DETAIL_WIDTH, 0)
	var style := StyleBoxFlat.new()
	style.bg_color = Color("16222a")
	style.border_color = Color("3d5560")
	style.set_border_width_all(2)
	style.set_corner_radius_all(10)
	style.set_content_margin_all(12)
	detail.add_theme_stylebox_override("panel", style)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 8)
	detail.add_child(column)
	_detail_icon = TextureRect.new()
	_detail_icon.custom_minimum_size = Vector2(0, 120)
	_detail_icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_detail_icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	column.add_child(_detail_icon)
	_detail_name = Label.new()
	_detail_name.add_theme_font_size_override("font_size", 19)
	_detail_name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(_detail_name)
	_detail_text = Label.new()
	_detail_text.add_theme_font_size_override("font_size", 13)
	_detail_text.add_theme_color_override("font_color", Color("c4d0d4"))
	_detail_text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(_detail_text)
	_show_detail({})
	return detail


func _show_detail(item: Dictionary) -> void:
	_detail_id = str(item.get("id", ""))
	var sprite := str(item.get("sprite", ""))
	_detail_icon.texture = load("res://assets/personal_items/%s.png" % sprite) as Texture2D \
			if not sprite.is_empty() else null
	if item.is_empty():
		_detail_name.text = ""
		_detail_text.text = "Survolez un objet pour le décrire."
		return
	_detail_name.text = str(item.get("designation", "Objet"))
	var lines := PackedStringArray()
	var description := str(item.get("description", ""))
	if not description.is_empty():
		lines.append(description)
		lines.append("")
	lines.append("Placard" if _is_stored(_detail_id) else "Sur soi")
	var quantity := int(item.get("quantity", 1))
	if quantity > 1:
		lines.append("Quantité : %d" % quantity)
	if bool(item.get("equipped", false)):
		lines.append("Porté sur vous")
	elif bool(item.get("equipable", false)):
		lines.append("Peut se porter")
	if item.has("owned"):
		lines.append("Vous appartient" if bool(item.owned) else "Appartient à quelqu'un d'autre")
	var uses: Variant = item.get("use_lines", [])
	if not uses.is_empty():
		lines.append("")
		lines.append("Fonctions :")
		for use: Variant in uses:
			lines.append("• " + str(use))
	_detail_text.text = "\n".join(lines)


func _is_stored(item_id: String) -> bool:
	return stored_items.any(func(entry: Dictionary) -> bool: return str(entry.get("id", "")) == item_id)


## Describes again the item shown, from the latest lists, or nothing once it is gone.
func _refresh_detail() -> void:
	if _detail_id.is_empty() or not is_instance_valid(_detail_text):
		return
	for entry: Dictionary in carried_items + stored_items:
		if str(entry.get("id", "")) == _detail_id:
			_show_detail(entry)
			return
	_show_detail({})


func _render() -> void:
	if not is_instance_valid(_carried_area) or not is_instance_valid(_locker_area):
		return
	_carried_area.set_items(carried_items, _carried_capacity)
	_locker_area.set_items(stored_items, _locker_capacity)
	_refresh_detail()


## The kernel equips only at the locker: away from it, the inventory says where to go.
func _on_equip_requested(item_id: String) -> void:
	if not _locker_shown:
		show_notice("On s'équipe devant son placard, dans la cabine.")
		return
	equip_requested.emit(item_id)


func _on_item_dropped(item_id: String, target: String) -> void:
	_notice.text = ""
	transfer_requested.emit(item_id, target)


func _unhandled_key_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo \
			and (event.keycode == KEY_ESCAPE or (event.keycode == KEY_I and not _locker_shown)):
		closed.emit()
		get_viewport().set_input_as_handled()
