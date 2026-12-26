extends SceneTree
## Acceptance tests of the system map (specs/noyau/carte-affichage.md,
## specs/noyau/carte-paliers-de-detail.md and specs/noyau/carte-textures.md,
## section 5).
## Every export is built here with obviously fictitious bodies and values.
## Run: godot --headless --path tools/system_map --script res://tests/run_tests.gd

const Texts := preload("res://scripts/texts.gd")
const ExportLoader := preload("res://scripts/export_loader.gd")
const MapState := preload("res://scripts/map_state.gd")
const MapView := preload("res://scripts/map_view.gd")
const World := preload("res://scripts/world.gd")
const MapCanvas := preload("res://scripts/map_canvas.gd")
const Orbit := preload("res://scripts/orbit.gd")
const Calendar := preload("res://scripts/calendar.gd")
const Listing := preload("res://scripts/listing.gd")
const BodySheet := preload("res://scripts/body_sheet.gd")
const Distances := preload("res://scripts/distances.gd")
const Main := preload("res://scripts/main.gd")
const History := preload("res://scripts/history.gd")
const HistoryLoader := preload("res://scripts/history_loader.gd")
const Detail := preload("res://scripts/detail.gd")
const Traffic := preload("res://scripts/traffic.gd")
const Orientation := preload("res://scripts/orientation.gd")
const Surfaces := preload("res://scripts/surfaces.gd")
const Globe := preload("res://scripts/globe.gd")

const SMALL_TYPES := [
	"asteroid", "near_earth_asteroid", "comet", "jupiter_trojan", "trans_neptunian",
]
## Kilometres in an astronomical unit, for the fixtures of the detail tiers.
const AU_KM := 149597870.7
## Radius that makes a body sized without ever showing as a disc.
const SPECK_KM := 1e-8
const TESTS := [
	"test_refusals", "test_positions", "test_dates", "test_opening", "test_markers",
	"test_navigation", "test_orbits", "test_search", "test_filters", "test_sheet",
	"test_distances", "test_texts", "test_world_refusals", "test_world_list",
	"test_world_markers", "test_holding_vessels", "test_real_sizes", "test_scale_bar", "test_framing",
	"test_true_size", "test_default_orbits", "test_work_budget", "test_names",
	"test_fact_filters", "test_fact_click", "test_station_values", "test_station_curves",
	"test_history_bounds", "test_history_refusals", "test_without_history",
	"test_dashboard_panel", "test_vessel_dashboard", "test_docked_click",
	"test_tiers", "test_reach", "test_kept_budget", "test_computed_positions",
	"test_always_kept", "test_detail_mention", "test_estimated_size",
	"test_traffic_refusals", "test_traffic_places", "test_tracks", "test_follow",
	"test_chosen_facts", "test_departure_buttons", "test_flight_tiles", "test_step_labels",
	"test_rotation_export", "test_orientation", "test_earth_at_noon", "test_surface_choice",
	"test_generic_families", "test_globe", "test_discs_change_nothing", "test_surface_sheet",
	"test_lighting",
]
## Epoch of the hand-computed positions.
const HAND_EPOCH := 2000000.5
## 2000-01-01 at 00:00.
const VIEW_EPOCH := 2451544.5
const SIZE := Vector2(800, 600)

var texts := Texts.new()
var folder: DirAccess
var written := 0
## World export of the next opening; empty for none.
var world_file := ""
## History file of the next opening; empty for none.
var history_file := ""
## Texture catalog of the next opening; empty for the project's own.
var textures_file := ""
var app: Control
var failures: Array[String] = []


func _initialize() -> void:
	_run()


func _run() -> void:
	await process_frame
	root.size = Vector2i(1400, 900)
	folder = DirAccess.create_temp("system_map_tests")
	for test in TESTS:
		var finished: Variant = await call(test)
		if finished != true:
			failures.append("interrupted")
		if not failures.is_empty():
			printerr("FAILED %s\n  %s" % [test, "\n  ".join(failures)])
			_close()
			quit(1)
			return
		print("ok ", test)
	_close()
	print("system_map tests: OK")
	quit(0)


# CAR-T01
func test_refusals() -> bool:
	var missing: String = folder.get_current_dir().path_join("absent.json")
	await _refused(missing, "refusal.file_missing", {"path": missing})
	await _refused(_write_raw("{\n\"corps\": ,\n}"), "refusal.invalid_json", {"line": 2})

	var data := _view_data()
	data.version_format = 1
	await _refused(_write(data), "refusal.format_version", {"version": 1.0})

	data = _view_data()
	_body(data, "zz_alpha").centre = "zz_nowhere"
	await _refused(_write(data), "refusal.unknown_centre",
			{"body": "zz_alpha", "centre": "zz_nowhere"})

	data = _view_data()
	_body(data, "zz_alpha").centre = "zz_moon"
	await _refused(_write(data), "refusal.centre_cycle", {"body": "zz_alpha"})

	data = _view_data()
	_body(data, "zz_beta").orbit.epoch_jd_tdb = VIEW_EPOCH + 1
	await _refused(_write(data), "refusal.planet_epochs", {"body": "zz_beta"})

	data = _view_data()
	_body(data, "zz_alpha").type = "asteroid"
	_body(data, "zz_beta").type = "asteroid"
	await _refused(_write(data), "refusal.no_planet", {})

	data = _view_data()
	_body(data, "zz_star").orbit = _orbit(5, 0)
	await _refused(_write(data), "refusal.star_count", {"count": 0})

	data = _view_data()
	data.corps.append({"id": "zz_second_star", "type": "star"})
	await _refused(_write(data), "refusal.star_count", {"count": 2})

	data = _view_data()
	_body(data, "zz_rock").erase("orbit")
	await _refused(_write(data), "refusal.missing_orbit", {"body": "zz_rock"})

	data = _view_data()
	_body(data, "zz_rock").type = "zz_kind"
	await _refused(_write(data), "refusal.body_type", {"body": "zz_rock", "type": "zz_kind"})

	data = _view_data()
	_body(data, "zz_rock").orbit.frame = "zz_frame"
	await _refused(_write(data), "refusal.orbit_frame",
			{"body": "zz_rock", "frame": "zz_frame"})

	data = _view_data()
	data.constantes = []
	await _refused(_write(data), "refusal.au_missing", {})

	data = _view_data()
	_body(data, "zz_rock").orbit.erase("a_km")
	await _refused(_write(data), "refusal.invalid_field", {"field": "zz_rock.orbit.a_km"})

	data = _view_data()
	for type in SMALL_TYPES:
		data.corps.append(_small("zz_" + type, type, _orbit(25000, data.corps.size() * 20)))
	await _open(data)
	var expected: Array = data.corps.map(func(body: Dictionary) -> String: return body.id)
	expected.sort()
	expect(app.refusal_label == null, "a valid export is refused")
	expect(app.state != null and Array(app.state.model.ids) == expected, "bodies are missing")
	var listed := _listed()
	listed.sort()
	expect(listed == expected, "the list misses bodies: %s" % [listed])

	expect(Main.path_from_arguments(PackedStringArray(["--export", "/zz/e.json"])) == "/zz/e.json",
			"--export is ignored")
	var repository: String = ProjectSettings.globalize_path("res://").path_join("../..").simplify_path()
	expect(Main.path_from_arguments(PackedStringArray())
			== repository.path_join("data/astronomy/map_export.json"), "wrong default path")
	return true


# CAR-T02
func test_positions() -> bool:
	var model := _load(_hand_data())
	var cases := [
		["zz_circle", 0.0, [1000.0, 0.0, 0.0]],
		["zz_circle", 90.0, [0.0, 1000.0, 0.0]],
		["zz_circle", -90.0, [0.0, -1000.0, 0.0]],
		["zz_ellipse", 0.0, [-1000.0, 1732.0508075688772, 0.0]],
		["zz_sharp", 0.0, [-400.0, 377.4917217635375, 0.0]],
		["zz_tilted", 0.0, [-500.0, 0.0, 866.0254037844386]],
		["zz_up", 90.0, [0.0, 0.0, 1000.0]],
		["zz_moon", 0.0, [990.0, 0.0, 0.0]],
		["zz_late", 0.0, [1000.0, 10.0, 0.0]],
		["zz_star", 12345.0, [0.0, 0.0, 0.0]],
	]
	for case in cases:
		var found := Orbit.position(model, case[0], HAND_EPOCH + case[1])
		for axis in 3:
			expect(absf(found[axis] - case[2][axis]) < 1e-6, "%s at %+d d: %s instead of %s"
					% [case[0], case[1], found, case[2]])
	return true


# CAR-T03
func test_dates() -> bool:
	expect(Calendar.to_jd(Calendar.parse("2000-01-01")) == 2451544.5, "wrong Julian day")
	expect(Calendar.to_jd(Calendar.parse("1858-11-17")) == 2400000.5, "wrong Julian day")
	for invalid in ["2001-02-29", "2001-13-01", "2001-1-01", "abc", "", "2001-00-10", "2001-04-00"]:
		expect(Calendar.parse(invalid).is_empty(), "accepted date: " + invalid)

	await _open(_view_data())
	app.date_edit.text_submitted.emit("2001-01-31")
	expect(app.state.date_text() == "2001-01-31" and app.date_error.text.is_empty(),
			"typed date ignored")
	app.date_edit.text_submitted.emit("2001-02-30")
	expect(app.state.date_text() == "2001-01-31", "an invalid input changes the date")
	expect(app.date_edit.text == "2001-01-31", "the displayed date changed")
	expect(app.date_error.text == texts.text("ui.date_invalid"), "invalid input not signalled")
	expect(app.state.jd == Calendar.to_jd(Calendar.parse("2001-01-31")), "not at 00:00")

	app.date_edit.text_submitted.emit("2000-01-01")
	expect(not app.state.playing and app.state.speed() == 1000, "does not open paused at 1000")
	expect(app.play_button.text == texts.text("ui.play"), app.play_button.text)
	app._process(5.0)
	expect(app.state.jd == 2451544.5, "the time flows while paused")

	for case in [[0.0, 1, "×1"], [1.38, 24, "×24"], [3.0, 1000, "×1 000"],
			[7.0, 10000000, "×10 000 000"], [9.0, 10000000, "×10 000 000"]]:
		app.speed_slider.value = case[0]
		expect(app.state.speed() == case[1] and app.speed_label.text == case[2],
				"slider %s gives %s" % [case[0], app.speed_label.text])

	# 86 400 s at 1: one real second is one displayed second.
	app.speed_slider.value = 3.0
	app.play_button.pressed.emit()
	expect(app.state.playing and app.play_button.text == texts.text("ui.pause"), "not playing")
	app.state.jd = 2451544.5
	app.state.advance(90.0)
	app._refresh()
	expect(absf(app.state.jd - (2451544.5 + 90000.0 / 86400.0)) < 1e-6, "wrong advance")
	app.play_button.pressed.emit()
	var stopped: float = app.state.jd
	app._process(5.0)
	expect(app.state.jd == stopped, "the pause does not stop the time")
	expect(app.date_edit.text == "2000-01-02" and app.clock_label.text == "01:00",
			"shown: %s %s" % [app.date_edit.text, app.clock_label.text])

	app.date_edit.text_submitted.emit(Calendar.format(Calendar.from_jd(app.state.opening_jd + 2)))
	app.state.jd += 61.0 / 1440.0
	app._refresh()
	expect(app.elapsed_label.text == "·   temps du monde +2 j 01:01", app.elapsed_label.text)
	app.state.jd = app.state.opening_jd - 1.0 / 1440.0
	app._refresh()
	expect(app.elapsed_label.text == "·   temps du monde -0 j 00:01"
			and app.clock_label.text == "23:59", app.elapsed_label.text)

	app.date_edit.text_submitted.emit("9999-12-31")
	app.speed_slider.value = 7.0
	app.play_button.pressed.emit()
	app._process(100.0)
	expect(not app.state.playing and app.state.date_text() == "9999-12-31"
			and app.clock_label.text == "23:59", "does not stop at the last year")
	expect(app.date_error.text.is_empty(), "the error message stays")
	return true


# CAR-T04
func test_opening() -> bool:
	var data := _view_data()
	for body in data.corps:
		if body.has("orbit"):
			body.orbit.epoch_jd_tdb = 2451545.25
	await _open(data)
	expect(app.date_edit.text == "2000-01-01", "opens at " + app.date_edit.text)
	expect(app.state.jd == 2451544.5, "does not open at 00:00")
	expect(_sheet_value("group.orbit", "label.epoch_offset") == "", "the star has an offset")
	app.state.activate("zz_alpha", false)
	expect(_sheet_value("group.orbit", "label.epoch_offset") == "-0.75", "wrong offset")

	data = _view_data()
	_body(data, "zz_rock").orbit.epoch_jd_tdb = VIEW_EPOCH - 10
	_body(data, "zz_moon").orbit.epoch_jd_tdb = VIEW_EPOCH + 10
	await _open(data)
	for case in [["zz_alpha", "+0"], ["zz_rock", "+10"], ["zz_moon", "-10"]]:
		app.state.activate(case[0], false)
		var found := _sheet_value("group.orbit", "label.epoch_offset")
		expect(found == case[1], "offset of %s: %s" % [case[0], found])
	return true


# CAR-T05
func test_markers() -> bool:
	var data := _view_data()
	data.corps.append(_sized(_satellite("zz_hidden", "zz_alpha", _orbit(0.001, 0)), SPECK_KM))
	data.corps.append(_small("zz_ice", "trans_neptunian", _orbit(30000, 200)))
	data.corps.append(_small("zz_tail", "comet", _orbit(30000, 230)))
	for id in ["zz_twin_b", "zz_twin_a"]:
		data.corps.append({"id": id, "type": "asteroid", "centre": "zz_star",
				"name": id, "orbit": _orbit(12000, 45)})
	var state := MapState.new(_load(data))
	_show_every_body(state)
	var diameters := {"star": 24.0, "planet": 14.0, "satellite": 9.0, "asteroid": 5.0,
			"comet": 5.0, "trans_neptunian": 5.0}
	for centred in ["zz_star", "zz_alpha", "zz_moon", "zz_rock"]:
		state.activate(centred, false)
		for distance in [0.00001, 0.001, 1.0, 80.0, 200.0]:
			state.distance_au = distance
			var markers := MapView.markers(state, SIZE)
			expect(markers.any(func(m: Dictionary) -> bool: return m.id == centred),
					"%s has no marker at %s au" % [centred, distance])
			for marker in markers:
				expect(marker.diameter == diameters[marker.type],
						"%s: diameter %s at %s au" % [marker.id, marker.diameter, distance])

	state.activate("zz_star", false)
	state.distance_au = 80.0
	state.small_body_names = true
	var found := MapView.markers(state, SIZE)
	var planet := _marker(found, "zz_alpha")
	expect(MapView.pick(found, _marker(found, "zz_hidden").position) == "zz_alpha",
			"the covered satellite gets the click")
	expect(planet.name_shown and not _marker(found, "zz_hidden").name_shown,
			"the covered name is shown")
	expect(MapView.pick(found, _marker(found, "zz_twin_b").position) == "zz_twin_a",
			"the first identifier does not get the click")
	expect(_marker(found, "zz_twin_a").name_shown and not _marker(found, "zz_twin_b").name_shown,
			"wrong name hidden between two asteroids")
	var order := found.map(func(m: Dictionary) -> int:
		return state.settings.type_priority.find(m.type))
	var sorted := order.duplicate()
	sorted.sort()
	expect(order == sorted, "markers are not ordered by type priority")
	state.click(planet.position, false, SIZE)
	expect(state.selected_id == "zz_alpha", "the click does not select the front body")
	return true


# CAR-T06
func test_navigation() -> bool:
	await _open(_view_data())
	var state: RefCounted = app.state
	var canvas: Control = app.canvas
	expect(canvas.size.x > 300 and canvas.size.y > 300, "view too small: %s" % canvas.size)
	expect(state.selected_id == "zz_star" and state.measured_id.is_empty(), "wrong opening")
	expect(state.distance_au == 80.0 and state.pitch_deg > 0.0, "wrong opening camera")
	_expect_centred("zz_star")

	_click(_marker(MapView.markers(state, canvas.size), "zz_beta").position, false)
	expect(state.selected_id == "zz_beta", "the click on a marker does not select")
	_expect_centred("zz_beta")
	expect(_selected_rows() == ["zz_beta"], "the list does not follow the selection")

	_click_row("zz_alpha", false)
	expect(state.selected_id == "zz_alpha", "the click in the list does not select")
	_expect_centred("zz_alpha")

	var before := Orbit.position(state.model, "zz_alpha", state.jd)
	app.state.jd += 31.0
	app._refresh()
	expect(Orbit.position(state.model, "zz_alpha", state.jd) != before, "the body did not move")
	_expect_centred("zz_alpha")
	app.date_edit.text_submitted.emit("2003-07-09")
	_expect_centred("zz_alpha")

	var view := _view_state()
	_click(Vector2(2, 2), false)
	_click(Vector2(2, 2), true)
	expect(_view_state() == view, "a click in the void changes something")

	app.date_edit.text_submitted.emit("2000-01-01")
	_click(_marker(MapView.markers(state, canvas.size), "zz_moon").position, true)
	expect(state.measured_id == "zz_moon" and state.selected_id == "zz_alpha",
			"Shift+click on a marker does not only measure")
	_hold_shift(true)
	_click_row("zz_rock", true)
	_hold_shift(false)
	expect(state.measured_id == "zz_rock" and state.selected_id == "zz_alpha",
			"Shift+click in the list does not only measure")

	var yaw: float = state.yaw_deg
	var pitch: float = state.pitch_deg
	var start: Vector2 = _marker(MapView.markers(state, canvas.size), "zz_moon").position
	_button(MOUSE_BUTTON_LEFT, true, start, false)
	var motion := InputEventMouseMotion.new()
	motion.position = start + Vector2(40, 20)
	motion.relative = Vector2(40, 20)
	canvas._gui_input(motion)
	_button(MOUSE_BUTTON_LEFT, false, motion.position, false)
	expect(state.yaw_deg != yaw and state.pitch_deg != pitch, "dragging does not rotate")
	expect(state.selected_id == "zz_alpha" and state.measured_id == "zz_rock",
			"dragging selects")
	_expect_centred("zz_alpha")

	var distance: float = state.distance_au
	_button(MOUSE_BUTTON_WHEEL_UP, true, start, false)
	expect(state.distance_au < distance, "wheel up does not move closer")
	_button(MOUSE_BUTTON_WHEEL_DOWN, true, start, false)
	expect(is_equal_approx(state.distance_au, distance), "wheel down does not move away")
	for _step in 300:
		_button(MOUSE_BUTTON_WHEEL_UP, true, start, false)
	expect(state.distance_au == 0.00001, "lower zoom bound: %s" % state.distance_au)
	_expect_centred("zz_alpha")
	for _step in 300:
		_button(MOUSE_BUTTON_WHEEL_DOWN, true, start, false)
	expect(state.distance_au == 200.0, "upper zoom bound: %s" % state.distance_au)
	_expect_centred("zz_alpha")
	return true


# CAR-T07
func test_orbits() -> bool:
	var data := _view_data()
	_body(data, "zz_alpha").orbit = _orbit(10000, 33, 0.4, 20, 40, 50)
	var model := _load(data)
	var state := MapState.new(model)
	_show_every_body(state)
	for id in ["zz_alpha", "zz_moon", "zz_rock"]:
		for jd in [VIEW_EPOCH, VIEW_EPOCH + 1234.0]:
			var line := Orbit.line(model.bodies[id].orbit, jd, 180)
			expect(line.size() == 181 * 3, "wrong number of points")
			var at := Orbit.position(model, id, jd)
			var parent := Orbit.position(model, model.bodies[id].centre, jd)
			for axis in 3:
				expect(absf(line[90 * 3 + axis] - (at[axis] - parent[axis])) < 1e-6,
						"the line of %s misses the body" % id)

	for jd in [VIEW_EPOCH, VIEW_EPOCH + 77.0]:
		state.jd = jd
		for case in [["zz_star", 80.0], ["zz_alpha", 5.0], ["zz_alpha", 0.001],
				["zz_moon", 0.00001], ["zz_rock", 20.0]]:
			state.activate(case[0], false)
			state.distance_au = case[1]
			var markers := MapView.markers(state, SIZE)
			for id in MapView.orbit_ids(state, SIZE):
				var marker := _marker(markers, id)
				if marker.is_empty() or not Rect2(Vector2.ZERO, SIZE).has_point(marker.position):
					continue
				var local := Orbit.line(model.bodies[id].orbit, jd,
						MapView.segments(state, id, SIZE))
				var strips := MapView.orbit_strips(state, SIZE, id, local)
				expect(strips.any(func(strip: PackedVector2Array) -> bool:
					return Array(strip).any(func(point: Vector2) -> bool:
						return point.distance_to(marker.position) < 0.01)),
						"the drawn orbit of %s misses it, centred on %s" % [id, case[0]])

	state.activate("zz_star", false)
	state.distance_au = 80.0
	var opening: Array = MapView.orbit_ids(state, SIZE)
	expect(opening == ["zz_alpha", "zz_beta", "zz_moon"], "opening orbits: %s" % [opening])
	state.activate("zz_rock", false)
	state.distance_au = 80.0
	var selected: Array = MapView.orbit_ids(state, SIZE)
	expect(selected == ["zz_alpha", "zz_beta", "zz_moon", "zz_rock"],
			"the selected asteroid orbit is missing: %s" % [selected])
	state.activate("zz_star", false)
	state.distance_au = 80.0
	state.small_body_orbits = true
	var all: Array = MapView.orbit_ids(state, SIZE)
	expect(all == ["zz_alpha", "zz_beta", "zz_moon", "zz_pebble", "zz_rock"],
			"the filter does not draw all small body orbits: %s" % [all])
	state.set_type_shown("asteroid", false)
	state.set_type_shown("planet", false)
	expect(MapView.orbit_ids(state, SIZE) == ["zz_moon"], "orbits of hidden types are drawn")
	return true


# CAR-T08
func test_search() -> bool:
	var data := _view_data()
	data.corps = data.corps.filter(func(body: Dictionary) -> bool: return body.type != "asteroid")
	var names := ["zz Zèbre", "(10) Alpha", "zz abri", "Ébène", "(2) Beta", "zz Écho"]
	for index in names.size():
		data.corps.append({"id": "zz_a%d" % index, "type": "asteroid", "centre": "zz_star",
				"name": names[index], "orbit": _orbit(15000, index * 30)})
	_body(data, "zz_beta").erase("name")
	await _open(data)
	var shown := func() -> Array:
		return range(app.body_list.item_count).map(func(i: int) -> String:
			return app.body_list.get_item_text(i))
	var expected := ["Zz star", "Zz alpha", "zz_beta", "Zz moon",
			"(2) Beta", "(10) Alpha", "Ébène", "zz abri", "zz Écho", "zz Zèbre"]
	expect(shown.call() == expected, "list: %s" % [shown.call()])
	for case in [["ebe", ["Ébène"]], ["EBÈ", ["Ébène"]], ["ZEBRE", ["zz Zèbre"]],
			["alpha", ["Zz alpha", "(10) Alpha"]], ["qqq", []], ["", expected]]:
		app.search_edit.text = case[0]
		app.search_edit.text_changed.emit(case[0])
		expect(shown.call() == case[1], "search %s: %s" % [case[0], shown.call()])
	return true


# CAR-T09
func test_filters() -> bool:
	var data := _view_data()
	data.corps.append(_satellite("zz_speck", "zz_alpha", _orbit(3000, 60)))
	data.corps.append(_small("zz_tail", "comet", _orbit(15000, 320)))
	await _open(data)
	var state: RefCounted = app.state
	var types: Array = ["star", "planet", "satellite"] + SMALL_TYPES
	var opening := {"satellite_orbits": false, "small_body_orbits": false,
			"major_names": true, "small_body_names": false}
	for type in types:
		opening[type] = true
	for filter_name in opening:
		expect(app.filters.has(filter_name)
				and app.filters[filter_name].button_pressed == opening[filter_name],
				"opening state of " + filter_name)
	expect(_names_shown() == ["zz_alpha", "zz_beta", "zz_moon", "zz_star"],
			"opening names: %s" % [_names_shown()])
	var orbits := func() -> Array: return MapView.orbit_ids(state, app.canvas.size)
	expect(orbits.call() == ["zz_alpha", "zz_beta", "zz_moon"],
			"opening orbits: %s" % [orbits.call()])

	var all_markers := _positions()
	var all_rows := _listed()
	for type in types:
		app.filters[type].button_pressed = false
		var left := _positions()
		for id in all_markers:
			var hidden: bool = state.model.bodies[id].type == type
			expect(left.has(id) != hidden, "marker of %s without %s" % [id, type])
			expect(hidden or left.get(id) == all_markers[id], "%s moved" % id)
			expect(_listed().has(id) != hidden, "row of %s without %s" % [id, type])
			expect(not (hidden and id in orbits.call()), "orbit of " + id)
			expect(not (hidden and id in _names_shown()), "name of " + id)
		app.filters[type].button_pressed = true
		expect(_positions() == all_markers and _listed() == all_rows, "not restored: " + type)

	app.filters.satellite_orbits.button_pressed = true
	expect("zz_speck" in orbits.call() and not "zz_rock" in orbits.call(),
			"moon orbit filter: %s" % [orbits.call()])
	app.filters.satellite_orbits.button_pressed = false
	app.filters.small_body_orbits.button_pressed = true
	for id in ["zz_rock", "zz_pebble", "zz_tail"]:
		expect(id in orbits.call(), "small body orbit filter misses " + id)
	expect(not "zz_speck" in orbits.call(), "the small body filter draws a moon orbit")
	app.filters.small_body_orbits.button_pressed = false
	expect(not "zz_rock" in orbits.call(), "small body orbits stay")

	app.filters.small_body_names.button_pressed = true
	for id in ["zz_rock", "zz_pebble", "zz_tail"]:
		expect(id in _names_shown(), "small body name not shown: " + id)
	app.filters.small_body_names.button_pressed = false
	expect(not "zz_speck" in _names_shown(), "the name of a moon without size is shown")
	_click_row("zz_speck", false)
	expect("zz_speck" in _names_shown(), "the selected moon has no name")
	_click_row("zz_rock", false)
	expect(_names_shown().has("zz_rock") and not _names_shown().has("zz_pebble"),
			"the selected asteroid name is not the only asteroid name")
	app.filters.major_names.button_pressed = false
	expect(_names_shown() == ["zz_rock"], "names: %s" % [_names_shown()])
	_click_row("zz_alpha", false)
	expect(_names_shown() == ["zz_alpha"], "the selected name is hidden")
	app.filters.major_names.button_pressed = true

	state.activate("zz_moon", true)
	var view := _view_state()
	var sheet: String = app.sheet_label.text
	var moon: Vector2 = _positions().zz_moon
	app.filters.planet.button_pressed = false
	expect(_view_state() == view, "hiding the selected type changes selection or camera")
	expect(app.sheet_label.text == sheet, "hiding the selected type changes the sheet")
	expect(_positions().zz_moon == moon, "hiding the selected type moves the centre")
	app.filters.planet.button_pressed = true
	app.filters.satellite.button_pressed = false
	expect(state.measured_id.is_empty(), "the measure of a hidden type stays")
	expect(not app.distance_label.text.contains("↔"), "the measured distance stays")
	return true


# CAR-T10
func test_sheet() -> bool:
	var data := _view_data()
	var rock := _body(data, "zz_rock")
	rock.orbit = _orbit(15000.5, 180, 0.125, 12.5, 33.25, 44.75)
	rock.orbit.mean_motion_deg_per_day = 0.000000123
	rock.size = {"mean_radius_km": 12.5, "source": "zz_src"}
	rock.composition = {"albedo": 0.04, "spectral_class_smass": "Cb", "source": "zz_src"}
	_body(data, "zz_moon").size = {"radii_km": [3.5, 2.25, 1.125], "source": "zz_src"}
	_body(data, "zz_moon").rotation = {"period_hours": -7.75, "source": "zz_src"}
	rock.gm = {"km3_s2": 0.5, "source": "zz_src"}
	rock.category = {"value": "icy", "statut": "CHOIX FICTIF"}
	await _open(data)

	app.state.activate("zz_rock", false)
	app.state.jd += 1.0
	app._refresh()
	var expected := {
		"group.identity": {"label.name": "Zz Roc", "label.type": texts.text("type.asteroid"),
			"label.centre": "Zz star"},
		"group.orbit": {"label.a_km": "15000.5", "label.e": "0.125", "label.i_deg": "12.5",
			"label.node_deg": "33.25", "label.peri_arg_deg": "44.75",
			"label.mean_anomaly_deg": "180.0", "label.mean_motion_deg_per_day": "1.23e-07",
			"label.frame": "ecliptic_j2000", "label.epoch_jd_tdb": "2451544.5",
			"label.epoch_offset": "+1"},
		"group.size": {"label.mean_radius_km": "12.5"},
		"group.gm": {"label.gm_km3_s2": "0.5"},
		"group.rotation": {"label.period_hours": "absente"},
		"group.category": {"label.category": "glacé", "label.source_status": "CHOIX FICTIF"},
		"group.composition": {"label.albedo": "0.04", "label.spectral_class_smass": "Cb",
			"label.spectral_class_tholen": "absente"},
		"group.surface": {"label.surface": "générique (surface inventée)",
			"label.source_status": "CHOIX FICTIF",
			"label.orientation": "inconnue : axe au nord de l'écliptique, sans rotation"},
		"group.simplifications": {"simplification.two_body_propagation":
			"sera remplacée par : zz replacement",
			"simplification.generic_surface":
				"sera remplacée par : carte mesurée du corps",
			"simplification.unknown_orientation":
				"sera remplacée par : pôle et méridien publiés"},
	}
	var source := {"label.source_key": "zzcle", "label.source_file": "zz.file",
			"label.source_date": "1999-09-09", "label.source_status": "CHOIX FICTIF"}
	for title in ["group.orbit", "group.size", "group.gm", "group.composition"]:
		expected[title].merge(source)
	var found := _sheet()
	expect(found == expected, "sheet of zz_rock:\n  %s\n  instead of\n  %s" % [found, expected])
	var shown: String = app.sheet_label.text
	for line in ["Albédo : 0.04", "Classe spectrale Tholen : absente", "Statut : CHOIX FICTIF",
			"sera remplacée par : zz replacement", "Nom : Zz Roc"]:
		expect(shown.contains(line), "missing on screen: " + line)

	app.state.activate("zz_moon", false)
	expect(_sheet_value("group.size", "label.radii_km") == "3.5 ; 2.25 ; 1.125", "radii")
	expect(_sheet_value("group.rotation", "label.period_hours") == "-7.75", "rotation")
	expect(_sheet_value("group.rotation", "label.source_key") == "zzcle", "rotation source")
	expect(_sheet_value("group.composition", "label.albedo") == "absente", "absent albedo")
	expect(_sheet_value("group.composition", "label.source_key") == "",
			"an absent group has a source")
	expect(_sheet().get("group.simplifications", {}).keys()
			== ["simplification.generic_surface", "simplification.unknown_orientation"],
			"simplification of another body")

	expect(_sheet_value("group.gm", "label.gm_km3_s2") == "absente", "absent parameter")
	expect(_sheet_value("group.category", "label.category") == "absente", "absent category")

	app.state.activate("zz_alpha", false)
	expect(_sheet().get("group.simplifications", {}).keys()
			== ["simplification.planet_at_system_barycentre"], "wrong simplifications")

	app.state.activate("zz_star", false)
	expect(_sheet_value("group.identity", "label.centre") == "absente", "centre of the star")
	expect(_sheet()["group.orbit"] == {"label.orbit": "absente"}, "orbit of the star")
	expect(_sheet_value("group.size", "label.radius") == "absente", "absent radius")
	return true


# CAR-T11
func test_distances() -> bool:
	var data := _hand_data()
	var state := MapState.new(_load(data))
	_show_every_body(state)
	expect(Distances.text(state, texts, 1000.0) == "0.500000 au — 1000 km",
			Distances.text(state, texts, 1000.0))
	for case in [[123456.7, "123457"], [0.00001, "0.0000100000"], [9.999999, "10.0000"],
			[1234567.0, "1234570"], [1.0, "1.00000"], [0.0, "0.00000"]]:
		expect(Distances.significant(case[0], 6) == case[1],
				"%s gives %s" % [case[0], Distances.significant(case[0], 6)])
	state.jd = HAND_EPOCH
	expect(absf(Distances.between(state, "zz_star", "zz_moon") - 990.0) < 1e-6, "satellite")
	expect(absf(Distances.between(state, "zz_circle", "zz_moon") - 10.0) < 1e-6, "satellite")
	state.jd = HAND_EPOCH + 90
	expect(absf(Distances.between(state, "zz_circle", "zz_up") - 1414.2135623730951) < 1e-6,
			"distance in three dimensions")

	await _open(data)
	var camera := "Caméra → Zz star : 80.0000 au — 160000 km"
	expect(app.distance_label.text == camera, app.distance_label.text)
	app.date_edit.text_submitted.emit(Calendar.format(Calendar.from_jd(HAND_EPOCH)))
	app.state.activate("zz_circle", true)
	app.state.jd += 1.0
	app._refresh()
	var measured := camera + "\nZz star ↔ Zz circle : 0.500000 au — 1000 km"
	expect(app.distance_label.text == measured, app.distance_label.text)
	return true


# CAR-T12
func test_texts() -> bool:
	var files: Array[String] = ["res://main.tscn"]
	for file in DirAccess.get_files_at("res://scripts"):
		if file.ends_with(".gd"):
			files.append("res://scripts/" + file)
	expect(files.size() > 5, "scripts not found")
	var key := RegEx.create_from_string(
			"^(ui|label|group|refusal|type|format|filter|distance|value|simplification|body|window"
			+ "|category|fact|fact_category|tab|dashboard|step)"
			+ "\\.[a-z0-9_.]*[a-z0-9_]$")
	var words := RegEx.create_from_string("[A-Za-zÀ-ÿ]{2,}\\s+[A-Za-zÀ-ÿ]{2,}")
	var accented := RegEx.create_from_string("[^\\x00-\\x7F]")
	# A literal assigned to a displayed property; "\n".join(...) only joins texts.
	var displayed := RegEx.create_from_string(
			"(^|\\.)(text|placeholder_text|tooltip_text|title)\\s*=\\s*\"(?!\\\\n\"\\.join)[^\"]")
	var keys := {}
	for path in files:
		for line in FileAccess.get_file_as_string(path).split("\n"):
			var read := _read_line(line)
			expect(displayed.search(read.code.strip_edges()) == null,
					"%s: hardcoded text: %s" % [path, line.strip_edges()])
			for literal in read.literals:
				expect(words.search(literal) == null and accented.search(literal) == null,
						"%s: hardcoded text: %s" % [path, literal])
				if key.search(literal) != null:
					keys[literal] = true
	expect(keys.size() > 40, "too few keys found: %d" % keys.size())
	var entry: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
			ProjectSettings.globalize_path("res://").path_join("../astro/entry.json").simplify_path()))
	for body in entry.corps:
		keys["body." + body.id] = true
	for simplification in entry.provisoire:
		keys["simplification." + simplification.id] = true
	for type in ["star", "planet", "satellite"] + SMALL_TYPES:
		keys["type." + type] = true
		keys["filter.type." + type] = true
	for item in entry.compositions:
		keys["category." + item.categorie] = true
	var catalog: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string(Surfaces.CATALOG_PATH))
	for simplification in catalog.simplifications:
		keys["simplification." + simplification] = true
	for used in keys:
		expect(texts.has(used), "key absent from the .po file: " + used)

	await _open(_view_data())
	for id in app.state.model.ids:
		app.state.activate(id, false)
		app.state.activate("zz_star", true)
		app._refresh()
	app.date_edit.text_submitted.emit("zz")
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	return true


# CSV-T03
func test_world_refusals() -> bool:
	# TR-T04 : version ou tailles illisibles, les astres restent.
	var data := _world_data()
	data.version_format = 2
	await _world_refused(_write(data), "refusal.world_version", {"version": 2.0})
	await _world_refused(_write_raw("{\n\"stations\": ,\n}"),
			"refusal.world_invalid_json", {"line": 2})

	data = _world_data()
	data.stations[0].nom = ""
	await _world_refused(_write(data), "refusal.world_field", {"field": "stations"})

	data = _world_data()
	data.vaisseaux[0].erase("immatriculation")
	await _world_refused(_write(data), "refusal.world_field", {"field": "vaisseaux"})

	# CMD-T04
	data = _world_data()
	data.vaisseaux[0].attente = "oui"
	await _world_refused(_write(data), "refusal.world_field", {"field": "vaisseaux"})

	data = _world_data()
	data.stations[0].corps = "zz_nowhere"
	await _world_refused(_write(data), "refusal.world_unknown_body",
			{"station": "Zz Depot", "body": "zz_nowhere"})

	data = _world_data()
	data.vaisseaux[0].station = 99
	await _world_refused(_write(data), "refusal.world_unknown_station",
			{"vessel": "Zz Barque", "station": 99})

	data = _world_data()
	data.stations[1].diametre_m = -1
	await _world_refused(_write(data), "refusal.world_size", {"name": "Zz Quai"})

	data = _world_data()
	data.vaisseaux[0].dimensions_m.hauteur = 0
	await _world_refused(_write(data), "refusal.world_size", {"name": "Zz Barque"})

	data = _world_data()
	data.vaisseaux[0].erase("dimensions_m")
	await _world_refused(_write(data), "refusal.world_size", {"name": "Zz Barque"})

	world_file = ""
	await _open(_view_data())
	expect(app.state.world.keys.is_empty() and not app.world_label.visible,
			"a missing world export is reported")
	return true


# CSV-T04
func test_world_list() -> bool:
	world_file = _write(_world_data())
	await _open(_view_data())
	expect(not app.world_label.visible, "a valid world export is refused")
	var listed: Array = _listed()
	# CMD-T05 : les stations seules, avec leur nombre de vaisseaux.
	expect(listed.slice(0, 2) == ["station:2", "station:3"], "world rows: %s" % [listed])
	expect(listed.size() == 2 + app.state.model.ids.size(), "bodies are missing from the list")
	expect(app.body_list.get_item_text(0).contains("(2)"), "the station row has no count")
	_click_row("station:2", false)
	listed = _listed()
	expect(listed.slice(0, 4) == ["station:2", "vessel:4", "vessel:9", "station:3"],
			"open station rows: %s" % [listed])

	app.search_edit.text = "barque"
	app.search_edit.text_changed.emit("barque")
	expect(_listed() == ["vessel:9"], "search: %s" % [_listed()])
	app.search_edit.text = ""
	app.search_edit.text_changed.emit("")

	_click_row("vessel:9", false)
	expect(app.state.selected_id == "zz_moon", "the body of the vessel is not centred")
	expect(_selected_rows() == ["vessel:9"], "selected rows: %s" % [_selected_rows()])
	for wanted in [texts.text("group.vessel").to_upper(), "Zz Barque", "ZZ-9", "Zz Quai"]:
		expect(app.sheet_label.text.contains(wanted), "the sheet misses " + wanted)

	app.filters.world.button_pressed = false
	expect(_listed().size() == app.state.model.ids.size(), "hidden world rows are listed")
	expect(app.state.selected_object == "vessel:9" and app.sheet_label.text.contains("ZZ-9"),
			"hiding the world loses the selection")
	app.filters.world.button_pressed = true

	_click_row("zz_alpha", false)
	expect(app.state.selected_object.is_empty() and not app.sheet_label.text.contains("ZZ-9"),
			"selecting a body keeps the vessel sheet")
	_hold_shift(true)
	_click_row("station:2", true)
	_hold_shift(false)
	expect(app.state.measured_id == "zz_moon" and app.state.selected_id == "zz_alpha",
			"measuring a station does not measure its body")
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	world_file = ""
	return true


# CSV-T05, CMD-T05
func test_world_markers() -> bool:
	world_file = _write(_world_data())
	await _open(_view_data())
	var state: RefCounted = app.state
	var shift := Vector2(state.settings.world_offset_px[0], state.settings.world_offset_px[1])
	var row: float = state.settings.world_row_px
	# Far from the selected system: one marker per body, with its counts.
	var markers: Array = MapView.markers(state, SIZE)
	var group := _marker(markers, "group:zz_moon")
	expect(group.get("label_args") == {"body": "zz_moon", "stations": 1, "vessels": 2},
			"the group of zz_moon: %s" % [group])
	expect(_marker(markers, "station:2").is_empty() and _marker(markers, "vessel:9").is_empty(),
			"a station or a vessel is drawn far from the selected system")
	expect(group.position.is_equal_approx(_marker(markers, "zz_moon").position + shift),
			"the group does not follow its body")
	state.click(group.position, false, SIZE)
	expect(state.selected_id == "zz_moon" and state.selected_object.is_empty(),
			"a click on a group does not select its body")
	for step in [0, 1, 2]:
		if step == 2:
			_click_row("vessel:9", false)
		markers = MapView.markers(state, SIZE)
		var moon: Vector2 = _marker(markers, "zz_moon").position
		var quai := _marker(markers, "station:2")
		expect(quai.get("label_args") == {"name": "Zz Quai", "moored": 2, "holding": 0},
				"station counts: %s" % [quai])
		expect(quai.position.is_equal_approx(moon + shift), "station:2 does not follow its body")
		expect(MapView.pick(markers, quai.position) == "station:2", "station:2 cannot be picked")
		expect(_marker(markers, "vessel:4").is_empty(), "an unselected vessel is drawn")
		var boat := _marker(markers, "vessel:9")
		expect(boat.is_empty() == (step < 2), "the selected vessel at step %d: %s" % [step, boat])
		if step == 2:
			expect(boat.position.is_equal_approx(moon + shift + Vector2(0, row)),
					"the selected vessel is not under its station")
		for marker in markers:
			if not (marker.id.begins_with("station:") or marker.id.begins_with("vessel:")):
				continue
			for other in markers:
				expect(other.id == marker.id or marker.position.distance_to(other.position)
						>= (marker.diameter + other.diameter) / 2.0
						or not (other.id.begins_with("station:") or other.id.begins_with("vessel:")),
						"%s overlaps %s" % [marker.id, other.id])
		if step == 0:
			state.jd += 31.0
			state.zoom(3)
	state.show_world = false
	expect(MapView.markers(state, SIZE).all(func(marker: Dictionary) -> bool:
		return not state.world.entries.has(marker.id) and not marker.id.begins_with("group:")),
		"hidden world markers are drawn")
	# CMD-T06 : the name of a group covering that of a more crowded one is hidden.
	var width: float = state.settings.world_label_width_px
	var groups: Array = []
	for case in [["group:zz_a", Vector2(100, 100), 5], ["group:zz_b", Vector2(110, 104), 9],
			["group:zz_c", Vector2(110 + width + 1, 100), 1], ["station:7", Vector2(100, 100), 0]]:
		groups.append({"id": case[0], "position": case[1], "name_shown": true,
				"label_args": {"vessels": case[2]}})
	World._hide_covered_groups(state.settings, groups)
	expect(groups.map(func(marker: Dictionary) -> bool: return marker.name_shown)
			== [false, true, true, true], "covered group names: %s" % [groups])
	world_file = ""
	return true


# CMD-T05
func test_holding_vessels() -> bool:
	var data := _world_data()
	data.vaisseaux.append({"id": 1, "nom": "Zz Attente", "immatriculation": "ZZ-1",
			"station": 2, "attente": true,
			"dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}})
	world_file = _write(data)
	await _open(_view_data())
	var state: RefCounted = app.state
	expect(_marker(MapView.markers(state, SIZE), "group:zz_moon").get("label_args")
			== {"body": "zz_moon", "stations": 1, "vessels": 3},
			"the group does not count the holding vessel")
	expect(not _listed().has("vessel:1"), "a vessel of a closed station is listed")
	_click_row("station:2", false)
	expect(_listed().slice(0, 4) == ["station:2", "vessel:4", "vessel:9", "vessel:1"],
			"holding rows: %s" % [_listed()])
	expect(_marker(MapView.markers(state, SIZE), "station:2").get("label_args")
			== {"name": "Zz Quai", "moored": 2, "holding": 1}, "the station counts")
	for wanted in [texts.text("label.moored_count") + " : 2",
			texts.text("label.holding_count") + " : 1"]:
		expect(app.sheet_label.text.contains(wanted), "the station sheet misses " + wanted)
	_click_row("vessel:1", false)
	for wanted in [texts.text("type.vessel_holding"), texts.text("label.holding_near"),
			"Zz Quai", "ZZ-1"]:
		expect(app.sheet_label.text.contains(wanted), "the sheet misses " + wanted)
	expect(not _marker(MapView.markers(state, SIZE), "vessel:1").is_empty(),
			"the selected holding vessel is not drawn")
	app.search_edit.text = "attente"
	app.search_edit.text_changed.emit("attente")
	expect(_listed() == ["vessel:1"], "search: %s" % [_listed()])
	app.search_edit.text = ""
	app.search_edit.text_changed.emit("")
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	world_file = ""
	return true


# TR-T05 à TR-T10
func test_real_sizes() -> bool:
	var data := _view_data()
	_body(data, "zz_alpha").size = {"mean_radius_km": 6.0, "source": "zz_src"}
	world_file = _write({
		"version_format": 3,
		"stations": [
			{"id": 2, "nom": "Zz Quai", "corps": "zz_alpha", "diametre_m": 300},
			{"id": 3, "nom": "Zz Sans", "corps": "zz_alpha"},
		],
		"vaisseaux": [
			{"id": 4, "nom": "Zz Canot", "immatriculation": "ZZ-4", "station": 2,
				"dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}},
			{"id": 6, "nom": "Zz Youyou", "immatriculation": "ZZ-6", "station": 2,
				"dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}},
		],
	})
	await _open(data)
	var state: RefCounted = app.state
	# A vessel at a station is drawn when selected (carte-monde-de-depart.md, 2.3).
	state.activate("vessel:4", false)
	var focal: float = MapView.camera(state, SIZE).focal
	# 12 km, soit 2 rayons de 6 km : le plus près possible.
	state.distance_au = 0.012
	var markers: Array = MapView.markers(state, SIZE)
	var body := _marker(markers, "zz_alpha")
	var quai := _marker(markers, "station:2")
	var apparent := func(radius_km: float) -> float:
		return 2.0 * focal * radius_km / sqrt(144.0 - radius_km * radius_km)
	# TR-T05, TR-T09
	expect(is_equal_approx(quai.diameter, maxf(11.0, apparent.call(0.15))),
			"the station does not grow: %s" % quai.diameter)
	expect(quai.diameter > 11.0, "the station never outgrows its symbol")
	expect(_marker(markers, "station:3").diameter == 11.0,
			"a station without a diameter grows")
	expect(_marker(markers, "vessel:4").diameter == 11.0,
			"a vessel below its symbol grows")
	# TR-T06
	expect(quai.position.distance_to(body.position) >= (body.diameter + quai.diameter) / 2.0,
			"the station overlaps the disc")
	# TR-T07
	var beside := ["station:2", "vessel:4", "station:3"]
	for first in range(beside.size()):
		for second in range(first + 1, beside.size()):
			var one := _marker(markers, beside[first])
			var other := _marker(markers, beside[second])
			expect(one.position.distance_to(other.position)
					>= (one.diameter + other.diameter) / 2.0,
					"%s overlaps %s" % [beside[first], beside[second]])
	# TR-T10
	var edge: Vector2 = quai.position + Vector2(quai.diameter / 2.0 - 1.0, 0.0)
	expect(MapView.pick(markers, edge) == "station:2", "the grown station cannot be picked")
	expect(MapCanvas.label_offset(app.state.settings, quai.diameter)
			.x > MapCanvas.label_offset(app.state.settings, 11.0).x,
			"the label ignores the grown diameter")

	# TR-T08 : la plus grande dimension, pas la moyenne des trois.
	_body(data, "zz_alpha").size = {"mean_radius_km": 0.2, "source": "zz_src"}
	world_file = _write({
		"version_format": 3,
		"stations": [{"id": 2, "nom": "Zz Quai", "corps": "zz_alpha"}],
		"vaisseaux": [
			{"id": 4, "nom": "Zz Canot", "immatriculation": "ZZ-4", "station": 2,
				"dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}},
		],
	})
	await _open(data)
	state = app.state
	state.activate("vessel:4", false)
	state.distance_au = 0.0004
	markers = MapView.markers(state, SIZE)
	focal = MapView.camera(state, SIZE).focal
	var boat := _marker(markers, "vessel:4")
	var depth := 0.4
	var longest: float = 2.0 * focal * 0.03 / sqrt(depth * depth - 0.0009)
	var mean: float = 2.0 * focal * (92.0 / 3.0 / 1000.0) / sqrt(depth * depth - 0.0001)
	expect(is_equal_approx(boat.diameter, maxf(11.0, longest)),
			"the vessel does not follow its length: %s" % boat.diameter)
	expect(not is_equal_approx(boat.diameter, maxf(11.0, mean)),
			"the vessel follows the mean of its dimensions")
	world_file = ""
	return true


# CAR-T13
func test_scale_bar() -> bool:
	for case in [[1.0, 1.0], [1.9, 1.0], [2.0, 2.0], [4.9, 2.0], [5.0, 5.0], [99.0, 50.0],
			[100.0, 100.0], [0.37, 0.2]]:
		expect(is_equal_approx(MapView.round_below(case[0]), case[1]),
				"%s rounds to %s" % [case[0], MapView.round_below(case[0])])
	await _open(_view_data())
	var state: RefCounted = app.state
	var units := {}
	for distance in [0.00001, 0.003, 0.4, 6.0, 80.0, 200.0]:
		for size in [SIZE, Vector2(1400, 500)]:
			state.distance_au = distance
			var bar: Dictionary = MapView.scale_bar(state, size)
			units[bar.unit] = true
			var power := pow(10.0, floorf(log(bar.value) / log(10.0) + 1e-9))
			expect([1, 2, 5].has(roundi(bar.value / power))
					and is_equal_approx(bar.value / power, roundf(bar.value / power)),
					"length not round: %s" % bar.value)
			var km: float = bar.value * (state.model.au_km if bar.unit == "au" else 1.0)
			expect((bar.unit == "au") == (state.settings.scale_bar.max_px * state.distance_au
					/ MapView.camera(state, size).focal >= state.settings.scale_bar.au_from),
					"wrong unit at %s" % distance)
			var view := MapView.camera(state, size)
			var right: PackedFloat64Array = view.right
			var end := MapView.to_screen(view, MapView.view_coordinates(
					view, right[0] * km, right[1] * km, right[2] * km))
			expect(absf(end[0] - size.x / 2.0 - bar.pixels) < 1e-3, "wrong width at %s" % distance)
			expect(bar.pixels <= state.settings.scale_bar.max_px + 1e-6
					and bar.pixels > state.settings.scale_bar.max_px / 2.5 - 1e-6,
					"width out of range: %s" % bar.pixels)
	expect(units.size() == 2, "only one unit was exercised")
	expect(app.canvas.scale_text({"value": 20000.0, "unit": "km"})
			== "20 000 km (à la distance de Zz star)", "wrong label")
	expect(app.canvas.scale_text({"value": 0.5, "unit": "au"})
			== "0.5 au (à la distance de Zz star)", "wrong label")
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	return true


# CAR-T14
func test_framing() -> bool:
	world_file = _write(_world_data())
	var data := _view_data()
	await _open(data)
	var state: RefCounted = app.state
	var factor: float = state.settings.framing.orbit_factor
	# zz_moon turns at 2000 km around zz_alpha; one au of the fixture is 1000 km.
	for case in [["zz_alpha", factor * 2.0], ["zz_moon", factor * 2.0],
			["zz_beta", state.settings.framing.default_au],
			["zz_rock", state.settings.framing.default_au],
			["zz_star", state.settings.camera.initial_distance_au],
			["station:2", factor * 2.0], ["vessel:9", factor * 2.0]]:
		state.distance_au = 150.0
		_click_row(case[0], false)
		expect(is_equal_approx(state.distance_au, case[1]),
				"%s framed at %s" % [case[0], state.distance_au])

	_click_row("zz_star", false)
	var marker := _marker(MapView.markers(state, app.canvas.size), "zz_alpha")
	_click(marker.position, false)
	expect(state.selected_id == "zz_alpha" and is_equal_approx(state.distance_au, factor * 2.0),
			"the click in the view does not frame")

	state.distance_au = 42.0
	_hold_shift(true)
	_click_row("zz_beta", true)
	_hold_shift(false)
	expect(state.distance_au == 42.0, "measuring moves the camera")

	# The farthest major satellite, else the farthest sized one, else none.
	var major: float = state.settings.framing.major_radius_km
	var moons := [_sized(_satellite("zz_big", "zz_alpha", _orbit(1500, 20)), major),
			_sized(_satellite("zz_near_big", "zz_alpha", _orbit(1200, 40)), major * 2),
			_satellite("zz_speck", "zz_alpha", _orbit(4000, 60))]
	for case in [[moons, 1.5], [[moons[2]], 2.0], [[], 2.0]]:
		var more := _view_data()
		more.corps.append_array(case[0])
		await _open(more)
		state = app.state
		_click_row("zz_alpha", false)
		expect(is_equal_approx(state.distance_au, factor * case[1]),
				"reference with %d more moons: %s" % [case[0].size(), state.distance_au])
	var unsized := _view_data()
	_body(unsized, "zz_moon").erase("size")
	unsized.corps.append(moons[2])
	await _open(unsized)
	state = app.state
	_click_row("zz_alpha", false)
	expect(state.distance_au == state.settings.framing.default_au,
			"framed on moons without size: %s" % state.distance_au)
	_click_row("zz_speck", false)
	expect(is_equal_approx(state.distance_au, factor * 4.0), "a moon without size is not framed")

	await _open(data)
	state = app.state
	state.settings.framing.default_au = 0.0
	_click_row("zz_beta", false)
	expect(state.distance_au == state.settings.camera.min_distance_au, "below the zoom bounds")
	state.settings.framing.orbit_factor = 1000000.0
	_click_row("zz_alpha", false)
	expect(state.distance_au == state.settings.camera.max_distance_au, "above the zoom bounds")
	world_file = ""
	return true


# CAR-T15
func test_true_size() -> bool:
	var data := _view_data()
	# Mean radius 100 km; one au of the fixture is 1000 km, the moon turns at 2000 km.
	_body(data, "zz_alpha").size = {"radii_km": [130.0, 90.0, 80.0], "source": "zz_src"}
	_body(data, "zz_moon").orbit.mean_anomaly_deg = 90.0
	_body(data, "zz_beta").size = {"mean_radius_km": 1900.0, "source": "zz_src"}
	world_file = _write({"version_format": 3, "vaisseaux": [],
			"stations": [{"id": 2, "nom": "Zz Quai", "corps": "zz_alpha"}]})
	await _open(data)
	var state: RefCounted = app.state
	expect(is_equal_approx(state.radius_km("zz_alpha"), 100.0)
			and state.radius_km("zz_beta") == 1900.0 and state.radius_km("zz_rock") == 0.0,
			"wrong mean radius")
	state.activate("zz_alpha", false)
	var symbol: float = state.settings.markers.planet.diameter_px
	var view_focal: float = MapView.camera(state, SIZE).focal
	var seen := {}
	for km in [200.0, 1000.0, 5000.0, 7000.0, 20000.0, 100000.0]:
		state.distance_au = km / 1000.0
		var marker := _marker(MapView.markers(state, SIZE), "zz_alpha")
		var apparent: float = 2.0 * view_focal * 100.0 / sqrt(km * km - 10000.0)
		expect(is_equal_approx(marker.diameter, maxf(symbol, apparent)),
				"diameter at %s km: %s" % [km, marker.diameter])
		expect(marker.true_size == (apparent > symbol), "wrong kind at %s km" % km)
		seen[marker.true_size] = true
		var station := _marker(MapView.markers(state, SIZE), "station:2")
		expect(station.position.distance_to(marker.position)
				>= (marker.diameter + station.diameter) / 2.0, "station inside at %s km" % km)
	expect(seen.size() == 2, "only one kind was exercised")
	var rock := _marker(MapView.markers(state, SIZE), "zz_rock")
	expect(rock.is_empty() or rock.diameter == state.settings.markers.asteroid.diameter_px,
			"a body without a size grows")

	# The last body is smaller than the bound that applies without a size.
	_body(data, "zz_rock").size = {"mean_radius_km": 0.001, "source": "zz_src"}
	await _open(data)
	state = app.state
	for case in [["zz_alpha", 200.0], ["zz_beta", 3800.0], ["zz_rock", 0.002],
			["zz_pebble", state.settings.camera.min_distance_au * 1000.0]]:
		state.activate(case[0], false)
		for _step in 300:
			state.zoom(1)
		expect(is_equal_approx(state.distance_au * 1000.0, case[1]),
				"closest to %s: %s" % [case[0], state.distance_au])

	# The moon passes behind, then in front of its planet grown to 1900 km.
	_body(data, "zz_alpha").size = {"mean_radius_km": 1900.0, "source": "zz_src"}
	for case in [[90.0, false], [270.0, true]]:
		_body(data, "zz_moon").orbit.mean_anomaly_deg = case[0]
		await _open(data)
		state = app.state
		state.activate("zz_alpha", false)
		state.distance_au = 6.0
		state.pitch_deg = 30.0
		var markers: Array = MapView.markers(state, SIZE)
		var planet := _marker(markers, "zz_alpha")
		var moon := _marker(markers, "zz_moon")
		expect(moon.is_empty() != case[1], "moon at %s: %s" % [case[0], moon])
		if case[1]:
			expect(planet.position.distance_to(moon.position) < planet.diameter / 2.0,
					"the moon is not over the disc")
			expect(MapView.pick(markers, moon.position) == "zz_moon",
					"the moon in front cannot be picked")
		expect(MapView.pick(markers, planet.position) == "zz_alpha", "the disc cannot be picked")
	world_file = ""
	return true


# CAR-T16
func test_default_orbits() -> bool:
	var data := _view_data()
	# One au of the fixture is 1000 km; at the opening view a planet marker covers a
	# sphere of about 1080 km around zz_alpha.
	data.corps.append(_satellite("zz_speck", "zz_alpha", _orbit(3000, 60)))
	data.corps.append(_sized(_satellite("zz_low", "zz_alpha", _orbit(500, 10)), 0.001))
	data.corps.append(_sized(_satellite("zz_wide", "zz_alpha", _orbit(800, 10, 0.5)), 0.001))
	var state := MapState.new(_load(data))
	_show_every_body(state)
	var drawn := func() -> Array: return MapView.orbit_ids(state, SIZE)
	expect(drawn.call() == ["zz_alpha", "zz_beta", "zz_moon", "zz_wide"],
			"drawn at opening: %s" % [drawn.call()])
	for id in ["zz_speck", "zz_low", "zz_rock"]:
		state.activate(id, false)
		state.distance_au = 80.0
		expect((id in drawn.call()) == (id != "zz_low"), "selected %s: %s" % [id, drawn.call()])
	state.activate("zz_star", false)
	state.satellite_orbits = true
	state.small_body_orbits = true
	expect("zz_speck" in drawn.call() and "zz_pebble" in drawn.call()
			and not "zz_low" in drawn.call(), "filters: %s" % [drawn.call()])
	# Close to its planet, the same orbit is no longer under the marker.
	state.activate("zz_alpha", false)
	state.distance_au = 3.0
	expect("zz_low" in drawn.call(), "a visible orbit is missing")
	return true


# CAR-T17
func test_work_budget() -> bool:
	var au_km := 149597870.7
	var bodies: Array = [{"id": "zz_star", "type": "star", "name": "Zz star"}]
	var planets := [0.39, 0.72, 1.0, 1.52, 5.2, 9.5, 19.2, 30.1]
	for index in planets.size():
		bodies.append(_planet("zz_p%d" % index, _orbit(planets[index] * au_km, index * 40)))
	for index in 456:
		var moon := _satellite("zz_m%03d" % index, "zz_p%d" % (2 + index % 6),
				_orbit(100000.0 + index * 55000.0, index * 7))
		bodies.append(_sized(moon, 10.0) if index < 66 else moon)
	for index in 1100:
		bodies.append(_small("zz_s%04d" % index, SMALL_TYPES[index % SMALL_TYPES.size()],
				_orbit((1.0 + index % 40) * au_km, index * 3)))
	await _open(_data("149597870700", bodies))
	var state: RefCounted = app.state
	var size: Vector2 = app.canvas.size
	var total := 0
	for id in MapView.orbit_ids(state, size):
		total += MapView.segments(state, id, size)
	expect(total > 0 and total <= state.settings.orbit_segment_budget,
			"%d segments at opening" % total)

	var full: int = state.settings.orbit_points
	var least: int = state.settings.orbit_min_segments
	var small := MapView.segments(state, "zz_p0", size)
	expect(small >= least and small < full and small % 2 == 0, "small orbit: %d" % small)
	# The chords of the reduced line stay within the tolerated sag.
	var radius: float = MapView.camera(state, size).focal * planets[0] \
			/ (state.distance_au - planets[0])
	var step := 6.0 * PI / small
	expect(small == least or radius * (1.0 - cos(step / 2.0))
			<= state.settings.orbit_sag_px * 1.01, "sag with %d segments" % small)
	# Seen from inside, an orbit keeps all its segments.
	state.activate("zz_p4", false)
	expect(MapView.segments(state, "zz_p4", size) == full, "an orbit around the camera is coarse")
	return true


# CAR-T18
func test_names() -> bool:
	var data := _view_data()
	data.corps.append(_small("deimos", "asteroid", _orbit(20000, 10)))
	data.corps.append(_small("zz_bare", "comet", _orbit(20000, 40)))
	data.corps[-1].erase("name")
	var model := _load(data)
	for case in [["deimos", "Deimos"], ["zz_rock", "Zz Roc"], ["zz_bare", "zz_bare"]]:
		var found := Listing.display_name(model, texts, case[0])
		expect(found == case[1], "name of %s: %s" % [case[0], found])
	return true


func _world_refused(path: String, key: String, args: Dictionary) -> void:
	world_file = path
	await _open(_view_data())
	var expected := texts.text(key, args)
	expect(app.world_label.visible and app.world_label.text == expected,
			"expected refusal: %s, found: %s" % [expected, app.world_label.text])
	expect(app.state.world.keys.is_empty() and _listed().size() == app.state.model.ids.size(),
			"a refused world export shows entries or loses bodies: " + key)


## Two stations given out of order, two vessels at one of them. One station and
## both vessels declare a size; the other station does not.
func _world_data() -> Dictionary:
	return {
		"version_format": 3,
		"stations": [
			{"id": 3, "nom": "Zz Depot", "corps": "zz_rock"},
			{"id": 2, "nom": "Zz Quai", "corps": "zz_moon", "diametre_m": 300},
		],
		"vaisseaux": [
			{"id": 9, "nom": "Zz Barque", "immatriculation": "ZZ-9", "station": 2,
				"dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}},
			{"id": 4, "nom": "Zz Canot", "immatriculation": "ZZ-4", "station": 2,
				"dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}},
		],
	}


# PH-T07
func test_fact_filters() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 20261128
	var data := _history_data()
	data.faits = []
	var categories := ["zza", "zzb", "zzc", "zzd"]
	var time := 0
	for index in 300:
		time = mini(time + random.randi_range(0, 3) * 43200000, data.fin_ms)
		var category: String = categories[random.randi_range(0, 3)]
		data.faits.append(_fact(time, category + ".thing.%d" % index, null))
	await _open_history(data)
	var feed: Control = app.feed
	var boxes: Array = feed.categories.keys()
	expect(boxes == categories, "one box by category: %s" % [boxes])
	expect(boxes.all(func(c: String) -> bool: return feed.categories[c].button_pressed),
			"a category is unchecked at opening")
	expect(feed.list.item_count == 300, "not every fact at opening: %d" % feed.list.item_count)

	var opening := Calendar.to_jd(Calendar.parse(app.state.date_text()))
	var applied := ["", ""]
	for draw in 60:
		var hidden := {}
		for category in categories:
			var shown := random.randf() < 0.7
			feed.categories[category].button_pressed = shown
			if not shown:
				hidden[category] = true
		if draw % 20 == 7:
			feed.uncheck_all.pressed.emit()
			expect(feed.list.item_count == 0, "unchecking all leaves facts")
			for category in categories:
				hidden[category] = true
		if draw % 20 == 13:
			feed.check_all.pressed.emit()
			hidden.clear()
		for side in 2:
			var day := random.randi_range(-3, int(data.fin_ms / History.DAY_MS) + 3)
			var typed: String = "" if random.randf() < 0.3 \
					else Calendar.format(Calendar.from_jd(opening + day))
			var edit: LineEdit = feed.from_edit if side == 0 else feed.to_edit
			edit.text = typed
			applied[side] = typed
		feed.from_edit.text_submitted.emit(feed.from_edit.text)
		var expected: Array = []
		for index in data.faits.size():
			var fact: Dictionary = data.faits[index]
			var date: String = Calendar.format(Calendar.from_jd(
					opening + floorf(float(fact.t_ms) / History.DAY_MS)))
			if hidden.has(fact.type.get_slice(".", 0)):
				continue
			if (applied[0] != "" and date < applied[0]) or (applied[1] != "" and date > applied[1]):
				continue
			expected.append(index)
		expect(Array(feed.rows) == expected and feed.list.item_count == expected.size(),
				"draw %d: %d facts instead of %d" % [draw, feed.rows.size(), expected.size()])
		if not expected.is_empty():
			var first: Dictionary = data.faits[expected[0]]
			expect(feed.list.get_item_text(0).contains(first.type),
					"a row without its type: " + feed.list.get_item_text(0))
	var before := Array(feed.rows)
	for invalid in ["2001-02-30", "zz", "2001-1-1"]:
		feed.from_edit.text = invalid
		feed.from_edit.text_submitted.emit(invalid)
		expect(Array(feed.rows) == before, "an invalid date changes the filter: " + invalid)
		expect(feed.date_error.text == texts.text("ui.date_invalid"), "invalid date not signalled")
	feed.from_edit.text = ""
	feed.from_edit.text_submitted.emit("")
	expect(feed.date_error.text.is_empty(), "the signal stays")

	# The last fact at the displayed date or before is the marked one.
	feed.check_all.pressed.emit()
	feed.to_edit.text = ""
	feed.to_edit.text_submitted.emit("")
	for draw in 40:
		var at := _random_time(random, -History.DAY_MS, data.fin_ms)
		app.state.jd = History.jd_of(app.state, at)
		app._refresh()
		var last := -1
		for index in data.faits.size():
			if data.faits[index].t_ms <= at:
				last = index
		expect(feed.marked == last, "marked %d instead of %d" % [feed.marked, last])
	history_file = ""
	return true


# PH-T08
func test_fact_click() -> bool:
	world_file = _write(_world_data())
	var data := _history_data()
	await _open_history(data)
	var state: RefCounted = app.state
	var feed: Control = app.feed
	state.playing = true
	feed.list.item_clicked.emit(2, Vector2.ZERO, MOUSE_BUTTON_LEFT)
	var fact: Dictionary = data.faits[2]
	expect(not state.playing, "the playback goes on")
	expect(History.time_of(state, state.jd) == fact.t_ms, "wrong instant")
	expect(state.selected_object == "station:2" and state.selected_id == "zz_moon",
			"the station is not selected: %s" % state.selected_object)
	_expect_centred("zz_moon")
	expect(feed.list.get_selected_items() == PackedInt32Array([2]), "the row is not selected")
	var sheet := _shown_text()
	for wanted in ["zzz.second.thing", "Zz Quai", "zz_amount : 12", "zz_list : [1, zz]"]:
		expect(sheet.contains(wanted), "the sheet misses %s:\n%s" % [wanted, sheet])
	# Every fact of the instant is taken into account: the state after the last.
	var stock: String = app.dashboard.tile("good:1").measures[0].value.text
	expect(stock == "90.500 t", "values before the end of the instant: " + stock)

	# A station absent from the map, then no station: the selection stays.
	for row in [3, 0]:
		var before: String = state.selected_object
		feed.list.item_clicked.emit(row, Vector2.ZERO, MOUSE_BUTTON_LEFT)
		expect(state.selected_object == before, "the selection moved for row %d" % row)
		expect(History.time_of(state, state.jd) == data.faits[row].t_ms, "wrong instant")
		expect(_shown_text().contains(data.faits[row].type), "fields not shown")
	_click_row("zz_alpha", false)
	expect(not _shown_text().contains("zz_amount")
			and not _shown_text().contains(data.faits[0].type),
			"selecting a body keeps the fact")
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	world_file = ""
	history_file = ""
	return true


# PH-T09, TB-T03
func test_station_values() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 7
	world_file = _write(_world_data())
	var data := _history_data()
	var end: int = data.fin_ms
	for part in [data.marches, data.populations, data.caisses]:
		for series in part:
			var model: Dictionary = series.points[0]
			series.points = []
			var time := 0
			var point := {}
			while time <= end:
				var next := {"t_ms": time}
				for name in model:
					if name == "t_ms":
						continue
					# A value often stays, so that a week without change occurs.
					next[name] = point[name] if not point.is_empty() and random.randf() < 0.5 \
							else random.randi_range(0, 5000000)
				if next.has("non_servie") and random.randf() < 0.5:
					next.non_servie = 0
				point = next
				series.points.append(point)
				time += random.randi_range(1, 4) * History.DAY_MS
	await _open_history(data)
	var state: RefCounted = app.state
	_click_row("station:2", false)
	var signs := {}
	for draw in 120:
		var at := _random_time(random, 0, end)
		if draw % 10 == 0:
			at = data.marches[0].points[random.randi_range(0,
					data.marches[0].points.size() - 1)].t_ms
		state.jd = History.jd_of(state, at)
		app._refresh()
		var keys: Array = app.dashboard.shown.map(func(tile: Dictionary) -> String: return tile.key)
		expect(keys == ["header", "account", "residents:1", "good:1", "good:2", "docked",
				"simplifications"], "tiles: %s" % [keys])
		expect(_tile_texts("header") == ["Zz Quai", "Station · "
				+ Listing.display_name(state.model, app.texts, "zz_moon")],
				"header: %s" % [_tile_texts("header")])
		var last := func(series: Dictionary, time: int) -> Dictionary:
			var found := {}
			for point in series.points:
				if point.t_ms <= time:
					found = point
			return found
		var wanted := [
			["account", 0, data.caisses[0], "solde", "cr", false],
			["residents:1", 0, data.populations[0], "adultes", "", true],
			["residents:1", 1, data.populations[0], "enfants", "", true],
			["good:1", 0, data.marches[0], "stock", "t", false],
			["good:1", 1, data.marches[0], "prix", "cr/kg", false],
			["good:2", 0, data.marches[1], "stock", "t", false],
			["good:2", 1, data.marches[1], "prix", "cr/kg", false],
		]
		for case in wanted:
			var number := func(value: int) -> String:
				var written: String = History.whole(value) if case[5] else History.thousandths(value)
				return written if case[4] == "" else "%s %s" % [written, case[4]]
			var value: int = last.call(case[2], at)[case[3]]
			var change := ""
			if at >= 7 * History.DAY_MS:
				var difference: int = value - int(last.call(case[2], at - 7 * History.DAY_MS)[case[3]])
				if difference > 0:
					change = "▲ +%s en 7 jours" % number.call(difference)
				elif difference < 0:
					change = "▼ -%s en 7 jours" % number.call(-difference)
				else:
					change = "= en 7 jours"
			signs[change.left(1)] = true
			var measure: Dictionary = app.dashboard.tile(case[0]).measures[case[1]]
			expect(measure.value.text == number.call(value) and measure.delta.text == change,
					"at %d, %s %s: %s, %s instead of %s, %s" % [at, case[0], case[3],
					measure.value.text, measure.delta.text, number.call(value), change])
		for good in 2:
			var unmet: int = last.call(data.marches[good], at).non_servie
			var rows: Array = app.dashboard.tile("good:%d" % (good + 1)).rows
			if unmet == 0:
				expect(rows.is_empty(), "an unmet demand of zero is written")
			else:
				expect(rows.size() == 1 and rows[0].label.text == "Demande non servie : %s t"
						% History.thousandths(unmet) and _alerted(rows[0].label),
						"unmet demand not set apart at %d" % at)
	expect(signs.size() == 4, "a kind of change never drawn: %s" % [signs.keys()])
	expect(History.thousandths(228000) == "228.000" and History.thousandths(5) == "0.005"
			and History.thousandths(10000000000) == "10 000 000.000", "wrong thousandths")
	# The sheet of a body holds no value.
	_click_row("zz_alpha", false)
	expect(app.dashboard.shown.is_empty() and not app.sheet_label.text.contains("Caisse"),
			"values shown for a body")
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	world_file = ""
	history_file = ""
	return true


# PH-T10, TB-T04
func test_station_curves() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 11
	world_file = _write(_world_data())
	var data := _history_data()
	var end: int = data.fin_ms
	data.marches[0].points = []
	for index in 12:
		data.marches[0].points.append({"t_ms": index * History.DAY_MS,
				"stock": random.randi_range(100, 9000), "prix": 700, "non_servie": 0})
	await _open_history(data)
	var state: RefCounted = app.state
	expect(app.dashboard.shown.is_empty(), "a dashboard without a station")
	_click_row("station:2", false)
	var measures: Array = app.dashboard.tile("good:1").measures
	expect(measures.size() == 2, "two curves by good: %d" % measures.size())
	var lowest := 9000
	var highest := 0
	for point in data.marches[0].points:
		lowest = mini(lowest, point.stock)
		highest = maxi(highest, point.stock)
	expect(measures[0].name.text == "Stock"
			and measures[0].low.text == "min %s t" % History.thousandths(lowest)
			and measures[0].high.text == "max %s t" % History.thousandths(highest),
			"stock bounds: %s %s" % [measures[0].low.text, measures[0].high.text])
	expect(measures[1].low.text == "min 0.700 cr/kg" and measures[1].high.text == "max 0.700 cr/kg",
			"price bounds: %s %s" % [measures[1].low.text, measures[1].high.text])
	var size := Vector2(300, 100)
	var shape := History.shape(measures[0].curve, end, size)
	expect(shape.size() == 24, "two corners by point: %d" % shape.size())
	for index in 12:
		var point: Dictionary = data.marches[0].points[index]
		var up: float = 100.0 - 100.0 * (point.stock - lowest) / (highest - lowest)
		var next: int = data.marches[0].points[index + 1].t_ms if index < 11 else end
		for corner in [[0, point.t_ms], [1, next]]:
			var found := shape[2 * index + corner[0]]
			expect(found.distance_to(Vector2(300.0 * corner[1] / end, up)) < 0.01,
					"point %d at %s" % [index, found])
	# A constant series runs at mid height.
	var flat := History.shape(measures[1].curve, end, size)
	expect(flat.size() == 24, "constant points lost: %d" % flat.size())
	for position in flat:
		expect(absf(position.y - 50.0) < 0.01, "a constant curve at %s" % position.y)
	# A value that never changed is drawn up to the end of the history.
	var single: Dictionary = app.dashboard.tile("residents:1").measures[0].curve
	var line := History.shape(single, end, size)
	expect(line.size() == 2 and line[0].distance_to(Vector2(0, 50)) < 0.01
			and line[1].distance_to(Vector2(300, 50)) < 0.01, "a single value drawn as %s" % [line])
	for draw in 30:
		var at := _random_time(random, 0, end)
		state.jd = History.jd_of(state, at)
		var across := History.mark(History.time_of(state, state.jd), end, 300.0)
		expect(absf(across - 300.0 * at / end) < 0.01, "mark at %s for %d" % [across, at])
	expect(History.mark(-1, end, 300.0) < 0.0 and History.mark(end + 1, end, 300.0) < 0.0,
			"a mark outside the history")
	# The drawings are drawn.
	await process_frame
	await process_frame
	expect(measures[0].area.size.y > 0 and measures[0].area.size.x > 0, "a curve has no size")
	_click_row("station:3", false)
	expect(app.dashboard.tile("good:1").is_empty() and not app.dashboard.tile("header").is_empty(),
			"the tiles of another station stay")
	world_file = ""
	history_file = ""
	return true


# PH-T11, TB-T07
func test_history_bounds() -> bool:
	world_file = _write(_world_data())
	var data := _history_data()
	data.vaisseaux[0].points = [_vessel_point(2 * History.DAY_MS, 2, 6000,
			[_container(38, 1, 1500, 3)])]
	await _open_history(data)
	var state: RefCounted = app.state
	var outside := texts.text("value.outside_history")
	for key in ["station:2", "vessel:9"]:
		_click_row(key, false)
		for at in [-60000, data.fin_ms + 60000]:
			state.jd = History.jd_of(state, at)
			app._refresh()
			var measured := 0
			for tile in app.dashboard.shown:
				for measure in tile.measures:
					measured += 1
					expect(measure.value.text == outside and measure.delta.text.is_empty(),
							"%s at %d: %s %s" % [key, at, measure.value.text, measure.delta.text])
				for row in tile.rows:
					expect(row.bar == null, "%s shows a filled share at %d" % [key, at])
			expect(measured > 0, "no measure for " + key)
			if key == "station:2":
				expect(_tile_texts("docked").has(outside) and app.dashboard.tile("docked")
						.buttons.is_empty() and app.dashboard.tile("good:1").rows.is_empty(),
						"values outside at %d" % at)
			else:
				expect(_tile_texts("header").has(outside) and app.dashboard.tile("header")
						.buttons.is_empty() and _tile_texts("cargo") == ["Soute", outside],
						"vessel values outside at %d: %s" % [at, _tile_texts("cargo")])
			expect(History.mark(at, data.fin_ms, 100.0) < 0.0, "a mark outside at %d" % at)
	_click_row("station:2", false)
	for at in [0, data.fin_ms]:
		state.jd = History.jd_of(state, at)
		app._refresh()
		var measure: Dictionary = app.dashboard.tile("account").measures[0]
		expect(measure.value.text.ends_with(" cr"), "no value at %d" % at)
		expect(measure.delta.text.is_empty() == (at == 0), "change at %d: %s"
				% [at, measure.delta.text])
	# Before its first point, a vessel has no value yet.
	_click_row("vessel:9", false)
	state.jd = History.jd_of(state, History.DAY_MS)
	app._refresh()
	expect(app.dashboard.tile("fuel").measures[0].value.text == "—"
			and _tile_texts("cargo") == ["Soute", "—"] and _tile_texts("header").has("—"),
			"values before registration: %s" % _shown_text())

	state.jd = History.jd_of(state, 0)
	app.speed_slider.value = state.settings.playback.max_speed_exponent
	app.play_button.pressed.emit()
	for frame in 10:
		app._process(1.0)
	expect(not state.playing, "the playback passes the end")
	expect(History.time_of(state, state.jd) == data.fin_ms, "stopped at %d"
			% History.time_of(state, state.jd))
	expect(app.play_button.text == texts.text("ui.play"), "the button does not follow")
	var later := Calendar.format(Calendar.from_jd(state.jd + 40))
	app.date_edit.text_submitted.emit(later)
	expect(state.date_text() == later, "a date beyond the history is refused")
	app.play_button.pressed.emit()
	app._process(1.0)
	expect(state.date_text() == later and not state.playing, "playing moves a later date")
	world_file = ""
	history_file = ""
	return true


# PH-T12, TB-T08
func test_history_refusals() -> bool:
	world_file = _write(_world_data())
	var absent_end: int = _history_data().fin_ms
	await _history_refused(_write_raw("{\n\"faits\": ,\n}"), "refusal.history_unreadable",
			{"path": ""})
	var data := _history_data()
	for version in [2, 4]:
		data.version_format = version
		await _history_refused(_write(data), "refusal.history_version",
				{"version": float(version)})
	data = _history_data()
	data.erase("caisses")
	await _history_refused(_write(data), "refusal.history_field", {"field": "caisses"})
	data = _history_data()
	data.marches[0].points[0].erase("prix")
	await _history_refused(_write(data), "refusal.history_field", {"field": "points.prix"})
	for part in ["marches", "populations", "caisses", "faits"]:
		data = _history_data()
		data[part][-1].station = 77
		await _history_refused(_write(data), "refusal.history_unknown_station", {"id": 77})
	data = _history_data()
	data.marches[0].bien = 77
	await _history_refused(_write(data), "refusal.history_unknown_good", {"id": 77})
	data = _history_data()
	data.populations[0].categorie = 77
	await _history_refused(_write(data), "refusal.history_unknown_category", {"id": 77})
	for case in [-1, absent_end + 1]:
		data = _history_data()
		data.faits[-1].t_ms = case
		await _history_refused(_write(data), "refusal.history_time", {"time": case})
		data = _history_data()
		data.caisses[0].points[-1].t_ms = case
		await _history_refused(_write(data), "refusal.history_time", {"time": case})
	data = _history_data()
	data.faits[-1].t_ms = 0
	await _history_refused(_write(data), "refusal.history_time", {"time": 0})
	data = _history_data()
	var repeated: int = data.marches[0].points[0].t_ms
	data.marches[0].points[1].t_ms = repeated
	await _history_refused(_write(data), "refusal.history_time", {"time": repeated})
	# The part about the vessels: [path to the damaged place, key, value, field].
	var fields := [
		[[], "vaisseaux", null, "vaisseaux"], [[], "classes_vaisseau", null, "classes_vaisseau"],
		[[], "modules", null, "modules"], [[], "proprietes", null, "proprietes"],
		[["classes_vaisseau", 0], "designation", null, "classes_vaisseau"],
		[["modules", 0], "id", null, "modules"],
		[["proprietes", 0], "unite", null, "proprietes"],
		[["vaisseaux", 0], "nom", null, "vaisseaux"],
		[["vaisseaux", 0], "proprietaire", 3, "vaisseaux"],
		[["vaisseaux", 0], "capacite_reservoir", "zz", "vaisseaux"],
		[["vaisseaux", 0], "capacite_caisson", 1.5, "vaisseaux"],
		[["vaisseaux", 0], "points", [1], "vaisseaux"],
		[["vaisseaux", 0, "caracteristiques", 0], "valeur", null, "caracteristiques"],
		[["vaisseaux", 0, "systemes", 0], "categorie", null, "systemes"],
		[["vaisseaux", 0, "systemes", 0, "modules", 0], "etat", null, "modules"],
		[["vaisseaux", 0, "points", 0], "caissons", null, "points"],
		[["vaisseaux", 0, "points", 0], "carburant", "zz", "points"],
		[["vaisseaux", 0, "points", 0, "caissons", 0], "quantite", null, "caissons"],
	]
	for case in fields:
		data = _history_data()
		_damage(data, case[0], case[1], case[2])
		await _history_refused(_write(data), "refusal.history_field", {"field": case[3]})
	var unknown := [
		[["vaisseaux", 0, "points", 0], "station", "refusal.history_unknown_station"],
		[["vaisseaux", 0, "points", 0, "caissons", 0], "destinataire",
				"refusal.history_unknown_station"],
		[["vaisseaux", 0, "points", 0, "caissons", 0], "bien", "refusal.history_unknown_good"],
	]
	for case in unknown:
		data = _history_data()
		_damage(data, case[0], case[1], 77)
		await _history_refused(_write(data), case[2], {"id": 77})
	for case in [-1, absent_end + 1, 0]:
		data = _history_data()
		data.vaisseaux[0].points.append(_vessel_point(case, 2, 0, []))
		await _history_refused(_write(data), "refusal.history_time", {"time": case})
	world_file = ""
	history_file = ""
	return true


## Sets or, with a null value, erases a key at a place of the data.
func _damage(data: Dictionary, path: Array, key: String, value: Variant) -> void:
	var place: Variant = data
	for step in path:
		place = place[step]
	if value == null:
		place.erase(key)
	else:
		place[key] = value


# PH-T14
func test_without_history() -> bool:
	world_file = _write(_world_data())
	history_file = ""
	await _open(_view_data())
	expect(app.feed == null and app.dashboard == null and app.state.history.is_empty()
			and not app.history_label.visible, "a missing history changes the map")
	_click_row("station:2", false)
	expect(app.sheet_label.visible and app.sheet_label.text.contains("Zz Quai")
			and not app.sheet_label.text.contains("Caisse"), "values without a history")
	var given := PackedStringArray(["--history", "/zz/h.json"])
	expect(Main.path_from_arguments(given, "--history", Main.DEFAULT_HISTORY) == "/zz/h.json",
			"--history is ignored")
	var repository: String = ProjectSettings.globalize_path("res://").path_join("../..").simplify_path()
	expect(Main.path_from_arguments(PackedStringArray(), "--history", Main.DEFAULT_HISTORY)
			== repository.path_join("data/astronomy/map_history.json"), "wrong default path")
	world_file = ""
	return true


# TB-T02
func test_dashboard_panel() -> bool:
	world_file = _write(_world_data())
	history_file = ""
	await _open(_view_data())
	var usual: float = app.sheet_scroll.custom_minimum_size.x
	_click_row("station:2", false)
	expect(app.sheet_scroll.custom_minimum_size.x == usual and app.sheet_label.visible,
			"the panel changes without a history")
	await _open_history(_history_data())
	var wide: float = app.state.settings.dashboard.width_px
	expect(wide > usual, "the dashboard is not wider")
	# Vessel 4 is on the map and unknown to the history.
	for case in [["zz_alpha", false], ["station:2", true], ["vessel:9", true],
			["vessel:4", false], ["station:3", true], ["zz_star", false]]:
		_click_row(case[0], false)
		await process_frame
		expect(app.dashboard.visible == case[1] and app.sheet_label.visible != case[1],
				"wrong panel for " + case[0])
		expect(app.sheet_scroll.custom_minimum_size.x == (wide if case[1] else usual),
				"wrong width for %s: %s" % [case[0], app.sheet_scroll.custom_minimum_size.x])
		expect(not case[1] or app.sheet_scroll.size.x >= wide, "the panel stays narrow")
		expect(not app.dashboard.tile("simplifications").is_empty() == case[1],
				"simplifications of " + case[0])
	_click_row("station:2", false)
	expect(_shown_text().contains(texts.text("simplification.place_at_body_centre"))
			and not _shown_text().contains(texts.text("simplification.module_state_ignored")),
			"simplifications of a station:\n" + _shown_text())
	world_file = ""
	history_file = ""
	return true


# TB-T05
func test_vessel_dashboard() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 5
	world_file = _write(_world_data())
	var data := _history_data()
	var end: int = data.fin_ms
	var points: Array = []
	var time := 0
	while time <= end:
		var containers: Array = []
		for id in [38, 39]:
			var good: Variant = [null, 1, 2][random.randi_range(0, 2)]
			containers.append(_container(id, good,
					0 if good == null else random.randi_range(1, 10000),
					null if good == null else [2, 3, 8][random.randi_range(0, 2)]))
		points.append(_vessel_point(time, [null, 2, 3, 8][random.randi_range(0, 3)],
				random.randi_range(0, 24000), containers))
		time += random.randi_range(1, 3) * History.DAY_MS
	data.vaisseaux[0].points = points
	await _open_history(data)
	var state: RefCounted = app.state
	_click_row("vessel:9", false)
	var names := {1: "zz.good.one", 2: "zz.good.two"}
	var stations := {2: "Zz Quai", 3: "Zz Depot", 8: "Zz Away"}
	var seen := {}
	for draw in 80:
		var at := _random_time(random, 0, end)
		state.jd = History.jd_of(state, at)
		app._refresh()
		var point: Dictionary = {}
		for each in points:
			if each.t_ms <= at:
				point = each
		var keys: Array = app.dashboard.shown.map(func(tile: Dictionary) -> String: return tile.key)
		expect(keys == ["header", "steps", "fuel", "cargo", "characteristics", "systems",
				"simplifications"], "tiles: %s" % [keys])
		var header: Array = ["Zz Barque", "ZZ-9 · zz_type", "Propriétaire : Zz Owner",
				"Pavillon : libre"]
		if point.station == null:
			header.append("Pas à quai")
		else:
			header.append("À quai : %s" % stations[point.station])
			var button: Button = app.dashboard.tile("header").buttons[0]
			# The map does not show station 8: it cannot be selected.
			expect(button.disabled == (point.station == 8), "button of %d" % point.station)
		seen[point.station] = true
		expect(_tile_texts("header") == header, "header at %d: %s" % [at, _tile_texts("header")])
		var fuel: Dictionary = app.dashboard.tile("fuel")
		expect(fuel.measures[0].value.text == "%s t" % History.thousandths(point.carburant),
				"fuel at %d: %s" % [at, fuel.measures[0].value.text])
		expect(fuel.rows[0].label.text == "Réservoir : 24.000 t"
				and absf(fuel.rows[0].bar.value - point.carburant / 24000.0) < 1e-6,
				"tank at %d: %s" % [at, fuel.rows[0].label.text])
		var cargo: Array = app.dashboard.tile("cargo").rows
		expect(cargo.size() == 2, "containers: %d" % cargo.size())
		for index in 2:
			var held: Dictionary = point.caissons[index]
			var line := "Caisson %d : vide" % (index + 1)
			if held.bien != null:
				line = "Caisson %d : %s · %s t sur 10.000 t · pour %s" % [index + 1,
						names[held.bien], History.thousandths(held.quantite),
						stations[held.destinataire]]
			expect(cargo[index].label.text == line
					and absf(cargo[index].bar.value - held.quantite / 10000.0) < 1e-6,
					"container at %d: %s" % [at, cargo[index].label.text])
		expect(_tile_texts("characteristics") == ["Caractéristiques", "zz_mass : 60 000 zz.unit",
				"Poussée : 1 216 440 N"], "characteristics: %s" % [_tile_texts("characteristics")])
		expect(_tile_texts("systems") == ["Systèmes",
				"zz_drive : 2 × Propulseur (opérationnel), 1 × zz_tank (opérationnel)",
				"Soute : 1 × zz_hold (zz_broken)"], "systems: %s" % [_tile_texts("systems")])
		expect(_tile_texts("simplifications").any(func(line: String) -> bool:
			return line.contains(texts.text("simplification.module_state_ignored"))),
				"the state of the modules: %s" % [_tile_texts("simplifications")])
		var systems: Array = app.dashboard.tile("systems").rows
		expect(not _alerted(systems[0].label) and _alerted(systems[1].label),
				"the state that is not nominal is not set apart")
	expect(seen.size() == 4, "a mooring never drawn: %s" % [seen.keys()])
	# Without owner or capacities, the dashboard says less.
	data.vaisseaux[0].proprietaire = null
	data.vaisseaux[0].capacite_reservoir = null
	data.vaisseaux[0].capacite_caisson = null
	data.vaisseaux[0].points = [_vessel_point(0, 2, 5000, [_container(38, 1, 1500, 3)])]
	await _open_history(data)
	_click_row("vessel:9", false)
	expect(_tile_texts("header").has("Propriétaire inconnu"), "owner: %s" % _shown_text())
	expect(app.dashboard.tile("fuel").rows.is_empty(), "a tank without capacity")
	expect(app.dashboard.tile("cargo").rows[0].bar == null and _tile_texts("cargo")[1]
			== "Caisson 1 : zz.good.one · 1.500 t sur — t · pour Zz Depot",
			"cargo without capacity: %s" % [_tile_texts("cargo")])
	# A vessel without tank or container has no such tile.
	data.vaisseaux[0].points = [_vessel_point(0, 2, null, [])]
	await _open_history(data)
	_click_row("vessel:9", false)
	expect(app.dashboard.tile("fuel").is_empty() and app.dashboard.tile("cargo").is_empty(),
			"tiles of what the vessel lacks")
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	world_file = ""
	history_file = ""
	return true


# TB-T06
func test_docked_click() -> bool:
	world_file = _write(_world_data())
	var data := _history_data()
	data.vaisseaux[0].points.append(_vessel_point(7 * History.DAY_MS, 3, 6000, []))
	await _open_history(data)
	var state: RefCounted = app.state
	var docked := func() -> Array:
		return app.dashboard.tile("docked").buttons.map(func(button: Button) -> Array:
			return [button.text, button.disabled])
	_click_row("station:2", false)
	# The second vessel of the history is not on the map.
	expect(docked.call() == [["Zz Barque", false], ["Zz Drifter", true]],
			"moored: %s" % [docked.call()])
	app.dashboard.tile("docked").buttons[0].pressed.emit()
	await process_frame
	expect(state.selected_object == "vessel:9", "not selected: " + state.selected_object)
	expect(not app.dashboard.tile("fuel").is_empty() and _selected_rows() == ["vessel:9"],
			"the map does not follow: %s" % [_selected_rows()])
	app.dashboard.tile("header").buttons[0].pressed.emit()
	await process_frame
	expect(state.selected_object == "station:2" and not app.dashboard.tile("account").is_empty(),
			"not back at the station: " + state.selected_object)
	state.jd = History.jd_of(state, 8 * History.DAY_MS)
	app._refresh()
	expect(docked.call() == [["Zz Drifter", true]], "moored later: %s" % [docked.call()])
	_click_row("station:3", false)
	expect(docked.call() == [["Zz Barque", false]], "moored there: %s" % [docked.call()])
	state.jd = History.jd_of(state, 0)
	app._refresh()
	expect(docked.call().is_empty() and _tile_texts("docked").has("Aucun"),
			"an empty station: %s" % [_tile_texts("docked")])
	world_file = ""
	history_file = ""
	return true


# VM-T04
func test_traffic_refusals() -> bool:
	world_file = _write(_traffic_world())
	var data := _traffic_data()
	await _open_traffic(data)
	data.version_format = 2
	await _traffic_refused(data, "refusal.history_version", {"version": 2.0})
	var flight := [["vaisseaux", 0, "vols", 0]]
	var point: Array = [["vaisseaux", 0, "vols", 0, "points", 3]]
	var step := [["faits", 0, "etape"]]
	var fields := [
		[["vaisseaux", 0], "vols", null, "vaisseaux"],
		[["vaisseaux", 0], "vols", [1], "vaisseaux"],
		[["faits", 0], "vaisseau", "zz", "faits"],
		[flight[0], "depart_ms", null, "vols"], [flight[0], "bascule_ms", "zz", "vols"],
		[flight[0], "arrivee_ms", null, "vols"], [flight[0], "fin_ms", 1.5, "vols"],
		[flight[0], "origine", null, "vols"], [flight[0], "destination", null, "vols"],
		[flight[0], "panne", 0, "vols"], [flight[0], "point_depart", null, "vols"],
		[flight[0], "point_arrivee", {"x_m": 1}, "vols"], [flight[0], "points", [], "vols"],
		[point[0], "x_m", null, "vols.points"], [point[0], "t_ms", null, "vols.points"],
		[point[0], "vy_mm_s", "zz", "vols.points"],
		[step[0], "genre", "zz", "etape"], [step[0], "quantite", 1.5, "etape"],
		[["faits", 0], "etape", 3, "etape"],
	]
	for case in fields:
		data = _traffic_data()
		_damage(data, case[0], case[1], case[2])
		await _traffic_refused(data, "refusal.history_field", {"field": case[3]})
	for case in [[flight[0], "origine", "station"], [flight[0], "destination", "station"],
			[step[0], "station", "station"], [step[0], "bien", "good"]]:
		data = _traffic_data()
		_damage(data, case[0], case[1], 77)
		await _traffic_refused(data, "refusal.history_unknown_" + case[2], {"id": 77})
	var day := History.DAY_MS
	var end: int = _traffic_data().fin_ms
	var first: Dictionary = _traffic_data().vaisseaux[0].vols[0]
	var times := [
		[flight[0], "depart_ms", -1],
		[["vaisseaux", 0, "vols", 1], "depart_ms", first.depart_ms],
		[["vaisseaux", 0, "vols", 1], "depart_ms", end + 1],
		[flight[0], "bascule_ms", first.depart_ms - 1],
		[flight[0], "bascule_ms", first.arrivee_ms + 1],
		[flight[0], "fin_ms", first.arrivee_ms + 1],
		[flight[0], "fin_ms", first.depart_ms - 1],
		[point[0], "t_ms", first.depart_ms],
		[["vaisseaux", 0, "vols", 0, "points", 0], "t_ms", first.depart_ms - 1],
		[["vaisseaux", 0, "vols", 0, "points", 16], "t_ms", first.fin_ms + day],
	]
	for case in times:
		data = _traffic_data()
		_damage(data, case[0], case[1], case[2])
		await _traffic_refused(data, "refusal.history_time", {"time": case[2]})
	# A point after the end of the history, in a flight that passes it.
	data = _traffic_data()
	data.vaisseaux[2].vols[-1].points[-1].t_ms = end + 1
	await _traffic_refused(data, "refusal.history_time", {"time": end + 1})
	data = _traffic_data()
	data.vaisseaux[0].vols[0].point_arrivee = data.vaisseaux[0].vols[0].point_depart
	await _traffic_refused(data, "refusal.history_flight_points",
			{"time": first.depart_ms})
	world_file = ""
	history_file = ""
	return true


# VM-T05
func test_traffic_places() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 20261129
	world_file = _write(_traffic_world())
	var data := _traffic_data()
	await _open_traffic(data)
	var state: RefCounted = app.state
	var size: Vector2 = app.canvas.size
	var seen := {}
	var instants: Array = []
	for vessel in data.vaisseaux:
		for flight in vessel.vols:
			instants.append_array([flight.depart_ms, flight.fin_ms])
	for draw in 160:
		var at: int = instants[draw] if draw < instants.size() \
				else _random_time(random, -History.DAY_MS, data.fin_ms + History.DAY_MS)
		at = mini(at, data.fin_ms) if draw < instants.size() else at
		state.jd = History.jd_of(state, at)
		var markers: Array = MapView.markers(state, size)
		var there := {}
		var flying: Array = []
		for vessel in data.vaisseaux:
			var id := "vessel:%d" % vessel.id
			var expected := _expected_place(data, vessel, at)
			seen[expected.kind] = true
			var marker := _marker(markers, id)
			if expected.kind in ["absent", "outside"]:
				expect(marker.is_empty(), "%s shown at %d" % [id, at])
			elif expected.kind == "flying":
				var wanted := _projected(_expected_point(data, expected.flight, at))
				expect(not marker.is_empty() and marker.position.distance_to(wanted) < 0.01,
						"%s off its track at %d: %s instead of %s"
						% [id, at, marker.get("position"), wanted])
				flying.append(markers.find(marker))
				if at == expected.flight.depart_ms:
					var body: String = _station_body(expected.flight.origine)
					expect(marker.position.distance_to(_projected(state.position(body))) < 0.01,
							"%s does not leave from the marker of %s" % [id, body])
			else:
				there.get_or_add(expected.station, []).append(vessel.id)
		# A vessel in flight is in front of every other marker.
		for index in flying:
			expect(index < flying.size(), "a vessel in flight behind at %d" % at)
		# A vessel at a station is counted there, not drawn (carte-monde-de-depart.md, 2.3).
		for station in there:
			var base := _marker(markers, "station:%d" % station)
			expect(base.is_empty() or base.label_args.moored == there[station].size(),
					"station %d counts %s at %d" % [station, base.get("label_args"), at])
			for id in there[station]:
				expect(_marker(markers, "vessel:%d" % id).is_empty(),
						"vessel %d drawn at its station at %d" % [id, at])
		for station in [2, 3, 5]:
			expect(not _marker(markers, "station:%d" % station).is_empty()
					or not _marker(markers, "group:" + _station_body(station)).is_empty(),
					"station %d lost at %d" % [station, at])
	for kind in ["docked", "flying", "arrived", "absent", "outside"]:
		expect(seen.has(kind), "never drawn: " + kind)
	# The track ends on the marker of the destination when the vessel arrives there.
	for vessel in data.vaisseaux:
		for flight in vessel.vols:
			if flight.panne or flight.arrivee_ms > data.fin_ms:
				continue
			state.jd = History.jd_of(state, flight.arrivee_ms - 1)
			var found: Array = MapView.tracks(state, size).filter(
					func(each: Dictionary) -> bool: return each.id == "vessel:%d" % vessel.id)
			var body: String = _station_body(flight.destination)
			var last: Vector2 = found[0].remaining[-1][-1]
			expect(last.distance_to(_projected(state.position(body))) < 0.01,
					"the track of %d does not end on %s: %s" % [vessel.id, body, last])
			state.jd = History.jd_of(state, flight.depart_ms)
			found = MapView.tracks(state, size).filter(
					func(each: Dictionary) -> bool: return each.id == "vessel:%d" % vessel.id)
			var start: Vector2 = found[0].travelled[0][0] if not found[0].travelled.is_empty() \
					else found[0].remaining[0][0]
			body = _station_body(flight.origine)
			expect(start.distance_to(_projected(state.position(body))) < 0.01,
					"the track of %d does not start on %s: %s" % [vessel.id, body, start])
	world_file = ""
	history_file = ""
	return true


# VM-T06
func test_tracks() -> bool:
	world_file = _write(_traffic_world())
	var data := _traffic_data()
	await _open_traffic(data)
	var state: RefCounted = app.state
	var size: Vector2 = app.canvas.size
	state.jd = History.jd_of(state, int(5.4 * History.DAY_MS))
	app._refresh()
	var tracks: Array = MapView.tracks(state, size)
	var ids: Array = tracks.map(func(each: Dictionary) -> String: return each.id)
	ids.sort()
	expect(ids == ["vessel:4", "vessel:6"], "tracks: %s" % [ids])
	var markers: Array = MapView.markers(state, size)
	for track in tracks:
		var marker := _marker(markers, track.id)
		expect(not track.travelled.is_empty() and not track.remaining.is_empty()
				and track.travelled[-1][-1].distance_to(marker.position) < 0.01
				and track.remaining[0][0].distance_to(marker.position) < 0.01,
				"the track of %s is not split at its marker" % track.id)
		var points := 0
		for part in ["travelled", "remaining"]:
			for strip in track[part]:
				points += strip.size()
		expect(points > 17, "a track of %d points" % points)
	await process_frame
	await process_frame
	app.filters.world.button_pressed = false
	expect(MapView.tracks(state, size).is_empty()
			and _marker(MapView.markers(state, size), "vessel:6").is_empty(),
			"the filter leaves vessels or tracks")
	app.filters.world.button_pressed = true
	_click(_marker(MapView.markers(state, size), "vessel:6").position, false)
	expect(state.selected_object == "vessel:6" and not app.dashboard.tile("flight").is_empty(),
			"the vessel in flight is not selected: " + state.selected_object)
	state.jd = History.jd_of(state, 9 * History.DAY_MS)
	expect(MapView.tracks(state, size).is_empty(), "a track without a flight")
	world_file = ""
	history_file = ""
	return true


# VM-T07
func test_follow() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 77
	world_file = _write(_traffic_world())
	var data := _traffic_data()
	await _open_traffic(data)
	var state: RefCounted = app.state
	var size: Vector2 = app.canvas.size
	# Chosen in flight, the vessel is at the centre and its whole track is seen.
	state.jd = History.jd_of(state, 3 * History.DAY_MS)
	app._refresh()
	_click_row("vessel:9", false)
	_expect_followed(data, 3 * History.DAY_MS)
	var track: Dictionary = MapView.tracks(state, size)[0]
	for part in ["travelled", "remaining"]:
		for strip in track[part]:
			for point in strip:
				expect(Rect2(Vector2.ZERO, size).has_point(point), "the track leaves: %s" % point)
	var seen := {}
	for draw in 100:
		var at := _random_time(random, 0, data.fin_ms)
		state.jd = History.jd_of(state, at)
		if draw % 7 == 0:
			state.zoom(random.randi_range(-3, 3))
		if draw % 5 == 0:
			state.rotate(random.randi_range(-60, 60), random.randi_range(-30, 30))
		var kept: Array = [state.yaw_deg, state.pitch_deg]
		app._refresh()
		expect([state.yaw_deg, state.pitch_deg] == kept, "following turns the view")
		seen[_expect_followed(data, at)] = true
	expect(seen.has("docked") and seen.has("flying"), "followed only %s" % [seen.keys()])
	# The playback follows too.
	state.jd = History.jd_of(state, int(1.99 * History.DAY_MS))
	app._refresh()
	app.speed_slider.value = state.settings.playback.max_speed_exponent
	app.play_button.pressed.emit()
	for frame in 5:
		app._process(0.01)
		_expect_followed(data, History.time_of(state, state.jd))
	app.play_button.pressed.emit()
	# Another selection ends it.
	for other in [["station:3", "zz_rock"], ["zz_beta", "zz_beta"]]:
		_click_row("vessel:9", false)
		_click_row(other[0], false)
		for at in [3, 4, 16]:
			state.jd = History.jd_of(state, at * History.DAY_MS)
			app._refresh()
			expect(state.selected_id == other[1], "still following after " + other[0])
			_expect_centred(other[1])
	world_file = ""
	history_file = ""
	return true


# VM-T08
func test_chosen_facts() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 88
	world_file = _write(_traffic_world())
	var data := _traffic_data()
	await _open_traffic(data)
	var state: RefCounted = app.state
	var feed: Control = app.feed
	var box: CheckBox = feed.chosen_box
	expect(box.disabled and box.text == texts.text("ui.chosen_only"), "the box without an object")
	box.button_pressed = true
	expect(feed.list.item_count == data.faits.size(), "the box has an effect without an object")
	var opening := Calendar.to_jd(Calendar.parse(state.date_text()))
	var seen := 0
	for draw in 80:
		var key: String = ["station:2", "station:5", "vessel:9", "vessel:6",
				"zz_alpha"][random.randi_range(0, 4)]
		_click_row(key, false)
		box.button_pressed = random.randf() < 0.7
		var hidden := {}
		for category in feed.categories:
			var shown := random.randf() < 0.75
			feed.categories[category].button_pressed = shown
			if not shown:
				hidden[category] = true
		var day := random.randi_range(0, 20)
		feed.from_edit.text = "" if random.randf() < 0.5 \
				else Calendar.format(Calendar.from_jd(opening + day))
		feed.from_edit.text_submitted.emit(feed.from_edit.text)
		var object := key.contains(":")
		var expected: Array = []
		for index in data.faits.size():
			var fact: Dictionary = data.faits[index]
			if hidden.has(fact.type.get_slice(".", 0)):
				continue
			if feed.from_edit.text != "" and floorf(float(fact.t_ms) / History.DAY_MS) < day:
				continue
			if box.button_pressed and object:
				var id := int(key.get_slice(":", 1))
				var field := "station" if key.begins_with("station") else "vaisseau"
				if fact.get(field) != id:
					continue
			expected.append(index)
		expect(box.disabled != object, "the box of " + key)
		expect(Array(feed.rows) == expected and feed.list.item_count == expected.size(),
				"%s, box %s: %s instead of %s" % [key, box.button_pressed, feed.rows, expected])
		if object and box.button_pressed and not expected.is_empty():
			seen += 1
			var row := random.randi_range(0, expected.size() - 1)
			feed.list.item_clicked.emit(row, Vector2.ZERO, MOUSE_BUTTON_LEFT)
			expect(state.selected_object == key, "a click moves the selection from " + key)
			expect(History.time_of(state, state.jd) == data.faits[expected[row]].t_ms,
					"a click without the date")
	expect(seen > 10, "too few clicks drawn: %d" % seen)
	# Unchecked, a click selects the station of the fact.
	feed.check_all.pressed.emit()
	feed.from_edit.text = ""
	feed.from_edit.text_submitted.emit("")
	_click_row("vessel:9", false)
	box.button_pressed = false
	feed.list.item_clicked.emit(1, Vector2.ZERO, MOUSE_BUTTON_LEFT)
	expect(state.selected_object == "station:%d" % data.faits[1].station, "not selected")
	world_file = ""
	history_file = ""
	return true


# VM-T09
func test_departure_buttons() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 99
	world_file = _write(_traffic_world())
	var data := _traffic_data()
	await _open_traffic(data)
	var state: RefCounted = app.state
	_click_row("vessel:9", false)
	var departures: Array = data.vaisseaux[0].vols.map(
			func(flight: Dictionary) -> int: return flight.depart_ms)
	for draw in 60:
		var at := _random_time(random, 0, data.fin_ms)
		if draw < departures.size():
			at = departures[draw]
		state.jd = History.jd_of(state, at)
		app._refresh()
		var side := draw % 2
		var wanted := -1
		for departure in departures:
			if side == 0 and departure < at:
				wanted = departure
			if side == 1 and departure > at and wanted < 0:
				wanted = departure
		var button: Button = app.dashboard.tile("steps").buttons[side]
		expect(button.text == texts.text(
				["ui.previous_departure", "ui.next_departure"][side]), button.text)
		expect(button.disabled == (wanted < 0), "button %d at %d" % [side, at])
		if wanted < 0:
			continue
		state.playing = true
		button.pressed.emit()
		await process_frame
		expect(not state.playing and History.time_of(state, state.jd) == wanted,
				"from %d to %d instead of %d" % [at, History.time_of(state, state.jd), wanted])
		expect(state.selected_object == "vessel:9", "the selection moved")
		_expect_followed(data, wanted)
	# From one end to the other by the buttons alone.
	state.jd = History.jd_of(state, 0)
	app._refresh()
	for departure in departures:
		app.dashboard.tile("steps").buttons[1].pressed.emit()
		await process_frame
		expect(History.time_of(state, state.jd) == departure, "missed %d" % departure)
	expect(app.dashboard.tile("steps").buttons[1].disabled, "a departure after the last")
	world_file = ""
	history_file = ""
	return true


# VM-T10
func test_flight_tiles() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 1010
	world_file = _write(_traffic_world())
	var data := _traffic_data()
	await _open_traffic(data)
	var state: RefCounted = app.state
	var names := {2: "Zz Quai", 3: "Zz Depot", 5: "Zz Phare", 8: "Zz Away"}
	var seen := {}
	for draw in 180:
		var vessel: Dictionary = data.vaisseaux[draw % 3]
		var key := "vessel:%d" % vessel.id
		if state.selected_object != key:
			_click_row(key, false)
		var at := _random_time(random, 0, data.fin_ms)
		state.jd = History.jd_of(state, at)
		app._refresh()
		var expected := _expected_place(data, vessel, at)
		seen[expected.kind] = true
		var flight_tile := _tile_texts("flight")
		expect(flight_tile.is_empty() != (expected.kind == "flying"),
				"flight tile of %s at %d, %s" % [key, at, expected.kind])
		var header: Array = _tile_texts("header")
		var simplified := _tile_texts("simplifications").any(func(line: String) -> bool:
			return line.contains(texts.text("value.central_gravity_ignored")))
		expect(simplified == (expected.kind == "flying"), "simplifications at %d" % at)
		match expected.kind:
			"docked":
				expect(header.has("À quai : %s" % names[expected.station]), str(header))
			"flying":
				expect(header.has("En vol"), str(header))
				var flight: Dictionary = expected.flight
				var motion := _expected_motion(flight, at)
				var left := History.date_and_time(state, flight.depart_ms)
				var wanted: Array = ["Vol",
					"Parti de : %s, le %s à %s" % [names[int(flight.origine)], left[0], left[1]],
					"Vitesse : %s km/s" % History.thousandths(
							roundi(Vector2(motion[2], motion[3]).length() / 1000.0))]
				if flight.bascule_ms <= flight.fin_ms:
					var switch := History.date_and_time(state, flight.bascule_ms)
					wanted.append("Bascule : le %s à %s" % switch)
				var over := History.date_and_time(state, flight.fin_ms)
				wanted.append(("Panne sèche" if flight.panne else "Arrivée")
						+ " : le %s à %s" % over)
				wanted.append("Distance à vol d'oiseau jusqu'au point d'arrivée : %s km"
						% History.whole(roundi(Vector2(
						flight.point_arrivee.x_m - motion[0],
						flight.point_arrivee.y_m - motion[1]).length() / 1000.0)))
				wanted.append("Destination : %s" % names[int(flight.destination)])
				expect(flight_tile == wanted, "at %d: %s instead of %s" % [at, flight_tile, wanted])
				for term in ["central_gravity_ignored", "constant_acceleration",
						"instant_docking", "surface_landing_ignored", "place_at_body_centre"]:
					expect(_tile_texts("simplifications").any(func(line: String) -> bool:
						return line.contains(texts.text("value." + term))), "missing " + term)
			"arrived":
				expect(header.has("Arrivé : %s, pas encore amarré" % names[expected.station]),
						str(header))
			"absent":
				expect(header.has("À la dérive : aucun marqueur sur la carte"), str(header))
		var steps: Array = []
		for fact in data.faits:
			if fact.t_ms <= at and fact.get("vaisseau") == vessel.id and fact.has("etape"):
				steps.push_front(_expected_step(state, names, fact))
		seen["many"] = seen.get("many", false) or steps.size() > 12
		steps = steps.slice(0, 12)
		if steps.is_empty():
			steps = ["Aucune étape"]
		var wanted_steps: Array = ["Étapes"] + steps + [
				"amarrage immédiat, sans contrôle d'approche (provisoire)",
				"départ précédent", "départ suivant"]
		expect(_tile_texts("steps") == wanted_steps,
				"steps at %d: %s instead of %s" % [at, _tile_texts("steps"), wanted_steps])
	for kind in ["docked", "flying", "arrived", "absent", "many"]:
		expect(seen.get(kind, false), "never drawn: " + kind)
	# The destination is selected by a click; outside the history, nothing is told.
	_click_row("vessel:9", false)
	state.jd = History.jd_of(state, 3 * History.DAY_MS)
	app._refresh()
	app.dashboard.tile("flight").buttons[0].pressed.emit()
	await process_frame
	expect(state.selected_object == "station:5", "destination: " + state.selected_object)
	_click_row("vessel:9", false)
	state.jd = History.jd_of(state, data.fin_ms + History.DAY_MS)
	app._refresh()
	expect(app.dashboard.tile("flight").is_empty()
			and _tile_texts("steps")[1] == texts.text("value.outside_history"),
			"outside: %s" % [_tile_texts("steps")])
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	world_file = ""
	history_file = ""
	return true


# VM-T11
func test_step_labels() -> bool:
	var labels := {}
	for kind in HistoryLoader.STEP_KINDS:
		expect(texts.has("step." + kind), "no label for " + kind)
		labels[texts.text("step." + kind)] = kind
	expect(labels.size() == 7, "labels: %s" % [labels.keys()])
	world_file = _write(_traffic_world())
	var data := _traffic_data()
	await _open_traffic(data)
	var state: RefCounted = app.state
	var found := {}
	for vessel in data.vaisseaux:
		_click_row("vessel:%d" % vessel.id, false)
		for fact in data.faits:
			state.jd = History.jd_of(state, fact.t_ms)
			app._refresh()
			for row in _tile_texts("steps"):
				for label in labels:
					if row.contains(" · " + label):
						found[labels[label]] = true
	expect(found.size() == 7, "kinds shown: %s" % [found.keys()])
	world_file = ""
	history_file = ""
	return true


# --- Vessels in motion ---

## Two moons of one planet, on tilted orbits.
func _traffic_view() -> Dictionary:
	var view := _view_data()
	view.corps.append(_satellite("zz_second", "zz_alpha",
			_orbit(3000, 70, 0.0, 30.0, 40.0)))
	_body(view, "zz_moon").orbit.i_deg = 10.0
	return view


func _traffic_world() -> Dictionary:
	var world := _world_data()
	world.stations.append({"id": 5, "nom": "Zz Phare", "corps": "zz_second"})
	world.vaisseaux.append(
			{"id": 6, "nom": "Zz Drifter", "immatriculation": "ZZ-6", "station": 2,
				"dimensions_m": {"longueur": 60, "largeur": 18, "hauteur": 14}})
	return world


func _open_traffic(data: Dictionary) -> void:
	history_file = _write(data)
	await _open(_traffic_view())
	expect(not app.history_label.visible, "history refused: " + app.history_label.text)


func _traffic_refused(data: Dictionary, key: String, args: Dictionary) -> void:
	await _history_refused(_write(data), key, args, _traffic_view(), 6)


## Vessel 9 flies twice between the moons; vessel 6 runs dry on its way to the
## asteroid; vessel 4 waits to moor, then leaves past the end of the history.
func _traffic_data() -> Dictionary:
	var day := History.DAY_MS
	var data := _history_data()
	data.stations.append({"id": 5, "nom": "Zz Phare"})
	var nine := _vessel(9, "Zz Barque", [
		_vessel_point(0, 2, 12000, []), _vessel_point(2 * day, null, 11000, []),
		_vessel_point(4 * day, 5, 9000, []), _vessel_point(15 * day, null, 8000, []),
		_vessel_point(17 * day, 2, 7000, []),
	])
	nine.vols = [_flight_row(2, 5, 2 * day, 3 * day, 4 * day, 4 * day),
			_flight_row(5, 2, 15 * day, 16 * day + 1000, 17 * day, 17 * day)]
	var six := _vessel(6, "Zz Drifter", [
		_vessel_point(0, 2, 500, []), _vessel_point(5 * day, null, 400, []),
	])
	six.vols = [_flight_row(2, 3, 5 * day, 7 * day, 8 * day, 6 * day)]
	six.vols[0].panne = true
	var four := _vessel(4, "Zz Canot", [
		_vessel_point(0, 2, 900, []), _vessel_point(5 * day, null, 800, []),
		_vessel_point(7 * day, 3, 700, []), _vessel_point(28 * day, null, 600, []),
	])
	four.vols = [_flight_row(2, 3, 5 * day, 5 * day + day / 2, 6 * day, 6 * day),
			_flight_row(3, 5, 28 * day, 31 * day, 32 * day, 32 * day, data.fin_ms)]
	data.vaisseaux = [nine, six, four]
	var facts: Array = [
		_step_fact(2 * day, "depart", 9, 2),
		_step_fact(4 * day, "arrivee", 9, 5),
		_step_fact(4 * day, "amarrage", 9, 5),
		_step_fact(4 * day, "dechargement", 9, 5, 1, 1500),
		_step_fact(5 * day, "depart", 6, 2),
		_step_fact(5 * day, "depart", 4, 2),
		_step_fact(6 * day, "panne", 6, null),
		_step_fact(6 * day, "arrivee", 4, 3),
		_step_fact(7 * day, "amarrage", 4, 3),
		_step_fact(8 * day, "chargement", 9, 5, 2, 800),
	]
	for index in 14:
		facts.append(_step_fact((9 * day) + index * 3600000, "plein", 9, 5, null, 100 + index))
	var other := _fact(12 * day, "zzz.vessel.thing", 5)
	other.vaisseau = 9
	facts.append(other)
	facts.append(_fact(13 * day, "yyy.station.thing", 2))
	facts.append_array([
		_step_fact(15 * day, "depart", 9, 5),
		_step_fact(17 * day, "arrivee", 9, 2),
		_step_fact(28 * day, "depart", 4, 3),
	])
	data.faits = facts
	return data


func _step_fact(time: int, kind: String, vessel: int, station: Variant, good: Variant = null,
		quantity: Variant = null) -> Dictionary:
	var fact := _fact(time, "zzz.step." + kind, station)
	fact.vaisseau = vessel
	fact.etape = {"genre": kind, "station": station}
	if good != null:
		fact.etape.bien = good
	if quantity != null:
		fact.etape.quantite = quantity
	return fact


## A flight on a bent line of the kernel plane, with 16 equal intervals and the
## switch, up to its end or the end of the history.
func _flight_row(origin: int, destination: int, departure: int, switch: int, arrival: int,
		end: int, history_end := -1) -> Dictionary:
	var last := end if history_end < 0 else mini(end, history_end)
	var times: Array = []
	for index in 17:
		times.append(departure + (last - departure) * index / 16)
	if switch <= last and not switch in times:
		times.append(switch)
	times.sort()
	var from := Vector2i(1000000, -2000000)
	var to := Vector2i(9000000, 4000000)
	var points: Array = times.map(func(time: int) -> Dictionary:
		var share := float(time - departure) / (arrival - departure)
		var bulge := sin(PI * share)
		return {"t_ms": time,
				"x_m": roundi(lerpf(from.x, to.x, share) - 1500000.0 * bulge),
				"y_m": roundi(lerpf(from.y, to.y, share) + 2000000.0 * bulge),
				"vx_mm_s": 1000000 + roundi(3000000.0 * share),
				"vy_mm_s": -500000 + roundi(900000.0 * bulge)})
	return {"depart_ms": departure, "bascule_ms": switch, "arrivee_ms": arrival, "fin_ms": end,
			"origine": origin, "destination": destination, "panne": false,
			"point_depart": {"x_m": from.x, "y_m": from.y},
			"point_arrivee": {"x_m": to.x, "y_m": to.y}, "points": points}


## What the table of the specification says of a vessel of the fixture at a time.
func _expected_place(data: Dictionary, vessel: Dictionary, time: int) -> Dictionary:
	if time < 0 or time > data.fin_ms:
		return {"kind": "outside"}
	var station: Variant = null
	for point in vessel.points:
		if point.t_ms <= time:
			station = point.station
	if station != null:
		return {"kind": "docked", "station": station}
	var flight := {}
	for each in vessel.vols:
		if each.depart_ms <= time:
			flight = each
	if time < flight.fin_ms:
		return {"kind": "flying", "flight": flight}
	if flight.panne:
		return {"kind": "absent"}
	return {"kind": "arrived", "station": flight.destination}


## Position and velocity between two points of a flight, on straight lines.
func _expected_motion(flight: Dictionary, time: int) -> Array:
	var before: Dictionary = flight.points[0]
	var after: Dictionary = flight.points[0]
	for point in flight.points:
		after = point
		if point.t_ms > time:
			break
		before = point
	var share := 0.0
	if after.t_ms > before.t_ms:
		share = clampf(float(time - before.t_ms) / (after.t_ms - before.t_ms), 0.0, 1.0)
	return ["x_m", "y_m", "vx_mm_s", "vy_mm_s"].map(func(name: String) -> float:
		return lerpf(before[name], after[name], share))


func _station_body(station: int) -> String:
	return {2: "zz_moon", 3: "zz_rock", 5: "zz_second"}[station]


## The point of the map of a flying vessel, from the formula of the specification.
func _expected_point(data: Dictionary, flight: Dictionary, time: int) -> PackedFloat64Array:
	var state: RefCounted = app.state
	var origin := _station_body(flight.origine)
	var destination := _station_body(flight.destination)
	var moons := ["zz_moon", "zz_second"]
	var centre := "zz_alpha" if origin in moons and destination in moons else "zz_star"
	var relative := func(body: String, at: int) -> Vector3:
		var jd := History.jd_of(state, at)
		var found := Orbit.position(state.model, body, jd)
		var base := Orbit.position(state.model, centre, jd)
		return Vector3(found[0] - base[0], found[1] - base[1], found[2] - base[2])
	var start: Vector3 = relative.call(origin, flight.depart_ms)
	var chord: Vector3 = relative.call(destination, flight.arrivee_ms) - start
	var tilted := destination if destination != centre else origin
	var orbit: Dictionary = state.model.bodies[tilted].orbit
	var inclination := deg_to_rad(orbit.i_deg)
	var node := deg_to_rad(orbit.node_deg)
	var normal := Vector3(sin(inclination) * sin(node), -sin(inclination) * cos(node),
			cos(inclination))
	normal = (normal - chord * (normal.dot(chord) / chord.length_squared())).normalized()
	var motion := _expected_motion(flight, time)
	var line := Vector2(flight.point_arrivee.x_m - flight.point_depart.x_m,
			flight.point_arrivee.y_m - flight.point_depart.y_m)
	var from := Vector2(motion[0] - flight.point_depart.x_m,
			motion[1] - flight.point_depart.y_m)
	var local := start + chord * (from.dot(line) / line.length_squared()) \
			+ normal.cross(chord) * (line.cross(from) / line.length_squared())
	var base := Orbit.position(state.model, centre, History.jd_of(state, time))
	return PackedFloat64Array([base[0] + local.x, base[1] + local.y, base[2] + local.z])


## The screen position of a point of the map in the current view.
func _projected(at: PackedFloat64Array) -> Vector2:
	var view: Dictionary = MapView.camera(app.state, app.canvas.size)
	var centre: PackedFloat64Array = app.state.centre()
	var screen: PackedFloat64Array = MapView.to_screen(view, MapView.view_coordinates(
			view, at[0] - centre[0], at[1] - centre[1], at[2] - centre[2]))
	return Vector2(screen[0], screen[1])


## The followed vessel 9 is at the centre in flight, its station body otherwise;
## returns its situation.
func _expect_followed(data: Dictionary, time: int) -> String:
	var expected := _expected_place(data, data.vaisseaux[0], time)
	if expected.kind == "flying":
		var marker := _marker(MapView.markers(app.state, app.canvas.size), "vessel:9")
		expect(not marker.is_empty()
				and marker.position.distance_to(app.canvas.size / 2.0) < 0.01,
				"the vessel in flight at %d: %s" % [time, marker.get("position")])
		var wanted := _expected_point(data, expected.flight, time)
		var centre: PackedFloat64Array = app.state.centre()
		expect(absf(centre[0] - wanted[0]) + absf(centre[1] - wanted[1])
				+ absf(centre[2] - wanted[2]) < 0.01, "centre at %d" % time)
	elif expected.has("station"):
		_expect_centred(_station_body(expected.station))
	return expected.kind


## The row of a call step, as the tile writes it.
func _expected_step(state: RefCounted, names: Dictionary, fact: Dictionary) -> String:
	var when := History.date_and_time(state, fact.t_ms)
	var step: Dictionary = fact.etape
	var parts: Array = ["%s %s" % when, texts.text("step." + step.genre)]
	if step.station != null:
		parts.append(names[int(step.station)])
	if step.has("bien"):
		parts.append({1: "zz.good.one", 2: "zz.good.two"}[int(step.bien)])
	if step.has("quantite"):
		parts.append("%s t" % History.thousandths(int(step.quantite)))
	return " · ".join(parts)


## The texts of a tile as shown: its title, then its rows and buttons.
func _tile_texts(key: String) -> Array:
	var tile: Dictionary = app.dashboard.tile(key)
	if tile.is_empty():
		return []
	var found: Array = [tile.title.text]
	for measure in tile.measures:
		for part in ["name", "value", "delta", "low", "high"]:
			found.append(measure[part].text)
	for row in tile.rows:
		found.append(row.label.text)
	for button in tile.buttons:
		found.append(button.text)
	return found


## Everything the right panel writes.
func _shown_text() -> String:
	if app.dashboard == null or not app.dashboard.visible:
		return app.sheet_label.text
	var found: Array = []
	for tile in app.dashboard.shown:
		found.append_array(_tile_texts(tile.key))
	return "\n".join(found)


func _alerted(label: Label) -> bool:
	return label.has_theme_color_override("font_color") and label.get_theme_color("font_color") \
			== Color(app.state.settings.dashboard.alert_color)


## A world time between two bounds; the generator draws 32 bits only.
func _random_time(random: RandomNumberGenerator, first: int, last: int) -> int:
	return clampi(first + int(random.randf() * (last - first)), first, last)


func _history_refused(path: String, key: String, args: Dictionary, view := {},
		entries := 4) -> void:
	history_file = path
	await _open(_view_data() if view.is_empty() else view)
	if args.has("path"):
		args.path = path
	var expected := texts.text(key, args)
	expect(app.history_label.visible and app.history_label.text == expected,
			"expected refusal: %s, found: %s" % [expected, app.history_label.text])
	expect(app.state.history.is_empty() and app.feed == null,
			"a refused history is shown: " + key)
	var stations: int = app.state.world.keys.filter(func(key: String) -> bool:
		return key.begins_with("station:")).size()
	expect(app.state.world.keys.size() == entries
			and _listed().size() == stations + app.state.model.ids.size()
			and not app.world_label.visible,
			"a refused history loses bodies, stations or vessels: " + key)


func _open_history(data: Dictionary) -> void:
	history_file = _write(data)
	await _open(_view_data())
	expect(not app.history_label.visible, "history refused: " + app.history_label.text)


func _fact(time: int, type: String, station: Variant, fields := {}) -> Dictionary:
	return {"t_ms": time, "type": type, "station": station, "champs": fields}


## Two stations of the fictitious world and one the map does not show.
func _history_data() -> Dictionary:
	var day := History.DAY_MS
	var market := func(station: int, good: int) -> Dictionary:
		return {"station": station, "bien": good, "points": [
			{"t_ms": 0, "stock": 100000, "prix": 1000, "non_servie": 0},
			{"t_ms": 7 * day, "stock": 90500, "prix": 1100, "non_servie": 20},
		]}
	return {
		"version_format": 3,
		"fin_ms": 30 * day,
		"stations": [{"id": 2, "nom": "Zz Quai"}, {"id": 3, "nom": "Zz Depot"},
				{"id": 8, "nom": "Zz Away"}],
		"biens": [{"id": 1, "designation": "zz.good.one", "unite": "zz.unit"},
				{"id": 2, "designation": "zz.good.two", "unite": "zz.unit"}],
		"categories": [{"id": 1, "designation": "zz.category"}],
		"marches": [market.call(2, 1), market.call(2, 2)],
		"populations": [{"station": 2, "categorie": 1, "points": [
				{"t_ms": 0, "adultes": 40, "enfants": 4}]}],
		"caisses": [{"station": 2, "points": [
				{"t_ms": 0, "solde": 5000}, {"t_ms": 7 * day, "solde": 4000}]}],
		"faits": [
			_fact(0, "zzz.first.thing", null),
			_fact(7 * day, "zzz.before.thing", 2),
			_fact(7 * day, "zzz.second.thing", 2, {"zz_amount": 12, "zz_list": [1, "zz"]}),
			_fact(14 * day + 3600000, "yyy.away.thing", 8),
		],
		"classes_vaisseau": [{"id": "zz_type", "designation": "zz.vessel_class"}],
		"modules": [{"id": "zz_jet", "designation": "onboard_system.thruster"},
				{"id": "zz_tank", "designation": "zz.vessel_module.tank"},
				{"id": "zz_hold", "designation": "zz.module.hold"}],
		"proprietes": [{"id": "zz_mass", "designation": "zz.property", "unite": "zz.unit"},
				{"id": "zz_thrust", "designation": "property.thrust", "unite": "unit.newton"}],
		"vaisseaux": [
			_vessel(9, "Zz Barque", [_vessel_point(0, 2, 12000, [_container(38, null, 0, null)])]),
			_vessel(6, "Zz Drifter", [_vessel_point(0, 2, 100, [])]),
		],
	}


func _vessel(id: int, name: String, points: Array) -> Dictionary:
	var module := func(model: String, state: String) -> Dictionary:
		return {"id": 1, "modele": model, "etat": state}
	return {
		"id": id, "nom": name, "immatriculation": "ZZ-%d" % id, "classe": "zz_type",
		"pavillon": "libre", "proprietaire": "Zz Owner", "capacite_reservoir": 24000,
		"capacite_caisson": 10000,
		"caracteristiques": [{"propriete": "zz_mass", "valeur": 60000},
				{"propriete": "zz_thrust", "valeur": 1216440}],
		"systemes": [
			{"categorie": "zz_drive", "modules": [module.call("zz_jet", "operational"),
					module.call("zz_jet", "operational"), module.call("zz_tank", "operational")]},
			{"categorie": "cargo", "modules": [module.call("zz_hold", "zz_broken")]},
		],
		"points": points, "vols": [],
	}


func _vessel_point(time: int, station: Variant, fuel: Variant, containers: Array) -> Dictionary:
	return {"t_ms": time, "station": station, "carburant": fuel, "caissons": containers}


func _container(id: int, good: Variant, quantity: int, owner: Variant) -> Dictionary:
	return {"id": id, "bien": good, "quantite": quantity, "destinataire": owner}


# --- Assertions and application ---

# PAL-T01
func test_tiers() -> bool:
	var bodies: Array = [{"id": "zz_star", "type": "star"}, _planet("zz_alpha", _orbit(AU_KM, 0))]
	# Diameters on and just under each threshold, and no size.
	var radii := {"zz_a": 50.0, "zz_b": 49.999, "zz_c": 10.0, "zz_d": 9.999}
	for index in SMALL_TYPES.size():
		for id in radii:
			var body := _small("%s%d" % [id, index], SMALL_TYPES[index], _orbit(2.0 * AU_KM, 0))
			bodies.append(_sized(body, radii[id]))
	bodies.append(_small("zz_e0", "comet", _orbit(2.0 * AU_KM, 0)))
	bodies.append(_satellite("zz_f0", "zz_alpha", _orbit(1000, 0)))
	var state := MapState.new(_load(_data("149597870700", bodies)))
	state.settings.detail.reach_factor = 1e18
	var cases := [[200.0, "a"], [5.0, "a"], [4.999, "abc"], [0.5, "abc"], [0.499, "abcdef"]]
	for case in cases:
		state.distance_au = case[0]
		var expected: Array = state.model.ids.filter(func(id: String) -> bool:
			return id in ["zz_star", "zz_alpha"] or id[3] in case[1])
		expect(state.choice().ids == expected,
				"kept at %s au: %s" % [case[0], state.choice().ids])
	return true


# PAL-T02
func test_reach() -> bool:
	var bodies: Array = [{"id": "zz_star", "type": "star"},
			_planet("zz_alpha", _orbit(AU_KM, 0)), _planet("zz_beta", _orbit(5.0 * AU_KM, 0))]
	var small := {
		"zz_near": _orbit(1.1 * AU_KM, 0), "zz_far": _orbit(3.0 * AU_KM, 0),
		"zz_cross": _orbit(3.0 * AU_KM, 0, 0.7), "zz_inner": _orbit(0.3 * AU_KM, 0),
	}
	for id in small:
		bodies.append(_sized(_small(id, "asteroid", small[id]), 50.0))
	for moon in [["zz_own", "zz_alpha", 0.001], ["zz_outer", "zz_alpha", 0.3],
			["zz_other", "zz_beta", 0.001]]:
		bodies.append(_sized(_satellite(moon[0], moon[1], _orbit(moon[2] * AU_KM, 0)), 15.0))
	var state := MapState.new(_load(_data("149597870700", bodies)))
	state.activate("zz_alpha", false)
	var always := ["zz_alpha", "zz_beta", "zz_star"]
	# Five times the camera distance: 0.25 au around a body 1 au from the star.
	state.distance_au = 0.05
	var near: Array = always + ["zz_cross", "zz_near", "zz_own"]
	near.sort()
	expect(state.choice().ids == near, "kept from near: %s" % [state.choice().ids])
	state.distance_au = 1.0
	var far := Array(state.model.ids)
	expect(state.choice().ids == far, "kept from farther: %s" % [state.choice().ids])
	return true


# PAL-T03
func test_kept_budget() -> bool:
	var bodies: Array = [{"id": "zz_star", "type": "star"}, _planet("zz_alpha", _orbit(10000, 0))]
	for body in [["zz_d", 100.0], ["zz_c", 200.0], ["zz_b", 200.0], ["zz_a", 300.0]]:
		bodies.append(_sized(_small(body[0], "asteroid", _orbit(15000, 0)), body[1]))
	bodies.append(_small("zz_0", "asteroid", _orbit(15000, 0)))
	var state := MapState.new(_load(_data("149597870700", bodies)))
	state.settings.detail.tiers = [{"from_au": 0.0, "min_diameter_km": 0.0}]
	state.settings.detail.reach_factor = 1e18
	var cases := [[2, [], true], [3, ["zz_a"], true], [4, ["zz_a", "zz_b"], true],
			[6, ["zz_a", "zz_b", "zz_c", "zz_d"], true],
			[7, ["zz_0", "zz_a", "zz_b", "zz_c", "zz_d"], false]]
	for case in cases:
		state.settings.detail.kept_body_budget = case[0]
		var expected: Array = ["zz_alpha", "zz_star"] + case[1]
		expected.sort()
		var choice: Dictionary = state.choice()
		expect(choice.ids == expected and choice.capped == case[2],
				"budget %d: %s, capped %s" % [case[0], choice.ids, choice.capped])
		expect(Detail.choose(state).ids == choice.ids, "two choices differ")
		state.rotate(40, 25)
		expect(state.choice().ids == choice.ids, "turning the view changes the choice")
	return true


# PAL-T04
func test_computed_positions() -> bool:
	var bodies: Array = [{"id": "zz_star", "type": "star"}]
	for index in 8:
		bodies.append(_planet("zz_p%d" % index, _orbit((index + 1) * AU_KM, index * 40)))
	for index in 400:
		var moon := _satellite("zz_m%03d" % index, "zz_p%d" % (index % 8),
				_orbit(100000.0 + index * 5000.0, index * 7))
		bodies.append(_sized(moon, 250.0 if index < 8 else 5.0))
	for index in 9591:
		var body := _small("zz_s%04d" % index, SMALL_TYPES[index % SMALL_TYPES.size()],
				_orbit((1.0 + index % 40 * 0.1) * AU_KM, index * 3))
		bodies.append(_sized(body, 5.0 + index % 300))
	await _open_with_tiers(_data("149597870700", bodies))
	var state: RefCounted = app.state
	var size: Vector2 = app.canvas.size
	var budget: int = state.settings.detail.kept_body_budget
	state.satellite_orbits = true
	state.small_body_orbits = true
	state.small_body_names = true
	var capped := 0
	for case in [["zz_star", 80.0], ["zz_star", 1.0], ["zz_p1", 0.4], ["zz_p1", 0.001]]:
		state.activate(case[0], false)
		state.distance_au = case[1]
		state.jd += 1.0
		MapView.markers(state, size)
		for id in MapView.orbit_ids(state, size):
			var line := Orbit.line(state.model.bodies[id].orbit, state.jd,
					MapView.segments(state, id, size))
			MapView.orbit_strips(state, size, id, line)
		app._refresh()
		# Here the bodies kept in any case are fewer than the budget.
		expect(state.positions.size() <= budget,
				"%d positions at %s au" % [state.positions.size(), case[1]])
		capped += 1 if state.choice().capped else 0
	expect(capped > 0, "the fixture never reaches the budget")
	# Every position goes through the state, which counts them.
	for file in DirAccess.get_files_at("res://scripts"):
		if file.ends_with(".gd"):
			var source := FileAccess.get_file_as_string("res://scripts/" + file)
			expect(not source.contains("Orbit.position("), file + " computes positions apart")
	return true


# PAL-T05
func test_always_kept() -> bool:
	var data := _view_data()
	data.corps.append(_sized(_satellite("zz_major", "zz_beta", _orbit(3000, 0)), 200.0))
	data.corps.append(_sized(_satellite("zz_minor", "zz_beta", _orbit(4000, 0)), 1.0))
	data.corps.append(_satellite("zz_port", "zz_beta", _orbit(5000, 0)))
	await _open_with_tiers(data)
	var state: RefCounted = app.state
	state.world = {"keys": [], "entries": {"station:1": {"body": "zz_port"}}}
	state.settings.detail.tiers = [{"from_au": 0.0, "min_diameter_km": 1000.0}]
	state.settings.detail.kept_body_budget = 1
	var base := ["zz_alpha", "zz_beta", "zz_major", "zz_port", "zz_star"]
	expect(state.choice().ids == base, "kept in any case: %s" % [state.choice().ids])
	state.activate("zz_pebble", false)
	state.activate("zz_minor", true)
	var chosen: Array = base + ["zz_minor", "zz_pebble"]
	chosen.sort()
	expect(state.choice().ids == chosen, "selected and measured: %s" % [state.choice().ids])
	state.world = {"keys": [], "entries": {}}
	state.activate("zz_star", false)
	state.measured_id = ""
	app._refresh()
	expect(not "zz_rock" in state.choice().ids, "the rock is kept unasked")
	expect("zz_rock" in _listed(), "a body not kept leaves the list")
	_click_row("zz_rock", false)
	expect(state.selected_id == "zz_rock" and "zz_rock" in state.choice().ids,
			"a body chosen in the list is not kept")
	expect(MapView.markers(state, app.canvas.size).any(
			func(m: Dictionary) -> bool: return m.id == "zz_rock"), "no marker for it")
	return true


# PAL-T06
func test_detail_mention() -> bool:
	await _open_with_tiers(_view_data())
	var state: RefCounted = app.state
	for case in [[80.0, "100"], [1.0, "20"], [0.1, ""]]:
		state.distance_au = case[0]
		app._refresh()
		var expected: String = texts.text("detail.all") if case[1].is_empty() \
				else texts.text("detail.min_diameter", {"km": case[1]})
		expect(app.detail_label.text == expected, "at %s au: %s" % [case[0], app.detail_label.text])
	state.settings.detail.reach_factor = 1e18
	state.settings.detail.kept_body_budget = 1
	app._refresh()
	expect(app.detail_label.text == texts.text("detail.capped",
			{"tier": texts.text("detail.all")}), app.detail_label.text)
	expect(app.detail_label.is_visible_in_tree(), "the tier is not shown")
	return true


# PAL-T07
func test_estimated_size() -> bool:
	var data := _view_data()
	_body(data, "zz_rock").size = {"mean_radius_km": 62.5, "statut": "DÉCISION DE CONCEPTION",
			"estimated_from": {"h": 5.5, "albedo": 0.125}}
	await _open_with_tiers(data)
	app.state.activate("zz_rock", false)
	app._refresh()
	var section: Array = []
	for found in BodySheet.sections(app.state, texts):
		if found.title == "group.size":
			section = found.rows
	expect(section == [["label.estimated_radius_km", "62.5"], ["label.magnitude_h", "5.5"],
			["label.drawn_albedo", "0.125"], ["label.source_status", "DÉCISION DE CONCEPTION"]],
			"estimated size: %s" % [section])
	expect("zz_rock" in app.state.choice().ids, "an estimated size does not count")
	_body(data, "zz_rock").size.estimated_from = 3
	await _refused(_write(data), "refusal.invalid_field",
			{"field": "zz_rock.size.estimated_from"})
	return true


# TX-T02
func test_rotation_export() -> bool:
	var data := _view_data()
	data.version_format = 3
	await _refused(_write(data), "refusal.format_version", {"version": 3.0})
	var rock_rotation := _rotation([1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 4.0, 0.0])
	data = _view_data()
	_body(data, "zz_rock").rotation = rock_rotation
	await _open(data)
	expect(app.state != null, "a complete orientation is refused")
	for damage in ["pole_ra_deg", "pole_dec_deg", "meridian_deg"]:
		for value in [null, [1.0, 2.0], [1.0, 2.0, "zz"], 5.0]:
			data = _view_data()
			var rotation: Dictionary = rock_rotation.duplicate(true)
			if value == null:
				rotation.erase(damage)
			else:
				rotation[damage] = value
			_body(data, "zz_rock").rotation = rotation
			await _refused(_write(data), "refusal.invalid_field",
					{"field": "zz_rock.rotation." + damage})
	data = _view_data()
	_body(data, "zz_rock").rotation = rock_rotation
	data.constantes.pop_back()
	await _refused(_write(data), "refusal.invalid_field", {"field": "obliquity_arcsec"})
	return true


# TX-T03
func test_orientation() -> bool:
	const J2000 := 2451545.0
	var upright := [0.0, 0.0, 0.0]
	var cases := [
		# pole ra, pole dec, meridian, days, obliquity, expected pole, expected meridian
		[upright, [90.0, 0, 0], [0.0, 90.0, 0], 0.0, "0", [0, 0, 1], [0, 1, 0]],
		[upright, [90.0, 0, 0], [0.0, 90.0, 0], 1.0, "0", [0, 0, 1], [-1, 0, 0]],
		[upright, [90.0, 0, 0], [0.0, -90.0, 0], 1.0, "0", [0, 0, 1], [1, 0, 0]],
		[upright, [30.0, 0, 0], [0.0, 90.0, 0], 0.0, "0", [sqrt(0.75), 0, 0.5], [0, 1, 0]],
		[upright, [30.0, 60.0, 0], [0.0, 0, 0], 36525.0, "0", [0, 0, 1], [0, 1, 0]],
		[[90.0, 0, 0], [30.0, 0, 0], [0.0, 0, 0], 0.0, "0", [0, sqrt(0.75), 0.5], [-1, 0, 0]],
		[upright, [90.0, 0, 0], [0.0, 0, 1.0], 10.0, "0", [0, 0, 1],
				[cos(deg_to_rad(190)), sin(deg_to_rad(190)), 0]],
		# An obliquity of a quarter turn sends the equatorial pole onto +y.
		[upright, [90.0, 0, 0], [0.0, 0, 0], 0.0, "324000", [0, 1, 0], [0, 0, -1]],
	]
	for case in cases:
		var data := _view_data()
		_body(data, "zz_rock").rotation = _rotation(case[0], case[1], case[2])
		data.constantes[1].valeur = case[4]
		var axes: Array = Orientation.axes(_load(data), "zz_rock", J2000 + case[3])
		for pair in [[axes[2], case[5]], [axes[0], case[6]]]:
			for axis in 3:
				expect(absf(pair[0][axis] - pair[1][axis]) < 1e-9,
						"%s: %s instead of %s" % [case, pair[0], pair[1]])
		var across := PackedFloat64Array()
		for axis in 3:
			var i := (axis + 1) % 3
			var j := (axis + 2) % 3
			across.append(axes[2][i] * axes[0][j] - axes[2][j] * axes[0][i])
		for axis in 3:
			expect(absf(across[axis] - axes[1][axis]) < 1e-9, "the frame is not direct")
	var unknown: Array = Orientation.axes(_load(_view_data()), "zz_rock", J2000 + 12.3)
	expect(unknown == [PackedFloat64Array([1, 0, 0]), PackedFloat64Array([0, 1, 0]),
			PackedFloat64Array([0, 0, 1])], "unknown orientation: %s" % [unknown])
	for case in [[[1, 0, 0], 0, 0], [[0, 1, 0], 0, 90], [[0, -1, 0], 0, 270],
			[[0, 0, 1], 90, 0], [[-sqrt(0.5), 0, -sqrt(0.5)], -45, 180]]:
		var found := Orientation.lat_lon(PackedFloat64Array(case[0]))
		expect(absf(found[0] - case[1]) < 1e-9 and absf(found[1] - case[2]) < 1e-9,
				"%s gives %s" % [case[0], found])
	return true


# TX-T04
func test_earth_at_noon() -> bool:
	var path := Main.path_from_arguments(PackedStringArray())
	if not FileAccess.file_exists(path):
		print("TX-T04 omitted: no astronomical export at ", path)
		return true
	var result := ExportLoader.load_file(path)
	expect(result.has("model"), "the export is refused: %s" % result)
	if not result.has("model"):
		return true
	var model: Dictionary = result.model
	var noon := 2451545.0
	var earth := Orbit.position(model, "earth", noon)
	var distance := sqrt(earth[0] * earth[0] + earth[1] * earth[1] + earth[2] * earth[2])
	var sun := PackedFloat64Array(
			[-earth[0] / distance, -earth[1] / distance, -earth[2] / distance])
	var found := Orientation.lat_lon(
			Orientation.to_body(Orientation.axes(model, "earth", noon), sun))
	var longitude := fposmod(found[1] + 180.0, 360.0) - 180.0
	expect(absf(longitude) < 2.0, "sub-solar longitude at noon: %f" % longitude)
	return true


# TX-T05
func test_surface_choice() -> bool:
	var model := _load(_surface_data())
	var surfaces := Surfaces.new(_catalog())
	var cases := {
		"zz_alpha": ["real", ""], "zz_beta": ["plain", "missing"],
		"zz_star": ["plain", ""], "zz_moon": ["generic", "missing"],
		"zz_rock": ["generic", "hash"], "zz_pebble": ["generic", ""],
		"zz_gamma": ["plain", ""],
	}
	for id in cases:
		var found: Dictionary = surfaces.of(model, id)
		expect([found.kind, found.refused] == cases[id], "%s: %s" % [id, found])
		expect(found.kind == "plain" or FileAccess.file_exists(found.path),
				"%s: no file %s" % [id, found.path])
	expect(surfaces.of(model, "zz_alpha").centre_longitude_deg == 180.0, "centre longitude")
	# Without a catalog, or with a damaged one, the map still opens.
	for catalog in [folder.get_current_dir().path_join("no_catalog.json"), _write_raw("{ zz")]:
		var bare := Surfaces.new(catalog)
		expect(bare.of(model, "zz_alpha").kind == "plain", "planet without a catalog")
		expect(bare.of(model, "zz_rock").kind == "plain", "rock without a catalog")
	textures_file = _catalog()
	await _open(_surface_data())
	app.state.activate("zz_alpha", false)
	app._refresh()
	await process_frame
	await process_frame
	expect(app.refusal_label == null and app.canvas.disc_count() > 0, "no disc drawn")
	textures_file = ""
	return true


# TX-T06
func test_generic_families() -> bool:
	var data := _view_data()
	var cases := [
		["asteroid", "", "rocky"], ["near_earth_asteroid", "", "rocky"],
		["satellite", "", "rocky"], ["trans_neptunian", "", "icy"], ["comet", "", "dark"],
		["jupiter_trojan", "", "dark"], ["asteroid", "rocky", "rocky"],
		["comet", "metallic", "metallic"], ["satellite", "icy", "icy"],
	]
	for index in cases.size():
		var body := _small("zz_f%d" % index, cases[index][0], _orbit(30000, index * 7))
		if not cases[index][1].is_empty():
			body.category = {"value": cases[index][1], "statut": "CHOIX FICTIF"}
		data.corps.append(body)
	for index in 60:
		data.corps.append(_small("zz_v%d" % index, "asteroid", _orbit(40000, index * 6)))
	var model := _load(data)
	var first := Surfaces.new()
	var again := Surfaces.new()
	for index in cases.size():
		var found: Dictionary = first.of(model, "zz_f%d" % index)
		expect(found.kind == "generic" and found.path.get_file().begins_with(cases[index][2] + "_"),
				"%s: %s" % [cases[index], found])
	var variants := {}
	for index in 60:
		var id := "zz_v%d" % index
		var found: Dictionary = first.of(model, id)
		expect(found == again.of(model, id), id + " changes from one reading to the next")
		expect(found.centre_longitude_deg >= 0.0 and found.centre_longitude_deg < 360.0, "offset")
		variants[found.path] = true
	expect(variants.size() == 3, "variants used: %s" % [variants.keys()])
	for family in ["rocky", "metallic", "icy", "dark"]:
		for variant in 3:
			var path := first.generic_path(family, variant)
			var image := Image.load_from_file(path)
			expect(image != null and image.get_size() == Vector2i(1024, 512),
					"generic image: " + path)
	return true


# TX-T08
func test_globe() -> bool:
	var random := RandomNumberGenerator.new()
	random.seed = 11
	for _draw in 500:
		var k := 2.0 + pow(random.randf(), 3) * 2000.0
		var radius := sqrt(random.randf()) * 0.999
		var angle := random.randf() * TAU
		var point := Vector2(cos(angle), sin(angle)) * radius
		var normal := Globe.normal_at(point.x, point.y, k)
		expect(normal.size() == 3, "inside the disc: %s" % point)
		var length := sqrt(normal[0] ** 2 + normal[1] ** 2 + normal[2] ** 2)
		expect(absf(length - 1.0) < 1e-9, "normal length %f" % length)
		# Through latitude and longitude, then back to the disc.
		var found := Orientation.lat_lon(normal)
		var latitude := deg_to_rad(found[0])
		var longitude := deg_to_rad(found[1])
		var back := Globe.to_disc(PackedFloat64Array([cos(latitude) * cos(longitude),
				cos(latitude) * sin(longitude), sin(latitude)]), k)
		expect(absf(back[0] - point.x) < 1e-6 and absf(back[1] - point.y) < 1e-6,
				"%s comes back as %s (k = %f)" % [point, back, k])
	expect(Globe.normal_at(0.8, 0.8, 3.0).is_empty(), "outside the disc")

	# The centred body seen from the camera: the middle of the disc is the point
	# under the camera, east to the right, north up.
	var data := _view_data()
	_sized(_body(data, "zz_alpha"), 1000.0)
	var state := MapState.new(_load(data))
	state.selected_id = "zz_alpha"
	state.distance_au = 5000.0 / state.model.au_km
	for view_angles in [[0.0, 0.0], [30.0, 40.0], [-120.0, -15.0]]:
		state.yaw_deg = view_angles[0]
		state.pitch_deg = view_angles[1]
		var marker := _marker(MapView.markers(state, SIZE), "zz_alpha")
		var disc: Dictionary = Globe.disc(state, MapView.camera(state, SIZE), marker.id)
		expect(absf(disc.k - 5.0) < 1e-9, "distance in radii: %f" % disc.k)
		var middle := Orientation.lat_lon(
				Globe.to_body_point(disc, Globe.normal_at(0.0, 0.0, disc.k)))
		expect(absf(middle[0] - view_angles[1]) < 1e-6
				and absf(middle[1] - fposmod(view_angles[0], 360.0)) < 1e-6,
				"under the camera at %s: %s" % [view_angles, middle])
		var east := Orientation.lat_lon(
				Globe.to_body_point(disc, Globe.normal_at(0.2, 0.0, disc.k)))
		var turned := fposmod(east[1] - middle[1] + 180.0, 360.0) - 180.0
		expect(turned > 0.0, "east is not to the right: %f" % turned)
		var north := Orientation.lat_lon(
				Globe.to_body_point(disc, Globe.normal_at(0.0, 0.2, disc.k)))
		expect(north[0] > middle[0], "north is not up")
	for case in [[0.0, 0.0, 0.0, 0.5, 0.5], [90.0, 0.0, 0.0, 0.5, 0.0],
			[-90.0, 90.0, 0.0, 0.75, 1.0], [0.0, 10.0, 190.0, 0.0, 0.5]]:
		var uv := Globe.uv(case[0], case[1], case[2])
		expect(absf(uv[0] - case[3]) < 1e-9 and absf(uv[1] - case[4]) < 1e-9,
				"%s gives %s" % [case, uv])
	return true


# TX-T09
func test_discs_change_nothing() -> bool:
	var found: Array = []
	for catalog in [folder.get_current_dir().path_join("no_catalog.json"), _catalog()]:
		textures_file = catalog
		await _open(_surface_data())
		app.state.activate("zz_alpha", false)
		app._refresh()
		await process_frame
		await process_frame
		var size: Vector2 = app.canvas.size
		var markers: Array = MapView.markers(app.state, size)
		var picked: Array = []
		for step in 100:
			picked.append(MapView.pick(markers,
					Vector2(step % 10, step / 10) / 10.0 * size + Vector2(7, 5)))
		found.append([markers, picked, _positions()])
		var discs: Array = markers.filter(
				func(marker: Dictionary) -> bool: return marker.get("true_size", false))
		expect(app.canvas.disc_count() == discs.size() and discs.size() > 0,
				"%d discs drawn for %d" % [app.canvas.disc_count(), discs.size()])
	expect(found[0] == found[1], "textures change the markers")
	textures_file = ""
	return true


# TX-T10
func test_surface_sheet() -> bool:
	textures_file = _catalog()
	await _open(_surface_data())
	var sheet := func(id: String) -> Dictionary:
		app.state.activate(id, false)
		app._refresh()
		return _sheet().get("group.surface", {})
	var real: Dictionary = sheet.call("zz_alpha")
	expect(real == {"label.surface": "carte réelle", "label.source_status": "CHOIX FICTIF",
			"label.credit": "Zz Atelier", "label.licence": "Zz Licence",
			"label.source_key": "zzcle",
			"label.orientation": "publiée (pôle et méridien d'origine)"},
			"sheet of a real map: %s" % [real])
	expect(_sheet()["group.simplifications"].has("simplification.texture_gaps_completed"),
			"simplification of the real map")
	expect(app.sheet_label.text.contains("Zz Atelier"), "credit not on screen")
	var generic: Dictionary = sheet.call("zz_pebble")
	expect(generic.get("label.surface") == "générique (surface inventée)"
			and not generic.has("label.credit"), "sheet of a generic surface: %s" % [generic])
	expect(sheet.call("zz_moon").get("label.surface")
			== "générique (surface inventée) ; fichier absent de ce poste", "missing file")
	expect(sheet.call("zz_rock").get("label.surface")
			== "générique (surface inventée) ; fichier refusé (empreinte différente)",
			"wrong fingerprint")
	expect(sheet.call("zz_beta").get("label.surface")
			== "couleur unie ; fichier absent de ce poste", "plain with a missing file")
	expect(sheet.call("zz_star") == {}, "an unsized body has a surface")
	expect(app.texts.missing.is_empty(), "missing keys: %s" % [app.texts.missing])
	textures_file = ""
	return true


# TX-T11
func test_lighting() -> bool:
	var sun := PackedFloat64Array([0, 1, 0])
	for case in [[[0, 1, 0], 1.0], [[0, -1, 0], 0.25], [[1, 0, 0], 0.25],
			[[sqrt(0.75), 0.5, 0], 0.625]]:
		var found := Globe.lit(PackedFloat64Array(case[0]), sun, 0.25)
		expect(absf(found - case[1]) < 1e-9, "%s lit at %f" % [case[0], found])
	var data := _surface_data()
	_sized(_body(data, "zz_star"), 100.0)
	var state := MapState.new(_load(data))
	var view := MapView.camera(state, SIZE)
	expect(Globe.disc(state, view, "zz_star").night == 1.0, "the star has a night side")
	var alpha: Dictionary = Globe.disc(state, view, "zz_alpha")
	expect(alpha.night == 0.25, "night side: %f" % alpha.night)
	# The Sun of zz_alpha, at (10000, 0, 0), is toward -x; its meridian is along +y.
	var expected := Orientation.to_body(Orientation.axes(state.model, "zz_alpha", state.jd),
			PackedFloat64Array([-1, 0, 0]))
	for axis in 3:
		expect(absf(alpha.sun[axis] - expected[axis]) < 1e-9, "direction of the Sun")
	return true


func _rotation(ra: Array, dec: Array, meridian: Array) -> Dictionary:
	return {"period_hours": 1.0, "pole_ra_deg": ra, "pole_dec_deg": dec,
			"meridian_deg": meridian, "source": "zz_src"}


## Sized bodies for each case of the surface table.
func _surface_data() -> Dictionary:
	var data := _view_data()
	for id in ["zz_alpha", "zz_beta", "zz_moon", "zz_rock", "zz_pebble"]:
		_sized(_body(data, id), 400.0)
	_body(data, "zz_alpha").rotation = _rotation([0, 0, 0], [90, 0, 0], [0, 5, 0])
	data.corps.append(_sized(_planet("zz_gamma", _orbit(10000, 200)), 400.0))
	return data


## A catalog of fictitious real maps: one usable, two absent, one altered.
func _catalog() -> String:
	var directory := folder.get_current_dir()
	var image := Image.create(8, 4, false, Image.FORMAT_RGB8)
	image.fill(Color.RED)
	image.save_png(directory.path_join("zz_map.png"))
	var entry := func(file: String, fingerprint: String) -> Dictionary:
		return {"file": file, "sha256": fingerprint, "centre_longitude_deg": 180.0,
				"key": "zzcle", "licence": "Zz Licence", "credit": "Zz Atelier",
				"status": "CHOIX FICTIF"}
	var good := FileAccess.get_sha256(directory.path_join("zz_map.png"))
	var catalog: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string(Surfaces.CATALOG_PATH))
	catalog.directory = directory
	catalog.bodies = {
		"zz_alpha": entry.call("zz_map.png", good),
		"zz_beta": entry.call("zz_absent.png", good),
		"zz_moon": entry.call("zz_absent.png", good),
		"zz_rock": entry.call("zz_map.png", "0".repeat(64)),
	}
	catalog.bodies.zz_alpha.simplification = "texture_gaps_completed"
	return _write(catalog)


func expect(condition: bool, message: String) -> void:
	if not condition:
		failures.append(message)


## Opens with every body shown: the detail tiers have their own tests.
func _open(data: Dictionary) -> void:
	await _open_path(_write(data))
	if app.state != null:
		_show_every_body(app.state)
		app._refresh()


func _open_with_tiers(data: Dictionary) -> void:
	await _open_path(_write(data))


func _show_every_body(state: RefCounted) -> void:
	state.settings.detail = {
		"tiers": [{"from_au": 0.0, "min_diameter_km": 0.0}],
		"reach_factor": 1e18, "kept_body_budget": 1000000,
	}


func _open_path(path: String) -> void:
	_close()
	app = load("res://main.tscn").instantiate()
	app.export_path = path
	app.world_path = world_file if not world_file.is_empty() \
			else folder.get_current_dir().path_join("no_world.json")
	app.history_path = history_file if not history_file.is_empty() \
			else folder.get_current_dir().path_join("no_history.json")
	if not textures_file.is_empty():
		app.textures_path = textures_file
	root.add_child(app)
	await process_frame
	await process_frame


func _close() -> void:
	if app != null:
		app.free()
		app = null


func _refused(path: String, key: String, args: Dictionary) -> void:
	await _open_path(path)
	var expected := texts.text(key, args)
	expect(app.refusal_label != null and app.refusal_label.text == expected,
			"expected refusal: %s, found: %s" % [expected,
			"none" if app.refusal_label == null else app.refusal_label.text])
	expect(app.state == null and app.canvas == null and app.body_list == null,
			"a refused export shows bodies: " + key)


func _button(index: MouseButton, pressed: bool, at: Vector2, shift: bool) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = index
	event.pressed = pressed
	event.position = at
	event.shift_pressed = shift
	app.canvas._gui_input(event)


func _click(at: Vector2, shift: bool) -> void:
	_button(MOUSE_BUTTON_LEFT, true, at, shift)
	_button(MOUSE_BUTTON_LEFT, false, at, shift)


func _click_row(id: String, shift: bool) -> void:
	expect(Input.is_key_pressed(KEY_SHIFT) == shift, "Shift key not simulated")
	# A vessel is listed once its station is open (carte-monde-de-depart.md, 2.3).
	var entry: Dictionary = app.state.world.entries.get(id, {})
	if not shift and entry.get("kind") == "vessel" and not _listed().has(id) \
			and _listed().has(entry.station):
		app.body_list.item_clicked.emit(_listed().find(entry.station), Vector2.ZERO,
				MOUSE_BUTTON_LEFT)
	var index := _listed().find(id)
	expect(index >= 0, "no row for " + id)
	if index >= 0:
		app.body_list.item_clicked.emit(index, Vector2.ZERO, MOUSE_BUTTON_LEFT)


func _hold_shift(pressed: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = KEY_SHIFT
	event.pressed = pressed
	Input.parse_input_event(event)
	Input.flush_buffered_events()


func _listed() -> Array:
	return range(app.body_list.item_count).map(func(index: int) -> String:
		return app.body_list.get_item_metadata(index))


func _selected_rows() -> Array:
	return Array(app.body_list.get_selected_items()).map(func(index: int) -> String:
		return app.body_list.get_item_metadata(index))


func _view_state() -> Array:
	var state: RefCounted = app.state
	return [state.selected_id, state.measured_id, state.jd, state.distance_au,
			state.yaw_deg, state.pitch_deg]


func _positions() -> Dictionary:
	var found := {}
	for marker in MapView.markers(app.state, app.canvas.size):
		found[marker.id] = marker.position
	return found


func _names_shown() -> Array:
	var found: Array = []
	for marker in MapView.markers(app.state, app.canvas.size):
		if marker.name_shown:
			found.append(marker.id)
	found.sort()
	return found


func _expect_centred(id: String) -> void:
	var marker := _marker(MapView.markers(app.state, app.canvas.size), id)
	expect(not marker.is_empty() and marker.position.distance_to(app.canvas.size / 2.0) < 0.01,
			"%s is not at the centre: %s" % [id, marker.get("position")])


func _marker(markers: Array, id: String) -> Dictionary:
	for marker in markers:
		if marker.id == id:
			return marker
	return {}


## Sheet of the selected body as {section key: {label key: value}}.
func _sheet() -> Dictionary:
	var found := {}
	for section in BodySheet.sections(app.state, texts):
		var rows := {}
		for row in section.rows:
			rows[row[0]] = row[1]
		found[section.title] = rows
	return found


## Empty when the row is not there.
func _sheet_value(section: String, label: String) -> String:
	return _sheet().get(section, {}).get(label, "")


## Code of a line without its comment, and the string literals it holds.
func _read_line(line: String) -> Dictionary:
	var literals: Array[String] = []
	var literal := ""
	var inside := false
	var index := 0
	while index < line.length():
		var character := line[index]
		if inside:
			if character == "\\":
				literal += line.substr(index, 2)
				index += 1
			elif character == "\"":
				literals.append(literal)
				inside = false
			else:
				literal += character
		elif character == "\"":
			inside = true
			literal = ""
		elif character == "#":
			break
		index += 1
	return {"code": line.substr(0, index), "literals": literals}


# --- Fictitious exports ---

func _body(data: Dictionary, id: String) -> Dictionary:
	for body in data.corps:
		if body.id == id:
			return body
	return {}


func _write(data: Dictionary) -> String:
	return _write_raw(JSON.stringify(data, "", true, true))


func _write_raw(content: String) -> String:
	written += 1
	var path: String = folder.get_current_dir().path_join("export_%d.json" % written)
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(content)
	file.close()
	return path


func _load(data: Dictionary) -> Dictionary:
	var result := ExportLoader.load_file(_write(data))
	expect(result.has("model"), "fixture refused: %s" % result)
	return result.get("model", {})


func _data(au_m: String, bodies: Array) -> Dictionary:
	return {
		"version_format": 4,
		"sources": [{"id": "zz_src", "cle": "zzcle", "fichier": "zz.file", "sha256": "0",
				"consultee_le": "1999-09-09", "statut": "CHOIX FICTIF"}],
		"constantes": [{"id": "au_m", "valeur": au_m, "statut": "CHOIX FICTIF", "cle": "zzcle"},
				{"id": "obliquity_arcsec", "valeur": "0", "statut": "CHOIX FICTIF"}],
		"provisoire": [
			{"id": "two_body_propagation", "remplace_par": "zz replacement",
				"concerne": ["zz_rock"]},
			{"id": "planet_at_system_barycentre", "remplace_par": "zz other",
				"concerne": ["zz_alpha"]},
		],
		"corps": bodies,
	}


func _orbit(a: float, mean_anomaly: float, e := 0.0, i := 0.0, node := 0.0, peri := 0.0,
		motion := 1.0, epoch := VIEW_EPOCH) -> Dictionary:
	return {"frame": "ecliptic_j2000", "epoch_jd_tdb": epoch, "a_km": a, "e": e, "i_deg": i,
			"node_deg": node, "peri_arg_deg": peri, "mean_anomaly_deg": mean_anomaly,
			"mean_motion_deg_per_day": motion, "source": "zz_src"}


func _planet(id: String, orbit: Dictionary) -> Dictionary:
	return {"id": id, "type": "planet", "centre": "zz_star", "orbit": orbit,
			"name": id.replace("zz_", "Zz ")}


func _satellite(id: String, centre: String, orbit: Dictionary) -> Dictionary:
	return {"id": id, "type": "satellite", "centre": centre, "orbit": orbit,
			"name": id.replace("zz_", "Zz ")}


func _sized(body: Dictionary, radius_km: float) -> Dictionary:
	body.size = {"mean_radius_km": radius_km, "source": "zz_src"}
	return body


func _small(id: String, type: String, orbit: Dictionary) -> Dictionary:
	return {"id": id, "type": type, "centre": "zz_star", "name": "Zz " + id, "orbit": orbit}


## Bodies far enough from each other to be told apart at the opening view.
func _view_data() -> Dictionary:
	return _data("1000000", [
		{"id": "zz_star", "type": "star", "name": "Zz star"},
		_planet("zz_alpha", _orbit(10000, 0)),
		_planet("zz_beta", _orbit(10000, 90)),
		# Sized, and too small to be seen as a disc.
		_sized(_satellite("zz_moon", "zz_alpha", _orbit(2000, 180)), SPECK_KM),
		{"id": "zz_rock", "type": "asteroid", "centre": "zz_star", "name": "Zz Roc",
			"orbit": _orbit(15000, 180)},
		{"id": "zz_pebble", "type": "asteroid", "centre": "zz_star", "name": "Zz Gravier",
			"orbit": _orbit(15000, 270)},
	])


## Orbits whose positions are computed by hand.
func _hand_data() -> Dictionary:
	var at_epoch := func(a: float, mean: float, e := 0.0, i := 0.0, node := 0.0,
			peri := 0.0) -> Dictionary:
		return _orbit(a, mean, e, i, node, peri, 1.0, HAND_EPOCH)
	return _data("2000000", [
		{"id": "zz_star", "type": "star", "name": "Zz star"},
		_planet("zz_circle", at_epoch.call(1000, 0)),
		_planet("zz_ellipse", at_epoch.call(2000, 90.0 - rad_to_deg(0.5), 0.5)),
		_planet("zz_sharp", at_epoch.call(1000, 60.0 - rad_to_deg(0.9 * sqrt(3.0) / 2.0), 0.9)),
		_planet("zz_tilted", at_epoch.call(1000, 0, 0.0, 60, 90, 90)),
		_planet("zz_up", at_epoch.call(1000, 0, 0.0, 90, 90)),
		_satellite("zz_moon", "zz_circle", at_epoch.call(10, 180)),
		_satellite("zz_late", "zz_circle", _orbit(10, 180, 0.0, 0.0, 0.0, 0.0, 9.0, HAND_EPOCH + 10)),
	])
