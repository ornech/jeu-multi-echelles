extends VBoxContainer
## The dashboard of the selected station or vessel: draws the tiles of board.gd.

## Another object was selected: the map must be drawn again.
signal chosen

const Board := preload("res://scripts/board.gd")
const History := preload("res://scripts/history.gd")

var state: RefCounted
var texts: RefCounted
## One entry by tile shown: {"key", "panel", "title": Label, "measures": [{"name",
## "value", "delta", "low", "high": Label, "area": Control, "curve"}], "rows":
## [{"label": Label, "bar": ProgressBar or null}], "buttons": [Button], "actions":
## what each button does (Board)}.
var shown: Array = []
var _layout := ""


func _init(map_state: RefCounted, map_texts: RefCounted) -> void:
	state = map_state
	texts = map_texts
	size_flags_horizontal = Control.SIZE_EXPAND_FILL


## The tile of a key, empty if it is not shown.
func tile(key: String) -> Dictionary:
	for each in shown:
		if each.key == key:
			return each
	return {}


## Draws the tiles of the displayed date; the nodes are kept while the same parts
## are shown.
func refresh() -> void:
	var tiles := Board.tiles(state, texts)
	visible = not tiles.is_empty()
	var layout := str(tiles.map(func(each: Dictionary) -> Array: return [
		state.selected_object, each.key, each.measures.size(),
		each.rows.map(func(row: Dictionary) -> bool: return row.fill >= 0.0),
		each.buttons.map(func(button: Dictionary) -> String: return button.key + button.text),
	]))
	if layout != _layout:
		_layout = layout
		_build(tiles)
	for index in tiles.size():
		_write(shown[index], tiles[index])


func _build(tiles: Array) -> void:
	for child in get_children():
		remove_child(child)
		child.queue_free()
	shown.clear()
	var settings: Dictionary = state.settings.dashboard
	for each in tiles:
		var panel := PanelContainer.new()
		var style := StyleBoxFlat.new()
		style.bg_color = Color(settings.tile_color)
		style.set_corner_radius_all(settings.corner_px)
		style.set_content_margin_all(settings.margin_px)
		panel.add_theme_stylebox_override("panel", style)
		add_child(panel)
		var column := VBoxContainer.new()
		panel.add_child(column)
		var title := _label(column, settings.title_color)
		if each.key == "header":
			title.add_theme_font_size_override("font_size", settings.value_font_px)
		var node := {"key": each.key, "panel": panel, "title": title, "measures": [],
				"rows": [], "buttons": [], "actions": each.buttons}
		for measure in each.measures:
			node.measures.append(_build_measure(column))
		for row in each.rows:
			var made := {"label": _label(column), "bar": null}
			if row.fill >= 0.0:
				made.bar = _bar(column)
			node.rows.append(made)
		for index in each.buttons.size():
			var pressed := Button.new()
			pressed.pressed.connect(func() -> void: _press(node.actions[index]))
			column.add_child(pressed)
			node.buttons.append(pressed)
		shown.append(node)


func _press(action: Dictionary) -> void:
	if action.jump >= 0:
		state.jump(action.jump)
	else:
		state.activate(action.key, false)
	# The dashboard is built again once the button is done.
	chosen.emit.call_deferred()


func _build_measure(column: VBoxContainer) -> Dictionary:
	var settings: Dictionary = state.settings.dashboard
	var line := HFlowContainer.new()
	column.add_child(line)
	var made := {"name": _label(line, settings.title_color, false)}
	made.value = _label(line, "", false)
	made.value.add_theme_font_size_override("font_size", settings.value_font_px)
	made.delta = _label(line, settings.delta_color, false)
	var area := Control.new()
	area.custom_minimum_size.y = settings.curve_height_px
	area.draw.connect(func() -> void: _draw_curve(area, made.curve))
	column.add_child(area)
	made.area = area
	var bounds := HBoxContainer.new()
	column.add_child(bounds)
	made.low = _label(bounds, settings.axis_color, false)
	made.low.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	made.high = _label(bounds, settings.axis_color, false)
	for bound in [made.low, made.high]:
		bound.add_theme_font_size_override("font_size", settings.small_font_px)
	made.curve = {}
	return made


func _write(node: Dictionary, data: Dictionary) -> void:
	var settings: Dictionary = state.settings.dashboard
	node.title.text = data.title
	for index in data.measures.size():
		var made: Dictionary = node.measures[index]
		var measure: Dictionary = data.measures[index]
		for part in ["name", "value", "delta", "low", "high"]:
			made[part].text = measure[part]
		made.curve = measure.curve
		made.area.queue_redraw()
	for index in data.rows.size():
		var made: Dictionary = node.rows[index]
		var row: Dictionary = data.rows[index]
		made.label.text = row.text
		if row.alert:
			made.label.add_theme_color_override("font_color", Color(settings.alert_color))
		else:
			made.label.remove_theme_color_override("font_color")
		if made.bar != null:
			made.bar.value = row.fill
	node.actions = data.buttons
	for index in data.buttons.size():
		var button: Dictionary = data.buttons[index]
		node.buttons[index].text = button.text
		node.buttons[index].disabled = button.key.is_empty() and button.jump < 0


func _draw_curve(area: Control, curve: Dictionary) -> void:
	var settings: Dictionary = state.settings.dashboard
	var size := area.size
	area.draw_rect(Rect2(Vector2.ZERO, size), Color(settings.axis_color), false)
	var points := History.shape(curve, state.history.end_ms, size)
	if points.size() > 1:
		area.draw_polyline(points, Color(settings.line_color), settings.line_width_px)
	var across := History.mark(History.time_of(state, state.jd), state.history.end_ms, size.x)
	if across >= 0.0:
		area.draw_line(Vector2(across, 0), Vector2(across, size.y), Color(settings.mark_color))


func _label(parent: Container, color := "", wraps := true) -> Label:
	var label := Label.new()
	if wraps:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	if not color.is_empty():
		label.add_theme_color_override("font_color", Color(color))
	parent.add_child(label)
	return label


func _bar(parent: Container) -> ProgressBar:
	var settings: Dictionary = state.settings.dashboard
	var bar := ProgressBar.new()
	bar.max_value = 1.0
	bar.step = 0.0
	bar.show_percentage = false
	bar.custom_minimum_size.y = settings.bar_height_px
	for part in [["background", settings.bar_background_color], ["fill", settings.bar_color]]:
		var style := StyleBoxFlat.new()
		style.bg_color = Color(part[1])
		bar.add_theme_stylebox_override(part[0], style)
	parent.add_child(bar)
	return bar
