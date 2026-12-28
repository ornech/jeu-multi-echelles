extends Control
## J5.4 autonomous visualizer. It is intentionally not part of the cockpit or MFD tree.

const Bridge := preload("res://calibrator/calibrator_bridge.gd")
const State := preload("res://calibrator/calibrator_state.gd")
const Canvas := preload("res://calibrator/trajectory_canvas.gd")
const Graph := preload("res://calibrator/graph_panel.gd")
const FlightTelemetry := preload("res://calibrator/flight_telemetry.gd")
const AttitudePanel := preload("res://calibrator/attitude_panel.gd")
const CockpitReplay := preload("res://calibrator/cockpit_replay.gd")

var bridge: Node
var state: RefCounted
var canvas: Control
var cockpit: Control
var cockpit_source: Label
var view_tabs: Dictionary = {}
var graph: Control
var graphs: Array[Control] = []
var flight_telemetry: Control
var status: Label
var route_label: Label
var timeline: HSlider
var time_label: Label
var playback_elapsed_ms := 0.0
var speed: OptionButton
var from_field: OptionButton
var to_field: OptionButton
var clearance: SpinBox
var brake_distance: SpinBox
var final_distance: SpinBox
var final_speed: SpinBox
var held_thrust: SpinBox
var vessel_field: LineEdit
var vertical_clearance: LineEdit
var turn_distance: LineEdit
var profile_id: LineEdit
var view_mode: OptionButton
var graph_mode: OptionButton
var recalculate_button: Button
var reference_button: Button
var busy := false
var parameters_panel: Control
var instruments_panel: Control
var charts_panel: Control
var details: Control
var live_values: Label
var immersive := false
var instrument_mode := 1
var place_catalog: Array = []
var place_bodies := {}
var analyzed_profile: OptionButton
var catalog_request_id := -1

const COLOR_BACKGROUND := Color("071019")
const COLOR_PANEL := Color("101c27")
const COLOR_PANEL_BORDER := Color("31495b")
const COLOR_ACCENT := Color("65d6c6")
const COLOR_TEXT_MUTED := Color("9db0bd")


func _ready() -> void:
	state = State.new()
	state.view_mode = "exterior"
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_build_interface()
	bridge = Bridge.new()
	add_child(bridge)
	bridge.response_received.connect(_on_response)
	bridge.process_error.connect(_on_error)
	bridge.start(ProjectSettings.globalize_path("res://.."))
	status.text = "Chargement des lieux…"
	recalculate_button.disabled = true
	catalog_request_id = bridge.request({"op": "catalog"})
	recalculate_button.grab_focus()


func _exit_tree() -> void:
	if bridge != null:
		bridge.stop()


func _process(delta: float) -> void:
	_update_live_values()
	if state.playing and state.sample_count() > 0:
		var samples: Array = state.playback_samples()
		playback_elapsed_ms += 1000.0 * state.playback_speed * delta
		state.current_sample = _sample_at_time(samples, playback_elapsed_ms, true)
		if state.current_sample == samples.size() - 1:
			state.playing = false
		_update_timeline()
	if canvas != null:
		canvas.visible = state.view_mode != "cockpit"
		canvas.queue_redraw()
	if cockpit != null:
		cockpit.visible = state.view_mode == "cockpit"
		cockpit_source.visible = cockpit.visible
		if cockpit.visible:
			cockpit.present(state)
			cockpit_source.text = cockpit.source
	for chart: Control in graphs:
		chart.queue_redraw()


func _build_interface() -> void:
	var background := ColorRect.new()
	background.color = COLOR_BACKGROUND
	background.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	background.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(background)

	var root_margin := MarginContainer.new()
	root_margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	root_margin.add_theme_constant_override("margin_left", 12)
	root_margin.add_theme_constant_override("margin_right", 12)
	root_margin.add_theme_constant_override("margin_top", 10)
	root_margin.add_theme_constant_override("margin_bottom", 10)
	add_child(root_margin)
	var main := VBoxContainer.new()
	main.add_theme_constant_override("separation", 6)
	root_margin.add_child(main)

	var header := HBoxContainer.new()
	header.custom_minimum_size.y = 38
	main.add_child(header)
	var title_box := VBoxContainer.new()
	title_box.add_child(_heading("SILLAGE — NAVIGATION CALIBRATOR"))
	header.add_child(title_box)
	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(spacer)
	route_label = _label("COLONIE → COLONIE  / ×24")
	route_label.add_theme_color_override("font_color", COLOR_TEXT_MUTED)
	header.add_child(route_label)
	status = Label.new()
	status.text = "Connexion au noyau…"
	status.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	status.add_theme_color_override("font_color", COLOR_ACCENT)
	header.add_child(status)
	status.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	status.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	var toolbar := HBoxContainer.new()
	main.add_child(toolbar)
	for caption in ["Paramètres", "Graphiques", "Plein écran"]:
		var button := Button.new()
		button.text = caption
		button.pressed.connect(func() -> void:
			match caption:
				"Paramètres": parameters_panel.visible = not parameters_panel.visible
				"Graphiques": charts_panel.visible = not charts_panel.visible
				"Plein écran":
					immersive = not immersive
					parameters_panel.visible = not immersive
					charts_panel.visible = not immersive
		)
		toolbar.add_child(button)
	var mode := OptionButton.new()
	for caption in ["Sans instrumentation", "Pilotage", "Diagnostic complet"]:
		mode.add_item(caption)
	mode.select(1)
	mode.item_selected.connect(func(index: int) -> void:
		instrument_mode = index
		instruments_panel.visible = index > 0
		if index == 2:
			var window := AcceptDialog.new()
			window.title = "Diagnostic — trajectoire analysée"
			window.dialog_text = (details as Label).text
			add_child(window)
			window.popup_centered(Vector2i(500, 400))
			window.confirmed.connect(window.queue_free))
	toolbar.add_child(mode)

	var workspace := VSplitContainer.new()
	workspace.size_flags_vertical = Control.SIZE_EXPAND_FILL
	main.add_child(workspace)
	var upper := VBoxContainer.new()
	upper.size_flags_vertical = Control.SIZE_EXPAND_FILL
	workspace.add_child(upper)
	var content := HSplitContainer.new()
	content.size_flags_vertical = Control.SIZE_EXPAND_FILL
	content.split_offset = 0
	upper.add_child(content)
	parameters_panel = _build_parameters()
	content.add_child(parameters_panel)
	var visual_panel := PanelContainer.new()
	visual_panel.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	visual_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	visual_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var visual_column := VBoxContainer.new()
	visual_column.add_theme_constant_override("separation", 0)
	visual_panel.add_child(visual_column)
	visual_column.add_child(_build_tabs())
	var site_controls := HBoxContainer.new()
	for item in [["Quai départ", "departure"], ["Quai arrivée", "arrival"]]:
		var button := Button.new()
		button.text = item[0]
		button.tooltip_text = "Centrer la carte sur le quai et son emprise à l'échelle"
		button.pressed.connect(_focus_site.bind(str(item[1])))
		site_controls.add_child(button)
	var section := Button.new()
	section.text = "Coupe"
	section.tooltip_text = "Vue de profil du quai actuellement sélectionné"
	section.pressed.connect(func() -> void:
		_select_view("global")
		canvas.focus_site(canvas.selected_site_kind))
	site_controls.add_child(section)
	var site_note := _label("Plan au sol / coupe de trajectoire")
	site_note.add_theme_font_size_override("font_size", 11)
	site_note.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	site_note.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	site_controls.add_child(site_note)
	visual_column.add_child(site_controls)
	canvas = Canvas.new()
	canvas.clip_contents = true
	canvas.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	canvas.size_flags_vertical = Control.SIZE_EXPAND_FILL
	canvas.state = state
	visual_column.add_child(canvas)
	cockpit = CockpitReplay.new()
	cockpit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cockpit.size_flags_vertical = Control.SIZE_EXPAND_FILL
	cockpit.hide()
	visual_column.add_child(cockpit)
	cockpit_source = _label("")
	cockpit_source.hide()
	visual_column.add_child(cockpit_source)
	var center_right := HSplitContainer.new()
	center_right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	center_right.split_offset = 0
	center_right.add_child(visual_panel)
	instruments_panel = _build_indicators()
	center_right.add_child(instruments_panel)
	content.add_child(center_right)

	upper.add_child(_build_timeline())
	charts_panel = _build_graph_row()
	workspace.add_child(charts_panel)


func _build_parameters() -> Control:
	var panel := PanelContainer.new()
	panel.custom_minimum_size.x = 220
	panel.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 2)
	panel.add_child(column)
	var compact_theme := Theme.new()
	compact_theme.default_font_size = 12
	column.theme = compact_theme
	column.add_child(_section_bar("PARAMÈTRES DE VOL", "Scénario et profil appliqué"))
	vessel_field = _line(column, "Vaisseau", "Diagnostic générique")
	vessel_field.editable = false
	from_field = _place_selector(column, "Départ")
	to_field = _place_selector(column, "Destination · même corps")
	from_field.item_selected.connect(func(_index: int) -> void: _refresh_destinations())
	profile_id = _line(column, "Profil", "15-150")
	vertical_clearance = _line(column, "Dégagement vertical", "Indisponible")
	turn_distance = _line(column, "Distance avant virage", "Indisponible")
	vertical_clearance.editable = false
	turn_distance.editable = false
	clearance = _spin(column, "Contournement (%)", 15.0, 1.0, 100.0)
	brake_distance = _spin(column, "Déclenchement freinage (km)", 150.0, 0.0, 1000000.0)
	final_distance = _spin(column, "Finale (m)", 100.0, 1.0, 1000000.0)
	final_speed = _spin(column, "Vitesse terminale (m/s)", 3.8, 0.1, 100000.0)
	held_thrust = _spin(column, "Poussée (%)", 90.0, 1.0, 100.0)
	final_speed.step = 0.1
	final_speed.value = 3.8
	held_thrust.step = 10.0
	held_thrust.min_value = 10.0
	var fixed := VBoxContainer.new()
	fixed.custom_minimum_size.x = 220
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(panel)
	fixed.add_child(scroll)
	recalculate_button = Button.new()
	recalculate_button.text = "RECALCULER"
	recalculate_button.custom_minimum_size.y = 32
	recalculate_button.add_theme_color_override("font_color", COLOR_ACCENT)
	recalculate_button.pressed.connect(_recalculate)
	fixed.add_child(recalculate_button)
	reference_button = Button.new()
	reference_button.text = "Garder la référence"
	reference_button.pressed.connect(_keep_reference)
	var secondary := HBoxContainer.new()
	secondary.add_child(reference_button)
	reference_button.text = "Référence"
	reference_button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var import_button := Button.new()
	import_button.text = "Charger une capture J5.1"
	import_button.pressed.connect(_import_capture)
	secondary.add_child(import_button)
	import_button.text = "Capture"
	import_button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var reset_button := Button.new()
	reset_button.text = "Réinitialiser"
	reset_button.pressed.connect(_reset)
	secondary.add_child(reset_button)
	reset_button.text = "Reset"
	fixed.add_child(secondary)
	var note := _label("Attitude physique : indisponible\nLes captures visuelles restent consultables.")
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	note.add_theme_color_override("font_color", COLOR_TEXT_MUTED)
	column.add_child(note)
	return fixed


func _build_actions() -> Control:
	var panel := PanelContainer.new()
	panel.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	panel.add_child(row)
	var action_title := _section_bar("ACTIONS", "Recalculer sans redémarrer")
	action_title.custom_minimum_size.x = 205
	row.add_child(action_title)
	recalculate_button = Button.new()
	recalculate_button.text = "▶  RECALCULER"
	recalculate_button.focus_mode = Control.FOCUS_ALL
	recalculate_button.custom_minimum_size = Vector2(180, 38)
	recalculate_button.add_theme_color_override("font_color", COLOR_ACCENT)
	recalculate_button.pressed.connect(_recalculate)
	row.add_child(recalculate_button)
	reference_button = Button.new()
	reference_button.text = "Garder la référence"
	reference_button.custom_minimum_size.x = 155
	reference_button.pressed.connect(_keep_reference)
	row.add_child(reference_button)
	var import_button := Button.new()
	import_button.text = "Charger une capture"
	import_button.custom_minimum_size.x = 150
	import_button.pressed.connect(_import_capture)
	row.add_child(import_button)
	var reset_button := Button.new()
	reset_button.text = "Réinitialiser"
	reset_button.custom_minimum_size.x = 110
	reset_button.pressed.connect(_reset)
	row.add_child(reset_button)
	return panel


func _build_indicators() -> Control:
	var panel := PanelContainer.new()
	panel.custom_minimum_size.x = 260
	panel.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	var column := VBoxContainer.new()
	panel.add_child(column)
	column.add_child(_label("PILOTAGE · TRAJECTOIRE ANALYSÉE"))
	analyzed_profile = OptionButton.new()
	analyzed_profile.fit_to_longest_item = false
	analyzed_profile.item_selected.connect(func(index: int) -> void:
		state.selected_trajectory = index
		state.capture_active = false
		state.data_revision += 1
		state.current_sample = 0
		state.playing = false
		timeline.max_value = maxi(state.sample_count() - 1, 0)
		_update_indicators()
		_update_timeline())
	column.add_child(analyzed_profile)
	var row := VBoxContainer.new()
	row.add_theme_constant_override("separation", 4)
	row.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.add_child(row)
	var info := Label.new()
	info.name = "IndicatorText"
	info.text = "Aucun recalcul"
	info.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	info.custom_minimum_size.x = 0
	info.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	info.size_flags_stretch_ratio = 0.4
	info.add_theme_font_size_override("font_size", 13)
	row.add_child(info)
	details = info
	details.hide()
	live_values = Label.new()
	live_values.add_theme_font_size_override("font_size", 11)
	live_values.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	row.add_child(live_values)
	var instruments := VBoxContainer.new()
	instruments.custom_minimum_size.x = 0
	instruments.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	instruments.size_flags_vertical = Control.SIZE_EXPAND_FILL
	row.add_child(instruments)
	instruments.add_child(_label("ATTITUDE · HORIZON LOCAL"))
	var attitude := AttitudePanel.new()
	attitude.custom_minimum_size = Vector2(240, 220)
	attitude.size_flags_vertical = Control.SIZE_EXPAND_FILL
	attitude.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	attitude.state = state
	instruments.add_child(attitude)
	return panel


func _update_live_values() -> void:
	if live_values == null or state.sample_count() == 0:
		return
	var sample: Dictionary = state.playback_samples()[state.current_sample]
	var velocity: Variant = state.surface_speed(sample, state.current_diagnostic(), state.capture_active)
	var source := "Caméra capturée" if state.capture_active else "Caméra estimée"
	var diagnostic: Dictionary = state.current_diagnostic()
	var acceleration := "—"
	var segments: Array = diagnostic.get("segments", [])
	var segment_index := int(sample.get("segment_index", -1))
	if not state.capture_active and segment_index >= 0 and segment_index < segments.size():
		var segment: Dictionary = segments[segment_index]
		acceleration = "%.2f" % (Vector2(float(segment.thrust_x_nm_s2), float(segment.thrust_y_nm_s2)).length() / 1.0e9)
	var attitude: Array = state.visual_frame(state.current_sample).get("angles", [])
	var yaw := "—" if attitude.size() < 3 or attitude[2] == null else "%.1f°" % float(attitude[2])
	var inclination := _current_inclination(sample)
	live_values.text = "%s\nSurface %s m/s · Alt. %s m\nAccélération %s m/s²\nInclinaison %s · Lacet %s\nDistance restante : %s m\nPhase : %s · Segment %s\nRéel %.1f s · Sim. %.1f s\nLongitudinale : — · Arrière : non évalué" % [source, "—" if velocity == null else "%.1f" % velocity, str(sample.get("altitude_m", "—")), acceleration, inclination, yaw, str(sample.get("remaining_distance_m", "—")), str(sample.get("phase", "—")), str(sample.get("segment_index", "—")), state.current_real_seconds(sample), state.elapsed_ms(sample) / 1000.0]


func _current_inclination(sample: Dictionary) -> String:
	var frame: Dictionary = state.visual_frame(state.current_sample)
	if not frame.has("basis"):
		return "—"
	var forward: Vector3 = frame.basis * Vector3(0.0, 0.0, -1.0)
	var velocity := Vector2(float(sample.get("velocity_x_mm_s", 0)), -float(sample.get("velocity_y_mm_s", 0)))
	var projected := Vector2(forward.x, -forward.z)
	if velocity.length_squared() < 1.0e-6 or projected.length_squared() < 1.0e-6:
		return "—"
	return "%.1f°" % absf(rad_to_deg(projected.normalized().angle_to(velocity.normalized())))


func _build_tabs() -> Control:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 4)
	var group := ButtonGroup.new()
	for item in [["EXT.", "exterior"], ["COCKPIT", "cockpit"], ["TRAJ.", "global"], ["COMPARER", "comparison"]]:
		var button := Button.new()
		button.text = item[0]
		button.toggle_mode = true
		button.button_group = group
		button.button_pressed = item[1] == state.view_mode
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var mode: String = item[1]
		view_tabs[mode] = button
		button.pressed.connect(_select_view.bind(mode))
		row.add_child(button)
	return row


func _select_view(mode: String) -> void:
	state.view_mode = mode
	for key in view_tabs:
		view_tabs[key].set_pressed_no_signal(key == mode)


func _focus_site(which: String) -> void:
	for site: Dictionary in canvas.site_markers():
		if site.kind == which:
			_select_view("site")
			state.playing = false
			state.current_sample = 0 if which == "departure" else maxi(state.sample_count() - 1, 0)
			_update_timeline()
			canvas.focus_site(which)
			return
	status.text = "Quai au sol non identifié dans ces données"


func _build_graph_row() -> Control:
	var row := HBoxContainer.new()
	row.custom_minimum_size.y = 110
	row.add_theme_constant_override("separation", 6)
	for definition in [["VITESSE SURFACE (m/s)", "Vitesse au sol"], ["ALTITUDE (m)", "Altitude"], ["ACCÉL. (m/s²)", "Accélération"], ["TANGAGE / ROULIS", "Tangage / roulis"]]:
		var panel := PanelContainer.new()
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		panel.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
		var column := VBoxContainer.new()
		var title := _label(definition[0])
		title.add_theme_font_size_override("font_size", 11)
		title.add_theme_color_override("font_color", COLOR_TEXT_MUTED)
		var heading := HBoxContainer.new()
		title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		heading.add_child(title)
		var expand := Button.new()
		expand.text = "↗"
		expand.tooltip_text = "Agrandir le graphique"
		heading.add_child(expand)
		column.add_child(heading)
		var choose := OptionButton.new()
		for option in ["Vitesse au sol", "Altitude", "Accélération", "Tangage / roulis"]:
			choose.add_item(option)
		choose.select(["Vitesse au sol", "Altitude", "Accélération", "Tangage / roulis"].find(definition[1]))
		choose.fit_to_longest_item = false
		column.add_child(choose)
		var chart: Control = Graph.new()
		chart.state = state
		chart.display_mode = definition[1]
		choose.item_selected.connect(func(index: int) -> void:
			chart.display_mode = choose.get_item_text(index)
			title.text = choose.get_item_text(index)
			chart.queue_redraw())
		chart.seek_requested.connect(_seek_seconds)
		expand.pressed.connect(func() -> void: _expand_graph(chart.display_mode, chart.display_mode))
		chart.size_flags_vertical = Control.SIZE_EXPAND_FILL
		chart.custom_minimum_size.y = 70
		column.add_child(chart)
		panel.add_child(column)
		row.add_child(panel)
		graphs.append(chart)
	return row


func _expand_graph(title: String, mode: String) -> void:
	var overlay := PanelContainer.new()
	overlay.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	add_child(overlay)
	overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var column := VBoxContainer.new()
	overlay.add_child(column)
	var header := HBoxContainer.new()
	column.add_child(header)
	var label := _heading(title + " — temps simulé / réel")
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(label)
	var chart := Graph.new()
	chart.state = state
	chart.display_mode = mode
	chart.seek_requested.connect(_seek_seconds)
	chart.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var reset := Button.new()
	reset.text = "Réinitialiser le zoom"
	reset.pressed.connect(chart.reset_view)
	header.add_child(reset)
	var close := Button.new()
	close.text = "Fermer"
	close.pressed.connect(overlay.queue_free)
	header.add_child(close)
	column.add_child(chart)
	column.add_child(_label("Molette : zoom • Ctrl : horizontal • Maj : vertical • bouton central : déplacement • clic : instant du vol"))
	close.grab_focus()


func _seek_seconds(seconds: float) -> void:
	state.playing = false
	state.current_sample = _sample_at_time(state.playback_samples(), seconds * 1000.0)
	_update_timeline()


func _build_timeline() -> Control:
	var panel := PanelContainer.new()
	panel.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	panel.add_child(row)
	var play := Button.new()
	play.text = "▶ Lecture / pause"
	play.custom_minimum_size.x = 150
	play.pressed.connect(func() -> void:
		if state.sample_count() > 0:
			if state.current_sample == state.sample_count() - 1:
				state.current_sample = 0
			playback_elapsed_ms = state.current_real_seconds(state.playback_samples()[state.current_sample]) * 1000.0
			state.playing = not state.playing)
	row.add_child(play)
	var step := Button.new()
	step.text = "Pas suivant"
	step.pressed.connect(func() -> void:
		state.current_sample = mini(state.current_sample + 1, state.sample_count() - 1)
		_update_timeline())
	row.add_child(step)
	time_label = _label("00:00 / 00:00")
	row.add_child(time_label)
	timeline = HSlider.new()
	timeline.min_value = 0
	timeline.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	timeline.value_changed.connect(func(value: float) -> void:
		state.current_sample = int(value)
		state.playing = false
		_update_timeline())
	row.add_child(timeline)
	var speed_label := _label("Vitesse")
	row.add_child(speed_label)
	speed = OptionButton.new()
	for value in ["0.1x", "0.5x", "1x", "2x", "10x"]:
		speed.add_item(value)
	speed.select(2)
	speed.item_selected.connect(func(index: int) -> void: state.playback_speed = [0.1, 0.5, 1.0, 2.0, 10.0][index])
	row.add_child(speed)
	return panel


func _recalculate() -> void:
	if busy:
		return
	busy = true
	status.text = "Recalcul en cours…"
	recalculate_button.disabled = true
	var selected := {"id": profile_id.text, "clearance_percent": int(clearance.value),
		"braking_distance_nm": int(brake_distance.value * 1000.0) * 1000000000,
		"final_distance_nm": int(final_distance.value) * 1000000000,
		"final_entry_speed_um_s": int(final_speed.value * 1000000.0),
		"held_thrust_tenths": int(held_thrust.value / 10.0)}
	state.pending_request_id = bridge.request({"op": "recalculate", "from": _selected_place(from_field),
		"to": _selected_place(to_field), "departure_ms": 1926840000, "acceleration_mm_s2": 9810,
		"sample_step_ms": 1000, "profiles": [{"id": "historical-default"}, selected]})


func _on_response(response: Dictionary) -> void:
	var response_id := int(response.get("id", -1))
	if response_id == catalog_request_id:
		if response.get("ok", false):
			_populate_places(response.get("result", {}).get("places", []))
			status.text = "Calibrateur Rust prêt"
			recalculate_button.disabled = false
		else:
			_on_error(str(response.get("error", "Catalogue indisponible")))
		catalog_request_id = -1
		return
	if response_id != state.pending_request_id:
		return
	busy = false
	recalculate_button.disabled = false
	if not response.get("ok", false):
		_on_error(str(response.get("error", "Erreur inconnue")))
		return
	state.set_result(response.result)
	analyzed_profile.clear()
	for trajectory: Dictionary in state.trajectories:
		analyzed_profile.add_item(str(trajectory.get("profile_id", "—")))
	route_label.text = "%s → %s  / ×24" % [response.result.get("from", "—"), response.result.get("to", "—")]
	status.text = "Recalcul terminé — %d trajectoires" % state.trajectories.size()
	timeline.max_value = max(state.sample_count() - 1, 0)
	_update_timeline()
	_update_indicators()


func _on_error(message: String) -> void:
	busy = false
	if recalculate_button != null:
		recalculate_button.disabled = false
	if status != null:
		var displayed := message
		if message == "travel_different_center":
			displayed = "Trajet impossible : départ et destination doivent être sur le même corps"
		status.text = "Erreur : " + displayed


func _keep_reference() -> void:
	if not state.trajectories.is_empty():
		state.keep_reference()
		status.text = "Référence temporaire conservée"


func _reset() -> void:
	clearance.value = 15.0
	brake_distance.value = 150.0
	final_distance.value = 100.0
	final_speed.value = 3.8
	held_thrust.value = 90.0
	profile_id.text = "15-150"
	if from_field.item_count > 0:
		from_field.select(0)
	if to_field.item_count > 1:
		to_field.select(1)
	state.reset()
	status.text = "Paramètres réinitialisés"


func _import_capture() -> void:
	var dialog := FileDialog.new()
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.filters = PackedStringArray(["capture.json ; Capture J5.1"])
	dialog.file_selected.connect(func(path: String) -> void:
		var capture: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if capture is Dictionary:
			load_capture(capture)
			dialog.queue_free()
	)
	add_child(dialog)
	dialog.popup_centered_ratio(0.8)


func load_capture(capture: Dictionary) -> void:
	if capture.get("samples", []).is_empty():
		_on_error("Capture sans échantillons")
		return
	state.imported_capture = capture
	state.data_revision += 1
	state.capture_active = true
	state.current_sample = 0
	state.playing = false
	timeline.max_value = maxi(state.sample_count() - 1, 0)
	var flight: Dictionary = capture.get("metadata", {}).get("flight_at_departure", {})
	route_label.text = "%s → %s / ×24" % [flight.get("from", "—"), flight.get("to", "—")]
	for field in [from_field, to_field]:
		var name: String = str(flight.get("from" if field == from_field else "to", ""))
		for i in field.item_count:
			if field.get_item_text(i) == name:
				field.select(i)
				break
	status.text = "Rejeu de capture"
	_select_view("cockpit")
	var info: Label = find_child("IndicatorText", true, false)
	if info != null:
		info.text = "Capture J5.1\n%d images\nAttitude visuelle enregistrée" % state.sample_count()
	_update_timeline()


func _update_timeline() -> void:
	if timeline != null:
		timeline.set_value_no_signal(state.current_sample)
	if time_label != null and state.sample_count() > 0:
		var samples: Array = state.playback_samples()
		var elapsed: int = int(state.current_real_seconds(samples[state.current_sample]))
		var duration: int = int(state.current_real_seconds(samples.back()))
		time_label.text = "Réel %02d:%02d / %02d:%02d · Sim. %.1f / %.1f s" % [elapsed / 60, elapsed % 60, duration / 60, duration % 60, state.elapsed_ms(samples[state.current_sample]) / 1000.0, state.elapsed_ms(samples.back()) / 1000.0]
	for chart: Control in graphs:
		chart.queue_redraw()


func _update_indicators() -> void:
	var label: Label = find_child("IndicatorText", true, false)
	if label == null or state.trajectories.is_empty():
		return
	var diagnostic: Dictionary = state.current_diagnostic()
	var body: Dictionary = diagnostic.get("body", {})
	label.text = "Profil analysé : %s\nDurée réelle : %.2f s\nDurée simulée : %.2f s\nSegments : %d\nAltitude min : %s m\nDébut freinage (sim.) : %.2f s\n\nOrientation physique : indisponible\nDépart arrière : NON ÉVALUÉ\nConformité non établie" % [
		str(state.trajectories[state.selected_trajectory].get("profile_id", "—")), float(diagnostic.get("duration_ms", 0)) / 24000.0,
		float(diagnostic.get("duration_ms", 0)) / 1000.0, diagnostic.get("segments", []).size(),
		minimum_altitude(diagnostic),
		float(diagnostic.get("braking_elapsed_ms", 0)) / 1000.0]


func _sample_at_time(samples: Array, elapsed: float, real_clock := false) -> int:
	var left := 0
	var right := maxi(samples.size() - 1, 0)
	while left < right:
		var mid := (left + right) / 2
		var sample_time: float = state.current_real_seconds(samples[mid]) * 1000.0 if real_clock else state.elapsed_ms(samples[mid])
		if sample_time < elapsed:
			left = mid + 1
		else:
			right = mid
	return left


func minimum_altitude(diagnostic: Dictionary) -> String:
	var minimum := INF
	for sample: Dictionary in diagnostic.get("samples", []):
		if sample.get("altitude_m") != null:
			minimum = minf(minimum, float(sample.altitude_m))
	return "%.0f" % minimum if is_finite(minimum) else "—"


func _label(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_font_size_override("font_size", 14)
	return label


func _heading(text: String) -> Label:
	var label := _label(text)
	label.add_theme_font_size_override("font_size", 20)
	return label


func _section_bar(title: String, subtitle: String) -> Control:
	var box := VBoxContainer.new()
	var heading := _label(title)
	heading.add_theme_color_override("font_color", COLOR_ACCENT)
	box.add_child(heading)
	var detail := _label(subtitle)
	detail.add_theme_color_override("font_color", COLOR_TEXT_MUTED)
	detail.add_theme_font_size_override("font_size", 11)
	box.add_child(detail)
	return box


func _panel_style(color: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = color
	style.border_color = COLOR_PANEL_BORDER
	style.set_border_width_all(1)
	style.set_corner_radius_all(4)
	style.content_margin_left = 10
	style.content_margin_right = 10
	style.content_margin_top = 8
	style.content_margin_bottom = 8
	return style


func _line(parent: VBoxContainer, label_text: String, value: String) -> LineEdit:
	var label := _label(label_text)
	label.add_theme_font_size_override("font_size", 12)
	parent.add_child(label)
	var field := LineEdit.new()
	field.text = value
	field.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(field)
	return field


func _place_selector(parent: VBoxContainer, label_text: String) -> OptionButton:
	var label := _label(label_text)
	label.add_theme_font_size_override("font_size", 12)
	parent.add_child(label)
	var field := OptionButton.new()
	field.text = "Chargement des lieux…"
	field.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	field.tooltip_text = "Sélectionner un lieu présent dans le catalogue du noyau"
	parent.add_child(field)
	return field


func _populate_places(places: Array) -> void:
	place_catalog = places
	place_bodies.clear()
	from_field.clear()
	to_field.clear()
	for place: Variant in places:
		var name := str(place.get("name", "")) if place is Dictionary else str(place)
		place_bodies[name] = str(place.get("body", "")) if place is Dictionary else ""
		from_field.add_item(name)
	if from_field.item_count > 0:
		from_field.select(0)
	_refresh_destinations()


func _refresh_destinations() -> void:
	if to_field == null or from_field == null:
		return
	var selected_from := _selected_place(from_field)
	var body: String = str(place_bodies.get(selected_from, ""))
	to_field.clear()
	for place: Variant in place_catalog:
		var name := str(place.get("name", "")) if place is Dictionary else str(place)
		var place_body: String = str(place.get("body", "")) if place is Dictionary else ""
		if name != selected_from and (body.is_empty() or place_body == body):
			to_field.add_item(name)
	if to_field.item_count > 0:
		to_field.select(0)


func _selected_place(field: OptionButton) -> String:
	return field.get_item_text(field.selected) if field.selected >= 0 else ""


func _spin(parent: VBoxContainer, label_text: String, value: float, minimum: float, maximum: float) -> SpinBox:
	var label := _label(label_text)
	label.add_theme_font_size_override("font_size", 12)
	parent.add_child(label)
	var field := SpinBox.new()
	field.min_value = minimum
	field.max_value = maximum
	field.value = value
	field.step = 1.0
	parent.add_child(field)
	return field


func _on_graph_selected(index: int) -> void:
	state.graph_mode = graph_mode.get_item_text(index)
