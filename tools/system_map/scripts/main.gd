extends Control
## Window of the system map: list and filters, view, sheet of the selected body.

const Texts := preload("res://scripts/texts.gd")
const ExportLoader := preload("res://scripts/export_loader.gd")
const MapState := preload("res://scripts/map_state.gd")
const MapCanvas := preload("res://scripts/map_canvas.gd")
const Listing := preload("res://scripts/listing.gd")
const BodySheet := preload("res://scripts/body_sheet.gd")
const Distances := preload("res://scripts/distances.gd")
const World := preload("res://scripts/world.gd")
const WorldLoader := preload("res://scripts/world_loader.gd")
const History := preload("res://scripts/history.gd")
const HistoryLoader := preload("res://scripts/history_loader.gd")
const FactFeed := preload("res://scripts/fact_feed.gd")
const Detail := preload("res://scripts/detail.gd")
const Dashboard := preload("res://scripts/dashboard.gd")
const Surfaces := preload("res://scripts/surfaces.gd")

const DEFAULT_EXPORT := "../../data/astronomy/map_export.json"
const DEFAULT_WORLD := "../../data/astronomy/map_world.json"
const DEFAULT_HISTORY := "../../data/astronomy/map_history.json"
const Calendar := preload("res://scripts/calendar.gd")
## Width of the sheet when it is not a dashboard.
const SHEET_WIDTH := 400

## Set before entering the tree to bypass the command line.
var export_path := ""
var world_path := ""
var history_path := ""
var textures_path := Surfaces.CATALOG_PATH
var texts := Texts.new()
## Null when the export is refused.
var state: MapState
var refusal_label: Label
## Empty unless the world export is refused.
var world_label: Label
## Empty unless the history file is refused.
var history_label: Label
## Null without a history.
var feed: FactFeed
var dashboard: Dashboard
var sheet_scroll: ScrollContainer
var canvas: MapCanvas
var search_edit: LineEdit
var body_list: ItemList
## Check boxes by name: the body types and the other filters.
var filters := {}
var date_edit: LineEdit
var date_error: Label
var clock_label: Label
var elapsed_label: Label
var play_button: Button
var speed_slider: HSlider
var speed_label: Label
var distance_label: Label
var mention_label: Label
## Sizes shown by the current detail tier.
var detail_label: Label
var sheet_label: Label
## Station whose vessels the list shows; the list is filled again when it changes.
var listed_station := ""


static func path_from_arguments(arguments: PackedStringArray, option := "--export",
		fallback := DEFAULT_EXPORT) -> String:
	var index := arguments.find(option)
	if index >= 0 and index + 1 < arguments.size():
		return arguments[index + 1]
	return ProjectSettings.globalize_path("res://").path_join(fallback).simplify_path()


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	get_window().title = texts.text("window.title")
	if export_path.is_empty():
		export_path = path_from_arguments(OS.get_cmdline_user_args(), "--export", DEFAULT_EXPORT)
	if world_path.is_empty():
		world_path = path_from_arguments(OS.get_cmdline_user_args(), "--world", DEFAULT_WORLD)
	if history_path.is_empty():
		history_path = path_from_arguments(
				OS.get_cmdline_user_args(), "--history", DEFAULT_HISTORY)
	var result := ExportLoader.load_file(export_path)
	if result.has("refusal"):
		refusal_label = _label(texts.text(result.refusal, result.args))
		refusal_label.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		refusal_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		refusal_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		add_child(refusal_label)
		return
	state = MapState.new(result.model)
	state.surfaces = Surfaces.new(textures_path)
	var loaded := WorldLoader.load_file(world_path, state.model)
	if loaded.has("world"):
		state.world = loaded.world
	var past := HistoryLoader.load_file(history_path)
	if past.has("history"):
		state.history = past.history
	_build()
	_show_refusal(world_label, loaded)
	_show_refusal(history_label, past)
	_fill_list()
	_refresh()


func _build() -> void:
	var columns := HBoxContainer.new()
	columns.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(columns)

	var left := VBoxContainer.new()
	left.custom_minimum_size.x = 320
	if state.history.is_empty():
		columns.add_child(left)
	else:
		var tabs := TabContainer.new()
		tabs.custom_minimum_size.x = state.settings.feed.width_px
		columns.add_child(tabs)
		tabs.add_child(left)
		feed = FactFeed.new(state, texts)
		feed.chosen.connect(_refresh)
		tabs.add_child(feed)
		tabs.set_tab_title(0, texts.text("tab.bodies"))
		tabs.set_tab_title(1, texts.text("tab.facts"))
	search_edit = LineEdit.new()
	search_edit.placeholder_text = texts.text("ui.search")
	search_edit.text_changed.connect(func(typed: String) -> void:
		state.search = typed
		_fill_list())
	left.add_child(search_edit)
	body_list = ItemList.new()
	body_list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body_list.item_clicked.connect(_on_list_clicked)
	left.add_child(body_list)
	_add_filter(left, "world", "filter.world", state.show_world,
			func(on: bool) -> void: state.show_world = on)
	for type in state.settings.type_priority:
		_add_filter(left, type, "filter.type." + type, true,
				func(on: bool) -> void: state.set_type_shown(type, on))
	_add_filter(left, "satellite_orbits", "filter.satellite_orbits", state.satellite_orbits,
			func(on: bool) -> void: state.satellite_orbits = on)
	_add_filter(left, "small_body_orbits", "filter.small_body_orbits", state.small_body_orbits,
			func(on: bool) -> void: state.small_body_orbits = on)
	_add_filter(left, "major_names", "filter.major_names", state.major_names,
			func(on: bool) -> void: state.major_names = on)
	_add_filter(left, "small_body_names", "filter.small_body_names", state.small_body_names,
			func(on: bool) -> void: state.small_body_names = on)

	var middle := VBoxContainer.new()
	middle.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	columns.add_child(middle)
	var dates := HFlowContainer.new()
	middle.add_child(dates)
	dates.add_child(_label(texts.text("ui.date"), false))
	date_edit = LineEdit.new()
	date_edit.custom_minimum_size.x = 120
	date_edit.text_submitted.connect(_on_date_submitted)
	dates.add_child(date_edit)
	clock_label = _label("", false)
	dates.add_child(clock_label)
	elapsed_label = _label("", false)
	dates.add_child(elapsed_label)
	date_error = _label("", false)
	dates.add_child(date_error)
	var playback := HBoxContainer.new()
	middle.add_child(playback)
	play_button = Button.new()
	play_button.custom_minimum_size.x = 100
	play_button.pressed.connect(func() -> void:
		state.playing = not state.playing
		_refresh())
	playback.add_child(play_button)
	playback.add_child(_label(texts.text("ui.speed"), false))
	speed_slider = HSlider.new()
	speed_slider.max_value = state.settings.playback.max_speed_exponent
	speed_slider.step = 0.01
	speed_slider.value = state.speed_exponent
	speed_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	speed_slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	speed_slider.value_changed.connect(func(exponent: float) -> void:
		state.set_speed_exponent(exponent)
		_refresh())
	playback.add_child(speed_slider)
	speed_label = _label("", false)
	speed_label.custom_minimum_size.x = 140
	playback.add_child(speed_label)
	canvas = MapCanvas.new(state, texts)
	canvas.size_flags_vertical = Control.SIZE_EXPAND_FILL
	canvas.changed.connect(_refresh)
	middle.add_child(canvas)
	world_label = _label("")
	world_label.hide()
	middle.add_child(world_label)
	history_label = _label("")
	history_label.hide()
	middle.add_child(history_label)
	distance_label = _label("")
	middle.add_child(distance_label)
	mention_label = _label("\n".join([
		texts.text("ui.mention_computed"), texts.text("ui.mention_sizes")]))
	middle.add_child(mention_label)
	detail_label = _label("")
	middle.add_child(detail_label)

	sheet_scroll = ScrollContainer.new()
	sheet_scroll.custom_minimum_size.x = SHEET_WIDTH
	sheet_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	columns.add_child(sheet_scroll)
	var sheet := VBoxContainer.new()
	sheet.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sheet_scroll.add_child(sheet)
	sheet_label = _label("")
	sheet.add_child(sheet_label)
	if not state.history.is_empty():
		dashboard = Dashboard.new(state, texts)
		dashboard.chosen.connect(_refresh)
		sheet.add_child(dashboard)


func _show_refusal(label: Label, result: Dictionary) -> void:
	if result.has("refusal"):
		label.text = texts.text(result.refusal, result.args)
		label.show()


func _label(content: String, wraps := true) -> Label:
	var label := Label.new()
	label.text = content
	if wraps:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return label


func _add_filter(parent: Container, filter_name: String, key: String, on: bool, apply: Callable) -> void:
	var box := CheckBox.new()
	box.text = texts.text(key)
	box.button_pressed = on
	box.toggled.connect(func(pressed: bool) -> void:
		apply.call(pressed)
		_fill_list()
		_refresh())
	parent.add_child(box)
	filters[filter_name] = box


func _on_list_clicked(index: int, _at: Vector2, button: int) -> void:
	if button != MOUSE_BUTTON_LEFT:
		return
	state.activate(body_list.get_item_metadata(index), Input.is_key_pressed(KEY_SHIFT))
	_refresh()


func _process(delta: float) -> void:
	if state != null and state.advance(delta):
		_refresh()


func _on_date_submitted(typed: String) -> void:
	date_error.text = "" if state.set_date_text(typed) else texts.text("ui.date_invalid")
	date_edit.release_focus()
	_refresh()


func _refresh_time() -> void:
	# A date being typed is not overwritten by the flowing time.
	if not date_edit.has_focus():
		date_edit.text = state.date_text()
	clock_label.text = Calendar.clock(state.jd)
	var minutes: int = Calendar.minutes_since(state.opening_jd, state.jd)
	var elapsed := absi(minutes)
	elapsed_label.text = texts.text("format.elapsed", {
		"sign": "-" if minutes < 0 else "+", "days": elapsed / 1440,
		"time": "%02d:%02d" % [elapsed % 1440 / 60, elapsed % 60],
	})
	play_button.text = texts.text("ui.pause" if state.playing else "ui.play")
	speed_label.text = texts.text("format.speed", {"speed": Distances.grouped(state.speed())})


func _fill_list() -> void:
	listed_station = World.open_station(state)
	body_list.clear()
	for key in World.rows(state):
		var row := body_list.add_item(World.row_text(state, texts, key))
		body_list.set_item_metadata(row, key)
	for id in Listing.rows(state, texts):
		var index := body_list.add_item(Listing.display_name(state.model, texts, id))
		body_list.set_item_metadata(index, id)
	_highlight()


func _highlight() -> void:
	body_list.deselect_all()
	for index in body_list.item_count:
		if body_list.get_item_metadata(index) == state.selected_key():
			body_list.select(index)
			body_list.ensure_current_is_visible()


func _refresh() -> void:
	state.follow()
	if World.open_station(state) != listed_station:
		_fill_list()
	_refresh_time()
	_highlight()
	var selected := Listing.display_name(state.model, texts, state.selected_id)
	var lines: Array[String] = [texts.text("distance.camera", {
		"body": state.centre_name(texts),
		"distance": Distances.text(state, texts, state.distance_au * state.model.au_km),
	})]
	if not state.measured_id.is_empty():
		lines.append(texts.text("distance.measured", {
			"from": selected,
			"to": Listing.display_name(state.model, texts, state.measured_id),
			"distance": Distances.text(state, texts,
					Distances.between(state, state.selected_id, state.measured_id)),
		}))
	distance_label.text = "\n".join(lines)
	detail_label.text = Detail.text(state, texts)
	var sheet: Array[String] = History.fact_lines(state, texts)
	var sections: Array = BodySheet.sections(state, texts) if state.selected_object.is_empty() \
			else World.sections(state, texts)
	for section in sections:
		sheet.append(texts.text(section.title).to_upper())
		for row in section.rows:
			sheet.append(texts.text("format.row", {"label": texts.text(row[0]), "value": row[1]}))
		sheet.append("")
	sheet_label.text = "\n".join(sheet)
	if feed != null:
		feed.refresh()
		dashboard.refresh()
		sheet_label.visible = not dashboard.visible
		sheet_scroll.custom_minimum_size.x = state.settings.dashboard.width_px \
				if dashboard.visible else SHEET_WIDTH
	canvas.queue_redraw()
