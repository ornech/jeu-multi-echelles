extends Control
## J5.4 autonomous visualizer. It is intentionally not part of the cockpit or MFD tree.

const Bridge := preload("res://calibrator/calibrator_bridge.gd")
const State := preload("res://calibrator/calibrator_state.gd")
const Canvas := preload("res://calibrator/trajectory_canvas.gd")
const Graph := preload("res://calibrator/graph_panel.gd")
const FlightTelemetry := preload("res://calibrator/flight_telemetry.gd")
const AttitudePanel := preload("res://calibrator/attitude_panel.gd")
const CockpitReplay := preload("res://calibrator/cockpit_replay.gd")
const DecisionIndex := preload("res://calibrator/decision_index.gd")
const PilotSequencer := preload("res://calibrator/pilot_sequencer.gd")
const RollDecisionPanel := preload("res://calibrator/roll_decision_panel.gd")
const Windshield := preload("res://pilot/windshield.gd")

var bridge: Node
var state: RefCounted
var canvas: Control
var cockpit: Control
var cockpit_source: Label
var hud_export_button: Button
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
var transit_profile: OptionButton
var vessel_field: LineEdit
var vertical_clearance: LineEdit
var turn_distance: LineEdit
var lift_height: SpinBox
var lift_duration: SpinBox
var hover_duration: SpinBox
var orientation_start: SpinBox
var departure_turn_window: SpinBox
var target_offset: SpinBox
var expected_heading: SpinBox
var heading_override: CheckBox
var turn_limit: SpinBox
var angular_gain: SpinBox
var roll_target: SpinBox
var roll_override: CheckBox
var turn_direction: OptionButton
var initial_heading: SpinBox
var initial_heading_override: CheckBox
var current_instruction: Label
var profile_id: LineEdit
var view_mode: OptionButton
var graph_mode: OptionButton
var recalculate_button: Button
var reference_button: Button
var busy := false
var parameters_panel: Control
var instruments_panel: Control
var charts_panel: Control
var sequencer: Control
var technical_sequencer: Control
var source_notice: Label
var technical_inspector: RichTextLabel
var roll_decision_panel: Control
var decision_headline: Label
var expanded_preview_canvas: Control
var expanded_preview_cockpit: Control
var expanded_decision_summary: RichTextLabel
var decision_index: RefCounted
var decision_revision := -1
var selected_decision_index := -1
var decision_inspector: RichTextLabel
var sequencer_tabs: TabContainer
var right_tabs: TabContainer
var attitude_panel: Control
var attitude_source: Label
var inclination_readout: Label
var details: Control
var live_values: Label
var immersive := false
var instrument_mode := 1
var place_catalog: Array = []
var place_bodies := {}
var analyzed_profile: OptionButton
var local_3d_enabled: CheckBox
var waypoint_offset: SpinBox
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
	local_3d_enabled.disabled = true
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
		hud_export_button.visible = cockpit.visible
		if cockpit.visible:
			cockpit.present(state)
			cockpit_source.text = cockpit.source
	if expanded_preview_canvas != null:
		expanded_preview_canvas.visible = state.view_mode != "cockpit"
		expanded_preview_canvas.queue_redraw()
		expanded_preview_cockpit.visible = state.view_mode == "cockpit"
		if expanded_preview_cockpit.visible:
			expanded_preview_cockpit.present(state)
	for chart: Control in graphs:
		chart.queue_redraw()
	if sequencer != null and decision_revision != state.data_revision:
		_refresh_decisions()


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
	route_label = _label("COLONIE → COLONIE")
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
			right_tabs.current_tab = 2)
	toolbar.add_child(mode)

	var workspace := VSplitContainer.new()
	workspace.size_flags_vertical = Control.SIZE_EXPAND_FILL
	main.add_child(workspace)
	var upper := VBoxContainer.new()
	upper.custom_minimum_size.y = 335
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
	hud_export_button = Button.new()
	hud_export_button.text = "Exporter trace HUD"
	hud_export_button.tooltip_text = "Position et vitesse du noyau, orientations visuelles et indications NAV par échantillon"
	hud_export_button.pressed.connect(_export_hud_trace)
	hud_export_button.hide()
	site_controls.add_child(hud_export_button)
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
	instruments_panel = _build_pilot_sidebar()
	center_right.add_child(instruments_panel)
	content.add_child(center_right)

	upper.add_child(_build_timeline())
	charts_panel = _build_bottom_panel()
	workspace.add_child(charts_panel)
	workspace.split_offset = 150
	center_right.split_offset = -320
	decision_index = DecisionIndex.new()
	sequencer.state = state
	sequencer.index = decision_index
	sequencer._update_scrollbar()
	technical_sequencer.state = state
	technical_sequencer.index = decision_index
	technical_sequencer._update_scrollbar()


func _export_hud_trace() -> void:
	if cockpit == null:
		return
	var path: String = cockpit.export_hud_trace(state)
	status.text = "Trace HUD : " + path if not path.is_empty() else "Trace HUD indisponible"


func _build_pilot_sidebar() -> Control:
	return _build_indicators()


func _build_bottom_panel() -> Control:
	sequencer_tabs = TabContainer.new()
	sequencer_tabs.custom_minimum_size.y = 175
	sequencer_tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var sequence_box := VBoxContainer.new()
	sequence_box.name = "Pilotage"
	sequencer_tabs.add_child(sequence_box)
	source_notice = _label("Source du vol en cours")
	source_notice.add_theme_color_override("font_color", COLOR_ACCENT)
	source_notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sequence_box.add_child(source_notice)
	var tools_row := HBoxContainer.new()
	sequence_box.add_child(tools_row)
	for definition in [["◀ Décision", -1], ["Décision ▶", 1]]:
		var button := Button.new()
		button.text = definition[0]
		button.pressed.connect(_jump_decision.bind(int(definition[1])))
		tools_row.add_child(button)
	var help := _label("Molette : zoom · Maj + molette : pistes · bouton central : déplacer")
	help.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	help.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	tools_row.add_child(help)
	var expand_sequence := Button.new()
	expand_sequence.text = "↗ Agrandir"
	expand_sequence.pressed.connect(_expand_sequencer)
	tools_row.add_child(expand_sequence)
	sequencer = PilotSequencer.new()
	sequencer.size_flags_vertical = Control.SIZE_EXPAND_FILL
	sequencer.seek_requested.connect(_seek_sample)
	sequencer.event_selected.connect(_inspect_decision)
	sequence_box.add_child(sequencer)
	var technical_box := VBoxContainer.new()
	technical_box.name = "Pistes techniques"
	sequencer_tabs.add_child(technical_box)
	var technical_toolbar := HBoxContainer.new()
	technical_box.add_child(technical_toolbar)
	var technical_caption := _label("MESURES BRUTES · segments et orientations")
	technical_caption.add_theme_font_size_override("font_size", 17)
	technical_caption.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	technical_caption.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	technical_toolbar.add_child(technical_caption)
	var expand_technical := Button.new()
	expand_technical.name = "ExpandTechnicalTracks"
	expand_technical.text = "↗ Agrandir les pistes"
	expand_technical.pressed.connect(_expand_sequencer)
	technical_toolbar.add_child(expand_technical)
	technical_sequencer = PilotSequencer.new()
	technical_sequencer.mode = "technical"
	technical_sequencer.size_flags_vertical = Control.SIZE_EXPAND_FILL
	technical_sequencer.seek_requested.connect(_seek_sample)
	technical_sequencer.event_selected.connect(_inspect_decision)
	technical_box.add_child(technical_sequencer)
	var graphs_box := _build_graph_row()
	graphs_box.name = "Graphiques"
	sequencer_tabs.add_child(graphs_box)
	return sequencer_tabs


func _expand_sequencer() -> void:
	var overlay := PanelContainer.new()
	overlay.name = "SequencerOverlay"
	overlay.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	add_child(overlay)
	overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var column := VBoxContainer.new()
	overlay.add_child(column)
	var header := HBoxContainer.new()
	column.add_child(header)
	var title := _heading("PISTES TECHNIQUES · temps réel" if sequencer_tabs.current_tab == 1 else "SÉQUENCE DE PILOTAGE · temps réel")
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)
	var preview := Control.new()
	preview.name = "FlightPreview"
	preview.custom_minimum_size.y = minf(size.y * 0.34, 360.0)
	preview.clip_contents = true
	column.add_child(preview)
	expanded_preview_canvas = Canvas.new()
	expanded_preview_canvas.state = state
	preview.add_child(expanded_preview_canvas)
	expanded_preview_canvas.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	expanded_preview_cockpit = CockpitReplay.new()
	preview.add_child(expanded_preview_cockpit)
	expanded_preview_cockpit.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var expanded := PilotSequencer.new()
	expanded.name = "ExpandedSequencer"
	expanded.state = state
	expanded.index = decision_index
	var active_sequence: Control = technical_sequencer if sequencer_tabs.current_tab == 1 else sequencer
	expanded.mode = active_sequence.mode
	expanded.zoom = active_sequence.zoom
	expanded.scroll = active_sequence.scroll
	expanded.vertical_scroll = active_sequence.vertical_scroll
	expanded.size_flags_vertical = Control.SIZE_FILL if expanded.mode == "functional" else Control.SIZE_EXPAND_FILL
	if expanded.mode == "technical":
		expanded.size_flags_stretch_ratio = 3.0
	if expanded.mode == "functional":
		expanded.custom_minimum_size.y = minf(float(decision_index.functional_lanes.size()) * 58.0 + 34.0, size.y * 0.5)
	expanded.seek_requested.connect(_seek_sample)
	expanded.event_selected.connect(_inspect_decision)
	var close := Button.new()
	close.name = "CloseSequencer"
	close.text = "Fermer"
	close.pressed.connect(func() -> void:
		active_sequence.zoom = expanded.zoom
		active_sequence.scroll = expanded.scroll
		active_sequence.vertical_bar.value = expanded.vertical_scroll
		expanded_preview_canvas = null
		expanded_preview_cockpit = null
		expanded_decision_summary = null
		overlay.queue_free())
	header.add_child(close)
	column.add_child(expanded)
	expanded_decision_summary = RichTextLabel.new()
	expanded_decision_summary.text = decision_inspector.text if selected_decision_index >= 0 else "Sélectionner un bloc de manœuvre pour voir sa cause, son sens, son amplitude et sa vitesse."
	expanded_decision_summary.fit_content = false
	expanded_decision_summary.scroll_active = true
	expanded_decision_summary.size_flags_vertical = Control.SIZE_EXPAND_FILL
	if expanded.mode == "technical":
		expanded_decision_summary.size_flags_stretch_ratio = 1.0
	column.add_child(expanded_decision_summary)
	column.add_child(_label("Clic : inspecter · molette : zoom temporel · Maj + molette / barre : parcourir les pistes"))
	close.grab_focus()


func _expand_attitude() -> void:
	var overlay := PanelContainer.new()
	overlay.name = "AttitudeOverlay"
	overlay.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	add_child(overlay)
	overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var column := VBoxContainer.new()
	overlay.add_child(column)
	var header := HBoxContainer.new()
	column.add_child(header)
	var title := _heading("ATTITUDE VISUELLE · horizon local")
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)
	var close := Button.new()
	close.text = "Fermer"
	close.pressed.connect(overlay.queue_free)
	header.add_child(close)
	var enlarged := AttitudePanel.new()
	enlarged.state = state
	enlarged.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	enlarged.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.add_child(enlarged)
	close.grab_focus()


func _refresh_decisions() -> void:
	decision_index.rebuild(state)
	decision_revision = state.data_revision
	sequencer._update_scrollbar()
	sequencer.queue_redraw()
	technical_sequencer._update_scrollbar()
	technical_sequencer.queue_redraw()
	if state.capture_active:
		var route_decisions: Array = state.imported_capture.get("metadata", {}).get("flight_at_departure", {}).get("route_decisions", [])
		source_notice.text = "CAPTURE RÉELLE · consignes et quaternions enregistrés · décisions du noyau %s" % ("présentes" if not route_decisions.is_empty() else "absentes de cette capture")
	elif not state.current_local_3d().is_empty():
		var native := str(state.current_local_3d().get("source", "")) == "kernel_native_xyz_spline"
		source_notice.text = "ESSAI XYZ NATIF · p/v/a/poussée physiques · caméra guidée · aucune attitude physique" if native else "ESSAI GRAND CERCLE · segments XY projetés · caméra déduite de la vitesse sol · aucune attitude physique"
	else:
		source_notice.text = "ROUTE XY 2D · pilotage Godot rejoué (SkyState.aim, Nose.of, Windshield._steer) · attitude visuelle expérimentale"
	if decision_inspector != null:
		decision_inspector.text = "%s · %d traces\nSélectionnez un changement de consigne ou de règle.\nAttitude physique : indisponible." % [decision_index.provenance, decision_index.events.size()]


func _seek_sample(index: int) -> void:
	selected_decision_index = -1
	state.current_sample = clampi(index, 0, maxi(state.sample_count() - 1, 0))
	state.playing = false
	if state.sample_count() > 0:
		playback_elapsed_ms = state.elapsed_ms(state.playback_samples()[state.current_sample])
	_update_timeline()


func _jump_decision(direction: int) -> void:
	var event: Dictionary = decision_index.next_event(state.current_sample, direction)
	if event.is_empty() and direction > 0 and state.current_sample == 0 and selected_decision_index < 0:
		for candidate: Dictionary in decision_index.events:
			if int(candidate.index) == 0 and candidate.kind in ["kernel", "target", "rule", "anomaly"]:
				event = candidate
				break
	if event.is_empty():
		status.text = "Aucune autre décision"
		return
	_seek_sample(int(event.index))
	_inspect_decision(event)


func _inspect_decision(event: Dictionary) -> void:
	right_tabs.current_tab = 2
	selected_decision_index = int(event.index)
	current_instruction.text = "Consigne sélectionnée : %s · %.2f s réel" % [str(event.get("title", "—")), float(event.get("time_s", 0.0))]
	var detail: Dictionary = event.get("detail", {})
	var steering: Dictionary = detail.get("steering", detail)
	if not state.capture_active and state.current_diagnostic().get("body") is Dictionary \
			and steering.get("target_xy", []) is Array and steering.get("target_xy", []).size() == 2:
		var sample: Dictionary = state.playback_samples()[clampi(int(event.index), 0, state.sample_count() - 1)]
		var body: Dictionary = state.current_diagnostic().get("body", {})
		var radial := Vector2(float(sample.get("position_x_m", 0)) - float(body.get("center_x_m", 0)),
			float(sample.get("position_y_m", 0)) - float(body.get("center_y_m", 0)))
		var xy: Array = steering.target_xy
		if not radial.is_zero_approx():
			expected_heading.value = rad_to_deg(radial.angle_to(Vector2(float(xy[0]), float(xy[1]))))
	if steering.has("roll_target_deg"):
		roll_target.value = float(steering.roll_target_deg)
	var source_name := str(event.get("source", "indisponible"))
	var source_file := "crates/kernel/src/route.rs" if source_name.find("Route::") >= 0 else "client/pilot/windshield.gd" if source_name.find("Windshield") >= 0 else "client/pilot/nose.gd" if source_name.find("Nose") >= 0 else "client/pilot/sky_state.gd" if source_name.find("SkyState") >= 0 else "indisponible"
	var criterion: Dictionary = steering.get("roll_target_decision", {})
	var criterion_source := "capturé"
	if criterion.is_empty() and str(event.source).find("Windshield.level") >= 0:
		criterion = old_roll_criterion(steering)
		criterion_source = "reconstitué depuis les vecteurs capturés"
	var lines := PackedStringArray([
		"%s · %.3f s réel · image %d" % [str(event.title), float(event.time_s), int(event.index)],
		"Origine : %s · %s" % [source_name, source_file],
	])
	if event.kind == "kernel":
		lines.append("Branche : %s · segments %s–%s" % [str(detail.get("branch", "indisponible")), str(detail.get("first_segment_index", "—")), str(detail.get("last_segment_index", "—"))])
		lines.append("Profil : %s · contour %s %% · accélération %s mm/s²" % [str(detail.get("profile_id", "historique")), str(detail.get("ground_clearance_percent", "—")), str(detail.get("acceleration_mm_s2", "—"))])
		lines.append("Décision de construction de la route ; aucune consigne d’attitude physique indépendante.")
	elif event.kind == "phase":
		lines.append("Étape de diagnostic de trajectoire. Ce marqueur ne déclenche aucune rotation.")
	elif event.kind in ["target", "rule", "sample"]:
		lines.append("Condition : %s (%s)" % [str(criterion.get("reason", detail.get("trigger", detail.get("reason", "indisponible")))), criterion_source if not criterion.is_empty() else "trace absente"])
		lines.append("Cible roulis : %s° → %s°" % [str(criterion.get("previous_target_deg", steering.get("roll_before_deg", "—"))), str(criterion.get("selected_target_deg", steering.get("roll_target_deg", "—")))])
		lines.append("Roulis appliqué : %s° → %s°" % [str(steering.get("roll_before_deg", "—")), str(steering.get("roll_after_deg", "—"))])
		lines.append("Axe : %s · limite %s °/s · gain %s °/s²" % [str(steering.get("roll_axis", steering.get("axis", "—"))), str(steering.get("turn_limit_deg_s", "—")), str(steering.get("angular_gain_deg_s2", "—"))])
		var rate: Variant = steering.get("roll_rate_after_deg_s")
		var sense := "indisponible" if rate == null else "positif autour de l’axe caméra-avant" if float(rate) > 1.0e-6 else "négatif autour de l’axe caméra-avant" if float(rate) < -1.0e-6 else "nul à cet instant"
		lines.append("Sens instantané : %s · taux roulis %s °/s" % [sense, str(rate if rate != null else "—")])
		lines.append("Taux avant : %s °/s · interpolation Windshield.swung" % str(steering.get("roll_rate_before_deg_s", "—")))
		lines.append("Croisement / seuil : %s / %s" % [str(criterion.get("cross_scene", "—")), str(criterion.get("threshold_scene", "—"))])
		lines.append("Direction avant / après : %s / %s" % [str(steering.get("aim_before_xy", detail.get("before_xy", "—"))), str(steering.get("aim_after_xy", detail.get("after_xy", "—")))])
	else:
		lines.append("Observation : %s · référentiel %s" % [str(detail.get("signed_longitudinal_speed_m_s", detail.get("altitude_m", "—"))), str(detail.get("velocity_reference", "indisponible"))])
	var sample_index := clampi(int(event.index), 0, maxi(state.sample_count() - 1, 0))
	if state.sample_count() > 0:
		var sample: Dictionary = state.playback_samples()[sample_index]
		lines.insert(1, "Contexte : segment %s · phase %s · altitude %s m" % [str(sample.get("segment_index", "indisponible")), str(sample.get("analysis_phase", sample.get("phase", "indisponible"))), str(sample.get("altitude_m", "indisponible"))])
	var previous := PackedStringArray()
	for prior: Dictionary in decision_index.events:
		if float(prior.time_s) >= float(event.time_s):
			break
		if prior.kind in ["kernel", "target", "rule", "anomaly", "observation"]:
			previous.append("%.3f s · %s · %s" % [float(prior.time_s), str(prior.title), str(prior.source)])
			if previous.size() > 8:
				previous.remove_at(0)
	lines.append("Huit dernières décisions antérieures : %s" % (" | ".join(previous) if not previous.is_empty() else "indisponible"))
	lines.append("Données brutes : %s" % JSON.stringify(detail))
	lines.append("Attitude physique indépendante : indisponible")
	technical_inspector.text = "\n".join(lines)
	decision_inspector.text = _decision_summary(event, detail, steering, criterion, criterion_source, previous)
	if event.kind == "target":
		roll_decision_panel.show_order(float(criterion.get("previous_target_deg", steering.get("roll_before_deg", 0.0))),
			float(criterion.get("selected_target_deg", steering.get("roll_target_deg", 0.0))))
		decision_headline.text = "%s\n%s" % [str(event.title), _decision_reason(criterion)]
	else:
		roll_decision_panel.hide()
		decision_headline.text = str(event.title)
	if expanded_decision_summary != null:
		expanded_decision_summary.text = decision_inspector.text


func _decision_reason(criterion: Dictionary) -> String:
	match str(criterion.get("reason", "")):
		"body_on_left": return "Corps à gauche de l’axe de visée : maintien de l’horizon"
		"body_on_right": return "Corps à droite de l’axe de visée : maintien de l’horizon"
		"horizon_deadband_hold": return "Corps dans la bande morte : cible conservée"
		_: return "Condition de rotation non enregistrée"


func _decision_summary(event: Dictionary, detail: Dictionary, steering: Dictionary,
		criterion: Dictionary, criterion_source: String, previous: PackedStringArray) -> String:
	var result := PackedStringArray(["%s · %.3f s réel" % [str(event.title), float(event.time_s)]])
	if event.kind == "target":
		var initial := float(criterion.get("previous_target_deg", steering.get("roll_before_deg", 0.0)))
		var target := float(criterion.get("selected_target_deg", steering.get("roll_target_deg", 0.0)))
		var rate: Variant = steering.get("roll_rate_after_deg_s")
		var sense := "indisponible" if rate == null else "positif autour de l’axe caméra-avant" if float(rate) > 1.0e-6 else "négatif autour de l’axe caméra-avant" if float(rate) < -1.0e-6 else "nul à cet instant"
		result.append("QUAND · Ordre enregistré à %.3f s ; début du mouvement mesuré : %s" % [float(event.time_s), "même image" if rate != null and absf(float(rate)) > 1.0e-6 else "indisponible"])
		result.append("POURQUOI · %s" % _decision_reason(criterion))
		result.append("SENS · %s" % sense)
		result.append("AMPLITUDE DEMANDÉE · %.0f° → %.0f° (%.0f°)" % [initial, target, absf(wrapf(target - initial, -180.0, 180.0))])
		result.append("VITESSE DE ROULIS · %s °/s à cet instant ; limite %s °/s" % [str(rate if rate != null else "—"), str(steering.get("turn_limit_deg_s", "—"))])
		result.append("ATTITUDE CIBLE · roulis visuel %.0f° ; attitude physique indépendante indisponible" % target)
		result.append("Source : %s · condition %s" % [str(event.source), criterion_source])
		if criterion.has("cross_scene"):
			result.append("Critère : croisement %s ; seuil %s (unités de scène)" % [str(criterion.cross_scene), str(criterion.get("threshold_scene", "—"))])
	elif event.kind == "kernel":
		result.append("Construction de route · branche %s" % str(detail.get("branch", "indisponible")))
		result.append("Segments physiques %s–%s ; profil %s" % [str(detail.get("first_segment_index", "—")), str(detail.get("last_segment_index", "—")), str(detail.get("profile_id", "historique"))])
		result.append("Ce bloc décrit la trajectoire ; ce n’est pas une consigne d’attitude.")
	elif event.kind == "phase":
		result.append("Classification de phase : %s" % str(event.title))
		result.append("Cette classification ne déclenche pas de rotation.")
	else:
		result.append("Source : %s" % str(event.source))
		result.append("Déclencheur : %s" % str(detail.get("trigger", detail.get("reason", "indisponible"))))
	if state.sample_count() > 0:
		var sample: Dictionary = state.playback_samples()[clampi(int(event.index), 0, state.sample_count() - 1)]
		var alignment := _current_inclination(sample)
		result.append("\nAXE / DÉPLACEMENT AU SOL · %s" % alignment)
		result.append("Angle entre l’avant visuel et la vitesse relative à la surface. Au-delà de 90°, déplacement opposé à cet axe ; la phase de départ reste à examiner avant de conclure à une marche arrière au décollage.")
	result.append("\nDécisions antérieures enregistrées : %s" % (" | ".join(previous) if not previous.is_empty() else "aucune disponible"))
	result.append("\nDonnées complètes : onglet Trace brute.")
	return "\n\n".join(result)


func _build_parameters() -> Control:
	var panel := PanelContainer.new()
	panel.custom_minimum_size.x = 300
	panel.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 2)
	panel.add_child(column)
	var compact_theme := Theme.new()
	compact_theme.default_font_size = 16
	column.theme = compact_theme
	column.add_child(_section_bar("PARAMÈTRES DE VOL", "Scénario et profil appliqué"))
	vessel_field = _line(column, "Vaisseau", "Diagnostic générique")
	vessel_field.editable = false
	from_field = _place_selector(column, "Départ")
	to_field = _place_selector(column, "Destination · même corps")
	from_field.item_selected.connect(func(_index: int) -> void: _refresh_destinations())
	profile_id = _line(column, "Profil du prochain recalcul", "15-150")
	vertical_clearance = _line(column, "Dégagement vertical", "Indisponible")
	turn_distance = _line(column, "Distance avant virage", "Indisponible")
	vertical_clearance.editable = false
	turn_distance.editable = false
	column.add_child(_section_bar("ACCÉLÉRATION DE TRANSIT", "Profil d’essai · ne modifie pas les capacités du jeu"))
	transit_profile = OptionButton.new()
	for profile: Dictionary in [
		{"id": "T1", "label": "T1 · 1 g · 9,81 m/s²", "acceleration": 9_810},
		{"id": "T2", "label": "T2 · 2 g · 19,62 m/s²", "acceleration": 19_620},
		{"id": "T3", "label": "T3 · 5 g · 49,05 m/s²", "acceleration": 49_050},
		{"id": "T4", "label": "T4 · 10 g · 98,10 m/s²", "acceleration": 98_100},
		{"id": "T5", "label": "T5 · 20 g · 196,20 m/s²", "acceleration": 196_200}]:
		transit_profile.add_item(profile.label)
		transit_profile.set_item_metadata(transit_profile.item_count - 1, profile)
	transit_profile.select(0)
	column.add_child(transit_profile)
	column.add_child(_section_bar("DÉPART EXPÉRIMENTAL", "Mode local · référence historique inchangée"))
	current_instruction = _label("Consigne : sélectionner un bloc de départ sur la chronologie")
	current_instruction.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(current_instruction)
	initial_heading_override = CheckBox.new()
	initial_heading_override.text = "Utiliser le cap initial saisi"
	initial_heading_override.custom_minimum_size.y = 36
	column.add_child(initial_heading_override)
	initial_heading = _spin(column, "Cap initial au quai (° depuis le nord local)", 0.0, -180.0, 180.0)
	initial_heading.value_changed.connect(func(_value: float) -> void: initial_heading_override.button_pressed = true)
	lift_height = _spin(column, "Hauteur de dégagement D1 (m)", 30.0, 1.0, 1000.0)
	lift_duration = _spin(column, "Durée D1 (s simulées)", 11.0, 1.0, 600.0)
	hover_duration = _spin(column, "Sustentation / rotation (s simulées)", 0.0, 0.0, 600.0)
	orientation_start = _spin(column, "Début orientation (s simulées)", 0.0, 0.0, 600.0)
	departure_turn_window = _spin(column, "Fin mode rotation départ (s réelles)", 7.0, 0.1, 60.0)
	target_offset = _spin(column, "Écart cible de visée (°)", 0.0, -180.0, 180.0)
	heading_override = CheckBox.new()
	heading_override.text = "Attitude attendue · cap local"
	heading_override.custom_minimum_size.y = 36
	column.add_child(heading_override)
	expected_heading = _spin(column, "Cible / verticale locale (°)", 0.0, -180.0, 180.0)
	expected_heading.editable = false
	heading_override.toggled.connect(func(enabled: bool) -> void: expected_heading.editable = enabled)
	turn_limit = _spin(column, "Limite rotation départ (°/s)", 30.0, 1.0, 30.0)
	angular_gain = _spin(column, "Accélération angulaire départ (°/s²)", 15.0, 1.0, 15.0)
	turn_direction = OptionButton.new()
	for caption in ["Sens automatique", "Sens positif", "Sens négatif"]:
		turn_direction.add_item(caption)
	column.add_child(turn_direction)
	roll_override = CheckBox.new()
	roll_override.text = "Forcer la cible de roulis"
	roll_override.custom_minimum_size.y = 36
	column.add_child(roll_override)
	roll_target = _spin(column, "Cible de roulis (°)", 0.0, -360.0, 360.0)
	roll_target.editable = false
	roll_override.toggled.connect(func(enabled: bool) -> void: roll_target.editable = enabled)
	clearance = _spin(column, "Contournement (%)", 15.0, 1.0, 100.0)
	brake_distance = _spin(column, "Déclenchement freinage (km)", 150.0, 0.0, 1000000.0)
	final_distance = _spin(column, "Finale (m)", 100.0, 1.0, 1000000.0)
	final_speed = _spin(column, "Vitesse terminale (m/s)", 3.8, 0.1, 100000.0)
	held_thrust = _spin(column, "Poussée historique XY (%)", 90.0, 1.0, 100.0)
	final_speed.step = 0.1
	final_speed.value = 3.8
	held_thrust.step = 10.0
	held_thrust.min_value = 10.0
	var fixed := VBoxContainer.new()
	fixed.custom_minimum_size.x = 300
	fixed.theme = compact_theme
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(panel)
	fixed.add_child(scroll)
	local_3d_enabled = CheckBox.new()
	local_3d_enabled.text = "3D LOCALE  ·  comparer XY / XYZ"
	local_3d_enabled.tooltip_text = "Essai isolé surface → surface : latitude et longitude réelles des quais. Le changement de mode recalcule automatiquement."
	local_3d_enabled.custom_minimum_size.y = 44
	local_3d_enabled.add_theme_color_override("font_color", COLOR_ACCENT)
	local_3d_enabled.toggled.connect(_on_local_3d_toggled)
	fixed.add_child(local_3d_enabled)
	waypoint_offset = SpinBox.new()
	waypoint_offset.prefix = "Point hors plan (°)"
	waypoint_offset.min_value = -30.0
	waypoint_offset.max_value = 30.0
	waypoint_offset.step = 1.0
	waypoint_offset.value = 8.0
	waypoint_offset.tooltip_text = "Écart angulaire du point de passage XYZ natif au plan du grand cercle ; aucun arrêt."
	waypoint_offset.value_changed.connect(func(_value: float) -> void:
		if local_3d_enabled.button_pressed and not busy:
			_recalculate())
	fixed.add_child(waypoint_offset)
	var native_note := _label("XYZ natif : contournement, poussée, dégagement et écart hors plan. Freinage/finale règlent seulement XY et grand cercle.")
	native_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	native_note.add_theme_color_override("font_color", COLOR_TEXT_MUTED)
	fixed.add_child(native_note)
	recalculate_button = Button.new()
	recalculate_button.text = "RECALCULER"
	recalculate_button.custom_minimum_size.y = 42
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


func _on_local_3d_toggled(_enabled: bool) -> void:
	if not busy and not recalculate_button.disabled:
		_recalculate()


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
	panel.custom_minimum_size.x = 300
	panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	panel.add_theme_stylebox_override("panel", _panel_style(COLOR_PANEL))
	var column := VBoxContainer.new()
	panel.add_child(column)
	column.add_child(_label("TRAJECTOIRE AFFICHÉE"))
	analyzed_profile = OptionButton.new()
	analyzed_profile.fit_to_longest_item = false
	analyzed_profile.item_selected.connect(func(index: int) -> void:
		state.selected_trajectory = index
		state.capture_active = false
		state.data_revision += 1
		state.current_sample = 0
		state.playing = false
		timeline.max_value = maxi(state.sample_count() - 1, 0)
		var selected_local: Dictionary = state.current_local_3d()
		var mode := "XY historique" if selected_local.is_empty() else "XYZ natif" if str(selected_local.get("source", "")) == "kernel_native_xyz_spline" else "grand cercle projeté"
		route_label.text = "%s → %s / %s ×%s" % [state.route_from, state.route_to, mode, state.time_rate()]
		_update_indicators()
		_update_timeline())
	column.add_child(analyzed_profile)
	right_tabs = TabContainer.new()
	right_tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.add_child(right_tabs)
	var attitude_tab := VBoxContainer.new()
	attitude_tab.name = "Cadrans"
	right_tabs.add_child(attitude_tab)
	var attitude_header := HBoxContainer.new()
	attitude_tab.add_child(attitude_header)
	attitude_source = _label("Orientation visuelle / horizon")
	attitude_source.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	attitude_header.add_child(attitude_source)
	var expand_attitude := Button.new()
	expand_attitude.text = "↗ Agrandir"
	expand_attitude.pressed.connect(_expand_attitude)
	attitude_header.add_child(expand_attitude)
	attitude_panel = AttitudePanel.new()
	attitude_panel.custom_minimum_size = Vector2(0, 0)
	attitude_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	attitude_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	attitude_panel.state = state
	attitude_tab.add_child(attitude_panel)
	inclination_readout = _label("Écart axe / vitesse : —")
	inclination_readout.tooltip_text = "Angle entre l'avant visuel et le déplacement relatif au sol. Au-delà de 90°, le déplacement est opposé à l'axe ; vérifier la phase avant de conclure à un départ arrière."
	inclination_readout.add_theme_color_override("font_color", COLOR_ACCENT)
	inclination_readout.add_theme_font_size_override("font_size", 16)
	attitude_tab.add_child(inclination_readout)
	var measures_scroll := ScrollContainer.new()
	measures_scroll.name = "Mesures"
	measures_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	right_tabs.add_child(measures_scroll)
	var measures := VBoxContainer.new()
	measures.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	measures_scroll.add_child(measures)
	measures.add_child(_label("MESURES À L’INSTANT DU CURSEUR"))
	live_values = Label.new()
	live_values.add_theme_font_size_override("font_size", 14)
	live_values.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	measures.add_child(live_values)
	var trace_button := Button.new()
	trace_button.text = "Décisions à cet instant"
	trace_button.pressed.connect(_show_decision_trace)
	measures.add_child(trace_button)
	var next_target := Button.new()
	next_target.text = "Changement de cible de roulis suivant"
	next_target.pressed.connect(_next_roll_target_change)
	measures.add_child(next_target)
	var info := Label.new()
	info.name = "IndicatorText"
	info.text = "Aucun recalcul"
	info.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	info.custom_minimum_size.x = 0
	info.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	info.add_theme_font_size_override("font_size", 13)
	measures.add_child(info)
	details = info
	details.hide()
	var decision_tab := ScrollContainer.new()
	decision_tab.name = "Décision"
	decision_tab.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	right_tabs.add_child(decision_tab)
	var decision_content := VBoxContainer.new()
	decision_content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	decision_tab.add_child(decision_content)
	decision_content.add_child(_label("MANŒUVRE SÉLECTIONNÉE"))
	decision_headline = _label("Sélectionner un bloc de manœuvre")
	decision_headline.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	decision_headline.add_theme_color_override("font_color", COLOR_ACCENT)
	decision_content.add_child(decision_headline)
	roll_decision_panel = RollDecisionPanel.new()
	roll_decision_panel.hide()
	decision_content.add_child(roll_decision_panel)
	var diagram_caption := _label("Roulis visuel · schéma")
	diagram_caption.tooltip_text = "Schéma de la consigne de roulis ; ne représente pas une attitude physique indépendante."
	decision_content.add_child(diagram_caption)
	decision_inspector = RichTextLabel.new()
	decision_inspector.bbcode_enabled = false
	decision_inspector.fit_content = true
	decision_inspector.scroll_active = false
	decision_inspector.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	decision_inspector.text = "Sélectionnez une consigne ou une règle dans le séquenceur.\nAttitude physique : indisponible."
	decision_content.add_child(decision_inspector)
	var technical_tab := VBoxContainer.new()
	technical_tab.name = "Trace brute"
	right_tabs.add_child(technical_tab)
	technical_tab.add_child(_label("TRACE BRUTE · provenance"))
	technical_inspector = RichTextLabel.new()
	technical_inspector.fit_content = false
	technical_inspector.scroll_active = true
	technical_inspector.size_flags_vertical = Control.SIZE_EXPAND_FILL
	technical_inspector.text = "Sélectionnez un événement pour examiner ses données brutes."
	technical_tab.add_child(technical_inspector)
	return panel


func _show_decision_trace() -> void:
	if state.sample_count() == 0:
		return
	var sample: Dictionary = state.playback_samples()[state.current_sample]
	var decisions: Dictionary = sample.get("pilot_decisions", {})
	var content := "Capture réelle · séquence %s\n\n%s" % [str(sample.get("sequence", "—")), JSON.stringify(decisions, "  ")] if state.capture_active else "Recalcul du noyau · segment %s\nRègles Godot rejouées sur la trajectoire recalculée (non observées en jeu).\nAttitude physique indisponible.\n\n%s" % [str(sample.get("segment_index", "—")), JSON.stringify(state.visual_frame(state.current_sample).get("decision_trace", {}), "  ")]
	if state.capture_active:
		var steering: Dictionary = decisions.get("steering", {})
		if not steering.has("roll_target_decision"):
			var derived := old_roll_criterion(steering)
			if not derived.is_empty():
				content += "\n\nCritère reconstitué depuis les vecteurs capturés (absent de la trace originale) :\n%s" % JSON.stringify(derived, "  ")
	var dialog := AcceptDialog.new()
	dialog.title = "Décisions de pilotage — instant sélectionné"
	dialog.dialog_text = content
	add_child(dialog)
	dialog.popup_centered(Vector2i(700, 500))
	dialog.confirmed.connect(dialog.queue_free)


static func old_roll_criterion(steering: Dictionary) -> Dictionary:
	var aim: Array = steering.get("aim_after_xy", [])
	var down: Array = steering.get("down_xy", [])
	if aim.size() != 2 or down.size() != 2:
		return {}
	var forward := Vector2(float(aim[0]), float(aim[1])).normalized()
	var body := Vector2(float(down[0]), float(down[1]))
	var left := forward.cross(body)
	var threshold := body.length() * Windshield.LEVEL
	return {"cross_scene": left, "threshold_scene": threshold,
		"reason": "horizon_deadband_hold" if absf(left) <= threshold else "body_on_left" if left > 0.0 else "body_on_right",
		"target_in_capture_deg": steering.get("roll_target_deg")}


## Works on both current captures and older ones whose per-frame motion flag missed the order.
func _next_roll_target_change() -> void:
	if not state.capture_active:
		status.text = "Importer une capture réelle pour parcourir les décisions de roulis"
		return
	var samples: Array = state.playback_samples()
	var index := next_roll_target_change(samples, state.current_sample)
	if index >= 0:
		var current: Dictionary = samples[index]
		var previous: Dictionary = samples[index - 1]
		var steering: Dictionary = current.get("pilot_decisions", {}).get("steering", {})
		var before: Dictionary = previous.get("pilot_decisions", {}).get("steering", {})
		state.current_sample = index
		state.playing = false
		_update_timeline()
		status.text = "Cible de roulis %s° → %s° · image %s · %.3f s" % [
			str(before.get("roll_target_deg", "—")), str(steering.get("roll_target_deg", "—")),
			str(current.get("sequence", index)), state.current_real_seconds(current)]
		return
	status.text = "Aucun autre changement de cible de roulis dans cette capture"


static func next_roll_target_change(samples: Array, from_index: int) -> int:
	for index in range(maxi(from_index + 1, 1), samples.size()):
		var steering: Dictionary = samples[index].get("pilot_decisions", {}).get("steering", {})
		var before: Dictionary = samples[index - 1].get("pilot_decisions", {}).get("steering", {})
		if steering.get("roll_target_changed", false) or (steering.has("roll_target_deg") \
				and before.has("roll_target_deg") \
				and float(steering.roll_target_deg) != float(before.roll_target_deg)):
			return index
	return -1


func _update_live_values() -> void:
	if live_values == null or state.sample_count() == 0:
		return
	var sample: Dictionary = state.playback_samples()[state.current_sample]
	var velocity: Variant = state.surface_speed(sample, state.current_diagnostic(), state.capture_active)
	var source := "Caméra capturée" if state.capture_active and state.view_mode == "cockpit" else "Vaisseau visuel capturé" if state.capture_active else "Caméra estimée"
	var diagnostic: Dictionary = state.current_diagnostic()
	var local: Dictionary = state.current_local_3d()
	if attitude_source != null:
		attitude_source.text = "Quaternion de guidage cinématique du noyau" if not local.is_empty() else "Orientation visuelle / horizon"
	var acceleration := "—"
	var segments: Array = diagnostic.get("segments", [])
	var segment_index := int(sample.get("segment_index", -1))
	if not state.capture_active and segment_index >= 0 and segment_index < segments.size():
		var segment: Dictionary = segments[segment_index]
		acceleration = "%.2f" % (Vector2(float(segment.thrust_x_nm_s2), float(segment.thrust_y_nm_s2)).length() / 1.0e9)
	if not local.is_empty():
		var a: Array = sample.acceleration_xyz_m_s2
		acceleration = "%.2f" % Vector3(float(a[0]), float(a[1]), float(a[2])).length()
	var attitude: Array = state.displayed_attitude_frame(state.current_sample).get("angles", [])
	var yaw := "—" if attitude.size() < 3 or attitude[2] == null else "%.1f°" % float(attitude[2])
	var inclination := _current_inclination(sample)
	if inclination_readout != null:
		inclination_readout.text = "Écart axe / vitesse : %s" % inclination
	if not local.is_empty():
		var p: Array = sample.position_xyz_m
		var dest: Array = local.arrival_xyz_m
		var distance := Vector3(float(p[0]) - float(dest[0]), float(p[1]) - float(dest[1]), float(p[2]) - float(dest[2])).length()
		var attitude_frame: Dictionary = state.displayed_attitude_frame(state.current_sample)
		var longitudinal: Variant = null
		var reverse := "indéterminée"
		var ground: Array = sample.get("ground_velocity_xyz_m_s", [])
		if attitude_frame.has("basis") and ground.size() == 3:
			var forward: Vector3 = -attitude_frame.basis.z.normalized()
			var surface_velocity := Vector3(float(ground[0]), float(ground[2]), -float(ground[1]))
			if surface_velocity.length() >= 1.0e-6:
				longitudinal = forward.dot(surface_velocity)
				reverse = "oui" if float(longitudinal) < -1.0e-6 else "non"
		live_values.text = "NOYAU XYZ · %s\nVitesse relative surface %.1f m/s · Alt. %.3f m\nLongitudinale signée %s m/s · Marche arrière %s\nAccélération XYZ %s m/s²\nDistance arrivée %.0f m\nPhase %s · segment %s\nRéel %.1f s · simulé %.1f s\nAttitude : quaternion cinématique du noyau\nCaméra fixe au vaisseau ; dynamique de couple absente" % [
			str(state.trajectories[state.selected_trajectory].get("profile_id", "—")), float(velocity),
			float(sample.altitude_m), "—" if longitudinal == null else "%.3f" % float(longitudinal), reverse,
			acceleration, distance, str(sample.get("phase", "—")), str(sample.segment_index),
			state.current_real_seconds(sample), state.elapsed_ms(sample) / 1000.0]
		return
	live_values.text = "%s\nSurface %s m/s · Alt. %s m\nAccélération %s m/s²\nInclinaison %s · Lacet %s\nDistance restante : %s m\nPhase : %s · Segment %s\nRéel %.1f s · Sim. %.1f s\nLongitudinale : — · Arrière : non évalué" % [source, "—" if velocity == null else "%.1f" % velocity, str(sample.get("altitude_m", "—")), acceleration, inclination, yaw, str(sample.get("remaining_distance_m", "—")), str(sample.get("phase", "—")), str(sample.get("segment_index", "—")), state.current_real_seconds(sample), state.elapsed_ms(sample) / 1000.0]


func _current_inclination(sample: Dictionary) -> String:
	if not state.current_local_3d().is_empty():
		var frame: Dictionary = state.displayed_attitude_frame(state.current_sample)
		var ground: Array = sample.get("ground_velocity_xyz_m_s", [])
		if not frame.has("basis") or ground.size() != 3:
			return "—"
		var forward: Vector3 = -frame.basis.z.normalized()
		var velocity := Vector3(float(ground[0]), float(ground[2]), -float(ground[1]))
		if velocity.length() < 1.0e-6:
			return "—"
		return "%.1f°" % rad_to_deg(acos(clampf(forward.dot(velocity.normalized()), -1.0, 1.0)))
	if state.capture_active:
		var forward_xy: Array = sample.get("forward_physical_xy", [])
		var velocity_xy: Array = sample.get("ground_velocity_xy_m_s", [])
		if forward_xy.size() == 2 and velocity_xy.size() == 2:
			var forward := Vector2(float(forward_xy[0]), float(forward_xy[1]))
			var velocity := Vector2(float(velocity_xy[0]), float(velocity_xy[1]))
			if forward.length() >= 1.0e-6 and velocity.length() >= 1.0e-6:
				return "%.1f°" % absf(rad_to_deg(forward.angle_to(velocity)))
		return "—"
	var frame: Dictionary = state.displayed_attitude_frame(state.current_sample)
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
	status.text = "Calcul XYZ 3D en cours…" if local_3d_enabled.button_pressed else "Calcul XY 2D en cours…"
	recalculate_button.disabled = true
	local_3d_enabled.disabled = true
	var selected := {"id": profile_id.text, "clearance_percent": int(clearance.value),
		"transit_profile_id": str(transit_profile.get_selected_metadata().id),
		"transit_acceleration_mm_s2": int(transit_profile.get_selected_metadata().acceleration),
		"braking_distance_nm": int(brake_distance.value * 1000.0) * 1000000000,
		"final_distance_nm": int(final_distance.value) * 1000000000,
		"final_entry_speed_um_s": int(final_speed.value * 1000000.0),
		"held_thrust_tenths": int(held_thrust.value / 10.0),
		"departure_calibration": {"lift_height_m": int(lift_height.value),
			"lift_duration_ms": int(lift_duration.value * 1000.0),
			"hover_duration_ms": int(hover_duration.value * 1000.0)},
		"initial_heading_relative_deg": initial_heading.value if initial_heading_override.button_pressed else 0.0,
		"angular_velocity_limit_deg_s": turn_limit.value,
		"angular_acceleration_limit_deg_s2": angular_gain.value}
	state.steering_experiment = {"orientation_start_ms": int(orientation_start.value * 1000.0),
		"target_offset_deg": target_offset.value, "turn_limit_deg_s": turn_limit.value,
		"angular_gain_deg_s2": angular_gain.value, "turn_direction": turn_direction.selected,
		"turn_window_real_s": departure_turn_window.value}
	if turn_direction.selected == 2:
		state.steering_experiment.turn_direction = -1
	if roll_override.button_pressed:
		state.steering_experiment.roll_target_deg = roll_target.value
	if heading_override.button_pressed:
		state.steering_experiment.target_heading_relative_deg = expected_heading.value
	if initial_heading_override.button_pressed:
		state.steering_experiment.initial_heading_relative_deg = initial_heading.value
	state.pending_request_id = bridge.request({"op": "recalculate", "from": _selected_place(from_field),
		"to": _selected_place(to_field), "departure_ms": 1926840000, "acceleration_mm_s2": 9810,
		"sample_step_ms": 1000, "local_3d": local_3d_enabled.button_pressed,
		"waypoint_offset_deg": waypoint_offset.value,
		"profiles": [{"id": "historical-default"}, selected]})


func _on_response(response: Dictionary) -> void:
	var response_id := int(response.get("id", -1))
	if response_id == catalog_request_id:
		if response.get("ok", false):
			_populate_places(response.get("result", {}).get("places", []))
			status.text = "Calibrateur Rust prêt"
			recalculate_button.disabled = false
			local_3d_enabled.disabled = false
		else:
			_on_error(str(response.get("error", "Catalogue indisponible")))
		catalog_request_id = -1
		return
	if response_id != state.pending_request_id:
		return
	busy = false
	recalculate_button.disabled = false
	local_3d_enabled.disabled = false
	if not response.get("ok", false):
		_on_error(str(response.get("error", "Erreur inconnue")))
		return
	state.set_result(response.result)
	var local_index := -1
	for index in state.trajectories.size():
		var candidate: Dictionary = state.trajectories[index].get("local_3d", {})
		if str(candidate.get("source", "")) == "kernel_native_xyz_spline" and float(candidate.get("waypoint_offset_deg", 1.0)) == 0.0:
			local_index = index
		elif local_index < 0 and not candidate.is_empty():
			local_index = index
	if state.trajectories.size() > 1:
		state.selected_trajectory = local_index if local_3d_enabled.button_pressed and local_index >= 0 else 1
		state.data_revision += 1
	analyzed_profile.clear()
	analyzed_profile.disabled = false
	for trajectory: Dictionary in state.trajectories:
		analyzed_profile.add_item(str(trajectory.get("profile_id", "—")))
	analyzed_profile.select(state.selected_trajectory)
	route_label.text = "%s → %s  / %s ×%s" % [response.result.get("from", "—"), response.result.get("to", "—"), "XYZ NATIF" if local_index >= 0 else "XY 2D", state.time_rate()]
	status.text = "XYZ natif direct · choisir « point de passage » ou « grand cercle » pour comparer" if local_index >= 0 else "2D XY · %d trajectoires" % state.trajectories.size()
	if local_3d_enabled.button_pressed and local_index < 0:
		status.text = "3D absente : reconstruire navigation_calibrator dans ce worktree"
	elif local_index < 0 and state.trajectories.size() > 1 and not bool(state.trajectories[1].get("departure_calibration_applied", false)):
		status.text = "Recalcul terminé · dégagement expérimental inapplicable à cette route"
	timeline.max_value = max(state.sample_count() - 1, 0)
	_update_timeline()
	_update_indicators()


func _on_error(message: String) -> void:
	busy = false
	if recalculate_button != null:
		recalculate_button.disabled = false
	if local_3d_enabled != null:
		local_3d_enabled.disabled = false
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
	lift_height.value = 30.0
	lift_duration.value = 11.0
	hover_duration.value = 0.0
	orientation_start.value = 0.0
	departure_turn_window.value = 7.0
	target_offset.value = 0.0
	heading_override.button_pressed = false
	expected_heading.value = 0.0
	turn_limit.value = 30.0
	angular_gain.value = 15.0
	turn_direction.select(0)
	roll_override.button_pressed = false
	roll_target.value = 0.0
	initial_heading_override.button_pressed = false
	initial_heading.set_value_no_signal(0.0)
	profile_id.text = "15-150"
	transit_profile.select(0)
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
	route_label.text = "%s → %s / ×%s" % [flight.get("from", "—"), flight.get("to", "—"), state.time_rate()]
	for i in from_field.item_count:
		if from_field.get_item_text(i) == str(flight.get("from", "")):
			from_field.select(i)
			_refresh_destinations()
			break
	for i in to_field.item_count:
		if to_field.get_item_text(i) == str(flight.get("to", "")):
			to_field.select(i)
			break
	var captured_profile := str(flight.get("ground_profile_id", ""))
	if captured_profile.is_empty():
		captured_profile = "historique / identifiant absent"
	analyzed_profile.clear()
	analyzed_profile.add_item("CAPTURE · " + captured_profile)
	analyzed_profile.disabled = true
	status.text = "Rejeu de capture · " + captured_profile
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
	var local: Dictionary = state.current_local_3d()
	if not local.is_empty():
		var error: Array = local.endpoint_error_m
		var native := str(local.get("source", "")) == "kernel_native_xyz_spline"
		var d1_s := float(local.get("departure_lift_duration_ms", 0.0)) / 1000.0
		var d2_s := float(local.get("alignment_duration_ms", 0.0)) / 1000.0
		var d3_s := float(local.get("departure_transition_duration_ms", 0.0)) / 1000.0
		var d4_s := maxf((float(local.duration_ms) / 1000.0) - d1_s - d2_s - d3_s, 0.0)
		label.text = "Profil analysé : %s\nSOURCE : %s · plafond expérimental %.2f m/s²\nD1 %.2f s · D2 %.2f s · D3 %.2f s · D4 %.2f s\nDurée réelle %.2f s · simulée %.2f s\nLongueur %.1f km\nAltitude min brute %.6f m\nErreur départ/arrivée %.3f / %.3f m\nAccélération max %.3f / %.3f m/s²\nÉcart au plan initial %.1f km · accélération latérale %.3f m/s²\nCaméra guidée ; attitude physique indisponible" % [
			str(state.trajectories[state.selected_trajectory].get("profile_id", "—")),
			"XYZ natif" if native else "XY projeté sur grand cercle",
			float(local.get("acceleration_limit_m_s2", 0.0)), d1_s, d2_s, d3_s, d4_s,
			float(local.duration_ms) / (1000.0 * state.time_rate()), float(local.duration_ms) / 1000.0,
			float(local.length_m) / 1000.0, float(local.minimum_altitude_m),
			float(error[0]), float(error[1]), float(local.maximum_acceleration_m_s2),
			float(local.get("acceleration_limit_m_s2", 9.81)),
			float(local.get("maximum_cross_track_m", 0.0)) / 1000.0,
			float(local.get("maximum_lateral_acceleration_m_s2", 0.0))]
		return
	var body: Dictionary = diagnostic.get("body", {})
	label.text = "Profil analysé : %s\nDurée réelle : %.2f s\nDurée simulée : %.2f s\nSegments : %d\nAltitude min : %s m\nDébut freinage (sim.) : %.2f s\n\nOrientation physique : indisponible" % [
		str(state.trajectories[state.selected_trajectory].get("profile_id", "—")), float(diagnostic.get("duration_ms", 0)) / (1000.0 * state.time_rate()),
		float(diagnostic.get("duration_ms", 0)) / 1000.0, diagnostic.get("segments", []).size(),
		minimum_altitude(diagnostic),
		float(diagnostic.get("braking_elapsed_ms", 0)) / 1000.0]
	var metrics: Dictionary = state.departure_metrics()
	if not metrics.is_empty():
		label.text += "\n\nMontée initiale (< 10 km)\nMarche arrière rejouée : %.2f s réel · %.2f m\nVitesse arrière max : %.3f m/s\nMinimum signé brut : %.4f m/s\nÀ confirmer en vol réel" % [
			float(metrics.reverse_real_s), float(metrics.reverse_distance_m),
			float(metrics.maximum_reverse_m_s), float(metrics.minimum_signed_m_s)]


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
	detail.add_theme_font_size_override("font_size", 14)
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
	label.add_theme_font_size_override("font_size", 15)
	parent.add_child(label)
	var field := LineEdit.new()
	field.text = value
	field.custom_minimum_size.y = 40
	field.add_theme_font_size_override("font_size", 17)
	field.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(field)
	return field


func _place_selector(parent: VBoxContainer, label_text: String) -> OptionButton:
	var label := _label(label_text)
	label.add_theme_font_size_override("font_size", 15)
	parent.add_child(label)
	var field := OptionButton.new()
	field.text = "Chargement des lieux…"
	field.custom_minimum_size.y = 40
	field.add_theme_font_size_override("font_size", 17)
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
	label.add_theme_font_size_override("font_size", 15)
	parent.add_child(label)
	var field := SpinBox.new()
	field.min_value = minimum
	field.max_value = maximum
	field.value = value
	field.step = 1.0
	field.custom_minimum_size.y = 40
	field.get_line_edit().add_theme_font_size_override("font_size", 17)
	parent.add_child(field)
	return field


func _on_graph_selected(index: int) -> void:
	state.graph_mode = graph_mode.get_item_text(index)
