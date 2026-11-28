extends VBoxContainer
## The fact feed: every fact of the history, filtered by category, by date and,
## on demand, by the selected station or vessel. A click places the map at the
## instant of the fact.

## A fact was chosen: the map must be drawn again.
signal chosen

const Calendar := preload("res://scripts/calendar.gd")
const History := preload("res://scripts/history.gd")

## Bounds of an empty date field.
const EARLIEST := -9223372036854775807
const LATEST := 9223372036854775807

var state: RefCounted
var texts: RefCounted
## Check box of each category.
var categories := {}
var check_all: Button
var uncheck_all: Button
var from_edit: LineEdit
var to_edit: LineEdit
var date_error: Label
## Keeps to the facts of the selected station or vessel.
var chosen_box: CheckBox
var list: ItemList
## Index in the history of the fact of each row.
var rows := PackedInt32Array()
## Row of the last fact at the displayed date or before; -1 without one.
var marked := -1
var _times := PackedInt64Array()
var _hidden := {}
var _from := EARLIEST
var _to := LATEST
## Key of the object the list keeps to; empty when it keeps to none.
var _kept := ""


func _init(map_state: RefCounted, map_texts: RefCounted) -> void:
	state = map_state
	texts = map_texts
	var buttons := HBoxContainer.new()
	add_child(buttons)
	check_all = _button(buttons, "ui.check_all", true)
	uncheck_all = _button(buttons, "ui.uncheck_all", false)
	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size.y = state.settings.feed.categories_height_px
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	add_child(scroll)
	var boxes := HFlowContainer.new()
	boxes.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(boxes)
	for category in state.history.fact_categories:
		var box := CheckBox.new()
		box.text = History.label(texts, "fact_category." + category, category)
		box.button_pressed = true
		box.toggled.connect(func(shown: bool) -> void:
			if shown:
				_hidden.erase(category)
			else:
				_hidden[category] = true
			fill())
		boxes.add_child(box)
		categories[category] = box
	var dates := HBoxContainer.new()
	add_child(dates)
	from_edit = _date_field(dates, "ui.from")
	to_edit = _date_field(dates, "ui.to")
	date_error = Label.new()
	add_child(date_error)
	chosen_box = CheckBox.new()
	chosen_box.text = texts.text("ui.chosen_only")
	chosen_box.toggled.connect(func(kept: bool) -> void:
		state.chosen_only = kept
		refresh())
	add_child(chosen_box)
	list = ItemList.new()
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	list.item_clicked.connect(_on_clicked)
	add_child(list)
	fill()


func fill() -> void:
	_kept = _wanted()
	rows = History.filtered(state.history, _hidden, _from, _to,
			{} if _kept.is_empty() else History.subject(state))
	list.clear()
	_times.clear()
	marked = -1
	for index in rows:
		var row := list.add_item(History.fact_row(state, texts, index))
		_times.append(state.history.facts[index].t_ms)
		if index == state.selected_fact:
			list.select(row)
	refresh()


func _wanted() -> String:
	var keeps: bool = state.chosen_only and not History.subject(state).is_empty()
	return state.selected_object if keeps else ""


## Follows the selection, then marks the last fact at the displayed date or before.
func refresh() -> void:
	chosen_box.disabled = History.subject(state).is_empty()
	if _wanted() != _kept:
		fill()
		return
	var row := History.last_at(_times, History.time_of(state, state.jd))
	if state.selected_fact < 0:
		list.deselect_all()
	if row == marked:
		return
	if marked >= 0:
		list.set_item_custom_bg_color(marked, Color(0, 0, 0, 0))
	marked = row
	if marked >= 0:
		list.set_item_custom_bg_color(marked, Color(state.settings.feed.mark_color))
		if state.playing:
			list.get_v_scroll_bar().value = list.get_item_rect(marked).position.y \
					- list.size.y / 2.0


func _on_clicked(row: int, _at: Vector2, button: int) -> void:
	if button != MOUSE_BUTTON_LEFT:
		return
	list.select(row)
	state.choose_fact(rows[row])
	chosen.emit()


func _button(parent: Container, key: String, shown: bool) -> Button:
	var button := Button.new()
	button.text = texts.text(key)
	button.pressed.connect(func() -> void:
		for box in categories.values():
			box.set_pressed_no_signal(shown)
		_hidden.clear()
		if not shown:
			for category in categories:
				_hidden[category] = true
		fill())
	parent.add_child(button)
	return button


func _date_field(parent: Container, key: String) -> LineEdit:
	var name_label := Label.new()
	name_label.text = texts.text(key)
	parent.add_child(name_label)
	var edit := LineEdit.new()
	edit.custom_minimum_size.x = 120
	edit.placeholder_text = texts.text("ui.date_format")
	edit.text_submitted.connect(func(_typed: String) -> void: _apply_dates())
	parent.add_child(edit)
	return edit


## Both days are included; an empty field sets no bound; an invalid one leaves
## the filter as it was.
func _apply_dates() -> void:
	var bounds: Array[int] = [EARLIEST, LATEST]
	var fields: Array[LineEdit] = [from_edit, to_edit]
	for side in 2:
		var typed := fields[side].text.strip_edges()
		if typed.is_empty():
			continue
		var date := Calendar.parse(typed)
		if date.is_empty():
			date_error.text = texts.text("ui.date_invalid")
			return
		var start := History.time_of(state, Calendar.to_jd(date))
		bounds[side] = start if side == 0 else start + History.DAY_MS - 1
	date_error.text = ""
	_from = bounds[0]
	_to = bounds[1]
	fill()
