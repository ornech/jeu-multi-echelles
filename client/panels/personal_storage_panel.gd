extends Control
## Personal inventory and captain's locker (`specs/noyau/cabine-privee-du-commandant.md`).
## The parent supplies item instances and receives transfer requests; this view never invents them.

signal closed
signal transfer_requested(item_id: String, target: String)
signal equip_requested(item_id: String)

const CAPACITY := 8

var carried_items: Array[Dictionary] = []
var stored_items: Array[Dictionary] = []
var _carried_area: PanelContainer
var _locker_area: PanelContainer
var _notice: Label


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	_build()
	_render()
	if is_instance_valid(_locker_area):
		_locker_area.grab_focus()


## Replaces both lists with the authoritative item instances supplied by the caller.
func configure(carried: Array[Dictionary], stored: Array[Dictionary]) -> void:
	carried_items = carried.duplicate(true)
	stored_items = stored.duplicate(true)
	if is_instance_valid(_notice):
		_notice.text = ""
	if is_node_ready():
		_render()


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
	frame.custom_minimum_size = Vector2(760, 500)
	frame.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	frame.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	centre.add_child(frame)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 14)
	frame.add_child(column)
	var heading := HBoxContainer.new()
	column.add_child(heading)
	var title := Label.new()
	title.text = "Effets personnels"
	title.add_theme_font_size_override("font_size", 26)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	heading.add_child(title)
	var close_button := Button.new()
	close_button.text = "Fermer  [Échap]"
	close_button.focus_mode = Control.FOCUS_ALL
	close_button.pressed.connect(func() -> void: closed.emit())
	heading.add_child(close_button)
	var areas := HBoxContainer.new()
	areas.size_flags_vertical = Control.SIZE_EXPAND_FILL
	areas.add_theme_constant_override("separation", 18)
	column.add_child(areas)
	_carried_area = _new_area("Sur soi", "carried")
	_locker_area = _new_area("Placard", "locker")
	areas.add_child(_carried_area)
	areas.add_child(_locker_area)
	var instructions := Label.new()
	instructions.text = "Glissez les objets entre les zones. Équipez un vêtement porté avec son bouton. Le placard contient au plus 8 objets."
	instructions.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	column.add_child(instructions)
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
	area.equip_requested.connect(func(item_id: String) -> void: equip_requested.emit(item_id))
	return area


func _render() -> void:
	if not is_instance_valid(_carried_area) or not is_instance_valid(_locker_area):
		return
	_carried_area.set_items(carried_items, 0)
	_locker_area.set_items(stored_items, CAPACITY)


func _on_item_dropped(item_id: String, target: String) -> void:
	_notice.text = ""
	transfer_requested.emit(item_id, target)


func _unhandled_key_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_ESCAPE:
		closed.emit()
		get_viewport().set_input_as_handled()
