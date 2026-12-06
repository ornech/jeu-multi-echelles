extends Control
## Cargo interaction opened from an installed container (interaction-cargo-a-bord.md, section 6).

signal closed
signal action_requested(kind: String, container: int, good: int, quantity: int, executor: int)

var texts: RefCounted
var containers: Array = []
var market: Array = []
var crew: Array = []
var selected := 0
var quantity := 1
var _title := Label.new()
var _state := Label.new()
var _container := OptionButton.new()
var _good := OptionButton.new()
var _quantity := SpinBox.new()
var _executor := OptionButton.new()
var _notice := Label.new()


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	z_index = 20
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var shade := ColorRect.new()
	shade.color = Color(0.02, 0.04, 0.07, 0.94)
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(shade)
	var panel := VBoxContainer.new()
	panel.position = Vector2(48, 40)
	panel.size = Vector2(520, 360)
	panel.add_theme_constant_override("separation", 12)
	add_child(panel)
	_title.add_theme_font_size_override("font_size", 24)
	panel.add_child(_title)
	_container.tooltip_text = texts.text("client.cargo.container")
	_container.item_selected.connect(func(index: int) -> void:
			selected = index
			_refresh())
	panel.add_child(_container)
	_state.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	panel.add_child(_state)
	_good.tooltip_text = texts.text("client.cargo.good")
	panel.add_child(_good)
	_quantity.min_value = 1
	_quantity.step = 1
	_quantity.value_changed.connect(func(value: float) -> void: quantity = roundi(value))
	panel.add_child(_quantity)
	_executor.tooltip_text = texts.text("client.cargo.executor")
	panel.add_child(_executor)
	var actions := HBoxContainer.new()
	var load := Button.new()
	load.text = texts.text("client.cargo.load")
	load.pressed.connect(_load)
	actions.add_child(load)
	var unload := Button.new()
	unload.text = texts.text("client.cargo.unload")
	unload.pressed.connect(_unload)
	actions.add_child(unload)
	var close := Button.new()
	close.text = texts.text("client.cargo.close")
	close.pressed.connect(closed.emit)
	actions.add_child(close)
	panel.add_child(actions)
	_notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_notice.add_theme_color_override("font_color", Color("#ffb3a0"))
	panel.add_child(_notice)
	hide()


func open(state: Array, lines: Array, members: Array, index: int) -> void:
	containers = state
	market = lines
	crew = members
	selected = clampi(index, 0, maxi(state.size() - 1, 0))
	_notice.text = ""
	_container.clear()
	for number in state.size():
		_container.add_item(texts.text("client.cargo.container_number", {"number": number + 1}), number)
	_container.select(selected)
	_good.clear()
	for line: Dictionary in market:
		_good.add_item(str(line.get("good", 0)), int(line.get("good", 0)))
	_executor.clear()
	_executor.add_item(texts.text("client.cargo.direct"), 0)
	for member: Dictionary in crew:
		_executor.add_item(str(member.get("name", "")), int(member.get("handle", 0)))
	_refresh()
	show()


func result(answer: Dictionary) -> void:
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		_notice.text = texts.text("client.cargo.accepted")
	else:
		_notice.text = texts.text(str(answer.get("reason", "client.feed_failed")), answer.get("params", {}))


func _refresh() -> void:
	var container: Dictionary = containers[selected] if selected < containers.size() else {}
	_title.text = texts.text("client.cargo.title", {"number": selected + 1})
	_state.text = texts.text("client.cargo.state", {
		"quantity": container.get("quantity_kg", 0),
		"capacity": container.get("capacity_kg", 0),
		"good": container.get("good", texts.text("client.cargo.empty")),
	})
	var current := int(container.get("quantity_kg", 0))
	_quantity.max_value = maxi(current, int(container.get("capacity_kg", 1)))
	_quantity.value = clampi(quantity, 1, maxi(int(_quantity.max_value), 1))


func _executor_id() -> int:
	return int(_executor.get_selected_id())


func _load() -> void:
	if selected >= containers.size() or market.is_empty():
		_notice.text = texts.text("client.cargo.no_market")
		return
	action_requested.emit("load", int(containers[selected].get("id", 0)),
			int(_good.get_selected_id()), roundi(_quantity.value), _executor_id())


func _unload() -> void:
	if selected >= containers.size() or int(containers[selected].get("quantity_kg", 0)) <= 0:
		_notice.text = texts.text("client.cargo.empty")
		return
	action_requested.emit("unload", int(containers[selected].get("id", 0)), 0,
			roundi(_quantity.value), _executor_id())
