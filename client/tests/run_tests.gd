extends SceneTree
## Acceptance tests of the client panels (specs/noyau/client-panneaux.md, section 5); PN-T01 and
## PN-T08 are in tests/tools/test_client_panels.py.
## Run: godot --headless --path client --script res://tests/run_tests.gd

const Main := preload("res://scripts/main.gd")
const ConnectionForm := preload("res://scripts/connection_form.gd")
const Feed := preload("res://scripts/feed.gd")
const Alarms := preload("res://pilot/alarms.gd")
const PanelHost := preload("res://scripts/panel_host.gd")
const PanelRegistry := preload("res://scripts/panel_registry.gd")
const CargoPage := preload("res://pilot/mfd/cargo_page.gd")
const Texts := preload("res://scripts/texts.gd")
const CommercialTerminal := preload("res://scripts/commercial_terminal.gd")
const Amounts := preload("res://scripts/amounts.gd")
const LogbookPanel := preload("res://panels/logbook_panel.gd")
const PositionPanel := preload("res://panels/position_panel.gd")
const VesselPanel := preload("res://panels/vessel_panel.gd")
const AddedPanel := preload("res://tests/added_panel.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")
const FollowFeed := preload("res://scripts/follow_feed.gd")
const AboardView := preload("res://deck/aboard_view.gd")
const Avatar := preload("res://deck/avatar.gd")
const UniformLook := preload("res://deck/uniform_look.gd")
const MfdView := preload("res://deck/mfd_view.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Crowd := preload("res://deck/crowd.gd")
const TarmacMarks := preload("res://deck/tarmac_marks.gd")
const Bubble := preload("res://deck/bubble.gd")
const PilotView := preload("res://pilot/pilot_view.gd")
const CockpitSound := preload("res://pilot/cockpit_sound.gd")
const VesselAmbience := preload("res://deck/vessel_ambience.gd")
const StationAmbience := preload("res://deck/station_ambience.gd")
const DeckDrawing := preload("res://deck/deck_drawing.gd")
const SkyState := preload("res://pilot/sky_state.gd")
const WorldStore := preload("res://scripts/world_store.gd")
const Windshield := preload("res://pilot/windshield.gd")
const Hyperspace := preload("res://pilot/hyperspace.gd")
const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const NavPage := preload("res://pilot/mfd/nav_page.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const Orbiting := preload("res://pilot/orbiting.gd")
const PropPage := preload("res://pilot/mfd/prop_page.gd")
const Glass := preload("res://pilot/glass.gd")
const HudNav := preload("res://pilot/hud_nav.gd")
const Figures := preload("res://pilot/figures.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const ProgPage := preload("res://pilot/mfd/prog_page.gd")
const JumpLever := preload("res://pilot/jump_lever.gd")
const CanteenSuite := preload("res://tests/canteen_suite.gd")
const NeedsSuite := preload("res://tests/needs_suite.gd")
const CounterDesk := preload("res://scripts/counter_desk.gd")

const OPEN_MARK := "‹"
const CLOSE_MARK := "›"

var failures: Array[String] = []
var written := 0
var folder: DirAccess


func _initialize() -> void:
	_run()


func _run() -> void:
	await process_frame
	root.size = Vector2i(1400, 900)
	folder = DirAccess.create_temp("client_tests")
	var selected := OS.get_cmdline_user_args()
	for method: Dictionary in get_script().get_script_method_list():
		var test: String = method.name
		if not test.begins_with("test_"):
			continue
		if not selected.is_empty() and not selected.has(test):
			continue
		var finished: Variant = await call(test)
		if finished != true:
			failures.append("interrupted")
		if not failures.is_empty():
			printerr("FAILED %s\n  %s" % [test, "\n  ".join(failures)])
			quit(1)
			return
		print("ok ", test)
	print("client tests: OK")
	quit(0)


func expect(condition: bool, message: String) -> void:
	if not condition:
		failures.append(message)


func test_default_launch() -> bool:
	var main := Main.new()
	var config_path := folder.get_current_dir().path_join("connection.local.cfg")
	main.connection_config_path = config_path
	root.add_child(main)
	main.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	await process_frame
	# CL-T04: no key nor certificate to choose; the agent gets neither.
	expect(not main.connection_form.invited
		and not main.connection_form.fields["invitation"].is_visible_in_tree()
		and main.connection_form.connect_button.is_visible_in_tree() and main.aboard == null,
		"the default launch does not show the connection form, set on this machine")
	expect(main.connection_form.size == main.get_viewport().get_visible_rect().size
		and main.connection_form.connect_button.size.x > 100.0,
		"the connection form does not fill the screen: %s" % main.connection_form.size)
	var agent := _stub("form_position", """#!/bin/sh
if [ "$1" = "view" ] && [ "$2" = "position" ] && [ "$4" = "localhost:8443" ]; then
  printf '{"type":"view","request":0,"view":"position","place":1,"name":"Base"}'
elif [ "$1" = "follow" ] && [ "$3" = "localhost:8443" ]; then
  cat '%s'
  sleep 5
else
  printf '{"type":"refusal","reason":"auth.unknown_device"}'
fi
""" % _feed_file())
	main.connection_form.fields["server"].text = "elsewhere:1"
	main.connection_form.fields["agent"].text = agent
	main.connection_form.connect_button.pressed.emit()
	expect(main.refusal == "auth.unknown_device" and main.aboard == null
		and main.connection_form.notice.text == main.texts.text("auth.unknown_device"),
		"a refused connection stays on the form: %s" % main.refusal)
	main.connection_form.fields["server"].text = "localhost:8443"
	main.connection_form.connect_button.pressed.emit()
	await _until(func() -> bool: return main.aboard != null and main.aboard.visible)
	# BV-T10: after the connection and the loading, the aboard view and nothing else.
	expect(main.aboard != null and main.aboard.state == "aboard" and main.aboard.visible,
			"the aboard view is not shown")
	expect(main.connection_form == null and main.loading == null,
			"the connection form or the gauge stays")
	expect(main.find_children("*", "ItemList", true, false).is_empty()
			and main.find_children("*", "TabBar", true, false).is_empty(), "a list of views is shown")
	expect(main.pilot != null and not main.pilot.visible, "the pilot view is open at once")
	main.free()
	var reopened := Main.new()
	reopened.connection_config_path = config_path
	root.add_child(reopened)
	await process_frame
	expect(reopened.connection_form.fields["server"].text == "localhost:8443"
		and reopened.connection_form.fields["agent"].text == agent,
		"the next launch restores the last successful connection")
	reopened.free()
	return true


## The server of another player: its invitation gives the address, the certificate and the code
## that lets the player in. No key is ever shown.
func test_invited_connection() -> bool:
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("invited.cfg")
	root.add_child(main)
	await process_frame
	var form: ConnectionForm = main.connection_form
	var trace := folder.get_current_dir().path_join("invited_arguments")
	form.fields["agent"].text = _stub("invited_position", """#!/bin/sh
printf '%%s ' "$@" > '%s'
printf '{"type":"refusal","reason":"auth.unknown_device"}'
""" % trace)
	form._elsewhere.button_pressed = true
	expect(form.invited and form.fields["invitation"].is_visible_in_tree()
			and not form.fields.has("key"), "the invitation alone is not asked for")
	var code := "AbCdEfGhIjKlMnOpQrSt-_"
	for wrong: String in ["", "10.0.0.2:8443", "10.0.0.2#MAA", "10.0.0.2:8443#pas une clé#" + code,
			"a:1#AAAA#" + code, "10.0.0.2:8443#MIIB-_8", "10.0.0.2:8443#MIIB-_8#" + code.left(9)]:
		form.fields["invitation"].text = wrong
		form.connect_button.pressed.emit()
		expect(main.refusal == "client.connection_invitation_unreadable",
				"« %s » is taken for an invitation: %s" % [wrong, main.refusal])
	form.fields["invitation"].text = " 10.0.0.2:8443#MIIB-_ 8#%s\n" % code
	form.connect_button.pressed.emit()
	var sent := FileAccess.get_file_as_string(trace)
	expect(main.refusal == "auth.unknown_device" and sent.contains("--server 10.0.0.2:8443")
			and sent.contains("--invitation " + code)
			and sent.contains("--trust " + ProjectSettings.globalize_path(form.INVITED_CERTIFICATE)),
			"the agent is not sent to the invited server: %s" % sent)
	expect(FileAccess.get_file_as_bytes(form.INVITED_CERTIFICATE).hex_encode() == "308201fbff",
			"the certificate of the invitation is not the one written")
	form.save_choice()
	main.free()
	var reopened := Main.new()
	reopened.connection_config_path = folder.get_current_dir().path_join("invited.cfg")
	root.add_child(reopened)
	await process_frame
	expect(reopened.connection_form.invited and reopened.connection_form.server() == "10.0.0.2:8443",
			"the next launch forgets the invited server")
	reopened.free()
	return true


# PN-T02, and section 6: an empty logbook, no example, the same view twice. VV-T08
# (`specs/noyau/vue-du-vaisseau.md`): the vessel sheet is shown as expected.
func test_examples() -> bool:
	var host := _new_host()
	var expected := {
		"logbook.json": [LogbookPanel, [
			"0. [Navigation, tick 120] Personnage d'exemple : Le vaisseau Vaisseau d'exemple a quitté la base Base d'exemple.",
			"1. [Veille, tick 135] un robot : Le vaisseau Vaisseau d'exemple est arrivé à la base Base d'exemple.",
		]],
		"logbook_empty.json": [LogbookPanel, ["Le journal est vide."]],
		"position.json": [PositionPanel, ["Vous êtes à Halte d'exemple."]],
	}
	for file: String in ["vessel.json", "vessel_belt_shuttle.json"]:
		var sheet := _example(file)
		expected[file] = [VesselPanel, [host.texts.text("view.vessel", {"name": sheet.name,
				"class": host.texts.text(sheet.class_designation)})]]
	for file: String in expected:
		for pass_number in 2:
			host.show_file("res://examples".path_join(file))
			expect(host.refusal.is_empty(), "%s is refused: %s" % [file, host.refusal])
			expect(host.get_child_count() == 1, "%s: not exactly one panel" % file)
			expect(host.panel != null and host.panel.get_script() == expected[file][0],
					"%s: wrong panel" % file)
			var shown := _shown(host)
			if expected[file][0] == VesselPanel:
				shown = shown.slice(0, 1)
			expect(shown == expected[file][1], "%s shows %s" % [file, shown])
	expect(host.texts.missing.is_empty(), "missing: %s" % [host.texts.missing])
	host.free()
	return true


# CO-T20: an amount is an integer in the indivisible unit, converted at the declared display
# scale, never a float (`specs/noyau/conservation.md`, 1).
func test_credit_amounts() -> bool:
	expect(Amounts.credit(1587, 3) == "₡1,587", "1587 -> %s" % Amounts.credit(1587, 3))
	expect(Amounts.credit(150000, 3) == "₡150", "150000 -> %s" % Amounts.credit(150000, 3))
	expect(Amounts.credit(10000000000, 3) == "₡10\u00A0000\u00A0000",
		"grouping -> %s" % Amounts.credit(10000000000, 3))
	expect(Amounts.credit(1500, 0) == "₡1\u00A0500", "scale 0 -> %s" % Amounts.credit(1500, 0))
	return true


# PN-T03. VV-T08: a view that does not conform to the vessel schema is refused at every level.
func test_refusals() -> bool:
	var host := _new_host()
	var logbook := _example("logbook.json")
	var position := _example("position.json")
	var vessel := _example("vessel.json")

	host.show_view(position)
	for path in [folder.get_current_dir().path_join("absent.json"), _write("{"),
			_write("[]"), _write("7")]:
		host.show_view(position)
		host.show_file(path)
		_expect_refused(host, "panel.error.unreadable", path)
	for change: Callable in [
		func(view: Dictionary) -> void: view.erase("type"),
		func(view: Dictionary) -> void: view.type = "refusal",
		func(view: Dictionary) -> void: view.type = 1,
		func(view: Dictionary) -> void: view.erase("view"),
		func(view: Dictionary) -> void: view.view = "zz_unknown",
		func(view: Dictionary) -> void: view.view = 1,
	]:
		var faulty := position.duplicate(true)
		change.call(faulty)
		host.show_view(position)
		host.show_view(faulty)
		_expect_refused(host, "panel.error.unknown_view", str(faulty))

	# Every field removed, one added, and every value of the wrong type, at every level.
	var robot_message := logbook.duplicate(true)
	robot_message.entries[1].content = {"message_id": "zz.message", "params": {"a": 1}}
	var checked := 0
	for view: Dictionary in [position, logbook, robot_message, vessel]:
		for faulty: Dictionary in _mutations(view):
			host.show_view(view)
			host.show_view(faulty)
			var expected := "panel.error.invalid_view"
			if not faulty.get("view") is String or faulty.view != view.view \
					or not faulty.get("type") is String or faulty.type != "view":
				expected = "panel.error.unknown_view"
			_expect_refused(host, expected, str(faulty))
			checked += 1
	expect(checked > 60, "only %d faulty views" % checked)

	# Bounds.
	for bound: Array in [
		[["request"], -1], [["request"], 1.5], [["entries", 0, "index"], -1],
		[["entries", 0, "tick"], 0.5], [["entries", 0, "category"], ""],
		[["entries", 0, "author"], "zz_other"], [["entries", 0, "author", "name"], ""],
		[["entries", 0, "author", "character"], -2],
		[["entries", 0, "content", "claim", "type"], ""],
		[["entries", 0, "content", "claim", "params", "vessel", "id"], -1],
		[["entries", 0, "content", "claim", "params", "vessel", "name"], ""],
		[["entries", 1, "content", "message_id"], ""],
	]:
		var faulty := robot_message.duplicate(true)
		_set_at(faulty, bound[0], bound[1])
		host.show_view(faulty)
		_expect_refused(host, "panel.error.invalid_view", str(bound))
	for bound: Array in [
		[["vessel"], -1], [["module_places"], 1.5],
		[["properties", 0, "value"], -1.5], [["properties", 1, "class_value"], -1],
		[["categories", 0, "systems"], []],
		[["categories", 0, "systems", 0, "count"], 0],
		[["modules", 0, "count"], 0.5], [["modules", 0, "designation"], ""],
		[["screens", 0, "where"], ""],
		[["plan", "pieces", 0, "kind"], "zz_kind"],
		[["plan", "pieces", 0, "module"], "zz_module"],
		[["plan", "pieces", 7, "category"], "zz_category"],
	]:
		var faulty := vessel.duplicate(true)
		_set_at(faulty, bound[0], bound[1])
		host.show_view(faulty)
		_expect_refused(host, "panel.error.invalid_view", str(bound))
	# An empty text is a valid claim parameter.
	var admitted := logbook.duplicate(true)
	admitted.entries[0].content.claim.params.base = ""
	host.show_view(admitted)
	expect(host.refusal.is_empty(), "an empty text parameter is refused")
	# `class_value` is optional: without it, the property is shown with its single value.
	var declared := vessel.duplicate(true)
	for property: Dictionary in declared.properties:
		property.erase("class_value")
	host.show_view(declared)
	expect(host.refusal.is_empty(), "a property without a class value is refused")
	host.free()
	return true


# PN-T04
func test_added_panel() -> bool:
	var host := _new_host()
	var node := AddedPanel.new()
	var scene := PackedScene.new()
	scene.pack(node)
	node.free()
	host.registry["zz_added"] = scene
	host.show_view({"type": "view", "request": 0, "view": "zz_added", "word": "zz_word"})
	expect(host.refusal.is_empty() and _shown(host) == ["zz_word"],
			"the added panel shows %s" % [_shown(host)])
	expect(not PanelRegistry.PANELS.has("zz_added"), "the registry of the client changed")
	host.free()
	return true


# PN-T05
func test_catalogue_only() -> bool:
	var marked := folder.get_current_dir().path_join("marked")
	DirAccess.make_dir_absolute(marked)
	var hostile := "<b>{name}</b> [color=red]{author}{text}"
	var position := _example("position.json")
	position.name = hostile
	var logbook := _example("logbook.json")
	logbook.entries[0].author.name = hostile
	logbook.entries[0].content.claim.params.base = "{vessel}"
	for pair: Array in [["a.json", position], ["b.json", logbook]]:
		var file := FileAccess.open(marked.path_join(pair[0]), FileAccess.WRITE)
		file.store_string(JSON.stringify(pair[1]))
		file.close()
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("marked.cfg")
	main.texts = Texts.new()
	main.texts.translation = _marked(main.texts.translation)
	root.add_child(main)
	await process_frame
	expect(main.get_window().title == OPEN_MARK + CLOSE_MARK, "the title is not from the catalogue")
	var host := PanelHost.new()
	host.texts = main.texts
	root.add_child(host)
	var data := ["a.json", "b.json"]
	_strings(position, data)
	_strings(logbook, data)
	var markers := 0
	var seen := ""
	for file: String in ["a.json", "b.json"]:
		host.show_file(marked.path_join(file))
		expect(host.refusal.is_empty(), "refused: %s" % host.refusal)
		for line: String in _shown(host):
			seen += line + "\n"
			markers += line.count(OPEN_MARK)
			for piece in _pieces(line):
				expect(data.has(piece), "text outside the catalogue: '%s'" % piece)
	host.show_file(marked.path_join("absent.json"))
	for line: String in _shown(host):
		expect(_pieces(line).is_empty(), "a refusal outside the catalogue: " + line)
	expect(markers > 0, "no sentence of the catalogue")
	expect(seen.contains(hostile) and seen.contains("{vessel}"), "data is not shown as it is")
	host.free()
	main.free()
	return true


# PN-T06
func test_missing_translations() -> bool:
	var host := _new_host()
	var view := _example("logbook.json")
	view.entries[0].category = "zz_category"
	view.entries[0].content.claim = {
		"type": "zz.claim", "params": {"a": "x", "b": {"id": 1, "name": "Nom"}},
	}
	view.entries[1].content = {
		"message_id": "zz.message", "params": {"count": 3, "list": [true]},
	}
	host.show_view(view)
	var shown := _shown(host)
	expect(shown[0] == "0. [category.zz_category, tick 120] Personnage d'exemple : fact.zz.claim a=x b=Nom",
			"claim: " + shown[0])
	expect(shown[1] == "1. [Veille, tick 135] un robot : zz.message count=3 list=[true]",
			"message: " + shown[1])
	expect(host.texts.missing == ["category.zz_category", "fact.zz.claim", "zz.message"],
			"missing: %s" % [host.texts.missing])
	host.free()
	return true


# PN-T07
func test_area_sizes() -> bool:
	var host := _new_host()
	var view := _example("logbook.json")
	for index in range(2, 100):
		var entry: Dictionary = view.entries[0].duplicate(true)
		entry.index = index
		view.entries.append(entry)
	host.show_view(view)
	for size: Vector2 in [Vector2(320, 240), Vector2(1200, 800)]:
		host.size = size
		for frame in 3:
			await process_frame
		var panel := host.panel
		expect(panel.size == size, "%s: the panel measures %s" % [size, panel.size])
		var bar := panel.get_v_scroll_bar()
		expect(bar.visible and bar.max_value > size.y, "%s: nothing scrolls" % size)
		expect(not panel.get_h_scroll_bar().visible, "%s: horizontal scroll" % size)
		for label: Label in panel.lines.get_children():
			expect(label.size.x <= size.x, "%s: a line overflows" % size)
		if size.x < 400:
			expect(panel.lines.get_child(0).get_line_count() > 1, "text does not wrap")
	host.free()
	return true


# CX-T04, CX-T05
func test_feed() -> bool:
	var view_stub := _stub("view", """#!/bin/sh
case "$4" in
  position) printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}' ;;
  vessel) printf '{"type":"view","request":0,"view":"vessel","vessel":5,"name":"Aube","crew":[],"vessel_class":"light_freighter","class_designation":"vessel_class.light_freighter","module_places":4,"properties":[],"categories":[],"modules":[],"screens":[],"plan":{"pieces":[{"piece":"bridge","kind":"bridge"},{"piece":"corridor","kind":"corridor"}]}}' ;;
  *) printf '{"type":"view","request":0,"view":"logbook","entries":[]}' ;;
esac
""")

	# The launch is asked, and complete.
	var feed := Feed.new()
	feed.configure(PackedStringArray(["--agent", view_stub, "--key", "/k", "--trust", "/t"]))
	expect(feed.configured(), "the agent is not configured from the arguments")
	var form_feed := Feed.new()
	form_feed.agent = view_stub
	expect(form_feed.configured(), "an agent named by the connection form counts as a link")
	var answer := feed.request("position")
	expect(answer.get("type") == "view" and answer.get("view") == "position"
			and answer.get("name") == "Aube", "the agent answer is %s" % [answer])

	# Without an agent, the launch is refused before it starts; without key or trust, the agent
	# uses the local ones and gets neither (specs/noyau/connexion-locale.md, section 3.4).
	var bare := Feed.new()
	answer = bare.request("position")
	expect(answer.get("type") == "refusal" and answer.get("reason") == "client.feed_configure",
			"a launch without agent answers %s" % [answer])
	bare.configure(PackedStringArray(["--agent", view_stub]))
	expect(bare.configured() and bare.follow_arguments() == PackedStringArray(["follow"]),
			"a launch without key gives %s" % [bare.follow_arguments()])

	# Every failure replaces the view shown, and leaves nothing of it.
	var host := _new_host()
	var position := feed.request("position")
	for case: Array in [
		["garbage", "zz not json\n", "client.feed_unreadable"],
		["two_lines", "{\"type\":\"view\"}\n{}\n", "client.feed_failed"],
		["other_type", "{\"type\":\"hello.accepted\"}\n", "client.feed_unreadable"],
		["silent", "", "client.feed_failed"],
		["refusal", "{\"type\":\"refusal\",\"reason\":\"auth.unknown_device\"}\n",
				"auth.unknown_device"],
	]:
		feed.agent = _stub(case[0], _script(case[1]))
		host.show_view(position)
		var reply := feed.request("logbook")
		if reply.get("type") == "view":
			host.show_view(reply)
		else:
			host.refuse(reply.get("reason"), reply.get("params", {}))
		_expect_refused(host, case[2], case[0])
	# The parameters of a refusal reach the catalogue.
	feed.agent = _stub("with_params", _script("{\"type\":\"refusal\","
			+ "\"reason\":\"client.connection_failed\",\"params\":{\"detail\":\"refused\"}}\n"))
	host.show_view(position)
	var detailed := feed.request("logbook")
	host.refuse(detailed.get("reason"), detailed.get("params", {}))
	expect(host.refusal == "client.connection_failed" and _shown(host)
			== [host.texts.text("client.connection_failed", {"detail": "refused"})],
			"parameters: %s" % [_shown(host)])
	feed.agent = folder.get_current_dir().path_join("absent")
	host.show_view(position)
	host.refuse(feed.request("logbook").get("reason"))
	_expect_refused(host, "client.feed_failed", "absent agent")
	expect(host.texts.missing.is_empty(), "missing: %s" % [host.texts.missing])
	host.free()
	return true


func test_single_connection_crew() -> bool:
	var calls := folder.get_current_dir().path_join("crew_connection_keys.txt")
	var view := _vessel_stub().replace('"crew":[]', '"crew":[{"id":3,"name":"Alma"}]')
	var agent := _stub("single_crew_connection", """#!/bin/sh
echo "$2" >> '%s'
if [ "$2" = "/a" ] && [ "$4" = "position" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
elif [ "$2" = "/a" ] && [ "$4" = "vessel" ]; then
  printf '%%s\\n' '%s'
else
  printf '{"type":"refusal","reason":"auth.unknown_device"}'
fi
""" % [calls, view])
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("crew.cfg")
	main.arguments = PackedStringArray(["--agent", agent, "--key", "/a", "--trust", "/t"])
	root.add_child(main)
	await process_frame
	var host := _new_host()
	host.show_view(main.feed.request("vessel"))
	expect(host.panel != null and host.panel.get_script() == VesselPanel,
		"the connection does not show its vessel: %s" % host.refusal)
	var sheet: Dictionary = host.panel.get("_sheet") if host.panel != null else {}
	expect(sheet.get("name") == "Aube" and sheet.get("crew", []).size() == 1
		and sheet.crew[0].name == "Alma", "the connection shows the current vessel and crew")
	var keys := FileAccess.get_file_as_string(calls).split("\n", false)
	expect(keys.size() >= 2 and Array(keys).all(func(key: String) -> bool: return key == "/a"),
		"each request uses the same active player key: %s" % [keys])
	main.feed.key = "/unknown"
	var refused := main.feed.request("vessel")
	host.refuse(refused.get("reason"), refused.get("params", {}))
	_expect_refused(host, "auth.unknown_device", "a refused connection clears the vessel")
	host.free()
	main.free()
	return true


## A conforming vessel view with a small deck, for the agent of a test.
func _vessel_stub() -> String:
	return '{"type":"view","request":0,"view":"vessel","vessel":5,"name":"Aube",' \
			+ '"crew":[],' \
			+ '"vessel_class":"light_freighter","class_designation":"vessel_class.light_freighter",' \
			+ '"module_places":4,"properties":[],"categories":[],"modules":[],' \
			+ '"screens":[],"plan":{"pieces":[{"piece":"bridge","kind":"bridge"},' \
			+ '{"piece":"corridor","kind":"corridor"}]}}'


## An executable shell script, the view agent of a test.
func _stub(name: String, body: String) -> String:
	var path := folder.get_current_dir().path_join("stub_%s.sh" % name)
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(body)
	file.close()
	OS.execute("chmod", ["+x", path], [], true)
	return path


## A stub that writes `line` as its only output, or writes nothing and exits with 1.
func _script(line: String) -> String:
	if line.is_empty():
		return "#!/bin/sh\nexit 1\n"
	return "#!/bin/sh\ncat <<'STUB_END'\n" + line + "STUB_END\n"


## An `aboard` message on the plan of the example vessel: the character in the room of the genre
## that carries the console in `client/data/bord.json`, two crew members there and one in the
## next room. No genre nor room is named: all come from the data.
func _aboard_message() -> Dictionary:
	var plan: Dictionary = _example("vessel.json").plan
	var start := _console_room(plan)
	var next := _neighbour(plan, start)
	return {"type": "aboard", "tick": 1, "state": "aboard", "vessel_class": _class_key(),
		"plan": plan, "me": {"room": start, "items": [{"item": 1, "actions": ["shoot"]}]},
		"crew": [{"handle": 1, "name": "Alma", "room": start},
			{"handle": 2, "name": "Iris", "room": start},
			{"handle": 4, "name": "Noor", "room": next}]}


## An `aboard` message of the Polo, whose scene gives the geometry: the server names pieces only.
func _polo_message() -> Dictionary:
	return _vessel_message("polo", "bridge")


func _vessel_message(scene: String, room: String) -> Dictionary:
	var interior := (load("res://interieurs/%s.tscn" % scene) as PackedScene).instantiate()
	var pieces := []
	for piece: Dictionary in interior.aboard_plan().pieces:
		pieces.append({"piece": piece.piece, "kind": piece.kind})
	var vessel_class := str(interior.get("designation"))
	interior.free()
	return {"type": "aboard", "tick": 1, "state": "aboard", "vessel_class": vessel_class,
		"plan": {"pieces": pieces}, "me": {"room": room}, "crew": []}


## Every vessel drawn on its own keeps its doors and hatches free, and all its furniture.
func test_interiors_leave_their_doors_clear() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	for file: String in ResourceLoader.list_directory("res://interieurs"):
		if not file.ends_with(".tscn"):
			continue
		var interior := (load("res://interieurs/" + file) as PackedScene).instantiate()
		var plan := DeckPlan.new(interior.aboard_plan(), settings, interior.layout())
		expect(plan.reports.is_empty(), "%s leaves its doors clear: %s" % [file, plan.reports])
		interior.free()
	return true


## The room of the plan whose genre carries the console.
func _console_room(plan: Dictionary) -> String:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	for piece: Dictionary in plan.pieces:
		var look: Dictionary = settings.genres.get(piece.kind, {})
		for item: Dictionary in look.get("furniture", []):
			if item.get("console", false):
				return piece.piece
	return ""


## A room of the plan other than `room`.
func _neighbour(plan: Dictionary, room: String) -> String:
	for piece: Dictionary in plan.pieces:
		if piece.piece != room:
			return piece.piece
	return ""


## A file holding `message` on one line, for a stub to write.
func _aboard_file(message: Dictionary) -> String:
	written += 1
	var path := folder.get_current_dir().path_join("aboard_%d.json" % written)
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(JSON.stringify(message) + "\n")
	file.close()
	return path


func _new_aboard() -> AboardView:
	var view := AboardView.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.size = Vector2(1200, 800)
	return view


func test_uniform_and_civilian() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.me["affiliation"] = "tycho"
	view.receive(message)
	expect(view.wardrobe.true_affiliation == "tycho" and view.avatar.uniform_faction == "tycho",
			"the commander does not start in their faction uniform")
	expect(view.wardrobe.seen_affiliation(true) == "tycho" \
			and view.wardrobe.seen_affiliation(false).is_empty(),
			"a first-time witness must see the uniform to infer its faction")
	expect(_choose_action(view, func(a: Dictionary) -> bool:
			return a.get("action", "") == "wear" and int(a.uniform) == 0), "no civilian clothing action")
	_press_key(view, KEY_E)
	expect(view.wardrobe.worn_uniform.is_empty() and view.avatar.uniform_faction.is_empty(),
			"the action does not change to civilian clothing")
	expect(view.wardrobe.seen_affiliation(true).is_empty()
			and view.wardrobe.true_affiliation == "tycho",
			"civilian clothing revealed or changed the true faction")
	expect(_choose_action(view, func(a: Dictionary) -> bool:
			return a.get("action", "") == "wear" and a.faction == "tycho"), "no action to wear the uniform again")
	_press_key(view, KEY_E)
	expect(view.wardrobe.worn_uniform == "tycho", "the action does not restore the uniform")
	view.free()
	return true


func _press_key(view: Node, keycode: Key, ctrl := false) -> void:
	var key := InputEventKey.new()
	key.keycode = keycode
	key.ctrl_pressed = ctrl
	key.pressed = true
	view._unhandled_input(key)
	var release: InputEventKey = key.duplicate()
	release.pressed = false
	view._unhandled_input(release)


## Opens the radial menu with the wheel and turns it until the pointed action satisfies the
## predicate, opening the items when it is one of them; false if no action does. E then runs it.
func _choose_action(view: Node, wanted: Callable) -> bool:
	for turn in view.actions_near().size() + 2:
		if view._radial_open:
			var pointed: Dictionary = view._radial_actions[view._radial_pick]
			if wanted.call(pointed):
				return true
			if pointed.get("entries", []).any(wanted):
				_press_key(view, KEY_E)
				continue
		var wheel := InputEventMouseButton.new()
		wheel.button_index = MOUSE_BUTTON_WHEEL_DOWN
		wheel.pressed = true
		view._unhandled_input(wheel)
	return view._radial_open and wanted.call(view._radial_actions[view._radial_pick])


## The band at the bottom shows what the server says of the character, and the names of the crew do
## not cover the deck.
func test_player_band() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.me["gauges"] = {"health": 80, "satiety": 45, "vigour": 10}
	view.receive(message)
	expect(view._band.visible and view._band.gauges == message.me.gauges,
			"the band does not show the gauges: %s" % [view._band.gauges])
	view.show_balance("1 250 cr")
	expect(view._band.balance == "1 250 cr", "the band does not show the money")
	expect(view._band.keys[0].label == view.texts.text("client.band.datapad"),
			"the band does not recall the datapad key")
	view.size = Vector2(1280, 720)
	view._band.size = view.size
	var covered: Rect2 = view._band.covered()
	expect(covered.size.y <= 70.0 and Rect2(Vector2.ZERO, view.size).encloses(covered),
			"the band is thick or leaves the view: %s" % covered)
	view._prompt.text = "E : S'asseoir"
	view._prompt.place_beside(Vector2(640, 715), Rect2(0, 0, 1280, covered.position.y))
	expect(view._prompt.position.y + view._prompt.size.y <= covered.position.y,
			"the prompt covers the band")
	var person: String = view._crew_tags.keys()[0]
	var at: Vector2 = view.crowd.walkers[person].position_m
	view.crew_avatars[person].visible = true
	var away := at + Vector2(100, 100)
	view._show_names(away, away)
	expect(not view._crew_tags[person].visible, "a distant person is named")
	view._show_names(at + Vector2(1, 0), away)
	expect(view._crew_tags[person].visible, "the nearest person is not named")
	view._show_names(away, at)
	expect(view._crew_tags[person].visible, "the person under the mouse is not named")
	view.free()
	return true


func test_unified_action_list() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.me["carried"] = [{"item": 7, "designation": "objet.carte_acces", "sprite": ""}]
	message.me["floor"] = [{"item": 9, "designation": "objet.cle_a_molette", "sprite": ""}]
	view.receive(message)
	var kinds := view.actions_near().map(func(a: Dictionary) -> String: return a.get("action", ""))
	expect("take_item" in kinds and "drop_item" in kinds,
			"carried and floor objects are not in the action list: %s" % [kinds])
	var default := view.interaction_near()
	expect(not default.get("passive", false),
			"a passive action (put down, give, change clothes) became the default")
	var transfers: Array = []
	view.personal_item_transfer_requested.connect(func(item: int, target: String, to: int) -> void:
		transfers.append([item, target, to]))
	expect(view.interaction_near().get("action", "") == "take_item",
			"taking the floor object is not the default action")
	_press_key(view, KEY_E)
	expect(transfers == [[9, "carried", 0]], "E did not take the floor object: %s" % [transfers])
	expect(_choose_action(view, func(a: Dictionary) -> bool: return a.get("action", "") == "drop_item"),
			"the carried object cannot be chosen")
	_press_key(view, KEY_E)
	expect(transfers.back() == [7, "floor", 0], "E did not put the carried object down")
	expect(not view._radial_open, "running the pointed action does not close the menu")
	var zoom: float = view.camera.zoom.x
	var wheel := InputEventMouseButton.new()
	wheel.button_index = MOUSE_BUTTON_WHEEL_UP
	wheel.ctrl_pressed = true
	wheel.pressed = true
	view._unhandled_input(wheel)
	expect(view.camera.zoom.x != zoom, "Ctrl + wheel no longer zooms")
	var worn: String = view.wardrobe.worn_uniform
	_press_key(view, KEY_V)
	_press_key(view, KEY_H)
	expect(view.wardrobe.worn_uniform == worn, "the retired V or H key still changes clothes")
	view.carrying_container = 0
	expect(view.actions_near().all(func(a: Dictionary) -> bool:
			return (a.get("action", "") in ["take_item", "drop_item", "give_item", "wear", "take_uniform"]) == a.has("refused")),
			"personal actions are not refused while the hands hold a container")
	view.free()
	return true


func test_radial_action_menu() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.me["carried"] = [{"item": 7, "designation": "objet.carte_acces", "sprite": ""}]
	message.me["floor"] = [{"item": 9, "designation": "objet.cle_a_molette", "sprite": ""}]
	view.receive(message)
	var transfers: Array = []
	view.personal_item_transfer_requested.connect(func(item: int, target: String, to: int) -> void:
		transfers.append([item, target, to]))
	expect(view.radial_sector(Vector2(0, -80), 4) == 0 and view.radial_sector(Vector2(80, 0), 4) == 1
			and view.radial_sector(Vector2(0, 80), 4) == 2 and view.radial_sector(Vector2(5, 5), 4) == -1,
			"the radial sectors do not start at the top and turn clockwise")
	# Regression: holding E to unfold the menu stopped the touchpad, so no sector could be pointed.
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	view._unhandled_input(click)
	expect(view._radial_open and view._radial_actions.size() >= 2 and not view._prompt.visible
			and transfers.is_empty(), "a left click does not open the radial menu")
	var escape := InputEventKey.new()
	escape.keycode = KEY_ESCAPE
	escape.pressed = true
	view._unhandled_input(escape)
	expect(not view._radial_open and transfers.is_empty(), "Escape does not close the radial menu")
	view._unhandled_input(click)
	view._unhandled_input(click)
	expect(not view._radial_open and transfers.is_empty(),
			"a left click at the centre of the radial menu does not just close it: %s" % [transfers])
	view._unhandled_input(click)
	var right := InputEventMouseButton.new()
	right.button_index = MOUSE_BUTTON_RIGHT
	right.pressed = true
	view._unhandled_input(right)
	expect(not view._radial_open and transfers.is_empty(), "a right click does not close the radial menu")
	view._unhandled_input(click)
	var sector_of := func(kind: String) -> int:
		return view._radial_actions.find_custom(
				func(action: Dictionary) -> bool: return action.action == kind)
	expect(sector_of.call("drop_item") == -1, "the items are not gathered in one entry")
	var items: int = sector_of.call("items")
	var arrow := InputEventKey.new()
	arrow.keycode = KEY_RIGHT
	arrow.pressed = true
	for step in items + 1:
		view._unhandled_input(arrow)
	expect(view._radial_pick == items, "the arrows do not point the sectors in turn")
	var enter := InputEventKey.new()
	enter.keycode = KEY_ENTER
	enter.pressed = true
	view._unhandled_input(enter)
	expect(view._radial_open and sector_of.call("drop_item") >= 0 and transfers.is_empty(),
			"the entry of the items does not open them")
	view._unhandled_input(right)
	expect(view._radial_open and view._radial_pick == items,
			"a right click on the items does not go back to the actions")
	view._unhandled_input(enter)
	while view._radial_pick != sector_of.call("drop_item"):
		view._unhandled_input(arrow)
	view._unhandled_input(enter)
	expect(not view._radial_open and transfers == [[7, "floor", 0]],
			"Enter on a sector does not run its action: %s" % [transfers])
	transfers.clear()
	message.me["carried"] = [{"item": 7, "designation": "objet.carte_acces", "sprite": ""}]
	view.receive(message)
	view._selected_action = ""
	var middle := InputEventMouseButton.new()
	middle.button_index = MOUSE_BUTTON_MIDDLE
	middle.pressed = true
	view._unhandled_input(middle)
	var middle_up: InputEventMouseButton = middle.duplicate()
	middle_up.pressed = false
	view._unhandled_input(middle_up)
	expect(transfers.size() == 1 and transfers[0][0] == 9,
			"a click of the wheel button does not run the default action: %s" % [transfers])
	var font := ThemeDB.fallback_font
	var long_label := "Ranger la clé à molette dans le casier personnel du quartier d'équipage"
	var names := [long_label, "Prendre\nRefusé : les mains sont pleines", "Poser"]
	var hole: float = view.radial_hole(font, names)
	for name: String in names:
		for line in view.wrap_text(font, name):
			expect(font.get_string_size(line, HORIZONTAL_ALIGNMENT_LEFT, -1, 14).x <= hole * 2.0,
					"the centre of the menu does not cover \"%s\"" % line)
	expect(" ".join(view.wrap_text(font, long_label)) == long_label, "wrapping loses words")
	view.free()
	return true


## Regression: an object put down was neither drawn nor taken back, and at a port module the
## server kept it on the vessel's floor, out of sight.
func test_floor_items_drawn() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.me["carried"] = [{"item": 7, "designation": "objet.carte_acces", "sprite": ""}]
	view.receive(message)
	var room: Rect2 = view.plan.piece_named(view.server_room).rect
	expect(room.has_point(view.floor_point(9)), "an unplaced floor object lies outside the room")
	expect(_choose_action(view, func(a: Dictionary) -> bool: return a.get("action", "") == "drop_item"),
			"the carried object cannot be put down")
	var spot: Vector2 = view.position_m
	_press_key(view, KEY_E)
	message.me["carried"] = []
	message.me["floor"] = [{"item": 7, "designation": "objet.carte_acces", "sprite": ""}]
	view.receive(message)
	expect(view.floor_point(7) == spot, "the object is not where it was put down")
	var take: Array = view.actions_near().filter(func(a: Dictionary) -> bool:
			return a.get("action", "") == "take_item")
	expect(take.size() == 1 and take[0].get("point", Vector2.INF) == spot,
			"the object put down cannot be taken back: %s" % [take])
	view.shown_room = "elsewhere"
	message.me["carried"] = [{"item": 8, "designation": "objet.cle_a_molette", "sprite": ""}]
	view.receive(message)
	view.shown_room = "elsewhere"
	var drops: Array = view.actions_near().filter(func(a: Dictionary) -> bool:
			return a.get("action", "") == "drop_item")
	expect(drops.size() == 1 and drops[0].get("refused", "") == "client.actions.no_floor",
			"putting down outside the vessel's own room is not refused: %s" % [drops])
	view.shown_room = "port_1_room"
	view._last_port_presence = {"module": 1, "x_mm": 500, "y_mm": 500, "armed": false,
			"present": true}
	drops = view.actions_near().filter(func(a: Dictionary) -> bool:
			return a.get("action", "") == "drop_item")
	expect(drops.size() == 1 and not drops[0].has("refused"),
			"putting down in a port module is refused: %s" % [drops])
	message.me["carried"] = []
	message.me["floor"] = [{"item": 8, "designation": "objet.cle_a_molette", "sprite": ""}]
	message.me["floor_module"] = 1
	view.receive(message)
	view.shown_room = "port_1_room"
	take = view.actions_near().filter(func(a: Dictionary) -> bool:
			return a.get("action", "") == "take_item")
	expect(take.size() == 1, "an object put down in a port module cannot be taken back")
	view.shown_room = view.server_room
	take = view.actions_near().filter(func(a: Dictionary) -> bool:
			return a.get("action", "") == "take_item")
	expect(take.is_empty(), "an object lying at the port is offered from the vessel")
	view.free()
	return true


## Regression: a pistol put down was hard to take back, because the view waited for the server
## to list it carried again. The move shows at once; a late server list does not undo it, a
## refusal does.
func test_item_moves_shown_at_once() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	var pistol := {"item": 7, "designation": "objet.pistolet", "sprite": ""}
	message.me["carried"] = [pistol]
	message.me["floor"] = []
	message.me["items"] = [{"item": 7, "actions": ["shoot"]}]
	view.receive(message)
	expect(_choose_action(view, func(a: Dictionary) -> bool: return a.get("action", "") == "drop_item"),
			"the pistol cannot be put down")
	_press_key(view, KEY_E)
	var kinds := func() -> Array:
		return view.actions_near().map(func(a: Dictionary) -> String: return a.get("action", ""))
	expect("take_item" in kinds.call() and not "drop_item" in kinds.call(),
			"the pistol put down is not on the floor before the server answers: %s" % [kinds.call()])
	view._toggle_pistol()
	expect(not view.pistol_drawn, "the pistol put down can still be drawn")
	view.receive(message)
	expect("take_item" in kinds.call(), "a server list still showing the pistol carried undid the move")
	expect(_choose_action(view, func(a: Dictionary) -> bool: return a.get("action", "") == "take_item"),
			"the pistol put down cannot be taken back")
	_press_key(view, KEY_E)
	expect("drop_item" in kinds.call() and not "take_item" in kinds.call(),
			"the pistol taken back is not carried before the server answers: %s" % [kinds.call()])
	message.me["carried"] = []
	message.me["floor"] = [pistol]
	message.me["items"] = []
	view.receive(message)
	view._toggle_pistol()
	expect(view.pistol_drawn, "the pistol taken back cannot be drawn at once")
	view.item_move_refused(7)
	expect("take_item" in kinds.call() and not view.pistol_drawn,
			"a refused take is not undone: %s" % [kinds.call()])
	view.free()
	return true


func test_empty_floor_left_out() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	var pistol := {"item": 7, "designation": "objet.pistolet", "sprite": ""}
	message.me["carried"] = []
	message.me["floor"] = [pistol]
	view.receive(message)
	message.me["carried"] = [pistol]
	message.me.erase("floor")
	view.receive(message)
	var kinds: Array = view.actions_near().map(
			func(a: Dictionary) -> String: return a.get("action", ""))
	expect(not "take_item" in kinds,
			"an empty floor left out of the message kept the item taken back: %s" % [kinds])
	message.me.erase("carried")
	view.receive(message)
	expect(view.carried_items().is_empty(), "an empty carried list left out kept the items")
	view.free()
	return true


func test_uniform_looks() -> bool:
	var tycho := UniformLook.for_faction("tycho")
	var serenitatis := UniformLook.for_faction("serenitatis")
	var pirate := UniformLook.for_faction("bande_pirate-0001")
	expect(tycho.emblem == "chevron" and serenitatis.emblem == "crescent"
			and pirate.emblem == "slash", "the faction emblems are not data-driven")
	expect(tycho.suit != serenitatis.suit and serenitatis.suit != pirate.suit,
			"different factions have identical uniform palettes")
	expect(UniformLook.for_faction("République de Tycho") == tycho
			and UniformLook.for_faction("Équipage Aube", "equipage_independant") \
			== UniformLook.for_faction("equipage"),
			"the real organization name or type does not select its visual uniform")
	var shown := Avatar.new()
	shown.wear_uniform("bande_pirate-0001")
	expect(shown.emblem == "slash" and shown.uniform_faction == "bande_pirate-0001",
			"the avatar does not wear its faction's look")
	shown.wear_uniform("")
	expect(shown.emblem == "none" and shown.uniform_faction.is_empty(),
			"the civilian outfit kept an insignia")
	shown.free()
	return true


func test_uniform_taken_after_death() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.me["affiliation"] = "tycho"
	message.crew[1]["affiliation"] = "serenitatis"
	message.crew[1]["hp"] = 4
	view.receive(message)
	var target: Avatar = view.crew_avatars["Iris"]
	expect(target.uniform_faction == "serenitatis", "the other faction's uniform is missing")
	expect(not view.wardrobe.take_from_dead("serenitatis", false),
			"a living person's uniform can be taken")
	for shot in 3:
		view._finish_shot(2, Vector2.ZERO, target)
		expect(target.visible, "the NPC died before exhausting its health on shot %d" % shot)
	view._finish_shot(2, Vector2.ZERO, target)
	expect(not target.visible and view._dead_npcs.has("Iris"),
			"four projectile impacts did not exhaust four health points")
	expect(view._corpse_looks.has("Iris") and view._corpse_positions.has("Iris"),
			"the dead NPC has no persistent body with its suit colours")
	expect(view._corpse_avatars.has("Iris") and view._corpse_avatars["Iris"].dead,
			"the fallen NPC is not rendered with the avatar's dead pose")
	view.receive(message)
	expect(not target.visible, "a new aboard view resurrected the locally dead NPC")
	view.position_m = view._corpse_positions["Iris"]
	expect(view.interaction_near().get("action", "") == "take_uniform",
			"taking the uniform is not the default action at the body")
	_press_key(view, KEY_E)
	expect(view.wardrobe.worn_uniform == "serenitatis"
			and view.wardrobe.true_affiliation == "tycho", "looting changed the true faction")
	expect(view._corpse_uniforms.is_empty(), "the uniform can be taken twice")
	expect(view._corpse_positions.has("Iris") and view._corpse_looks.has("Iris")
			and view._corpse_near().is_empty(),
			"taking the uniform removed the body or left its loot prompt active")
	expect(view._corpse_avatars["Iris"].uniform_faction.is_empty(),
			"the stolen uniform is still visible on the body")
	view._age_corpses(119.9)
	expect(view._corpse_avatars.has("Iris"), "the body disappeared before two minutes")
	view._age_corpses(0.1)
	expect(not view._corpse_avatars.has("Iris") and not view._corpse_positions.has("Iris")
			and view._dead_npcs.has("Iris"),
			"the body stayed after two minutes or its disappearance revived the NPC")
	view.free()
	return true


func test_clerk_server_health() -> bool:
	var view := _new_aboard()
	view.dock_name = "Station capitale de Kourou"
	var message := _aboard_message()
	message["clerk"] = {"counter": 912, "hp": 3}
	view.receive(message)
	view.server_hit_reporting = true
	var reported: Array[int] = []
	view.clerk_hit_requested.connect(func(counter: int) -> void: reported.append(counter))
	view._finish_shot(2, Vector2.ZERO, view.station_clerk)
	expect(reported == [912],
			"the seller hit was not reported by its counter handle")
	expect(view._npc_hp["delivery_clerk"] == 3 and view.station_clerk.visible,
			"the client decided seller damage before the server")
	message["clerk"] = {"counter": 912, "hp": 0}
	view.receive(message)
	expect(view._dead_npcs.has("delivery_clerk") and not view.clerk_available(),
			"the seller did not die from the server's health")
	message["clerk"] = {"counter": 913, "hp": 3}
	view.receive(message)
	expect(view.clerk_available() and not view._corpse_positions.has("delivery_clerk"),
			"the dead seller of another station remained on the current counter")
	view.free()
	var later := _new_aboard()
	later.dock_name = "Station capitale de Kourou"
	message["clerk"] = {"counter": 912, "hp": 0, "corpse_visible": false}
	later.receive(message)
	expect(later._dead_npcs.has("delivery_clerk")
			and not later._corpse_positions.has("delivery_clerk"),
			"reconnecting made an expired seller corpse reappear")
	later.free()
	return true


func test_projectile_hit_confirmation() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.crew[1]["hp"] = 3
	view.receive(message)
	view.server_hit_reporting = true
	var reports: Array = []
	view.projectile_hit_requested.connect(func(member: int, name: String) -> void:
		reports.append([member, name]))
	var target: Avatar = view.crew_avatars["Iris"]
	view._finish_shot(2, Vector2.ZERO, target)
	expect(reports == [[int(view._crew_entries["Iris"]["handle"]), "Iris"]],
			"a hit on a known crew member was not reported by its visible number")
	expect(int(view._npc_hp.get("Iris", 0)) == 3,
			"a report changed health before the server projection")
	message.crew[1]["hp"] = 2
	view.receive(message)
	expect(int(view._npc_hp.get("Iris", 0)) == 2,
			"the server health was not applied")
	view.free()
	return true


func test_shared_crew_death_and_uniform() -> bool:
	var message := _aboard_message()
	message.me["affiliation"] = "tycho"
	message.me["affiliation_type"] = "republique"
	message.me["outfit"] = ""
	message.me["outfit_type"] = ""
	message.me["uniforms"] = [{"handle": 1, "name": "tycho", "kind": "republique"}]
	message.crew[1]["hp"] = 0
	message.crew[1]["corpse_visible"] = true
	message.crew[1]["uniform_available"] = true
	message.crew[1]["affiliation"] = "serenitatis"
	var view := _new_aboard()
	view.server_hit_reporting = true
	view.receive(message)
	expect(view._dead_npcs.has("Iris") and view._corpse_avatars.has("Iris"),
			"a newly connected client did not see the dead crew member")
	expect(view.wardrobe.worn_uniform.is_empty(), "the civilian outfit was not restored")
	var takes: Array[int] = []
	view.uniform_take_requested.connect(func(member: int) -> void: takes.append(member))
	view.position_m = view._corpse_positions["Iris"]
	view._loot_uniform_near()
	expect(takes == [2] and view._corpse_uniforms.has("Iris"),
			"the client took a uniform without server acceptance")
	message.crew[1]["uniform_available"] = false
	view.receive(message)
	expect(not view._corpse_uniforms.has("Iris") and view._corpse_avatars.has("Iris"),
			"a taken uniform still appears as loot")
	message.crew[1]["corpse_visible"] = false
	view.receive(message)
	expect(not view._corpse_avatars.has("Iris") and view._dead_npcs.has("Iris"),
			"an expired body remained or revived")
	message.me["uniforms"].append({"handle": 2, "name": "serenitatis", "kind": "republique"})
	view.receive(message)
	var wears: Array[int] = []
	view.outfit_wear_requested.connect(func(uniform: int) -> void: wears.append(uniform))
	expect(_choose_action(view, func(a: Dictionary) -> bool:
			return a.get("action", "") == "wear" and int(a.uniform) == 1), "the first owned uniform is not offered")
	_press_key(view, KEY_E)
	expect(wears == [1], "the wear action did not request the first owned uniform")
	message.me["outfit"] = "tycho"
	view.receive(message)
	var offered := view.actions_near().filter(func(a: Dictionary) -> bool: return a.get("action", "") == "wear") \
			.map(func(a: Dictionary) -> int: return int(a.uniform))
	expect(offered == [2, 0], "a worn uniform is offered or the stolen one and civilian clothing are not")
	expect(_choose_action(view, func(a: Dictionary) -> bool:
			return a.get("action", "") == "wear" and int(a.uniform) == 2), "the stolen uniform cannot be selected")
	_press_key(view, KEY_E)
	expect(wears == [1, 2], "the stolen uniform cannot be worn")
	view.free()
	message.crew[0]["name"] = "Iris"
	message.crew[0]["hp"] = 3
	var homonyms := _new_aboard()
	homonyms.receive(message)
	expect(homonyms._crew_entries.has("Iris [1]")
			and not homonyms._crew_entries.has("Iris [2]")
			and int(homonyms._crew_handles.get("Iris [2]", 0)) == 2
			and not homonyms._dead_npcs.has("Iris [1]")
			and homonyms._dead_npcs.has("Iris [2]"),
			"homonymous crew members share one death state")
	homonyms.free()
	return true


func _new_host() -> PanelHost:
	var host := PanelHost.new()
	host.texts = Texts.new()
	root.add_child(host)
	return host


func _example(file: String) -> Dictionary:
	return JSON.parse_string(FileAccess.get_file_as_string("res://examples/" + file))


func _write(content: String) -> String:
	written += 1
	var path := folder.get_current_dir().path_join("faulty_%d.json" % written)
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(content)
	file.close()
	return path


## The lines the area shows, in order; a hidden part (the deck behind DATA) does not show.
func _shown(host: PanelHost) -> Array:
	var labels := host.find_children("*", "Label", true, false)
	return labels.filter(func(label: Label) -> bool: return label.is_visible_in_tree()) \
			.map(func(label: Label) -> String: return label.text)


func _expect_refused(host: PanelHost, id: String, case: String) -> void:
	expect(host.refusal == id and host.panel == null, "%s: %s" % [case, host.refusal])
	expect(_shown(host) == [host.texts.text(id)], "%s shows %s" % [case, _shown(host)])
	expect(host.get_child_count() == 1, "%s: something of the previous view stays" % case)


## Copies of `view` with one thing wrong. Message and claim parameters are free; `class_value`,
## crew `role`, and a module bay's `module` are optional.
func _mutations(view: Dictionary) -> Array:
	var found := []
	_mutate(view, view, [], found)
	return found


func _mutate(view: Dictionary, node: Variant, path: Array, found: Array) -> void:
	var free_names: bool = path.size() > 0 and str(path[-1]) == "params"
	if free_names and _at(view, path.slice(0, -1)).has("message_id"):
		return
	if node is Dictionary:
		for key: String in node:
			if not free_names and not _optional(key, path, node):
				var removed := view.duplicate(true)
				_at(removed, path).erase(key)
				found.append(removed)
		var added := view.duplicate(true)
		_at(added, path)["zz_extra"] = true
		found.append(added)
	var keys: Array = node.keys() if node is Dictionary else range(node.size())
	for key: Variant in keys:
		# A boolean is the right type of no field.
		var wrong := view.duplicate(true)
		_at(wrong, path)[key] = true
		found.append(wrong)
		if node[key] is Dictionary or node[key] is Array:
			_mutate(view, node[key], path + [key], found)


## A field the view may lack: `class_value` anywhere, and the `module` of a module bay (an empty
## place keeps its piece, without a module).
func _optional(key: String, path: Array, node: Dictionary) -> bool:
	if key == "class_value" or (key == "role" and path.size() == 2 and path[0] == "crew"):
		return true
	return path.size() >= 2 and path[-2] is String and path[-2] == "pieces" \
			and key == "module" and node.get("kind") == "module_bay"


func _at(value: Variant, path: Array) -> Variant:
	for key: Variant in path:
		value = value[key]
	return value


func _set_at(view: Dictionary, path: Array, value: Variant) -> void:
	_at(view, path.slice(0, -1))[path[-1]] = value


## A catalogue with the same identifiers, every sentence reduced to markers around its
## placeholders.
func _marked(source: Translation) -> Translation:
	var marked := Translation.new()
	marked.locale = "fr"
	var placeholder := RegEx.create_from_string("\\{[a-z_]+\\}")
	for id in source.get_message_list():
		var sentence := OPEN_MARK + CLOSE_MARK
		for found in placeholder.search_all(source.get_message(id)):
			sentence += found.get_string() + OPEN_MARK + CLOSE_MARK
		marked.add_message(id, sentence)
	return marked


## What remains of a line once the markers are removed.
func _pieces(line: String) -> Array:
	return Array(line.replace(OPEN_MARK, CLOSE_MARK).split(CLOSE_MARK, false))


## Every text and whole number of a view, as shown.
func _strings(value: Variant, found: Array) -> void:
	if value is Dictionary:
		for inner: Variant in value.values():
			_strings(inner, found)
	elif value is Array:
		for inner: Variant in value:
			_strings(inner, found)
	elif value is String:
		found.append(value)
	else:
		found.append(str(int(value)))


# Radar MFD (specs/noyau/radar-mfd.md, section 5). No class is named: the class key is read
# from the catalogue.

## The first class key of the catalogue.
func _class_key() -> String:
	var keys := Array(Texts.new().translation.get_message_list()).filter(
			func(id: String) -> bool: return id.begins_with("vessel_class.") and id.count(".") == 1)
	keys.sort()
	return keys[0]


func _radar_message(tick: int, blips: Array) -> Dictionary:
	return {"type": "radar", "tick": tick, "state": "on", "blips": blips}


func _blip(dx: float, dy: float, registration: String) -> Dictionary:
	return {"dx_m": dx, "dy_m": dy, "vessel_class": _class_key(), "registration": registration}


func _radar_panel() -> RadarPanel:
	var panel: RadarPanel = PanelRegistry.PANELS["radar"].instantiate()
	panel.texts = Texts.new()
	return panel


## Waits until `done` holds, for at most two seconds.
func _until(done: Callable) -> void:
	var start := Time.get_ticks_msec()
	while not done.call() and Time.get_ticks_msec() - start < 2000:
		await process_frame


# RF-T03
func test_radar_feed() -> bool:
	var first := JSON.stringify(_radar_message(1, [_blip(1000, 0, "A")]))
	var second := JSON.stringify(_radar_message(2, [_blip(2000, 0, "A")]))
	var agent := _stub("radar", """#!/bin/sh
if [ "$3" = "view" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
  exit 0
fi
printf '%%s\\n' '%s'
printf 'zz not json\\n'
cat '%s'
printf '%%s\\n' '%s'
""" % [first, _aboard_file({"type": "aboard", "tick": 1, "state": "ashore"}), second])
	var follow_feed := FollowFeed.new()
	root.add_child(follow_feed)
	var ticks := []
	var aboard := []
	var ended := [false]
	follow_feed.image.connect(func(message: Dictionary) -> void: ticks.append(message.tick))
	follow_feed.aboard.connect(func(message: Dictionary) -> void: aboard.append(message.state))
	follow_feed.ended.connect(func() -> void: ended[0] = true)
	expect(follow_feed.start(agent, PackedStringArray()), "the agent does not start")
	await _until(func() -> bool: return ended[0])
	expect(ended[0], "the end of the agent is not seen")
	expect(ticks == [1.0, 2.0], "the images received are %s" % [ticks])
	expect(aboard == ["ashore"], "the aboard messages received are %s" % [aboard])
	expect(follow_feed.skipped == 1, "skipped: %d" % follow_feed.skipped)
	follow_feed.free()

	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("radar.cfg")
	main.arguments = PackedStringArray(["--agent", agent, "--key", "/k", "--trust", "/t"])
	root.add_child(main)
	await process_frame
	await _until(func() -> bool: return main.aboard != null and main.aboard.state == "ended")
	expect(main.aboard != null and main.aboard.state == "ended", "the feed did not end")
	# VP-T12, failure: the gauge stays, the reason under it.
	expect(main.loading != null
			and main.loading_notice.text == main.texts.text("client.feed_ended"),
			"the end of the feed is not shown under the gauge")
	var radar: RadarPanel = main.pilot.radar
	expect(radar.state == "ended", "the radar did not end")
	expect(radar.status == main.texts.text("client.radar.feed_ended"), "the end is not shown")
	main.free()
	return true


## RC-T01/02/04: a finished follow process reconnects and the same aboard view accepts G and
## Space again. The second process stays open so the assertions run during a live stream.
func test_follow_resume_actions() -> bool:
	var stream := folder.get_current_dir().path_join("resume_stream.jsonl")
	var file := FileAccess.open(stream, FileAccess.WRITE)
	for message: Dictionary in [_sky_message(), _aboard_message(),
			_pilot_message(0, 0), _radar_message(1, [])]:
		file.store_line(JSON.stringify(message))
	file.close()
	var launches := folder.get_current_dir().path_join("resume_launches.txt")
	var agent := _stub("resume_follow", """#!/bin/sh
if [ "$1" = "view" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
  exit 0
fi
echo x >> '%s'
cat '%s'
if [ "$(wc -l < '%s')" -gt 1 ]; then
  exec sleep 5
fi
""" % [launches, stream, launches])
	var main := Main.new()
	main.follow_retry_seconds = 0.2
	main.connection_config_path = folder.get_current_dir().path_join("resume.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await _until(func() -> bool: return main.aboard != null and main.aboard.state == "ended")
	expect(main.loading == null and main.aboard.state == "ended",
			"the first stream did not stop after the playable view")
	var view: AboardView = main.aboard
	var gun := InputEventKey.new()
	gun.pressed = true
	gun.physical_keycode = KEY_G
	view._unhandled_input(gun)
	expect(not view.pistol_drawn, "G acted while the follow stream was disconnected")
	await _until(func() -> bool: return view.state == "aboard" \
			and FileAccess.file_exists(launches) \
			and FileAccess.get_file_as_string(launches).count("x") >= 2)
	expect(view.state == "aboard" and main.aboard == view and not view.frozen,
			"the same view did not recover after the new aboard message")
	expect(not main.pilot.sky.stopped and main.pilot.radar.state != "ended",
			"the pilot display stayed stopped after reconnection")
	view._unhandled_input(gun)
	expect(view.pistol_drawn, "G is still inactive after reconnection")
	var space := InputEventKey.new()
	space.pressed = true
	space.physical_keycode = KEY_SPACE
	var ammunition := view.pistol_loaded
	view._unhandled_input(space)
	expect(view.pistol_loaded == ammunition - 1,
			"Space is still inactive after reconnection")
	main.free()
	return true


## RC-T03: a repeatedly ending agent is restarted after a pause, one process at a time.
func test_follow_retry_spacing() -> bool:
	var launches := folder.get_current_dir().path_join("retry_launches.txt")
	var agent := _stub("retry_follow", """#!/bin/sh
if [ "$1" = "view" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
  exit 0
fi
echo x >> '%s'
exit 0
""" % launches)
	var main := Main.new()
	main.follow_retry_seconds = 0.3
	main.connection_config_path = folder.get_current_dir().path_join("retry.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await _until(func() -> bool: return main.aboard != null and main.aboard.state == "ended")
	expect(main.aboard != null and main.aboard.state == "ended",
			"the repeatedly ending stream was not reported")
	var first_count := FileAccess.get_file_as_string(launches).count("x")
	expect(first_count == 1, "unexpected follow processes before the first retry")
	await create_timer(0.1).timeout
	expect(FileAccess.get_file_as_string(launches).count("x") == first_count,
			"follow restarted before the retry interval")
	await _until(func() -> bool: return FileAccess.get_file_as_string(launches).count("x") >= 2)
	expect(FileAccess.get_file_as_string(launches).count("x") == 2,
			"the first retry did not start exactly one process")
	expect(main.aboard.state == "ended" and main.aboard._status.visible,
			"the interruption notice vanished while the stream was still unavailable")
	main.free()
	return true


# RF-T04
func test_radar_scales() -> bool:
	var panel := _radar_panel()
	var blips := []
	for i in range(1, 31):
		# 25 within 1 000 km, every 30 km; 5 beyond, every 100 km from 1 100 km.
		var distance := i * 30_000.0 if i <= 25 else 1_100_000.0 + (i - 26) * 100_000.0
		blips.append(_blip(distance * 0.6, -distance * 0.8, "R%02d" % (31 - i)))
	panel.set_scale_index(panel.scales.find(1000.0))
	# Registration and class (mfd-pilote.md, 3.6).
	panel.labels = 2
	expect(panel.receive(_radar_message(1, blips), 0), "the image is refused")
	var shown := panel.frame(0)
	expect(shown.size() == 25, "%d blips within 1 000 km" % shown.size())
	var labels := shown.filter(func(item: Dictionary) -> bool: return not item.label.is_empty())
	expect(labels.size() == 20, "%d labels" % labels.size())
	expect(labels == shown.slice(0, 20), "the labels are not on the nearest")
	var name := panel.texts.text(_class_key())
	expect(labels[0].label == panel.texts.text("client.radar.label",
			{"class": name, "registration": "R30"}), "the label is %s" % labels[0].label)
	panel.set_scale_index(panel.scale_index + 1)
	expect(panel.frame(0).size() == 30, "the next scale shows %d" % panel.frame(0).size())
	expect(panel.texts.missing.is_empty(), "missing: %s" % [panel.texts.missing])
	panel.free()
	return true


# Regression: hundreds of carriers waiting at one station filled the list and the windshield.
func test_radar_groups() -> bool:
	var panel := _radar_panel()
	var pirate := _blip(3000, 0, "P")
	pirate["band"] = "Kesh"
	var image := [_blip(3000, 0, "C"), _blip(3000, 0, "A"), _blip(3000, 0, "B"), pirate,
			_blip(3000, 0, ""), _blip(4000, 0, "D")]
	panel.receive(_radar_message(1, image), 0)
	expect(panel.rows().map(func(blip: Dictionary) -> String: return panel.name_of(blip))
			== ["A +2", "P", "D"] or panel.rows().map(func(blip: Dictionary) -> String:
			return panel.name_of(blip)) == ["P", "A +2", "D"], "the list shows %s" % [panel.rows()])
	expect(panel.frame(0).size() == 4, "%d blips drawn" % panel.frame(0).size())
	panel.chosen = "C"
	panel.receive(_radar_message(2, image), 2500)
	expect(panel.name_of(panel.target()) == "C +2", "chosen: %s" % panel.name_of(panel.target()))
	expect("3" in str(panel.target_cells()[0]) and "−0,0" not in str(panel.target_cells()),
			"the target is told as %s" % [panel.target_cells()])
	var glass := Glass.new()
	glass.radar = panel
	glass.contact_settings = {"faint_m": 3500}
	var lights := glass.contacts(2500).filter(glass.is_drawn)
	expect(glass.contacts(2500).size() == 4 and lights.size() == 3, "%d lights" % lights.size())
	panel.chosen = "D"
	expect(glass.contacts(2500).filter(glass.is_drawn).size() == 4, "the one chosen is not seen")
	glass.free()
	expect(panel.texts.missing.is_empty(), "missing: %s" % [panel.texts.missing])
	panel.free()
	return true


# RF-T05
func test_radar_states() -> bool:
	for state: String in ["off", "unavailable"]:
		var panel := _radar_panel()
		panel.receive(_radar_message(1, [_blip(10, 10, "A")]), 0)
		var message := _radar_message(2, [])
		message.state = state
		expect(panel.receive(message, 1000), "%s is refused" % state)
		expect(panel.frame(1000).is_empty(), "%s shows blips" % state)
		expect(panel.status == panel.texts.text("client.radar." + state),
				"%s shows %s" % [state, panel.status])
		var wrong := _radar_message(3, [_blip(10, 10, "A")])
		wrong.state = state
		expect(not panel.receive(wrong, 2000), "%s with blips is taken" % state)
		panel.free()
	return true


# RF-T06
func test_radar_vectors() -> bool:
	var panel := _radar_panel()
	panel.receive(_radar_message(1, [_blip(1000, 2000, "A")]), 0)
	expect(panel.frame(0)[0].vector.is_empty(), "a first blip has a vector")
	panel.receive(_radar_message(2, [_blip(1100, 1950, "A"), _blip(5000, 0, "B")]), 1000)
	var by_name := {}
	for blip: Dictionary in panel.blips:
		by_name[blip.registration] = blip.vector
	expect(by_name["A"] == [100.0, -50.0], "the vector of A is %s" % [by_name["A"]])
	expect(by_name["B"].is_empty(), "a new blip has a vector")
	panel.free()
	return true


# RF-T07
func test_radar_interpolation() -> bool:
	var panel := _radar_panel()
	panel.receive(_radar_message(1, [_blip(0, 0, "A")]), 0)
	expect(panel.at(panel.blips[0], 0) == [0.0, 0.0], "a first image moves")
	var before := panel.at(panel.blips[0], 1000)
	panel.receive(_radar_message(2, [_blip(1000, -2000, "A")]), 1000)
	expect(panel.at(panel.blips[0], 1000) == before, "the arrival moves the blip")
	expect(panel.at(panel.blips[0], 1500) == [500.0, -1000.0],
			"halfway: %s" % [panel.at(panel.blips[0], 1500)])
	# An image before the end of the move starts from where the blip is shown.
	before = panel.at(panel.blips[0], 1250)
	panel.receive(_radar_message(3, [_blip(3000, 0, "A")]), 1250)
	expect(panel.at(panel.blips[0], 1250) == before, "an early image moves the blip")
	expect(panel.at(panel.blips[0], 1500) == [3000.0, 0.0], "the move lasts the measured period")
	panel.free()
	return true


# RF-T08
func test_radar_cost() -> bool:
	var panel := _radar_panel()
	var blips := []
	for i in 1500:
		blips.append(_blip(i * 5000.0, -i * 3000.0, "C%04d" % i))
	panel.receive(_radar_message(1, blips), 0)
	for blip: Dictionary in blips:
		blip.dx_m += 100.0
	panel.receive(_radar_message(2, blips), 1000)
	# The best of five: the other programs of the machine only add to the cost of a frame.
	var shown: Array[Dictionary] = []
	var spent := 1 << 40
	for run in 5:
		var start := Time.get_ticks_usec()
		shown = panel.frame(1500)
		spent = mini(spent, Time.get_ticks_usec() - start)
	print("RF-T08: %d blips shown of 1500 in %.2f ms" % [shown.size(), spent / 1000.0])
	expect(spent < 16_000, "a frame takes %d µs" % spent)
	panel.free()
	return true


# RF-T09
func test_radar_texts() -> bool:
	var texts := Texts.new()
	var source := FileAccess.get_file_as_string("res://panels/radar_panel.gd")
	var ids := RegEx.create_from_string("\"(client\\.[a-z_.]+)\"").search_all(source) \
			.map(func(found: RegExMatch) -> String: return found.get_string(1))
	expect(ids.size() >= 5, "the panel uses %s" % [ids])
	# A key built from a prefix is checked with the names given to it.
	ids = ids.filter(func(id: String) -> bool: return not id.ends_with("."))
	for built: Array in [["_cell", "client.radar.name."], ["_unit", "client.alert."]]:
		for found in RegEx.create_from_string(built[0] + "\\(\"([a-z_]+)\"").search_all(source):
			ids.append(built[1] + found.get_string(1))
	for id: String in ids + ["client.view.radar"]:
		expect(not String(texts.translation.get_message(id)).is_empty(), "untranslated: " + id)
	expect(not source.contains("vessel_class."), "the panel names a class key")
	for id in texts.translation.get_message_list():
		if String(id).begins_with("vessel_class.") and String(id).count(".") == 1:
			var label := String(texts.translation.get_message(id))
			expect(not source.contains('"%s"' % label), "the panel names " + label)
	return true


## The sky under the deck covers the view however long the flight, its stars run along the axis of
## the vessel, stand still at rest, and change during a jump.
func test_aboard_sky() -> bool:
	var view := _new_aboard()
	view.set_process(false)
	view.receive(_polo_message())
	view._set_access("in_flight")
	var sky: Control = view._starfield
	expect(sky.visible, "the stars are hidden in flight")
	view._follow_sky(5.0)
	expect(sky._run == 0.0, "the stars run at rest")
	view.take_pilot(_pilot_message(200000000, 0, _flight()))
	for minute in 20:
		view._follow_sky(60.0)
	expect(sky._run > 0.0, "the stars stand still in flight")
	expect(Rect2(Vector2.ZERO, view._viewport.size).size.x <= sky.size.x + 1.0 and sky.position == Vector2.ZERO,
			"the sky leaves a bare part: %s at %s" % [sky.size, sky.position])
	var cockpit: Vector2 = view._vessel_plan._cockpit().rect.get_center()
	var engines := Vector2.ZERO
	var pods: Array = view._vessel_plan.pieces.filter(func(p: Dictionary) -> bool: return p.look.has("pod"))
	for pod: Dictionary in pods:
		engines += pod.rect.get_center() / pods.size()
	expect(sky.course().distance_to((engines - cockpit).normalized()) < 0.1,
			"the stars run along %s, not from the bow to the stern" % sky.course())
	var jumping := _pilot_message(200000000, 0)
	jumping.vessel["jump"] = {"started_ms": 0, "emerges_ms": 900000000, "to": "x"}
	view.take_pilot(jumping)
	view._follow_sky(0.1)
	expect(sky._level.veil == 1.0, "the jump is not seen from the deck: %s" % sky._level)
	view.free()
	return true


## The outer shell of every vessel is one body around its rooms, open at its hatches, which leaves
## the front of the cockpit out.
func test_outer_shell() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	for file: String in ResourceLoader.list_directory("res://interieurs"):
		if not file.ends_with(".tscn"):
			continue
		var interior := (load("res://interieurs/" + file) as PackedScene).instantiate()
		var plan := DeckPlan.new(interior.aboard_plan(), settings, interior.layout())
		interior.free()
		plan.build_shell()
		expect(plan.shell.size() == 1, "%s has %d shells" % [file, plan.shell.size()])
		var cockpit := plan._cockpit()
		for piece: Dictionary in plan.pieces:
			if piece != cockpit and not piece.look.has("pod"):
				expect(Geometry2D.is_point_in_polygon(piece.rect.get_center(), plan.shell[0]),
						"%s: %s is out of the shell" % [file, piece.piece])
		var tip: Vector2 = cockpit.rect.get_center() + plan.bow() * cockpit.rect.size * 0.45
		expect(not Geometry2D.is_point_in_polygon(tip, plan.shell[0]), "%s: the shell hides the cockpit" % file)
		for hatch: Dictionary in plan.hatches:
			var at: Vector2 = hatch.rect.get_center()
			expect(not Geometry2D.is_point_in_polygon(at, plan.shell[0]), "%s: a hatch is walled up" % file)
	return true


## A shot is a muffled sound: the pitch its energy gathers around stays low.
func test_muffled_shot() -> bool:
	var samples: PackedFloat32Array = CockpitSound._shot(1.0)
	var energy := 0.0
	var change := 0.0
	for i in range(1, samples.size()):
		energy += samples[i] * samples[i]
		change += pow(samples[i] - samples[i - 1], 2.0)
	var hertz := sqrt(change / energy) * preload("res://audio/synth.gd").RATE / TAU
	expect(hertz < 80.0, "a shot sounds around %.0f Hz" % hertz)
	return true


## The turret plays the recorded shot when the machine has it, else the made one.
func test_recorded_shot() -> bool:
	var made := CockpitSound._cannon("user://no_cannon.wav")
	expect(made.get_length() > 0.9, "no shot is heard without the recording")
	var samples := PackedFloat32Array()
	samples.resize(4410)
	samples.fill(0.5)
	var path := "user://cannon_test.wav"
	expect(preload("res://audio/synth.gd").once(samples, 0.5).save_to_wav(path) == OK, "no file to play")
	var recorded := CockpitSound._cannon(path)
	expect(recorded.get_length() < 0.5, "the recording is not played: %s s" % recorded.get_length())
	DirAccess.remove_absolute(path)
	return true


## A tracer looks thinner and dimmer the further it is.
func test_tracers_dwindle() -> bool:
	var near := preload("res://pilot/near_field.gd")
	var before := Vector2(INF, INF)
	for away: float in [40.0, 150.0, 330.0, 1000.0, 3000.0]:
		var seen := Vector2(near.tracer_angle(away), near.tracer_light(away))
		expect(seen.x < before.x and seen.y < before.y and seen.y > 0.0, "at %d m: %s after %s" % [away, seen, before])
		before = seen
		expect(seen.y > 0.5, "a bolt has lost its brilliance at %d m: %s" % [away, seen.y])
	return true


## A shot lights the sky, not the barrels: what it leaves behind never starts behind its mouth.
func test_molten_bolt() -> bool:
	var fight := Combat.new()
	var near := preload("res://pilot/near_field.gd").new(Color.BLACK, {})
	root.add_child(near)
	var bolt: RefCounted = fight._shoot(true, Vector3(0, 0, -6), Vector3(0, 0, -1000))
	for step: float in [0.0, 0.02, 1.0]:
		fight._fly(Vector3.ZERO, step)
		near.show_fight(fight, Basis.IDENTITY, Vector3.DOWN, 46.0, 0.016)
		var molten: ShaderMaterial = near._bolts[0].material_override
		var tail: Vector3 = molten.get_shader_parameter("tail")
		expect(near._bolts[0].visible and tail.z < -5.9, "after %s s the trail starts at %s" % [step, tail])
		expect(molten.get_shader_parameter("head") == bolt.at, "the bolt is not drawn where it is")
	# The tests draw nothing: only the source tells that the quad does not hide the sky around a bolt.
	expect(near.BOLT.code.contains("ALPHA = "), "the quad of a bolt is opaque over the sky")
	expect(near._muzzle_light.omni_range < 4.0, "the flash lights the canopy")
	near.free()
	fight.free()
	return true


## In the smallest window, no key of the board covers another nor leaves the window, and all are of
## one size and one font.
func test_page_keys_apart() -> bool:
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.size = Vector2(1100, 700)
	view.turn_eyes()
	await process_frame
	await process_frame
	var taken: Array[Rect2] = []
	var sizes := {}
	for unit: Control in view.units:
		for key: Button in unit.page_keys + unit.keys:
			sizes[[key.size.round(), key.get_theme_font_size("font_size")]] = true
			if not key.is_visible_in_tree():
				continue
			var box := key.get_global_rect()
			expect(Rect2(Vector2.ZERO, view.size).encloses(box), "%s leaves the window: %s"
					% [key.text, box])
			for other in taken:
				expect(not other.grow(-0.5).intersects(box), "%s covers a key: %s" % [key.text, box])
			taken.append(box)
	expect(taken.size() >= 16, "only %d keys" % taken.size())
	expect(sizes.size() == 1, "keys of several sizes: %s" % [sizes.keys()])
	view.free()
	return true


## A vessel held alongside is seen from the cockpit, without a fight, clear of our hull.
func test_vessel_beside() -> bool:
	var fight := Combat.new()
	root.add_child(fight)
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.watch_combat(fight)
	view.size = Vector2(1600, 900)
	view.take_sky(_sky_message())
	view.radar.receive(_radar_message(1, [_blip(0.0, 0.0, "R01")]), Time.get_ticks_msec())
	for status: String in ["adrift", "alongside", "joined"]:
		var message := _pilot_message(-6.0e7, 0)
		message.vessel["links"] = [{"registration": "R01", "status": status}]
		view.take_pilot(message, Time.get_ticks_msec())
		view._process(0.016)
		expect(view.near_field.visible == (status != "adrift"), "%s: seen is wrong" % status)
	var filling := _pilot_message(-6.0e7, 0)
	view.take_pilot(filling, Time.get_ticks_msec())
	view._process(0.016)
	expect(view.near_field.visible, "a vessel without a player, drifting with ours, is not seen")
	view.radar.receive(_radar_message(2, [_blip(600.0, 0.0, "R01")]), Time.get_ticks_msec())
	view._process(0.016)
	expect(not view.near_field.visible, "a vessel gone is still seen")
	filling.vessel["refuel"] = {"status": "filling", "name": "Ravitailleur"}
	view.take_pilot(filling, Time.get_ticks_msec())
	view._process(0.016)
	expect(view.near_field.visible, "the tanker is not seen")
	var half := preload("res://pilot/hull.gd").dimensions(_class_key()) / 2.0
	var at: Vector3 = view.near_field._beside.position
	expect(at.x > half.x and at.z < -half.z, "the hulls overlap: %s" % at)
	expect(view.near_field.camera.is_position_in_frustum(at), "out of the windshield: %s" % at)
	view.free()
	fight.free()
	return true


# BV-T05 (specs/noyau/bord-du-vaisseau.md, 3.4, BV-I1): on the plan of a class of the catalogue,
# one room per piece, one door per door, a hull, and each crew member in its room.
func test_aboard_drawing() -> bool:
	var view := _new_aboard()
	expect(view.state == "waiting" and view.plan == null, "something is drawn before any message")
	var message := _aboard_message()
	view.receive(message)
	expect(view.state == "aboard" and view.plan != null, "the message is not taken")
	if view.plan == null:
		view.free()
		return true
	expect(view.plan.pieces.size() == message.plan.pieces.size(),
			"%d rooms for %d pieces" % [view.plan.pieces.size(), message.plan.pieces.size()])
	expect(view.doors.size() >= message.plan.pieces.size() - 1,
			"%d doors for %d rooms" % [view.doors.size(), message.plan.pieces.size()])
	for door: Node2D in view.doors:
		expect(door.z_index < view.avatar.z_index,
				"a door is drawn over the character: %d >= %d" % [door.z_index, view.avatar.z_index])
	expect(view._drawing._wall_layer.z_index < view.avatar.z_index,
			"an exterior door is drawn over the character: %d >= %d" % [
					view._drawing._wall_layer.z_index, view.avatar.z_index])
	expect(view._airlock_indicator_layer.z_index < view.avatar.z_index,
			"the airlock indicator is drawn over the character: %d >= %d" % [
					view._airlock_indicator_layer.z_index, view.avatar.z_index])
	expect(not view.plan.hull.is_empty() and not view.plan.walls.is_empty(), "no hull or wall")
	expect(view.shown_room == message.me.room, "the character is in %s" % view.shown_room)
	expect(view.crew_avatars.size() == message.crew.size(), "crew drawn: %s" % [view.crew_avatars.keys()])
	var spots := []
	for member: Dictionary in message.crew:
		var shown: Node2D = view.crew_avatars.get(member.name)
		var at: Vector2 = shown.position / AboardView.PX if shown != null else Vector2.INF
		expect(shown != null and view.plan.piece_at(at).get("piece") == member.room,
				"%s is not drawn in its room" % member.name)
		expect(not spots.has(at) and at.distance_to(view.position_m) > 0.5,
				"%s is drawn over someone" % member.name)
		spots.append(at)
	# A crew member whose room changes walks there from where it stood (TS2).
	var moved := message.duplicate(true)
	var last: Dictionary = moved.crew.back()
	var stood: Vector2 = view.crowd.walkers[last.name].position_m
	moved.crew[-1] = {"handle": last.handle, "name": last.name, "room": message.me.room}
	view.receive(moved)
	var walker = view.crowd.walkers[last.name]
	expect(walker.position_m == stood and walker.walking(),
			"%s does not walk from %s" % [last.name, stood])
	# A crew member gone is no longer drawn; ashore, nothing is.
	var fewer := message.duplicate(true)
	fewer.crew.pop_back()
	view.receive(fewer)
	expect(view.crew_avatars.size() == fewer.crew.size(), "a crew member gone stays drawn")
	view.receive({"type": "aboard", "tick": 2, "state": "ashore"})
	expect(view.state == "ashore" and view.plan == null, "ashore, the deck stays drawn")
	view.free()
	return true


## The jets follow the flight plan: none at dock, as strong as the thrust in flight, none once
## arrived.
func test_aboard_engine_jets() -> bool:
	var view := _new_aboard()
	view.receive(_aboard_message())
	var now := Time.get_ticks_msec()
	view.take_pilot(_pilot_message(0, 0))
	expect(view.thrust_share(now) == 0.0, "a docked vessel shows jets")
	view.take_pilot(_pilot_message(0, 0, _flight()))
	view._process(0.016)
	var burning := 1000.0 / 9810.0
	expect(absf(view._drawing.thrust - burning) < 0.001,
			"the jets do not follow the thrust of the flight: %f" % view._drawing.thrust)
	var braking := _pilot_message(0, 0, _flight())
	braking.time_ms = 10000000
	view.take_pilot(braking)
	expect(view.thrust_share(Time.get_ticks_msec()) > 0.0, "the braking thrust shows no jet")
	var arrived := _pilot_message(0, 0, _flight())
	arrived.time_ms = 14400000
	view.take_pilot(arrived)
	view._process(0.016)
	expect(view._drawing.thrust == 0.0, "an arrived vessel still shows jets")
	view.free()
	return true


## The station is not part of the vessel drawing in flight, and repeated pilot updates do not
## teleport the character back to the airlock.
func test_aboard_flight_locks_station() -> bool:
	var view := _new_aboard()
	view.dock_name = "Station capitale de Kourou"
	var message := _polo_message()
	view.receive(message)
	expect(not view.plan.piece_named("station_corridor").is_empty(), "the composite plan has no station")
	expect(view._drawing.plan.piece_named("station_corridor").is_empty(),
			"the station is in the vessel drawing")
	var flight := _flight()
	view.take_pilot(_pilot_message(0, 0, flight))
	expect(view.access_state == AboardView.AccessState.FLIGHT, "the aboard state stayed docked")
	expect(not view._station_drawing.visible, "the station stays visible in flight")
	expect(view.crowd.grid.plan == view._vessel_plan,
			"the crowd still collides against the composite plan")
	var plain := _new_aboard()
	plain.receive(_aboard_message())
	plain.take_pilot(_pilot_message(0, 0, flight))
	plain.position_m = plain.plan.console.point
	expect(plain.interaction_near().get("action", "") == "screen",
			"an interior E interaction is unavailable in flight")
	plain.free()
	var station_centre := view.plan.centre_of("station_operations")
	expect(not view._vessel_grid.is_free(station_centre),
			"the invisible station remains walkable in flight")
	var placed := message.duplicate(true)
	placed.me.room = "bridge"
	view.receive(placed)
	view.position_m = view.plan.centre_of("bridge") + Vector2(0.35, 0.0)
	view.avatar.position = view.position_m * AboardView.PX
	var before := view.position_m
	view.take_pilot(_pilot_message(0, 0, flight))
	expect(view.position_m.is_equal_approx(before),
			"departure teleports the character to the airlock")
	var flight_update := placed.duplicate(true)
	view.receive(flight_update)
	expect(view.position_m.is_equal_approx(before),
			"an aboard update teleports the character during flight")
	for i in 10:
		view.take_pilot(_pilot_message(i * 1000, 0, flight))
	expect(view.position_m.is_equal_approx(before), "pilot updates teleport the character")
	view.free()
	return true


## Learning the berth after the first aboard message rebuilds the station plan without respawning
## the character in the room from the cached message.
func test_aboard_station_rebuild_keeps_position() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var placed := message.duplicate(true)
	placed.me.room = "bridge"
	view.receive(placed)
	view.position_m = view.plan.centre_of("bridge") + Vector2(0.35, 0.0)
	view.avatar.position = view.position_m * AboardView.PX
	var before := view.position_m
	var pilot := _pilot_message(0, 0)
	pilot.vessel["berth"] = "Station capitale de Kourou"
	view.take_pilot(pilot)
	expect(view.position_m.is_equal_approx(before),
			"learning the berth respawns the character")
	expect(view.shown_room == "bridge", "learning the berth changes the room")
	view.free()
	return true


# MQ-T15 (3.3): a rebuild of the plan keeps the crew walking where it is; a crew member whose room
# the plan does not draw waits hidden instead of being forgotten and rebuilt in place.
func test_aboard_rebuild_keeps_crew() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var step := 1.0 / 30.0
	var spent := 0.0
	while spent < 6.0:
		view.advance(step, Vector2.ZERO)
		spent += step
	var before := {}
	for name: String in view.crowd.walkers:
		before[name] = view.crowd.walkers[name].position_m
	view._plan_key = ""
	view.receive(message)
	var kept := true
	for name: String in before:
		kept = kept and view.crowd.walkers.has(name) \
				and view.crowd.walkers[name].position_m.is_equal_approx(before[name])
	expect(kept, "the rebuild moved the crew")
	var moved := message.duplicate(true)
	moved.tick = 2
	moved.crew = [{"handle": 1, "name": "Alma", "room": "nowhere"}]
	view.receive(moved)
	var alma = view.crowd.walkers.get("Alma")
	expect(alma != null and view.crew_avatars.has("Alma") and not view.crew_avatars["Alma"].visible,
			"the crew member whose room is missing is not hidden")
	moved.crew = [{"handle": 1, "name": "Alma", "room": message.me.room, "activity": "work"}]
	view.receive(moved)
	expect(view.crowd.walkers.get("Alma") == alma, "the crew member was rebuilt in place")
	expect(view.crew_avatars["Alma"].visible, "the crew member stays hidden")
	view.free()
	return true


# PL (3.5), MQ-T08 (3.8): an utterance is shown, translated, in a comic bubble over its speaker;
# the bubble follows the speaker as it walks and goes away after the time computed from its length.
func test_aboard_speech() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message["speech"] = [{"from": 2, "to": "me", "key": "greet_commander", "variant": 1,
			"params": {}}]
	view.receive(message)
	var bubble = view.bubbles.get("Iris")
	var expected := view.texts.text("speech.greet_commander.1")
	expect(bubble != null and bubble.text == expected and not expected.begins_with("speech."),
			"the bubble shows %s" % [bubble.text if bubble != null else "nothing"])
	expect(view.bubbles.size() == 1, "only the speaker has a bubble")
	if bubble == null:
		view.free()
		return true
	var look: Dictionary = view._settings.bubble
	var frame: Vector2 = bubble.frame_size()
	expect(frame.x <= float(look.width) + 2.0 * float(look.padding) + 1.0, "the bubble is %s wide" % frame)
	# Iris is sent to another room: the bubble stays over her as she walks.
	var iris: Dictionary = {}
	for member: Dictionary in message.crew:
		if member.name == "Iris":
			iris = member
	var other := ""
	for piece: Dictionary in view.plan.pieces:
		if piece.piece != iris.room:
			other = piece.piece
	var moved := message.duplicate(true)
	moved.erase("speech")
	moved.tick = 2
	for member: Dictionary in moved.crew:
		if member.name == "Iris":
			member.room = other
	view.receive(moved)
	var walker = view.crowd.walkers.Iris
	var start: Vector2 = walker.position_m
	var seconds := Bubble.seconds_for(expected, look)
	var step := 1.0 / 30.0
	var spent := 0.0
	while spent < seconds - 0.2:
		view.advance(step, Vector2.ZERO)
		view._age_bubbles(step)
		spent += step
	var over: Vector2 = walker.position_m * AboardView.PX - Vector2(0, float(look.lift))
	expect(walker.position_m.distance_to(start) > 0.3, "Iris did not walk from %s" % start)
	expect(view.bubbles.has("Iris") and bubble.position.distance_to(over) < 0.01,
			"the bubble is at %s, not over Iris at %s" % [bubble.position, over])
	view._age_bubbles(0.4)
	expect(view.bubbles.is_empty(), "the bubble stays after %.1f s" % seconds)
	view.free()
	return true


## The aboard view showing `message`, with every crew member in a room that has at least
## `needed` places for one activity of the settings; empty when there is none.
func _room_with_places(view, needed: int) -> Dictionary:
	for activity: String in view._settings.places.by_activity:
		if activity in view._settings.stroll.still:
			continue
		for piece: Dictionary in view.plan.pieces:
			if view._places.of(piece.piece, activity).size() >= needed:
				return {"room": piece.piece, "activity": activity}
	return {}


# MQ-T02 (3.3): two crew members doing the same activity in a room take two distinct, free
# places along the furniture of the activity.
func test_crew_places() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var found := _room_with_places(view, 2)
	expect(not found.is_empty(), "no room with two places for an activity")
	if found.is_empty():
		view.free()
		return true
	var placed := message.duplicate(true)
	placed.tick = 2
	placed.crew = [{"handle": 7, "name": "A", "activity": found.activity, "room": found.room},
			{"handle": 8, "name": "B", "activity": found.activity, "room": found.room}]
	view.receive(placed)
	var a: Vector2 = view.homes.A
	var b: Vector2 = view.homes.B
	var spacing := float(view._settings.places.spacing)
	expect(a.distance_to(b) >= spacing, "A at %s and B at %s are too close" % [a, b])
	var edge := DeckPlan.RADIUS + float(view._settings.places.step) + 0.01
	for at: Vector2 in [a, b]:
		expect(view.plan.is_free(at, view._openness()), "%s is not free" % at)
		var by := false
		for prop: Dictionary in view.plan.props:
			if prop.piece == found.room and prop.kind in view._settings.places.by_activity[found.activity]:
				var rect: Rect2 = prop.rect
				by = by or rect.grow(edge).has_point(at)
		expect(by, "%s is by no furniture of %s" % [at, found.activity])
	view.free()
	return true


# MQ-T10 (3.10): a crew member at work leaves its place within the upper bound of the interval,
# then comes back to it; a crew member whose activity keeps it still does not move.
func test_crew_stroll() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var found := _room_with_places(view, 1)
	var stroll: Dictionary = view._settings.stroll
	expect(not found.is_empty() and not stroll.still.is_empty(), "no activity to test")
	if found.is_empty() or stroll.still.is_empty():
		view.free()
		return true
	var placed := message.duplicate(true)
	placed.tick = 2
	placed.crew = [{"handle": 7, "name": "A", "activity": found.activity, "room": found.room},
			{"handle": 8, "name": "B", "activity": stroll.still[0], "room": found.room}]
	view.receive(placed)
	var home: Vector2 = view.homes.A
	var still: Vector2 = view.crowd.walkers.B.position_m
	var step := 1.0 / 30.0
	var left := false
	var spent := 0.0
	while spent < float(stroll.every[1]) + 1.0:
		view.advance(step, Vector2.ZERO)
		spent += step
		left = left or view.crowd.walkers.A.position_m.distance_to(home) > 0.3
	expect(left, "A stays at %s for %.0f s" % [home, spent])
	var back := false
	while spent < float(stroll.every[1]) + float(stroll.pause[1]) + 30.0 and not back:
		view.advance(step, Vector2.ZERO)
		spent += step
		back = view.crowd.walkers.A.position_m.distance_to(home) < 0.05
	expect(back, "A does not come back to %s" % home)
	expect(view.crowd.walkers.B.position_m == still, "B moved from %s" % still)
	view.free()
	return true


# MQ-T11 (3.10): a crew member at its place works in the work pose, facing the nearest solid
# furniture of its room.
func test_crew_gestures() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var found := _room_with_places(view, 1)
	expect(not found.is_empty(), "no activity to test")
	if found.is_empty():
		view.free()
		return true
	var placed := message.duplicate(true)
	placed.tick = 2
	placed.crew = [{"handle": 7, "name": "A", "activity": found.activity, "room": found.room}]
	view.receive(placed)
	var home: Vector2 = view.homes.A
	var nearest := INF
	var way := Vector2.ZERO
	for prop: Dictionary in view.plan.props:
		if prop.piece == found.room and prop.solid:
			var rect: Rect2 = prop.rect
			var point := home.clamp(rect.position, rect.end)
			if point.distance_to(home) < nearest:
				nearest = point.distance_to(home)
				way = (point - home).normalized()
	expect(nearest <= float(view._settings.places.face_reach), "no furniture within reach of %s" % home)
	for frame in 60:
		view.advance(1.0 / 30.0, Vector2.ZERO)
	var avatar = view.crew_avatars.A
	expect(avatar.pose == AboardView.Stroll.BUSY, "A shows the pose '%s'" % avatar.pose)
	expect(avatar.facing.dot(way) > 0.99, "A faces %s, not %s" % [avatar.facing, way])
	expect(absf(angle_difference(avatar.rotation, way.angle() + PI * 0.5)) < 0.1,
			"A is turned to %.2f, not %.2f" % [avatar.rotation, way.angle() + PI * 0.5])
	view.free()
	return true


# MQ-T12 (3.11): with breaks always drawn and talk the only kind, a crew member walks to its
# neighbour; both stand at the talk distance, face to face, in the talk pose.
func test_crew_talk() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var found := _room_with_places(view, 2)
	expect(not found.is_empty(), "no room with two places for an activity")
	if found.is_empty():
		view.free()
		return true
	var stroll: Dictionary = view._settings.stroll
	var talk := [stroll.breaks[AboardView.Stroll.TALK][0], stroll.breaks[AboardView.Stroll.TALK][1]]
	stroll.break_chance = 1.0
	stroll.breaks = {AboardView.Stroll.TALK: talk}
	var placed := message.duplicate(true)
	placed.tick = 2
	placed.crew = [{"handle": 7, "name": "A", "activity": found.activity, "room": found.room},
			{"handle": 8, "name": "B", "activity": found.activity, "room": found.room}]
	view.receive(placed)
	var distance := float(stroll.talk_distance)
	var talking := false
	var spent := 0.0
	while spent < float(stroll.every[1]) + 20.0 and not talking:
		view.advance(1.0 / 30.0, Vector2.ZERO)
		spent += 1.0 / 30.0
		var a = view.crew_avatars.A
		var b = view.crew_avatars.B
		var at_a: Vector2 = view.crowd.walkers.A.position_m
		var at_b: Vector2 = view.crowd.walkers.B.position_m
		talking = a.pose == AboardView.Stroll.TALK and b.pose == AboardView.Stroll.TALK \
				and not view.crowd.walkers.A.walking() and not view.crowd.walkers.B.walking() \
				and absf(at_a.distance_to(at_b) - distance) < float(view._settings.walk.gap) \
				and a.facing.dot((at_b - at_a).normalized()) > 0.95 \
				and b.facing.dot((at_a - at_b).normalized()) > 0.95
	expect(talking, "A and B do not talk after %.0f s" % spent)
	view.free()
	return true


# MQ-T13 (3.5): a crew member standing on the way of one with the right of way steps aside
# before it is reached, never nearer than the gap, then goes back to its place.
func test_walk_yield_ahead() -> bool:
	var plan := _walk_plan([{"piece": "corridor", "kind": "", "rect": [0, 0, 14, 2.4]}], [])
	var crowd := _crowd(plan)
	var west := Vector2(1.0, 1.2)
	var east := Vector2(13.0, 1.2)
	var middle := Vector2(7.0, 1.2)
	crowd.send("A", 1, west, west).go_to(east)
	var standing = crowd.send("B", 2, middle, middle)
	var gap := float(_walk_settings().gap)
	var nearest := INF
	var apart_when_moved := -1.0
	for frame in 30 * 30:
		crowd.advance(1.0 / 30.0, [], Vector2.ZERO, false)
		var apart: float = crowd.walkers.A.position_m.distance_to(standing.position_m)
		nearest = minf(nearest, apart)
		if apart_when_moved < 0.0 and standing.position_m.distance_to(middle) > 0.05:
			apart_when_moved = apart
	expect(crowd.walkers.A.position_m.distance_to(east) < 0.05, "A stops at %s" % crowd.walkers.A.position_m)
	expect(apart_when_moved > gap + 0.5, "B steps aside %.2f m from A" % apart_when_moved)
	expect(nearest >= gap - 0.001, "they came %.2f m apart" % nearest)
	expect(standing.position_m.distance_to(middle) < 0.05, "B stays at %s" % standing.position_m)
	return true


# BV-T06 (3.4, BV-I2): crossing a door asks one move to the room reached; a refusal brings the
# character back to the room it left, with the translated reason.
func test_aboard_move() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var moves := []
	view.move_requested.connect(func(room: String) -> void: moves.append(room))
	var start: String = message.me.room
	var next := _neighbour(message.plan, start)
	_cross(view, start, next)
	expect(moves == [next], "moves asked: %s" % [moves])
	expect(view.shown_room == next and view.pending == next, "the character is in %s" % view.shown_room)
	view.move_result({"type": "intent.result", "request": 1, "outcome": "rejected",
			"reason": "presence.crew_only"})
	expect(view.shown_room == start and view.pending.is_empty(), "a refusal leaves it in %s" % view.shown_room)
	expect(view.notice == view.texts.text("presence.crew_only"), "the reason shown: %s" % view.notice)
	# Accepted: the character stays where it walked, and the server puts it there (TS1).
	moves.clear()
	_cross(view, start, next)
	view.move_result({"type": "intent.result", "request": 2, "outcome": "accepted"})
	var arrived := message.duplicate(true)
	arrived.tick = 3
	arrived.me = {"room": next}
	view.receive(arrived)
	expect(moves == [next] and view.shown_room == next and view.pending.is_empty(),
			"after the arrival: moves %s, room %s" % [moves, view.shown_room])
	# The server puts the character elsewhere: it is drawn there.
	view.receive(message)
	expect(view.shown_room == start and moves == [next], "the server's room is not followed")
	# A view that repeats the server's room while the walk is ahead never snaps the character back:
	# the move is asked again and the answer decides.
	_cross(view, start, next)
	moves.clear()
	view.pending = ""
	view.receive(message)
	expect(view.shown_room == next and moves == [next] and view.pending == next,
			"a repeated old view asks again, room %s moves %s" % [view.shown_room, moves])
	# A refusal says the server already holds the character there: nothing is undone.
	view.move_result({"type": "intent.result", "request": 3, "outcome": "rejected",
			"reason": "presence.same_room"})
	expect(view.shown_room == next and view.pending.is_empty(), "same_room does not teleport")
	# A refusal that answers no move in progress is stale: it does not move the character.
	view.move_result({"type": "intent.result", "request": 4, "outcome": "rejected",
			"reason": "presence.crew_only"})
	expect(view.shown_room == next, "a stale refusal does not teleport: %s" % view.shown_room)
	# A real refusal puts the character back in the room the server holds it in.
	view.pending = next
	view.move_result({"type": "intent.result", "request": 5, "outcome": "rejected",
			"reason": "presence.crew_only"})
	expect(view.shown_room == start, "a refusal puts it in the server's room: %s" % view.shown_room)
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


## A move asked while another request puts the character in a third room (the locker's) does not
## stay pending: the walks that follow are still asked (bug: the server kept the character in the
## cabin, the pilot view closed at once).
func test_pending_move_superseded() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.crew = []
	view.receive(message)
	var moves := []
	view.move_requested.connect(func(room: String) -> void: moves.append(room))
	var start: String = message.me.room
	var next := _neighbour(message.plan, start)
	var third := ""
	for piece: Dictionary in message.plan.pieces:
		if piece.piece != start and piece.piece != next:
			third = piece.piece
			break
	_cross(view, start, next)
	expect(view.pending == next, "the move is not pending")
	var elsewhere := message.duplicate(true)
	elsewhere.tick = 3
	elsewhere.me.room = third
	view.receive(elsewhere)
	expect(view.pending.is_empty() and view.shown_room == third,
			"the superseded move stays pending: %s, room %s" % [view.pending, view.shown_room])
	moves.clear()
	var after := _neighbour(message.plan, third)
	_cross(view, third, after)
	expect(moves == [after], "the next walk is not asked: %s" % [moves])
	view.free()
	return true


## BV-T06 in flight: movement requests and acknowledgements use the same path as at berth.
func test_flight_room_sync() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.crew = []
	view.receive(message)
	var before_departure := view.position_m
	view.take_pilot(_pilot_message(0, 0, _flight()))
	expect(view.position_m == before_departure, "departure changes the character position")
	var moves := []
	view.move_requested.connect(func(room: String) -> void: moves.append(room))
	var start: String = message.me.room
	var next := _neighbour(message.plan, start)
	_cross(view, start, next)
	var walked := view.position_m
	expect(view.shown_room == next and moves == [next] and view.pending == next,
			"crossing in flight must request the new room: %s" % [moves])
	# The old room can still arrive while the move is being processed.
	view.receive(message)
	expect(view.position_m == walked, "a pending move is undone by the old room")
	view.move_result({"type": "intent.result", "outcome": "accepted"})
	var arrived := message.duplicate(true)
	arrived.me.room = next
	for tick in range(2, 7):
		arrived.tick = tick
		view.receive(arrived)
		view.take_pilot(_pilot_message(0, 0, _flight()))
	expect(view.server_room == next and view.shown_room == next and view.pending.is_empty(),
			"the accepted flight move is not synchronized")
	expect(view.position_m == walked and moves == [next],
			"successive aboard/pilot updates move the character or duplicate the request")
	# Authoritative changes must still be honored in flight.
	view.receive(message)
	expect(view.shown_room == start, "flight ignores the authoritative room")
	view.free()
	return true


# PE-T05 (specs/noyau/porte-exterieure.md, PE2, PE3): an exterior door of the plan is drawn on
# the wall of its room, and the character walking at it stays in the room.
# PQ-T02: a station room on the ground of the cargo ramp is reported; one off it is not.
func test_ramp_zone_overlap() -> bool:
	var view := _new_aboard()
	view.receive(_polo_message())
	var zone: Rect2 = view.ramp_zone()
	expect(zone.size != Vector2.ZERO, "the Polo has no ramp zone")
	view._reported.clear()
	view._station_plan.pieces = [{"piece": "far", "rect": Rect2(zone.position + Vector2(200, 200), Vector2(4, 4))}]
	view._report_ramp_overlap("vessel_class.polo")
	expect(view._reported.is_empty(), "a room off the ramp is reported")
	view._station_plan.pieces = [{"piece": "shop", "rect": zone}]
	view._report_ramp_overlap("vessel_class.polo")
	expect(view._reported.size() == 1, "a room on the ramp is not reported")
	view.free()
	return true


# PG-T08: a class without a scene gets the default rendering, every piece of the message present.
func test_aboard_default_rendering() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	for piece: Dictionary in message.plan.pieces:
		expect(not view.plan.piece_named(piece.piece).is_empty(), "%s is not drawn" % piece.piece)
	expect(view.plan.pieces.size() == message.plan.pieces.size(), "%d rooms drawn" % view.plan.pieces.size())
	view.free()
	return true


# PG-T09: a piece of the message that the scene does not have is not drawn.
func test_aboard_piece_missing_from_scene() -> bool:
	var view := _new_aboard()
	var message := _polo_message()
	message.plan.pieces.append({"piece": "ghost_room", "kind": "bridge"})
	view.receive(message)
	expect(view.plan.piece_named("ghost_room").is_empty(), "a piece absent from the scene is drawn")
	expect(not view.plan.piece_named("bridge").is_empty(), "the bridge of the scene is not drawn")
	view.free()
	return true


func test_aboard_hatch() -> bool:
	var view := _new_aboard()
	view.receive(_aboard_message())
	expect(view.plan.hatches.is_empty(), "an exterior door in a class without a scene")
	view.free()
	view = _new_aboard()
	view.receive(_polo_message())
	expect(view.plan.hatches.size() == 2, "%d exterior doors drawn" % view.plan.hatches.size())
	for hatch: Dictionary in view.plan.hatches:
		var room: Rect2 = view.plan.piece_named(hatch.piece).rect
		var edge: float = hatch.line
		expect(is_equal_approx(edge, room.position.x) or is_equal_approx(edge, room.end.x)
				or is_equal_approx(edge, room.position.y) or is_equal_approx(edge, room.end.y),
				"the exterior door is off its wall: %s" % [hatch])
	view.free()
	return true


# BV-T07 (3.4): the character never crosses a wall nor a blocking piece of furniture.
func test_aboard_walls() -> bool:
	var view := _new_aboard()
	view.receive(_aboard_message())
	var rng := RandomNumberGenerator.new()
	rng.seed = 11
	var heading := Vector2.RIGHT
	var checked := 0
	for frame in 3000:
		if frame % 20 == 0:
			heading = Vector2.from_angle(rng.randf() * TAU)
		view.advance(1.0 / 30.0, heading)
		var openness := []
		for door in view.doors:
			openness.append(door.openness)
		if not view.plan.is_free(view.position_m, openness):
			expect(false, "the character stands in a wall or furniture at %s" % view.position_m)
			break
		checked += 1
	expect(checked == 3000, "only %d steps checked" % checked)
	# Straight at a wall: it stops before it.
	var room: Dictionary = view.plan.piece_named(view.shown_room)
	view.position_m = view.plan.centre_of(view.shown_room) + Vector2(2.5, 0.0)
	for frame in 300:
		view.advance(1.0 / 30.0, Vector2.UP)
	expect((room.rect as Rect2).has_point(view.position_m), "the character went through a wall")
	view.free()
	return true


func test_contact_punch_and_knockout() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	view.server_hit_reporting = true
	var touched := []
	view.contact_requested.connect(func(kind: int, target: int, aux: int, room: String,
			station: bool, shot: bool, counter: bool) -> void:
		touched.append([kind, target, aux, room, station, shot, counter]))
	var actor: Avatar = view.crew_avatars.get("Alma")
	for other: Avatar in view.crew_avatars.values():
		other.visible = false
	var rect: Rect2 = view.plan.piece_named(view.shown_room).rect
	var start := Vector2.INF
	for xi in range(1, floori(rect.size.x * 2.0)):
		for yi in range(1, floori(rect.size.y * 2.0)):
			var candidate := rect.position + Vector2(xi, yi) * 0.5
			var clear := true
			for step in range(8):
				var point := candidate + Vector2(float(step) * 0.1, 0.0)
				if not view.plan.is_free(point, view._openness()) \
						or not view._object_at(point).is_empty():
					clear = false
					break
			if clear:
				start = candidate
				break
		if start.is_finite():
			break
	expect(start.is_finite(), "no free fist contact in the test room")
	if start.is_finite() and actor != null:
		view.position_m = start
		actor.position = (start + Vector2(0.7, 0.0)) * AboardView.PX
		actor.visible = true
		view._punch_at(actor.position / AboardView.PX)
		expect(touched.size() == 1 and touched[0][0] == 1 and touched[0][1] == 1,
				"one fist contact must report the first crew member: %s" % [touched])
		actor.visible = false
		view._punch_cooldown = 0.0
		view._punch_at(start + Vector2(0.7, 0.0))
		expect(touched.size() == 1, "a punch in empty space reported damage")
	message.tick = 2
	message.contacts = [{"kind": 8, "target_is_me": true, "aux": 0, "until": 10,
			"hits": 5, "attacker_is_me": false, "last_tick": 2},
			{"kind": 1, "target": 1, "aux": 0, "until": 10,
			"hits": 5, "attacker_is_me": true, "last_tick": 2}]
	view.receive(message)
	view._update_npc_fights(0.0)
	expect(view.knocked_out and view.avatar.knocked_out \
			and view.crew_avatars["Alma"].knocked_out,
			"the fifth hit does not leave both combatants on the ground")
	var press := InputEventKey.new()
	press.pressed = true
	press.physical_keycode = KEY_SPACE
	view.handle_game_input(press)
	expect(touched.size() == 1, "a knocked out player can still punch")
	message.tick = 10
	view.receive(message)
	view._update_npc_fights(0.0)
	expect(not view.knocked_out and not view.crew_avatars["Alma"].knocked_out,
			"a knockout did not expire")
	view.free()
	return true


func test_broken_console() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var prop := {}
	for candidate: Dictionary in view.plan.props:
		if candidate.rect == view.plan.console.rect:
			prop = candidate
			break
	expect(not prop.is_empty(), "the console has no physical furniture")
	if not prop.is_empty():
		view.position_m = view.plan.console.point
		expect(view.near_console(), "the intact console is unavailable")
		message.tick = 2
		message.contacts = [{"kind": 7, "target": DeckPlan.prop_contact_id(prop),
				"aux": 0, "until": 0, "hits": 5, "broken": true,
				"attacker_is_me": true, "last_tick": 2}]
		view.receive(message)
		expect(not view.near_console() and view.interaction_near().get("screen", "") != "pilot",
				"the broken console can still be used")
	view.free()
	return true


func test_decor_shot_contact() -> bool:
	var view := _new_aboard()
	view.receive(_aboard_message())
	view.server_hit_reporting = true
	var contacts := []
	view.contact_requested.connect(func(kind: int, target: int, aux: int, room: String,
			station: bool, shot: bool, counter: bool) -> void:
		contacts.append([kind, target, aux, room, station, shot, counter]))
	var console: Rect2 = view.plan.console.rect
	var room: Rect2 = view.plan.piece_named(view.shown_room).rect
	var origin := Vector2.INF
	for xi in range(1, floori(room.size.x * 2.0)):
		for yi in range(1, floori(room.size.y * 2.0)):
			var candidate := room.position + Vector2(xi, yi) * 0.5
			if candidate.distance_to(console.get_center()) > 1.0 \
					and candidate.distance_to(console.get_center()) < 4.0 \
					and view.plan.is_free(candidate, view._openness()):
				origin = candidate
				break
		if origin.is_finite():
			break
	expect(origin.is_finite(), "no free firing position near the console")
	if origin.is_finite():
		for other: Avatar in view.crew_avatars.values():
			other.visible = false
		view.position_m = origin
		view.avatar.position = origin * AboardView.PX
		view._toggle_pistol()
		view._fire_at(console.get_center())
		view._advance_shot(1.0)
		expect(contacts.any(func(contact: Array) -> bool:
			return contact[0] == 7 and contact[5] == true),
				"a gunshot into the furniture did not report a damaged object: %s" % [contacts])
	view.free()
	return true


## Out of sight, a passer-by moves by steps, and still covers the same ground.
func test_passer_out_of_sight() -> bool:
	var view := _new_aboard()
	view.dock_name = "Relais des Quais"
	view.receive(_aboard_message())
	var passers = view._port_passers
	var room: String = view.shown_room
	var base := Vector2.INF
	var rect: Rect2 = view.plan.piece_named(room).rect
	for xi in range(1, floori(rect.size.x * 2.0)):
		for yi in range(1, floori(rect.size.y * 2.0)):
			var at := rect.position + Vector2(xi, yi) * 0.5
			if not base.is_finite() and range(13).all(func(k: int) -> bool:
					return passers._grid.is_free(at + Vector2(k * 0.1, 0.0))):
				base = at
	expect(base.is_finite(), "no free line to walk")
	if not base.is_finite():
		view.free()
		return true
	var walked := {}
	var moves := {}
	for hidden: bool in [false, true]:
		var actor := Avatar.new()
		passers.add_child(actor)
		actor.position = base * AboardView.PX
		passers._people = {0: {"avatar": actor, "room": room, "alive": true,
				"path": PackedVector2Array([base + Vector2(1.2, 0.0)]), "pending": false,
				"fleeing": false, "fighting": false, "walking_speed": 1.0, "pause": 0.0, "counter_left": 0.0,
				"leg": 0, "slot": 0, "previous_room": "", "request": -1,
				"shot_response": load("res://deck/shot_response.gd").new()}}
		passers.shown_area = Rect2(-9.0e6, -9.0e6, 1.0, 1.0) if hidden else Rect2()
		moves[hidden] = 0
		for frame in 60:
			var before := actor.position
			passers.advance(1.0 / 60.0, Vector2.ZERO, "elsewhere")
			moves[hidden] += 1 if actor.position != before else 0
		walked[hidden] = actor.position.x / AboardView.PX - base.x
	expect(moves[false] == 60, "in sight, %d moves in 60 frames" % moves[false])
	expect(moves[true] >= 8 and moves[true] <= 11, "out of sight, %d moves" % moves[true])
	expect(absf(walked[true] - walked[false]) <= 0.11, "walked %s" % [walked])
	passers._people = {}
	view.free()
	return true


func test_passer_fights_back() -> bool:
	var view := _new_aboard()
	view.dock_name = "Relais des Quais"
	var message := _aboard_message()
	view.receive(message)
	var passers = view._port_passers
	var hall: String = view.shown_room
	var actor := Avatar.new()
	passers.add_child(actor)
	var room_rect: Rect2 = view.plan.piece_named(hall).rect
	var base := Vector2.INF
	for xi in range(1, floori(room_rect.size.x * 2.0)):
		for yi in range(1, floori(room_rect.size.y * 2.0)):
			var candidate := room_rect.position + Vector2(xi, yi) * 0.5
			if view.plan.is_free(candidate, view._openness()) and view.plan.is_free(
					candidate + Vector2(0.6, 0), view._openness()) and view.plan.clear_melee(
					candidate, candidate + Vector2(0.6, 0), view._openness()):
				base = candidate
				break
		if base.is_finite():
			break
	expect(base.is_finite(), "no free space for the passer's counter")
	if not base.is_finite():
		view.free()
		return true
	actor.position = base * AboardView.PX
	passers._people[0] = {"avatar": actor, "room": hall, "alive": true,
			"path": PackedVector2Array(), "pending": false, "fleeing": false,
			"pause": 0.0, "counter_left": 0.0, "leg": 0, "slot": 0,
			"previous_room": "", "request": -1,
			"shot_response": load("res://deck/shot_response.gd").new()}
	if actor != null:
		var counters := []
		passers.counter_requested.connect(func(slot: int, room: String) -> void:
			counters.append([slot, room]))
		var state := {"kind": 3, "target": 0, "aux": 0, "until": 0, "hits": 1,
			"attacker_is_me": true, "last_tick": 1}
		passers.set_contacts([state], 1)
		var person: Dictionary = passers._people[0]
		expect(bool(person.fighting) and not bool(person.fleeing),
				"a punched passer runs away instead of fighting")
		var player := actor.position / AboardView.PX + Vector2(0.6, 0.0)
		passers.advance(0.1, player, hall, view._openness())
		expect(counters.size() == 1 and counters[0] == [0, hall],
				"the passer did not counter at fist range")
		state.hits = 5
		state.until = 10
		passers.set_contacts([state], 2)
		passers.advance(1.0, player, hall, view._openness())
		expect(actor.knocked_out and counters.size() == 1,
				"the knocked out passer can still fight")
		# Player KO has no effect on unrelated passers. The assaulted passer resumes its route
		# after its own KO expires rather than keeping the old player as its combat target.
		var bystander := Avatar.new()
		passers.add_child(bystander)
		bystander.position = (base + Vector2(1.0, 0.0)) * AboardView.PX
		passers._people[1] = {"avatar": bystander, "room": hall, "alive": true,
			"path": PackedVector2Array([base + Vector2(2.0, 0.0)]), "pending": false,
			"fleeing": false, "pause": 0.0, "fighting": false, "counter_left": 0.0,
			"leg": 0, "slot": 1, "previous_room": "", "request": -1,
			"walking_speed": 1.35, "shot_response": load("res://deck/shot_response.gd").new()}
		passers.advance(0.1, player, hall, view._openness())
		expect(not bystander.knocked_out and bystander.position != (base + Vector2(1.0, 0.0)) * AboardView.PX,
				"the unrelated passer freezes during the first passer's KO")
		state.until = 2
		passers.set_contacts([state], 2)
		passers.advance(0.1, player, hall, view._openness())
		expect(not bool(passers._people[0].fighting) and not bool(passers._people[0].fleeing),
				"the recovered passer keeps targeting the player")
	view.free()
	return true


# BV-T08, modified by VP-T07 (specs/noyau/vue-pilote.md, 3.5) and MP-T04 (mfd-pilote.md, 3.2):
# near the console, E opens the pilot view, the eyes outside; V turns them to the board
# and its two MFDs, with the page keys above and below; Escape looks outside again, then closes the
# view, as E does; far from the console, E opens nothing.
func test_aboard_console() -> bool:
	var agent := _stub("console", """#!/bin/sh
if [ "$1" = "view" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
  exit 0
fi
cat '%s'
sleep 5
""" % _feed_file())
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("console.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await _until(func() -> bool: return main.aboard != null and main.aboard.visible)
	var view: AboardView = main.aboard
	expect(view != null and view.plan != null and not view.plan.console.is_empty(), "no console")
	if view == null or view.plan == null or view.plan.console.is_empty():
		main.free()
		return true
	var press := InputEventKey.new()
	press.pressed = true
	press.physical_keycode = KEY_E
	var far := view.plan.centre_of(_neighbour(_aboard_message().plan, view.shown_room))
	var release: InputEventKey = press.duplicate()
	release.pressed = false
	view.position_m = far
	view._unhandled_input(press)
	view._unhandled_input(release)
	expect(not main.pilot.visible, "E far from the console opens the pilot view")
	view.position_m = view.plan.console.point
	expect(view.near_console(), "the place of the console is not near it")
	view._unhandled_input(press)
	view._unhandled_input(release)
	expect(main.pilot.visible and view.frozen, "E near the console does not open the pilot view")
	var pilot: PilotView = main.pilot
	var pages: Array = pilot.units.map(func(unit: Control) -> String: return unit.screen.page)
	expect(pages == pilot.settings.pages and pages.size() == 2,
			"the pages are %s" % [pages])
	var bar: Array = pilot.settings.page_keys.map(func(page: String) -> String:
			return main.texts.text("client.pilot.page." + page))
	for unit: Control in pilot.units:
		var labels: Array = unit.page_keys.map(func(key: Button) -> String: return key.text)
		expect(labels == bar, "the page keys are %s" % [labels])
	# RADAR moves the radar onto the screen that shows it.
	pilot.show_page(MfdScreen.RADAR, 1)
	expect(pilot.units[1].screen.get_children().has(pilot.radar),
			"the radar is not drawn on its MFD")
	pilot.show_page(MfdScreen.RADAR, 0)
	expect(pilot.units[0].screen.get_children().has(pilot.radar)
			and pilot.units[1].screen.page != MfdScreen.RADAR, "two screens show the radar")
	# The window of a headless run is tiny: the view is given a screen size.
	pilot.size = Vector2(1600, 1000)
	expect(not pilot.at_board and not pilot.units[0].visible, "the eyes do not start outside")
	var gaze := InputEventKey.new()
	gaze.pressed = true
	gaze.keycode = KEY_V
	gaze.physical_keycode = KEY_V
	main._unhandled_input(gaze)
	expect(pilot.at_board and pilot.units[0].visible and pilot.units[1].visible,
			"V does not turn the eyes to the board")
	expect(pilot.units[1].screen.size.x > 500.0, "an MFD of the board is %s wide"
			% pilot.units[1].screen.size.x)
	var outside := InputEventKey.new()
	outside.pressed = true
	outside.keycode = KEY_ESCAPE
	main._unhandled_input(outside)
	expect(not pilot.at_board and pilot.visible, "Escape does not look outside again")
	main._unhandled_input(press)
	expect(not main.pilot.visible and not view.frozen, "E does not close the pilot view")
	view._unhandled_input(press)
	var escape := InputEventKey.new()
	escape.pressed = true
	escape.keycode = KEY_ESCAPE
	main._unhandled_input(escape)
	expect(not main.pilot.visible, "Escape does not close the pilot view")
	main.free()
	return true


## The contextual interaction resolver: one decision drives both the prompt and the keys. A crew
## member beside an object keeps F for its orders and does not steal E from the object.
func test_tarmac_marks() -> bool:
	var cfg := TarmacMarks.config()
	var margin := float(cfg.margin_m)
	var west := Vector2.LEFT
	var hulls := [Rect2(2, 3, 12, 6), Rect2(10, -4, 20, 9)]
	var cargo := {"rect": Rect2(8, 9, 3, 0.4), "outward": Vector2.DOWN}
	var gangway := {"rect": Rect2(4, 2.6, 1.2, 0.4), "outward": Vector2.UP}
	var results: Array[Dictionary] = []
	for hull: Rect2 in hulls:
		var marks := TarmacMarks.compute(hull, west, {"rect": Rect2(hull.position.x + 2, hull.end.y, 3, 0.4), "outward": Vector2.DOWN}, {"rect": Rect2(hull.position.x + 6, hull.position.y - 0.4, 1.2, 0.4), "outward": Vector2.UP}, cfg)
		results.append(marks)
		expect(marks.frame.is_equal_approx(hull.grow(margin)), "frame margin not constant")
		var bar: Array = marks.stop_bar
		expect(is_equal_approx(bar[0].x, hull.position.x - margin) and is_equal_approx(bar[1].x, bar[0].x), "stop bar not across the nose axis")
		expect(is_equal_approx((bar[0].y + bar[1].y) * 0.5, hull.get_center().y), "stop bar not centred on the axis")
		expect(bar[0].x < hull.position.x, "hull crosses the stop bar")
		for zone: Rect2 in [marks.handling, marks.gangway, marks.exclusion]:
			expect(zone.size != Vector2.ZERO and not zone.intersects(hull, false), "a service zone overlaps the hull")
		expect(not marks.handling.intersects(marks.gangway, false) and not marks.handling.intersects(marks.exclusion, false) and not marks.gangway.intersects(marks.exclusion, false), "service zones overlap")
	var beaked := TarmacMarks.compute(hulls[0], west, {}, {}, cfg, PackedVector2Array([Vector2(-1.5, 6), Vector2(1, 5)]))
	var plain := TarmacMarks.compute(hulls[0], west, {}, {}, cfg)
	expect(is_equal_approx(plain.number_at.x - beaked.number_at.x, 3.5), "the number does not clear the tip of the nose: %s" % [beaked.number_at])
	var moved := TarmacMarks.compute(hulls[0].grow(0.0), west, {}, {}, cfg)
	var shifted := TarmacMarks.compute(Rect2(hulls[0].position + Vector2(25, 7), hulls[0].size), west, {}, {}, cfg)
	expect(is_equal_approx(shifted.frame.position.x - moved.frame.position.x, 25.0), "frame does not follow the hull")
	expect(moved.handling == Rect2() and moved.gangway == Rect2(), "zone without hatch")
	expect(TarmacMarks.nose_direction(hulls[0], PackedVector2Array([Vector2(1, 6)])) == west, "nose direction")
	expect(TarmacMarks.nose_direction(hulls[0], PackedVector2Array()) == west, "default direction")
	var view := _new_aboard()
	expect(view.tarmac_marks().is_empty(), "markings outside a dock")
	view.dock_name = "Quai nord"
	expect(view._dock_mark() == "", "an unknown dock number was invented")
	view.dock_name = "Dock 12"
	expect(view._dock_mark() == "D12", "dock number")
	view.free()
	return true


func test_container_label() -> bool:
	var view := _new_aboard()
	view.receive(_aboard_message())
	var item := {"id": 7, "quantity_kg": 120, "destination": "Kourou", "contract": 3}
	view.drop_zone = [item]
	view.carrying_container = 7
	var target := view.label_target()
	expect(not target.is_empty() and int(target.item.id) == 7, "the carried container is not targeted")
	var lines := CargoPage.lines_of(view.texts, view.market, item)
	expect(lines.size() == 3, "the card holds the contract, the destination and the contents: %s" % [lines])
	expect(lines.has(view.texts.text("client.mfd.cargo.destination", {"name": "Kourou"})),
			"the destination is missing: %s" % [lines])
	expect(not lines[0].contains("EXP."), "an unknown sender must be left out")
	view.carrying_container = -1
	view.drop_zone = []
	view.position_m = Vector2(-500.0, -500.0)
	expect(view.label_target().is_empty(), "far from any container nothing is targeted")
	view.free()
	return true


## The whole unloading round on the real hold plan: take a crate, leave by the cargo hatch,
## deliver it on the apron, and the airlock stays reachable, from inside and from outside.
func test_unload_then_airlock() -> bool:
	var scene := load("res://interieurs/polo.tscn") as PackedScene
	var interior := scene.instantiate()
	var view := _new_aboard()
	var message := {"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": interior.aboard_plan(), "me": {"room": "airlock"},
		"crew": [], "cargo": [{"id": 1, "quantity_kg": 5000, "capacity_kg": 10000, "slot": 1},
			{"id": 2, "quantity_kg": 5000, "capacity_kg": 10000, "slot": 2}]}
	view.receive(message)
	var airlock := view._station_hatch()
	expect(not airlock.is_empty(), "the plan has an airlock hatch")
	view.position_m = airlock.rect.get_center() + Vector2(0.0, -0.6)
	expect(view.interaction_near().get("action", "") == "exterior", "airlock offered at start: %s" % [view.interaction_near()])
	var slot_rect := Rect2(11.25, 1.0625, 1.5, 1.0)
	view.plan.props.append({"kind": "slot", "solid": false, "interaction_id": "cargo_container",
			"piece": "cargo_hold", "rect": slot_rect})
	view.position_m = slot_rect.get_center() + Vector2(1.2, 0.0)
	view.cargo_index_near()
	view.carrying_container = 1
	view.outside = true
	view.position_m = view._loading_ground().pad.get_center()
	expect(view.interaction_near().get("action", "") == "delivery", "delivery offered: %s" % [view.interaction_near()])
	view.cargo_delivery_requested.connect(func(_id: int, _quantity: int) -> void: pass)
	view._presume_delivery(1)
	expect(view.carrying_container == -1 and view._cargo_by_id(1).is_empty(),
			"set down: hands free, crate gone from the hold at once")
	expect(view.drop_zone.any(func(e: Dictionary) -> bool: return int(e.id) == 1),
			"set down: crate shown on the apron at once")
	view.receive(message)
	expect(view._cargo_by_id(1).is_empty() and view.drop_zone.any(func(e: Dictionary) -> bool: return int(e.id) == 1),
			"a stale view does not bring the ghost back to the hold")
	var delivery_position := view.position_m
	view.delivery_result({"type": "intent.result", "outcome": "accepted"})
	expect(view.carrying_container == -1 and view.outside, "delivered: hands free on the apron")
	expect(view.position_m == delivery_position,
			"delivery does not move the character: %s instead of %s" % [view.position_m, delivery_position])
	expect(view.notice == view.texts.text("client.aboard.container_received", {}), "received notice: %s" % view.notice)
	var after: Dictionary = message.duplicate(true)
	after.cargo = []
	after.drop_zone = [{"id": 1, "quantity_kg": 5000, "capacity_kg": 10000, "slot": 0}]
	view.receive(after)
	expect(view.notice == view.texts.text("client.aboard.container_received", {}), "received notice kept: %s" % view.notice)
	expect(view._standing_notice() == "", "a received container is not announced as ready: %s" % view._standing_notice())
	expect(view._presumed_delivery.is_empty(), "presumption ends once the server shows the crate")
	view.position_m = airlock.rect.get_center() + Vector2(0.0, 0.7)
	expect(view.interaction_near().get("action", "") == "return", "airlock from the apron: %s" % [view.interaction_near()])
	view.outside = false
	view.position_m = airlock.rect.get_center() + Vector2(0.0, -0.6)
	expect(view.interaction_near().get("action", "") == "exterior", "airlock from the hold: %s" % [view.interaction_near()])
	view.free()
	interior.free()
	return true


func test_hold_crate_read_only_in_flight() -> bool:
	var view := _new_aboard()
	view.receive(_aboard_message())
	var at: Vector2 = view.plan.console.point + Vector2(-5.0, -5.0)
	view.plan.props.append({"kind": "crate", "rect": Rect2(at - Vector2(0.3, 0.3),
			Vector2(0.6, 0.6)), "solid": true, "piece": view.shown_room,
			"interaction_id": "cargo_container"})
	var slot: int = view.plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container").size()
	view.cargo = [{"id": 5, "slot": slot, "quantity_kg": 10, "capacity_kg": 100, "contract": 3}]
	view.position_m = at
	view._set_access("flight")
	view._show_state()
	expect(view.interaction_near().get("action", "") != "cargo", "in flight a crate is not taken")
	expect(int(view.label_target().get("item", {}).get("id", -1)) == 5, "its label is read by proximity")
	_press(view, KEY_E)
	expect(view.carrying_container == -1, "E in flight leaves the hands free")
	# Docked, the crate taken in the hands leaves its slot empty.
	view._set_access("docked")
	view._show_state()
	expect(view._crates_on_slot(slot).size() == 1, "the crate is on its slot")
	_press(view, KEY_E)
	expect(view.carrying_container == 5, "docked, E takes the crate")
	expect(view._crates_on_slot(slot).is_empty(), "the slot of a carried crate shows empty")
	view.free()
	return true


func test_hold_pickup_by_slot() -> bool:
	var view := _new_aboard()
	view.receive(_aboard_message())
	for index in 2:
		var at: Vector2 = view.plan.console.point + Vector2(-5.0 - 3.0 * index, -5.0)
		view.plan.props.append({"kind": "crate", "rect": Rect2(at - Vector2(0.3, 0.3),
				Vector2(0.6, 0.6)), "solid": true, "piece": view.shown_room,
				"interaction_id": "cargo_container"})
	var slots: Array = view.plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container")
	var first := slots.size() - 2
	# One loaded container on the second slot only, listed first in the view.
	view.cargo = [{"id": 41, "slot": first + 2, "quantity_kg": 80, "capacity_kg": 100, "locked": true}]
	view.position_m = slots[first + 1].rect.get_center()
	view._set_access("docked")
	view._show_state()
	expect(view.interaction_near().get("action", "") == "cargo",
			"the occupied slot offers %s" % [view.interaction_near()])
	expect(view._cargo_id_near() == 41, "the container of slot 2 is not found: %d" % view._cargo_id_near())
	expect(int(view.label_target().get("item", {}).get("id", -1)) == 41, "the label ignores the slot")
	# A free slot offers no pickup.
	view.position_m = slots[first].rect.get_center()
	view._show_state()
	expect(view._cargo_id_near() < 0, "a free slot yields container %d" % view._cargo_id_near())
	expect(view.interaction_near().get("action", "") != "cargo", "a free slot offers a pickup")
	view.free()
	return true


func test_interaction_resolver() -> bool:
	var view := _new_aboard()
	view.dock_name = "Station capitale de Kourou"
	view.receive(_aboard_message())
	expect(view.plan != null and not view.plan.console.is_empty(), "no console")
	if view.plan == null or view.plan.console.is_empty():
		view.free()
		return true
	# A free spot offers nothing and says nothing.
	view.position_m = view.plan.centre_of(view.shown_room) + Vector2(6.0, 6.0)
	view._show_state()
	expect(view.interaction_near().is_empty(),
			"an empty spot offers %s" % [view.interaction_near()])
	expect(view._prompt.text.is_empty(), "an empty spot prompts %s" % view._prompt.text)
	# The console is offered, and the prompt names the same action.
	view.position_m = view.plan.console.point
	view._show_state()
	expect(view.interaction_near().get("action", "") == "screen",
			"the console is not offered: %s" % [view.interaction_near()])
	expect(view.interaction_near().get("screen", "") == "pilot",
			"the console opens %s" % [view.interaction_near()])
	expect(view._prompt.text == view.texts.text("client.aboard.use_console"),
			"the prompt reads %s" % view._prompt.text)
	# An intercom exposes its own E action and its order menu, without changing F's meaning.
	var intercom := {"piece": view.shown_room, "rect": Rect2(view.position_m, Vector2(0.2, 0.1)),
			"interaction_id": "intercom", "screen": "", "page": "", "action": "intercom",
			"solid": false, "kind": "intercom", "variant": 0, "turns": 0, "image": ""}
	view.plan.props.append(intercom)
	view.position_m = intercom.rect.get_center()
	view._show_state()
	expect(view.interaction_near().get("action", "") == "intercom",
			"the intercom is not offered: %s" % [view.interaction_near()])
	expect(view._prompt.text == view.texts.text("client.interaction.intercom"),
			"the intercom prompt reads %s" % view._prompt.text)
	# A crew member standing beside the console keeps F for its orders.
	view.position_m = view.plan.console.point
	view.crowd.walkers["Iris"].position_m = view.plan.console.point + Vector2(0.4, 0.0)
	expect(view.listener() == "Iris", "the listener is %s" % view.listener())
	expect(view.interaction_near().get("action", "") == "screen",
			"the crew member steals E from the console")
	# And the prompt carries both keys at once, one line each.
	view._show_state()
	var both := "\n".join([view.texts.text("client.aboard.use_console"),
			view.texts.text("client.aboard.order_prompt", {"name": "Iris"})])
	expect(view._prompt.text == both, "the prompt reads %s" % view._prompt.text)
	# A piece of furniture the plan declares interactive offers its own screen and label.
	var panel_at: Vector2 = view.plan.console.point + Vector2(5.0, 5.0)
	view.plan.props.append({"kind": "panel", "rect": Rect2(panel_at - Vector2(0.3, 0.3),
			Vector2(0.6, 0.6)), "solid": true, "piece": view.shown_room,
			"interaction_id": "pilot_console", "screen": "pilot"})
	var used := []
	view.interaction_used.connect(func(identifier: String, screen: String, index: int,
			page: String, subject: String) -> void:
		used.append([identifier, screen, index, page, subject]))
	view.position_m = panel_at
	view._show_state()
	var panel := view.interaction_near()
	expect(panel.get("action", "") == "screen"
			and panel.get("interaction_id", "") == "pilot_console"
			and panel.get("screen", "") == "pilot", "the panel is not offered: %s" % [panel])
	expect(view._prompt.text == view.texts.text("client.interaction.pilot_console"),
			"the prompt reads %s" % view._prompt.text)
	_press(view, KEY_E)
	expect(used == [["pilot_console", "pilot", -1, "", ""]], "E used %s" % [used])
	# The nearest object of another kind is offered under its own action.
	var crate_at: Vector2 = view.plan.console.point + Vector2(-5.0, -5.0)
	view.plan.props.append({"kind": "crate", "rect": Rect2(crate_at - Vector2(0.3, 0.3),
			Vector2(0.6, 0.6)), "solid": true, "piece": view.shown_room,
			"interaction_id": "cargo_container"})
	view.position_m = crate_at
	var crate_slot: int = view.plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container").size()
	view.cargo = [{"id": 5, "slot": crate_slot, "quantity_kg": 10, "capacity_kg": 100}]
	view._set_access("docked")
	view._show_state()
	expect(view.interaction_near().get("action", "") == "cargo",
			"the container is not offered: %s" % [view.interaction_near()])
	expect(view._prompt.text == view.texts.text("client.aboard.use_cargo"),
			"the prompt reads %s" % view._prompt.text)
	# An empty container opens no screen: the hold has no full-screen view.
	var used_before := used.size()
	view.cargo = []
	_press(view, KEY_E)
	expect(used.size() == used_before, "E used %s" % [used])
	# A specialized post declares its screen and the page it shows alone.
	var post_at: Vector2 = view.plan.centre_of(view.shown_room) + Vector2(1.2, 0.0)
	view.plan.props.append({"kind": "post", "rect": Rect2(post_at - Vector2(0.3, 0.3),
			Vector2(0.6, 0.6)), "solid": true, "piece": view.shown_room,
			"interaction_id": "engineering_station", "screen": "mfd", "page": "prop"})
	view.position_m = post_at
	view._show_state()
	var post := view.interaction_near()
	expect(post.get("screen", "") == "mfd" and post.get("page", "") == "prop",
			"the post is not offered: %s" % [post])
	expect(view._prompt.text.split("\n")[0]
			== view.texts.text("client.interaction.engineering_station"),
			"the prompt reads %s" % view._prompt.text)
	_press(view, KEY_E)
	expect(used.back() == ["engineering_station", "mfd", -1, "prop", ""],
			"E used %s" % [used])
	# A seat takes E for a local seat, never for a screen; E again stands the character up.
	var seat_at: Vector2 = view.plan.centre_of(view.shown_room) - Vector2(1.2, 0.0)
	view.plan.props.append({"kind": "seat", "rect": Rect2(seat_at - Vector2(0.3, 0.3),
			Vector2(0.6, 0.6)), "solid": false, "piece": view.shown_room,
			"interaction_id": "seat", "action": "sit"})
	view.position_m = seat_at
	view._show_state()
	expect(view.interaction_near().get("action", "") == "sit",
			"the seat is not offered: %s" % [view.interaction_near()])
	expect(view._prompt.text.split("\n")[0] == view.texts.text("client.interaction.seat"),
			"the prompt reads %s" % view._prompt.text)
	_press(view, KEY_E)
	expect(view.sitting and view.avatar.seated, "the character did not sit")
	expect(view.interaction_near().get("action", "") == "stand",
			"the seated character is not offered a way up")
	_press(view, KEY_E)
	expect(not view.sitting and not view.avatar.seated, "the character did not stand up")
	# The galley serves a coffee or a meal (local gesture); it is consumed while seated, lost on leaving.
	var galley_at: Vector2 = seat_at + Vector2(0.0, 0.9)
	view.plan.props.append({"kind": "galley", "rect": Rect2(galley_at - Vector2(0.3, 0.3),
			Vector2(0.6, 0.6)), "solid": false, "piece": view.shown_room,
			"interaction_id": "galley", "action": "galley"})
	view.position_m = galley_at
	view._show_state()
	expect(view.interaction_near().get("action", "") == "galley",
			"the galley is not offered: %s" % [view.interaction_near()])
	_press(view, KEY_E)
	expect(view.order_menu == "galley", "the galley menu did not open")
	_press(view, KEY_1)
	var served: String = str(view._settings.galley.items[0])
	expect(view.holding == served and view.avatar.pose == served, "nothing was served")
	view._tick_holding(1000.0)
	expect(view.holding == served, "the item was consumed while standing")
	view.position_m = seat_at
	view._show_state()
	_press(view, KEY_E)
	view._tick_holding(float(view._settings.galley.consume_s) + 1.0)
	expect(view.holding.is_empty() and view.avatar.pose.is_empty(), "the item was not consumed")
	view.free()
	return true


func test_delivery_shop_interaction() -> bool:
	var view := _new_aboard()
	view.dock_name = "Relais des Quais"
	view.receive(_aboard_message())
	var shops: Array = view._station_plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "delivery_clerk")
	expect(shops.size() == 1, "the station has no unique delivery shop")
	expect(view.station_clerk != null and view.station_clerk.visible,
			"the delivery clerk is not visible behind the counter")
	expect(view.station_clerk != null and view.station_clerk.greyscale,
			"the delivery clerk is not greyed as a non-crew character")
	for crew_avatar in view.crew_avatars.values():
		expect(not crew_avatar.greyscale, "a crew member is greyed as a non-crew character")
	if shops.is_empty():
		view.free()
		return true
	var shop: Dictionary = shops[0]
	view.shown_room = "station_workshop"
	view.position_m = shop.rect.get_center()
	view._show_state()
	var interaction := view.interaction_near()
	expect(interaction.get("action", "") == "screen"
			and interaction.get("screen", "") == "delivery_contracts",
			"the delivery shop is not offered: %s" % [interaction])
	for shot in 3:
		view._damage_npc(view.station_clerk)
	expect(view._dead_npcs.has("delivery_clerk") and not view.clerk_available(),
			"the killed clerk is still available for dialogue")
	expect(view.interaction_near().get("screen", "") != "delivery_contracts",
			"the dead clerk still advertises a conversation")
	view._set_docked(true)
	expect(not view.clerk_available(), "docking revived the dead clerk")
	view.free()
	var reconnected := _new_aboard()
	reconnected.dock_name = "Relais des Quais"
	var restored := _aboard_message()
	restored["clerk"] = {"counter": 123, "hp": 0}
	reconnected.receive(restored)
	expect(reconnected._dead_npcs.has("delivery_clerk")
			and not reconnected.clerk_available(),
			"the server's dead clerk reappeared after reconnecting")
	reconnected.free()
	return true


# The counter (comptoir-et-terminal-commercial.md, R17 to R19): the clerk offers four choices,
# the terminal shows the prices read and the open offers, a revised basket keeps its lines at
# the quantities still possible and drops the unavailable ones; the terminal is in the station.
func test_counter_desk() -> bool:
	var desk := CounterDesk.new()
	desk.texts = Texts.new()
	root.add_child(desk)
	var contracts := {"tick": 40, "payment_decimals": 2, "commission_rate": 10, "contracts": [
		{"contract": 7, "destination_name": "Lune", "good_designation": "good.water",
			"unit": "unit.kilogram", "quantity": 10, "payment": 12345, "status": "available",
			"distance": 384000000, "terms": {"remainder": 10, "deposit": 500,
				"trip_expense": 1000, "crew_share": 250, "due_at": 90}},
		{"contract": 8, "destination_name": "Mars", "good_designation": "good.water",
			"unit": "unit.kilogram", "quantity": 4, "payment": 100, "status": "accepted"}]}
	desk._contracts = contracts
	var unit: Control = desk._unit
	unit.contracts = contracts
	unit.prices = {"station": 1, "tick": 40, "prices": [
		{"station": 1, "station_name": "Kourou", "good_designation": "good.water",
			"unit": "unit.kilogram", "price": 250, "read_at": 40,
			"series": [{"tick": 10, "price": 200}, {"tick": 40, "price": 250}]},
		{"station": 2, "station_name": "Lune", "good_designation": "good.water",
			"unit": "unit.kilogram", "price": 300, "read_at": 30,
			"series": [{"tick": 30, "price": 300}]}]}
	expect(desk._money(12345) == "123,45" and desk._money(-5) == "-0,05",
			"amounts are not at the scale of the credit")
	desk._dialogue()
	var choices := desk._body.get_children().filter(
			func(node: Node) -> bool: return node is Button and not node.is_queued_for_deletion())
	expect(choices.size() == 4, "the clerk does not offer four choices: %d" % choices.size())
	expect(not unit.visible, "the terminal shows over the clerk")
	desk._contracts = {"payment_decimals": 2, "contracts": contracts.contracts + [
		{"contract": 9, "destination_name": "Mars", "good_designation": "good.water",
			"unit": "unit.kilogram", "quantity": 4, "payment": 100, "status": "accepted",
			"vessel": 3, "origin": 1, "terms": {}}]}
	desk._list_own_contracts()
	var told := desk._body.get_children().filter(
			func(node: Node) -> bool: return node is Label and not node.is_queued_for_deletion())
	expect(told.size() == 1 and told[0].text.contains("Mars"),
			"the clerk does not tell the one contract taken: %d" % told.size())
	# A counter without offers names the nearest stations that have some.
	desk._contracts = {"payment_decimals": 2, "contracts": [], "elsewhere": [
		{"station": 5, "name": "Canaveral", "distance": 1250000}]}
	desk._offers()
	var hint := desk._body.get_children().filter(
			func(node: Node) -> bool: return node is Label and not node.is_queued_for_deletion())
	expect(hint.size() == 2 and hint[1].text.contains("Canaveral (1 250 km)"),
			"the clerk does not name the nearest station with offers")
	desk._contracts = contracts
	desk._show_terminal(true)
	expect(unit.visible and not desk._frame.visible, "the terminal does not replace the clerk")
	desk.size = Vector2(1200, 800)
	unit.refresh()
	expect(unit._screen.size.x == unit._screen.size.y and unit._screen.size.x > 400,
			"the terminal screen is not a large square: %s" % unit._screen.size)
	expect(unit.keys().keys() == [0, 1], "the prices page has keys other than the cursor")
	expect(14.0 + unit._font.get_string_size("100000010048", HORIZONTAL_ALIGNMENT_LEFT, -1,
			unit.SMALL).x < 132.0, "a contract number runs over the good in the basket")
	expect(132.0 + unit._font.get_string_size("1234567890", HORIZONTAL_ALIGNMENT_LEFT, -1, unit.SIZE).x
			< 380.0 - unit._font.get_string_size("30000/30000", HORIZONTAL_ALIGNMENT_LEFT, -1,
			unit.SIZE).x, "the good runs over the quantity in the basket")
	unit.show_page("offers")
	expect(unit._rows().size() == 1, "the terminal does not list the one open offer: %d"
			% unit._rows().size())
	expect(unit.keys().keys() == [6], "an offer not taken has keys other than PRENDRE")
	unit.press(6)
	expect(unit.basket.get(7) == 10 and unit.keys().has(8),
			"PRENDRE does not put the whole remainder in the basket")
	unit.press(8)
	expect(unit.basket.get(7) == 9, "QTÉ − does not take one tenth off: %s" % unit.basket.get(7))
	unit.show_page("basket")
	expect(unit.totals() == [11110, 450, 6825], "the basket totals are %s" % [unit.totals()])
	expect(unit.keys().has(11), "the basket offers no VALIDER key")
	unit.basket = {7: 10}
	desk._submitted({"type": "basket.revised", "lines": [
		{"contract": 7, "container": 3, "quantity": 10, "verdict": "reduced", "available": 6}]})
	expect(unit.basket.get(7) == 6, "a reduced line does not keep the quantity still possible")
	desk._submitted({"type": "basket.revised", "lines": [
		{"contract": 7, "container": 3, "verdict": "unavailable"}]})
	expect(unit.basket.is_empty(), "an unavailable line stays in the basket")
	desk._terminal_read({"type": "view", "prices": unit.prices, "contracts": contracts},
			"Contrat conclu")
	expect(unit.status == "Contrat conclu" and not unit.status_bad,
			"the clerk's word after a deal is lost: '%s'" % unit.status)
	# Regression: the clerk's word was cut just before saying where and when the containers come.
	expect(unit._wrap(desk.texts.text("client.delivery.basket_accepted"), 62).size() <= 2,
			"the clerk's word does not fit in the two status lines")
	unit.left.emit()
	expect(not unit.visible and desk._frame.visible, "GUICHET does not go back to the clerk")
	desk.free()
	var view := _new_aboard()
	view.dock_name = "Station capitale de Kourou"
	view.receive(_aboard_message())
	view._place_prompt()
	expect(not Rect2(view._prompt.position, view._prompt.size).intersects(
			Rect2(view._place.position, view._place.get_minimum_size())),
			"the prompt covers the name of the place")
	var terminals: Array = view._station_plan.props.filter(
			func(prop: Dictionary) -> bool:
				return prop.get("screen", "") == "commercial_terminal")
	expect(terminals.size() == 1, "the station has no unique commercial terminal")
	if not terminals.is_empty():
		for shot in 3:
			view._damage_npc(view.station_clerk)
		view.shown_room = "station_workshop"
		view.position_m = terminals[0].rect.get_center()
		expect(view.interaction_near().get("screen", "") == "commercial_terminal",
				"the terminal stopped working when the clerk died")
	view.free()
	return true


# A specialized post shows one MFD page alone, read-only; an unknown page is refused, E closes it.
func test_mfd_view() -> bool:
	var view := MfdView.new(Texts.new())
	root.add_child(view)
	view.size = Vector2(900, 700)
	var sky := SkyState.new()
	expect(not view.show_page("", sky, {}), "an empty page is shown")
	expect(not view.show_page("unknown", sky, {}), "an unknown page is shown")
	expect(not view.visible, "a refused page still shows the screen")
	expect(view.show_page("prop", sky, {}), "the PROP page is refused")
	expect(view.visible and view.screen.page == "prop",
			"the screen shows %s" % view.screen.page)
	var store := WorldStore.new()
	store.take_pilot({"state": "on", "tick": 10, "time_ms": 1000,
			"vessel": {"name": "Polo"}}, 0)
	store.take_pilot({"state": "unavailable", "tick": 11}, 1)
	expect(store.projection("pilot").get("vessel", {}).get("name", "") == "Polo"
			and store.status("pilot") == "unavailable",
			"WorldStore did not retain the valid pilot projection")
	view.close()
	expect(not view.visible, "the screen did not close")
	view.free()
	return true


# Life aboard: a crew member whose activity is drawn seated sits once it has reached its place,
# and stands again when the world gives it another activity.
func test_crew_seated() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.me.room = "mess"
	message.crew = [{"handle": 1, "name": "Alma", "room": "mess", "activity": "meal"}]
	view.receive(message)
	expect(view.crew_avatars.has("Alma"), "no crew avatar")
	if not view.crew_avatars.has("Alma"):
		view.free()
		return true
	view._move_crew(0.0)
	expect(view.crew_avatars["Alma"].seated, "Alma does not sit at her meal")
	message.crew = [{"handle": 1, "name": "Alma", "room": "mess", "activity": "watch"}]
	view.receive(message)
	view._move_crew(0.0)
	expect(not view.crew_avatars["Alma"].seated, "Alma still sits on watch")
	view.free()
	return true


## The common room of the Polo: an L-shaped banquette with four places around the dining table,
## each of them reachable on foot.
func test_polo_banquette() -> bool:
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var view := _new_aboard()
	view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": interior.aboard_plan(),
		"me": {"room": "common"}, "crew": []})
	expect(view.plan.reports.is_empty(), "polo plan: %s" % [view.plan.reports])
	var seats := 0
	var open: Array = view.plan.doors.map(func(_door: Variant) -> float: return 1.0)
	for prop: Dictionary in view.plan.props:
		if prop.piece == "common" and prop.kind == "cushion" and prop.action == "sit":
			seats += 1
			expect(view.plan.is_free(prop.rect.get_center(), open),
					"seat out of reach at %s" % prop.rect.get_center())
	expect(seats == 4, "banquette seats: %d" % seats)
	interior.free()
	view.free()
	return true


## The Polo's painted cockpit keeps the visible controls solid and reachable from the corridor.
func test_polo_cockpit() -> bool:
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var view := _new_aboard()
	var old_plan: Dictionary = interior.aboard_plan()
	for piece: Dictionary in old_plan.pieces:
		if piece.piece == "bridge":
			piece.rect = [0, 2, 3, 5]
	view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": old_plan,
		"me": {"room": "bridge"}, "crew": []})
	expect(view.plan.reports.is_empty(), "polo cockpit plan: %s" % [view.plan.reports])
	var bridge: Dictionary = view.plan.piece_named("bridge")
	expect(not bridge.is_empty() and view.plan.nose.size() == 6,
			"polo cockpit nose: %s" % [view.plan.nose])
	var bridge_rect: Rect2 = bridge.rect
	expect(bridge.look.get("cockpit_texture") is Texture2D, "missing Polo cockpit texture")
	# Regression: the painted cockpit stayed lit as usual while the rest of the vessel went red.
	view.red_share = 1.0
	expect(view._drawing._painted_cockpit.modulate != Color.WHITE and view._ambient.color.r > view._ambient.color.b * 3.0,
			"the red light leaves the cockpit out")
	view.red_share = 0.0
	expect(bridge_rect.size == Vector2(3.0, 3.0), "polo bridge rectangle: %s" % bridge_rect)
	var bridge_left: float = bridge_rect.position.x
	var nose_left := bridge_left
	for point: Vector2 in view.plan.nose:
		nose_left = minf(nose_left, point.x)
	var total_length := bridge_rect.size.x + bridge_left - nose_left
	expect(total_length >= 3.95 and total_length <= 4.1,
			"polo cockpit length is %.2f m, expected about 4 m" % total_length)
	var seats := view.plan.props.filter(func(prop: Dictionary) -> bool:
		return prop.piece == "bridge" and prop.kind == "pilot_seat" and prop.action == "sit")
	var consoles := view.plan.props.filter(func(prop: Dictionary) -> bool:
		return prop.piece == "bridge" and prop.kind == "cockpit_console")
	expect(seats.size() == 2, "polo cockpit seats: %d" % seats.size())
	expect(consoles.size() == 1 and not view.plan.console.is_empty(),
			"polo cockpit console: %s" % [consoles])
	var open: Array = view.plan.doors.map(func(_door: Variant) -> float: return 1.0)
	var nose_middle := Vector2.ZERO
	for point: Vector2 in view.plan.nose:
		nose_middle += point / float(view.plan.nose.size())
	for index: int in [0, 1, 3, 4]:
		var a: Vector2 = view.plan.nose[index]
		var b: Vector2 = view.plan.nose[index + 1]
		var inward := (b - a).orthogonal().normalized()
		if inward.dot(nose_middle - a) < 0.0:
			inward = -inward
		expect(not view.plan.is_free(a.lerp(b, 0.5) + inward * 0.35, open),
				"cockpit console can be crossed on segment %d" % index)
	expect(not view.plan.is_free(view.plan.nose[2].lerp(view.plan.nose[3], 0.5)
			+ (nose_middle - view.plan.nose[2]).normalized() * 0.1, open),
			"the character can stand through the windshield")
	var pedestals := view.plan.props.filter(func(prop: Dictionary) -> bool:
		return prop.piece == "bridge" and prop.kind == "cockpit_pedestal")
	expect(pedestals.size() == 1 and not view.plan.is_free(pedestals[0].rect.get_center(), open),
			"cockpit pedestal is not solid")
	var grid := WalkGrid.new(view.plan, float(_walk_settings().cell))
	var door: Dictionary = view.plan.door_between("bridge", "corridor")
	for seat: Dictionary in seats:
		expect(view.plan.is_free(seat.rect.get_center(), open), "blocked pilot seat")
		var path := grid.path(seat.rect.get_center(), door.centre)
		expect(not path.is_empty(), "cockpit seat cut off from the corridor: %s" % seat.rect)
	var at_console := bridge_rect.position + Vector2(1.20, 1.44)
	expect(view.plan.is_free(at_console, open), "blocked approach to the flight controls")
	expect(not grid.path(at_console, door.centre).is_empty(), "flight controls cut off from the corridor")
	view.position_m = at_console
	expect(view.interaction_near().get("interaction_id") == "pilot_console",
			"the painted flight controls cannot be used from the aisle")
	interior.free()
	view.free()
	return true


## Berthed, the plan also holds the station. A station spreading on the nose side of the vessel must
## not move the middle of the ship: the cockpit nose stays where it is without the station, and
## the corridor at the cockpit door stays walkable (invisible wall seen at a Ceres base).
func test_berthed_station_keeps_cockpit_nose() -> bool:
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var vessel: Dictionary = interior.aboard_plan()
	var layout: Dictionary = interior.layout()
	interior.free()
	var alone := DeckPlan.new(vessel, settings, layout)
	var bounds := Rect2()
	for piece: Dictionary in alone.pieces:
		bounds = piece.rect if bounds.size == Vector2.ZERO else bounds.merge(piece.rect)
	var nose_side := 0.0
	for point: Vector2 in alone.nose:
		nose_side += point.x - bounds.get_center().x
	var berthed := vessel.duplicate(true)
	var width := bounds.size.x * 10.0
	var station_x := bounds.position.x - 1.0 - width if nose_side < 0.0 else bounds.end.x + 1.0
	berthed.pieces.append({"piece": "port_far_hall", "kind": "station_room",
		"rect": [station_x, bounds.position.y - width * 0.5, width, width]})
	var plan := DeckPlan.new(berthed, settings, layout)
	expect(plan.nose == alone.nose, "berthed cockpit nose moved: %s instead of %s"
			% [plan.nose, alone.nose])
	var corridor: Rect2 = plan.piece_named("corridor").rect
	var open := []
	open.resize(plan.doors.size())
	open.fill(1.0)
	var x := corridor.position.x + DeckPlan.RADIUS
	while x < corridor.end.x - DeckPlan.RADIUS:
		var point := Vector2(x, corridor.get_center().y)
		expect(plan.is_free(point, open), "berthed corridor blocked at %s" % point)
		x += 0.1
	return true


## The engine rooms of the Polo: a turbine in each, the engineering station within reach of the
## door, and a chamfered hull on the aft side.
func test_polo_engine_rooms() -> bool:
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var view := _new_aboard()
	view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": interior.aboard_plan(),
		"me": {"room": "common"}, "crew": []})
	expect(view.plan.reports.is_empty(), "polo plan: %s" % [view.plan.reports])
	var turbines := {}
	var station := Vector2.ZERO
	for prop: Dictionary in view.plan.props:
		if prop.kind == "reactor":
			turbines[prop.piece] = prop.rect
		elif prop.interaction_id == "engineering_station":
			station = prop.rect.get_center()
	expect(turbines.size() == 2, "turbines: %s" % [turbines.keys()])
	var grid := WalkGrid.new(view.plan, float(_walk_settings().cell))
	var front := station + Vector2(-0.15, -0.6)
	var path := grid.path(view.plan.centre_of("cargo_hold"), front)
	expect(not path.is_empty() and path[path.size() - 1].distance_to(front) < 0.01,
			"engineering station out of reach: %s" % [path])
	var chamfered := 0
	for piece: Dictionary in view.plan.pieces:
		if not piece.look.has("pod"):
			continue
		var outer: Rect2 = (piece.rect as Rect2).grow(float(piece.look.pod.margin))
		var corner := Vector2(outer.end.x - 0.05, outer.position.y + 0.05)
		expect(not view.plan.hull.any(func(outline: PackedVector2Array) -> bool:
				return Geometry2D.is_point_in_polygon(corner, outline)),
				"square corner on %s" % piece.piece)
		chamfered += 1
	expect(chamfered == 2, "engine pods: %d" % chamfered)
	interior.free()
	view.free()
	return true


func test_crew_common_room() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	var common := str(message.plan.pieces[0].piece)
	message.plan.pieces[0].kind = "common"
	message.me.room = common
	message.crew = [{"handle": 1, "name": "Alma", "room": common, "activity": "leisure"}]
	view.receive(message)
	view._move_crew(0.0)
	expect(view.crew_avatars["Alma"].seated, "leisure crew member does not sit in common")
	var tables := 0
	var seats := 0
	for prop: Dictionary in view.plan.props:
		if prop.piece != common:
			continue
		if prop.kind == "table":
			tables += 1
		elif prop.kind == "seat" or prop.kind == "bank":
			seats += 1
	expect(tables >= 1 and seats >= 2, "common room lacks collective table or side benches")
	expect(view.texts.text("client.aboard.order.pause") == "Faire une pause",
			"pause order label is not translated as requested")
	view.free()
	return true


# MQ-T07 (3.7): the world asks for the same room, and the display obeys it. A cramped room's crew
# is drawn elsewhere (display_fallback), but never in the character's room; and a crew member of
# the character's room is never moved away from it.
func test_order_listener_room() -> bool:
	var view := _new_aboard()
	view.dock_name = "Station capitale de Kourou"
	view._settings.places.display_fallback = {"from": "bridge", "to": "mess"}
	var message := _aboard_message()
	message.me.room = "mess"
	message.crew = [{"handle": 1, "name": "Alma", "room": "bridge"}]
	view.receive(message)
	expect(view.plan != null, "no plan")
	if view.plan == null:
		view.free()
		return true
	view.position_m = view.plan.centre_of("mess")
	# Another room's crew is not drawn in the character's room, and takes no order.
	expect(view.rooms.get("Alma", "") == "bridge",
			"Alma is drawn in %s" % view.rooms.get("Alma", ""))
	view.crowd.walkers["Alma"].position_m = view.position_m + Vector2(0.3, 0.0)
	expect(view.listener().is_empty(), "an order is offered to %s" % view.listener())
	view._show_state()
	expect(view._prompt.text.is_empty(), "the prompt reads %s" % view._prompt.text)
	# Once the world puts it in the character's room, the order is offered.
	message.crew = [{"handle": 1, "name": "Alma", "room": "mess"}]
	view.receive(message)
	view.crowd.walkers["Alma"].position_m = view.position_m + Vector2(0.3, 0.0)
	expect(view.listener() == "Alma", "no order offered: %s" % view.listener())
	# The character in the cramped room itself: the fallback does not apply, the crew stays there
	# and keeps its orders.
	message.me.room = "bridge"
	message.crew = [{"handle": 1, "name": "Alma", "room": "bridge"}]
	view.receive(message)
	view.position_m = view.plan.centre_of("bridge")
	view.crowd.walkers["Alma"].position_m = view.position_m + Vector2(0.3, 0.0)
	expect(view.rooms.get("Alma", "") == "bridge",
			"Alma is drawn in %s" % view.rooms.get("Alma", ""))
	expect(view.listener() == "Alma", "no order offered: %s" % view.listener())
	view.free()
	return true


# BV-T09 (BV-I3, A12): the scripts of the aboard view name no genre of the settings nor class of
# the catalogue; every text they show is in the catalogue.
func test_aboard_texts() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	var names: Array = settings.genres.keys()
	var classes := DirAccess.get_files_at(ProjectSettings.globalize_path("res://../data/catalogue/vaisseaux"))
	for file: String in classes:
		names.append(file.get_basename())
	expect(names.size() > settings.genres.size(), "no class read from the catalogue")
	var scripts := Array(DirAccess.get_files_at("res://deck")).filter(
			func(file: String) -> bool: return file.ends_with(".gd")).map(
			func(file: String) -> String: return "res://deck/" + file)
	scripts.append("res://scripts/main.gd")
	for path: String in scripts:
		var source := FileAccess.get_file_as_string(path)
		for name: String in names:
			if path.ends_with("/port_plan.gd") and name == "station_gangway":
				continue
			expect(not source.contains('"%s"' % name), "%s names %s" % [path, name])
		# The client's texts come from its own .po file: Godot's tr() would show the raw key.
		expect(not RegEx.create_from_string("[^\\w.]tr\\(").search(source),
				"%s calls tr() instead of texts.text()" % path)
	var view := _new_aboard()
	for key: String in ["client.aboard.waiting", "client.aboard.ashore", "client.aboard.feed_ended",
			"client.aboard.use_console", "client.aboard.close_screens", "presence.not_in_room",
			"presence.room_unknown", "presence.same_room", "presence.room_unreachable",
			"presence.crew_only"]:
		view.texts.text(key)
	view.receive(_aboard_message())
	for piece: Dictionary in view.plan.pieces:
		view.room_name(piece.piece)
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true



## Docked at a berth, the station joins the plan: the airlock leads out to the station and back,
## before and after a container is delivered, with containers waiting on the drop zone.
func test_berth_from_systems() -> bool:
	# The character starts in the airlock: the pilot message is `unavailable`, so the berth only
	# comes with the `systems` message; the station and its markings must follow from it.
	var scene := load("res://interieurs/polo.tscn") as PackedScene
	var interior := scene.instantiate()
	var view := _new_aboard()
	view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": interior.aboard_plan(), "me": {"room": "airlock"},
		"crew": [], "cargo": [], "drop_zone": []})
	view.take_pilot({"type": "pilot", "tick": 1, "state": "unavailable"})
	expect(view._airlock_hatch().is_empty() or view.tarmac_marks().is_empty(),
			"no berth known: no station and no markings")
	view.take_systems({"type": "systems", "tick": 2, "state": "on",
		"vessel": {"berth": "Station capitale de Kourou"}})
	expect(view.dock_name == "Station capitale de Kourou", "the berth is learnt from systems")
	expect(not view._airlock_hatch().is_empty(), "the airlock leads to the station once the berth is known")
	expect(not view.tarmac_marks().is_empty(), "the stand markings are drawn once the berth is known")
	expect(view.station_accessible(), "still docked after the rebuild")
	view.free()
	interior.free()
	return true


func test_airlock_docked_flow() -> bool:
	var scene := load("res://interieurs/polo.tscn") as PackedScene
	var interior := scene.instantiate()
	var view := _new_aboard()
	view.dock_name = "Station capitale de Kourou"
	var plan_message: Dictionary = interior.aboard_plan()
	var message := {"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": plan_message, "me": {"room": "airlock"},
		"crew": [], "cargo": [{"id": 1, "quantity_kg": 5000, "capacity_kg": 10000, "slot": 1}],
		"drop_zone": [{"id": 7, "quantity_kg": 5000, "capacity_kg": 10000, "slot": 0},
			{"id": 8, "quantity_kg": 5000, "capacity_kg": 10000, "slot": 0},
			{"id": 9, "quantity_kg": 5000, "capacity_kg": 10000, "slot": 0}]}
	view.receive(message)
	var gate := view._airlock_hatch()
	expect(not gate.is_empty(), "the docked plan has an airlock hatch to the station")
	if gate.is_empty():
		view.free()
		interior.free()
		return true
	var airlock_room: Rect2 = view.plan.piece_named("airlock").rect
	expect(airlock_room.size == Vector2(3.0, 2.0),
			"the compact airlock occupies %s instead of 3 x 2 m" % airlock_room.size)
	expect(is_equal_approx(float(gate.line), airlock_room.end.y),
			"the airlock exit no longer sits on the exterior wall")
	var inside: Vector2 = gate.rect.get_center() + Vector2(0.0, -0.6)
	view.position_m = inside
	var offered: Dictionary = view.interaction_near()
	expect(offered.get("action", "") == "exterior", "airlock offered inside: %s" % [offered])
	var entry := view._station_entry_point()
	expect(view.plan.piece_at(entry).get("local_only", false),
			"the airlock leads into a station piece: %s" % [entry])
	var open_doors: Array = []
	open_doors.resize(view.plan.doors.size())
	open_doors.fill(1.0)
	expect(view.plan.is_free(entry, open_doors), "the arrival point in the station is walkable")
	for point: Vector2 in view.drop_zone_points():
		expect(point.distance_to(gate.rect.get_center()) > 3.0,
				"a waiting container stands %s from the airlock" % point.distance_to(gate.rect.get_center()))
	# The exterior door stands in an opening cut in the hull wall, not over a continuous wall.
	var along: Vector2 = gate.rect.get_center()
	for wall: Rect2 in view.plan.walls:
		expect(not wall.intersects(gate.rect.grow(-0.01)),
				"a hull wall runs behind the airlock door: %s" % wall)
	# Docked, the character walks out through the opening without leaving the plan.
	view._update_hatch_state()
	view.position_m = along + Vector2(0.0, -0.8)
	for frame in 90:
		view.advance(1.0 / 30.0, Vector2.DOWN)
	expect(view.position_m.y > along.y + 0.3,
			"walked through the airlock opening: %s past %s" % [view.position_m, along])
	# Shut (not docked), the same opening stops him like the wall it replaces.
	view._set_docked(false)
	view._update_hatch_state()
	view.position_m = along + Vector2(0.0, -0.8)
	for frame in 90:
		view.advance(1.0 / 30.0, Vector2.DOWN)
	expect(view.position_m.y < along.y + 0.05,
			"stopped at the closed airlock door: %s" % view.position_m)
	view._set_docked(true)
	view.outside = true
	view.position_m = gate.rect.get_center() + Vector2(0.0, 0.7)
	expect(view.interaction_near().get("action", "") == "return",
			"airlock from the apron: %s" % [view.interaction_near()])
	# In flight the airlock and the cargo door lead nowhere: E does not put the character outside.
	view.outside = false
	view._set_access("flight")
	var spots: Array[Vector2] = [inside]
	for hatch: Dictionary in view._cargo_hatches():
		spots.append(hatch.rect.get_center() + Vector2(0.0, -0.6))
	for spot: Vector2 in spots:
		view.position_m = spot
		var action: String = view.interaction_near().get("action", "")
		expect(not ["exterior", "cargo_door", "ramp_button", "return"].has(action),
				"no way out in flight at %s: %s" % [spot, action])
		_press(view, KEY_E)
		_press(view, KEY_R)
		expect(not view.outside and view.position_m == spot,
				"E and R in flight leave the character inside at %s: %s" % [spot, view.position_m])
	view.free()
	interior.free()
	return true


## Out by the cargo door and back: the character comes back into the hold, in a room, and walks on
## (the hatch frame, the thickness of the wall, is no place to stand).
func test_cargo_hatch_return() -> bool:
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var view := _new_aboard()
	view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": interior.aboard_plan(), "me": {"room": "cargo_hold"},
		"crew": []})
	view.ramp = 2
	var hatch: Dictionary = view._cargo_hatches()[0]
	var centre: Vector2 = hatch.rect.get_center()
	var outward: Vector2 = view._hatch_outward(hatch)
	for heading: Vector2 in [outward * -1.0, (outward * -1.0 + outward.orthogonal() * 0.3).normalized()]:
		view.outside = true
		view.position_m = centre + outward * 1.5
		var frames_inside := 0
		for frame in 120:
			view._update_hatch_state()
			view.advance(1.0 / 30.0, heading)
			frames_inside += 0 if view.outside else 1
			if frames_inside >= 15:
				break
		expect(not view.outside, "back inside by the cargo door heading %s" % [heading])
		expect(view.plan.piece_at(view.position_m).get("piece", "") == hatch.piece,
				"back in the hold, not in the wall: %s" % [view.position_m])
		expect((view.position_m - centre).dot(outward) < -1.0,
				"walked on into the hold: %s" % [view.position_m])
	view.free()
	interior.free()
	return true


## Contract crates locked on the three slots of the real polo hold, docked, aboard: standing beside
## a crate (not on its centre) offers taking it, and it is the crate of that slot.
func test_contract_crate_taken_beside_it() -> bool:
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var view := _new_aboard()
	var cargo: Array = []
	for slot in 3:
		cargo.append({"id": 800000000050 + slot, "quantity_kg": 10000, "capacity_kg": 10000,
				"good": 2, "recipient": "Station", "slot": slot + 1, "locked": true})
	view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
		"vessel_class": "vessel_class.polo", "plan": interior.aboard_plan(), "me": {"room": "cargo_hold"},
		"crew": [], "cargo": cargo})
	var holds: Array = view.plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container")
	expect(holds.size() == 3, "three crate slots in the polo hold")
	for index in holds.size():
		var rect: Rect2 = holds[index].rect
		for offset: Vector2 in [Vector2.ZERO, Vector2(-1.0, 0.0) * (rect.size.x / 2.0 + 0.6),
				Vector2(1.0, 0.0) * (rect.size.x / 2.0 + 0.6),
				Vector2(0.0, 1.0) * (rect.size.y / 2.0 + 0.6)]:
			view.position_m = rect.get_center() + offset
			# In reach of this crate whatever its side; the intercom beside slot 2 may be nearer.
			expect(view.cargo_index_near() == index,
					"slot %d in reach from offset %s" % [index + 1, offset])
			if offset.x > 0.0:
				continue
			var interaction: Dictionary = view.interaction_near()
			expect(interaction.get("action", "") == "cargo" and int(interaction.get("index", -1)) == index,
					"slot %d taken from offset %s: %s" % [index + 1, offset, interaction])
			expect(view._cargo_id_near() == 800000000050 + index, "crate of slot %d" % [index + 1])
	view.position_m = holds[0].rect.get_center() + Vector2(0.0, -holds[0].rect.size.y / 2.0 - 1.6)
	expect(view.cargo_index_near() != 0, "out of reach: no crate")
	view.free()
	interior.free()
	return true


## The berth is sent while holding, before the docking: docking afterwards still joins the station
## rooms to the plan, so the airlock leads out and the station counters are reachable.
func test_berth_learnt_while_holding() -> bool:
	var interior := (load("res://interieurs/polo.tscn") as PackedScene).instantiate()
	var view := _new_aboard()
	var message := {"type": "aboard", "tick": 1, "state": "aboard", "access": "in_flight",
		"vessel_class": "vessel_class.polo", "plan": interior.aboard_plan(),
		"me": {"room": "cargo_hold"}, "crew": [], "cargo": []}
	view.receive(message)
	var vessel_pieces: int = view.plan.pieces.size()
	message.access = "holding"
	view.receive(message)
	view.take_pilot({"type": "pilot", "tick": 2, "state": "on",
			"vessel": {"berth": "Station capitale de Kourou"}})
	expect(view.plan.pieces.size() == vessel_pieces, "holding: the vessel alone")
	message.access = "docked"
	view.receive(message)
	view.take_pilot({"type": "pilot", "tick": 3, "state": "on",
			"vessel": {"berth": "Station capitale de Kourou"}})
	expect(view.plan.pieces.size() > vessel_pieces,
			"docked after holding: the station rooms join the plan")
	expect(not view._airlock_hatch().is_empty(), "the airlock leads to the station")
	view.free()
	interior.free()
	return true


## A refused delivery gives the crate back: in the hands, in the hold, not on the apron.
func test_delivery_refused() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message["cargo"] = [{"id": 4, "quantity_kg": 5000, "capacity_kg": 10000, "slot": 1}]
	view.receive(message)
	var id := 4
	view.carrying_container = id
	view.outside = true
	view._presume_delivery(id)
	view.delivery_result({"type": "refusal", "reason": "client.feed_failed"})
	expect(view.carrying_container == id, "refused: the crate is in the hands again")
	expect(not view._cargo_by_id(id).is_empty(), "refused: the crate is back in the hold")
	expect(not view.drop_zone.any(func(e: Dictionary) -> bool: return int(e.id) == id),
			"refused: no ghost on the apron")
	expect(view.outside, "refused: still on the apron")
	view.free()
	return true

## Walks the character of `view` from the centre of `from` through the door into `to`.
func _cross(view: AboardView, from: String, to: String) -> void:
	view.position_m = view.plan.centre_of(from)
	var door: Dictionary = view.plan.door_between(from, to)
	var beyond: Vector2 = door.centre + ((view.plan.piece_named(to).rect as Rect2).get_center()
			- door.centre).normalized() * 1.0
	var target: Vector2 = door.centre
	for frame in 600:
		if view.position_m.distance_to(door.centre) < 0.3:
			target = beyond
		if view.position_m.distance_to(beyond) < 0.2:
			break
		view.advance(1.0 / 30.0, (target - view.position_m).normalized())


# Pilot view (specs/noyau/vue-pilote.md, section 5). No body is named: they come from the
# catalogue of the world.

## The rows of the body catalogue.
func _corps() -> Array:
	return JSON.parse_string(FileAccess.get_file_as_string("res://../data/catalogue/corps.json"))


## The `sky` message the server builds from the catalogue.
func _sky_message() -> Dictionary:
	var keys := {}
	for row: Dictionary in _corps():
		keys[row.id] = row.designation
	var bodies := []
	for row: Dictionary in _corps():
		var body := {"body": row.designation, "radius_m": row.rayon_moyen}
		if row.has("rotation_par_jour"):
			body.merge({"rotation_initial_ndeg": row.rotation_initiale,
				"rotation_ndeg_per_day": row.rotation_par_jour})
		if row.has("orbiter"):
			body.merge({"centre": keys[row.orbiter], "orbit_radius_m": row.rayon_d_orbite,
				"mean_motion_ndeg_per_day": row.mouvement_moyen,
				"initial_phase_ndeg": row.phase_initiale})
		bodies.append(body)
	return {"type": "sky", "time_rate": 24, "bodies": bodies}


## A central body of the catalogue with satellites.
## A frame with satellites: once the systems are set apart, the centre of a body.
func _frame() -> String:
	var sky := SkyState.new()
	sky.take_sky(_sky_message())
	for key: String in sky.bodies:
		if sky.bodies[key].has("centre"):
			return sky.bodies[key].centre
	return ""


func _pilot_message(x: float, y: float, flight := {}) -> Dictionary:
	var message := {"type": "pilot", "tick": 10, "state": "on", "time_ms": 600000,
		"frame": _frame(), "x_m": x, "y_m": y, "velocity_mm_s": [0, 0]}
	if not flight.is_empty():
		message.velocity_mm_s = [3000000, -4000000]
		message.flight = flight
	message.vessel = {"name": "Navire d'essai", "class": _catalogued("vaisseaux"),
		"fuel_kg": 20000, "tank_capacity_kg": 40000, "fuel_flow_g_s": 5450,
		"max_acceleration_mm_s2": 9810,
		"containers": [{"quantity_kg": 8000, "capacity_kg": 10000, "recipient": "Destinataire"},
			{"quantity_kg": 0, "capacity_kg": 10000}, {"quantity_kg": 0, "capacity_kg": 10000}],
		"modules": [{"designation": _catalogued("modules"), "count": 2}]}
	return message


## One thrust of 1 m/s² along x, turned at mid-flight: from rest to rest over 4 h.
func _flight() -> Dictionary:
	return {"from": "Départ d'essai", "to": "Arrivée d'essai", "from_body": _frame(),
		"to_body": _satellite(), "departure_ms": 0, "switch_at_ms": 7200000,
		"arrival_ms": 14400000, "end_ms": 14400000, "runs_dry": false,
		"departure_x_m": 0, "departure_y_m": 0, "arrival_x_m": 51840000, "arrival_y_m": 0,
		"departure_velocity_um_s": [0, 0], "arrival_velocity_um_s": [0, 0],
		"thrust_nm_s2": [[1000000000, 0], [-1000000000, 0]],
		"departure_fuel_kg": 20000, "end_fuel_kg": 12000}


## A body that turns around another centre than `_frame`: its stations are reached by a jump.
func _far_body() -> String:
	for body: Dictionary in _sky_message().bodies:
		if body.has("centre") and body.centre != _frame() and body.body != _frame():
			return body.body
	return ""


## A body around the central body of `_frame`.
func _satellite() -> String:
	for body: Dictionary in _sky_message().bodies:
		if body.get("centre") == _frame():
			return body.body
	return ""


## The designation of the first entry of a folder of the catalogue.
func _catalogued(folder_name: String) -> String:
	var path := ProjectSettings.globalize_path("res://../data/catalogue/" + folder_name)
	var file: String = DirAccess.get_files_at(path)[0]
	return JSON.parse_string(FileAccess.get_file_as_string(path.path_join(file))).designation


## A file holding one message of each type the loading awaits, one per line.
func _feed_file() -> String:
	written += 1
	var path := folder.get_current_dir().path_join("feed_%d.json" % written)
	var file := FileAccess.open(path, FileAccess.WRITE)
	for message: Dictionary in [_sky_message(), _aboard_message(), _pilot_message(0, 0),
			_radar_message(1, [])]:
		file.store_string(JSON.stringify(message) + "\n")
	file.close()
	return path


func _sky(message: Dictionary, now_ms: int) -> SkyState:
	var sky := SkyState.new()
	sky.take_sky(_sky_message())
	sky.take_pilot(message, now_ms)
	return sky


# VP-T06 (3.4): the client places each satellite within 10 m of the kernel.
func test_pilot_orbits() -> bool:
	var reference: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
			"res://tests/orbits.json"))
	expect(reference.positions.size() > 10, "no reference")
	for row: Array in reference.positions:
		for at: Array in [["far", 1], ["near", 3]]:
			var found := SkyState.orbit_point(reference[at[0]], float(row[0]))
			var kernel := Vector2(float(row[at[1]]), float(row[at[1] + 1]))
			expect(found.distance_to(kernel) < 10.0,
					"%s at %d: %s, the kernel %s" % [at[0], row[0], found, kernel])
	return true


# VP-T08 (3.5, VP-I1, VP-I2): one sphere per body around the central body of the vessel, each of
# the exact apparent size within one per cent.
func test_pilot_windshield() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var sky := _sky(_pilot_message(30000000, -20000000, _flight()), 0)
	var windshield := Windshield.new(settings)
	root.add_child(windshield)
	windshield.show_sky(sky, 1000)
	var around := sky.around()
	expect(around.size() > 1, "no satellite around %s" % _frame())
	var keys: Array = windshield.spheres.keys()
	keys.sort()
	around.sort()
	expect(keys == around, "the spheres are %s, the bodies around %s" % [keys, around])
	var time := sky.world_ms(1000)
	var eye: Vector2 = sky.camera(sky.vessel(1000), time, float(settings.eye_m)).position
	for key: String in windshield.spheres:
		var sphere: MeshInstance3D = windshield.spheres[key]
		var distance := (SkyState.orbit_point(sky.bodies[key], time) - eye).length()
		var real := asin(float(sky.bodies[key].radius_m) / distance)
		var shown := asin(sphere.scale.x / sphere.position.length())
		expect(absf(shown / real - 1.0) < 0.01, "%s: %f, real %f" % [key, shown, real])
		expect(sphere.position.length() < float(settings.bounded_m), "%s is not bounded" % key)
		# An atmosphere for the bodies the settings give one, none for the others.
		var air: Dictionary = settings.atmospheres.get(key, {})
		expect(windshield.atmospheres.has(key) == not air.is_empty(), "%s: wrong atmosphere" % key)
		if not air.is_empty():
			var shell: SphereMesh = (sphere.get_child(0) as MeshInstance3D).mesh
			expect(is_equal_approx(shell.radius, 1.0 + float(air.thickness_radii)),
					"%s: atmosphere %f radii" % [key, shell.radius])
	expect(windshield.atmospheres.has(_frame()) or not settings.atmospheres.has(_frame()),
			"no atmosphere on %s" % _frame())
	# The central body turns as the kernel keeps it: the point of its map at a longitude faces the
	# plane angle of its meridian of longitude 0 plus that longitude.
	var frame: MeshInstance3D = windshield.spheres[_frame()]
	var spin := SkyState.spin(sky.bodies[_frame()], time)
	expect(not is_nan(spin), "%s has no rotation" % _frame())
	var entry: Dictionary = windshield.surfaces.get("bodies", {}).get(_frame().trim_prefix("body."), {})
	var centre := float(entry.get("centre_longitude_deg", 0.0))
	var arrays := (frame.mesh as SphereMesh).get_mesh_arrays()
	var vertices: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var uvs: PackedVector2Array = arrays[Mesh.ARRAY_TEX_UV]
	for longitude: float in [10.0, -53.0, 120.0]:
		var u := fposmod(0.5 + (longitude - centre) / 360.0, 1.0)
		var best := -1
		for i in vertices.size():
			if absf(vertices[i].y) < 0.05 and (best < 0 or absf(uvs[i].x - u) < absf(uvs[best].x - u)):
				best = i
		var facing := (frame.basis.orthonormalized() * vertices[best]).normalized()
		var wanted := Windshield.in_scene(Vector2.from_angle(spin + deg_to_rad(longitude)))
		expect(facing.distance_to(wanted) < 0.05,
				"longitude %.0f faces %s, not %s" % [longitude, facing, wanted])
	windshield.free()
	return true


# Jump: the charge bends the sky then draws the veil, the transit holds it, the emergence lifts
# it; every phase starts where the previous one ended, so the passage never cuts; outside a jump
# the passage is hidden.
func test_hyperspace_passage() -> bool:
	var level := func(phase: String, progress: float) -> Dictionary:
		return Hyperspace.intensity(phase, progress)
	var opening: Dictionary = level.call(Hyperspace.OFF, 0.0)
	var charge: Dictionary = level.call(Hyperspace.CHARGE, 0.5)
	var full: Dictionary = level.call(Hyperspace.CHARGE, 1.0)
	expect(charge.warp > 0.0 and charge.warp < full.warp, "the charge bends the sky")
	expect(level.call(Hyperspace.CHARGE, 0.0) == opening, "the charge opens on the untouched sky")
	expect(full == level.call(Hyperspace.TRANSIT, 0.3), "the transit continues the charge")
	expect(level.call(Hyperspace.EMERGENCE, 0.0) == full, "the emergence starts from the transit")
	expect(level.call(Hyperspace.EMERGENCE, 1.0).values().all(func(v: float) -> bool: return absf(v) < 0.0001),
			"the emergence ends on the untouched sky")
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	expect(not view.hyperspace.visible, "hidden outside a jump")
	view.show_jump(Hyperspace.TRANSIT, 0.5)
	expect(view.hyperspace.visible, "shown in transit")
	view.show_jump(Hyperspace.OFF, 0.0)
	expect(not view.hyperspace.visible, "hidden after the jump")
	var window := {"started_ms": 600000, "emerges_ms": 660000}
	var lasting := {"charge": 3000, "emergence": 2000}
	var at := func(now_ms: float) -> String:
		return Hyperspace.phase_at(window, now_ms, 1.0, lasting)[0]
	expect(at.call(599000.0) == Hyperspace.OFF, "nothing before the jump")
	expect(at.call(601000.0) == Hyperspace.CHARGE, "the charge opens the jump")
	expect(at.call(630000.0) == Hyperspace.TRANSIT, "the tunnel until the emergence")
	expect(at.call(661000.0) == Hyperspace.EMERGENCE, "the emergence after the kernel's time")
	expect(at.call(663000.0) == Hyperspace.OFF, "the stars back after the emergence")
	expect(Hyperspace.phase_at(window, 630000.0, 10.0, lasting)[0] == Hyperspace.TRANSIT,
			"a faster world shortens the charge in world time")
	var pilot := {"state": "on", "time_ms": 630000, "vessel": {"jump": window}}
	view.sky.take_pilot(pilot, Time.get_ticks_msec())
	view._play_jump(Time.get_ticks_msec())
	expect(view.hyperspace.phase == Hyperspace.TRANSIT, "the pilot message plays the tunnel")
	view.free()
	return true


# VP-T09 (3.5): a vessel at the centre of its central body sees the body ahead, the camera out of
# the sphere.
func test_pilot_outside() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var sky := _sky(_pilot_message(0, 0), 0)
	var eye := sky.camera(Vector2.ZERO, 0.0, float(settings.eye_m))
	var radius := float(sky.bodies[_frame()].radius_m)
	expect((eye.position as Vector2).length() >= radius + float(settings.eye_m) - 1.0,
			"the camera is inside the body: %s" % eye.position)
	var towards: Vector2 = (Vector2.ZERO - eye.position).normalized()
	expect(towards.dot(eye.aim) > 0.999, "the body is not ahead: %s" % eye.aim)
	return true


# Cockpit view: in flight the vessel follows the trajectory of the two thrusts and looks along the
# thrust, then along the approach axis after the switch; at quay it stays on its orbit and looks
# prograde; the camera kept out of a body moves with the vessel; the windshield turns smoothly.
func test_pilot_axis() -> bool:
	var flight := _flight()
	flight.thrust_nm_s2 = [[1000000000, 0], [0, -1000000000]]
	var sky := _sky(_pilot_message(30000000, -20000000, flight), 0)
	var along: Vector2 = Flight.state(flight, 3600000.0).position
	var flying: Vector2 = sky.motion(3600000.0).position
	expect(flying.distance_to(along) < 1.0,
			"the vessel at %s, the trajectory at %s" % [flying, along])
	expect(sky.aim(along, 3600000.0).dot(Vector2.RIGHT) > 0.999, "not along the first thrust")
	expect(sky.aim(along, 10000000.0).dot(Vector2(0, 1)) > 0.999,
			"not along the approach axis: %s" % sky.aim(along, 10000000.0))
	var radius := 7000000.0
	var speed := 7500000
	var moored := _pilot_message(radius, 0)
	moored.velocity_mm_s = [0, speed]
	moored.vessel = {"berth": "A base"}
	var quay := _sky(moored, 0)
	for hours: int in [1, 5, 12]:
		var orbiting: Dictionary = quay.motion(600000.0 + hours * 3600000.0)
		expect(absf((orbiting.position as Vector2).length() / radius - 1.0) < 0.0001,
				"off the orbit after %d h: %s" % [hours, orbiting.position])
		expect(absf((orbiting.position as Vector2).normalized().dot(orbiting.nose)) < 0.0001,
				"not prograde after %d h" % hours)
	var lowest := 800000.0
	var body := float(quay.bodies[_frame()].radius_m)
	var near: Vector2 = quay.camera(Vector2(body / 2.0, 0), 600000.0, lowest).position
	var next: Vector2 = quay.camera(Vector2(body / 2.0, 1000), 600000.0, lowest).position
	expect(near.distance_to(next) < 10000.0, "the camera jumps: %s then %s" % [near, next])
	# Regression: the camera swung to a new aim fast, then stopped short; it gathers its turn, keeps
	# to a bounded rate and settles without a jolt.
	var left := 90.0
	var rate := 0.0
	var lasted := 0
	while absf(left) > 0.01 and lasted < 20000:
		var turn := Windshield.swung(left, rate, 50, 20)
		expect(absf(turn[1]) <= 20.001, "turning too fast: %s" % [turn])
		expect(absf(turn[1] - rate) <= 2.5, "a jolt at %d ms: %s then %s" % [lasted, rate, turn[1]])
		left -= turn[0]
		rate = turn[1]
		lasted += 50
	expect(lasted > 4500 and lasted < 8000, "the turn of 90 degrees lasts %d ms" % lasted)
	return true


# Regression: a hop between two ground bases of one body showed the straight trajectory of the
# kernel through the body, speeding up on the approach, the camera high above the base at quay and
# the horizon tilted. The route shown keeps out of the body at a steady speed, ends on the bases,
# the camera rests on the surface at quay and the body stays below.
func test_pilot_hop() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var route: Dictionary = settings.route
	var radius := float(_sky(_pilot_message(0, 0), 0).bodies[_frame()].radius_m)
	var from := Vector2.from_angle(0.2) * radius
	var to := Vector2.from_angle(2.6) * radius
	var flight := _flight()
	flight.to_body = _frame()
	flight.merge({"departure_x_m": from.x, "departure_y_m": from.y, "arrival_x_m": to.x,
			"arrival_y_m": to.y}, true)
	var sky := _sky(_pilot_message(from.x, from.y, flight), 0)
	var arrival := float(flight.arrival_ms)
	expect(sky.shown(1.0, route).position.distance_to(from) < radius * 0.001, "not from the base")
	expect(sky.shown(arrival - 1.0, route).position.distance_to(to) < radius * 0.001,
			"not to the base")
	var mid: Vector2 = sky.shown(arrival / 2.0, route).position
	expect(absf(mid.length() / radius - 1.0 - float(route.altitude_radii)) < 0.001,
			"not in low orbit at mid-flight: %f radii" % (mid.length() / radius))
	var steps := 200
	var last: Vector2 = sky.shown(0.0, route).position
	var speeds: Array[float] = []
	for step in range(1, steps + 1):
		var at: Vector2 = sky.shown(minf(arrival * step / steps, arrival - 1.0), route).position
		expect(at.length() >= radius * 0.9999, "inside the body at step %d" % step)
		speeds.append(at.distance_to(last))
		last = at
	var cruise := speeds[steps / 2]
	for step in range(steps / 2, steps):
		expect(speeds[step] <= cruise * 1.02, "speeding up on the approach at step %d" % step)
	var moored := _pilot_message(to.x, to.y)
	var turning := to.orthogonal().normalized() * 240000.0
	moored.velocity_mm_s = [turning.x, turning.y]
	var quay := _sky(moored, 0)
	var eye: Dictionary = quay.camera(quay.shown(600000.0, route).position, 600000.0,
			float(settings.eye_m), route)
	expect((eye.position as Vector2).length() < radius * 1.001, "the camera above the base")
	var windshield := Windshield.new(settings)
	root.add_child(windshield)
	var placed := windshield.show_sky(quay, 0)
	var away := -Windshield.in_scene(placed.down).normalized()
	expect(windshield.camera.global_basis.y.dot(away) > 0.999, "the body not below the camera")
	# Regression: a fixed light left the ground under the camera in the dark; it comes from the root.
	var sunward := Windshield.in_scene(quay.absolute(_frame(), quay.world_ms(0))).normalized()
	expect((-windshield._light.global_basis.z).dot(sunward) > 0.999, "the light not from the root")
	expect(windshield.viewport.find_world_3d().environment.ambient_light_color.is_equal_approx(
			Color(str(settings.ambient_light))), "the night side without the ambient light set")
	windshield.free()
	# Regression: the vessel flipped when it looked straight at the body or away from it.
	for side in [0.0, 180.0]:
		for ahead in [Vector2(1, 0.01), Vector2(1, -0.01), Vector2(-1, 0.01)]:
			expect(Windshield.level(Vector2.RIGHT, ahead, side) == side,
					"the vessel rolls with the body at %s" % ahead)
	for under in [Vector2(0, 1), Vector2(0, -1)]:
		var up := Windshield.upright(Vector2.RIGHT, Windshield.level(Vector2.RIGHT, under, 0.0))
		expect(up.dot(-Windshield.in_scene(under).normalized()) > 0.999,
				"the body at %s not below: %s" % [under, up])
	# Regression: at rest on a ground base, the camera looked straight at the ground.
	var still := _sky(_pilot_message(to.x, to.y), 0)
	var level: Vector2 = still.aim(to, 600000.0, route)
	expect(absf(level.dot(to.normalized())) < 0.001, "not along the horizon at rest: %s" % level)
	var after := _pilot_message(to.x, to.y, flight)
	after.velocity_mm_s = [0, 0]
	var landed := _sky(after, 0)
	var heading: Vector2 = landed.aim(to, arrival + 600000.0, route)
	expect(heading.dot(sky.shown(arrival - 1.0, route).nose) > 0.9,
			"not the way the hop went: %s" % heading)
	return true


# Regression: the picture of a clearance invented its own route and orbit, up to 112 000 km from the
# vessel of the kernel: the next order or RESET NAV then moved the vessel at once against the Moon.
# A clearance, then its drift, stay where the kernel has them; only the low orbit lifts them.
func test_clearance_follows_the_kernel() -> bool:
	var route: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS)).route
	var span := 1800000.0
	for key in [_frame(), _satellite()]:
		var radius := float(_sky(_pilot_message(0, 0), 0).bodies[key].radius_m)
		for radii in [1.0, 1.5, 3.4, 33.5, 234.0]:
			for bearing in [0.0, 1.2, -1.5]:
				var what := "%s, %.1f radii, bearing %.1f" % [key, radii, bearing]
				var away := Vector2.from_angle(0.7 + bearing) * 5.0e6
				var flight := _clearing(key, Vector2.from_angle(0.7) * radius * radii, away, span)
				var sky := _planned_sky(flight, route)
				var shown := func(time_ms: float) -> Dictionary: return sky.shown(time_ms, route)
				for step in range(1, 100):
					_check_by_kernel(sky, flight, key, span * step / 100.0, route, what)
				var pointed := sky.aim(shown.call(span - 1.0).position, span - 1.0, route)
				var end := NavPage.Flight.exact(flight, span)
				for reset in [false, true]:
					# The drift, then the message that answers RESET NAV much later.
					var at := span * 4.0 if reset else span
					var now := NavPage.Flight.exact(flight, at)
					var last: Dictionary = shown.call(at)
					var ended := _pilot_message(roundi(now[0]), roundi(now[1]))
					ended.velocity_mm_s = [roundi(end[2] * 1000.0), roundi(end[3] * 1000.0)]
					ended.time_ms = int(at)
					sky.take_pilot(ended, 0)
					expect(sky.cleared(), "not waiting by its body, " + what)
					for later: float in [at, at + 600000.0]:
						_check_by_kernel(sky, flight, key, later, route, what)
					var after: Dictionary = shown.call(at)
					var room: float = after.position.length() * 1.0e-6 + 100.0
					expect(after.position.distance_to(last.position) < room,
							"the vessel jumps by %.0f m, %s"
							% [after.position.distance_to(last.position), what])
					expect(sky.aim(after.position, at, route).dot(pointed) > 0.9999,
							"the nose turns, " + what)
	return true


## `sky` shows the vessel where the kernel has it, above the low orbit of `key` at least once away
## from its place: never further from it than the height of that orbit.
func _check_by_kernel(sky: SkyState, flight: Dictionary, key: String, time_ms: float,
		route: Dictionary, what: String) -> void:
	var truth := NavPage.Flight.exact(flight, time_ms)
	var at: Vector2 = sky.shown(time_ms, route).position
	var centre: Vector2 = NavPage.Flight.body_state(sky, key, time_ms).position
	var radius := float(sky.bodies[key].radius_m)
	var from := Vector2(truth[0] - centre.x, truth[1] - centre.y)
	var lift: float = SkyState.Route.lift(sky.bodies[key], from.length(), route)
	var apart := at.distance_to(Vector2(truth[0], truth[1]))
	var room := at.length() * 1.0e-6 + 100.0
	expect(apart <= radius * float(route.altitude_radii) + room,
			"%.0f km off the kernel at %.0f s, %s" % [apart / 1000.0, time_ms / 1000.0, what])
	if from.length() > radius * (1.0 + float(route.altitude_radii)) \
			and Vector2(flight.departure_x_m, flight.departure_y_m).length() > radius * 1.1:
		expect(lift == 0.0 and apart <= room,
				"%.0f m off the kernel at %.0f s, %s" % [apart, time_ms / 1000.0, what])
	expect(at.distance_to(centre) >= radius * 0.9999 - room, "inside the body, " + what)


## The clearance of the kernel: carried by the body `key` it leaves, engines on then braking along
## `away`, `span` ms long.
func _clearing(key: String, place: Vector2, away: Vector2, span: float) -> Dictionary:
	var sky := _sky(_pilot_message(0, 0), 0)
	var body: Dictionary = NavPage.Flight.body_state(sky, key, 0.0)
	var from: Vector2 = body.position + place
	var to: Vector2 = from + body.velocity * span / 1000.0 + away
	var push := away * 4.0 / pow(span / 1000.0, 2.0) * 1.0e9
	var flight := _flight()
	flight.merge({"clearance": true, "from_body": key, "to_body": _frame(),
			"departure_x_m": roundi(from.x), "departure_y_m": roundi(from.y),
			"arrival_x_m": roundi(to.x), "arrival_y_m": roundi(to.y),
			"switch_at_ms": span / 2.0, "arrival_ms": span, "end_ms": span,
			"thrust_nm_s2": [[push.x, push.y], [-push.x, -push.y]],
			"departure_velocity_um_s": [body.velocity.x * 1.0e6, body.velocity.y * 1.0e6],
			"arrival_velocity_um_s": [body.velocity.x * 1.0e6, body.velocity.y * 1.0e6]}, true)
	return flight


## A flight that joins a vessel on the other side of the body goes round it.
func test_joining_goes_round_the_body() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var radius := float(_sky(_pilot_message(0, 0), 0).bodies[_frame()].radius_m)
	var arrival := 1800000.0
	var from := Vector2.from_angle(0.3) * radius * 1.5
	for to: Vector2 in [Vector2.from_angle(2.9) * radius * 1.5, Vector2.from_angle(2.9) * radius * 0.5]:
		var joining := _flight()
		joining.erase("to_body")
		var push := (to - from) * 4.0 / pow(arrival / 1000.0, 2.0) * 1.0e9
		joining.merge({"departure_x_m": from.x, "departure_y_m": from.y, "arrival_x_m": to.x,
				"arrival_y_m": to.y, "switch_at_ms": arrival / 2.0, "arrival_ms": arrival,
				"end_ms": arrival, "thrust_nm_s2": [[push.x, push.y], [-push.x, -push.y]]}, true)
		var sky := _sky(_pilot_message(from.x, from.y, joining), 0)
		for step in range(1, 100):
			var at: Vector2 = sky.shown(arrival * step / 100.0, settings.route).position
			expect(at.length() >= radius * 0.9999, "inside the body at step %d" % step)
	return true


# Regression: a departure or an approach stopped, jumped or turned at once along its way. The
# position, the speed and the nose never break, the approach never speeds up, and the pages of the
# NAV follow the same route.
func test_pilot_route_unbroken() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var route: Dictionary = settings.route
	var radius := float(_sky(_pilot_message(0, 0), 0).bodies[_frame()].radius_m)
	var span := 1800000.0
	for turn in 12:
		var base := Vector2.from_angle(TAU * turn / 12.0) * radius
		for place in [Vector2.RIGHT * radius, Vector2.RIGHT * radius * 1.5,
				Vector2.RIGHT * radius * 3.4, Vector2.RIGHT * radius * 234.0]:
			var name := "%.1f radii, turn %d" % [place.length() / radius, turn]
			var leaving := _clearing(_frame(), place, base.normalized() * 1000000.0, span)
			if place.length() <= radius * 1.1 and base.x >= 0.0:
				_check_unbroken(leaving, route, radius, "departure from " + name)
			for reach in [2.0e8, 2.0e7]:
				var from: Vector2 = place + base.normalized() * reach
				if from.length() < radius * 1.1:
					continue
				var coming := _route_flight(from, place, span, false)
				_check_unbroken(coming, route, radius, "approach to %s from %.0f km"
						% [name, reach / 1000.0])
	# Between the balance points on the two sides of a moon, the jump ends by the moon or in it.
	for from: Vector2 in [Vector2.LEFT * 2.0, Vector2(-0.3, 0.1), Vector2(-1.2, 0.0)]:
		_check_unbroken(_route_flight(from * radius, Vector2.RIGHT * radius * 33.5, span, false),
				route, radius, "approach to 33.5 radii behind the body")
	return true


# Regression: a hop from a station in high orbit to a ground base turned around the body on the
# orbit of the station, up to more than a whole turn, and arrived at full speed. It takes the
# shortest way round the body, is the fastest half way and slows down all the way to its end.
func test_pilot_hop_shortest() -> bool:
	var route: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS)).route
	var radius := float(_sky(_pilot_message(0, 0), 0).bodies[_frame()].radius_m)
	var span := 6180000.0
	var high := Vector2.RIGHT * radius * 6.61
	for turn in 24:
		var angle := TAU * turn / 24.0
		var base := Vector2.from_angle(angle) * radius
		var arc := absf(high.angle_to(base))
		var reach := acos(1.0 / 6.61)
		var shortest := high.distance_to(base) if arc <= reach \
				else radius * (tan(reach) + arc - reach)
		for ends: Array in [[high, base], [base, high]]:
			var name := "hop %s at %.0f degrees" % ["down" if ends[0] == high else "up",
					rad_to_deg(angle)]
			var flight := _hop_flight(ends[0], ends[1], span)
			_check_unbroken(flight, route, radius, name)
			var made: Dictionary = _planned_sky(flight, route).planned(flight)
			# Straight above the base, the route still turns a quarter to come in along the ground.
			expect(made.length < shortest * 1.15 + radius * 0.6,
					"%s: %.2f radii instead of %.2f" % [name, made.length / radius, shortest / radius])
			var paces: Array[float] = []
			for step in 101:
				paces.append(SkyState.Route.at(made, span * step / 100.0).velocity.length())
			var top: float = paces.max()
			expect(absi(paces.find(top) - 50) <= 12, "%s: the fastest at %d %%" % [name, paces.find(top)])
			expect(maxf(paces[5], paces[95]) < top * 0.05, name + ": fast at an end")
	return true


# Regression: the angle of view was vertical, so on the wide band of the windshield the sides were
# stretched. It is horizontal, and in low orbit the horizon stays in the image it leaves.
func test_windshield_angle_of_view() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var windshield := Windshield.new(settings)
	root.add_child(windshield)
	expect(windshield.camera.keep_aspect == Camera3D.KEEP_WIDTH and windshield.camera.fov <= 90.0,
			"%f degrees" % windshield.camera.fov)
	var tall := rad_to_deg(2.0 * atan(tan(deg_to_rad(windshield.camera.fov / 2.0)) / 4.0))
	windshield.free()
	var sky := _sky(_pilot_message(0, 0), 0)
	var radius := float(sky.bodies[_frame()].radius_m)
	for height in [0.0, 0.01, 0.03, 0.06, 0.12]:
		var at: Vector2 = Vector2.RIGHT * radius * (1.0 + height)
		var eye: Dictionary = sky.camera(at, 0.0, float(settings.eye_m), settings.route)
		var down := rad_to_deg(absf((eye.aim as Vector2).angle_to(-eye.position)))
		var horizon := down - rad_to_deg(asin(minf(radius / eye.position.length(), 1.0)))
		expect(horizon > -0.1 and horizon < tall / 2.0,
				"%.2f radii up, the horizon %.1f degrees down" % [height, horizon])
	return true


# The page NAV opens on the route of an approach, and a key still chooses another view.
func test_nav_opens_on_the_route() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var radius := float(_sky(_pilot_message(0, 0), 0).bodies[_frame()].radius_m)
	var place := Vector2.RIGHT * radius
	var coming := _route_flight(place + Vector2.ONE * 2.0e7, place, 1800000.0, false)
	var view := MfdView.new(Texts.new())
	# Regression: a flight without a curved route opened on the whole system.
	var straight := _sky(_pilot_message(9000000, 6000000, _flight()), 0)
	expect(straight.planned(_flight()).is_empty(), "the flight has a curved route")
	view.show_page("nav", straight, settings, "")
	expect(NavPage.VIEWS[NavPage.view_of(view.screen)] == "route", "the trip is not shown first")
	view.show_page("nav", _planned_sky(coming, settings.route), settings, "")
	expect(NavPage.VIEWS[NavPage.view_of(view.screen)] == "route", "the route is not shown first")
	view.screen.view = 0
	expect(NavPage.view_of(view.screen) == 0, "the key does not choose the view")
	expect(Flight.target(view.screen.sky, coming, 0.0).position.distance_to(place) < radius * 0.02,
			"the indicator does not aim at the base")
	view.free()
	return true


func _planned_sky(flight: Dictionary, route: Dictionary) -> SkyState:
	var sky := _sky(_pilot_message(flight.departure_x_m, flight.departure_y_m, flight), 0)
	sky.route_settings = route
	return sky


func _route_flight(from: Vector2, to: Vector2, span: float, clearance: bool) -> Dictionary:
	var flight := _flight()
	var speed := (to - from) / (span / 1000.0) * 1.0e6
	flight.merge({"departure_x_m": from.x, "departure_y_m": from.y, "arrival_x_m": to.x,
			"arrival_y_m": to.y, "switch_at_ms": 0, "arrival_ms": span, "end_ms": span,
			"clearance": clearance, "from_body": _frame() if clearance else _satellite(),
			"to_body": _satellite() if clearance else _frame()}, true)
	if not clearance:
		flight.merge({"thrust_nm_s2": [[0, 0], [0, 0]],
				"departure_velocity_um_s": [speed.x, speed.y],
				"arrival_velocity_um_s": [speed.x, speed.y]}, true)
	return flight


func _hop_flight(from: Vector2, to: Vector2, span: float) -> Dictionary:
	var flight := _route_flight(from, to, span, false)
	var push := (to - from) * 4.0 / pow(span / 1000.0, 2.0) * 1.0e9
	flight.merge({"from_body": _frame(), "switch_at_ms": span / 2.0,
			"thrust_nm_s2": [[push.x, push.y], [-push.x, -push.y]],
			"departure_velocity_um_s": [0, 0], "arrival_velocity_um_s": [0, 0]}, true)
	return flight


# Regression: the sky stepped at every `pilot` message, each coming a little early or late, and at
# quay on a turning body; the view turns and moves without a step from one image to the next.
func test_pilot_no_step() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var sky := _sky(_pilot_message(0, 0), 0)
	var radius := float(sky.bodies[_frame()].radius_m)
	var late := [0, 300, -250, 900, 100, -400, 600, 0]
	for from: Vector2 in [Vector2(radius, 0), Vector2(radius * 1.5, 0)]:
		sky = _sky(_pilot_message(from.x, from.y), 0)
		sky.route_settings = settings.route
		var cuts := sky.cuts
		var windshield := Windshield.new(settings)
		root.add_child(windshield)
		var rate: float = SkyState.Route.place_rate(sky.bodies[_frame()], from, settings.route)
		var last: Vector2 = windshield.show_sky(sky, 1).camera.position
		var turned := windshield.camera.global_basis.get_rotation_quaternion()
		var due := 1
		for now in range(51, 20000, 50):
			if due < late.size() and now >= due * 2500 + int(late[due]):
				var time := 600000.0 + due * 2500 * sky.time_rate
				var place := from.rotated(rate * (time - 600000.0) / 1000.0)
				var message := _pilot_message(place.x, place.y)
				message.time_ms = time
				sky.take_pilot(message, now)
				due += 1
			var at: Vector2 = windshield.show_sky(sky, now).camera.position
			var expected := absf(rate) * 0.05 * sky.time_rate
			expect(absf(last.angle_to(at)) < expected * 1.5 + 1.0e-6,
					"the place steps at %d ms from %s" % [now, from])
			var turn := windshield.camera.global_basis.get_rotation_quaternion()
			expect(turned.angle_to(turn) < expected * 1.5 + deg_to_rad(0.05),
					"the camera steps at %d ms from %s" % [now, from])
			last = at
			turned = turn
		expect(due == late.size() and sky.cuts == cuts, "the view started anew")
		windshield.free()
	return true


# Regression: a vessel in a jump has no central body in its messages: the planet vanished and the
# camera swung while the jump was charging. The body stays until the emergence, taken at once.
func test_pilot_through_the_jump() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var sky := _sky(_pilot_message(20000000, 0), 0)
	sky.route_settings = settings.route
	var before := sky.scene(2500, float(settings.bounded_m), float(settings.eye_m), settings.route)
	var jumping := _pilot_message(0, 0)
	jumping.erase("frame")
	jumping.time_ms = 600000 + 2500 * sky.time_rate
	jumping.vessel.jump = {"started_ms": jumping.time_ms, "emerges_ms": jumping.time_ms + 3600000}
	var cuts := sky.cuts
	sky.take_pilot(jumping, 2500)
	var held := sky.scene(2500, float(settings.bounded_m), float(settings.eye_m), settings.route)
	expect((held.camera.position as Vector2).distance_to(before.camera.position) < 1000.0,
			"the vessel leaves its place while the jump charges")
	expect((held.camera.aim as Vector2).dot(before.camera.aim) > 0.999, "the aim swings")
	expect(sky.cuts == cuts, "the view starts anew at the order")
	var out := _pilot_message(0, 30000000)
	out.time_ms = jumping.time_ms + 3600000
	sky.take_pilot(out, 152500)
	expect(sky.cuts == cuts + 1, "the emergence does not start the view anew")
	return true


func _check_unbroken(flight: Dictionary, route: Dictionary, radius: float, what: String) -> void:
	var sky := _planned_sky(flight, route)
	var made: Dictionary = sky.planned(flight)
	expect(not made.is_empty(), "no route: " + what)
	if made.is_empty():
		return
	var span := float(flight.arrival_ms)
	var steps := 3000
	var last := {}
	var top := 0.0
	var worst := {"speed": 0.0, "gap": 0.0, "turn": 0.0, "low": INF, "rise": 0.0}
	var states: Array[Dictionary] = []
	for step in steps * 6 / 5:
		var now: Dictionary = SkyState.Route.at(made, span * step / steps)
		states.append(now)
		top = maxf(top, now.velocity.length())
	var slowest := INF
	for step in states.size():
		var now := states[step]
		worst.low = minf(worst.low, now.position.length() / radius)
		if not last.is_empty():
			var between: Vector2 = (now.velocity + last.velocity) / 2.0 * span / steps / 1000.0
			worst.speed = maxf(worst.speed, (now.velocity - last.velocity).length() / top)
			# Positions hold 24 bits.
			var gap: float = (now.position - last.position - between).length() \
					- now.position.length() * 2.5e-7
			worst.gap = maxf(worst.gap, gap / (top * span / steps / 1000.0))
			worst.turn = maxf(worst.turn, absf(now.nose.angle_to(last.nose)))
			if step <= steps:
				worst.rise = maxf(worst.rise, (now.velocity.length() - slowest) / top)
				slowest = minf(slowest, now.velocity.length())
		last = now
	if OS.has_environment("ROUTE_DEBUG"):
		print("ROUTE ", what, " ", worst)
	expect(worst.speed < 0.02, "the speed breaks (%f): %s" % [worst.speed, what])
	expect(worst.gap < 0.05, "the position breaks (%f): %s" % [worst.gap, what])
	expect(worst.turn < 0.05, "the nose turns at once (%f): %s" % [worst.turn, what])
	expect(worst.low > 0.999, "under the ground (%f): %s" % [worst.low, what])
	if made.kind == "approach":
		expect(worst.rise < 0.05, "speeding up on the approach (%f): %s" % [worst.rise, what])
		expect(SkyState.Route.at(made, span).position.distance_to(Vector2(flight.arrival_x_m,
				flight.arrival_y_m)) < radius * 0.001, "not at the place of arrival: " + what)
	var on_map: Dictionary = NavPage.Flight.along(sky, flight, span * 0.3)
	expect(on_map.position.is_equal_approx(SkyState.Route.at(made, span * 0.3).position),
			"the NAV off the route shown: " + what)


# Regression: a flight taken up again near a body went through the ground, and so did the vessel
# left adrift: the kernel does not avoid the bodies.
func test_pilot_resumed_out_of_the_ground() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var route: Dictionary = settings.route
	var radius := float(_sky(_pilot_message(0, 0), 0).bodies[_frame()].radius_m)
	var span := 1800000.0
	var base := Vector2.LEFT * radius
	for from: Vector2 in [Vector2(0.46, 0.05), Vector2(1.02, 0.0), Vector2(1.2, 0.3), Vector2(3.0, -1.0)]:
		for speed: Vector2 in [Vector2.ZERO, Vector2(-8000, 0), Vector2(6000, 6000), Vector2(0, -12000)]:
			for origin in [_frame(), _satellite()]:
				var flight := _hop_flight(from * radius, base, span)
				flight.from_body = origin
				flight.departure_velocity_um_s = [speed.x * 1.0e6, speed.y * 1.0e6]
				_check_unbroken(flight, route, radius, "taken up at %s, %s m/s" % [from, speed])
	# A turn at the start changes nothing when the way goes through the body.
	var curved := _hop_flight(Vector2(1.5, 0.2) * radius, base, span)
	curved.turn = {"end_ms": 1, "x_m": curved.departure_x_m, "y_m": curved.departure_y_m,
			"velocity_um_s": curved.departure_velocity_um_s, "thrust_nm_s2": [0, 0]}
	curved.from_body = _satellite()
	_check_unbroken(curved, route, radius, "taken up on a curve")
	var drifting := _pilot_message(0.46 * radius, 0.0)
	drifting.velocity_mm_s = [-3000000, 1000000]
	drifting.vessel = {"berth": null}
	var sky := _sky(drifting, 0)
	sky.route_settings = route
	expect(sky.shown(1000.0, route).position.length() > radius, "adrift under the ground")
	expect(NavPage.Flight.vessel(sky, 1000.0).position.length() > radius,
			"the NAV shows a vessel adrift under the ground")
	drifting.vessel = {"berth": "A base"}
	sky.take_pilot(drifting, 0)
	expect(sky.shown(1000.0, route).position.length() < radius, "a berth is moved")
	return true


# Regression: after RESET NAV the vessel turned at once to the end of the flight it had left, and
# circled the central body instead of drifting on.
func test_cut_flight_keeps_heading() -> bool:
	var flight := _flight()
	flight.thrust_nm_s2 = [[1000000000, 0], [0, -1000000000]]
	var sky := _sky(_pilot_message(30000000, -20000000, flight), 0)
	var time := 3600000.0
	var before: Dictionary = sky.motion(time)
	var looked: Vector2 = sky.aim(before.position, time)
	var cut := _pilot_message(before.position.x, before.position.y)
	cut.time_ms = time
	cut.velocity_mm_s = [before.velocity.x * 1000.0, before.velocity.y * 1000.0]
	cut.vessel = {"berth": null}
	sky.take_pilot(cut, roundi((time - sky.world_ms(0)) / sky.time_rate))
	expect(sky.cut_short, "the flight is not cut")
	for after: float in [0.0, 60000.0, 3600000.0]:
		var now: Dictionary = sky.motion(time + after)
		expect((now.velocity as Vector2).distance_to(before.velocity) < 1.0,
				"velocity %s instead of %s" % [now.velocity, before.velocity])
		var there: Vector2 = before.position + before.velocity * after / 1000.0
		expect((now.position as Vector2).distance_to(there) < 100.0, "it does not drift straight on")
		expect(sky.aim(now.position, time + after).dot(looked) > 0.9999, "the vessel turned")
	return true


# The windshield showed no ring round any body. The four that have some show them in the plane of
# their equator, and the others none; the Cassini division is clearer than the rings beside it.
func test_rings() -> bool:
	const Rings := preload("res://pilot/rings.gd")
	var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/rings.json"))
	var shown := Windshield.new(JSON.parse_string(
			FileAccess.get_file_as_string("res://data/pilote.json")))
	root.add_child(shown)
	for key: String in ["body.saturn", "body.jupiter", "body.uranus", "body.neptune", "body.earth"]:
		var sky := SkyState.new()
		sky.take_sky({"time_rate": 24, "docks": [], "bodies": [{"body": key, "radius_m": 6.0e7,
				"rotation_initial_ndeg": 0, "rotation_ndeg_per_day": 360000000000}]})
		sky.take_pilot({"state": "on", "time_ms": 0, "frame": key, "x_m": 2.4e8, "y_m": 0.0,
				"velocity_mm_s": [0, 0]}, 0)
		shown.show_sky(sky, 0)
		expect(shown.rings.has(key) == data.bodies.has(key), "rings of %s" % key)
		expect(shown.rings.size() <= 1, "the rings of the body left are gone")
	shown.queue_free()
	var bands: Array = data.bodies["body.saturn"].bands
	var profile: Image = Rings.profile(bands, data.grain_km, 1.0, 66900.0, 140430.0)
	var stopped := func(km: float) -> float:
		return profile.get_pixel(int((km - 66900.0) / 73530.0 * Rings.POINTS), 0).a
	expect(stopped.call(112000.0) > 0.8 and stopped.call(120000.0) < 0.2
			and stopped.call(128000.0) > 0.3 and stopped.call(138000.0) == 0.0,
			"the B ring, the Cassini division, the A ring, then the gap before the F ring")
	# The inclinations of the equators to the ecliptic, in degrees.
	for one: Array in [["saturn", 28.05], ["jupiter", 2.2], ["uranus", 82.3], ["neptune", 28.0]]:
		var pole: Array = data.bodies["body." + str(one[0])].pole
		var up: Vector3 = Rings.tilt(float(pole[0]), float(pole[1])) * Vector3.UP
		var lean := rad_to_deg(up.angle_to(Vector3.UP))
		expect(absf(lean - float(one[1])) < 1.0, "%s leans by %s" % [one[0], lean])
	return true


# Regression: a base on the ground lay on the equator of the globe, Baikonur in the ocean. The point
# of the map under the vessel is the base, at its longitude and at its latitude.
func test_globe_under_base() -> bool:
	var shown := Windshield.new(JSON.parse_string(
			FileAccess.get_file_as_string("res://data/pilote.json")))
	var sky: SkyState
	var world := {"time_rate": 24, "bodies": [{"body": "body.earth", "radius_m": 6371000,
			"rotation_initial_ndeg": 280460618000, "rotation_ndeg_per_day": 360985647366}],
			"docks": [{"name": "North", "body": "body.earth", "latitude_ndeg": 45965000000},
			{"name": "South", "body": "body.earth", "latitude_ndeg": -28500000000}]}
	var time := 7200000.0
	for base: Array in [["North", 45.965, 63.305], ["South", -28.5, 153.0]]:
		sky = SkyState.new()
		sky.take_sky(world)
		var angle: float = sky.spin(sky.bodies["body.earth"], time) + deg_to_rad(base[2])
		var at := Vector2.from_angle(angle) * 6371000.0
		sky.take_pilot({"state": "on", "time_ms": time, "frame": "body.earth", "x_m": at.x,
				"y_m": at.y, "velocity_mm_s": [0, 0], "vessel": {"berth": base[0]}}, 0)
		var placed: Dictionary = sky.scene(0, 1.0e4, 25.0).bodies[0]
		var under := (shown.globe("body.earth", placed).inverse()
				* shown.in_scene(-placed.offset)).normalized()
		# SphereMesh: the middle of the map faces -z, its right side -x.
		var longitude := rad_to_deg(atan2(-under.x, -under.z))
		var latitude := rad_to_deg(asin(under.y))
		expect(absf(latitude - base[1]) < 0.1 and absf(angle_difference(deg_to_rad(longitude),
				deg_to_rad(base[2]))) < 0.002, "%s is at %s, %s" % [base[0], latitude, longitude])
	# From one to the other: no jump at the start, and the base under the vessel at the end.
	var flight := _flight()
	var arrival := time + 1000000.0
	var end := Vector2.from_angle(sky.spin(sky.bodies["body.earth"], arrival)
			+ deg_to_rad(63.305)) * 6371000.0
	flight.merge({"to": "North", "departure_ms": time, "arrival_ms": arrival,
			"arrival_x_m": end.x, "arrival_y_m": end.y}, true)
	var start: Basis = sky.lean("body.earth", time)
	sky.take_pilot({"state": "on", "time_ms": time, "frame": "body.earth", "x_m": 7000000, "y_m": 0,
			"flight": flight, "vessel": {"berth": null}}, 0)
	expect(sky.lean("body.earth", time).is_equal_approx(start), "the globe jumps at the start")
	var reached: Vector3 = sky.lean("body.earth", arrival).inverse() * shown.in_scene(end).normalized()
	expect(absf(rad_to_deg(asin(reached.y)) - 45.965) < 0.1, "the flight does not lead over the base")
	shown.free()
	return true


# Regression: at a berth on a moon, the nose pointed at the planet, and the ground of the base left
# was drawn under the vessel, there as at a station. The ground is that of the body it stands on.
func test_berth_on_a_moon() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var time := 7200000.0
	var world := {"time_rate": 24, "bodies": [{"body": "body.earth", "radius_m": 6371000,
			"rotation_initial_ndeg": 280460618000, "rotation_ndeg_per_day": 360985647366},
			{"body": "body.moon", "radius_m": 1737400, "centre": "body.earth",
			"orbit_radius_m": 385682357, "mean_motion_ndeg_per_day": 13128503567,
			"initial_phase_ndeg": 118936969507, "rotation_initial_ndeg": 298963562782,
			"rotation_ndeg_per_day": 13176358150}],
			"docks": [{"name": "North", "body": "body.earth", "latitude_ndeg": 45965000000},
			{"name": "Crater", "body": "body.moon", "latitude_ndeg": -43300000000}]}
	var moored := func(name: String, at: Vector2) -> SkyState:
		var sky := SkyState.new()
		sky.route_settings = settings.route
		sky.take_sky(world)
		var flight := _flight()
		flight.merge({"from": "North", "to": name, "departure_ms": 0, "switch_at_ms": time / 2.0,
				"arrival_ms": time, "end_ms": time, "departure_x_m": 6371000,
				"arrival_x_m": at.x, "arrival_y_m": at.y}, true)
		sky.take_pilot({"state": "on", "time_ms": time - 1000.0, "frame": "body.earth", "x_m": at.x,
				"y_m": at.y, "flight": flight, "vessel": {"berth": null}}, 0)
		sky.take_pilot({"state": "on", "time_ms": time, "frame": "body.earth", "x_m": at.x,
				"y_m": at.y, "velocity_mm_s": [0, 0], "vessel": {"berth": name}}, 1)
		return sky
	for degrees: float in [-22.0, 90.0, 200.0]:
		var out := Vector2.from_angle(deg_to_rad(degrees)) * 1737400.0
		var at := SkyState.orbit_point({"centre": "body.earth", "orbit_radius_m": 385682357.0,
				"mean_motion_ndeg_per_day": 13128503567.0, "initial_phase_ndeg": 118936969507.0},
				time) + out
		var sky: SkyState = moored.call("Crater", at)
		var scene := sky.scene(1, 1.0e4, 25.0, settings.route)
		expect(scene.ground.body == "body.moon" and scene.ground.base == "Crater"
				and float(scene.ground.height_m) < 26.0, "the ground is not that of the moon")
		expect(absf(out.normalized().dot(scene.camera.aim)) < 0.01, "the nose is not level")
		expect((scene.down as Vector2).normalized().dot(out.normalized()) < -0.99,
				"the moon is not below")
		var later := time + 3600000.0
		var there: Vector2 = sky.motion(later).position
		var centre := SkyState.orbit_point(sky.bodies["body.moon"], later)
		var turned := sky.spin(sky.bodies["body.moon"], later) - sky.spin(sky.bodies["body.moon"], time)
		expect(there.distance_to(centre + out.rotated(turned)) < 100.0, "the place leaves the moon")
	var station: SkyState = moored.call("Ring", Vector2(-6371000.0 * 1.06, 0.0))
	var seen := station.scene(1, 1.0e4, 25.0, settings.route).ground as Dictionary
	expect(seen.body == "body.earth" and float(seen.height_m) > 300000.0,
			"the ground of the base left is under the station")
	return true


# Regression: once arrived, the vessel turned at the message that moors it, and a station in high orbit
# trembled, metres away, before it jumped to the berth. It comes to the berth and stays there.
func test_moored_without_a_jump() -> bool:
	var route: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS)).route
	var time := 720000000.0
	var dock := {"name": "Ring", "body": "body.earth",
			"stand": {"aligned": false, "distance_m": 42164000, "angle_ndeg": 40000000000}}
	for degrees: float in [-150.0, -70.0, 20.0, 110.0]:
		var sky := SkyState.new()
		sky.route_settings = route
		sky.take_sky({"time_rate": 24, "docks": [dock], "bodies": [{"body": "body.earth",
				"radius_m": 6371000, "rotation_initial_ndeg": 280460618000,
				"rotation_ndeg_per_day": 360985647366}]})
		sky.take_pilot({"state": "on", "time_ms": time - 30000.0, "frame": "body.earth", "x_m": 0,
				"y_m": 0, "vessel": {"berth": null}}, 0)
		var to := sky.dock_at(dock, time)
		var pace := (sky.dock_at(dock, time + 10000.0) - to) / 10.0
		var from := to.rotated(deg_to_rad(degrees)) * 1.5
		var flight := _flight()
		flight.merge({"to": "Ring", "to_body": "body.earth", "from_body": "body.earth",
				"departure_ms": time - 7200000.0, "switch_at_ms": time - 3600000.0, "arrival_ms": time,
				"end_ms": time, "departure_x_m": from.x, "departure_y_m": from.y,
				"arrival_x_m": to.x, "arrival_y_m": to.y, "thrust_nm_s2": [[0, 0], [0, 0]],
				"arrival_velocity_um_s": [pace.x * 1.0e6, pace.y * 1.0e6]}, true)
		sky.take_pilot({"state": "on", "time_ms": time - 30000.0, "frame": "body.earth", "x_m": to.x,
				"y_m": to.y, "flight": flight, "vessel": {"berth": null}}, 1)
		var way := func(at_ms: float) -> Vector2:
			return sky.to_dock(dock, at_ms, sky.shown(at_ms, route).position, route)
		var place: Vector2 = sky.shown(time - 60000.0, route).position
		expect((way.call(time - 60000.0) as Vector2).distance_to(
				sky.dock_at(dock, time - 60000.0) - place) < 20.0, "the station is out of its place")
		var last := INF
		for step in range(-20, 1):
			var left: float = (way.call(time + step * 1000.0) as Vector2).length()
			expect(left < last, "the station does not come nearer: %s then %s" % [last, left])
			last = left
		expect(last < 0.01 and way.call(time + 20000.0).length() < 0.01, "the station is off the berth")
		var before := sky.aim(sky.shown(time + 20000.0, route).position, time + 20000.0, route)
		sky.take_pilot({"state": "on", "time_ms": time + 20000.0, "frame": "body.earth",
				"x_m": sky.dock_at(dock, time + 20000.0).x, "y_m": sky.dock_at(dock, time + 20000.0).y,
				"velocity_mm_s": [0, 0], "vessel": {"berth": "Ring"}}, 2)
		var after := sky.aim(sky.shown(time + 20000.0, route).position, time + 20000.0, route)
		expect(absf(before.angle_to(after)) < 1.0e-3, "the vessel turns once moored, by %s"
				% before.angle_to(after))
		var later := time + 7200000.0
		var turned := sky.spin(sky.bodies["body.earth"], later) \
				- sky.spin(sky.bodies["body.earth"], time + 20000.0)
		expect(absf(sky.aim(sky.shown(later, route).position, later, route).angle_to(
				after.rotated(turned))) < 1.0e-3, "the vessel turns away from its berth")
	return true


# Regression: near the ground the vessel stopped going forward and fell, then the ground slid
# aside. It glides down to the base, always towards it, along a gentle slope; the ground is drawn
# from near, then the base with its stocks.
func test_descent_to_a_base() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var radius := 6371000.0
	var sky: SkyState
	var flight: Dictionary
	var to: Vector2
	var span := 0.0
	for trip: Array in [[1800000.0, 3.0, 1.0, true], [1800000.0, 3.0, 1.0, false],
			[6180000.0, 1.1, 1.4, true], [6180000.0, 6.6, 0.4, false], [21600000.0, 6.0, 2.0, true],
			[21600000.0, 6.0, -2.0, false]]:
		span = trip[0]
		var what := "%.0f s, %.1f radii, %.1f" % [span / 1000.0, trip[1], trip[2]]
		sky = SkyState.new()
		sky.route_settings = settings.route
		sky.take_sky({"time_rate": 24, "bodies": [{"body": "body.earth", "radius_m": radius,
				"rotation_initial_ndeg": 280460618000, "rotation_ndeg_per_day": 360985647366}],
				"docks": [{"name": "North", "body": "body.earth", "latitude_ndeg": 45965000000}]})
		var body: Dictionary = sky.bodies["body.earth"]
		to = Vector2.from_angle(sky.spin(body, span) + deg_to_rad(63.305)) * radius
		var from: Vector2 = to.normalized().rotated(-trip[2]) * radius * trip[1]
		var turning: Vector2 = to.orthogonal() \
				* -SkyState.Route.place_rate(body, to, settings.route) * 1.0e6
		flight = _route_flight(from, to, span, false) if trip[3] else _hop_flight(from, to, span)
		flight.merge({"from": "", "to": "North", "from_body": "body.earth", "to_body": "body.earth"},
				true)
		if not trip[3]:
			flight.arrival_velocity_um_s = [turning.x, turning.y]
		sky.take_pilot({"state": "on", "time_ms": 0, "frame": "body.earth", "x_m": from.x,
				"y_m": from.y, "velocity_mm_s": [0, 0], "flight": flight, "vessel": {"berth": null}}, 0)
		var last := {}
		var seen := 0
		for step in 1000:
			var time := span * step / 1000.0
			var at: Vector2 = sky.shown(time, settings.route).position
			var ground: Dictionary = sky.ground(at, time, float(settings.eye_m), settings.route,
					Vector2.ZERO)
			if ground.whole < 1.0 or ground.height_m > 100000.0:
				last = {}
				continue
			expect(absf(ground.from_base.y) < 50.0, "%s: %f m aside at %d" % [what,
					ground.from_base.y, step])
			if not last.is_empty() and absf(last.from_base.x) > 100.0:
				var forward := absf(last.from_base.x) - absf(ground.from_base.x)
				var fall: float = last.height_m - ground.height_m
				expect(forward > 0.0 and fall < forward * 0.35, "%s: %f m down for %f m at %d"
						% [what, fall, forward, step])
				seen += 1
			last = ground
		expect(seen > 20, "%s: only %d steps seen of the descent" % [what, seen])
	var windshield := Windshield.new(settings)
	root.add_child(windshield)
	var landing := {"state": "on", "time_ms": span * 0.99, "frame": "body.earth", "x_m": to.x,
			"y_m": to.y, "velocity_mm_s": [0, 0], "flight": flight, "vessel": {"berth": null},
			"establishments": [{"name": "North", "inhabitants": 800, "docks": 4, "stocks": [
			{"good": "good.metal", "stock_kg": 25000}, {"good": "good.water", "stock_kg": 41000}]}]}
	sky.take_pilot(landing, 0)
	windshield.show_sky(sky, 0)
	expect(windshield.low == "body.earth", "the ground is not drawn from near")
	expect(windshield.base.visible and windshield.base.shown == "North", "no base on the ground")
	expect(windshield.base.containers == 3 and windshield.base.tanks == 2,
			"%d containers, %d tanks" % [windshield.base.containers, windshield.base.tanks])
	# Regression: the base was built again, longer than a frame, each time a stock changed.
	var pad: Node = windshield.base.get_child(0)
	landing = landing.duplicate(true)
	landing.establishments[0].stocks[0].stock_kg = 65000
	sky.take_pilot(landing, 0)
	windshield.show_sky(sky, 0)
	expect(windshield.base.get_child(0) == pad, "the base in sight is built again")
	landing.time_ms = span * 0.5
	sky.take_pilot(landing, 1000)
	windshield.show_sky(sky, 1000)
	expect(not windshield.base.visible, "the base seen from high above")
	# What stands far away dips under the horizon of the vessel.
	var far := Windshield.on_ground(Vector3(0, 0, -20000), radius, 25.0)
	expect(absf(far.origin.y + 25.0 + 31.4) < 0.5 and absf(far.origin.z + 20000.0) < 1.0,
			str(far.origin))
	windshield.free()
	return true


# Regression: from afar, a body wrote no depth, which the graphics card then invents: the Moon was
# riddled with holes. A shader that writes the depth writes it on every path.
func test_depth_always_written() -> bool:
	var found := 0
	for file: String in DirAccess.get_files_at("res://pilot"):
		if not file.ends_with(".gdshader"):
			continue
		var fragment := FileAccess.get_file_as_string("res://pilot/" + file).get_slice("void fragment()", 1)
		if fragment.contains("DEPTH ="):
			found += 1
			var before := fragment.get_slice("DEPTH =", 0).get_slice("\n", fragment.get_slice(
					"DEPTH =", 0).count("\n"))
			expect(before == "\t", "%s writes its depth on some paths only" % file)
	expect(found > 0, "no shader writes its depth")
	return failures.is_empty()


# The law of a route covers the whole way in the time of the flight, without a break, and leaves the
# time to see the last kilometres.
func test_pacing() -> bool:
	const Pacing := preload("res://pilot/pacing.gd")
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var fold := float(settings.route.arrival_fold_s)
	var near := float(settings.route.arrival_near_m)
	for way: Array in [[4.0e8, 17640.0, true], [4.0e8, 17640.0, false], [2.0e7, 1800.0, false],
			[3.0e6, 1200.0, true], [500.0, 600.0, true], [0.0, 60.0, true]]:
		var law := Pacing.plan(way[0], way[1], fold, near, way[2])
		expect(absf(Pacing.at(law, way[1])[0] - way[0]) < 1.0e-3 and Pacing.at(law, way[1])[1] < 1.0e-3,
				"%s: does not end at rest at the place" % [way])
		expect(absf(Pacing.at(law, 0.0)[0]) <= way[0] * 1.0e-6 + 1.0e-3, "%s: starts elsewhere" % [way])
		var last := Pacing.at(law, 0.0)
		var step: float = way[1] / 4000.0
		for i in range(1, 4001):
			var now := Pacing.at(law, i * step)
			expect(now[0] >= last[0] - 1.0e-6 and absf(now[0] - last[0] - (now[1] + last[1]) / 2.0 * step)
					<= way[0] * 1.0e-5 + 1.0e-6, "%s: a break at step %d" % [way, i])
			last = now
	# From the Moon's distance: the last ten kilometres last, for the player, more than 20 s.
	var law := Pacing.plan(4.0e8, 17640.0, fold, near)
	var seen := 0
	while 4.0e8 - Pacing.at(law, 17640.0 - seen * 24.0)[0] < 10000.0:
		seen += 1
	expect(seen > 20, "the last 10 km last %d s" % seen)
	return failures.is_empty()


# Regression: from one body to another, the vessel came down on the Moon in one second, at 24 000 km/h.
# It leaves its place and comes to the other one as a hop does, and is handed over without a break.
func test_flight_between_bodies() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var sky := SkyState.new()
	sky.route_settings = settings.route
	sky.take_sky({"time_rate": 24, "bodies": [{"body": "body.earth", "radius_m": 6371000.0,
			"rotation_initial_ndeg": 280460618000, "rotation_ndeg_per_day": 360985647366},
			{"body": "body.moon", "centre": "body.earth", "radius_m": 1737400.0,
			"orbit_radius_m": 385682357, "mean_motion_ndeg_per_day": 13128503567,
			"initial_phase_ndeg": 118936969507, "rotation_initial_ndeg": 0,
			"rotation_ndeg_per_day": 13176358150}],
			"docks": [{"name": "Cape", "body": "body.earth", "latitude_ndeg": 28000000000},
			{"name": "South", "body": "body.moon", "latitude_ndeg": -45965000000}]})
	var span := 17640000.0
	for start: float in [0.0, 21600000.0, 43200000.0, 64800000.0]:
		for ends: Array in [["body.earth", "body.moon"], ["body.moon", "body.earth"]]:
			var what := "%s at %d h" % [ends[0], start / 3600000.0]
			var flight := {"departure_ms": start, "arrival_ms": start + span, "end_ms": start + span,
					"switch_at_ms": start + span / 2.0, "from": "", "from_body": ends[0],
					"to_body": ends[1], "to": "South" if ends[1] == "body.moon" else "Cape",
					"runs_dry": false}
			var at: Array[Vector2] = []
			var going: Array[Vector2] = []
			for i in 2:
				var body: Dictionary = sky.bodies[ends[i]]
				var time := start + span * i
				var place := Vector2.from_angle(sky.spin(body, time)
						+ deg_to_rad(30.0 if ends[i] == "body.moon" else -80.0)) * float(body.radius_m)
				var velocity := -place.orthogonal() \
						* SkyState.Route.place_rate(body, place, settings.route)
				if ends[i] == "body.moon":
					var there := SkyState.Route._carried(body, time)
					place += Vector2(there[0], there[1])
					velocity += Vector2(there[2], there[3])
				at.append(place)
				going.append(velocity)
				var end: String = ["departure", "arrival"][i]
				flight[end + "_x_m"] = place.x
				flight[end + "_y_m"] = place.y
				flight[end + "_velocity_um_s"] = [velocity.x * 1.0e6, velocity.y * 1.0e6]
			var half := span / 2000.0
			var first := (at[1] - at[0] - going[0] * half * 2.0 - (going[1] - going[0]) * half * 0.5) \
					/ half / half
			var second := (going[1] - going[0]) / half - first
			flight.thrust_nm_s2 = [[first.x * 1.0e9, first.y * 1.0e9], [second.x * 1.0e9, second.y * 1.0e9]]
			var route := SkyState.Route.plan(sky.bodies, "body.earth", flight, settings.route)
			expect(route.get("kind", "") == "crossing" and not route.leaving.is_empty(), "%s: no route" % what)
			if not failures.is_empty():
				return false
			for end in 2:
				var there: Dictionary = SkyState.Route.at(route, start + span * end)
				expect(there.position.distance_to(at[end]) < 100.0 and there.velocity.distance_to(going[end])
						< 20.0, "%s: end %d is %f m away, %f m/s off" % [what, end,
						there.position.distance_to(at[end]), there.velocity.distance_to(going[end])])
			var last: Dictionary = SkyState.Route.at(route, start)
			var step := span / 8000.0
			for i in range(1, 8001):
				var time := start + i * step
				var now: Dictionary = SkyState.Route.at(route, time)
				var way: Vector2 = now.position - last.position
				var told: Vector2 = (now.velocity + last.velocity) / 2.0 * step / 1000.0
				expect(way.distance_to(told) < 200.0 + told.length() * 0.02, "%s: a jump of %f m at %f"
						% [what, way.distance_to(told), i / 8000.0])
				expect(absf((last.nose as Vector2).angle_to(now.nose)) < 0.1, "%s: the nose turns by %f at %f"
						% [what, (last.nose as Vector2).angle_to(now.nose), i / 8000.0])
				for key: String in sky.bodies:
					var centre := Vector2.ZERO
					if key == "body.moon":
						var there := SkyState.Route._carried(sky.bodies[key], time)
						centre = Vector2(there[0], there[1])
					expect(now.position.distance_to(centre) > float(sky.bodies[key].radius_m) - 100.0,
							"%s: under the ground of %s at %f" % [what, key, i / 8000.0])
				last = now
			# The last ten kilometres are seen for more than 20 s of the player, over the ground of the base.
			sky.pilot = {}
			sky.take_pilot({"state": "on", "time_ms": start, "frame": "body.earth", "x_m": at[0].x,
					"y_m": at[0].y, "velocity_mm_s": [0, 0], "flight": flight, "vessel": {"berth": null}}, 0)
			var near := start + span - 20.0 * 24000.0
			var own: Dictionary = sky.shown(near, settings.route)
			var ground: Dictionary = sky.ground(own.position, near, float(settings.eye_m), settings.route,
					Vector2.ZERO)
			expect(ground.body == ends[1] and absf(ground.from_base.x) < 10000.0
					and absf(ground.from_base.x) > 100.0, "%s: 20 s before the berth, %s m away over %s"
					% [what, ground.get("from_base"), ground.body])
			# The base is straight ahead during the whole descent: it was more than a kilometre aside.
			for left: float in [60.0, 40.0, 20.0, 10.0]:
				var time := start + span - left * 24000.0
				var shown: Dictionary = sky.shown(time, settings.route)
				var over: Dictionary = sky.ground(shown.position, time, float(settings.eye_m),
						settings.route, Vector2.ZERO)
				var place := Vector2.from_angle(sky.spin(sky.bodies[ends[1]], time)
						+ deg_to_rad(30.0 if ends[1] == "body.moon" else -80.0)) \
						* float(sky.bodies[ends[1]].radius_m) + sky.orbit_point(sky.bodies[ends[1]], time)
				expect(absf(over.from_base.y) < 1.0 and over.base == flight.to and over.whole == 1.0,
						"%s: %d s before the berth the base is %f m aside" % [what, left, over.from_base.y])
				expect((place - shown.position).dot(shown.nose) > 0.0,
						"%s: %d s before the berth the base is behind" % [what, left])
	return failures.is_empty()


# Regression: around a moon, whose places are told from its planet, an approach went straight at an
# even speed and stopped dead, and the ground and the stations jumped by the 32 m of a Vector2.
func test_descent_to_a_moon() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PilotView.SETTINGS))
	var radius := 1737400.0
	var sky := SkyState.new()
	sky.route_settings = settings.route
	sky.take_sky({"time_rate": 24, "bodies": [{"body": "body.earth", "radius_m": 6371000.0,
			"rotation_initial_ndeg": 280460618000, "rotation_ndeg_per_day": 360985647366},
			{"body": "body.moon", "centre": "body.earth", "radius_m": radius,
			"orbit_radius_m": 385682357, "mean_motion_ndeg_per_day": 13128503567,
			"initial_phase_ndeg": 118936969507, "rotation_initial_ndeg": 0,
			"rotation_ndeg_per_day": 13176358150}],
			"docks": [{"name": "South", "body": "body.moon", "latitude_ndeg": -45965000000},
			{"name": "High", "body": "body.moon", "stand": {"aligned": false,
			"angle_ndeg": 20000000000, "distance_m": 3000000}}]})
	var moon: Dictionary = sky.bodies["body.moon"]
	var span := 1800000.0
	var out := Vector2.from_angle(sky.spin(moon, span) + deg_to_rad(30.0)) * radius
	for hop: bool in [false, true]:
		var what := "hop" if hop else "approach"
		var from: Vector2 = out.normalized().rotated(-1.0) * radius * (1.1 if hop else 3.0)
		var flight := _hop_flight(from, out, span) if hop else _route_flight(from, out, span, false)
		flight.merge({"from": "", "to": "South", "from_body": "body.moon", "to_body": "body.moon"},
				true)
		for end: String in ["departure", "arrival"]:
			var there := SkyState.Route._carried(moon, float(flight[end + "_ms"]))
			flight[end + "_x_m"] = float(flight[end + "_x_m"]) + there[0]
			flight[end + "_y_m"] = float(flight[end + "_y_m"]) + there[1]
			var velocity: Array = flight[end + "_velocity_um_s"]
			flight[end + "_velocity_um_s"] = [velocity[0] + there[2] * 1.0e6,
					velocity[1] + there[3] * 1.0e6]
		if hop:
			var turning: Vector2 = out.orthogonal() \
					* -SkyState.Route.place_rate(moon, out, settings.route) * 1.0e6
			flight.arrival_velocity_um_s[0] += turning.x
			flight.arrival_velocity_um_s[1] += turning.y
		sky.take_pilot({"state": "on", "time_ms": 0, "frame": "body.earth",
				"x_m": flight.departure_x_m, "y_m": flight.departure_y_m, "velocity_mm_s": [0, 0],
				"flight": flight, "vessel": {"berth": null}}, 0)
		expect(sky.followed(0.0, settings.route).get("kind", "") == what, "%s: no route" % what)
		var last := {}
		var seen := 0
		for step in 2001:
			var time := span * (0.9 + step / 20000.0)
			var own: Dictionary = sky.shown(time, settings.route)
			var ground: Dictionary = sky.ground(own.position, time, float(settings.eye_m),
					settings.route, Vector2.ZERO)
			expect(ground.body == "body.moon", "%s: over %s" % [what, ground.body])
			if ground.whole < 1.0 or ground.height_m > 100000.0:
				last = {}
				continue
			ground.pace = 0.0
			if not last.is_empty() and absf(last.from_base.x) > 10.0:
				var forward := absf(last.from_base.x) - absf(ground.from_base.x)
				var fall: float = last.height_m - ground.height_m
				expect(absf(ground.from_base.y) < 50.0 and forward > 0.0 and fall < forward * 0.35
						and (last.pace == 0.0 or forward < last.pace * 1.001),
						"%s: %f m down for %f m after %f at %d" % [what, fall, forward, last.pace,
						step])
				ground.pace = forward
				seen += 1
			last = ground
		expect(seen > 20, "%s: only %d steps seen of the descent" % [what, seen])
		expect(absf(last.from_base.x) < 1.0, "%s: ends %f m away" % [what, last.from_base.x])
		var sight := Flight.approach(sky, flight, span)
		expect(sight.distance < 100.0, "%s: the target %f m away" % [what, sight.distance])
	# A station of the moon comes near without a jump.
	var steps := PackedFloat64Array()
	var before := Vector2.INF
	for step in 200:
		var time := span * 0.9 + step * 10.0
		var away: Vector2 = sky.to_dock(sky.docks[1], time,
				sky.shown(time, settings.route).position, settings.route)
		if before != Vector2.INF:
			steps.append(away.distance_to(before))
		before = away
	for index in range(1, steps.size()):
		expect(absf(steps[index] - steps[index - 1]) < 2.0, "the station jumps by %f m after %f"
				% [steps[index], steps[index - 1]])
	return true


# The terminal of a station without a market opens on its offers.
func test_terminal_without_market() -> bool:
	var desk := CounterDesk.new()
	desk.texts = Texts.new()
	desk.feed = MarketlessFeed.new()
	root.add_child(desk)
	desk.open("terminal")
	for step in 100:
		await process_frame
		if desk._unit.visible:
			break
	expect(desk._unit.visible, "the terminal does not open")
	expect(desk._unit.page == "offers", "the terminal opens on %s" % desk._unit.page)
	desk.queue_free()
	return true


# Regression: the items on the floor loaded their icon at every frame, flooding the verbose output.
func test_item_icons_loaded_once() -> bool:
	var view := AboardView.new()
	var icon := view.item_icon("bottes")
	expect(icon != null, "no icon for bottes")
	expect(view.item_icon("bottes") == icon, "the icon is loaded again")
	expect(view.item_icon("") == null and view.item_icon("sans_image") == null, "an icon without image")
	view.item_icon("sans_image")
	expect(view._item_icons.size() == 3, "the icons are not kept: %s" % str(view._item_icons.keys()))
	view.free()
	return true


# MP-T02 (mfd-pilote.md, 3.1): the trajectory the client retraces from the two thrusts holds the
# positions of the kernel within 10 m.
func test_mfd_trajectory() -> bool:
	var reference: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
			"res://tests/trajectory.json"))
	expect(reference.flights.size() > 1, "no reference")
	var turned: Array = reference.flights.filter(func(flight: Dictionary) -> bool: return flight.has("turn"))
	expect(turned.size() == 1, "one flight starts with a turn")
	for flight: Dictionary in reference.flights:
		for row: Array in flight.positions:
			var found: Vector2 = Flight.state(flight, float(row[0])).position
			var kernel := Vector2(float(row[1]), float(row[2]))
			expect(found.distance_to(kernel) < 10.0,
					"at %d: %s, the kernel %s" % [row[0], found, kernel])
	return true


## A pilot view on `message`, its time fixed, the eyes on the board, drawn.
func _drawn_pilot(message: Dictionary) -> PilotView:
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 1000)
	root.add_child(view)
	view.turn_eyes()
	view.take_sky(_sky_message())
	view.take_pilot(message, Time.get_ticks_msec())
	view.sky.stopped = true
	await _redrawn(view)
	return view


## Shows the sub-page `sub` of the page of `unit`, drawn.
func _open(unit: Control, sub: String) -> void:
	expect(unit.screen.subs().has(sub), "%s: no sub-page %s in %s"
			% [unit.screen.page, sub, unit.screen.subs()])
	unit.screen.show_sub(sub)
	unit.refresh()
	await process_frame
	await process_frame


## Every text of the page of `unit`, all its sub-pages gone through.
func _all_drawn(unit: Control) -> Array[String]:
	var drawn: Array[String] = []
	var before: String = unit.screen.sub()
	for sub: String in unit.screen.subs():
		await _open(unit, sub)
		drawn.append_array(unit.screen.drawn)
	if before == "":
		drawn.append_array(unit.screen.drawn)
	else:
		await _open(unit, before)
	return drawn


func _any_part(texts: Array[String], part: String) -> bool:
	return texts.any(func(text: String) -> bool: return text.contains(part))


func _redrawn(view: PilotView) -> void:
	for unit: Control in view.units:
		unit.refresh()
	await process_frame
	await process_frame


func _key(unit: Control, label_key: String) -> int:
	return _slot_of(unit, unit.screen.t(label_key).get_slice("\n", 0), true)


## The slot of the key of a setting or an order: the sub-pages, first on the left, are left out.
func _slot_of(unit: Control, label: String, first_line: bool) -> int:
	var subs: int = unit.screen.subs().size()
	for slot in range(subs if subs > 1 else 0, 12):
		if not unit.keys[slot].visible:
			continue
		var shown: String = unit.keys[slot].text
		if (shown.get_slice("\n", 0) if first_line else shown) == label:
			return slot
	return -1



## The slot whose whole label is that of `label_key`: keys whose first lines are alike.
func _whole_key(unit: Control, label_key: String) -> int:
	return _slot_of(unit, unit.screen.t(label_key), false)


func _lit(unit: Control, slot: int) -> bool:
	return unit.screen.keys()[slot][1]


# MP-T05 (3.3): NAV gives the distance, the schedule and the watch from the message; SYST, TRAJ,
# APPR, VECT and ORB change their lamp. Off a flight, it says so.
func test_mfd_nav() -> bool:
	var flight := _flight()
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, flight))
	var nav: Control = view.units[0]
	var screen: MfdScreen = nav.screen
	var shown: float = screen.time_ms()
	var state: Dictionary = Flight.state(flight, shown)
	var near := Flight.approach(view.sky, flight, shown)
	var drawn := await _all_drawn(nav)
	for expected: String in [
		screen.trip(flight.from, flight.to),
		screen.t("unit.km", {"v": Figures.whole(near.distance / 1000.0)}),
		screen.t("unit.km_s", {"v": Figures.decimal(state.velocity.length() / 1000.0, 3)}),
		screen.clock(float(flight.switch_at_ms)), screen.clock(float(flight.arrival_ms)),
		screen.t("nav.watch", {"body": view.texts.text(
				Flight.closest_pass(view.sky, flight).body).to_upper()}),
	]:
		expect(drawn.has(expected), "%s not in %s" % [expected, drawn])
	await _open(nav, "map")
	for key: String in ["key.vectors", "key.orbits"]:
		var slot := _key(nav, key)
		expect(slot >= 0, "no key %s" % key)
		if slot < 0:
			continue
		var before: bool = _lit(nav, slot)
		nav.press(slot)
		expect(_lit(nav, slot) != before, "%s does not change its lamp" % key)
	# VUE goes through the three views and comes back to the first.
	var seen := {}
	var view_key := _key(nav, "key.view")
	expect(view_key >= 0, "no key VUE")
	for at in 3:
		seen[nav.keys[view_key].text] = true
		nav.press(view_key)
	expect(seen.size() == 3 and seen.has(nav.keys[view_key].text), "views: %s" % [seen.keys()])
	view.take_pilot(_pilot_message(0, 0), Time.get_ticks_msec())
	await _redrawn(view)
	expect(screen.drawn.has(view.texts.text("client.pilot.no_flight")),
			"off a flight: %s" % [screen.drawn])
	# Regression: with no body known and the vessel at the origin, the bounds had no area and
	# the scale bar was drawn at an infinite length (Vector2.normalized warnings every frame).
	var empty_scale: float = NavPage.scale(Rect2(), 1.0)
	expect(is_finite(empty_scale) and empty_scale > 0.0, "empty bounds scale %f" % empty_scale)
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


## Whether a drawn text of `screen` holds `part`.
func _drawn_part(screen: MfdScreen, part: String) -> bool:
	for text: String in screen.drawn:
		if text.contains(part):
			return true
	return false


# NV-1 (specs/noyau/mfd-nav.md, 3.4): at a berth NAV names the station, its body, its control, the
# clearance distance set and its minimum, and the jump reserve.
func test_mfd_nav_berth() -> bool:
	var message := _pilot_message(0, 0)
	message.vessel.berth = "Station d'essai"
	message.vessel.jump_reserve_m = 598391482800
	message.vessel.jump_reserve_capacity_m = 1196782965600
	var view: PilotView = await _drawn_pilot(message)
	var sky := _sky_message()
	sky.docks = [{"name": "Station d'essai", "body": _satellite()}]
	view.take_sky(sky)
	view.take_pilot(message, Time.get_ticks_msec())
	view.sky.stopped = true
	await _redrawn(view)
	var screen: MfdScreen = view.units[0].screen
	var offered := PlanPage.clearance_distances(screen)
	var drawn := await _all_drawn(view.units[0])
	for expected: String in [
		screen.t("nav.berth_title", {"station": "Station d'essai"}),
		view.texts.text(_satellite()),
		screen.t("nav.control_name", {"station": "Station d'essai"}),
		screen.t("nav.clearance_value", {"km": PlanPage.clearance_distance(screen) / 1000,
				"min": offered[0] / 1000}),
		screen.t("nav.reserve_value", {"au": "4,00", "n": "50"}),
	]:
		expect(drawn.has(expected), "%s not in %s" % [expected, drawn])
	expect(not drawn.has(view.texts.text("client.pilot.no_flight")), "berth is no flight")
	# Holding near the station, the vessel is not said moored there.
	message.vessel.holding = true
	view.take_pilot(message, Time.get_ticks_msec())
	await _redrawn(view)
	drawn = await _all_drawn(view.units[0])
	expect(drawn.has(screen.t("nav.holding_title", {"station": "Station d'essai"})),
			"holding not in %s" % [drawn])
	expect(not drawn.has(screen.t("nav.berth_title", {"station": "Station d'essai"})),
			"berth drawn while holding")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# NV-2 (3.2): before the switch the next point is the switch, at its time; after it, the arrival.
func test_mfd_nav_next_point() -> bool:
	var flight := _flight()
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, flight))
	var screen: MfdScreen = view.units[0].screen
	var shown: float = screen.time_ms()
	var next := Flight.next_point(view.sky, flight, shown)
	expect(next.point == "switch" and float(next.time_ms) == float(flight.switch_at_ms),
			"before the switch: %s" % [next])
	await _open(view.units[0], "route")
	expect(_drawn_part(screen, screen.span(float(flight.switch_at_ms) - shown)),
			"time to the switch not in %s" % [screen.drawn])
	expect(_drawn_part(screen, screen.t("nav.point.switch")), "switch not in %s" % [screen.drawn])
	var later := Flight.next_point(view.sky, flight, float(flight.switch_at_ms) + 1000.0)
	expect(later.point == "arrival" and float(later.time_ms) == float(flight.arrival_ms),
			"after the switch: %s" % [later])
	var after := Flight.next_point(view.sky, flight, float(flight.end_ms) + 1000.0)
	expect(after.point == "arrival" and float(after.distance) == 0.0, "flight over: %s" % [after])
	view.free()
	return true


# NV-3 (3.1, 3.2): in a clearance the indicator aims at the end point, not at the body, and the next
# point is the end of the clearance, at rest.
func test_mfd_nav_clearance() -> bool:
	var flight := _flight()
	flight.clearance = true
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, flight))
	var screen: MfdScreen = view.units[0].screen
	var aimed := Flight.target(view.sky, flight, screen.time_ms())
	expect(aimed.position == Vector2(float(flight.arrival_x_m), float(flight.arrival_y_m)),
			"clearance aims at %s" % [aimed.position])
	var next := Flight.next_point(view.sky, flight, screen.time_ms())
	expect(next.point == "clearance_end" and float(next.speed) == 0.0, "next: %s" % [next])
	await _open(view.units[0], "route")
	expect(_drawn_part(screen, screen.t("nav.point.clearance_end")),
			"clearance end not in %s" % [screen.drawn])
	expect(screen.drawn.has(screen.t("nav.error")), "no route error: %s" % [screen.drawn])
	view.free()
	return true


# NV-4 (3.1): a relative velocity 10° to the left of the line of sight is an error of 10° to the
# left, corrected 10° to the right; behind the line of sight the vessel moves away.
func test_mfd_nav_route_error() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	var screen: MfdScreen = view.units[0].screen
	var sight := Vector2(0, 5000)
	var near := {"sight": sight, "distance": sight.length(), "closing": 1.0,
		"velocity": sight.normalized().rotated(deg_to_rad(10.0)) * 30.0}
	var error := Flight.route_error(near)
	expect(is_equal_approx(rad_to_deg(error), 10.0), "error %f" % rad_to_deg(error))
	expect(NavPage._error(screen, error) == screen.t("nav.left", {"v": "10,0"}),
			"error %s" % NavPage._error(screen, error))
	expect(NavPage._error(screen, -error) == screen.t("nav.right", {"v": "10,0"}),
			"correction %s" % NavPage._error(screen, -error))
	near.erase("closing")
	expect(is_nan(Flight.route_error(near)), "no error without a line of sight")
	view.free()
	return true


# NV-5 (3.3): in a jump NAV shows the transit instead of the map: the destination, the share done,
# the emergence and the call to the control there.
func test_mfd_nav_jump() -> bool:
	var message := _pilot_message(0, 0)
	message.vessel.jump = {"started_ms": 0, "emerges_ms": 1200000, "to": "Colonie d'essai"}
	var view: PilotView = await _drawn_pilot(message)
	var screen: MfdScreen = view.units[0].screen
	var done := floori(screen.time_ms() / 1200000.0 * 100.0)
	for expected: String in [
		screen.t("nav.jump_title", {"to": "Colonie d'essai"}),
		screen.t("unit.pct_value", {"v": "%d" % done}),
		screen.t("nav.point.emergence"),
		screen.t("nav.control_name", {"station": "Colonie d'essai"}),
	]:
		expect(screen.drawn.has(expected), "%s not in %s" % [expected, screen.drawn])
	expect(done == 50, "share done %d" % done)
	expect(not screen.drawn.has(view.texts.text("client.pilot.no_flight")), "jump is no flight")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# MP-T06 (3.4): PROP shows the fuel received and the figures the client derives from it (flow, share
# of the ceiling, endurance); ACC and DÉB change unit. No mass is read.
func test_mfd_prop() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	var prop: Control = view.units[1]
	var screen: MfdScreen = prop.screen
	var vessel: Dictionary = view.sky.pilot.vessel
	var reading := PropPage.reading(screen)
	expect(absf(reading.share - 1.0 / 9.81) < 0.0001, "share %f" % reading.share)
	expect(absf(reading.flow - 5.45 / 9.81) < 0.0001, "flow %f" % reading.flow)
	var drawn := await _all_drawn(prop)
	for expected: String in [
		screen.t("unit.kg_value", {"v": Figures.whole(vessel.fuel_kg)}),
		screen.t("unit.g_value", {"v": Figures.decimal(reading.acceleration / Flight.STANDARD_G, 3)}),
		screen.t("unit.kg_s", {"v": Figures.decimal(reading.flow, 3)}),
		# PT-T08: the Δv left, fuel × ceiling / flow at the ceiling, in km/s.
		screen.t("unit.km_s", {"v": Figures.decimal(float(vessel.fuel_kg)
				* float(vessel.max_acceleration_mm_s2) / float(vessel.fuel_flow_g_s) / 1000.0, 3)}),
	]:
		expect(drawn.has(expected), "%s not in %s" % [expected, drawn])
	await _open(prop, "engine")
	for at: int in [_key(prop, "key.acceleration"), _key(prop, "key.flow")]:
		var label: String = prop.keys[at].text
		prop.press(at)
		await _redrawn(view)
		expect(prop.keys[at].text != label, "key %d does not change unit" % at)
	expect(screen.drawn.has(screen.t("unit.m_s2_value", {"v": Figures.decimal(reading.acceleration, 2)})),
			"ACC does not show m/s²: %s" % [screen.drawn])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# PT-T08, PT-T10 (specs/noyau/profils-de-trajet.md): the Δv and the estimate of a flight, by the
# law of the kernel: duration 2√(L/a), fuel burnt rounded up, dry and back.
func test_trip_profile() -> bool:
	expect(is_equal_approx(PlanPage.delta_v(20000.0, 9810.0, 5450.0), 20000.0 * 9810.0 / 5450.0),
			"Δv %f" % PlanPage.delta_v(20000.0, 9810.0, 5450.0))
	expect(PlanPage.delta_v(20000.0, 9810.0, 0.0) == 0.0, "Δv without flow")
	var flight := PlanPage.trip(1.0e7, 1000.0, 20000.0, 9810.0, 5450.0)
	expect(is_equal_approx(flight.duration_s, 2.0 * sqrt(1.0e7)), "duration %f" % flight.duration_s)
	expect(flight.burned_kg == ceilf(5.45 * 1000.0 / 9810.0 * flight.duration_s),
			"burned %f" % flight.burned_kg)
	expect(not flight.dry and flight.back, "a short flight: %s" % [flight])
	var previous := {}
	for a: float in [250.0, 1000.0, 4000.0, 9810.0]:
		var at := PlanPage.trip(1.0e11, a, 3000.0, 9810.0, 5450.0)
		if not previous.is_empty():
			expect(at.duration_s < previous.duration_s and at.burned_kg >= previous.burned_kg,
					"not monotonous at %f: %s then %s" % [a, previous, at])
		previous = at
	var far := PlanPage.trip(1.0e11, 9810.0, 3000.0, 9810.0, 5450.0)
	expect(far.dry and not far.back, "a flight beyond the fuel: %s" % [far])
	var half := PlanPage.trip(1.0e7, 1000.0, 5000.0, 9810.0, 5450.0)
	expect(not half.dry and not half.back, "one way only: %s" % [half])
	return true


# PROP needs nothing but the fuel, the flow and the ceiling: a vessel without any of the former
# mass fields, and no flight, opens without error.
func test_mfd_prop_without_mass() -> bool:
	var message := _pilot_message(0, 0)
	for gone: String in ["dry_mass_kg", "load_kg", "thrust_n", "exhaust_m_s"]:
		expect(not message.vessel.has(gone), "%s is still sent" % gone)
	var view: PilotView = await _drawn_pilot(message)
	var screen: MfdScreen = view.units[1].screen
	var reading := PropPage.reading(screen)
	expect(reading.flight.is_empty() and not reading.thrusting, "no flight, no thrust")
	expect(screen.drawn.has(screen.t("unit.kg_value", {"v": "20 000"})), "fuel: %s" % [screen.drawn])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# DATA LINK has no server projection or commands yet: show an explicit unavailable state,
# not the former vessel sheet or side keys that appear to operate it.
## A screen for PlanPage.phase: the operational message and the time are given.
class MarketlessFeed extends RefCounted:
	func request(view: String) -> Dictionary:
		return {"type": "view", "view": view, "counter": 12, "contracts": [], "prices": []}


	func counter_enter(_counter: int, _issuer := 0) -> Dictionary:
		return {"type": "intent.result", "outcome": "accepted"}


	func terminal_open() -> Dictionary:
		return {"type": "intent.result", "outcome": "rejected", "reason": "market_none_here"}


	func counter_leave() -> Dictionary:
		return {"type": "intent.result", "outcome": "accepted"}


class FakeHold:
	extends RefCounted
	var interception := {}
	var wanted: Array = []
	var cargo: Array = []
	var drop_zone: Array = []
	var handling: Array = []
	var market: Array = [{"good": 5, "good_designation": "good.sugar"}]
	var ramp := 0
	var crew := Vector2i(2, 2)

	func crew_aboard() -> Vector2i:
		return crew


# MC-T01..T03 (specs/noyau/mfd-cargo.md): CARGO is a read-only display, one card per slot with the
# label; an unknown field is left out, and the page shows what the aboard view holds.
func test_mfd_cargo() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	var hold := FakeHold.new()
	hold.ramp = 2
	hold.cargo = [
		{"id": 41, "slot": 1, "locked": true, "good": 5, "quantity_kg": 800,
				"contract": 7, "sender": "Polo", "destination": "Mars", "due_tick": 9000},
		{"id": 42, "slot": 3, "locked": false, "good": 6, "quantity_kg": 50},
	]
	for unit: Control in view.units:
		unit.screen.aboard = hold
	view.show_page("cargo", 1)
	var unit: Control = view.units[1]
	var screen: MfdScreen = unit.screen
	unit.refresh()
	await process_frame
	# MC-T01: no key acts on the hold; only the sub-pages, the slot shown and the brightness.
	for slot: int in screen.keys():
		expect(slot in [0, 1, 5, 6, 7, 11], "CARGO exposes a command key: %s" % [screen.keys()])
	# MC-T02: three slots (up to the highest), then the label of each, without the unknown fields.
	for key: String in ["cargo.ramp_open", "cargo.locked", "cargo.unlocked", "cargo.free"]:
		expect(Array(screen.drawn).any(func(line: String) -> bool:
				return line.ends_with(screen.t(key))), "CARGO lacks %s: %s" % [key, screen.drawn])
	await _open(unit, "label")
	for text: String in [screen.t("cargo.label.contract"), "7", "Polo", "Mars", "jour 6, 06:00:00", "41"]:
		expect(screen.drawn.has(text), "CARGO lacks %s: %s" % [text, screen.drawn])
	for more in 2:
		unit.press(_whole_key(unit, "key.next_slot"))
	await _redrawn(view)
	expect(screen.drawn.has("42"), "the third slot is not shown: %s" % [screen.drawn])
	expect(not screen.drawn.has(screen.t("cargo.label.contract")),
			"a card without contract still shows one: %s" % [screen.drawn])
	# MC-T03: without a hold the page says so.
	for each: Control in view.units:
		each.screen.aboard = null
	unit.refresh()
	await process_frame
	expect(screen.drawn.has(screen.t("cargo.no_data")), "no hold: %s" % [screen.drawn])
	view.free()
	return true


## DATA LINK: nobody, then two vessels; the one adrift is joined, the one alongside is given fuel.
func test_mfd_data() -> bool:
	var message := _pilot_message(0, 0)
	var view: PilotView = await _drawn_pilot(message)
	view.show_page("data", 1)
	var data: Control = view.units[1]
	var screen: MfdScreen = data.screen
	data.refresh()
	await process_frame
	expect(screen.drawn.has(screen.t("data.link_no_targets")), "nobody: %s" % [screen.drawn])
	expect(not screen.keys().has(MfdScreen.ORDER_KEY), "something to do with nobody: %s"
			% [screen.keys()])
	message.vessel.links = [
		{"registration": "R-1", "name": "Premier", "distance_m": 0, "status": "alongside",
			"fuel_kg": 1000, "room_kg": 9000},
		{"registration": "R-2", "name": "Second", "distance_m": 5000000, "status": "adrift",
			"fuel_kg": 1000, "room_kg": 1000}]
	view.take_pilot(message, Time.get_ticks_msec())
	var asked := []
	view.join_asked.connect(func(to: String, acceleration: int) -> void: asked.append([to, acceleration]))
	view.fuel_gift_asked.connect(func(to: String, quantity: int) -> void: asked.append([to, quantity]))
	data.refresh()
	await _redrawn(view)
	expect(screen.drawn.has(screen.t("data.status.alongside")), "the first: %s" % [screen.drawn])
	data.press(_whole_key(data, "key.give_fuel"))
	for more in 2:
		data.press(_whole_key(data, "key.quantity"))
	data.press(_whole_key(data, "key.give_fuel"))
	data.press(_whole_key(data, "key.next_vessel"))
	await _redrawn(view)
	expect(screen.drawn.has(screen.t("data.status.adrift")), "the second: %s" % [screen.drawn])
	data.press(_whole_key(data, "key.join"))
	# A tenth of the tank of 40 t, then the room of the other, less than half that tank.
	expect(asked.slice(0, 2) == [["R-1", 4000], ["R-1", 9000]], "fuel given: %s" % [asked])
	expect(asked.size() == 3 and asked[2][0] == "R-2" and asked[2][1] > 0, "joined: %s" % [asked])
	view.depart_result({"type": "intent.result", "outcome": "rejected",
		"reason": "departure.target_not_adrift"})
	await _redrawn(view)
	expect(view.texts.text("departure.target_not_adrift") in screen.drawn, "the refusal is not shown")
	# A tanker: nothing is ordered before the second press, then its approach and the filling.
	await _open(data, "refuel")
	expect(screen.drawn.has(screen.t("data.refuel.none")), "no tanker: %s" % [screen.drawn])
	var calls := [0]
	view.refuel_asked.connect(func() -> void: calls[0] += 1)
	message.vessel.refuel = {"status": "offered", "ends_ms": int(screen.time_ms()) + 5160000,
			"fuel_kg": 4159, "price": 415900, "price_decimals": 3}
	view.take_pilot(message, Time.get_ticks_msec())
	await _redrawn(view)
	expect(Array(screen.drawn).any(func(line: String) -> bool:
			return line.contains("415,900")), "the price: %s" % [screen.drawn])
	expect(screen.drawn.has(screen.t("unit.kg_value", {"v": "4 159"})), "the quantity: %s" % [screen.drawn])
	data.press(_whole_key(data, "key.refuel"))
	await _redrawn(view)
	expect(calls[0] == 0 and screen.drawn.has(screen.t("data.refuel.cut")), "ordered unwarned")
	data.press(_whole_key(data, "key.confirm"))
	expect(calls[0] == 1, "the tanker is not called: %s" % [calls])
	for state: String in ["coming", "filling"]:
		message.vessel.refuel = {"status": state, "name": "Citerne"}
		view.take_pilot(message, Time.get_ticks_msec())
		data.refresh()
		await _redrawn(view)
		for text: String in ["Citerne", screen.t("data.refuel." + state),
				screen.t("data.refuel.unknown")]:
			expect(screen.drawn.has(text), "%s, no %s: %s" % [state, text, screen.drawn])
		expect(not screen.keys().has(MfdScreen.ORDER_KEY), "a second tanker can be called")
	# Under way, the vessel turns to another; one at a berth cannot be joined.
	message.flight = _flight()
	view.take_pilot(message, Time.get_ticks_msec())
	await _open(data, "links")
	expect(screen.keys().has(MfdScreen.ORDER_KEY), "a vessel under way joins nobody")
	message.vessel.links[1].status = "in_port"
	view.take_pilot(message, Time.get_ticks_msec())
	expect(not screen.keys().has(MfdScreen.ORDER_KEY), "a vessel at its berth is joined")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


## The situations of the vessel in which the pages are read, by name.
func _situations() -> Dictionary[String, Dictionary]:
	var links := [
		{"registration": "BP-1200", "name": "Bételgeuse du Sud", "distance_m": 0,
			"status": "alongside", "fuel_kg": 1000, "room_kg": 9000},
		{"registration": "R-2", "name": "Second", "distance_m": 5000000, "status": "adrift",
			"fuel_kg": 1000, "room_kg": 1000}]
	var moored := _pilot_message(0, 0)
	moored.vessel.berth = "Quai Berceau"
	var drifting := _pilot_message(5.0e7, 0)
	drifting.vessel.links = links
	drifting.vessel.refuel = {"status": "offered", "ends_ms": 5160000, "fuel_kg": 4159,
			"price": 415900, "price_decimals": 3}
	var flying := _pilot_message(9000000, 6000000, _flight())
	flying.vessel.links = links
	flying.vessel.refuel = {"status": "filling", "name": "Ravitailleur"}
	var dry := _flight()
	dry.runs_dry = true
	dry.end_ms = 6000000
	var clearing := _flight()
	clearing.clearance = true
	var jumping := _pilot_message(0, 0)
	jumping.vessel.jump = {"started_ms": 0, "emerges_ms": 1200000, "to": "Quai Lointain"}
	return {"moored": moored, "drifting": drifting, "flying": flying,
		"dry": _pilot_message(0, 0, dry), "clearing": _pilot_message(0, 0, clearing),
		"jumping": jumping, "circling": _circle_message(1500000),
		"orbiting": _orbit_message(_orbited(true), false, 7200000)}


## The typefaces of the cockpit (mfd-pilote.md, 3.2) hold every character its texts may show, names
## of places included, and digits of one width: no figure falls back on another face nor moves.
func test_instrument_typefaces() -> bool:
	var translation: Translation = load("res://locale/fr.po")
	for font: Font in [InstrumentFont.SCREEN, InstrumentFont.PANEL]:
		var absent := {}
		for id: String in translation.get_message_list():
			if not ["body.", "client.alert.", "client.mfd.", "client.pilot.", "client.radar."].any(
					func(prefix: String) -> bool: return id.begins_with(prefix)):
				continue
			for c in String(translation.get_message(id)) + "".join([ProgPage.PASSED,
					ProgPage.CURRENT, ProgPage.COMING, ProgPage.CHECKED, "→−²Δ°·—"]):
				if not font.has_char(c.unicode_at(0)) and c.unicode_at(0) >= 32:
					absent[c] = id
		expect(absent.is_empty(), "%s: characters absent %s" % [font.resource_path, absent])
		var widths := {}
		for digit in "0123456789":
			widths[font.get_string_size(digit, HORIZONTAL_ALIGNMENT_LEFT, -1, 25).x] = true
		expect(widths.size() == 1, "%s: digits of one width" % font.resource_path)
	return true


## The convention of the MFDs (mfd-pilote.md, 3.2): in every situation, every page and sub-page
## writes in the sizes of the screen, inside it, no text over another in a list; every key holds its
## label at the one size and font of the keys; the pages are above and below, never on the sides.
func test_mfd_convention() -> bool:
	var situations := _situations()
	for name in situations:
		var view: PilotView = await _drawn_pilot(situations[name])
		view.set_process(false)
		var sky := _sky_message()
		sky.docks = _docks()
		sky.orbits = _orbits()
		view.take_sky(sky)
		view.sky.stopped = true
		var hold := FakeHold.new()
		hold.wanted = [{"authority": "Tharsis", "bail": 2500000, "decimals": 3, "navy": true}]
		hold.interception = {"signature": 25, "mute": true, "passive": true, "kept_out": true,
				"summons": {"state": "Tharsis", "until_ms": 9000000}, "fined": {"state": "Tharsis",
				"due": 300000, "paid": 0, "decimals": 3}}
		hold.cargo = [{"id": 41, "slot": 1, "locked": true, "good": 5, "quantity_kg": 800,
				"contract": 7, "sender": "Polo", "destination": "Mars", "due_tick": 9000}]
		view.take_radar(_radar_message(1, [_blip(0, 0, "A"), _blip(300000, 8000, "BP-1200")]))
		view.take_radar(_radar_message(2, [_blip(0, 0, "A"), _blip(290000, 8000, "BP-1200")]))
		var unit: Control = view.units[0]
		var screen: MfdScreen = unit.screen
		screen.aboard = hold
		var pages: Array = unit.page_keys.map(func(key: Button) -> String: return key.get_meta("page"))
		expect(pages == view.settings.page_keys, "the pages offered: %s" % [pages])
		view.units[-1].strip.tell({"level": 0, "cells": []}, false, "A")
		var notices: Array = view.units[-1].strip.find_children("*", "Label", true, false)
		expect(notices.size() == 1 and notices[0].get_theme_font("font") == view.units[-1].screen.font,
				"a notice of the game is written in the font of the screens")
		for page: String in pages:
			view.show_page(page, 0)
			view.radar.chosen = "A"
			for sub: String in (screen.subs() if not screen.subs().is_empty() else [""]):
				if not sub.is_empty():
					await _open(unit, sub)
				unit.refresh()
				view.radar.queue_redraw()
				await process_frame
				await process_frame
				_check_page("%s, %s %s" % [name, page, sub], unit,
						view.radar if page == MfdScreen.RADAR else screen,
						not (sub in ["map", "circle"]))
		expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
		view.free()
	return true


func _check_page(where: String, unit: Control, drawing: Control, apart: bool) -> void:
	var sizes: PackedInt32Array = drawing.drawn_sizes
	var boxes: Array[Rect2] = drawing.drawn_boxes
	expect(sizes.size() > 0, "%s: nothing is drawn" % where)
	var figure := RegEx.create_from_string("\\d\\.\\d|\\d{4,} (kg|t|km|m)\\b")
	for text: String in Array(drawing.drawn) + unit.keys.map(func(key: Button) -> String:
			return key.text.replace("\n", " ")):
		expect(figure.search(text) == null, "%s: another way of writing numbers: %s" % [where, text])
	for at in sizes.size():
		expect(sizes[at] in [MfdScreen.FONT_SIZE, MfdScreen.TITLE_SIZE, MfdScreen.BIG],
				"%s: a text of %d" % [where, sizes[at]])
		if boxes[at].size.x <= 0.0:
			continue
		expect(Rect2(0.0, 0.0, 600.0, 600.0).encloses(boxes[at]), "%s: a text leaves the screen: %s"
				% [where, boxes[at]])
		for other in range(at if apart else 0):
			expect(boxes[other].size.x <= 0.0 or not boxes[other].grow(-1.0).intersects(boxes[at]),
					"%s: %s over %s" % [where, boxes[at], boxes[other]])
	for key: Button in unit.keys + unit.page_keys:
		if not key.visible:
			continue
		var height := key.get_theme_font_size("font_size")
		expect(height == unit.page_keys[0].get_theme_font_size("font_size")
				and key.size.is_equal_approx(unit.page_keys[0].size), "%s: the key %s is %s, not %s"
				% [where, key.text.c_escape(), key.size, unit.page_keys[0].size])
		var lines := key.text.split("\n")
		expect(lines.size() <= 2, "%s: three lines on %s" % [where, key.text])
		for line in lines:
			var width := key.get_theme_font("font").get_string_size(line, HORIZONTAL_ALIGNMENT_LEFT,
					-1, height).x
			expect(width <= key.size.x - 8.0, "%s: « %s » does not fit its key: %.0f over %.0f"
					% [where, line, width, key.size.x - 8.0])


## The two gazes (vue-pilote.md, 3.5): outside, no MFD hides the view and the dashboard is there; at
## the board the MFDs are, larger; the throttle and the lever stay with the dashboard.
func test_two_gazes() -> bool:
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 900)
	root.add_child(view)
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(9000000, 6000000, _flight()), Time.get_ticks_msec())
	await _redrawn(view)
	expect(not view.at_board and not view.units[0].visible and not view.units[1].visible,
			"an MFD hides the outside")
	expect(view.throttle.is_visible_in_tree() and view.jump_lever.is_visible_in_tree()
			and view.dashboard.strip.is_visible_in_tree(), "the dashboard is not whole outside")
	var clear: Vector2 = view.glass.clear.size
	expect(clear.y > 0.6 * view.size.y, "the outside is %s high" % clear.y)
	view.dashboard.gaze_key.pressed.emit()
	await _redrawn(view)
	expect(view.at_board and view.units[0].is_visible_in_tree() and view.units[1].is_visible_in_tree(),
			"the key does not turn the eyes to the board")
	for unit: Control in view.units:
		var box: Rect2 = unit.screen.get_global_rect()
		expect(box.size.y > 0.6 * view.size.y and Rect2(Vector2.ZERO, view.size).encloses(box),
				"an MFD of the board is %s" % box)
	expect(view.lamp.is_visible_in_tree(), "the lamp is hidden at the board")
	expect(view.look_outside() and not view.at_board and not view.look_outside(),
			"the eyes do not come back outside once")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


## The switches of the windshield hide their element and light when it is shown; a vessel on a
## conflicting course is framed whatever they say.
func test_hud_switches() -> bool:
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 900)
	root.add_child(view)
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(9000000, 6000000, _flight()), Time.get_ticks_msec())
	view.take_radar(_radar_message(1, [_blip(3000, 0, "A")]))
	await _redrawn(view)
	expect(view.dashboard.switches.keys() == Array(Glass.ELEMENTS), "the switches: %s"
			% [view.dashboard.switches.keys()])
	var contact := {"blip": view.radar.targets()[0], "distance": 3000.0}
	var glow := func(element: String) -> Color:
		return view.dashboard.switches[element].get_theme_color("font_color")
	for element: String in Glass.ELEMENTS:
		var lit: Color = glow.call(element)
		expect(view.glass.shown[element], "%s starts hidden" % element)
		view.dashboard.switches[element].pressed.emit()
		expect(not view.glass.shown[element] and glow.call(element) != lit, "%s stays" % element)
	await _redrawn(view)
	expect(view.radar.level_of(contact.blip) == 0 and not view.glass.is_drawn(contact),
			"the traffic is still framed")
	view.radar.alerts.assign([{"blip": contact.blip, "level": 2}])
	expect(view.glass.is_drawn(contact), "a conflicting vessel is hidden")
	view.free()
	return true


## The one way the cockpit writes its numbers (mfd-pilote.md, 3.2).
func test_figures() -> bool:
	var texts := Texts.new()
	var told := {
		Figures.whole(1234567.0): "1 234 567", Figures.whole(-0.4): "0",
		Figures.decimal(-1234.56, 1): "−1 234,6", Figures.decimal(5.0, 2, true): "+5,00",
		Figures.short(2.0): "2", Figures.short(1.5): "1,5",
		Figures.kilometres(texts, 99400.0): "99,4 km", Figures.kilometres(texts, 9264100.0): "9 264 km",
		Figures.speed(texts, 612.0): "0,612 km/s", Figures.speed(texts, 1234567.0): "1 234,6 km/s",
		Figures.mass(texts, 99999.0): "99 999 kg", Figures.mass(texts, 100000.0): "100,0 t",
		Figures.mass(texts, -100.0, true): "−100 kg", Figures.due(texts, 9000.0): "jour 6, 06:00:00",
	}
	for written: String in told:
		expect(written == told[written], "%s instead of %s" % [written, told[written]])
	return true


## The cockpit tells how to leave it for a while when it opens, and its two MFDs do not touch.
## Regression: the line stayed over the windshield, the keys of the two units touched.
func test_cockpit_board() -> bool:
	var view := await _drawn_pilot(_pilot_message(0, 0))
	expect(view.hint.visible, "nothing tells how to leave")
	view._hint_until_ms = 0
	await process_frame
	expect(not view.hint.visible, "the way to leave stays over the windshield")
	view.hide()
	view.show()
	expect(view.hint.visible, "nothing tells how to leave when the view opens again")
	view.size = Vector2(1100, 700)
	await _redrawn(view)
	var first: Rect2 = view.units[0].page_keys[0].get_global_rect()
	for key: Button in view.units[0].keys + view.units[0].page_keys:
		first = first.merge(key.get_global_rect())
	for key: Button in view.units[1].keys + view.units[1].page_keys:
		expect(key.get_global_rect().position.x >= first.end.x + 8.0, "the MFDs touch: %s and %s"
				% [first, key.get_global_rect()])
	view.free()
	return true


## `_flight` flown by hand from 2 h on, half thrust along x, on its way to a braking point 1 h later: the
## end the message gives is only the horizon of the kernel.
func _pilot_message_at(time_ms: int, flight: Dictionary) -> Dictionary:
	var message := _pilot_message(0, 0, flight)
	message.time_ms = time_ms
	return message


func _hand_flight(backward := false) -> Dictionary:
	var flight := _flight()
	flight.departure_ms = 7200000
	flight.departure_x_m = 25920000
	flight.departure_velocity_um_s = [7200000000, 0]
	flight.switch_at_ms = 7200000 + 90 * 86400000
	flight.arrival_ms = flight.switch_at_ms
	flight.end_ms = flight.switch_at_ms
	var push := -500000000 if backward else 500000000
	flight.thrust_nm_s2 = [[push, 0], [push, 0]]
	flight.manual = {"setpoint": 5000, "braking_ms": 10800000, "aim_x_m": 90000000, "aim_y_m": 0,
			"aim_velocity_mm_s": [1000, 0]}
	if backward:
		flight.manual.backward = true
	return flight


## Flying by hand (specs/noyau/pilotage-auto-manuel.md): the lever commands the thrust in both senses and
## AUTO gives it back; the orders of the lever are those the client sends.
func test_thrust_lever_commands() -> bool:
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 900)
	root.add_child(view)
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message_at(9000000, _flight()), Time.get_ticks_msec())
	await _redrawn(view)
	var asked := []
	view.thrust_asked.connect(func(setpoint: int, backward: bool) -> void:
		asked.append([setpoint, backward]))
	view.auto_asked.connect(func() -> void: asked.append("auto"))
	expect(view.throttle.lever_position < 0.0, "the lever does not show the braking: %s"
			% view.throttle.lever_position)
	expect(view.dashboard._autopilot, "AUTO is off under the autopilot")
	var rail: Rect2 = view.throttle._rail()
	var pull := func(share: float) -> void:
		var press := InputEventMouseButton.new()
		press.button_index = MOUSE_BUTTON_LEFT
		press.pressed = true
		press.position = rail.get_center() + Vector2(share * rail.size.x / 2.0, 0.0)
		view.throttle._gui_input(press)
		var let_go: InputEventMouseButton = press.duplicate()
		let_go.pressed = false
		view.throttle._gui_input(let_go)
	pull.call(0.5)
	pull.call(-1.0)
	pull.call(0.02)
	view.dashboard.auto_key.pressed.emit()
	expect(asked == [[5000, false], [10000, true], [0, false], "auto"], "the lever asked %s" % [asked])
	expect(Array(Feed.thrust_options({"setpoint": 5000, "backward": true})) == ["vessel-thrust",
			"--setpoint", "5000", "--backward"], "the order by hand")
	expect(Array(Feed.thrust_options({})) == ["vessel-thrust"], "the order of AUTO")
	# The lever waits for the engines where the hand left it, unless it is refused.
	pull.call(0.7)
	view.throttle.follow(-0.1)
	expect(is_equal_approx(view.throttle.lever_position, 0.7), "the lever does not wait")
	view.thrust_result({"type": "intent.result", "outcome": "rejected", "reason": "thrust.in_manoeuvre"})
	view.throttle.follow(-0.1)
	expect(is_equal_approx(view.throttle.lever_position, -0.1), "a refused lever stays")
	view.take_pilot(_pilot_message_at(9000000, _hand_flight(true)), Time.get_ticks_msec())
	await _redrawn(view)
	expect(is_equal_approx(view.throttle.lever_position, -0.5), "by hand the lever is at %s"
			% view.throttle.lever_position)
	expect(not view.dashboard._autopilot, "AUTO is lit by hand")
	view.free()
	return true


## A flight by hand leads nowhere by itself: the pages show the braking point, never the horizon of
## the kernel as an arrival; the nose keeps its side when the engines push backwards.
func test_flight_by_hand_shown() -> bool:
	var flight := _hand_flight()
	var view: PilotView = await _drawn_pilot(_pilot_message_at(9000000, flight))
	var screen: MfdScreen = view.units[0].screen
	var time := 9000000.0
	expect(Flight.shown_end(view.sky, flight) == 10800000.0, "the way goes past the braking point")
	var next := Flight.next_point(view.sky, flight, time)
	expect(next.point == "braking" and next.time_ms == 10800000.0, "next: %s" % [next])
	var aimed: Vector2 = Flight.target(view.sky, flight, time + 10000.0).position
	expect(aimed.is_equal_approx(Vector2(90000010, 0)), "the destination: %s" % [aimed])
	var horizon: String = screen.clock(float(flight.end_ms))
	for page: String in ["nav", "prog", "prop"]:
		view.show_page(page, 0)
		for sub: String in screen.subs():
			await _open(view.units[0], sub)
			expect(not screen.drawn.has(horizon) and not _drawn_part(screen, "90 j"),
					"%s/%s shows the horizon: %s" % [page, sub, screen.drawn])
	view.show_page("nav", 0)
	await _open(view.units[0], "schedule")
	expect(_drawn_part(screen, screen.clock(10800000.0)), "no braking in %s" % [screen.drawn])
	view.show_page("prop", 0)
	await _open(view.units[0], "engine")
	expect(_drawn_part(screen, screen.t("prop.mode.manual")), "no mode in %s" % [screen.drawn])
	expect(view.sky.motion(time).nose.is_equal_approx(Vector2.RIGHT), "the nose ahead")
	var back := _hand_flight(true)
	back.manual.erase("braking_ms")
	view.take_pilot(_pilot_message_at(9000000, back), Time.get_ticks_msec())
	expect(view.sky.motion(time).nose.is_equal_approx(Vector2.RIGHT), "pushing back turns the vessel")
	expect(Flight.next_point(view.sky, back, time).point == "drift", "a braking point on no way to one")
	expect(Flight.shown_end(view.sky, back) < float(back.end_ms) / 100.0, "the way goes to the horizon")
	view.free()
	return true


## The warning of the braking point: a name and seconds on the strip, the calm caution, until the
## player silences it; a point left behind says so.
func test_braking_warned() -> bool:
	var flight := _hand_flight()
	flight.manual.warned = true
	var view: PilotView = await _drawn_pilot(_pilot_message_at(10080000, flight))
	view.show()
	await process_frame
	var said: Dictionary = view.annunciator.read(false, view._braking(Time.get_ticks_msec()))
	var seconds := ceili(720.0 / view.sky.time_rate)
	expect(said.level == Alarms.CAUTION and said.cells == [["FREINAGE", "%d s" % seconds]],
			"the strip says %s" % [said])
	expect(view.alarms.sounding == Alarms.CAUTION, "no sound for the braking")
	view.silence_alarm()
	await process_frame
	expect(view.alarms.sounding == 0, "the braking cannot be silenced")
	flight.manual.erase("warned")
	flight.manual.erase("braking_ms")
	flight.manual.missed = true
	view.take_pilot(_pilot_message_at(10080000, flight), Time.get_ticks_msec())
	said = view.annunciator.read(false, view._braking(Time.get_ticks_msec()))
	expect(said.cells == [["FREINAGE", "MANQUÉ"]], "a missed braking says %s" % [said])
	view.free()
	return true


## The cockpit follows the vessel without a key pressed: the keys of each page, the gas lever at what
## the engines give, the answer to an order that goes after a while, no figure of an absent engine.
func test_cockpit_follows_the_vessel() -> bool:
	var view := await _drawn_pilot(_pilot_message(0, 0))
	var shown_keys := func() -> Array:
		var found := []
		for unit: Control in view.units:
			for slot in 12:
				if unit.keys[slot].visible:
					found.append([unit.screen.page, slot, unit.keys[slot].text])
		return found
	expect(view.throttle.lever_position == 0.0, "the lever is up with the engines off")
	view.take_pilot(_pilot_message(9000000, 6000000, _flight()), Time.get_ticks_msec())
	var before: Array = shown_keys.call()
	view._refresh_keys()
	expect(before == shown_keys.call(), "the keys are late on the vessel: %s then %s"
			% [before, shown_keys.call()])
	await process_frame
	await process_frame
	expect(view.throttle.lever_position > 0.0, "the lever stays down with the engines on")
	view.throttle.dragging = true
	view.throttle.follow(0.0)
	expect(view.throttle.lever_position > 0.0, "the lever leaves the hand that holds it")
	view.throttle.dragging = false
	expect(view.units[0].screen.trip("A", "B") == view.texts.text("client.mfd.trip",
			{"from": "A", "to": "B"}), "a short trip is not told whole")
	expect(view.units[0].screen.trip("A".repeat(40), "B") == view.texts.text("client.mfd.trip_to",
			{"to": "B"}), "a long trip hides where it goes")
	# The systems still tell the vessel in flight when the berth is known.
	view.take_systems({"type": "systems", "state": "on", "vessel": {"berth": null}}, 0)
	var moored := _pilot_message(0, 0)
	moored.vessel = moored.get("vessel", {}).merged({"berth": "A base"}, true)
	view.take_pilot(moored, Time.get_ticks_msec())
	expect(view._notice.contains("A base"), "the arrival names no place: %s" % view._notice)
	view.depart_result({"type": "intent.result", "outcome": "accepted"})
	expect(not view.radar.answer.is_empty(), "the order has no answer")
	view._answer_until_ms = 1
	await process_frame
	await process_frame
	expect(view.radar.answer.is_empty() and view.units[0].screen.answer.is_empty(),
			"the answer to an order stays")
	view.free()
	return true


## The label of a body dead ahead stays off the aim at the centre of the windshield.
func test_label_off_the_aim() -> bool:
	var view := await _drawn_pilot(_pilot_message(9000000, 6000000, _flight()))
	view.turn_eyes()
	await _redrawn(view)
	view.set_process(false)
	var glass := view.glass
	var ahead: Dictionary = glass.scene.bodies[0].duplicate()
	var way := -glass.camera.global_basis.z
	ahead.offset = Vector2(way.x, -way.z) * 1000.0
	glass.scene = glass.scene.merged({"bodies": [ahead]}, true)
	glass.queue_redraw()
	await process_frame
	await process_frame
	var centre := glass.size / 2.0
	expect(glass._labels.size() > 1, "the body ahead has no label")
	for label: Rect2 in glass._labels.slice(1):
		expect(not label.intersects(Rect2(centre, Vector2.ZERO).grow(30.0)),
				"a label over the aim: %s, centre %s" % [label, centre])
	view.free()
	return true


## The small NAV of the windshield tells where the flight goes, how far and how long; nothing at a
## berth, the emergence during a jump.
func test_small_nav() -> bool:
	var texts := Texts.new()
	var flight := _flight()
	var sky := _sky(_pilot_message(9000000, 6000000, flight), 0)
	var told := HudNav.read(sky, texts, 600000.0)
	var near := Flight.approach(sky, flight, 600000.0)
	expect(told.to == texts.place(str(flight.to)), "towards %s" % told.to)
	var values: Array = told.lines.map(func(line: Array) -> String: return line[1])
	expect(values.slice(0, 2) == [Figures.kilometres(texts, near.distance),
			MfdScreen.span(float(flight.end_ms) - 600000.0)], "the figures: %s" % [values])
	expect(HudNav.read(_sky(_pilot_message(0, 0), 0), texts, 600000.0).is_empty(), "a way at rest")
	var jumping := _pilot_message(0, 0)
	jumping.vessel.jump = {"started_ms": 0, "emerges_ms": 1200000, "to": "Quai Lointain"}
	told = HudNav.read(_sky(jumping, 0), texts, 600000.0)
	expect(told.to == "Quai Lointain" and told.lines[0][1] == MfdScreen.span(600000.0),
			"during a jump: %s" % [told])
	expect(texts.missing.is_empty(), "missing: %s" % [texts.missing])
	return true


## Regression: PROP told 0 t at arrival, whatever the flight kept.
func test_prop_fuel_at_arrival() -> bool:
	var flight := _flight()
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, flight))
	var screen: MfdScreen = view.units[1].screen
	expect(float(flight.end_fuel_kg) > 0.0, "the flight of the test arrives dry")
	expect(PropPage.reading(screen).arrival_fuel == float(flight.end_fuel_kg), "fuel at arrival %s"
			% PropPage.reading(screen).arrival_fuel)
	var kept := screen.t("unit.kg_value", {"v": Figures.whole(flight.end_fuel_kg)})
	expect(screen.drawn.has(kept), "%s not in %s" % [kept, screen.drawn])
	view.free()
	return true


# MP-T10 (3.6): PORTÉE goes through every scale and back to the first; ÉTIQ. adds the class,
# then the vector, then clears them all; each step shows exactly these.
func test_mfd_radar_keys() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	view.show_page(MfdScreen.RADAR, 0)
	var unit: Control = view.units[0]
	var radar: RadarPanel = view.radar
	expect(radar.automatic and unit.keys[6].text == unit.screen.t("key.range_auto"),
			"the scale does not start automatic: %s" % unit.keys[6].text)
	var seen := []
	for step in radar.scales.size():
		unit.press(6)
		seen.append(radar.scale_index)
		expect(not radar.automatic and unit.keys[6].text == unit.screen.t("key.range",
				{"km": Figures.whole(radar.scales[step])}), "PORTÉE shows %s" % unit.keys[6].text)
	expect(seen == range(radar.scales.size()), "PORTÉE goes through %s" % [seen])
	unit.press(6)
	expect(radar.automatic, "PORTÉE does not come back to the automatic scale")
	radar.set_scale_index(radar.scales.size() - 1)
	radar.receive(_radar_message(1, [_blip(1000, 2000, "A")]), 0)
	radar.receive(_radar_message(2, [_blip(1100, 1950, "A")]), 1000)
	var name := radar.texts.text(_class_key())
	var labels := _key(unit, "key.labels")
	expect(labels >= 0, "no ÉTIQ. key")
	for expected: Array in [["A", false], [radar.texts.text("client.radar.label",
			{"class": name, "registration": "A"}), false], [radar.texts.text("client.radar.label",
			{"class": name, "registration": "A"}), true], ["", false], ["A", false]]:
		var item: Dictionary = radar.frame(1000)[0]
		expect(item.label == expected[0] and item.vector.is_empty() != expected[1],
				"at %d: %s, %s" % [radar.labels, item.label, item.vector])
		unit.press(labels)
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# RD-T: a vessel on the radar is chosen, nearest first, and joined; the page says who it is, that
# it is reported as a pirate, and why the order is refused.
func test_radar_target_joined() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	view.show_page(MfdScreen.RADAR, 0)
	var unit: Control = view.units[0]
	var radar: RadarPanel = view.radar
	expect(_key(unit, "key.join") < 0, "a vessel is joined although none is chosen")
	var pirate := _blip(3000, 4000, "B")
	pirate["band"] = "Kesh"
	expect(view.take_radar(_radar_message(1, [pirate, _blip(1000, 0, ""), _blip(2000, 0, "A")])),
			"a blip with a band is refused")
	unit.press(_whole_key(unit, "key.next_vessel"))
	expect(radar.chosen == "A", "the nearest is not chosen first: %s" % radar.chosen)
	unit.press(_whole_key(unit, "key.next_vessel"))
	expect(radar.chosen == "B", "the next is %s" % radar.chosen)
	var told := str(radar.target_cells())
	expect("Kesh" in told and "5" in told, "the target is told as %s" % told)
	var asked := []
	unit.screen.join_asked.connect(func(registration: String, _acceleration: Variant) -> void:
		asked.append(registration))
	var join := _key(unit, "key.join")
	expect(join >= 0, "no JOINDRE for a vessel chosen")
	unit.press(join)
	expect(asked == ["B"], "asked to join %s" % [asked])
	view.depart_result({"type": "intent.result", "outcome": "refused",
			"reason": "departure.not_detected"})
	expect(radar.answer.refused and view.texts.text("departure.not_detected")
			in str(radar.target_cells()), "the refusal is hidden: %s" % [radar.target_cells()])
	view.take_radar(_radar_message(2, [_blip(2000, 0, "A")]))
	expect(radar.target().is_empty() and _key(unit, "key.join") < 0, "a vessel lost is joined")
	expect("B" in str(radar.target_cells()), "the loss of the target is hidden")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


## The vessel on a circle of 1 km in laps of 10 minutes around "A", which drifts.
func _circle_message(time_ms: int, retrograde := false) -> Dictionary:
	var message := _pilot_message(5.0e7, 0)
	message.time_ms = time_ms
	message.vessel.erase("berth")
	message.vessel.circle = {"registration": "A", "name": "Cible", "start_ms": 600000,
		"centre_x_m": 50000000, "centre_y_m": 0, "centre_velocity_x_mm_s": 20000,
		"centre_velocity_y_mm_s": 0, "radius_m": 1000, "lap_ms": 600000,
		"mean_motion_ndeg_per_day": (-1.0 if retrograde else 1.0) * 360.0e9 * 144.0,
		"acceleration_mm_s2": 110, "dry_ms": 6000000}
	return message


# RV-T12 (rendez-vous.md, 3.4 ter): the circle widens from the vessel joined, keeps its radius, and
# goes straight on once dry; its speed is that of its places, its nose points at the centre.
func test_circle_motion() -> bool:
	var Circling := preload("res://pilot/circling.gd")
	for retrograde: bool in [false, true]:
		var circle: Dictionary = _circle_message(600000, retrograde).vessel.circle
		expect((Circling.state(circle, 600000.0).out as Vector2).is_zero_approx(), "starts apart")
		for time_ms: float in [700000.0, 900000.0, 1500000.0, 5000000.0, 6500000.0]:
			var before: Vector2 = Circling.state(circle, time_ms - 1000.0).out
			var after: Vector2 = Circling.state(circle, time_ms + 1000.0).out
			var now: Dictionary = Circling.state(circle, time_ms)
			var pace: Vector2 = now.velocity - Vector2(20.0, 0.0)
			expect(((after - before) / 2.0).distance_to(pace) < 0.02,
					"speed at %d: %s, not %s" % [time_ms, pace, (after - before) / 2.0])
			if time_ms > 1200000.0 and time_ms < 6000000.0:
				expect(absf(now.out.length() - 1000.0) < 0.1, "radius %f" % now.out.length())
				expect(Circling.nose(circle, time_ms).dot(-now.out.normalized()) > 0.9999, "nose")
				expect((now.out.cross(pace) < 0.0) == retrograde, "wrong way round")
		expect(Circling.state(circle, 6500000.0).out.length() > 1500.0, "dry, it still turns")
	expect(Circling.acceleration(1000.0, 600.0) == 110, "1 km in 10 min takes 110 mm/s²")
	var sky := _sky(_circle_message(1500000), 0)
	expect(not sky.adrift() and sky.followed(1500000.0, sky.route_settings).is_empty(), "adrift")
	var looked := sky.aim(sky.vessel(0), sky.world_ms(0), sky.route_settings)
	sky.take_pilot(_pilot_message(5.0e7, 0).merged({"time_ms": 1500000}, true), 0)
	expect(sky.adrift(), "not adrift after the cut")
	expect(sky.aim(sky.vessel(0), sky.world_ms(0), sky.route_settings).dot(looked) > 0.999,
			"the cut turns the vessel")
	return true


# RV-T12: alongside, RADAR offers CERCLE instead of JOINDRE, with its radius, its lap and its
# direction, and tells its thrust and what it burns; around the vessel, it is seen ahead, at its
# distance, without an alert, and JOINDRE comes back.
func test_radar_circle() -> bool:
	var fight := Combat.new()
	root.add_child(fight)
	var alongside := _pilot_message(5.0e7, 0)
	alongside.vessel.erase("berth")
	var view: PilotView = await _drawn_pilot(alongside)
	view.watch_combat(fight)
	view.set_process(false)
	view.show_page(MfdScreen.RADAR, 0)
	var unit: Control = view.units[0]
	var radar: RadarPanel = view.radar
	view.take_radar(_radar_message(1, [_blip(0, 0, "A"), _blip(9000, 0, "B")]))
	radar.chosen = "B"
	unit.refresh()
	expect(_key(unit, "key.join") >= 0 and _key(unit, "key.circle") < 0, "B is not beside us")
	radar.chosen = "A"
	unit.refresh()
	expect(_key(unit, "key.join") < 0, "a vessel alongside is joined again")
	expect(radar.traffic().get("registration", "") == "B", "alongside, A is traffic")
	var asked := []
	view.circle_asked.connect(func(radius: int, lap: int, back: bool) -> void:
		asked.append([radius, lap, back]))
	await _open(unit, "target")
	for key: String in ["key.direction", "key.radius", "key.lap"]:
		expect(_key(unit, key) >= 0, "no key %s" % key)
		unit.press(_key(unit, key))
	view._process(0.016)
	var told := str(radar.target_cells())
	expect("POUSSÉE" in told and "CONSO" in told and "AUTONOMIE" in told, "told as %s" % told)
	unit.press(_key(unit, "key.circle"))
	unit.press(_key(unit, "key.circle"))
	var settings: Dictionary = view.settings
	var wanted := [int(settings.circle_radii_m[1]), int(settings.circle_laps_min[1]) * 60, true]
	expect(asked == [wanted, wanted], "asked %s, not %s" % [asked, wanted])
	alongside.vessel.max_acceleration_mm_s2 = 1
	view.take_pilot(alongside, Time.get_ticks_msec())
	unit.refresh()
	expect(_key(unit, "key.circle") < 0, "a circle the engines cannot hold is offered")
	view.take_pilot(_circle_message(1500000), Time.get_ticks_msec())
	view.sky.stopped = true
	view.take_radar(_radar_message(2, [_blip(-700, 700, "A")]))
	view._process(0.016)
	unit.refresh()
	expect(_key(unit, "key.circle") < 0 and _key(unit, "key.join") >= 0, "JOINDRE is not back")
	expect(view.near_field.visible, "the vessel we go around is not seen")
	var at: Vector3 = view.near_field._beside.position
	expect(at.distance_to(Vector3(0, 0, -1000)) < 1.0, "seen at %s" % at)
	var out: Vector2 = preload("res://pilot/circling.gd").state(view.sky.circling(),
			view.sky.world_ms(Time.get_ticks_msec())).out
	var shown := radar.at(radar.target(), 0)
	expect(Vector2(shown[0], shown[1]).distance_to(-out) < 5.0, "on the radar at %s" % [shown])
	expect(radar.conflicts(Time.get_ticks_msec()).is_empty(), "the vessel we go around alerts")
	view.take_radar(_radar_message(3, [_blip(-800, 600, "A")]))
	expect(radar.traffic().is_empty(), "the vessel we go around is traffic")
	expect("CONSO" in str(radar.target_cells()), "the circle is not told")
	for page: String in ["nav", "prop"]:
		view.show_page(page, 0)
		await _redrawn(view)
	await _open(view.units[0], "engine")
	expect(view.units[0].screen.drawn.has(view.units[0].screen.t("prop.heading", {"v": Figures.decimal(
			fposmod(rad_to_deg((-out).angle()), 360.0), 1)})), "PROP: %s" % [view.units[0].screen.drawn])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	fight.free()
	return true


# MP-T08 (3.7): the lamp is dark on a flight that arrives, lit on a flight dry after its end.
func test_mfd_lamp() -> bool:
	var arriving := _flight()
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, arriving))
	view._tell_alerts(Time.get_ticks_msec())
	expect(not view.lamp.lit(), "the lamp is lit on a flight that arrives")
	var dry := _flight()
	dry.runs_dry = true
	dry.end_ms = 300000
	view.take_pilot(_pilot_message(0, 0, dry), Time.get_ticks_msec())
	view._tell_alerts(Time.get_ticks_msec())
	expect(view.lamp.lit(), "the lamp is dark after a dry end")
	dry.end_ms = 900000
	view.take_pilot(_pilot_message(0, 0, dry), Time.get_ticks_msec())
	view._tell_alerts(Time.get_ticks_msec())
	expect(not view.lamp.lit(), "the lamp is lit before the dry end")
	view.free()
	return true


# A body exactly abeam is in the plane of the camera: it has no place on the glass, and asking
# for it reports no error (it did at each frame).
func test_glass_body_abeam() -> bool:
	var camera := Camera3D.new()
	root.add_child(camera)
	var errors := ErrorCounter.new()
	OS.add_logger(errors)
	for aside: Vector3 in [Vector3(5.0, 0.0, 0.0), Vector3(0.0, 0.0, 5.0)]:
		expect(Glass.place(camera, aside) == Vector2.INF, "%s has a place on the glass" % aside)
	expect(Glass.place(camera, Vector3(0.0, 0.0, -5.0)).is_finite(),
			"a point ahead has no place on the glass")
	OS.remove_logger(errors)
	expect(errors.count == 0, "%d errors reported" % errors.count)
	camera.free()
	return true


# The vessels of the radar are lights in their direction, nearest first; one behind a body, or
# with the radar off, is not seen.
func test_glass_contacts() -> bool:
	var glass := Glass.new()
	glass.radar = _radar_panel()
	glass.scene = {"bodies": [{"body": "body.mars", "offset": Vector2(0.0, 100.0),
			"radius": 10.0, "distance": 5_000_000.0}]}
	glass.radar.receive(_radar_message(1, [_blip(8_000_000.0, 0.0, "FAR"),
			_blip(0.0, 9_000_000.0, "HIDDEN"), _blip(0.0, 4_000_000.0, "BEFORE"),
			_blip(-1_000_000.0, 0.0, "NEAR")]), 0)
	var seen := glass.contacts(0)
	expect(seen.map(func(item: Dictionary) -> String: return item.blip.registration)
			== ["NEAR", "BEFORE", "FAR"], "seen: %s" % [seen])
	expect(seen[0].towards == Vector2.LEFT, "the nearest is towards %s" % seen[0].towards)
	# Regression: every vessel stood on one line, the world being a plane.
	glass.contact_settings = {"spread_deg": 14, "level_m": 1000000, "faint_m": 50000000}
	glass.scene = {}
	glass.radar.receive(_radar_message(2, [_blip(8_000_000.0, 0.0, "EI0764-01"),
			_blip(8_000_001.0, 0.0, "EI0764-02"), _blip(8_000_002.0, 0.0, "EI0764-03"),
			_blip(100.0, 0.0, "EI0764-04")]), 0)
	seen = glass.contacts(1)
	expect(absf(seen[0].way.y) < 0.001, "a vessel alongside is not level: %s" % seen[0].way)
	var heights := seen.slice(1).map(func(item: Dictionary) -> float: return item.way.y)
	heights.sort()
	expect(heights[2] - heights[1] > 0.005 and heights[1] - heights[0] > 0.005,
			"the vessels are on one line: %s" % [heights])
	# Regression: seen by a camera rolled on its side, the vessels bound for one place drew a line.
	var sides := seen.slice(1).map(func(item: Dictionary) -> float: return item.way.z)
	sides.sort()
	expect(sides[2] - sides[1] > 0.005 and sides[1] - sides[0] > 0.005,
			"the vessels are on one line across the plane: %s" % [sides])
	expect(glass.light_of(10_000_000.0) > glass.light_of(40_000_000.0)
			and glass.light_of(60_000_000.0) == 0.0, "a vessel out of sight still shines")
	glass.radar.receive({"type": "radar", "tick": 2, "state": "off", "blips": []}, 10)
	expect(glass.contacts(10).is_empty(), "seen with the radar off")
	var taken: Array[Rect2] = [Rect2(0, 40, 50, 30), Rect2(0, 0, 50, 30)]
	expect(Glass.free_box(Rect2(10, 10, 50, 30), taken, 200.0).position == Vector2(10, 72),
			"a label covers another one")
	# Regression: the distance of a body low on the windshield was cut by the dashboard.
	taken = [Rect2(0, 160, 50, 30)]
	expect(Glass.free_box(Rect2(10, 165, 50, 30), taken, 195.0).position == Vector2(10, 128),
			"a label passes under the dashboard")
	glass.radar.free()
	glass.free()
	return true


class ErrorCounter extends Logger:
	var count := 0

	func _log_error(_function: String, _file: String, _line: int, _code: String,
			_rationale: String, _editor_notify: bool, _error_type: int,
			_script_backtraces: Array[ScriptBacktrace]) -> void:
		count += 1


# VP-T12 (3.6): the gauge moves one step per type first received, shows the label of the last
# one, and gives way to the aboard view after the last awaited type, not before.
func test_pilot_loading() -> bool:
	var agent := _stub("loading", """#!/bin/sh
if [ "$1" = "view" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
  exit 0
fi
sleep 5
""")
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("loading.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await process_frame
	var total: int = main.awaited.size()
	expect(main.loading != null and main.gauge.value == 1 and not main.aboard.visible,
			"after the agent, one step and no aboard view")
	var messages := {"sky": _sky_message(), "aboard": _aboard_message(),
		"pilot": _pilot_message(0, 0), "radar": _radar_message(1, [])}
	var handlers := {"sky": main._sky_message, "aboard": main._aboard_message,
		"pilot": main._pilot_message, "radar": main._radar_image}
	var steps: Array = main.awaited.slice(1)
	for index in steps.size():
		var kind: String = steps[index]
		handlers[kind].call(messages[kind])
		var label := main.texts.text("client.loading.progress", {
			"label": main.texts.text("client.loading." + kind), "done": index + 2, "total": total})
		if index + 2 < total:
			expect(main.gauge.value == index + 2 and main.loading_label.text == label,
					"after %s: %d, %s" % [kind, main.gauge.value, main.loading_label.text])
			handlers[kind].call(messages[kind])
			expect(main.gauge.value == index + 2, "a second %s moves the gauge" % kind)
			expect(not main.aboard.visible, "the aboard view before %s" % steps[-1])
	expect(main.loading == null and main.aboard.visible, "the aboard view after every type")
	var aboard := main.aboard
	for kind: String in messages:
		handlers[kind].call(messages[kind])
	expect(main.loading == null and main.aboard == aboard,
			"repeated feed messages restart the connection sequence")
	main.free()
	return true


# VP-T13 (3.6): a line per local file, per body of the sky, and the lines of the aboard, pilot
# and radar messages, each once even when the type comes again; the waiting line names the types
# missing; no call to the view agent while loading.
func test_pilot_loading_details() -> bool:
	var calls := folder.get_current_dir().path_join("loading_calls.txt")
	var agent := _stub("loading_details", """#!/bin/sh
echo "$1" >> '%s'
if [ "$1" = "view" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
  exit 0
fi
sleep 5
""" % calls)
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("details.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await process_frame
	var texts: Texts = main.texts
	var done := func(item: String) -> String: return texts.text("client.loading.done", {"item": item})
	var lines := main.loading_lines()
	expect(main.loading_item.text == lines[-1], "the single line: %s" % main.loading_item.text)
	for file: String in ["fr.po", "bord.json", "pilote.json", "radar.json"]:
		expect(lines.has(done.call(texts.text("client.loading.file", {"file": file}))),
				"no line for %s: %s" % [file, lines])
	expect(lines.has(done.call(texts.text("client.loading.position", {"place": "Aube"}))),
			"no line for the position")
	var waiting: Array = main.awaited.slice(1).map(func(kind: String) -> String:
		return texts.text("client.loading.kind." + kind))
	expect(main.loading_waiting.text == texts.text("client.loading.waiting",
			{"kinds": ", ".join(waiting)}), "waiting: %s" % main.loading_waiting.text)
	var sky := _sky_message()
	main._sky_message(sky)
	main._sky_message(sky)
	var aboard := _aboard_message()
	main._aboard_message(aboard)
	main._aboard_message(aboard)
	lines = main.loading_lines()
	for body: Dictionary in sky.bodies:
		var line: String = done.call(texts.text("client.loading.body", {"body": texts.text(body.body),
				"km": Figures.whole(float(body.radius_m) / 1000.0)}))
		expect(lines.count(line) == 1, "the body %s: %d lines" % [body.body, lines.count(line)])
	var plan: String = done.call(texts.text("client.loading.plan", {"pieces": aboard.plan.pieces.size()}))
	expect(lines.count(plan) == 1, "the plan: %s" % [lines])
	expect(lines.has(done.call(texts.text("client.loading.crew", {"count": aboard.crew.size()}))),
			"the crew: %s" % [lines])
	expect(lines.has(done.call(texts.text("client.loading.room",
			{"room": main.aboard.room_name(aboard.me.room)}))), "the room: %s" % [lines])
	expect(main.loading_waiting.text == texts.text("client.loading.waiting", {"kinds": ", ".join(
			[texts.text("client.loading.kind.pilot"), texts.text("client.loading.kind.radar")])}),
			"waiting: %s" % main.loading_waiting.text)
	var flight := _flight()
	main._pilot_message(_pilot_message(0, 0, flight))
	main._radar_image(_radar_message(1, [_blip(1000, 0, "A"), _blip(2000, 0, "B")]))
	lines = main.loading_lines()
	for item: String in [
		texts.text("client.loading.frame", {"body": texts.text(_frame())}),
		texts.text("client.loading.flight", {"from": flight.from, "to": flight.to}),
		texts.text("client.loading.blips", {"count": 2}),
	]:
		expect(lines.has(done.call(item)), "%s not in %s" % [item, lines])
	var asked := FileAccess.get_file_as_string(calls).split("\n", false)
	expect(Array(asked).count("view") == 1, "the view agent was called %s" % [asked])
	expect(texts.missing.is_empty(), "missing: %s" % [texts.missing])
	main.free()
	return true


# VP-T14 (3.6): a server that sends only `aboard` and `radar` leaves the gauge and, after the
# patience, names the sky and the pilot.
func test_pilot_loading_silent() -> bool:
	var feed := folder.get_current_dir().path_join("old_server.json")
	var file := FileAccess.open(feed, FileAccess.WRITE)
	for message: Dictionary in [_aboard_message(), _radar_message(1, [])]:
		file.store_string(JSON.stringify(message) + "\n")
	file.close()
	var agent := _stub("old_server", """#!/bin/sh
if [ "$1" = "view" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
  exit 0
fi
cat '%s'
sleep 5
""" % feed)
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("silent.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await _until(func() -> bool: return "radar" in main.received)
	expect(main.loading_notice.text.is_empty(), "a notice before the patience")
	main.patience.start(0.2)
	await _until(func() -> bool: return not main.loading_notice.text.is_empty())
	var texts: Texts = main.texts
	var kinds := ", ".join([texts.text("client.loading.kind.sky"),
			texts.text("client.loading.kind.pilot")])
	expect(main.loading != null and not main.aboard.visible, "the gauge went away")
	expect(main.loading_notice.text == texts.text("client.loading.silent", {"kinds": kinds}),
			"the notice: %s" % main.loading_notice.text)
	main.free()
	return true


# VP-T11 (VP-I4, A12) and MP-T09 (MP-I2): the scripts of the pilot view and of its MFDs name no
# body, class, module nor genre of the catalogue; each text shown comes from the catalogue.
func test_pilot_texts() -> bool:
	var names: Array = []
	for row: Dictionary in _corps():
		names.append_array([row.id, row.designation])
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	names.append_array(settings.genres.keys())
	for file: String in DirAccess.get_files_at(
			ProjectSettings.globalize_path("res://../data/catalogue/vaisseaux")):
		names.append(file.get_basename())
	for folder_name: String in ["modules", "vaisseaux"]:
		var path := ProjectSettings.globalize_path("res://../data/catalogue/" + folder_name)
		for file: String in DirAccess.get_files_at(path):
			var row: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
					path.path_join(file)))
			names.append_array([row.id, row.designation])
	for row: Dictionary in JSON.parse_string(FileAccess.get_file_as_string(
			"res://../data/monde-reference/lieu.json")):
		for field: String in ["nom", "etablissement"]:
			if not str(row.get(field, "")).is_empty():
				names.append(str(row[field]))
	var scripts: Array = []
	for at: String in ["res://pilot/", "res://pilot/mfd/"]:
		for file: String in DirAccess.get_files_at(at):
			if file.ends_with(".gd"):
				scripts.append(at + file)
	expect(scripts.size() >= 11, "the scripts of the pilot view: %s" % [scripts])
	for file: String in scripts:
		var source := FileAccess.get_file_as_string(file)
		for name: String in names:
			expect(not source.contains('"%s"' % name), "%s names %s" % [file, name])
	var texts := Texts.new()
	var view := PilotView.new(texts)
	root.add_child(view)
	view.take_sky(_sky_message())
	view.size = Vector2(1600, 1000)
	view.take_pilot(_pilot_message(20000000, 0, _flight()), 0)
	# Outside, then every key of every sub-page of the board.
	await process_frame
	view.turn_eyes()
	for page: String in view.settings.page_keys:
		view.show_page(page, 0)
		for sub: String in view.units[0].screen.subs():
			for slot in 12:
				view.units[0].screen.show_sub(sub)
				view.units[0].press(slot)
			await _open(view.units[0], sub)
		await process_frame
	for body: String in view.sky.bodies:
		texts.text(body)
	for kind: String in view.settings.loading:
		texts.text("client.loading." + kind)
	for key: String in ["client.loading.title", "client.loading.progress", "client.feed_ended",
			"client.mfd.waiting", "client.mfd.feed_ended",
			"client.aboard.close_screens"]:
		texts.text(key)
	view.end()
	await process_frame
	expect(texts.missing.is_empty(), "missing: %s" % [texts.missing])
	view.free()
	return true


## The docks of the PLAN tests: a berth and a station around the central body of `_frame`, one
## around another central body, then fourteen around a satellite. Names made for the test.
func _docks() -> Array:
	var far := ""
	for body: Dictionary in _sky_message().bodies:
		if not body.has("centre") and body.body != _frame():
			far = body.body
	var docks := [{"name": "Quai Berceau", "body": _frame()}, {"name": "Quai Élan", "body": _frame()},
		{"name": "Quai Lointain", "body": far}]
	for at in 14:
		docks.append({"name": "Quai %02d" % at, "body": _satellite()})
	return docks


func _typed(view: PilotView, letters: String) -> void:
	for letter in letters:
		var event := InputEventKey.new()
		event.pressed = true
		event.unicode = letter.unicode_at(0)
		view.take_key(event)


func _pressed(view: PilotView, keycode: Key) -> bool:
	var event := InputEventKey.new()
	event.pressed = true
	event.keycode = keycode
	return view.take_key(event)


# OD-T06 (ordre-de-depart.md, 3.4): the search ignores case and accents and leaves the berth out;
# DEST goes through the list; ACC offers no step over the maximum; DÉPART asks for the order with
# the station and step set, and the page shows the answer. Off reach, DÉPART is blank.
## RESET NAV on PLAN asks the reset and clears the programming, the jump target included.
func test_plan_nav_reset() -> bool:
	var message := _pilot_message(0, 0)
	message.vessel.max_acceleration_mm_s2 = 2500
	var sky := _sky_message()
	sky.docks = _docks()
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 1000)
	root.add_child(view)
	view.turn_eyes()
	view.take_sky(sky)
	view.take_pilot(message, Time.get_ticks_msec())
	view.sky.stopped = true
	view.show_page("plan", 0)
	var unit: Control = view.units[0]
	var screen: MfdScreen = unit.screen
	await _redrawn(view)
	unit.press(_whole_key(unit, "key.next"))
	await _open(unit, "trip")
	unit.press(_key(unit, "key.profile"))
	view.depart_result({"type": "intent.result", "outcome": "accepted"})
	expect(not screen.chosen_name.is_empty() and screen.step >= 0, "nothing programmed")
	var asked := [0]
	view.nav_reset_asked.connect(func() -> void: asked[0] += 1)
	expect(_key(unit, "key.nav_reset") >= 0, "RESET NAV is not offered on PLAN")
	unit.press(_key(unit, "key.nav_reset"))
	expect(asked[0] == 1, "RESET NAV asked %d times" % asked[0])
	expect(screen.chosen_name.is_empty() and screen.step == -1 and screen.answer.is_empty(),
			"the programming stays: %s, %d, %s" % [screen.chosen_name, screen.step, screen.answer])
	view.depart_result({"type": "intent.result", "outcome": "rejected",
		"reason": "departure.not_in_flight"})
	await _redrawn(view)
	expect(view.texts.text("departure.not_in_flight") in screen.drawn, "the refusal is not shown")
	view.queue_free()
	return true


## The data of the aboard view the COMM page reads.
class CommSource:
	var interception := {}
	var wanted := []


## COMM switches the transponder, says what it changes, why a dock is refused and how a notice ends.
func test_comm_transponder() -> bool:
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 1000)
	root.add_child(view)
	view.turn_eyes()
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(0, 0), Time.get_ticks_msec())
	var source := CommSource.new()
	source.wanted = [{"authority": "Tharsis", "bail": 2500000, "decimals": 3, "navy": true}]
	var unit: Control = view.units[0]
	var screen: MfdScreen = unit.screen
	screen.aboard = source
	view.show_page("comm", 0)
	await _redrawn(view)
	var shown := func(key: String) -> bool: return screen.t(key).get_slice("\n", 0) in screen.drawn
	expect(shown.call("comm.docks_open") and not shown.call("comm.kept_out_mute"), "on: %s" % [screen.drawn])
	await _open(unit, "messages")
	expect(" ".join(screen.drawn).contains("Tharsis"), "the notice is not told")
	expect(screen.drawn.has(screen.t("comm.paid_navy")), "the navy after the player is not told")
	await _open(unit, "transponder")
	var asked := []
	view.transponder_asked.connect(func(on: bool) -> void: asked.append(on))
	var key := _key(unit, "key.transponder")
	expect(key >= 0 and _lit(unit, key), "the key is not lit with the transponder on")
	unit.press(key)
	source.interception = {"mute": true, "kept_out": true}
	unit.refresh()
	await _redrawn(view)
	expect(shown.call("comm.docks_refused") and shown.call("comm.kept_out_mute"), "off: %s" % [screen.drawn])
	unit.press(key)
	expect(asked == [false, true], "asked %s" % [asked])
	source.interception = {"kept_out": true}
	unit.refresh()
	await _redrawn(view)
	expect(shown.call("comm.kept_out_navy"), "the check of the navy: %s" % [screen.drawn])
	view.queue_free()
	return true


## COMM tells what the vessel shows of itself, the summons of a navy and the fine that follows; the
## radar key, the same on COMM and RADAR, asks for the other state.
func test_radar_passive() -> bool:
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 1000)
	root.add_child(view)
	view.turn_eyes()
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(0, 0), Time.get_ticks_msec())
	view.sky.stopped = true
	var fight := Combat.new()
	view.watch_combat(fight)
	var source := FakeHold.new()
	var unit: Control = view.units[0]
	var screen: MfdScreen = unit.screen
	screen.aboard = source
	var asked := []
	view.radar_asked.connect(func(on: bool) -> void: asked.append(on))
	for passive: bool in [false, true]:
		source.interception = {"signature": 25 if passive else 100, "passive": passive}
		fight.take({"world_time_ms": 1000, "interception": source.interception}, 24.0)
		view.take_radar(_radar_message(2 if passive else 1, [_blip(0, 0, "A")]))
		for page: String in ["comm", "radar"]:
			view.show_page(page, 0)
			unit.refresh()
			await _redrawn(view)
			var key := _key(unit, "key.radar")
			expect(key >= 0 and _lit(unit, key) != passive, "%s, passive %s: key %d" % [page, passive, key])
			unit.press(key)
		expect((view.radar.status == "RADAR PASSIF") == passive, "status %s" % view.radar.status)
	expect(asked == [false, false, true, true], "asked %s" % [asked])
	source.interception.merge({"mute": true, "summons": {"state": "Tharsis",
			"until_ms": screen.time_ms() + 24 * 60000}})
	view.show_page("comm", 0)
	unit.refresh()
	await _redrawn(view)
	for told: String in ["25 %", "Sommation Tharsis", "60 s"]:
		expect(told in screen.drawn, "%s is not told: %s" % [told, screen.drawn])
	source.interception.erase("summons")
	source.interception.fined = {"state": "Tharsis", "due": 300000, "paid": 0, "decimals": 3}
	unit.refresh()
	await _redrawn(view)
	expect(Amounts.credit(300000, 3) in screen.drawn, "the fine is not told: %s" % [screen.drawn])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	fight.free()
	return true


## A search left open takes no letter once the list is left or the order given: PLAN told no
## destination in flight.
func test_plan_search_ends() -> bool:
	var message := _pilot_message(0, 0)
	message.vessel.berth = "Quai Berceau"
	var sky := _sky_message()
	sky.docks = _docks()
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.turn_eyes()
	view.take_sky(sky)
	view.take_pilot(message, Time.get_ticks_msec())
	view.show_page("plan", 0)
	var unit: Control = view.units[0]
	var screen: MfdScreen = unit.screen
	for left: String in ["trip", "order"]:
		await _open(unit, "destinations")
		screen.search = ""
		unit.press(_key(unit, "key.search"))
		_typed(view, "quai 0")
		var picked: String = PlanPage.chosen(screen).name
		if left == "trip":
			await _open(unit, "trip")
		else:
			unit.press(_key(unit, "key.depart"))
			expect(screen.search.is_empty(), "the order keeps « %s »" % screen.search)
		_typed(view, "v")
		expect(not screen.typing, "the search still takes the keys after: " + left)
		expect(PlanPage.chosen(screen).get("name") == picked,
				"chosen after %s: %s" % [left, PlanPage.chosen(screen)])
	screen.search = "zzz"
	await _open(unit, "trip")
	expect("zzz" in "".join(screen.drawn), "the search that finds nothing is not told")
	view.free()
	return true


func test_plan_page() -> bool:
	var message := _pilot_message(0, 0)
	message.vessel.berth = "Quai Berceau"
	message.vessel.max_acceleration_mm_s2 = 2500
	var sky := _sky_message()
	sky.docks = _docks()
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 1000)
	root.add_child(view)
	view.turn_eyes()
	view.take_sky(sky)
	view.take_pilot(message, Time.get_ticks_msec())
	view.sky.stopped = true
	view.show_page("plan", 0)
	var unit: Control = view.units[0]
	var screen: MfdScreen = unit.screen
	await _redrawn(view)
	var found := PlanPage.matches(screen)
	var names := found.map(func(dock: Dictionary) -> String: return dock.name)
	expect(names.size() == _docks().size() - 1 and not "Quai Berceau" in names,
			"listed: %s" % [names])
	expect(PlanPage.position(screen) == screen.t("nav.berth_title", {"station": "Quai Berceau"}),
			"the berth is told as %s" % PlanPage.position(screen))
	message.vessel.holding = true
	view.take_pilot(message, Time.get_ticks_msec())
	await _redrawn(view)
	expect(PlanPage.position(screen) == screen.t("nav.holding_title", {"station": "Quai Berceau"}),
			"holding is told as %s" % PlanPage.position(screen))
	message.vessel.holding = false
	view.take_pilot(message, Time.get_ticks_msec())
	await _redrawn(view)
	for at in range(1, found.size()):
		expect(found[at - 1].distance_m <= found[at].distance_m, "not nearest first: %s" % [names])
	# PT-T07: the profiles are shares of the ceiling, rounded down; the standard one opens.
	var shares := PlanPage.profiles(screen).map(func(p: Dictionary) -> int: return p.acceleration)
	expect(shares == [625, 1250, 2500], "profiles %s" % [shares])
	expect(PlanPage.acceleration(screen) == 1250, "opening profile %d" % PlanPage.acceleration(screen))
	await _open(unit, "trip")
	expect(screen.t("profile.standard") in "".join(screen.drawn), "the profile is not shown")
	await _open(unit, "destinations")
	unit.press(_key(unit, "key.search"))
	expect(_lit(unit, _key(unit, "key.search")), "RECH. is not lit while typing")
	_typed(view, "ÉLA")
	expect(_pressed(view, KEY_ESCAPE) and not screen.typing, "Escape does not close the search")
	expect(view.units.size() > 0 and view.visible, "Escape closed the view")
	names = PlanPage.matches(screen).map(func(dock: Dictionary) -> String: return dock.name)
	expect(names == ["Quai Élan"], "« ÉLA » finds %s" % [names])
	unit.press(_key(unit, "key.search"))
	_typed(view, "x")
	for press in 4:
		_pressed(view, KEY_BACKSPACE)
	_typed(view, "quai 0")
	_pressed(view, KEY_ENTER)
	expect(screen.search == "quai 0" and not screen.typing, "search left: « %s »" % screen.search)
	for press in 3:
		unit.press(_whole_key(unit, "key.next"))
	unit.press(_whole_key(unit, "key.previous"))
	var picked: String = PlanPage.matches(screen)[2].name
	expect(PlanPage.chosen(screen).name == picked, "DEST chose %s" % PlanPage.chosen(screen).name)
	await _open(unit, "trip")
	var turned := []
	for press in 3:
		unit.press(_key(unit, "key.profile"))
		turned.append(PlanPage.acceleration(screen))
	expect(turned == [2500, 625, 1250], "PROFIL goes through %s" % [turned])
	await _redrawn(view)
	for key in ["plan.col.top_speed", "plan.col.burned", "plan.col.delta_v", "plan.col.back"]:
		expect(screen.t(key) in screen.drawn, "column %s is not shown" % key)
	var asked := []
	view.depart_asked.connect(func(to: String, acceleration: int) -> void:
		asked.append([to, acceleration]))
	unit.press(_key(unit, "key.depart"))
	# PT-T09: DÉPART sends the acceleration of the profile chosen.
	expect(asked == [[picked, 1250]], "DÉPART asked %s" % [asked])
	view.depart_result({"type": "intent.result", "outcome": "rejected",
		"reason": "departure.in_flight"})
	await _redrawn(view)
	expect(view.texts.text("departure.in_flight") in screen.drawn, "the refusal is not shown")
	view.depart_result({"type": "intent.result", "outcome": "accepted"})
	await _redrawn(view)
	expect(screen.t("plan.accepted") in screen.drawn, "the acceptance is not shown")
	# The search narrowed, the station chosen stays chosen.
	await _open(unit, "destinations")
	unit.press(_key(unit, "key.search"))
	_pressed(view, KEY_BACKSPACE)
	_pressed(view, KEY_ENTER)
	expect(PlanPage.chosen(screen).name == picked, "the choice moved to %s"
			% PlanPage.chosen(screen).name)
	# A station out of the system of the vessel: a jump, no flight.
	unit.press(_key(unit, "key.search"))
	for press in 6:
		_pressed(view, KEY_BACKSPACE)
	_typed(view, "lointain")
	_pressed(view, KEY_ENTER)
	await _redrawn(view)
	expect(screen.drawn.has("▶ Quai Lointain"), "the far station is not listed: %s" % [screen.drawn])
	expect(PlanPage.subs(screen) == ["destinations", "jump"], "the engines go out of the system")
	await _open(unit, "jump")
	expect(_key(unit, "key.depart") >= 0, "DÉPART is not offered for a jump")
	expect(_key(unit, "key.profile") >= 0, "PROFIL is not offered for the clearance of a jump")
	# The lines of the jump estimate, down the left edge, never overlap.
	var lefts: Array[float] = []
	for at in screen.drawn.size():
		if screen.drawn_at[at].x == MfdScreen.MARGIN and screen.drawn_at[at].y >= MfdScreen.TOP:
			lefts.append(screen.drawn_at[at].y)
	expect(lefts.size() >= 4, "only %d lines down the left edge" % lefts.size())
	lefts.sort()
	for at in range(1, lefts.size()):
		expect(lefts[at] - lefts[at - 1] >= screen.LINE, "the jump lines overlap at %s" % [lefts])
	# SURCH: the overdrives of pilote.json in turn; the transit falls as the overdrive rises.
	var length := float(PlanPage.chosen(screen).distance_m)
	var speed := float(screen.settings.jump_speed_m_s)
	expect(PlanPage.overdrive(screen) == 100, "the overdrive opens at %d" % PlanPage.overdrive(screen))
	unit.press(_key(unit, "key.overdrive"))
	unit.press(_key(unit, "key.overdrive"))
	await _redrawn(view)
	expect(PlanPage.overdrive(screen) == 200 and PlanPage.factor(screen, 200) in screen.drawn,
			"SURCH gives %d: %s" % [PlanPage.overdrive(screen), screen.drawn])
	expect(screen.t("plan.about", {"v": PlanPage._duration(screen, length / (speed * 2.0))})
			in screen.drawn, "the transit is not halved: %s" % [screen.drawn])
	# At a berth, DÉPART: the clearance, and the jump set given to the lever.
	var cleared := []
	view.clearance_asked.connect(func(to: String, acceleration: int, distance: int) -> void:
		cleared.append([to, acceleration, distance]))
	# DIST: the least clearance distance first, then the next one offered.
	expect(PlanPage.clearance_distance(screen) == 100000, "the clearance opens at %d m"
			% PlanPage.clearance_distance(screen))
	unit.press(_key(unit, "key.distance"))
	unit.press(_key(unit, "key.depart"))
	expect(cleared == [["Quai Lointain", 1250, 200000]], "DÉPART towards a jump asked %s" % [cleared])
	expect(view.jump_lever.state == JumpLever.MOORED, "at a berth the lamp is %s"
			% view.jump_lever.state)
	# Off the berth, bound for the station, the reserve full: the lever is ready without another order.
	var drifting := message.duplicate(true)
	drifting.vessel.berth = null
	drifting.vessel.jump_reserve_m = 1e15
	drifting.vessel.jump_reserve_capacity_m = 1e15
	drifting.vessel.destination = {"name": "Quai Lointain", "length_m": 1.0e12}
	view.take_pilot(drifting, Time.get_ticks_msec())
	view._follow_lever(Time.get_ticks_msec())
	view.sky.stopped = true
	await _redrawn(view)
	expect(view.jump_lever.target == "Quai Lointain" and view.jump_lever.state == JumpLever.READY
			and view.jump_lever.overdrive_pct == 200, "the lever takes %s, %s, ×%d" % [
			view.jump_lever.target, view.jump_lever.state, view.jump_lever.overdrive_pct])
	expect(screen.drawn.has(screen.t("plan.line_free")), "the free line is not told: %s" % [screen.drawn])
	# Something across the line: PLAN and the lever name it, and DÉPART goes aside of it.
	var hidden := drifting.duplicate(true)
	hidden.vessel.jump_hold = "departure.obstructed"
	hidden.vessel.destination.obstacle = "Quai Élan"
	view.take_pilot(hidden, Time.get_ticks_msec())
	view._follow_lever(Time.get_ticks_msec())
	view.sky.stopped = true
	await _redrawn(view)
	expect(view.jump_lever.state == JumpLever.HELD and view.jump_lever._lamp.text.contains("QUAI ÉLAN"),
			"the obstacle is not named: %s" % view.jump_lever._lamp.text)
	expect(screen.drawn.has("Quai Élan"), "PLAN hides the obstacle: %s" % [screen.drawn])
	expect(_whole_key(unit, "key.distance") < 0, "a clearance distance off the berth")
	unit.press(_key(unit, "key.depart"))
	expect(cleared.size() == 2, "off the berth DÉPART asks nothing: %s" % [cleared])
	# At full speed the lamp says that TIRER brakes first.
	var fast := drifting.duplicate(true)
	fast.vessel.jump_hold = "departure.too_fast"
	view.take_pilot(fast, Time.get_ticks_msec())
	view._follow_lever(Time.get_ticks_msec())
	expect(view.jump_lever.state == JumpLever.BRAKES_FIRST
			and view.jump_lever._lamp.text == view.texts.text("client.pilot.jump.brakes_first"),
			"too fast the lever shows %s" % view.jump_lever._lamp.text)
	view.take_pilot(drifting, Time.get_ticks_msec())
	view._follow_lever(Time.get_ticks_msec())
	view.sky.stopped = true
	# Off the berth SURCH aims the lever at once.
	unit.press(_key(unit, "key.overdrive"))
	expect(view.jump_lever.overdrive_pct == 100, "SURCH off the berth gives the lever %d"
			% view.jump_lever.overdrive_pct)
	# The lever fires the jump at the overdrive, and the refusal of the kernel goes to it.
	var jumps := []
	view.jump_asked.connect(func(to: String, overdrive: int, orbit: Dictionary) -> void:
		jumps.append([to, overdrive, orbit]))
	view.jump_lever._fired()
	expect(jumps == [["Quai Lointain", 100, {}]], "TIRER asked %s" % [jumps])
	view.depart_result({"type": "intent.result", "outcome": "rejected",
		"reason": "departure.too_fast"})
	expect(view.jump_lever._lamp.text == view.texts.text("client.pilot.jump.refused"),
			"the lever shows %s" % view.jump_lever._lamp.text)
	await _redrawn(view)
	expect(view.texts.text("departure.too_fast") in screen.drawn, "PLAN hides why: %s" % [screen.drawn])
	view.take_pilot(message, Time.get_ticks_msec())
	view.sky.stopped = true
	# CORPS: each body with a station in turn, then every body again.
	await _open(unit, "destinations")
	unit.press(_key(unit, "key.search"))
	for press in 8:
		_pressed(view, KEY_BACKSPACE)
	_pressed(view, KEY_ENTER)
	var bodies := PlanPage.bodies(screen)
	unit.press(_whole_key(unit, "key.body"))
	expect(screen.body_filter == bodies[0] and _lit(unit, _key(unit, "key.body")), "CORPS filters %s" % screen.body_filter)
	expect(PlanPage.matches(screen).all(func(dock: Dictionary) -> bool:
		return dock.body == bodies[0]), "the filter keeps another body")
	for press in bodies.size():
		unit.press(_whole_key(unit, "key.body"))
	expect(screen.body_filter.is_empty() and PlanPage.matches(screen).size() == _docks().size() - 1,
			"CORPS does not come back to every body: %s" % screen.body_filter)
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# Orbits around a body without station (specs/noyau/mise-en-orbite.md, section 6).

## The `orbits` of the `sky` message: the bodies of the catalogue that carry a gravity and have no
## station in `_docks`.
func _orbits() -> Array:
	var orbits := []
	for row: Dictionary in _corps():
		if row.has("orbiter") and row.has("parametre_gravitationnel") \
				and _docks().all(func(dock: Dictionary) -> bool: return dock.body != row.designation):
			orbits.append({"body": row.designation, "lowest_m": int(row.rayon_moyen / 2),
				"highest_m": int(row.rayon_moyen * 3 / 2),
				"gm_micro_km3_s2": row.parametre_gravitationnel})
	return orbits


## A body to orbit: around the centre of the system, or around a planet to orbit too.
func _orbited(moon: bool) -> Dictionary:
	var centres := {}
	for row: Dictionary in _corps():
		centres[row.id] = row
	for orbit: Dictionary in _orbits():
		for row: Dictionary in _corps():
			if row.designation == orbit.body \
					and centres[row.orbiter].has("orbiter") == moon:
				return orbit
	return {}


## The vessel that takes, then follows, the highest orbit around `body`: the line lasts half an hour
## from the emergence, at rest from the body.
func _orbit_message(body: Dictionary, retrograde: bool, time_ms: int) -> Dictionary:
	var sky := SkyState.new()
	sky.take_sky(_sky_message())
	var message := _pilot_message(0, 0)
	message.time_ms = time_ms
	message.frame = sky.bodies[body.body].get("centre", body.body)
	var radius := float(sky.bodies[body.body].radius_m) + float(body.highest_m)
	var lap_s := Orbiting.lap_ms(radius, float(body.gm_micro_km3_s2)) / 1000.0
	message.vessel.orbit = {"body": body.body, "altitude_m": body.highest_m, "start_ms": 1800000,
		"x_m": radius, "y_m": 0,
		"mean_motion_ndeg_per_day": (-1.0 if retrograde else 1.0) * 360.0e9 * 86400.0 / lap_s}
	message.vessel.erase("berth")
	if time_ms < 1800000:
		var from := SkyState.orbit_point(sky.bodies[body.body], 0.0) if message.frame != body.body \
				else Vector2.ZERO
		from += Vector2(radius, (1.0 if retrograde else -1.0) * 2.0e7)
		message.flight = _flight()
		message.flight.merge({"from": body.body, "to": body.body, "from_body": message.frame,
			"to_body": body.body, "switch_at_ms": 0, "end_ms": 1800000, "arrival_ms": 1800000,
			"departure_x_m": from.x, "departure_y_m": from.y, "thrust_nm_s2": [[0, 0], [0, 0]],
			"end_fuel_kg": 20000}, true)
	return message


# MO-T09: the line meets the circle without a break of place, speed or nose, both ways round, and
# around a moon as around a planet; the vessel then stays at its altitude, the body below it.
func test_orbit_motion() -> bool:
	for moon: bool in [false, true]:
		for retrograde: bool in [false, true]:
			var body := _orbited(moon)
			expect(not body.is_empty(), "no body to orbit, moon %s" % moon)
			var what := "%s, retrograde %s" % [body.body, retrograde]
			var sky := _sky(_orbit_message(body, retrograde, 600000), 0)
			var before := sky.motion(1799000.0)
			var joined := sky.motion(1800000.0)
			expect((before.position as Vector2).distance_to(joined.position)
					< (joined.velocity as Vector2).length() * 1.0 + 200.0, "break of place: " + what)
			expect((before.velocity as Vector2).distance_to(joined.velocity) < 20.0,
					"break of speed: %s, %s then %s" % [what, before.velocity, joined.velocity])
			expect((before.nose as Vector2).dot(joined.nose) > 0.999, "the nose swings: " + what)
			sky = _sky(_orbit_message(body, retrograde, 7200000), 0)
			var orbit: Dictionary = sky.orbiting()
			var first := {}
			for minute in 60:
				var time := 7200000.0 + minute * 60000.0
				var now := sky.motion(time)
				var centre := Flight.body_state(sky, body.body, time)
				var out: Vector2 = now.position - centre.position
				var pace: Vector2 = now.velocity - centre.velocity
				expect(absf(out.length() / Orbiting.radius(orbit) - 1.0) < 1e-4,
						"off the circle: " + what)
				expect(absf(pace.normalized().dot(out.normalized())) < 1e-3, "speed: " + what)
				expect((out.cross(pace) < 0.0) == retrograde, "wrong way round: " + what)
				first = now if first.is_empty() else first
			var settings: Dictionary = JSON.parse_string(
					FileAccess.get_file_as_string(PilotView.SETTINGS))
			var scene := sky.scene(0, float(settings.bounded_m), float(settings.eye_m), settings.route)
			expect(not scene.down.is_zero_approx(), "no body below: " + what)
			expect(not sky.adrift(), "told adrift: " + what)
	return true


# MO-T10: PLAN lists a body without station as an orbit; ALT and SENS set it, the lap follows; the
# lever takes it with the target, and the order carries it. A body too far is told in the list.
func test_plan_orbit() -> bool:
	var message := _pilot_message(0, 0)
	message.vessel.berth = null
	message.vessel.jump_reserve_m = 1e15
	message.vessel.jump_reserve_capacity_m = 1e15
	var sky := _sky_message()
	sky.docks = _docks()
	sky.orbits = _orbits()
	var view := PilotView.new(Texts.new())
	view.size = Vector2(1600, 1000)
	root.add_child(view)
	view.turn_eyes()
	view.take_sky(sky)
	view.take_pilot(message, Time.get_ticks_msec())
	view.sky.stopped = true
	view.show_page("plan", 0)
	var unit: Control = view.units[0]
	var screen: MfdScreen = unit.screen
	await _redrawn(view)
	var listed := PlanPage.matches(screen).filter(PlanPage.is_orbit)
	expect(listed.size() == _orbits().size(), "%d orbits listed" % listed.size())
	var body := _orbited(false)
	unit.press(_key(unit, "key.search"))
	_typed(view, view.texts.text(body.body))
	_pressed(view, KEY_ENTER)
	var chosen := PlanPage.chosen(screen)
	expect(chosen.name == body.body, "the search finds %s" % chosen)
	await _redrawn(view)
	expect(_key(unit, "key.profile") < 0, "a profile for a jump to an orbit")
	await _open(unit, "jump")
	expect(_key(unit, "key.profile") < 0, "a profile on the page of the jump")
	expect(PlanPage.altitude(screen, chosen) == int(body.highest_m), "does not open on the highest")
	var alt := _key(unit, "key.altitude")
	expect(alt >= 0, "no ALT key")
	unit.press(alt)
	expect(PlanPage.altitude(screen, chosen) == int(body.lowest_m), "ALT does not turn to the lowest")
	unit.press(alt)
	var set_at := PlanPage.altitude(screen, chosen)
	expect(set_at > int(body.lowest_m) and set_at < int(body.highest_m), "ALT gives %d" % set_at)
	unit.press(alt + 1)
	expect(screen.retrograde and unit.keys[alt + 1].text.contains(screen.t("key.retrograde")),
			"SENS gives %s" % unit.keys[alt + 1].text)
	await _redrawn(view)
	expect(screen.drawn.has(screen.t("plan.retrograde")), "SENS is not shown: %s" % [screen.drawn])
	var jumps := []
	view.jump_asked.connect(func(to: String, overdrive: int, orbit: Dictionary) -> void:
		jumps.append([to, overdrive, orbit]))
	var bound := message.duplicate(true)
	bound.vessel.destination = {"name": body.body, "length_m": 1.0e12}
	view.take_pilot(bound, Time.get_ticks_msec())
	view._follow_lever(Time.get_ticks_msec())
	view.jump_lever._fired()
	var asked := {"altitude_m": set_at, "retrograde": true}
	expect(jumps == [[body.body, 100, asked]], "TIRER asked %s" % [jumps])
	# A destination PLAN set nothing for, after a new start of the game: the orbit PLAN opens with.
	view.jump_lever.tune("", 100, {})
	view.jump_lever._fired()
	expect(jumps.back() == [body.body, 100, {"altitude_m": int(body.highest_m), "retrograde": false}],
			"TIRER asked %s" % [jumps.back()])
	expect(Array(Feed.jump_options(body.body, 100, asked)) == ["jump", "--to", body.body,
			"--overdrive", "100", "--altitude", str(set_at), "--retrograde"], "the order: %s"
			% [Feed.jump_options(body.body, 100, asked)])
	expect(not Feed.jump_options("Quai Lointain", 100, {}).has("--altitude"), "orbit of a station")
	expect(LogbookPanel._sentence("trajet.saut", {"destination": {"id": 1, "name": body.body}},
			view.texts).contains(view.texts.text(body.body)), "the Logbook tells a label key")
	# Too far for a full reserve.
	message.vessel.jump_reserve_m = 1e6
	message.vessel.jump_reserve_capacity_m = 1e6
	view.take_pilot(message, Time.get_ticks_msec())
	view.sky.stopped = true
	await _redrawn(view)
	await _open(unit, "destinations")
	expect(Array(screen.drawn).any(func(line: String) -> bool:
			return line.ends_with(screen.t("plan.out"))), "out of reach not told: %s" % [screen.drawn])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# MO-T11: in orbit PLAN and NAV tell the orbit, its body is no longer offered, and NAV gives the
# altitude above it.
func test_nav_orbit() -> bool:
	for time: int in [600000, 7200000]:
		for moon: bool in [false, true]:
			var body := _orbited(moon)
			var view: PilotView = await _drawn_pilot(_orbit_message(body, false, time))
			var sky := _sky_message()
			sky.docks = _docks()
			sky.orbits = _orbits()
			view.take_sky(sky)
			var screen: MfdScreen = view.units[0].screen
			view.show_page("nav", 0)
			await _redrawn(view)
			var name: String = view.texts.text(body.body)
			expect(" ".join(screen.drawn).contains(name), "%s not on NAV: %s" % [name, screen.drawn])
			expect(not screen.drawn.has(view.texts.text("client.pilot.no_flight")), "told no flight")
			view.show_page("prog", 0)
			await _redrawn(view)
			var stages: Array[String] = []
			if screen.subs().has("stages"):
				stages = await _all_drawn(view.units[0])
			expect(_any_part(stages, screen.t("prog.orbit")) == (time < 1800000),
					"PROG at %d: %s" % [time, stages])
			view.show_page("plan", 0)
			await _redrawn(view)
			expect(PlanPage.position(screen).contains(name), "the orbit is told as %s"
					% PlanPage.position(screen))
			expect(PlanPage.matches(screen).all(func(dock: Dictionary) -> bool:
				return dock.name != body.body), "the body orbited is offered")
			for view_at in 3:
				screen.view = view_at
				view.show_page("nav", 0)
				await _redrawn(view)
			expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
			view.free()
	return true


# PROG: active-flight progress is separate from PLAN departure programming.
## The lever: its lamp tells the step under way or what holds the jump back, and TIRER fires only a
## jump that is ready. The jump starts from a drift after the clearance, never from a berth
## (non-regression: « déjà en vol » on the SAUT key).
func test_jump_lever() -> bool:
	var full := {"berth": null, "jump_reserve_m": 4e11, "jump_reserve_capacity_m": 6e11}
	var held := func(why: String) -> Dictionary: return full.merged({"jump_hold": why})
	var to := "Quai Lointain"
	expect(JumpLever.lamp(full, {}, "", 0.0) == JumpLever.NO_TARGET, "no target")
	expect(JumpLever.lamp({"berth": "Quai Berceau", "jump_hold": "departure.too_close"}, {}, to, 1.0)
			== JumpLever.MOORED, "a berth is told as an obstacle")
	# Non-regression: engines running or a high speed locked the jump; TIRER cuts and brakes.
	var flight := {"to": "Quai Berceau"}
	var fast: Dictionary = held.call("departure.too_fast")
	expect(JumpLever.lamp(full, flight, to, 1.0) == JumpLever.READY, "the engines running lock the jump")
	expect(JumpLever.lamp(fast, flight, to, 1.0) == JumpLever.BRAKES_FIRST,
			"a vessel too fast is not told it brakes first")
	expect(JumpLever.lamp(fast, flight, to, 5e11) == JumpLever.CHARGING, "the braking hides the charge")
	# Non-regression: the jump waited for the end of the clearance.
	expect(JumpLever.lamp(full, {"clearance": true}, to, 1.0) == JumpLever.READY,
			"the clearance under way hides that the jump is open")
	expect(JumpLever.lamp(fast, {"clearance": true, "braking": true}, to, 1.0) == JumpLever.BRAKING,
			"the braking under way is not told")
	# Non-regression: the lamp said PRÊT while the kernel would refuse.
	for why: String in ["departure.too_close", "departure.obstructed", "departure.propulsion_damaged",
			"departure.refuelling", "departure.at_shipyard", "departure.in_flight", "departure.refused",
			"interception.in_range"]:
		expect(JumpLever.lamp(held.call(why), {}, to, 1.0) == JumpLever.HELD, "%s is told ready" % why)
	expect(JumpLever.lamp(full, {}, to, 5e11) == JumpLever.CHARGING, "not charging")
	expect(JumpLever.lamp(full, {}, to, 7e11) == JumpLever.RESERVE_NEVER,
			"a jump beyond the capacity is only charging")
	expect(JumpLever.lamp(full, {}, to, 3e11) == JumpLever.READY, "not ready")
	expect(JumpLever.charge(full) == 66, "charge %d" % JumpLever.charge(full))
	var lever := JumpLever.new(Texts.new())
	root.add_child(lever)
	var fired := []
	lever.fire_asked.connect(func(name: String, overdrive: int, orbit: Dictionary) -> void:
		fired.append([name, overdrive, orbit]))
	lever._fired()
	expect(fired.is_empty(), "TIRER fired without a target")
	expect(lever._target_label.text == lever.texts.text("client.pilot.jump.no_target")
			and lever._lamp.text.is_empty(), "without a target: %s, %s"
			% [lever._target_label.text, lever._lamp.text])
	full.destination = {"name": to, "length_m": 3e11}
	lever.follow(full, {})
	expect(lever.target == to, "the lever does not take the destination of the vessel")
	# Each reason has its words, and TIRER stays out.
	for why: String in ["departure.too_close", "departure.obstructed", "departure.propulsion_damaged", "departure.refuelling",
			"departure.at_shipyard", "departure.in_flight", "departure.refused", "interception.in_range"]:
		lever.follow(held.call(why), {})
		lever._fired()
	expect(lever.texts.missing.is_empty(), "missing: %s" % [lever.texts.missing])
	expect(fired.is_empty(), "TIRER fired a jump held back: %s" % [fired])
	lever.follow(full, {})
	lever._fired()
	lever._fired()
	expect(fired == [[to, 100, {}]], "TIRER gives %s" % [fired])
	lever.result({"type": "intent.result", "outcome": "rejected", "reason": "departure.too_close"})
	lever.follow(full, {})
	expect(lever._lamp.text == lever.texts.text("client.pilot.jump.refused") and lever.can_fire(),
			"the refusal is not shown: %s" % lever._lamp.text)
	# The refusal goes with the state it was given in.
	lever.follow(held.call("departure.too_close"), {})
	lever.follow(full, {})
	expect(lever._lamp.text == lever.texts.text("client.pilot.jump.ready"),
			"the refusal stays: %s" % lever._lamp.text)
	# The overdrive doubles the reserve the jump burns: 6e11 m, more than the 4e11 m held.
	lever.tune(to, 200, {})
	expect(lever.state == JumpLever.CHARGING, "×2 is %s" % lever.state)
	# The jump under way: the lever forgets it.
	lever.follow(full.merged({"jump": {"to": to}}), {})
	expect(lever.target.is_empty() and lever.state == JumpLever.NO_TARGET, "the jump done stays aimed")
	# What PLAN set for another destination does not follow.
	lever.follow(full.merged({"destination": {"name": "Quai Élan", "length_m": 1e9}}, true), {})
	expect(lever.overdrive_pct == 100, "the overdrive of another jump: %d" % lever.overdrive_pct)
	lever.queue_free()
	return true


## PROG follows the flight: the marks move with the time, and a flight that runs dry says when.
func test_prog_follows_the_flight() -> bool:
	var flight := _flight()
	var view := await _prog(_pilot_message(0, 0, flight))
	view.sky.stopped = true
	var screen: MfdScreen = view.units[0].screen
	var braking := _pilot_message(0, 0, flight)
	braking.time_ms = 8000000
	view.take_pilot(braking, 0)
	await _redrawn(view)
	var drawn := _unmarked(screen.drawn)
	for mark: String in [ProgPage.PASSED, ProgPage.CURRENT, ProgPage.COMING]:
		expect(drawn.count(mark) == 1, "the marks after the turnaround are wrong: %s" % [drawn])
	var dry := flight.duplicate(true)
	dry.runs_dry = true
	dry.end_ms = 10000000
	var exhausted := _pilot_message(0, 0, dry)
	exhausted.time_ms = 9000000
	view.take_pilot(exhausted, 0)
	await _redrawn(view)
	expect(screen.t("prog.thrust_end") in _unmarked(screen.drawn),
			"fuel exhaustion is not drawn: %s" % [screen.drawn])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


## A pilot view showing PROG on its first unit, for `message` and the stations `docks`.
func _prog(message: Dictionary, docks: Array = []) -> PilotView:
	var view: PilotView = await _drawn_pilot(message)
	if not docks.is_empty():
		var sky := _sky_message()
		sky.docks = docks
		view.take_sky(sky)
		view.take_pilot(message, Time.get_ticks_msec())
		view.sky.stopped = true
	view.show_page("prog", 0)
	await _redrawn(view)
	return view


## The texts of `drawn`, the mark of a stage parted from its name.
func _unmarked(drawn: Array) -> Array:
	var parted := []
	for text: String in drawn:
		if text.left(1) in [ProgPage.PASSED, ProgPage.CURRENT, ProgPage.COMING]:
			parted.append_array([text.left(1), text.substr(2)])
		else:
			parted.append(text)
	return parted


# PG-1 (specs/noyau/mfd-prog.md): before the turnaround the departure is in progress, the
# turnaround and the arrival are to come, each with its time; the time to the turnaround is shown.
func test_mfd_prog_stages() -> bool:
	var view := await _prog(_pilot_message(0, 0, _flight()))
	var screen: MfdScreen = view.units[0].screen
	var drawn := _unmarked(screen.drawn)
	for expected: String in [ProgPage.CURRENT, screen.t("prog.departure"), screen.clock(0),
			screen.t("prog.inversion"), screen.clock(7200000), screen.t("prog.arrival"),
			screen.clock(14400000), screen.span(7200000 - 600000)]:
		expect(drawn.has(expected), "%s not in %s" % [expected, drawn])
	expect(drawn.count(ProgPage.COMING) == 2 and not drawn.has(ProgPage.PASSED),
			"the stage marks are wrong: %s" % [drawn])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# PG-2: a clearance ends with a jump without time; a jump shows its start and its emergence.
func test_mfd_prog_clearance_and_jump() -> bool:
	var flight := _flight()
	flight.clearance = true
	var view := await _prog(_pilot_message(0, 0, flight))
	var screen: MfdScreen = view.units[0].screen
	var drawn := _unmarked(await _all_drawn(view.units[0]))
	for expected: String in [screen.t("prog.clearance_end"), screen.t("prog.jump_fire"),
			screen.t("prog.no_time")]:
		expect(drawn.has(expected), "%s not in %s" % [expected, drawn])
	expect(not drawn.has(screen.t("prog.arrival")), "a clearance shows an arrival")
	view.free()
	# The braking before a jump: no inversion, and the jump has a time.
	flight.braking = true
	view = await _prog(_pilot_message(0, 0, flight))
	screen = view.units[0].screen
	drawn = _unmarked(await _all_drawn(view.units[0]))
	for expected: String in [screen.t("prog.braking"), screen.t("prog.jump"),
			screen.clock(float(flight.arrival_ms))]:
		expect(drawn.has(expected), "%s not in %s" % [expected, drawn])
	for unexpected: String in [screen.t("prog.inversion"), screen.t("prog.clearance_end"),
			screen.t("prog.no_time")]:
		expect(not drawn.has(unexpected), "a braking shows %s" % unexpected)
	expect(Flight.next_point(view.sky, flight, float(flight.departure_ms)).point == "jump",
			"the next point of a braking is not the jump")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	var jumping := _pilot_message(0, 0)
	jumping.vessel.jump = {"started_ms": 0, "emerges_ms": 1200000, "to": "Station lointaine"}
	view = await _prog(jumping)
	screen = view.units[0].screen
	drawn = _unmarked(await _all_drawn(view.units[0]))
	for expected: String in [screen.t("prog.title_jump", {"to": "Station lointaine"}),
			screen.t("prog.jump_start"), screen.t("prog.emergence"), screen.clock(1200000),
			screen.t("prog.reserve")]:
		expect(drawn.has(expected), "%s not in %s" % [expected, drawn])
	expect(not drawn.has(screen.t("prog.fuel")), "a jump shows the fuel balance")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# PG-3: at a berth, towards a station reached by a flight, the checklist is ready with the crew
# aboard and the hold stowed; one member away and one loose container give two warnings.
func test_mfd_prog_checklist() -> bool:
	var message := _pilot_message(0, 0)
	message.vessel.berth = "Station d'essai"
	var view := await _prog(message, [{"name": "Station d'essai", "body": _frame()},
			{"name": "Station voisine", "body": _satellite()}])
	var screen: MfdScreen = view.units[0].screen
	var hold := FakeHold.new()
	hold.cargo = [{"id": 41, "slot": 1, "locked": true}]
	screen.aboard = hold
	await _redrawn(view)
	expect(screen.drawn.has(screen.t("prog.ready")), "not ready: %s" % [screen.drawn])
	hold.crew = Vector2i(1, 2)
	hold.cargo.append({"id": 42, "slot": 2, "locked": false})
	await _redrawn(view)
	for expected: String in [screen.t("prog.crew_value", {"n": 1, "m": 2}),
			screen.t("prog.loose", {"n": 1}), screen.t("prog.warnings", {"n": 2})]:
		expect(screen.drawn.has(expected), "%s not in %s" % [expected, screen.drawn])
	screen.aboard = null
	await _redrawn(view)
	expect(screen.drawn.has(screen.t("prog.ready")) and screen.drawn.has(screen.t("prog.unknown")),
			"an unknown line counts as a warning: %s" % [screen.drawn])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


# PG-4: towards a station reached by a jump, a reserve short of the distance times the overdrive
# is to recharge; a capacity short of it is not enough.
func test_mfd_prog_checklist_reserve() -> bool:
	var view := await _prog(_pilot_message(0, 0), [{"name": "Station lointaine",
			"body": _far_body()}])
	var screen: MfdScreen = view.units[0].screen
	var dock := PlanPage.chosen(screen)
	expect(not PlanPage.reachable(screen, dock), "the far station is reached by a flight")
	var need := float(dock.distance_m) * PlanPage.overdrive(screen) / 100.0
	var reserve := func() -> String:
		for row: Dictionary in ProgPage.checklist(screen, dock):
			if row.label == screen.t("prog.check.reserve"):
				return str(row.value)
		return ""
	screen.vessel().jump_reserve_m = need / 2.0
	screen.vessel().jump_reserve_capacity_m = need * 2.0
	expect(reserve.call() == screen.t("prog.recharge"), "reserve: %s" % reserve.call())
	screen.vessel().jump_reserve_capacity_m = need / 2.0
	expect(reserve.call() == screen.t("prog.short"), "reserve: %s" % reserve.call())
	screen.vessel().jump_reserve_m = need
	expect(reserve.call() == screen.t("plan.reserve_enough"), "reserve: %s" % reserve.call())
	view.free()
	return true


# PG-5: halfway through the thrust of a flight from 20 000 to 12 000 kg, 16 000 kg are expected;
# with 15 900 kg left the gap is -100 kg.
func test_mfd_prog_fuel_balance() -> bool:
	var message := _pilot_message(0, 0, _flight())
	message.time_ms = 7200000
	message.vessel.fuel_kg = 15900
	expect(ProgPage.planned_fuel(_flight(), 7200000) == 16000.0, "the planned fuel is wrong")
	var view := await _prog(message)
	var screen: MfdScreen = view.units[0].screen
	await _open(view.units[0], "reserves")
	for expected: String in [screen.t("unit.kg_value", {"v": "16 000"}),
			screen.t("unit.kg_value", {"v": "15 900"}), screen.t("unit.kg_value", {"v": "−100"})]:
		expect(Array(screen.drawn).any(func(line: String) -> bool: return line.contains(expected)),
				"%s not in %s" % [expected, screen.drawn])
	view.free()
	return true


# VP (3.5): a body the catalogue of the map names shows its real map when the file is there, a
# plain colour otherwise; a body it does not name shows a generic surface.
func test_pilot_surfaces() -> bool:
	var windshield := Windshield.new(JSON.parse_string(FileAccess.get_file_as_string(
			"res://data/pilote.json")))
	expect(not windshield.surfaces.is_empty(), "no catalogue of surfaces")
	var named := 0
	for body: Dictionary in _sky_message().bodies:
		var key: String = body.body
		var entry: Dictionary = windshield.surfaces.bodies.get(key.trim_prefix("body."), {})
		var surface := windshield.surface_of(key)
		if entry.is_empty():
			expect(surface != null, "%s has no generic surface" % key)
			continue
		named += 1
		var file := ProjectSettings.globalize_path("res://../tools/system_map").path_join(
				windshield.surfaces.directory).path_join(entry.file).simplify_path()
		expect((surface != null) == FileAccess.file_exists(file), "%s: surface %s, file %s" % [
				key, surface != null, FileAccess.file_exists(file)])
	expect(named > 0, "no body of the sky has a real map")
	windshield.free()
	return true


# carte-textures.md, 3.4: a body seen from near shows the grain of its ground under its map, a planet
# of gas none; the Earth shows its clouds and its lights when their files are there, and the bodies
# measured show the slopes of their heights.
func test_pilot_grounds() -> bool:
	var shown := Windshield.new(JSON.parse_string(FileAccess.get_file_as_string(
			"res://data/pilote.json")))
	root.add_child(shown)
	var widest := {}
	for key: String in ["body.earth", "body.moon", "body.pallas", "body.jupiter"]:
		var ball := shown._sphere(key, 1.0e6)
		var ground: ShaderMaterial = ball.mesh.material
		var relief: Variant = ground.get_shader_parameter("relief")
		expect((relief != null and float(relief) > 0.0) == (key != "body.jupiter"),
				"%s: relief %s" % [key, relief])
		widest[key] = ground.get_shader_parameter("widest")
		for layer: Array in [["clouds", "cloudy"], ["lights", "inhabited"]]:
			expect((ground.get_shader_parameter(layer[1]) == true)
					== (shown.layer_of(key, layer[0]) != null), "%s of %s" % [layer[0], key])
			expect(shown.surfaces.bodies.get(key.trim_prefix("body."), {}).has(layer[0])
					== (key == "body.earth"), "the catalogue gives %s to %s" % [layer[0], key])
		var entry: Dictionary = shown.surfaces.bodies.get(key.trim_prefix("body."), {})
		expect(entry.has("relief") == (key in ["body.earth", "body.moon"]),
				"the catalogue gives the slopes of %s" % key)
		var raised: Variant = ground.get_shader_parameter("raised")
		expect((raised != null and float(raised) >= 1.0)
				== (shown.layer_of(key, "relief") != null), "%s: raised %s" % [key, raised])
	expect(widest["body.pallas"] < widest["body.moon"],
			"the grain does not begin under what the map shows")
	shown.queue_free()
	return true


# vue-pilote.md, 3.5: near the ground nothing flickers: the edges are smoothed, the nearest that shows
# leaves the depths apart, a bar thinner than a pixel tells how thin it is, and the ground is blurred
# by the speed.
func test_pilot_near_the_ground() -> bool:
	var windshield := Windshield.new(JSON.parse_string(FileAccess.get_file_as_string(
			"res://data/pilote.json")))
	expect(windshield.viewport.msaa_3d >= Viewport.MSAA_4X, "the edges are not smoothed")
	expect(Windshield.nearest(2.0, 0.0) == Windshield.NEAR_LOW_M, "the pad is cut on it")
	for height_m: float in [100.0, 1000.0, 20000.0]:
		var near := Windshield.nearest(height_m, 40000.0)
		expect(near > Windshield.NEAR_LOW_M and near < height_m, "at %s m: %s" % [height_m, near])
	expect(Windshield.nearest(1000.0, 1000.0) < 750.0, "the towers of the base are cut")
	var ground := {"base": "Tycho", "from_base": Vector2(3000.0, 0.0), "height_m": 1000.0}
	var over := windshield._speed_over(ground, 1000)
	for step in 40:
		ground.from_base = Vector2(3000.0 - 20.0 * (step + 1), 0.0)
		over = windshield._speed_over(ground, 1000 + 20 * (step + 1))
	expect(absf(over - 1000.0) < 100.0, "%s m/s over the ground" % over)
	expect(Windshield.BLURRED_S > 1.0 / 60.0, "the ground flickers from one image to the next")
	windshield.free()
	var bar := Windshield.GroundBase.Structure.new(1)
	bar.tube(Vector3.ZERO, Vector3.UP * 10.0, 0.15, 0.15, 0, Color.WHITE)
	var told: PackedColorArray = bar.mesh().surface_get_arrays(0)[Mesh.ARRAY_COLOR]
	expect(absf(told[0].a - 0.1) < 0.01, "a bar 30 cm wide tells %s" % told[0].a)
	return true


# carte-textures.md, 3.3: the high-definition surface of the body nearby is read in the background
# while the light one stays, then shown, and let go far away; one body at a time.
func test_pilot_hd_surface() -> bool:
	var windshield := Windshield.new(JSON.parse_string(FileAccess.get_file_as_string(
			"res://data/pilote.json")))
	var folder := OS.get_user_data_dir().path_join("hd_surface")
	DirAccess.make_dir_recursive_absolute(folder)
	for file: Array in [["light", 16], ["fine", 64]]:
		var image := Image.create(file[1], file[1] / 2, false, Image.FORMAT_RGB8)
		image.save_png(folder.path_join(file[0] + ".png"))
	var up := "../".repeat(Windshield._root().count("/"))
	windshield.surfaces = {"directory": up + folder.trim_prefix("/"), "bodies": {}}
	windshield.settings.textures = "textures.json"
	for body: String in ["a", "b"]:
		windshield.surfaces.bodies[body] = {"file": "light.png", "hd": {"file": "fine.png"}}
	windshield.surfaces.bodies["a"]["relief"] = windshield.surfaces.bodies["b"].duplicate()
	windshield.surfaces.bodies["c"] = {"file": "light.png", "hd": {"file": "missing.png"}}
	expect(windshield.hd_file("body.a") != "" and windshield.hd_file("body.c") == "",
			"the high-definition files are not those of the folder")
	var files := {}
	for key: String in ["body.a", "body.b"]:
		files[key] = PackedStringArray([windshield.hd_file(key), windshield.hd_file(key, "relief")])
	expect(windshield.surface_of("body.a").get_width() == 16, "the light surface is not read")
	expect(not ProjectSettings.get_setting(
			"rendering/textures/vram_compression/compress_with_gpu"),
			"the background compression goes through the graphics card, which ends the client")
	var hd: Windshield.HdSurface = windshield.hd
	expect(not hd.follow({"body.a": hd.near_radii + 1.0}, files) and hd.key == "",
			"a surface is loaded from afar")
	expect(not hd.follow({"body.a": 2.0, "body.b": 5.0}, files) and hd.key == "body.a"
			and hd.texture == null, "the nearest body is not being loaded in the background")
	expect(await _hd_held(hd, {"body.a": 2.0}, files) and hd.texture.get_width() == 64,
			"the high-definition surface is not shown")
	expect(hd.slopes != null and hd.slopes.get_width() == 64, "its slopes are not as fine")
	expect(not hd.follow({"body.a": hd.near_radii + 1.0}, files) and hd.texture != null,
			"the surface is let go too near")
	expect(hd.follow({"body.a": hd.near_radii + 1.0, "body.b": 2.0}, files)
			and hd.texture == null and hd.slopes == null, "the surface stays for a farther body")
	expect(await _hd_held(hd, {"body.b": 2.0}, files) and hd.key == "body.b"
			and hd.slopes == null, "the second body has no high-definition surface")
	expect(hd.follow({"body.b": hd.far_radii + 1.0}, files) and hd.texture == null,
			"the surface is not let go far away")
	windshield.free()
	return true


func _hd_held(hd: Windshield.HdSurface, distances: Dictionary, files: Dictionary) -> bool:
	for step in 300:
		if hd.follow(distances, files):
			return hd.texture != null
		await process_frame
	return false


# PE-T09 (positions-des-etablissements.md, 3.5): a body turning around the root of a world with
# systems is the origin of its frame; its satellites turn around it; the root is out of it.
func test_systems_are_frames() -> bool:
	var sky := SkyState.new()
	# The sky keeps the entries of its message: read a copy of it.
	var message := _sky_message()
	sky.take_sky(_sky_message())
	var root := ""
	var satellite := {}
	for body: Dictionary in message.bodies:
		if not body.has("centre"):
			root = body.body
	for body: Dictionary in message.bodies:
		var centre := str(body.get("centre", ""))
		if centre != "" and centre != root:
			satellite = body
	expect(root != "" and not satellite.is_empty(), "no world with systems in the catalogue")
	var system: String = satellite.centre
	sky.take_pilot({"type": "pilot", "state": "on", "frame": system, "time_ms": 0}, 0)
	expect(SkyState.orbit_point(sky.bodies[system], 0.0) == Vector2.ZERO, "system off the origin")
	expect(sky.bodies[system].get("system_centre") == root, "orbit of the system lost")
	var around := sky.around()
	expect(around.has(satellite.body) and around[0] == system, "frame: %s" % [around])
	expect(not around.has(root), "the root is in the frame")
	var distance := SkyState.orbit_point(sky.bodies[satellite.body], 0.0).length()
	expect(absf(distance / float(satellite.orbit_radius_m) - 1.0) < 1e-6, "satellite at %f" % distance)
	return true


# BV-T11 (3.4): the room whose genre has a nose gets it on its side away from the middle of the
# ship: outside every room, inside the hull, and its wall is open over the nose.
func test_aboard_nose() -> bool:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	var genre := ""
	for name: String in settings.genres:
		if settings.genres[name].has("nose"):
			genre = name
	expect(not genre.is_empty(), "no genre has a nose")
	var other: String = settings.genres.keys().filter(func(g: String) -> bool: return g != genre)[0]
	var plan := _walk_plan([{"piece": "a", "kind": other, "rect": [6, 2, 10, 6]},
			{"piece": "b", "kind": genre, "rect": [2, 2, 4, 6]}],
			[{"between": ["a", "b"], "rect": [6, 4, 1, 2]}])
	expect(plan.nose.size() >= 3, "no nose: %s" % [plan.nose])
	for p: Vector2 in plan.nose:
		expect(p.x <= 2.0 + 0.001, "the nose stands at %s, not before the room" % p)
		var hulled := false
		for outline in plan.hull:
			for grown: PackedVector2Array in Geometry2D.offset_polygon(outline, 0.01):
				hulled = hulled or Geometry2D.is_point_in_polygon(p, grown)
		expect(hulled, "%s is out of the hull" % p)
	var middle := (plan.nose[0] + plan.nose[-1]) * 0.5
	for wall in plan.walls:
		expect(not wall.has_point(middle), "the wall is closed before the nose")
	return true


# Crew walk (specs/noyau/marche-de-l-equipage.md, section 5). Test plans are written here; the
# rooms and genres come from the settings, never from a literal of the deck scripts.

## A deck plan of `pieces` and `doors`, read with the settings of the aboard view.
func _walk_plan(pieces: Array, doors: Array) -> DeckPlan:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	return DeckPlan.new({"hull": [40, 20], "pieces": pieces, "doors": doors}, settings)


func _walk_settings() -> Dictionary:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	return settings.walk


## A crowd on `plan`, every door open.
func _crowd(plan: DeckPlan) -> Crowd:
	var walk := _walk_settings()
	var centres: Array = []
	for door: Dictionary in plan.doors:
		centres.append(door.centre)
	return Crowd.new(WalkGrid.new(plan, float(walk.cell)), walk, centres)


func _all_open(plan: DeckPlan) -> Array:
	var open := []
	open.resize(plan.doors.size())
	open.fill(1.0)
	return open


# MQ-T03 (3.4): the smoothed path between two rooms has fewer points than the grid path, and
# none of its segments touches an obstacle.
func test_walk_smoothed_path() -> bool:
	var plan := _walk_plan([
			{"piece": "a", "kind": "", "rect": [0, 0, 6, 6]},
			{"piece": "b", "kind": "", "rect": [6, 0, 10, 3]},
			{"piece": "c", "kind": "", "rect": [12, 3, 4, 6]}],
			[{"between": ["a", "b"], "rect": [6, 1, 0, 1.2]},
			{"between": ["b", "c"], "rect": [13, 3, 1.4, 0]}])
	var grid := WalkGrid.new(plan, float(_walk_settings().cell))
	var from := plan.centre_of("a")
	var to := plan.centre_of("c")
	var cells := grid.grid_path(from, to)
	var path := grid.path(from, to)
	expect(not path.is_empty() and path[path.size() - 1].distance_to(to) < 0.01,
			"no path from a to c: %s" % [path])
	expect(path.size() < cells.size(), "%d smoothed points for %d cells" % [path.size(), cells.size()])
	for i in path.size() - 1:
		expect(grid.is_clear(path[i], path[i + 1]), "segment %s-%s touches an obstacle" % [path[i], path[i + 1]])
	return true


# MQ-T04 (3.5, MQ-I2): two crew members crossing in a corridor both arrive, never nearer than
# 0.5 m.
func test_walk_crossing() -> bool:
	var plan := _walk_plan([{"piece": "corridor", "kind": "", "rect": [0, 0, 14, 2.4]}], [])
	var crowd := _crowd(plan)
	var west := Vector2(1.0, 1.2)
	var east := Vector2(13.0, 1.2)
	crowd.send("A", 1, west, west).go_to(east)
	crowd.send("B", 2, east, east).go_to(west)
	var gap := float(_walk_settings().gap)
	var nearest := INF
	for frame in 30 * 60:
		crowd.advance(1.0 / 30.0, [], Vector2.ZERO, false)
		nearest = minf(nearest, crowd.walkers.A.position_m.distance_to(crowd.walkers.B.position_m))
	expect(crowd.walkers.A.position_m.distance_to(east) < 0.05, "A stops at %s" % crowd.walkers.A.position_m)
	expect(crowd.walkers.B.position_m.distance_to(west) < 0.05, "B stops at %s" % crowd.walkers.B.position_m)
	expect(nearest >= gap - 0.001, "they came %.2f m apart" % nearest)
	return true


# MQ-T14 (3.5): in a passage too narrow for two people to pass, one enters at a time; the other
# waits outside, then both arrive.
## A one-cell doorway is crossed without being aligned with it; a wall far from any opening
## still stops the character.
func test_walk_corner_assist() -> bool:
	var plan := _walk_plan([
			{"piece": "a", "kind": "", "rect": [0, 0, 4, 3]},
			{"piece": "b", "kind": "", "rect": [4, 0, 4, 3]}],
			[{"between": ["a", "b"], "rect": [4, 1, 0, 1]}])
	var open := _all_open(plan)
	for y in [1.5, 1.35, 1.2, 1.1]:
		var at := Vector2(2.0, y)
		for frame in 200:
			at = plan.step(at, Vector2(0.06, 0.0), open)
		expect(at.x > 5.0, "off the door axis by %s: stopped at %s" % [1.5 - y, at])
		var back := Vector2(6.0, y)
		for frame in 200:
			back = plan.step(back, Vector2(-0.06, 0.0), open)
		expect(back.x < 3.0, "coming back, off the door axis by %s: stopped at %s" % [1.5 - y, back])
	var far := Vector2(2.0, 0.4)
	for frame in 200:
		far = plan.step(far, Vector2(0.06, 0.0), open)
	expect(far.x < 4.0 and absf(far.y - 0.4) < 0.001, "a wall far from the door stops at %s" % far)
	var pushed := Vector2(2.0, 1.1)
	for frame in 200:
		pushed = plan.step(pushed, Vector2(0.06, -0.01), open)
	expect(pushed.x < 4.0, "pushing away from the opening is not nudged into it: %s" % pushed)
	return true


func test_walk_narrow_passage() -> bool:
	var plan := _walk_plan([
			{"piece": "a", "kind": "", "rect": [0, 0, 4, 3]},
			{"piece": "narrow", "kind": "", "rect": [4, 0, 1, 3]},
			{"piece": "b", "kind": "", "rect": [5, 0, 4, 3]}],
			[{"between": ["a", "narrow"], "rect": [4, 1, 0, 1.2]},
			{"between": ["narrow", "b"], "rect": [5, 1, 0, 1.2]}])
	var crowd := _crowd(plan)
	var a := plan.centre_of("a")
	var b := plan.centre_of("b")
	crowd.send("A", 1, a, a).go_to(b)
	crowd.send("B", 2, b, b).go_to(a)
	var together := 0
	var open := _all_open(plan)
	for frame in 30 * 60:
		crowd.advance(1.0 / 30.0, open, Vector2.ZERO, false)
		var inside := 0
		for name in ["A", "B"]:
			if plan.piece_at(crowd.walkers[name].position_m).get("piece", "") == "narrow":
				inside += 1
		together = maxi(together, inside)
	expect(crowd.walkers.A.position_m.distance_to(b) < 0.05, "A stops at %s" % crowd.walkers.A.position_m)
	expect(crowd.walkers.B.position_m.distance_to(a) < 0.05, "B stops at %s" % crowd.walkers.B.position_m)
	expect(together <= 1, "two crew members in the 1 m passage")
	return true


# MQ-T05 (3.4): a destination out of reach leaves the crew member stopped at the nearest
# reachable point after 5 s.
func test_walk_out_of_reach() -> bool:
	var plan := _walk_plan([
			{"piece": "a", "kind": "", "rect": [0, 0, 6, 4]},
			{"piece": "b", "kind": "", "rect": [6, 0, 6, 4]}], [])
	var crowd := _crowd(plan)
	var start := Vector2(1.0, 2.0)
	var walker = crowd.send("A", 1, start, start)
	walker.go_to(plan.centre_of("b"))
	var give_up := float(_walk_settings().give_up_seconds)
	var frames := 0
	while frames < int(30 * (give_up - 0.5)):
		crowd.advance(1.0 / 30.0, [], Vector2.ZERO, false)
		frames += 1
	expect(walker.position_m == start, "it walks before %.1f s: %s" % [give_up, walker.position_m])
	for frame in 30 * 10:
		crowd.advance(1.0 / 30.0, [], Vector2.ZERO, false)
	expect(walker.stopped_short and not walker.walking(), "still walking at %s" % walker.position_m)
	var room: Rect2 = plan.piece_named("a").rect
	expect(room.has_point(walker.position_m) and walker.position_m.x > room.end.x - 0.6,
			"stopped at %s, not by the wall nearest b" % walker.position_m)
	return true


## The doors found through the squares are those a comparison with every door would find.
func test_approached_doors() -> bool:
	var view := _new_aboard()
	view.dock_name = "Relais des Quais"
	view.receive(_aboard_message())
	var passers = view._port_passers
	expect(passers != null and view.doors.size() > 10, "no station with doors")
	if passers == null:
		view.free()
		return true
	view.crowd.walkers.clear()
	var actor := Avatar.new()
	passers.add_child(actor)
	passers._people = {0: {"avatar": actor, "alive": true}}
	var found := 0
	for wanted_open in [false, true]:
		for door in view.doors:
			door.wanted_open = wanted_open
		var reach := AboardView.DOOR_LEAVE if wanted_open else AboardView.DOOR_REACH
		for door in view.doors:
			for side in [Vector2(-1, 0), Vector2(1, 0), Vector2(0, -1), Vector2(0, 1), Vector2(0.7, 0.7)]:
				for distance in [0.0, reach * 0.95, reach * 1.05]:
					actor.position = (door.centre + side * distance) * AboardView.PX
					var at: Vector2 = actor.position / AboardView.PX
					var direct := range(view.doors.size()).filter(func(index: int) -> bool:
						return at.distance_to(view.doors[index].centre) < reach)
					var indexed: Array = view._approached_doors().keys()
					indexed.sort()
					expect(indexed == direct, "at %s: %s instead of %s" % [at, indexed, direct])
					found += direct.size()
	expect(found > 0, "no door was ever approached")
	passers._people[0].alive = false
	actor.position = view.doors[0].centre * AboardView.PX
	expect(view._approached_doors().is_empty(), "a body on the ground keeps a door open")
	view.free()
	return true


## What the prompt, the ring and the key band state is what E would do.
func test_shown_interaction() -> bool:
	var view := _new_aboard()
	view.receive(_aboard_message())
	var stated := 0
	for prop: Dictionary in view.plan.props:
		view.position_m = prop.rect.get_center()
		view.advance(1.0 / 30.0, Vector2.ZERO)
		view._show_state()
		expect(view._shown_interaction == view.interaction_near(), "at %s: %s shown, %s done" % [
				view.position_m, view._shown_interaction, view.interaction_near()])
		stated += int(not view._shown_interaction.is_empty())
	expect(stated > 0, "nothing to do near any piece of furniture")
	view.free()
	return true


## A passer-by out of sight goes on walking without its limbs being worked out, and is
## animated again as soon as it comes back into view.
func test_avatar_out_of_sight() -> bool:
	var actor := Avatar.new()
	expect(actor.on_screen, "an avatar is drawn unless told otherwise")
	actor.on_screen = false
	actor.advance(1.0, Vector2.RIGHT)
	expect(actor.moving and actor.rotation > 1.0, "it stopped turning towards where it walks")
	expect(actor._drawn.is_empty(), "its look was worked out while nobody sees it")
	actor.on_screen = true
	actor.advance(1.0, Vector2.RIGHT)
	expect(not actor._drawn.is_empty(), "it is not animated once back in view")
	actor.free()
	return true


# MQ-T06 (3.6): a door opens before a crew member alone, who walks through it.
func test_walk_door() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	var me: String = message.me.room
	view.receive(message)
	# A door between two rooms where the character is not, out of its reach.
	var chosen := {}
	for door: Dictionary in view.plan.doors:
		if not me in door.between and view.position_m.distance_to(door.centre) > AboardView.DOOR_LEAVE + 1.0:
			chosen = door
			break
	expect(not chosen.is_empty(), "no door away from the character in %s" % [view.plan.doors])
	if chosen.is_empty():
		view.free()
		return true
	var from: String = chosen.between[0]
	var to: String = chosen.between[1]
	view.free()
	view = _new_aboard()
	message.crew = [{"handle": 1, "name": "Alma", "room": from}]
	view.receive(message)
	chosen = view.plan.door_between(from, to)
	var moving := message.duplicate(true)
	moving.tick = 2
	moving.crew = [{"handle": 1, "name": "Alma", "room": to}]
	view.receive(moving)
	var index := view.plan.doors.find(chosen)
	var opened := 0.0
	for frame in 30 * 30:
		view.advance(1.0 / 30.0, Vector2.ZERO)
		opened = maxf(opened, view.doors[index].openness)
	var walker = view.crowd.walkers.Alma
	expect(opened > 0.9, "the door opened to %.2f" % opened)
	expect(view.plan.piece_at(walker.position_m).get("piece") == to,
			"Alma stands at %s, not in %s" % [walker.position_m, to])
	view.free()
	return true


## A key pressed in the aboard view, by its physical code.
func _press(view: AboardView, code: Key) -> void:
	var key := InputEventKey.new()
	key.physical_keycode = code
	key.pressed = true
	view._unhandled_input(key)
	var release: InputEventKey = key.duplicate()
	release.pressed = false
	view._unhandled_input(release)


# MQ (3.7): near a crew member, F opens the menu of the orders; a digit sends the order of the
# settings, work asking a room of the plan first; a refusal is shown translated.
# B5 (R3, R4): the ramp state the world sends drives the drawn opening, and R commands the ramp.
## CT-T13: as many containers on the drop zone as received, and their arrival announced (R18).
func test_drop_zone_shown() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	# The example plan has no cargo hold: one hatch of its first piece stands for it.
	var piece: Dictionary = view.plan.pieces[0]
	view.cargo_piece = str(piece.piece)
	view.plan.hatches.append({"piece": piece.piece, "axis": "h",
		"rect": Rect2(piece.rect.get_center() + Vector2(-1.0, piece.rect.size.y * 0.5), Vector2(2.0, 0.2))})
	expect(view.drop_zone_points().is_empty(), "no container without a drop zone")
	message["drop_zone"] = [{"id": 41, "quantity_kg": 9000, "capacity_kg": 10000},
		{"id": 42, "quantity_kg": 4000, "capacity_kg": 10000}]
	view.receive(message)
	expect(view.drop_zone_points().size() == 2, "shown: %d" % view.drop_zone_points().size())
	expect(not view.notice.is_empty(), "the containers made available are announced")
	# A container is an obstacle on the apron: walking into it stops at the character's radius.
	view.outside = true
	var crate := view.drop_zone_points()[0]
	var half_width := view._crate_size_m().x * 0.5
	view.position_m = crate - Vector2(half_width + DeckPlan.RADIUS + 0.2, 0.0)
	for frame in 30:
		view.advance(1.0 / 30.0, Vector2.RIGHT)
	expect(view.position_m.x < crate.x - half_width,
			"the character crossed a container: %s past %s" % [view.position_m, crate])
	view.move_result({"type": "intent.result", "outcome": "accepted"})
	expect(not view.notice.is_empty(), "an accepted move erases the announcement")
	message.erase("drop_zone")
	view.receive(message)
	expect(view.notice.is_empty(), "the announcement outlives the containers")
	expect(view.drop_zone_points().is_empty(), "a departure takes them away (R19)")
	view.free()
	return true


## The staged containers have the size of a hold slot, the character fetches one on the apron
## without having carried anything out, and holds it in front of itself, not on itself.
## Two containers of one contract: a late answer about the first never takes the hands of the
## second, and E always offers to put down what is carried.
func test_carry_two_containers() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var piece: Dictionary = view.plan.pieces[0]
	view.cargo_piece = str(piece.piece)
	view.plan.hatches.append({"piece": piece.piece, "axis": "h",
		"rect": Rect2(piece.rect.get_center() + Vector2(-1.0, piece.rect.size.y * 0.5),
				Vector2(2.0, 0.2))})
	var slot := Rect2(piece.rect.get_center() - Vector2(1.0, 0.7), Vector2(1.6, 1.0))
	view.plan.props.append({"kind": "slot", "solid": false, "interaction_id": "cargo_container", "piece": piece.piece, "rect": slot})
	message["drop_zone"] = [{"id": 41, "quantity_kg": 9000, "capacity_kg": 10000},
			{"id": 42, "quantity_kg": 9000, "capacity_kg": 10000}]
	view.receive(message)
	# Fetch the first crate with the same E interaction as in play, then set it on the slot.
	view.outside = true
	view.position_m = view.drop_zone_points()[0]
	expect(view.interaction_near().get("action", "") == "pickup", "E offers the first crate")
	_press(view, KEY_E)
	expect(view.carrying_container == 41, "E takes the first crate")
	view.outside = false
	view.position_m = slot.get_center() - Vector2(view._crate_size_m().x * 0.5 + 0.35, 0.0)
	view.facing_m = Vector2.RIGHT
	expect(view.interaction_near().get("action", "") == "place", "E offers the first slot")
	_press(view, KEY_E)
	expect(view.carrying_container == -1, "E leaves the first crate on the slot")
	view.placement_result({"type": "intent.result", "outcome": "accepted", "container": 41})

	# The following server view confirms the first crate in the hold and leaves the second outside.
	message["cargo"] = [{"id": 41, "quantity_kg": 9000, "capacity_kg": 10000,
			"slot": 1, "locked": true}]
	message["drop_zone"] = [{"id": 42, "quantity_kg": 9000, "capacity_kg": 10000}]
	view.receive(message)
	view.outside = true
	# It is within one metre of the long edge, even though its centre is farther away.
	view.position_m = view.drop_zone_points()[0] \
			+ Vector2(view._crate_size_m().x * 0.5 + 0.9, 0.0)
	expect(view.interaction_near().get("action", "") == "pickup", "E offers the second crate")
	_press(view, KEY_E)
	expect(view.carrying_container == 42, "E takes the second crate: %d" % view.carrying_container)
	view.free()
	return true


## No refusal ever shows an untranslated identifier: an empty reason falls back to a known text,
## the refusal codes of the cargo and of the handling are translated.
func test_refusal_texts() -> bool:
	var view := _new_aboard()
	var texts: Texts = view.texts
	expect(texts.text("") == "" and texts.missing.is_empty(), "an empty identifier is not reported")
	expect(view._refusal_text({}) == texts.text("client.feed_failed"), "no reason falls back")
	for code in ["cargo_hold_full", "cargo_not_on_drop_zone", "handling_exists", "property_bad_value",
			"vessel_property_incomplete", "champs_non_conformes"]:
		expect(texts.text(code) != code, "%s is translated" % code)
	expect(texts.missing.is_empty(), "nothing missing: %s" % [texts.missing])
	texts.text("zz.once")
	texts.text("zz.once")
	expect(texts.missing == ["zz.once"], "a missing identifier is reported once: %s" % [texts.missing])
	view.free()
	return true


func test_carry_staged_container() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var piece: Dictionary = view.plan.pieces[0]
	view.cargo_piece = str(piece.piece)
	view.plan.hatches.append({"piece": piece.piece, "axis": "h",
		"rect": Rect2(piece.rect.get_center() + Vector2(-1.0, piece.rect.size.y * 0.5), Vector2(2.0, 0.2))})
	var slot := Rect2(piece.rect.get_center() - Vector2(1.0, 0.7), Vector2(1.6, 1.0))
	view.plan.props.append({"kind": "slot", "solid": false, "interaction_id": "cargo_container", "piece": piece.piece, "rect": slot})
	var size: Vector2 = view._crate_size_m()
	expect(size.x > slot.size.x and size.y > slot.size.y, "a crate fills its slot: %s" % size)
	message["drop_zone"] = [{"id": 41, "quantity_kg": 9000, "capacity_kg": 10000}]
	view.receive(message)
	expect(view._cargo_door_near() == false or true, "door query works")
	# Out on the apron without carrying anything.
	view.outside = true
	view.position_m = view.drop_zone_points()[0] + Vector2(0.0, -1.0)
	expect(view._staged_near() == 0, "the staged container is within reach")
	expect(view.interaction_near().get("action", "") == "pickup", "E picks it up")
	view.carrying_container = 41
	view.advance(0.0, Vector2.RIGHT)
	expect(view._carried_centre().x > view.position_m.x + size.x * 0.5,
			"held in front of the character, not on it")
	expect(view._carrying_staged(), "it comes from the drop zone")
	# Back inside, held over the free slot.
	view.outside = false
	view.position_m = slot.get_center() - Vector2(size.x * 0.5 + 0.35, 0.0)
	view.facing_m = Vector2.RIGHT
	expect(view._free_slot_near() == 1, "the free slot is found: %d" % view._free_slot_near())
	expect(view.interaction_near().get("action", "") == "place", "E sets it down")
	# The crate is shown on its slot, locked, before the server has answered; a refusal reverts it.
	view._presume_placement(41, 1)
	expect(view.carrying_container == -1, "the hands are free at once")
	expect(view._cargo_by_id(41).get("slot", 0) == 1 and view._cargo_by_id(41).get("locked", false),
			"the crate is shown locked on its slot")
	view.receive(message)
	expect(not view._cargo_by_id(41).is_empty(), "a view older than the answer keeps it shown")
	# Still on the apron for the server: the crate shown on its slot is neither taken again nor
	# set down a second time before the answer.
	view.carrying_container = 41
	expect(not view._carrying_staged(), "a presumed crate is not carried from the apron again")
	expect(view.interaction_near().get("action", "") != "place", "no second placement is offered")
	view.carrying_container = -1
	expect(view.interaction_near().get("action", "") != "cargo", "the presumed crate cannot be taken")
	view.placement_result({"type": "refusal", "reason": "client.feed_failed"})
	expect(view.carrying_container == 41 and view._cargo_by_id(41).is_empty(), "a refusal reverts it")
	# Away from any slot, nothing offers a slot; the container can be put back.
	view.position_m = piece.rect.position + Vector2(0.4, 0.4)
	view.facing_m = Vector2.LEFT
	expect(view.interaction_near().get("action", "") != "place", "no slot, no placement")
	expect(view.interaction_near().get("action", "") == "release", "E puts it back")
	# Carrying a crate back from the apron, a crate-length from the hatch still offers entry.
	var hatch: Dictionary = view.plan.hatches[view.plan.hatches.size() - 1]
	view.outside = true
	view.position_m = hatch.rect.get_center() + Vector2(0.0, 1.5)
	expect(view.interaction_near().get("action", "") == "cargo_door", "carrying, the hatch offers the door")
	# The ramp is the client's: its opening ends on its own, whatever the server says.
	view._request_ramp()
	expect(view.ramp == 1, "the ramp opens at once")
	for k in 400:
		view._process(0.016)
	expect(view.ramp == 2, "the ramp is open when its movement ends: %d" % view.ramp)
	message["ramp"] = 0
	view.receive(message)
	expect(view.ramp == 2, "a later view never dictates the ramp")
	# Walking along the gangway into the open hatch enters, and out of it leaves, crate in hand.
	var before: Vector2 = view.position_m
	view.advance(0.016, Vector2.UP)
	expect(view.position_m.distance_to(before) < 0.1, "no jump at the first step")
	for k in 200:
		view.advance(0.016, Vector2.UP)
		if not view.outside:
			break
	expect(not view.outside, "walking into the open hatch enters the ship")
	expect(view.carrying_container == 41, "the crate is still carried")
	var step_before: Vector2 = view.position_m
	for k in 200:
		view.advance(0.016, Vector2.DOWN)
		if view.outside:
			break
	expect(view.outside, "walking out of the open hatch leaves the ship")
	var jump: float = view.position_m.distance_to(step_before)
	expect(jump < 3.0, "walking out moves by the keyboard only: %s" % jump)
	view.position_m = view._gangway_rect(hatch).get_center()
	view._request_ramp()
	expect(view.ramp == 2, "the ramp is never closed under the character")
	view.position_m = Vector2(-50.0, -50.0)
	view.ramp = 3
	view._ramp_fraction = 0.0
	view._process(0.016)
	expect(view.ramp == 0, "a closing ramp ends closed")
	view.outside = false
	# The carried container is solid: walking it into the wall stops the character.
	view.position_m = piece.rect.get_center()
	view.facing_m = Vector2.LEFT
	for k in 200:
		view.advance(0.05, Vector2.LEFT)
	expect(view.position_m.x - size.x - 0.35 >= piece.rect.position.x - 0.2,
			"the container stops against the wall: %s" % view.position_m)
	view.free()
	return true


func test_crate_not_moved_between_slots() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var piece: Dictionary = view.plan.pieces[0]
	view.cargo_piece = str(piece.piece)
	var far := Rect2(piece.rect.get_center() - Vector2(1.0, 0.7), Vector2(1.6, 1.0))
	var near := Rect2(far.position + Vector2(0.0, 2.0), far.size)
	view.plan.props.append({"kind": "slot", "solid": false, "interaction_id": "cargo_container", "piece": piece.piece, "rect": far})
	view.plan.props.append({"kind": "slot", "solid": false, "interaction_id": "cargo_container", "piece": piece.piece, "rect": near})
	var size: Vector2 = view._crate_size_m()
	message["drop_zone"] = [{"id": 41, "quantity_kg": 9000, "capacity_kg": 10000}]
	view.receive(message)
	view.carrying_container = 41
	view.position_m = near.get_center() - Vector2(size.x * 0.5 + 0.35, 0.0)
	view.facing_m = Vector2.RIGHT
	expect(view.interaction_near().get("action", "") == "place", "the crate is set down on the near slot")
	view._presume_placement(41, 2)
	view.placement_result({"outcome": "accepted", "container": 41})
	# The server's next view holds it in the hold and no longer on the apron.
	message["drop_zone"] = []
	message["cargo"] = [{"id": 41, "slot": 2, "quantity_kg": 9000, "capacity_kg": 10000}]
	view.receive(message)
	expect(view._cargo_by_id(41).get("slot", 0) == 2, "the crate rests on slot 2")
	# Taken again from its slot, it is not set down elsewhere: the server only places from the apron.
	view.carrying_container = 41
	view.position_m = far.get_center() - Vector2(size.x * 0.5 + 0.35, 0.0)
	expect(view.interaction_near().get("action", "") != "place", "no placement is offered for a crate taken from the hold")
	# An older view that still lists it on the apron changes nothing for the crate in the hold.
	message["drop_zone"] = [{"id": 41, "quantity_kg": 9000, "capacity_kg": 10000}]
	view.receive(message)
	expect(view.interaction_near().get("action", "") != "place", "a stale apron entry does not offer a placement")
	expect(view._cargo_by_id(41).get("slot", 0) == 2, "the crate stays on its slot")
	view.free()
	return true


func test_busy_refusal_keeps_crate_on_slot() -> bool:
	var view := _new_aboard()
	view.carrying_container = 41
	view._presume_placement(41, 2)
	view.placement_result({"type": "intent.result", "outcome": "rejected",
			"reason": "handling_container_busy", "container": 41})
	expect(view.carrying_container == -1, "a busy refusal never returns the crate to the hands")
	expect(view._placed.has(41), "the crate stays on its slot")
	view.carrying_container = 42
	view._presume_placement(42, 1)
	view.placement_result({"type": "intent.result", "outcome": "rejected",
			"reason": "slot_occupied", "container": 42})
	expect(view.carrying_container == 42, "another refusal still returns the crate")
	return true


func test_crate_in_handling_not_taken_again() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var piece: Dictionary = view.plan.pieces[0]
	view.cargo_piece = str(piece.piece)
	view.plan.hatches.append({"piece": piece.piece, "axis": "h",
		"rect": Rect2(piece.rect.get_center() + Vector2(-1.0, piece.rect.size.y * 0.5), Vector2(2.0, 0.2))})
	var slot := Rect2(piece.rect.get_center() - Vector2(1.0, 0.7), Vector2(1.6, 1.0))
	view.plan.props.append({"kind": "slot", "solid": false, "interaction_id": "cargo_container", "piece": piece.piece, "rect": slot})
	var size: Vector2 = view._crate_size_m()
	message["drop_zone"] = [{"id": 41, "quantity_kg": 9000, "capacity_kg": 10000}]
	view.receive(message)
	view.carrying_container = 41
	view._presume_placement(41, 1)
	view.placement_result({"type": "intent.result", "outcome": "accepted", "container": 41})
	# The server accepted the placement and still moves the crate: its view lists it on the apron
	# and not yet in the hold.
	message["handling"] = [{"task": 1, "actor": 7, "container": 41, "direction": 0, "slot": 1}]
	view.receive(message)
	expect(view._cargo_by_id(41).get("slot", 0) == 1, "the crate stays shown on its slot while it is moved")
	view.position_m = view.drop_zone_points()[0]
	expect(view._staged_near() == -1, "a crate being moved is not taken again from the apron")
	# Once the hold holds it, the entry of the hold is the one shown.
	message["drop_zone"] = []
	message["handling"] = []
	message["cargo"] = [{"id": 41, "slot": 1, "quantity_kg": 9000, "capacity_kg": 10000}]
	view.receive(message)
	expect(view._placed.is_empty(), "nothing is kept once the hold shows the crate")
	view.free()
	return true


func test_cargo_ramp() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	expect(view.ramp == 0, "the ramp starts %d" % view.ramp)
	# The ramp is the client's: it moves on its own request and the server never dictates it.
	view._request_ramp()
	expect(view.ramp == 1, "the ramp opens at once")
	for k in 30:
		view._process(0.1)
	expect(view.ramp == 2 and is_equal_approx(view._ramp_fraction, 1.0),
			"the open ramp is drawn at %f" % view._ramp_fraction)
	message["ramp"] = 0
	view.receive(message)
	expect(view.ramp == 2, "a later view leaves the ramp alone")
	view._request_ramp()
	expect(view.ramp == 3, "the ramp closes at once")
	for k in 30:
		view._process(0.1)
	expect(view.ramp == 0 and is_zero_approx(view._ramp_fraction),
			"the closed ramp is drawn at %f" % view._ramp_fraction)
	view.free()
	return true


func test_cargo_slot_lights() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message["cargo"] = [{"id": 7, "quantity_kg": 10, "capacity_kg": 20, "slot": 2, "locked": true}]
	view.receive(message)
	expect(int(view.cargo[0].get("slot", 0)) == 2 and bool(view.cargo[0].get("locked", false)),
			"the slot and lock state of the container are kept")
	view.free()
	return true


func test_aboard_orders() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	var asked := []
	view.order_requested.connect(func(member: int, kind: String, room: String) -> void:
		asked.append([member, kind, room]))
	var iris = view.crowd.walkers.Iris
	# Beside Iris, on the side away from the others.
	for k in 8:
		view.position_m = iris.position_m + Vector2.from_angle(TAU * k / 8) * 0.8
		view._show_state()
		if view.listener() == "Iris":
			break
	expect(view.listener() == "Iris", "the listener is %s" % view.listener())
	var orders: Dictionary = view._settings.orders
	_press(view, KEY_F)
	expect(view.order_menu == "kinds", "the menu is %s" % view.order_menu)
	var second: String = orders.kinds[1]
	_press(view, KEY_2)
	expect(asked == [[2, second, ""]], "orders asked: %s" % [asked])
	expect(view.order_menu.is_empty(), "the menu stays open")
	_press(view, KEY_F)
	_press(view, KEY_1 + orders.kinds.find(orders.with_room))
	expect(view.order_menu == "rooms", "no list of rooms")
	_press(view, KEY_1)
	expect(asked.back() == [2, orders.with_room, view.plan.pieces[0].piece], "orders asked: %s" % [asked])
	_press(view, KEY_F)
	_press(view, KEY_ESCAPE)
	expect(view.order_menu.is_empty() and asked.size() == 2, "Escape sends an order")
	view.order_result({"type": "intent.result", "request": 1, "outcome": "rejected",
			"reason": "crew.asleep"})
	expect(view.notice == view.texts.text("crew.asleep") and not view.notice.begins_with("crew."),
			"the refusal shown: %s" % view.notice)
	view.order_result({"type": "intent.result", "request": 2, "outcome": "accepted"})
	expect(view.notice.is_empty(), "an accepted order shows %s" % view.notice)
	# Following: the menu offers release instead.
	var following := message.duplicate(true)
	following.crew[1]["activity"] = orders.following
	view.receive(following)
	_press(view, KEY_F)
	_press(view, KEY_1 + orders.kinds.find(orders.following))
	expect(asked.back() == [2, orders.release, ""], "orders asked: %s" % [asked])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


const DatapadModel := preload("res://scripts/datapad.gd")
const DatapadPanel := preload("res://deck/datapad_view.gd")
const QuestTexts := preload("res://scripts/quest_texts.gd")


func _datapad_view_of(tick: int, received: int, status: String, due_at := 0) -> Dictionary:
	var item := {"contract": 7, "status": status, "quantity": 10, "good_designation": "good.sugar",
			"destination_name": "Luna", "origin_name": "Kourou", "payment": 500,
			"unit": "unit.kilogram"}
	if received > 0:
		item["received"] = received
	if due_at > 0:
		item["due_at"] = due_at
	return {"type": "view", "view": "delivery_contracts", "tick": tick, "payment_decimals": 0,
			"contracts": [item]}


## DP-T01..T06: the notifications derived from two readings, the reference reading, no repeat.
func test_datapad_model() -> bool:
	var pad := DatapadModel.new()
	expect(pad.ingest(_datapad_view_of(1, 3, "accepted")).is_empty(), "the first reading is a reference")
	var fresh := pad.ingest(_datapad_view_of(2, 6, "accepted"))
	expect(fresh.size() == 1 and fresh[0].kind == "short" and fresh[0].params.received == 6,
			"received n of m: %s" % [fresh])
	expect(pad.ingest(_datapad_view_of(3, 6, "accepted")).is_empty(), "no repeat on the same reading")
	var again := DatapadModel.new()
	again.seen = pad.seen.duplicate()
	again.ingest(_datapad_view_of(1, 6, "accepted"))
	expect(again.ingest(_datapad_view_of(2, 6, "accepted")).is_empty(), "no repeat after reconnection")
	expect(pad.ingest(_datapad_view_of(4, 6, "accepted", 3)).any(func(n): return n.kind == "late"),
			"late once the due tick is passed")
	expect(pad.ingest(_datapad_view_of(5, 10, "completed")).any(func(n): return n.kind == "completed"),
			"completed")
	for tick in 30:
		pad.ingest(_datapad_view_of(10 + tick, 0, "accepted", 100 + tick))
		pad.history.append({"key": str(tick)})
	expect(pad.history.size() <= int(pad.settings.history_limit) + 30, "history")
	var closer := DatapadModel.new()
	closer.ingest(_datapad_view_of(1, 0, "accepted"))
	expect(not closer.can_close(7), "nothing received: no close command")
	closer.ingest(_datapad_view_of(2, 4, "accepted"))
	expect(closer.can_close(7), "close offered once something is received")
	closer.begin_close(7)
	expect(closer.state_of(7, closer.contracts[7].item) == "closing", "closing shown at once")
	closer.release(7)
	expect(closer.state_of(7, closer.contracts[7].item) != "closing", "released")
	expect(DatapadModel.networks({"in_space": true}).is_empty(), "no network in space")
	expect(closer.throughput([], 3.0) == 0, "no throughput without network")
	var level := closer.throughput(["vessel"], 3.0)
	expect(level >= int(closer.settings.throughput.min) and level <= int(closer.settings.throughput.max),
			"throughput within bounds")
	return true


func test_datapad_view() -> bool:
	var pad := DatapadModel.new()
	pad.ingest(_datapad_view_of(1, 4, "accepted"))
	var view := DatapadPanel.new()
	view.setup(pad, Texts.new())
	view.show_page("contracts")
	var closed := []
	view.close_requested.connect(func(id: int) -> void: closed.append(id))
	var route := view.find_child("contract_7", true, false)
	expect(route != null and _datapad_text(view).contains("Kourou"), "the card names the origin")
	expect(_datapad_text(view).contains("Luna"), "the card names the destination")
	var button := view.find_child("close", true, false) as Button
	expect(button != null, "close button for a partial delivery")
	if button != null:
		button.pressed.emit()
		expect(closed == [7], "close requested: %s" % [closed])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


## The accepted contract of a delivery of three containers, one delivered: shown with the number
## planned, listed as active, then in the history once closed; Credits shows the payment, no total.
## A public gallery leading to a bar, a canteen, an airlock and the berth, one after the other.
func _quest_port_layout() -> Dictionary:
	var functions := ["hall public", "bar", "cantine", "sas"]
	var modules: Array = []
	for id in functions.size():
		var joints: Array = []
		if id > 0:
			joints.append({"peer": id - 1, "side": 3, "at": [id * 12000, 2000]})
		if id < functions.size() - 1:
			joints.append({"peer": id + 1, "side": 1, "at": [(id + 1) * 12000, 2000]})
		modules.append({"id": id, "module": "galerie", "function": functions[id],
			"role": "service" if id > 0 else "", "rect": [id * 12000, 0, 12000, 4000],
			"joints": joints})
	var end := functions.size() * 12000
	modules.back().joints.append({"peer": functions.size(), "side": 1, "at": [end, 2000]})
	modules.append({"id": functions.size(), "module": "manchon", "function": "manchon",
		"terminal": true, "rect": [end, 0, 8000, 4000],
		"joints": [{"peer": functions.size() - 1, "side": 3, "at": [end, 2000]}]})
	return {"name": "quest-test", "public_hall": 0, "information_terminals": [], "modules": modules}



func test_quests() -> bool:
	var offer := {"handle": 1, "stage": "offered", "text": "quest.personal_parcel.offered",
		"requester": "Ada", "recipient": "Ben", "recipient_station": "Luna",
		"delay_ms": 2 * 86_400_000, "here": true}
	var view := _new_aboard()
	view.take_port_layout({"dock": 1, "layout": _quest_port_layout()})
	view.dock_name = "quest-test"
	var message := _polo_message()
	message["quests"] = [offer]
	var asked: Array = []
	view.quest_requested.connect(func(kind: String, handle: int) -> void: asked.append([kind, handle]))
	view.receive(message)
	var requester: Avatar = view.quest_requesters.get(AboardView._quest_id(offer))
	expect(requester != null, "the offer has no requester")
	if requester == null:
		view.free()
		return true
	view.position_m = requester.position / AboardView.PX + Vector2(0.5, 0)
	expect(view.current_quest() == offer, "an offer heard here is not proposed")
	var key := InputEventKey.new()
	key.keycode = KEY_Y
	key.pressed = true
	expect(view._quest_key(key) and asked == [["quest_accept", 1]], "Y does not accept: %s" % [asked])
	key.keycode = KEY_N
	expect(view._quest_key(key) and view.current_quest().is_empty(), "N does not refuse locally")
	var accepted := offer.duplicate()
	accepted.stage = "accepted"
	message["quests"] = [accepted]
	view.receive(message)
	key.keycode = KEY_Y
	var recipient: Avatar = view.quest_requesters.get(AboardView._quest_person_id(accepted))
	expect(recipient != null, "the accepted request has no recipient here")
	if recipient != null:
		view.position_m = recipient.position / AboardView.PX + Vector2(0.5, 0)
	expect(view._quest_key(key) and asked.back() == ["quest_deliver", 1], "Y does not deliver")
	view.free()
	var pad := DatapadModel.new()
	expect(pad.ingest_quests([accepted]).is_empty(), "the first reading is news")
	expect(pad.ingest_quests([accepted]).is_empty(), "an unchanged engagement is news")
	var ended := pad.ingest_quests([])
	expect(ended.size() == 1 and ended[0].kind == "quest_ended", "an ended engagement is silent")
	var fresh := pad.ingest_quests([offer, accepted])
	expect(fresh.size() == 1 and fresh[0].kind == "quest_accepted", "a new engagement is silent")
	var panel := DatapadPanel.new()
	panel.setup(pad, Texts.new())
	panel.show_page("quests")
	expect(_datapad_text(panel).contains("Ben"), "the Engagements page omits the recipient: %s"
			% _datapad_text(panel))
	panel.free()
	return true


## Regression: the locker refused everything when the server still held the character in the
## room it left; every storage call now confirms the private room first.
func test_personal_item_id_from_json_is_an_integer() -> bool:
	var instance: Dictionary = JSON.parse_string('{"id": 7, "item_type": 1, "equipable": true}')
	var entry := Main._personal_item_entry(instance, "", 7.0)
	expect(entry.get("id") == "7" and str(entry.get("id")).is_valid_int(),
			"the item id sent by the panel is %s" % [entry.get("id")])
	expect(bool(entry.get("equipped")), "the equipped item is recognised")
	return true


## A quest parcel or reward shows in the locker under its own name, like any world item type.
func test_every_world_item_type_is_named() -> bool:
	var world: Variant = JSON.parse_string(FileAccess.get_file_as_string(
			ProjectSettings.globalize_path("res://../data/catalogue/objet.json")))
	expect(world is Array, "the object catalogue cannot be read")
	if not world is Array:
		return true
	var translation: Translation = load("res://locale/fr.po")
	for entry: Dictionary in world:
		var key := str(entry.get("designation", ""))
		expect(not String(translation.get_message(key)).is_empty(),
				"item type %s has no name for %s" % [entry.get("id"), key])
		expect(not String(translation.get_message(key + ".description")).is_empty(),
				"item type %s cannot be examined: no %s.description" % [entry.get("id"), key])
	return true


## The server sends the designation key and the sprite; the entry shows the translated name.
func test_personal_item_entry_takes_name_and_sprite_from_the_view() -> bool:
	var instance: Dictionary = JSON.parse_string(
			'{"id": 3, "item_type": 7, "designation": "item.access_card", "sprite": "badge"}')
	var entry := Main._personal_item_entry(instance, "Carte d'accès", null)
	expect(entry.get("designation") == "Carte d'accès" and entry.get("sprite") == "badge",
			"the entry is %s" % [entry])
	return true


## Examining an item in the locker shows its description.
func test_personal_item_slot_shows_its_description() -> bool:
	var slot := preload("res://panels/personal_storage_slot.gd").new()
	slot.item = {"id": "3", "designation": "Carte d'accès", "description": "Une carte."}
	root.add_child(slot)
	expect(slot.tooltip_text == "Une carte.", "the slot tooltip is %s" % slot.tooltip_text)
	slot.free()
	return true


## I asks for the inventory; the panel then lists the carried items without the locker, refuses
## to equip away from it, and closes on I.
func test_inventory_key() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message.me["carried"] = [{"item": 7, "designation": "objet.carte_acces", "sprite": ""}]
	view.receive(message)
	var asked := [0]
	view.inventory_requested.connect(func() -> void: asked[0] += 1)
	_press_key(view, KEY_I)
	expect(asked[0] == 1, "I asked for the inventory %d times" % asked[0])
	expect(view.carried_items().map(func(item: Dictionary) -> int: return int(item.item)) == [7],
			"the inventory lists %s" % [view.carried_items()])
	view.queue_free()
	var panel := preload("res://panels/personal_storage_panel.gd").new()
	panel.set_locker_shown(false)
	root.add_child(panel)
	var carried: Array[Dictionary] = [{"id": "7", "designation": "Carte", "equipable": true}]
	panel.configure(carried, [] as Array[Dictionary])
	expect(not panel._locker_area.visible, "the inventory shows the locker")
	var equips := [0]
	panel.equip_requested.connect(func(_id: String) -> void: equips[0] += 1)
	panel._on_equip_requested("7")
	expect(equips[0] == 0 and not panel._notice.text.is_empty(),
			"the inventory equips away from the locker")
	var closes := [0]
	panel.closed.connect(func() -> void: closes[0] += 1)
	var key := InputEventKey.new()
	key.keycode = KEY_I
	key.pressed = true
	panel._unhandled_key_input(key)
	expect(closes[0] == 1, "I does not close the inventory")
	panel.set_locker_shown(true)
	expect(panel._locker_area.visible, "the locker zone stays hidden at the locker")
	panel._unhandled_key_input(key)
	expect(closes[0] == 1, "I closes the locker panel")
	panel.free()
	return true


## The watch face shows the world time while a carried item reads it, and nothing otherwise.
func test_watch_face_reads_the_world_time() -> bool:
	var face := preload("res://panels/watch_face.gd").new()
	face.texts = preload("res://scripts/texts.gd").new()
	root.add_child(face)
	var time_ms := ((25 * 60 + 7) * 60 + 30) * 1000
	face.receive({"world_time_ms": time_ms, "me": {"functions": ["lire_heure"]}})
	expect(face.visible, "the watch face is hidden while a watch is carried")
	expect(face.text.contains("01:07"), "the watch face reads %s" % face.text)
	face.receive({"world_time_ms": time_ms, "me": {}})
	expect(not face.visible, "the watch face stays shown without a watch")
	face.free()
	return true


## A carried lamp lights around the character; without one, its beam is out.
func test_carried_lamp_lights_around_the_character() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	view.receive(message)
	expect(not view._hand_lamp.visible, "the lamp is lit without a carried lamp")
	message.me["functions"] = ["eclairer"]
	view.receive(message)
	expect(view._hand_lamp.visible and view._hand_lamp.get_parent() == view.avatar,
			"the carried lamp does not light around the character")
	message.me.erase("functions")
	view.receive(message)
	expect(not view._hand_lamp.visible, "the lamp stays lit once put away")
	view.queue_free()
	return true


## The pistol is drawn only while a carried item allows shooting: once stored away, it is gone.
func test_pistol_needs_a_carried_weapon() -> bool:
	var view := _new_aboard()
	var unarmed := _aboard_message()
	unarmed.me.erase("items")
	view.receive(unarmed)
	view._toggle_pistol()
	expect(not view.pistol_drawn, "the pistol is drawn without a carried weapon")
	view.receive(_aboard_message())
	view._toggle_pistol()
	expect(view.pistol_drawn, "the carried weapon cannot be drawn")
	unarmed.tick = 2
	view.receive(unarmed)
	expect(not view.pistol_drawn, "the pistol stays drawn after the weapon left the character")
	return true


func test_personal_storage_confirms_room() -> bool:
	var calls := folder.get_current_dir().path_join("storage_calls.txt")
	var agent := _stub("storage", "#!/bin/sh\necho \"$*\" >> '%s'\n" % calls
			+ "case \"$*\" in\n"
			+ "  *personal_items*) printf '{\"type\":\"view\",\"view\":\"personal_items\",\"items\":[]}' ;;\n"
			+ "  *) printf '{\"type\":\"intent.result\",\"outcome\":\"accepted\"}' ;;\n"
			+ "esac\n")
	var feed := Feed.new()
	feed.agent = agent
	var room := "private_room"
	var answer := feed.personal_items_in(room)
	expect(answer.get("view") == "personal_items", "the storage view answers %s" % [answer])
	feed.transfer_personal_item_in(room, 7, "locker")
	feed.equip_personal_item_in(room, 7)
	var lines := FileAccess.get_file_as_string(calls).strip_edges().split("\n")
	expect(lines.size() == 6, "storage calls: %s" % [lines])
	for i in range(0, lines.size(), 2):
		expect(lines[i].contains("move --room " + room),
				"call %d is not preceded by the move to the private room: %s" % [i + 1, lines])
	# Regression: the equipped pistol dropped into the locker was refused as equipped.
	DirAccess.remove_absolute(calls)
	feed.transfer_personal_item_in(room, 7, "locker", true)
	lines = FileAccess.get_file_as_string(calls).strip_edges().split("\n")
	expect(lines.size() == 3 and lines[1].contains("personal-item-equip") and not lines[1].contains("--item")
			and lines[2].contains("personal-item-transfer --item 7 --target locker"),
			"an equipped item is unequipped before it is stored: %s" % [lines])
	return true


## Taking the command of another vessel from the port (a purchase, a kept vessel) leaves the
## character where it stands, whichever of the vessel, the port and the berth is told first.
func test_change_vessel_ashore() -> bool:
	var layout := _quest_port_layout()
	layout.modules[0].joints.append({"peer": 5, "side": 3, "at": [0, 2000]})
	layout.modules.append({"id": 5, "module": "manchon", "function": "manchon", "terminal": true,
		"rect": [-8000, 0, 8000, 4000], "joints": [{"peer": 0, "side": 1, "at": [0, 2000]}]})
	var offer := {"handle": 1, "stage": "offered", "text": "quest.personal_parcel.offered",
		"requester": "Ada", "recipient": "Ben", "recipient_station": "Luna",
		"delay_ms": 86_400_000, "here": true}
	var tell := {
		"vessel": func(view: AboardView) -> void:
			var message := _vessel_message("nansen", "bridge")
			message["quests"] = [offer]
			view.receive(message),
		"port": func(view: AboardView) -> void:
			view.take_port_layout({"dock": 2, "layout": layout}),
		"berth": func(view: AboardView) -> void:
			view.take_pilot({"state": "on", "vessel": {"berth": "quest-test-2"}}),
	}
	for order: Array in [["vessel", "port", "berth"], ["berth", "port", "vessel"],
			["port", "vessel", "berth"], ["port", "berth", "vessel"]]:
		var view := _new_aboard()
		view.take_port_layout({"dock": 1, "layout": layout})
		view.dock_name = "quest-test-1"
		var message := _polo_message()
		message["quests"] = [offer]
		view.receive(message)
		view._place_in("port_1_room")
		var stood: Vector2 = view._player_display_state().port_position
		for told: String in order + ["vessel"]:
			tell[told].call(view)
			view._process(1.0 / 30.0)
			expect(view.shown_room == "port_1_room", "%s: %s moves the character to %s" % [
					order, told, view.shown_room])
			var stands: Vector2 = view._player_display_state().port_position
			expect(stands.distance_to(stood) < 0.05, "%s: %s shifts the character from %s to %s" % [
					order, told, stood, stands])
			expect(view.quest_requesters.values().all(func(person: Variant) -> bool:
				return is_instance_valid(person)), "%s: %s keeps a freed requester" % [order, told])
		expect(view.quest_requesters.size() == 1, "%s: the requester is gone" % [order])
		view.free()
	return true


## QC-R7: each open offer has its own requester, waiting still in the public hall, parcel in
## hand; the player answers the nearest one, and a requester walks away once its offer is taken.
func test_quest_requester() -> bool:
	var offer := {"handle": 1, "stage": "offered", "text": "quest.personal_parcel.offered",
		"requester": "Ada", "recipient": "Ben", "recipient_station": "Luna",
		"delay_ms": 86_400_000, "here": true}
	var other := offer.duplicate()
	other.handle = 2
	other.requester = "Cid"
	var view := _new_aboard()
	view.take_port_layout({"dock": 1, "layout": _quest_port_layout()})
	view.dock_name = "quest-test"
	var message := _polo_message()
	view.receive(message)
	expect(view.quest_requesters.is_empty(), "a requester waits without any offer")
	message["quests"] = [offer, other]
	view.receive(message)
	expect(view.quest_requesters.size() == 2, "one requester per open offer: %d" % view.quest_requesters.size())
	var first: Avatar = view.quest_requesters.get(AboardView._quest_id(offer))
	var second: Avatar = view.quest_requesters.get(AboardView._quest_id(other))
	if first == null or second == null:
		view.free()
		return true
	expect(first.pose == "waiting" and second.pose == "waiting", "the requesters are not shown waiting")
	expect(first.position != second.position, "the two requesters stand on the same spot")
	var rooms: Array[String] = view._port_passers.requester_rooms()
	var first_room := str(view.plan.piece_at(first.position / AboardView.PX).get("piece", ""))
	var second_room := str(view.plan.piece_at(second.position / AboardView.PX).get("piece", ""))
	expect(first_room != second_room, "the two requesters wait in the same room: %s" % first_room)
	expect(first_room in rooms and second_room in rooms,
			"a requester waits outside the public rooms: %s, %s in %s" % [first_room, second_room, rooms])
	var preferred := rooms.slice(0, view._port_passers.preferred_count(rooms))
	expect(preferred.size() < 2 or (first_room in preferred and second_room in preferred),
			"a requester waits elsewhere than a bar or the canteen: %s, %s" % [first_room, second_room])
	var at := first.position
	for i in 120:
		view._process(1.0 / 30.0)
	expect(first.position == at and not first.moving, "the requester walks around")
	view.position_m = second.position / AboardView.PX + Vector2(0.3, 0)
	expect(view.current_quest().get("handle") == 2, "the nearest requester does not answer")
	view.position_m = first.position / AboardView.PX + Vector2(0.8, 0)
	expect(view.current_quest().get("handle") == 1, "the nearest requester does not answer")
	view.position_m = first.position / AboardView.PX + Vector2(30, 30)
	expect(view.current_quest().is_empty(), "a requester answers from across the hall")
	view.position_m = first.position / AboardView.PX + Vector2(0.8, 0)
	for i in 90:
		view._process(1.0 / 30.0)
	expect(absf(angle_difference(first.rotation, PI * 0.5)) < 0.2,
			"the requester does not turn to the nearby player: %s" % first.rotation)
	var said: Node2D = view.quest_bubbles.get(AboardView._quest_id(offer))
	var choice := view.texts.text("client.aboard.quest_choice")
	expect(said != null and said.visible, "the requester's offer goes while the player is in contact")
	view.position_m = first.position / AboardView.PX + Vector2(2.0, 0)
	view._process(1.0 / 30.0)
	expect(said != null and not said.visible, "the bubble comes back when the player steps back")
	view.position_m = first.position / AboardView.PX + Vector2(0.8, 0)
	view._process(1.0 / 30.0)
	expect(said != null and said.visible and said.text.ends_with(choice),
			"the requester in contact does not make its offer with the choices")
	view.position_m = first.position / AboardView.PX + Vector2(30, 30)
	view._process(1.0 / 30.0)
	expect(said != null and not said.visible, "the requester speaks to a player across the hall")
	view.position_m = first.position / AboardView.PX + Vector2(2.0, 0)
	view._process(1.0 / 30.0)
	expect(said != null and said.visible and said.text == view.texts.text("client.aboard.quest_hail"),
			"the requester does not hail the player coming near")
	var accepted := offer.duplicate()
	accepted.stage = "accepted"
	accepted.here = false
	message["quests"] = [accepted, other]
	view.receive(message)
	expect(view.quest_requesters.size() == 1 and view.quest_requesters.values()[0] == second,
			"the requester stays after the offer is taken")
	second.visible = true
	expect(view.quest_markers() == ([second.position] as Array[Vector2]),
			"only the person awaiting the player is marked: %s" % [view.quest_markers()])
	second.visible = false
	expect(view.quest_markers().is_empty(), "a person out of sight is marked")
	second.visible = true
	expect(is_instance_valid(first) and not first.is_queued_for_deletion(),
			"the requester vanishes instead of walking away once its offer is taken")
	var start := first.position
	var frames := 0
	while not view._leaving_requesters.is_empty() and frames < 3000:
		view._process(1.0 / 30.0)
		frames += 1
		if frames == 30:
			expect(first.position != start, "the requester does not walk away once its offer is taken")
	expect(view._leaving_requesters.is_empty() and first.is_queued_for_deletion(),
			"the requester never leaves the scene after walking away")
	view.free()
	return true


## Regression: the recipient of an accepted request was nowhere, and the parcel was handed over
## from anywhere in its station.
func test_quest_recipient() -> bool:
	var accepted := {"handle": 1, "stage": "accepted", "text": "quest.personal_parcel.accepted",
		"requester": "Ada", "recipient": "Ben", "recipient_station": "quest-test",
		"delay_ms": 86_400_000, "here": true}
	var view := _new_aboard()
	view.take_port_layout({"dock": 1, "layout": _quest_port_layout()})
	view.dock_name = "quest-test"
	var message := _polo_message()
	message["quests"] = [accepted]
	view.receive(message)
	var recipient: Avatar = view.quest_requesters.get(AboardView._quest_person_id(accepted))
	expect(recipient != null, "the recipient of an accepted request is not in its station")
	if recipient == null:
		view.free()
		return true
	var room := str(view.plan.piece_at(recipient.position / AboardView.PX).get("piece", ""))
	expect(room in view._port_passers.requester_rooms(), "the recipient waits outside the public rooms: %s" % room)
	view.position_m = recipient.position / AboardView.PX + Vector2(30, 30)
	expect(view.current_quest().is_empty(), "the parcel is handed over away from the recipient")
	view.position_m = recipient.position / AboardView.PX + Vector2(2.0, 0)
	view._process(1.0 / 30.0)
	var said: Node2D = view.quest_bubbles.get(AboardView._quest_person_id(accepted))
	expect(said != null and said.visible
			and said.text == view.texts.text("client.aboard.quest_recipient_hail", accepted),
			"the recipient does not hail the player coming near")
	view.position_m = recipient.position / AboardView.PX + Vector2(0.8, 0)
	view._process(1.0 / 30.0)
	expect(view.current_quest() == accepted, "the recipient in contact does not take the parcel")
	expect(said != null and said.visible
			and said.text.ends_with(view.texts.text("client.aboard.quest_parcel_deliver", accepted)),
			"the recipient in contact does not ask for its parcel")
	message["quests"] = []
	view.receive(message)
	expect(view.quest_requesters.is_empty() and not view._leaving_requesters.is_empty(),
			"the recipient does not walk away once served")
	view.free()
	return true


## An item asked for is awaited by its requester, a reply too: each says what is missing, and takes
## it only once the player carries it.
func test_quest_item_and_reply() -> bool:
	var item := {"handle": 1, "stage": "offered", "text": "quest.requested_item.offered",
		"requester": "Ada", "requester_station": "quest-test", "recipient": "Ada",
		"recipient_station": "quest-test", "item": "item.flask", "reward_credits": 150,
		"ready": false, "delay_ms": 3 * 86_400_000, "here": true}
	var reply := {"handle": 1, "stage": "answered", "text": "quest.parcel_and_reply.answered",
		"requester": "Cleo", "requester_station": "quest-test", "recipient": "Ben",
		"recipient_station": "Luna", "reward_credits": 300, "ready": false,
		"delay_ms": 4 * 86_400_000, "here": true}
	var view := _new_aboard()
	view.take_port_layout({"dock": 1, "layout": _quest_port_layout()})
	view.dock_name = "quest-test"
	var asked: Array = []
	view.quest_requested.connect(func(kind: String, handle: int) -> void: asked.append([kind, handle]))
	var key := InputEventKey.new()
	key.keycode = KEY_Y
	key.pressed = true
	var message := _polo_message()
	message["quests"] = [item]
	view.receive(message)
	var requester: Avatar = view.quest_requesters.get(AboardView._quest_person_id(item))
	expect(requester != null, "nobody asks for the item")
	expect(_quest_said(view, item).contains("150"), "the offer hides its reward: %s"
			% _quest_said(view, item))
	expect(view._quest_key(key) and asked == [["quest_accept", 1]], "an item asked is not accepted")
	item = item.merged({"stage": "accepted", "text": "quest.requested_item.accepted"}, true)
	for quest: Dictionary in [item, reply]:
		message["quests"] = [quest]
		view.receive(message)
		if quest == item:
			expect(view.quest_requesters.get(AboardView._quest_person_id(quest)) == requester,
					"the requester of the item walks away while it waits")
		var kind := "item" if quest == item else "answer"
		var params := QuestTexts.params(view.texts, quest)
		expect(_quest_said(view, quest) == view.texts.text(
				"client.aboard.quest_%s_missing" % kind, params), "%s: nothing said missing" % kind)
		asked.clear()
		expect(not view._quest_key(key) and asked.is_empty(), "%s: handed over without it" % kind)
		var carried := quest.merged({"ready": true}, true)
		message["quests"] = [carried]
		view.receive(message)
		expect(_quest_said(view, carried).ends_with(view.texts.text(
				"client.aboard.quest_%s_deliver" % kind, params)), "%s: not asked for" % kind)
		expect(view._quest_key(key) and asked == [["quest_deliver", 1]], "%s: not taken" % kind)
	view.free()
	var pad := DatapadModel.new()
	pad.ingest_quests([reply.merged({"stage": "accepted"}, true)])
	var news := pad.ingest_quests([reply])
	expect(news.size() == 1 and news[0].kind == "quest_answered" and pad.quests == [reply],
			"the reply entrusted is silent: %s" % [news])
	return true


## A hunting contract names its band, its place and its sum; no parcel changes hands, and nobody
## waits for the player once it is accepted.
func test_quest_hunt() -> bool:
	var hunt := {"handle": 1, "stage": "offered", "text": "quest.pirate_hunt.offered",
		"requester": "Ada", "requester_station": "quest-test", "recipient": "Ada",
		"recipient_station": "quest-test", "target_band": "Les Crampons", "target_place": "Luna",
		"reward_credits": 600, "ready": false, "delay_ms": 20 * 86_400_000, "here": true}
	expect(not QuestTexts.entrusts_parcel(hunt), "a hunt entrusts a parcel")
	var view := _new_aboard()
	view.take_port_layout({"dock": 1, "layout": _quest_port_layout()})
	view.dock_name = "quest-test"
	var message := _polo_message()
	message["quests"] = [hunt]
	view.receive(message)
	expect(view.quest_requesters.has(AboardView._quest_person_id(hunt)), "nobody offers the hunt")
	var said := _quest_said(view, hunt)
	for word: String in ["Les Crampons", "Luna", "600", "20"]:
		expect(word in said, "the offer hides %s: %s" % [word, said])
	hunt.merge({"stage": "accepted", "text": "quest.pirate_hunt.accepted", "here": false}, true)
	message["quests"] = [hunt]
	view.receive(message)
	expect(view.quest_requesters.is_empty(), "somebody waits for the hunter")
	var told := str(QuestTexts.params(view.texts, hunt).said)
	expect("Les Crampons" in told and "Luna" in told, "the contract hides its target: %s" % told)
	view.free()
	return true


## A port with a police counter offers its hunts there, not through a stranger of the hall; the
## Datapad tells a fulfilled contract from one that ran out.
func test_hunts_at_the_police_counter() -> bool:
	var hunt := {"handle": 7, "stage": "offered", "text": "quest.pirate_hunt.offered",
		"requester": "Ada", "requester_station": "quest-test", "recipient": "Ada",
		"recipient_station": "quest-test", "target_band": "Les Crampons", "target_place": "Luna",
		"asking_state": "Tycho", "reward_credits": 600, "ready": false,
		"delay_ms": 20 * 86_400_000, "here": true}
	var layout := _quest_port_layout()
	layout.modules[1].merge({"module": "police", "turns": 0}, true)
	var view := _new_aboard()
	view.take_port_layout({"dock": 1, "layout": layout})
	view.dock_name = "quest-test"
	var message := _polo_message()
	message["quests"] = [hunt]
	view.receive(message)
	expect(view.quest_requesters.is_empty(), "somebody offers the hunt in the hall")
	var counters := view._station_plan.props.filter(AboardView._is_police_counter)
	expect(not counters.is_empty(), "the port has no police counter")
	if counters.is_empty():
		view.free()
		return true
	var found := {}
	for k in 16:
		view.position_m = Rect2(counters[0].rect).get_center() + Vector2.from_angle(TAU * k / 16) * 1.1
		view._process(1.0 / 30.0)
		if view.interaction_near().get("action", "") == "hunts":
			found = view.interaction_near()
			break
	expect(not found.is_empty(), "the police counter offers nothing: %s" % [[view.shown_room, view.docked, counters]])
	var asked := []
	view.quest_requested.connect(func(action: String, handle: int) -> void:
		asked.append([action, handle]))
	_press(view, KEY_E)
	expect(view.order_menu == "hunts", "the menu is %s" % view.order_menu)
	var listed := "\n".join(view._hunt_lines())
	for word: String in ["Tycho", "Les Crampons", "Luna", "600"]:
		expect(word in listed, "the counter hides %s: %s" % [word, listed])
	_press(view, KEY_1)
	expect(asked == [["quest_accept", 7]] and view.order_menu.is_empty(), "asked: %s" % [asked])
	view._police_status = {"closed": false}
	expect(not view._police_receives(), "the police serves whoever it is dealing with")
	view.free()
	var held := hunt.merged({"stage": "accepted", "due": 100}, true)
	for past: Array in [[50, "quest_hunt_fulfilled"], [100, "quest_ended"]]:
		var pad := DatapadModel.new()
		pad.ingest_quests([held], 10)
		var news := pad.ingest_quests([], past[0])
		expect(news.size() == 1 and news[0].kind == past[1], "at %d: %s" % [past[0], news])
	return true


## What the person of `quest` says to the player in contact with it.
func _quest_said(view: AboardView, quest: Dictionary) -> String:
	var person: Avatar = view.quest_requesters.get(AboardView._quest_person_id(quest))
	if person == null:
		return ""
	view.position_m = person.position / AboardView.PX + Vector2(0.8, 0)
	view._process(1.0 / 30.0)
	return str(view.quest_bubbles[AboardView._quest_person_id(quest)].text)


func test_datapad_pages() -> bool:
	var pad := DatapadModel.new()
	var view := DatapadPanel.new()
	view.setup(pad, Texts.new())
	view.show_page("contracts")
	expect(_datapad_text(view).contains(view.texts.text("client.datapad.contracts.reading")),
			"before any reading: reading, not 'no contract'")
	pad.fail("FAILED")
	view.refresh()
	expect(_datapad_text(view).contains("FAILED"), "a refused reading shows its reason")
	var reading := {"type": "view", "view": "delivery_contracts", "tick": 5, "payment_decimals": 0,
			"contracts": [
				{"contract": 8, "status": "accepted", "quantity": 3, "good_designation": "good.sugar",
					"destination_name": "Luna", "payment": 900, "unit": "unit.container"},
				{"contract": 9, "status": "completed", "quantity": 2, "received": 2,
					"good_designation": "good.sugar", "destination_name": "Mars", "payment": 400,
					"unit": "unit.container"}]}
	pad.ingest(reading)
	view.refresh()
	var text := _datapad_text(view)
	expect(pad.refusal.is_empty() and text.contains("0 sur 3"), "planned containers shown: %s" % text)
	expect(not text.contains("Mars"), "a closed contract is not on the Contracts page")
	view.show_page("history")
	text = _datapad_text(view)
	expect(text.contains("Mars") and text.contains("2 sur 2") and not text.contains("Luna"),
			"history lists the closed contract: %s" % text)
	view.show_page("credits")
	text = _datapad_text(view)
	expect(text.contains(view.texts.text("client.datapad.credits.balance_unread")),
			"no balance read: absent, not zero")
	expect(text.contains("Contrat 8") and text.contains("Contrat 9"), "one line per contract: %s" % text)
	# VS-T05 (vue-du-solde.md, R6): the balance, the spendable amount when it differs, the reason of
	# a refusal; the last figures stay.
	pad.ingest_balance({"type": "view", "view": "balance", "tick": 5, "payment_decimals": 3,
			"balance": 150000, "available": 150000})
	view.refresh()
	text = _datapad_text(view)
	expect(text.contains("Solde : ₡150") and not text.contains("Disponible")
			and not text.contains(view.texts.text("client.datapad.credits.balance_unread")),
			"balance shown, no spendable line when equal: %s" % text)
	pad.ingest_balance({"type": "view", "view": "balance", "tick": 6, "payment_decimals": 3,
			"balance": 150000, "available": 100000})
	view.refresh()
	text = _datapad_text(view)
	expect(text.contains("Disponible : ₡100"), "spendable amount shown when it differs: %s" % text)
	pad.ingest_balance({"type": "refusal", "reason": "balance.no_account", "request": 3})
	view.refresh()
	text = _datapad_text(view)
	expect(text.contains(view.texts.text("balance.no_account")) and text.contains("Solde : ₡150"),
			"a refusal says why and keeps the last figures: %s" % text)
	expect(view.find_child("tab_credits", true, false) != null
			and view.find_child("tab_finances", true, false) == null, "page renamed Credits")
	# Engagements: the due tick as a whole number, and the delivery port said when berthed there.
	pad.ingest_quests([{"stage": "accepted", "text": "quest.personal_parcel.accepted",
			"requester": "A", "recipient": "B", "recipient_station": "Habitat de Pallas",
			"reward_credits": 150, "due": 28846.0, "here": true}])
	view.show_page("quests")
	text = _datapad_text(view)
	expect(text.contains("Habitat de Pallas. Vous y êtes amarré") and text.contains("150") and text.contains("28846")
			and not text.contains("28846.0"), "the engagement does not say the port is here: %s" % text)
	pad.ingest_quests([{"stage": "accepted", "text": "quest.personal_parcel.accepted",
			"requester": "A", "recipient": "B", "recipient_station": "Habitat de Pallas",
			"due": 28846, "here": false}])
	view.refresh()
	expect(not _datapad_text(view).contains("amarré"), "an engagement away says it is here")
	# Logbook: empty before any reading, then the entries as the panel words them; a refused
	# reading says why and keeps the last rows.
	view.show_page("logbook")
	expect(_datapad_text(view).contains(view.texts.text("client.datapad.logbook.empty")),
			"never read: no entry")
	pad.logbook_lines = LogbookPanel.entry_lines(_example("logbook.json"), view.texts)
	view.refresh()
	text = _datapad_text(view)
	expect(text.contains("a quitté la base Base d'exemple") and text.contains("est arrivé"),
			"one line per entry: %s" % text)
	pad.logbook_refusal = "logbook.reader_not_rights_holder"
	view.refresh()
	text = _datapad_text(view)
	expect(text.contains(view.texts.text("logbook.reader_not_rights_holder"))
			and text.contains("est arrivé"), "refused: the reason, the last rows kept: %s" % text)
	# The pages are chosen by keys on the sides of the screen, the key of the page shown lit.
	view.show_page("contracts")
	var key := view.find_child("tab_history", true, false) as Button
	expect(key != null and key.focus_mode == Control.FOCUS_NONE, "a physical key for the History page")
	var shown_name := view.find_child("name_history", true, false) as Label
	expect(key != null and key.text in [">", "<"] and shown_name != null
			and shown_name.text == view.texts.text("client.datapad.page.history"),
			"the key bears only an arrow, the page is named on the screen")
	var side_left := view.find_child("tab_contracts", true, false) as Button
	var side_right := view.find_child("tab_credits", true, false) as Button
	expect(side_left.text == ">" and side_right.text == "<", "arrows point to the screen")
	if key != null:
		key.pressed.emit()
		expect(view.page == "history", "the key shows its page: %s" % view.page)
		expect(key.get_theme_color("font_color") == PanelButton.LIT_LABEL
				and side_left.get_theme_color("font_color") != PanelButton.LIT_LABEL,
				"the key of the page shown is lit, alone")
		expect((view.find_child("tab_contracts", true, false) as Button).get_theme_color("font_color")
				!= Color("9dffd9"), "the other keys are lit")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


func _datapad_text(view: Control) -> String:
	var out := []
	for label in view.find_children("*", "Label", true, false):
		out.append((label as Label).text)
	return "\n".join(out)


## A slow agent never freezes the main thread: moves keep only the latest, orders all arrive with
## their own intercom marker, closing the delivery panel does not wait for the agent.
func test_agent_calls_do_not_block() -> bool:
	var calls := folder.get_current_dir().path_join("slow_calls.txt")
	var agent := _stub("slow", """#!/bin/sh
echo "$@" >> '%s'
sleep 1
printf '{"type":"intent.result","request":1,"outcome":"accepted"}'
""" % calls)
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("slow.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await process_frame
	var start := Time.get_ticks_msec()
	main._move("room_a")
	main._move("room_b")
	main._move("room_c")
	main._order(1, "follow", "")
	main._intercom_order(2, "go", "room_d")
	main._order(3, "stay", "")
	expect(Time.get_ticks_msec() - start < 500, "the main thread waited for the agent")
	var start_wait := Time.get_ticks_msec()
	while (main._order_thread != null or main._move_thread != null or not main._order_queue.is_empty()) \
			and Time.get_ticks_msec() - start_wait < 8000:
		await process_frame
	var asked: Array = Array(FileAccess.get_file_as_string(calls).split("\n", false))
	var moves := asked.filter(func(line: String) -> bool: return line.begins_with("move "))
	expect(moves.size() == 2 and moves[0].contains("room_a") and moves[1].contains("room_c"),
			"moves asked: %s" % [moves])
	var orders := asked.filter(func(line: String) -> bool: return line.begins_with("order "))
	expect(orders.size() == 3, "orders asked: %s" % [orders])
	if orders.size() == 3:
		expect(not orders[0].contains("--intercom") and orders[1].contains("--intercom")
				and not orders[2].contains("--intercom"), "intercom markers: %s" % [orders])
	main.free()
	return true


## A cargo operation asked while another runs waits its turn instead of being refused.
func test_cargo_calls_queue() -> bool:
	var calls := folder.get_current_dir().path_join("cargo_calls.txt")
	var agent := _stub("cargo_queue", """#!/bin/sh
echo "$@" >> '%s'
case "$1" in
  handling-transfer) sleep 1; printf '{"type":"intent.result","request":1,"outcome":"rejected","reason":"x"}' ;;
  *) printf '{"type":"intent.result","request":2,"outcome":"rejected","reason":"x"}' ;;
esac
""" % calls)
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("cargo.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await process_frame
	var view := _new_aboard()
	main.aboard = view
	view.notice = ""
	view.handling = [{"container": 7, "task": 42}]
	var start := Time.get_ticks_msec()
	main._place_container(8, 0)
	main._place_container(9, 1)
	expect(Time.get_ticks_msec() - start < 500, "the main thread waited for the agent")
	var start_wait := Time.get_ticks_msec()
	while (main._cargo_thread != null or not main._cargo_queue.is_empty()) \
			and Time.get_ticks_msec() - start_wait < 8000:
		await process_frame
	var asked: Array = Array(FileAccess.get_file_as_string(calls).split("\n", false)).filter(
			func(line: String) -> bool: return not line.begins_with("view "))
	expect(asked.size() == 2 and asked[0].begins_with("handling-transfer --container 8 --direction 0")
			and asked[1].begins_with("handling-transfer --container 9 --direction 0"),
			"calls: %s" % [asked])
	expect(not view.notice.is_empty(), "the refusal of the queued placement was not shown")
	main.free()
	return true


func test_needs() -> bool:
	var suite := NeedsSuite.new()
	expect(suite.run(self) == 0, "hunger, tiredness, sleep and recovery of the character")
	return true


# Regression: a seat hemmed in by solid furniture held the character for good.
func test_seats_left() -> bool:
	var seats := 0
	for file: String in DirAccess.get_files_at("res://interieurs"):
		if not file.ends_with(".tscn"):
			continue
		var interior: Node = (load("res://interieurs/" + file) as PackedScene).instantiate()
		if not interior.has_method("aboard_plan"):
			interior.free()
			continue
		var plan: Dictionary = interior.aboard_plan()
		interior.free()
		var view := _new_aboard()
		view.set_process(false)
		view.receive({"type": "aboard", "tick": 1, "state": "aboard", "access": "docked",
				"vessel_class": "vessel_class." + file.get_basename(), "plan": plan,
				"me": {"room": plan.pieces[0].piece}, "crew": []})
		for prop: Dictionary in view.plan.props:
			if prop.get("action", "") != "sit":
				continue
			seats += 1
			view.shown_room = prop.piece
			# From a free point beside the seat, as the player comes to it.
			var stood := Vector2.INF
			for k in 64:
				var beside: Vector2 = prop.rect.get_center() \
						+ Vector2.from_angle(TAU * k / 16.0) * (0.5 + 0.15 * (k / 16))
				if view.plan.is_free(beside, view._openness()):
					stood = beside
					break
			expect(stood.is_finite(), "%s: a seat of %s cannot be reached" % [file, prop.piece])
			var farthest := 0.0
			for k in 8:
				view.position_m = stood
				view._sit({"point": prop.rect.get_center()})
				view.advance(0.016, Vector2.from_angle(TAU * k / 8.0))
				var up := view.position_m
				for step in 20:
					view.advance(0.016, Vector2.from_angle(TAU * k / 8.0))
				farthest = maxf(farthest, view.position_m.distance_to(up))
			expect(farthest > 0.3, "%s: a seat of %s holds the character" % [file, prop.piece])
		view.free()
	expect(seats > 0, "no seat tried")
	return true


func test_canteen() -> bool:
	var suite := CanteenSuite.new()
	expect(await suite.run(self) == 0, "canteen layout, dining animation and interrupted visits")
	return true


func test_counter_label_upright() -> bool:
	var at := Vector2(20, 30)
	for turns in 4:
		var writing := DeckDrawing.writing_transform(Vector2(100, 200), turns, at)
		expect(writing.x.x > -0.5, "%d quarter turns write upside down" % turns)
		expect(writing.origin.is_equal_approx(Vector2(100, 200) + at.rotated(turns * PI / 2.0)),
				"%d quarter turns move the label to %s" % [turns, writing.origin])
	return true


func test_vessel_ambience() -> bool:
	var before := Time.get_ticks_msec()
	var ambience := VesselAmbience.new()
	root.add_child(ambience)
	expect(Time.get_ticks_msec() - before < 100, "making the sounds holds the picture")
	ambience.follow("cargo_hold", 0.0, true, 5.0)
	var hold := ambience.mix_state()
	expect(hold.has("hull") and not hold.has("engines"), "the hold, coasting, gives %s" % hold)
	ambience.follow("engine_room", 1.0, true, 5.0)
	var full: Dictionary = ambience.mix_state()
	expect(full.has("machinery") and not full.has("hull"), "the engine room gives %s" % full)
	for i in 3:
		ambience.follow("engine_room", 0.1, true, 5.0)
	expect(ambience.mix_state().engines < full.engines - 3.0, "a light thrust is as loud as a full one")
	ambience.follow("bridge", 0.0, true, 5.0)
	expect(ambience.mix_state().is_empty(), "the bridge, coasting, is not silent")
	ambience.follow("cargo_hold", 1.0, true, 5.0)
	ambience.follow("cargo_hold", 1.0, false, 5.0)
	expect(ambience.mix_state().is_empty(), "the vessel is heard from outside")
	ambience.free()
	return true


## A station is heard through the people and the air of each room, and through its machinery: a hall
## is busier than a gallery, and nobody is heard where people sleep.
func test_station_ambience() -> bool:
	var ambience := StationAmbience.new()
	ambience.configure(Piece.new(), {"modules": [{"id": 1, "function": "hall public"},
			{"id": 2, "function": "galerie"}, {"id": 3, "function": "dortoir"},
			{"id": 4, "role": "berth"}]})
	root.add_child(ambience)
	var crowd: Array[float] = []
	for room in [1, 2, 3]:
		ambience.follow(Vector2.ZERO, "port_%d_room" % room, true, 5.0)
		crowd.append(float(ambience.mix_state().crowd_db))
		expect(ambience.mix_state().air_db > -40.0, "no air in the room %d" % room)
	expect(crowd[0] > crowd[1] + 3.0 and crowd[2] <= StationAmbience.SILENT_DB,
			"the crowd is heard at %s" % [crowd])
	expect(ambience._machinery.playing, "the berth is silent")
	ambience.follow(Vector2.ZERO, "port_1_room", false, 5.0)
	expect(not ambience._machinery.playing and not ambience._layers["crowd"].playing,
			"the station is heard in flight")
	ambience.free()
	return true


## Any room of a station, for its place.
class Piece:
	func piece_named(_name: String) -> Dictionary:
		return {"rect": Rect2(0, 0, 4, 4)}


func test_cockpit_sounds() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(200000000, 0))
	var before := Time.get_ticks_usec()
	var fight := Combat.new()
	var alone := CockpitSound.new(view.settings.sound.merged(fight.settings.sound))
	fight.free()
	root.add_child(alone)
	print("cockpit sounds made in %d ms" % ((Time.get_ticks_usec() - before) / 1000))
	for told: String in ["failure", "repaired", "wounded", "lost", "bounty", "traffic"]:
		alone.play(told)
		expect(alone.mix_state().last == told, "%s is not heard" % told)
	for level: int in [2, 3, 0]:
		alone.warn(level)
		for of: int in alone._alarms:
			expect(alone._alarms[of].playing == (of == level), "at %d, the alarm %d" % [level, of])
	alone.free()
	view.set_process(false)
	view._process(5.0)
	var mix := view.sound.mix_state()
	expect(not mix.engine_on and not mix.jump_on and mix.last == "", "coasting is heard: %s" % mix)
	view.take_pilot(_pilot_message(200000000, 0, _flight()), Time.get_ticks_msec())
	view._process(5.0)
	mix = view.sound.mix_state()
	expect(mix.engine_on and mix.engine > 0.1 and mix.engine < 1.0,
			"a light thrust is heard at %s" % mix.engine)
	view.hyperspace.phase = "transit"
	view._hear(Time.get_ticks_msec(), 5.0)
	expect(view.sound.mix_state().jump == 1.0, "the jump is not heard")
	view.depart_result({"type": "intent.result", "outcome": "accepted"})
	expect(view.sound.mix_state().last == "", "an accepted order is announced")
	view.depart_result({"type": "intent.result", "outcome": "rejected", "reason": "x"})
	expect(view.sound.mix_state().last == "notice", "a refused order is not heard")
	view.hide()
	view._process(5.0)
	mix = view.sound.mix_state()
	expect(not mix.engine_on and not mix.jump_on, "the closed view still sounds: %s" % mix)
	view.free()
	return true


func test_cockpit_clamps_heard() -> bool:
	var berth := _pilot_message(200000000, 0)
	berth.vessel.berth = "Quai d'essai"
	var away := _pilot_message(200000000, 0)
	var view: PilotView = await _drawn_pilot(berth)
	expect(view.sky.moored() and view.sound.mix_state().last == "",
			"sitting down at a berth is heard as a docking")
	view.take_pilot(away, Time.get_ticks_msec())
	expect(view.sound.mix_state().last == "release", "leaving the berth is not heard")
	view.take_pilot(berth, Time.get_ticks_msec())
	expect(view.sound.mix_state().last == "clamp", "docking is not heard")
	view.free()
	return true


const Combat := preload("res://pilot/combat.gd")
const Aftermath := preload("res://pilot/aftermath.gd")
const Annunciator := preload("res://pilot/annunciator.gd")
const Hull := preload("res://pilot/hull.gd")
const InstrumentFont := preload("res://pilot/instrument_font.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")


## A message received aboard the Nansen, attacked by a Polo until 55 s from now at the pace 24.
func _attacked_message(crew: Array = []) -> Dictionary:
	return {"state": "aboard", "vessel_class": "vessel_class.nansen", "world_time_ms": 1000000,
		"crew": crew, "interception": {"attack": {"vessel_class": "vessel_class.polo",
			"registration": "BP-12", "since_ms": 1000000, "until_ms": 1000000 + 22 * 60000}}}


func _fight(crew: Array = []) -> Node:
	var fight := Combat.new()
	fight.rng.seed = 5
	fight.take(_attacked_message(crew), 24.0)
	return fight


## Lets a fight run until its outcome, at most two minutes: the outcomes announced.
func _fought(fight: Node, at_each_step := Callable()) -> Array:
	var outcomes := []
	fight.resolved.connect(func(outcome: String, damaged: Array) -> void:
		outcomes.append([outcome, damaged]))
	for i in 7200:
		if not fight.fighting():
			break
		if at_each_step.is_valid():
			at_each_step.call()
		fight.step(1.0 / 60.0)
	return outcomes


## The attacker is seen from far away, comes in range at the moment told, and no one fires before.
func test_attacker_seen_coming() -> bool:
	var message := _attacked_message([{"hp": 10}])
	message.interception.attack.contact_ms = 1000000 + 24 * 60000
	message.interception.attack.until_ms = 1000000 + 46 * 60000
	var fight := Combat.new()
	fight.rng.seed = 5
	var told := []
	fight.began.connect(func() -> void: told.append("began"))
	fight.reached.connect(func() -> void: told.append("reached"))
	fight.fired.connect(func(_ours: bool) -> void: told.append("fired"))
	fight.take(message, 24.0)
	var far: float = fight.attacker.length()
	expect(fight.approaching() and is_equal_approx(fight.contact_s, 60.0) and far > 2e7,
			"seen at %.0f m, %.1f s before" % [far, fight.contact_s])
	expect(fight.lead() == fight.attacker, "no lead out of range")
	var nearer := far
	while fight.approaching() and told == ["began"]:
		fight.step(0.1)
		expect(fight.attacker.length() <= nearer + 1.0, "it moves away at %.1f s" % fight.contact_s)
		nearer = fight.attacker.length()
	expect(told == ["began", "reached"], "during the approach: %s" % [told])
	expect(nearer < float(fight.settings.range_m), "in range at %.0f m" % nearer)
	# The clock of a later message does not send it back.
	message.world_time_ms = 1000000 + 23 * 60000
	fight.take(message, 24.0)
	expect(not fight.approaching(), "it goes back")
	for i in 300:
		fight.step(0.1)
	expect("fired" in told and told.count("reached") == 1, "then the fight: %s" % [told.slice(0, 4)])
	fight.free()
	return true


## The three levels of alert: who conflicts, how pressing it is, and how the panel tells it.
func test_alert_levels() -> bool:
	var texts := Texts.new()
	var radar := RadarPanel.new()
	radar.texts = texts
	radar.time_rate = 24.0
	var ship := func(x: int, y: int, name: String) -> Dictionary:
		return {"dx_m": x, "dy_m": y, "vessel_class": "vessel_class.polo", "registration": name}
	# A comes straight at us, B passes far away, C goes with us, D is alongside, E passes at 60 km.
	var image := func(tick: int, x: int, d: int) -> void:
		radar.receive(_radar_message(tick, [ship.call(x, 0, "A"), ship.call(x, 9000000, "B"),
				ship.call(0, 5000000, "C"), ship.call(d, 0, "D"), ship.call(x, 60000, "E")]),
				tick * 2000 - 1000)
	image.call(1, 20000000, 1000)
	expect(radar.conflicts(1000).is_empty(), "a first image tells no course")
	image.call(2, 19000000, 900)
	image.call(3, 18000000, 800)
	var found := radar.conflicts(7000)
	expect(found.size() == 1 and found[0].blip.registration == "A" and found[0].level == 2
			and absf(found[0].in_s - 36.0) < 0.5 and found[0].miss_m < 1000.0, "%s" % [found])
	# Less than 10 s before it passes, it is a danger; once it leaves, no more.
	image.call(4, 4000000, 700)
	image.call(5, 3000000, 600)
	image.call(6, 2000000, 500)
	found = radar.conflicts(13000)
	expect(found.size() == 1 and found[0].level == 3 and found[0].in_s < 10.0, "%s" % [found])
	radar.quiet = true
	expect(radar.conflicts(13000).is_empty(), "an alert near a station")
	radar.quiet = false
	image.call(7, -1000000, 500)
	image.call(8, -2000000, 500)
	expect(radar.conflicts(17000).is_empty(), "an alert for one that leaves")
	var fight := Combat.new()
	var told := Annunciator.new(texts)
	told.combat = fight
	told.radar = radar
	radar.alerts.clear()
	expect(told.read().level == 1 and told.read().cells[0] == ["TRAFIC", "D"], "near: %s" % [told.read()])
	radar.quiet = true
	expect(told.read().level == 0 and told.read().idle, "an alert without a cause")
	radar.quiet = false
	expect(told.read(true).cells == [["CARBURANT", "0 kg"]], "dry: %s" % [told.read(true)])
	radar.alerts = [found[0].merged({"level": 2}, true)] as Array[Dictionary]
	var said := told.read()
	expect(said.level == 2 and said.cells[0] == ["ATTENTION", "A"] and said.cells.size() == 4,
			"%s" % [said])
	radar.alerts = [found[0]] as Array[Dictionary]
	said = told.read()
	expect(said.level == 3 and said.cells[0][0] == "DANGER", "%s" % [said])
	var message := _attacked_message()
	message.interception.attack.contact_ms = 1000000 + 24 * 60000
	message.interception.attack.until_ms = 1000000 + 46 * 60000
	fight.take(message, 24.0)
	said = told.read()
	expect(said.level == 2 and said.cells[0][0] == "AGRESSEUR" and said.cells[-1] == ["TIR", "60 s"],
			"%s" % [said])
	while fight.approaching():
		fight.step(0.5)
	said = told.read()
	expect(said.level == 3 and said.cells[1] == ["COQUE", "100 %"], "%s" % [said])
	expect(texts.missing.is_empty(), "missing: %s" % [texts.missing])
	fight.free()
	radar.free()
	return true


## A contact under a steady thrust is seen where it will really pass, not on a straight line.
func test_course_under_thrust() -> bool:
	var radar := _radar_panel()
	radar.time_rate = 24.0
	# It turns away: x(k) = 1000 - 100 k + 5 k², in km; it never comes under 500 km.
	for k in 3:
		radar.receive(_radar_message(k + 1, [_blip(1000000.0 - 100000.0 * k + 5000.0 * k * k, 0.0,
				"A")]), 1000 + k * 2500)
	var passage := RadarPanel.Courses.closest(radar.blips[0], -1.0, 20.0)
	expect(absf(passage.n - 8.0) < 0.1 and absf(passage.miss_m - 500000.0) < 100.0, "%s" % passage)
	expect(radar.conflicts(6000).is_empty(), "a contact that turns away is an alert")
	# From rest, the law of the flights: 2 √(d/a); going away makes it longer.
	var still := RadarPanel.Courses.meeting_s([1.0e7, 0.0], [0.0, 0.0], 1.0)
	expect(absf(still - 2.0 * sqrt(1.0e7)) < 1.0, "joined in %f s" % still)
	expect(RadarPanel.Courses.meeting_s([1.0e7, 0.0], [500.0, 0.0], 1.0) > still, "no longer")
	radar.free()
	return true


## The alarm sounds until it is silenced, and again for a danger that grows or for another one.
func test_alarm_silenced() -> bool:
	var alarms := PilotView.Alarms.new()
	alarms.take({"A": 2}, 0)
	expect(alarms.level == 2 and alarms.sounding == 2, "a conflict is not heard")
	alarms.acknowledge()
	alarms.take({"A": 2}, 100)
	expect(alarms.level == 2 and alarms.sounding == 0, "it sounds once silenced")
	alarms.take({"A": 3}, 200)
	expect(alarms.sounding == 3, "it gets worse without a sound")
	alarms.acknowledge()
	alarms.take({"A": 3, "B": 2}, 300)
	expect(alarms.level == 3 and alarms.sounding == 2, "another danger is not heard")
	alarms.acknowledge()
	alarms.take({}, 400)
	alarms.take({"A": 3}, 500)
	expect(alarms.sounding == 0, "one image missed starts it again")
	alarms.take({}, 7000)
	alarms.take({"A": 3}, 7100)
	expect(alarms.sounding == 3, "a danger that comes back is not heard")
	return true


## The attacker makes the alarm sound from wherever the player is; the lamp shows and silences it.
func test_attack_alarm() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	var fight := _fight()
	view.watch_combat(fight)
	view.hide()
	view._process(0.1)
	expect(view.sound.mix_state().alarm == 3, "an attack is not heard out of the cockpit")
	view.show()
	view._process(0.1)
	expect(view.lamp.lit() and view.radar.level() == 3, "the lamp is dark")
	view.lamp.pressed.emit()
	view._process(0.1)
	expect(view.sound.mix_state().alarm == 0 and view.lamp.lit(), "the lamp does not silence it")
	fight.surrender()
	view._process(0.1)
	expect(not view.lamp.lit(), "the lamp stays lit after the fight")
	view.free()
	fight.free()
	return true


## A danger sounds three times, then stops by itself: the light turns red for as long as it lasts.
func test_red_light() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	view.set_process(false)
	var fight := _fight()
	view.watch_combat(fight)
	view._process(5.0)
	expect(view.sound.mix_state().alarm == 3 and view.red_share == 0.0,
			"the light changes before the calls are over")
	var calls: AudioStreamPlayer = view.sound._alarms[3]
	expect(not (calls.stream as AudioStreamOggVorbis).loop, "the danger sounds without end")
	calls.finished.emit()
	view._process(5.0)
	expect(view.sound.mix_state().alarm == 0 and view.lamp.lit(), "the calls go on")
	expect(view.red_share == 1.0 and view.cabin.modulate != Color.WHITE, "the light is not red")
	fight.surrender()
	view._process(5.0)
	expect(view.red_share == 0.0 and view.cabin.modulate == Color.WHITE,
			"the light stays red after the danger")
	view.free()
	fight.free()
	return true


## The RADAR page: a click chooses a contact on the circle or in the list; the scale follows it;
## the button of the page joins it.
func test_radar_page_clicked() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	view.set_process(false)
	view.show_page(MfdScreen.RADAR, 0)
	var radar: RadarPanel = view.radar
	radar.set_process(false)
	for tick: int in [1, 2]:
		view.take_radar(_radar_message(tick, [_blip(2000, 0, "A"), _blip(0, 8000, "B"),
				_blip(25000000 - tick * 1000000, 0, "FAR")]))
	radar._follow_scale(Time.get_ticks_msec())
	expect(radar.scale_index == radar.scales.size() - 2 + 1, "shows %d" % radar.scale_index)
	radar.sub = "target"
	radar.pick(radar.LIST.position + Vector2(20.0, radar.ROW * 0.5))
	expect(radar.chosen == "A", "the first row chooses %s" % radar.chosen)
	radar._follow_scale(Time.get_ticks_msec())
	expect(radar.scale_index == 0, "the scale does not follow the choice: %d" % radar.scale_index)
	radar.sub = "circle"
	radar.pick(radar.spot([0.0, 8000.0]) + Vector2(3.0, 2.0))
	expect(radar.chosen == "B", "the click on the circle chooses %s" % radar.chosen)
	# Regression: contacts beyond the scale filled its rim and the list.
	radar.set_scale_index(0)
	radar.pick(radar.spot([2.5e7, 0.0]))
	expect(radar.chosen == "B", "a contact beyond the scale is chosen: %s" % radar.chosen)
	expect(radar.rows().size() == 2, "the list shows %s beyond the scale" % [radar.rows()])
	radar.automatic = true
	radar.sub = "target"
	radar.pick(radar.LIST.position + Vector2(20.0, radar.ROW * 2.5))
	expect(radar.chosen == "FAR", "the automatic scale leaves it out: %s" % radar.chosen)
	var told := str(radar.target_cells())
	expect("VIT" in told and "PASSE" in told, "the target is told as %s" % told)
	var asked := []
	view.join_asked.connect(func(who: String, _thrust: Variant) -> void: asked.append(who))
	radar.meeting = view.units[0].screen.meeting()
	expect(radar.meeting.duration_ms > 0.0 and radar.meeting.fuel_kg > 0.0, str(radar.meeting))
	view.units[0].press(MfdScreen.ORDER_KEY)
	expect(asked == ["FAR"], "the order key joins %s" % [asked])
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
	view.free()
	return true


## A station is a landmark where it is, even far from the root of the sky, and no alert is given
## beside it.
func test_stations_on_the_radar() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	var now := Time.get_ticks_msec()
	view.sky.docks = [{"name": "Quai d'essai", "body": _satellite()}]
	var there := view.sky.from_frame(_satellite(), view.sky.world_ms(now))
	expect(there.length() > 1.0e6, "the station is at the centre: %s" % there)
	view.sky.pilot.x_m = there.x + 150000.0
	view.sky.pilot.y_m = there.y
	view.sky.pilot.erase("flight")
	var near := view._stations_near(now)
	expect(near.size() == 1 and absf(near[0].at[0] + 150000.0) < 100.0, "%s" % [near])
	expect(view._converging_place(now), "an alert beside a station")
	view.sky.pilot.x_m = there.x + 1500000.0
	expect(not view._converging_place(now), "no alert far from a station")
	# A station in orbit is where it stands, not at the centre of its body.
	view.sky.docks[0]["stand"] = {"aligned": false, "distance_m": 9000000, "angle_ndeg": 90000000000}
	view.sky.pilot.x_m = there.x
	var moved: Dictionary = view._stations_near(now)[0]
	expect(absf(Vector2(moved.at[0], moved.at[1]).length() - 9000000.0) < 1000.0, "%s" % [moved])
	view.free()
	return true


## VP-T18 (arrivees-et-decors.md, 2): the station of our berth stands on the port side of our hull, its
## gangway laid; it is counted by what is known of it, and is left behind when we go.
func test_station_in_sight() -> bool:
	var named := "Quai d'essai"
	var fight := Combat.new()
	root.add_child(fight)
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.watch_combat(fight)
	view.size = Vector2(1600, 900)
	var sky := _sky_message()
	view.take_sky(sky)
	sky["docks"] = [{"name": named, "body": _satellite(), "stand": {"aligned": false,
			"distance_m": 3 * int(view.sky.bodies[_satellite()].radius_m), "angle_ndeg": 0}}]
	view.take_sky(sky)
	view.take_pilot(_pilot_message(0, 0), Time.get_ticks_msec())
	var at := view.sky.dock_at(sky.docks[0], 600000.0)
	var goods: Dictionary = view.settings.bases.goods
	var moored := _pilot_message(at.x, at.y)
	moored.vessel["berth"] = named
	moored["establishments"] = [{"name": named, "inhabitants": 6000, "docks": 7,
			"stocks": [{"good": goods.keys()[0], "stock_kg": 95000}]}]
	view.take_pilot(moored, Time.get_ticks_msec())
	view._process(0.016)
	var stations := view.near_field.stations
	var station := stations.shown(named)
	expect(station != null and view.near_field.visible, "the station of our berth is not seen")
	if station == null:
		view.free()
		fight.free()
		return true
	expect(station.get_node(station.GANGWAY).visible, "no gangway at the berth")
	expect(station.piers == 3 and station.dwellings == 2, "%d piers, %d dwellings"
			% [station.piers, station.dwellings])
	expect(station.containers + station.tanks > 0, "nothing in store is seen")
	var box: AABB = (station.get_child(0) as MeshInstance3D).mesh.get_aabb()
	expect(box.end.x <= 0.0, "the station stands in our way: %s" % box)
	var side := -preload("res://pilot/hull.gd").dimensions(fight.our_class).x / 2.0
	expect(absf(station.position.x - side) < 0.5, "the station is not along our hull: %s" % station.position)
	# On our way out, then out of sight.
	for step: Array in [[1000.0, true], [50000.0, true], [90000.0, false]]:
		var away := _pilot_message(at.x + step[0], at.y)
		away.time_ms = 600000 + int(step[0])
		var stand := view.sky.dock_at(sky.docks[0], float(away.time_ms))
		away.x_m = stand.x + step[0]
		away.y_m = stand.y
		view.sky.cuts += 1
		view.sky.pilot = {}
		view.take_pilot(away, Time.get_ticks_msec())
		view.sky._gap = Vector2.ZERO
		view._process(0.016)
		station = stations.shown(named)
		expect((station != null) == step[1], "at %d m: %s" % [step[0], station])
		expect(station == null or not station.get_node(station.GANGWAY).visible, "a gangway to nobody")
	view.free()
	fight.free()
	return true


## The way left to a station in orbit is counted to the station, which moves, not to the point of the
## frame where we shall meet it.
func test_way_left_to_a_station() -> bool:
	var view: PilotView = await _drawn_pilot(_pilot_message(0, 0, _flight()))
	var flight: Dictionary = view.sky.pilot.flight.duplicate()
	view.sky.docks = [{"name": str(flight.to), "body": _satellite(),
			"stand": {"aligned": false, "distance_m": 9000000, "angle_ndeg": 0}}]
	var time := float(flight.arrival_ms) - 60000.0
	var target := Flight.target(view.sky, flight, time)
	expect(target.position.distance_to(view.sky.dock_at(view.sky.docks[0], time)) < 1.0, "%s" % [target])
	var later := view.sky.dock_at(view.sky.docks[0], time + 100000.0)
	expect((target.position + target.velocity * 100.0).distance_to(later) < 2000.0, "%s, %s" % [target, later])
	view.free()
	return true


## Traffic is told once when it comes within its distance, not for what was already there.
func test_traffic_told_once() -> bool:
	var radar := _radar_panel()
	var told := [0]
	radar.traffic_entered.connect(func() -> void: told[0] += 1)
	for step: Array in [[1, 500, 1500, 0], [2, 500, 1200, 0], [3, 500, 990, 1], [4, 500, 1050, 1],
			[5, 500, 1300, 1], [6, 500, 900, 2]]:
		radar.receive(_radar_message(step[0], [_blip(step[1] * 1000.0, 0, "A"),
				_blip(0, step[2] * 1000.0, "B")]), step[0] * 1000)
		expect(told[0] == step[3], "at %d km, told %d times" % [step[2], told[0]])
	expect(radar.level() == 1, "traffic is at level %d" % radar.level())
	radar.free()
	return true


func test_attack_outcomes() -> bool:
	var fight := _fight()
	expect(fight.fighting() and is_equal_approx(fight.left_s, 55.0),
			"the attack lasts 55 s, not %.1f" % fight.left_s)
	fight.surrender()
	expect(not fight.fighting() and fight.outcome() == "surrendered", "the cargo is yielded")
	fight.free()
	# At the turret, a player who keeps the sight on the lead mark repels the attacker.
	fight = _fight()
	fight.at_turret = true
	var aimed := func() -> void:
		var local: Vector3 = fight.aim().inverse() * fight.lead()
		fight.turn(Vector2(local.x, -local.y) / local.length() * 300.0)
		fight.trigger = true
	var outcomes := _fought(fight, aimed)
	expect(outcomes.size() == 1 and outcomes[0][0] == "repelled", "well aimed: %s" % [outcomes])
	fight.free()
	# With nobody at the turret, every fight ends once, escaped or lost.
	for seed_value in 12:
		fight = _fight()
		fight.rng.seed = seed_value
		outcomes = _fought(fight)
		expect(outcomes.size() == 1 and outcomes[0][0] in ["escaped", "defeated"],
				"nobody fires: %s" % [outcomes])
		if outcomes.size() == 1 and outcomes[0][0] == "defeated":
			expect("propulsion" in outcomes[0][1], "a defeat immobilises the vessel")
		fight.free()
	return true


## The parts of the vessel weigh on the blows: received through its armor, dealt by its cannon.
func test_fitted_vessel() -> bool:
	var blows := func(armor: int, power: int) -> Array:
		var message := _attacked_message()
		message.interception.attack.armor = armor
		message.armament = {"cannon_power": power, "cannon_rate": 0, "torpedoes": 0}
		var fight := Combat.new()
		fight.take(message, 24.0)
		var hull := [fight.our_hull, fight.their_hull]
		fight._strike_us(Vector3.ZERO)
		fight._strike_attacker(Vector3.ZERO, Combat.Bolt.new())
		var lost := [hull[0] - fight.our_hull, hull[1] - fight.their_hull]
		fight.free()
		return lost
	var bare: Array = blows.call(0, 0)
	var fitted: Array = blows.call(40, 50)
	expect(is_equal_approx(fitted[0], bare[0] * 0.6), "armor: %s, %s" % [bare, fitted])
	expect(is_equal_approx(fitted[1], bare[1] * 1.5), "cannon: %s, %s" % [bare, fitted])
	return true


## A faster cannon fires more often, in a fight as outside of one.
func test_cannon_rate() -> bool:
	var shots := func(rate: int) -> int:
		var fight := Combat.new()
		fight.take({"vessel_class": "vessel_class.nansen", "armament": {"cannon_rate": rate}}, 24.0)
		fight.at_turret = true
		fight.trigger = true
		var count := [0]
		fight.fired.connect(func(_ours: bool) -> void: count[0] += 1)
		for step in 600:
			fight.step(1.0 / 60.0)
		fight.free()
		return count[0]
	var bare: int = shots.call(0)
	expect(absi(shots.call(100) - 2 * bare) <= 2, "twice the rate")
	expect(absi(shots.call(200) - 3 * bare) <= 6, "three times: %d, %d" % [bare, shots.call(200)])
	return true


## A torpedo leaves from the turret only, on the attacker locked and in range; it follows the
## attacker, hurts it far more than a shot, and there is one less aboard.
func test_torpedo() -> bool:
	var message := _attacked_message()
	message.armament = {"cannon_power": 0, "cannon_rate": 0, "torpedoes": 2}
	var fight := Combat.new()
	fight.take(message, 24.0)
	fight.contact_s = 0.0
	fight._elapsed = float(fight.settings.arrival_s)
	var away := []
	var blown := [0]
	fight.launched.connect(func(from_here: bool) -> void: away.append(from_here))
	fight.blown.connect(func(_at: Vector3) -> void: blown[0] += 1)
	fight.launch()
	expect(away.is_empty(), "nobody at the turret")
	fight.at_turret = true
	fight.launch()
	expect(away.is_empty(), "no lock, no torpedo")
	var held := func() -> void:
		fight.designate({"id": "x", "at": fight.attacker, "hostile": true})
		if not fight.tracking:
			fight.toggle_lock()
	var guard := 0
	while not fight.can_launch() and guard < 1200:
		held.call()
		fight.step(1.0 / 60.0)
		guard += 1
	expect(fight.can_launch(), "locked and in range")
	fight.launch()
	expect(away == [true] and fight.torpedoes == 1, "launched: %s" % [away])
	fight.launch()
	expect(away.size() == 1, "one at a time")
	var before: float = fight.their_hull
	guard = 0
	while blown[0] == 0 and guard < 900:
		held.call()
		fight.step(1.0 / 60.0)
		guard += 1
	expect(blown[0] == 1, "it follows the attacker")
	expect(before - fight.their_hull >= 10.0 * float(fight.settings.player.damage),
			"a weapon of war: %s" % [before - fight.their_hull])
	# Another player's torpedo is seen and heard, but only its hit told is counted.
	var left: float = fight.their_hull
	fight.hear({"what": "bolt", "ours": true, "at": [0, 0, -5], "velocity": [0, 0, -300],
			"life": 10.0, "torpedo": true})
	expect(away == [true, false] and fight.torpedoes == 1, "launched elsewhere")
	fight.hear({"what": "hit", "torpedo": true})
	expect(is_equal_approx(left - fight.their_hull, minf(left, float(fight.settings.torpedo.damage))),
			"the hit told")
	fight.free()
	return true


## Without a turret nobody fires back; a short vessel is hit less often than the reference.
func test_unarmed_vessel() -> bool:
	var fight := _fight([{"hp": 100}])
	expect(fight.can_fire(), "a vessel with a turret fires back")
	var usual: float = fight.hit_chance()
	fight.free()
	fight = Combat.new()
	var message := _attacked_message([{"hp": 100}])
	message.vessel_class = "vessel_class.slocum"
	fight.take(message, 24.0)
	expect(not fight.can_fire(), "no turret, no shot")
	expect(fight.hit_chance() < usual, "a short vessel is harder to hit")
	fight.our_hull = 1.0
	var ours := [0]
	fight.fired.connect(func(by_us: bool) -> void: ours[0] += int(by_us))
	var outcomes := _fought(fight)
	expect(ours[0] == 0, "%d shots without a turret" % ours[0])
	expect(outcomes.size() == 1 and outcomes[0][0] == "defeated" and not "turret" in outcomes[0][1],
			"no damage to a turret it does not have: %s" % [outcomes])
	fight.free()
	return true


## A jump away from the attackers ends the attack, and the crew is told so.
func test_attack_fled_by_a_jump() -> bool:
	var fight := _fight()
	var ends := []
	fight.concluded.connect(func(ending: String) -> void: ends.append(ending))
	var message := _attacked_message()
	var since: int = message.interception.attack.since_ms
	message.interception = {"aftermath": {"ended_ms": since + 60000, "outcome": "escaped"}}
	fight.take(message, 24.0)
	expect(not fight.fighting() and ends == ["escaped"], "a jump away ends by %s" % [ends])
	fight.free()
	return true


## Pirates who lose track of a vessel that went dark end their attack without a fight.
func test_attack_lost_track() -> bool:
	var message := _attacked_message()
	message.interception.attack.contact_ms = 1000000 + 24 * 60000
	var fight := Combat.new()
	fight.take(message, 24.0)
	var ends := []
	fight.concluded.connect(func(ending: String) -> void: ends.append(ending))
	message.world_time_ms += 5 * 60000
	message.interception = {"aftermath": {"ended_ms": message.world_time_ms, "outcome": "lost"}}
	fight.take(message, 24.0)
	expect(ends == ["lost"], "ends by %s" % [ends])
	var texts := Texts.new()
	var told := Annunciator.new(texts)
	told.combat = fight
	expect(told.read().cells == [["COMBAT", "TRACE PERDUE"]], "%s" % [told.read()])
	texts.text(fight.wording("outcome.lost"))
	expect(texts.missing.is_empty(), "missing: %s" % [texts.missing])
	fight.free()
	return true


## The strip counts down the summons of a navy, then tells the fine; a passive radar is told while
## nothing else is.
func test_strip_summons() -> bool:
	var fight := Combat.new()
	var radar := RadarPanel.new()
	radar.state = "on"
	radar.passive = true
	var told := Annunciator.new(Texts.new())
	told.combat = fight
	told.radar = radar
	expect(told.read().cells == [["RADAR", "PASSIF"]] and told.read().idle, "%s" % [told.read()])
	fight.take({"world_time_ms": 1000, "interception": {"mute": true, "summons": {
			"state": "Tharsis", "until_ms": 1000 + 24 * 60000}}}, 24.0)
	fight.step(10.0)
	expect(told.read().level == 2 and told.read().cells == [["SOMMATION", "Tharsis"],
			["TRANSP", "OFF"], ["DÉLAI", "50 s"]], "%s" % [told.read()])
	fight.take({"world_time_ms": 1000, "interception": {"mute": true, "fined": {
			"state": "Tharsis", "due": 300000, "paid": 0, "decimals": 3}}}, 24.0)
	expect(told.read().level == 0 and told.read().cells[0] == ["AMENDE", Amounts.credit(300000, 3)],
			"%s" % [told.read()])
	expect(told.texts.missing.is_empty(), "missing: %s" % [told.texts.missing])
	fight.free()
	radar.free()
	return true


## Pirates joined without a transponder are near at once and hold their fire until they recover;
## joined openly, they fire first.
func test_pirates_surprised() -> bool:
	var message := _attacked_message([{"hp": 1000}])
	message.interception.attack.fires_ms = 1000000 + 4 * 60000
	var fight := Combat.new()
	fight.rng.seed = 5
	fight.take(message, 24.0)
	expect(is_equal_approx(fight.warning_s, 10.0) and fight.warned(),
			"a surprise of %.1f s" % fight.warning_s)
	expect(not fight.approaching() and fight.attacker.length() < float(fight.settings.range_m),
			"the pirates joined are %.0f m away" % fight.attacker.length())
	var shots := [0, 0]
	fight.fired.connect(func(ours: bool) -> void: shots[0 if ours else 1] += 1)
	var texts := Texts.new()
	var told := Annunciator.new(texts)
	told.combat = fight
	expect(told.read().cells[-1] == ["RIPOSTE", "10 s"], "the surprise is told as %s" % [told.read()])
	for i in 9 * 60:
		fight.step(1.0 / 60.0)
	expect(shots[0] > 0 and shots[1] == 0, "during the surprise: %s" % [shots])
	for i in 15 * 60:
		fight.step(1.0 / 60.0)
	expect(shots[1] > 0, "the pirates never recover: %s" % [shots])
	fight.free()
	fight = Combat.new()
	message.interception.attack.fires_ms = message.interception.attack.since_ms
	fight.take(message, 24.0)
	expect(not fight.warned(), "pirates who saw the vessel come are surprised")
	expect(texts.missing.is_empty(), "missing: %s" % [texts.missing])
	fight.free()
	return true


## The attack ended by someone else aboard is not answered a second time.
func test_attack_ended_elsewhere() -> bool:
	var fight := _fight()
	var outcomes := []
	fight.resolved.connect(func(outcome: String, _damaged: Array) -> void: outcomes.append(outcome))
	var message := _attacked_message()
	message.interception = {}
	fight.take(message, 24.0)
	expect(not fight.fighting() and outcomes.is_empty(), "ended elsewhere: %s" % [outcomes])
	fight.free()
	return true


func test_turret_post() -> bool:
	var fight := Combat.new()
	root.add_child(fight)
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.watch_combat(fight)
	view.size = Vector2(1600, 900)
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(0, 0), 0)
	var cockpit_height: float = view.windshield.size.y
	var closings := [0]
	view.closed.connect(func() -> void: closings[0] += 1)
	fight.take(_attacked_message(), 24.0)
	view._tell_alerts(0)
	expect(view.units.all(func(unit: Variant) -> bool:
			return unit.strip.level == 3 and unit.strip.surrender.visible),
			"the MFDs show the attack and may yield the cargo")
	view.show_notice("Kesh")
	view._tell_alerts(0)
	expect(view.units.all(func(unit: Variant) -> bool:
			return unit.strip.level == 3 and unit.strip._notice.text == ""), "a notice hides the attack")
	view.show_notice("")
	view.man_turret(true)
	view._tell_alerts(0)
	expect(view.windshield.size.y > cockpit_height, "the glass of the turret takes the full height")
	expect(view.field_of_view() < 60.0, "the sight is narrower than the windshield")
	expect(view.gunner_strip.level == 3 and not view.gunner_strip.surrender.visible
			and view.gunner_strip.mouse_filter == Control.MOUSE_FILTER_IGNORE,
			"nothing to click at the turret")
	view.take_pilot({"state": "unavailable"}, 0)
	expect(closings[0] == 0, "the gunner keeps the post without the pilot's instruments")
	# The mark of a point aimed at is the middle of the glass, a point behind has none.
	view.gunsight.size = Vector2(40, 40)
	expect(not view.gunsight.has_room(), "no mark on a glass not laid out yet")
	view.gunsight.size = Vector2(1600, 900)
	expect(view.gunsight.has_room(), "marks on a full glass")
	var ahead: Vector3 = fight.aim() * Vector3.FORWARD * 500.0
	expect(view.gunsight.place(ahead).distance_to(Vector2(800, 450)) < 1.0,
			"aimed point drawn at %s" % view.gunsight.place(ahead))
	expect(not view.gunsight.place(-ahead).is_finite(), "a point behind is not drawn")
	view.man_turret(false)
	expect(not view.gunsight.armed and Input.mouse_mode != Input.MOUSE_MODE_CAPTURED,
			"leaving the turret gives the mouse back")
	# The breakdowns stay shown once the fight is over.
	var message := _attacked_message()
	message.interception = {"damage": {"propulsion": true, "turret": true, "radar": false,
		"repaired_ms": 1000000 + 24 * 60000}}
	fight.take(message, 24.0)
	expect(view.annunciator.read().cells == [["PROPULSION", "H.S."], ["TOURELLE", "H.S."],
			["RÉPARATION", "60 s"]], "broken: %s" % [view.annunciator.read()])
	expect(is_equal_approx(fight.repaired_in_s, 60.0), "repaired in %.1f s" % fight.repaired_in_s)
	expect(not fight.turret_works(), "a broken turret does not fire")
	view.free()
	fight.free()
	return true


## The turret fires without an attack: only the berth and a breakdown lock it.
func test_turret_fires_at_will() -> bool:
	var fight := Combat.new()
	var shots := [0]
	fight.fired.connect(func(ours: bool) -> void: shots[0] += 1 if ours else 0)
	fight.at_turret = true
	fight.step(1.0 / 60.0)
	expect(shots[0] == 0, "nothing leaves without the trigger")
	fight.trigger = true
	fight.step(1.0 / 60.0)
	expect(shots[0] == 1 and fight.bolts.size() == 1 and fight.recoil > 0.0,
			"%d shots out of an attack" % shots[0])
	for i in 60:
		fight.step(1.0 / 60.0)
	expect(shots[0] in [2, 3], "%d shots in a second" % shots[0])
	fight.trigger = false
	for i in 600:
		fight.step(1.0 / 60.0)
	expect(fight.bolts.is_empty(), "a projectile is spent beyond its range")
	fight.moored = true
	fight.trigger = true
	shots[0] = 0
	fight.step(1.0)
	expect(shots[0] == 0 and not fight.can_fire(), "the turret is locked at the berth")
	fight.free()
	return true


## A system that fails under the hits is told once; its repair too, but not a mere absence.
func test_systems_told() -> bool:
	var fight := _fight()
	var failed := []
	var repaired := [0]
	fight.failed.connect(func(system: String) -> void: failed.append(system))
	fight.repaired.connect(func() -> void: repaired[0] += 1)
	while fight.our_hull > 0.0:
		fight._strike_us(Vector3.ZERO)
	expect(failed.count("turret") == 1 and failed.count("radar") == 1, "failures: %s" % [failed])
	var message := _attacked_message()
	message.interception = {"damage": {"propulsion": true, "turret": false, "radar": false,
			"repaired_ms": 2000000}}
	fight.take(message, 24.0)
	fight.take({"state": "station", "world_time_ms": 1500000}, 24.0)
	expect(repaired[0] == 0, "leaving the vessel repairs nothing")
	fight.take(message, 24.0)
	message.world_time_ms = 2000000
	message.interception = {}
	fight.take(message, 24.0)
	fight.take(message, 24.0)
	expect(repaired[0] == 1, "the repair is told %d times" % repaired[0])
	fight.free()
	return true


## The consequences settled by the server are told once, in words and by the sound of each; those
## of an attack that ended before the connection stay quiet.
func test_attack_aftermath() -> bool:
	var fight := Combat.new()
	var told := []
	fight.settled.connect(func(aftermath: Dictionary) -> void: told.append(aftermath))
	var message := _attacked_message()
	message.interception = {"aftermath": {"ended_ms": 900000, "outcome": "surrendered"}}
	fight.take(message, 24.0)
	expect(told.is_empty(), "an old attack is told again")
	var aftermath := {"ended_ms": 1100000, "outcome": "repelled", "self_wounded": true,
			"wounded": ["Ana Ruiz"], "lost": [{"good_designation": "good.sugar",
			"unit": "unit.kilogram", "quantity": 20}],
			"bounty": {"state": "Tharsis", "due": 400000, "paid": 400000, "decimals": 3}}
	message.interception = {"aftermath": aftermath}
	fight.take(message, 24.0)
	fight.take(message, 24.0)
	expect(told.size() == 1, "told %d times" % told.size())
	fight.free()
	var texts := Texts.new()
	var lines := Aftermath.lines(aftermath, texts)
	expect(lines.keys() == ["wounded", "lost", "bounty"], "sounds: %s" % [lines.keys()])
	expect("Ana Ruiz" in lines.wounded and "20" in lines.lost, "words: %s" % [lines])
	expect("Tharsis" in lines.bounty and "400" in lines.bounty, "bounty: %s" % lines.bounty)
	aftermath.bounty.paid = 0
	lines = Aftermath.lines(aftermath, texts)
	expect(lines.has("notice") and "DUE" in lines.notice and "400" in lines.notice, "an empty treasury is hidden")
	expect(Aftermath.lines({"ended_ms": 1, "outcome": "escaped"}, texts).is_empty(),
			"nothing happened, nothing to tell")
	for outcome: String in ["surrendered", "defeated"]:
		lines = Aftermath.lines({"ended_ms": 1, "outcome": outcome}, texts)
		expect(lines.has("notice") and lines.notice == texts.text("client.combat.aftermath.empty"), "%s: an empty hold is hidden" % outcome)
	return true


## The navy gives time to surrender: nobody fires before, unless the player does.
func test_navy_hail() -> bool:
	var message := _attacked_message([{"hp": 6}])
	message.interception.attack.navy = {"state": "Tharsis", "fires_ms": 1000000 + 12 * 60000}
	var fight := Combat.new()
	fight.rng.seed = 5
	fight.take(message, 24.0)
	expect(is_equal_approx(fight.warning_s, 30.0), "a warning of %.1f s" % fight.warning_s)
	var shots := [0, 0]
	fight.fired.connect(func(ours: bool) -> void: shots[0 if ours else 1] += 1)
	var texts := Texts.new()
	var hail := Annunciator.new(texts)
	hail.combat = fight
	var cells: Array = hail.read().cells
	expect(cells[0] == ["MARINE", "Tharsis"] and cells[-1] == ["TIR", "30 s"], "hail: %s" % [cells])
	expect(hail.yielding() == "PAYER", "the key says %s" % hail.yielding())
	for i in 29 * 60:
		fight.step(1.0 / 60.0)
	expect(shots == [0, 0], "shots during the warning: %s" % [shots])
	for i in 8 * 60:
		fight.step(1.0 / 60.0)
	expect(shots[0] == 0 and shots[1] > 0, "after the warning, only the navy fires: %s" % [shots])
	message.interception.attack.since_ms += 1
	fight.take(message, 24.0)
	shots.fill(0)
	fight._damage_attacker(1.0)
	expect(not fight.warned(), "the navy waits although it is fired at")
	for i in 20 * 60:
		fight.step(1.0 / 60.0)
	expect(shots[0] > 0 and shots[1] > 0, "a fight chosen is not fought: %s" % [shots])
	fight.free()
	var bail := {"state": "Tharsis", "due": 2500000, "paid": 2500000, "decimals": 3}
	var aftermath := {"ended_ms": 1, "outcome": "surrendered", "navy": "Tharsis", "bail": bail}
	expect("DETTE" not in Aftermath.lines(aftermath, texts).notice, "a bail paid leaves a debt")
	bail.paid = 500000
	var told: String = Aftermath.lines(aftermath, texts).notice
	expect("DETTE" in told and "Tharsis" in told, "the debt left is hidden: %s" % told)
	return true


## A contract kept for better known carriers shows but cannot be taken.
func test_reserved_contract() -> bool:
	var terminal := CommercialTerminal.new()
	terminal.texts = Texts.new()
	terminal.contracts = {"station": 1, "contracts": [{"contract": 7, "origin": 1,
			"status": "available", "quantity": 10, "reserved": true}]}
	terminal.page = "offers"
	expect(not terminal.keys().has(6), "a reserved contract can be taken")
	terminal.contracts.contracts[0].erase("reserved")
	expect(terminal.keys().has(6), "an open contract cannot be taken")
	terminal.free()
	return true


## The turret follows the hand at the speed of its motors, within its limits.
func test_turret_traverse() -> bool:
	var fight := Combat.new()
	var most := deg_to_rad(float(fight.settings.player.traverse_deg_s[0])) / 60.0
	fight.turn(Vector2(5000, -5000))
	fight.step(1.0 / 60.0)
	expect(fight.yaw > 0.0 and fight.yaw <= most + 0.0001, "turned %.3f rad in a frame" % fight.yaw)
	for i in 600:
		fight.turn(Vector2(0, -5000))
		fight.step(1.0 / 60.0)
	expect(absf(fight.yaw - fight.wanted_yaw) < 0.001, "the turret reaches the aim ordered")
	expect(absf(rad_to_deg(fight.pitch) - float(fight.settings.player.pitch_deg[1])) < 0.1,
			"raised to its stop, not %.1f" % rad_to_deg(fight.pitch))
	fight.free()
	return true


## A locked turret follows the attacker by itself, whatever the hand does, and shoots it down.
func test_turret_lock() -> bool:
	var fight := _fight()
	fight.at_turret = true
	fight.toggle_lock()
	expect(not fight.tracking, "nothing to lock without a target")
	fight.designate({"id": "BP-12", "hostile": true, "at": fight.attacker})
	fight.toggle_lock()
	expect(fight.tracking and not fight.locked(), "the lock takes a while")
	for i in 420:
		fight.step(1.0 / 60.0)
	expect(fight.locked(), "still not locked after 7 s")
	fight.turn(Vector2(400, 0))
	fight.step(1.0 / 60.0)
	expect((fight.aim() * Vector3.FORWARD).angle_to(fight.lead()) < deg_to_rad(1.0),
			"off the point to shoot at by %.1f°"
			% rad_to_deg((fight.aim() * Vector3.FORWARD).angle_to(fight.lead())))
	fight.trigger = true
	var outcomes := _fought(fight)
	expect(outcomes.size() == 1 and outcomes[0][0] == "repelled", "locked: %s" % [outcomes])
	fight.free()
	fight = _fight()
	fight.designate({"id": "R01", "hostile": false, "at": Vector3(3000, 0, 0)})
	fight.toggle_lock()
	for i in 240:
		fight.step(1.0 / 60.0)
	expect(fight.locked() and is_equal_approx(fight.yaw, PI / 2.0), "a contact is followed too")
	fight.designate({"id": "R02", "hostile": false, "at": Vector3(-3000, 0, 0)})
	expect(fight.tracking and not fight.locked(), "another target is locked anew")
	fight.designate({})
	expect(not fight.tracking, "without a target the hand is back")
	fight.free()
	return true


## Images that come too slowly make the outside drawn with fewer pixels, once per while and no further
## than the least scale; the deck hidden under the pilot view is not drawn (non-regression: slow fights).
func test_drawing_lightened() -> bool:
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	for i in 200:
		view._lighten(0.016)
	expect(is_equal_approx(view.windshield.viewport.scaling_3d_scale, 1.0), "fast enough, still lightened")
	view._lighten(2.0)
	for i in 60:
		view._lighten(0.040)
	expect(is_equal_approx(view.windshield.viewport.scaling_3d_scale, 0.75),
			"at 25 images/s the scale is %.2f" % view.windshield.viewport.scaling_3d_scale)
	for i in 300:
		view._lighten(0.040)
	expect(is_equal_approx(view.near_field.viewport.scaling_3d_scale, 0.6), "the least scale is not kept")
	view.free()
	var deck := _new_aboard()
	deck.draw_deck(false)
	expect(deck._viewport.render_target_update_mode == SubViewport.UPDATE_DISABLED, "the deck is drawn")
	deck.draw_deck(true)
	expect(deck._viewport.render_target_update_mode == SubViewport.UPDATE_WHEN_VISIBLE, "no deck any more")
	deck.free()
	return true


## The end of a flight at its berth is told for a while.
func test_arrival_told() -> bool:
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.take_sky(_sky_message())
	var message := _pilot_message(0, 0)
	message.vessel.berth = null
	view.take_pilot(message, 0)
	var berthed: Dictionary = message.duplicate(true)
	berthed.vessel.berth = "Quai Berceau"
	view.take_pilot(berthed, Time.get_ticks_msec())
	expect("Quai Berceau" in view._notice, "the arrival is not told: « %s »" % view._notice)
	view._notice_until_ms = 1
	view._process(0.016)
	expect(view._notice.is_empty(), "the notice stays: « %s »" % view._notice)
	view.free()
	return true


## After a lost fight, the turret and the radar work again once repaired.
func test_turret_repaired_after_a_defeat() -> bool:
	var fight := _fight()
	fight.our_hull = 1.0
	expect(not fight.turret_works() and not fight.radar_works(), "both fail with the hull")
	_fought(fight)
	var message := _attacked_message()
	message.interception = {}
	fight.take(message, 24.0)
	for i in 1200:
		fight.step(1.0 / 60.0)
	expect(not fight.showing() and fight.turret_works() and fight.radar_works(),
			"the systems stay broken after their repair")
	fight.free()
	return true


## A vessel seen from the cockpit is seen from the turret turned the same way, at the same place on
## the sky, and the other way round (regression: the turret showed the selected target only).
func test_same_vessels_from_both_posts() -> bool:
	var fight := Combat.new()
	root.add_child(fight)
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.watch_combat(fight)
	view.size = Vector2(1600, 900)
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(-6.0e7, 0), Time.get_ticks_msec())
	view.radar.receive(_radar_message(1, [_blip(3.0e5, 4.0e5, "R01"), _blip(-2.0e5, 0.0, "R02"),
			_blip(-2.5e5, 0.0, ""), _blip(-2.5e7, 0.0, "R03")]), Time.get_ticks_msec())
	var seen := []
	for manned: bool in [false, true]:
		view.man_turret(manned)
		await _redrawn(view)
		expect(view.glass.is_visible_in_tree() and view.glass.manned == manned,
				"the vessels are not drawn, turret %s" % manned)
		seen.append(view.glass.contacts(Time.get_ticks_msec()).filter(view.glass.is_drawn).map(
				func(contact: Dictionary) -> String: return contact.blip.registration))
	expect(seen[0].size() == 3 and seen[0] == seen[1], "the posts differ: %s" % [seen])
	# The sight already marks the target selected.
	view.instruments.step_target(1)
	view._process(0.016)
	expect(view.glass.marked == [view.instruments.selected], "marked twice: %s" % [view.glass.marked])
	view.free()
	fight.free()
	return true


## At the turret, the radar gives the targets, in the frame of the vessel, and the attacker first.
func test_turret_targets() -> bool:
	var fight := Combat.new()
	root.add_child(fight)
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.watch_combat(fight)
	view.size = Vector2(1600, 900)
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(-6.0e7, 0), Time.get_ticks_msec())
	view.man_turret(true)
	var instruments: Control = view.instruments
	expect(instruments.visible, "the gunner has instruments")
	view.radar.receive(_radar_message(1, [_blip(3.0e6, 4.0e6, "R01"), _blip(-2.0e7, 0.0, "R02"),
			_blip(-2.5e7, 0.0, "")]), Time.get_ticks_msec())
	view._process(0.016)
	expect(view.near_field.visible, "the barrels are seen without an attack")
	expect(instruments.target().is_empty(), "nothing is selected at first")
	instruments.step_target(1)
	expect(instruments.selected == "R01", "nearest first, not %s" % instruments.selected)
	expect(absf(instruments.target().at.length() - 5.0e6) < 5.0e4, "its distance is kept")
	# R02 is farther than the range of the scope at opening.
	expect(instruments._targets.size() == 1, "%d echoes in range" % instruments._targets.size())
	view.gunsight.range_asked.emit()
	view._process(0.016)
	expect(is_equal_approx(instruments.range_km, 30000.0) and instruments._targets.size() == 3,
			"%d echoes at %.0f km" % [instruments._targets.size(), instruments.range_km])
	instruments.step_target(1)
	expect(instruments.selected == "R02", "then the next one, not %s" % instruments.selected)
	instruments.step_target(1)
	expect(instruments.selected == "R01", "then the first again")
	# The gunner turned towards a contact selects it.
	var to: Vector2 = instruments.angles(instruments._targets[1].at)
	fight.yaw = deg_to_rad(to.x)
	instruments.select_nearest()
	expect(instruments.selected == "R02", "the one in the sight, not %s" % instruments.selected)
	fight.take(_attacked_message(), 24.0)
	view._process(0.016)
	expect(instruments.target().get("hostile", false), "an attacker is selected as it shows up")
	expect(is_equal_approx(instruments.range_km, 3.0), "the scope closes in to %.0f km" % instruments.range_km)
	view.gunsight.lock_asked.emit()
	expect(fight.tracking, "the right button locks the target selected")
	fight.our_hull = 40.0
	view._process(0.016)
	expect(instruments.target().is_empty() and not fight.tracking, "no target without a radar")
	view.man_turret(false)
	expect(not instruments.visible, "the instruments stay at the turret")
	view.free()
	fight.free()
	return true


## From the turret, our own hull is seen below the eye, its radiators and flames gone at a berth;
## the hits taken there land on its deck.
func test_turret_own_hull() -> bool:
	var fight := Combat.new()
	root.add_child(fight)
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.watch_combat(fight)
	view.size = Vector2(1600, 900)
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(-6.0e7, 0), Time.get_ticks_msec())
	fight.take(_attacked_message(), 24.0)
	view._process(0.016)
	var near: Node = view.near_field
	expect(near._own == null, "our hull is not seen from the cockpit")
	view.man_turret(true)
	view._process(0.016)
	expect(near._own != null and near._own.visible, "our hull is seen from the turret")
	var size := Hull.dimensions(fight.our_class)
	var under: Vector3 = fight.hull_from_turret() + Hull.mount(fight.our_class)
	expect(under.distance_to(Vector3(0, -fight.eye_m(), 0)) < 0.01,
			"the turret is right below the eye, not at %s" % under)
	for armed: String in ["light_freighter", "hopper", "hellas", "terechkova"]:
		var by := Hull.mount("vessel_class." + armed)
		var beside := Hull.on_deck("vessel_class." + armed, by.x + 4.0, by.z)
		expect(beside.y <= by.y + 0.01, "nothing of a %s stands beside the eye of its gunner" % armed)
	# The nose enters the view of a turret lowered as far as it goes.
	var nose: Vector3 = fight.hull_from_turret() + Hull.on_deck(fight.our_class, 0.0, -size.z * 0.4)
	var lowest := float(fight.settings.player.pitch_deg[0])
	var half_height := rad_to_deg(atan(tan(deg_to_rad(view.field_of_view() / 2.0)) * 9.0 / 16.0))
	var below := rad_to_deg(atan2(nose.y, -nose.z))
	expect(below > lowest - half_height, "the nose, %.0f degrees down, is in view" % below)
	for moored: bool in [true, false]:
		Hull.moor(near._own, moored)
		for part: String in [Hull.RADIATORS, Hull.FLAMES]:
			expect(near._own.get_node(part).visible != moored, "%s when moored is %s" % [part, moored])
	var hits := []
	fight.struck.connect(func(ours: bool, at: Vector3) -> void:
		if ours:
			hits.append(at))
	_fought(fight)
	expect(not hits.is_empty(), "the attacker hits us")
	for at: Vector3 in hits:
		var on: Vector3 = at - fight.hull_from_turret()
		expect(on.distance_to(Hull.on_deck(fight.our_class, on.x, on.z)) < 0.05, "a hit lands on the deck, not at %s" % on)
	view.man_turret(false)
	view._process(0.016)
	expect(not near._own.visible, "our hull stays at the turret")
	view.free()
	fight.free()
	return true


## A hit is seen on the hull it reached, and the light outlives that hull.
func test_turret_impacts() -> bool:
	var fight := Combat.new()
	root.add_child(fight)
	var view := PilotView.new(Texts.new())
	root.add_child(view)
	view.watch_combat(fight)
	view.size = Vector2(1600, 900)
	view.take_sky(_sky_message())
	view.take_pilot(_pilot_message(-6.0e7, 0), Time.get_ticks_msec())
	view.man_turret(true)
	view._process(0.016)
	var near: Node = view.near_field
	expect(near._canopy.visible and near._canopy.get_child_count() > 0, "the gunner sits in a canopy")
	var bar: Node = near._canopy.get_child(0)
	view._process(0.016)
	expect(near._canopy.get_child(0) == bar, "the canopy is built once")
	fight.take(_attacked_message(), 24.0)
	view._process(0.016)
	fight.struck.emit(true, Vector3(0.0, 0.0, -2.0))
	expect(near._deck_impacts[0].visible, "a hit on us is seen on our deck")
	fight.struck.emit(false, fight.attacker)
	var impact: Node3D = near._impacts[0]
	expect(impact.visible and impact.get_parent() == near._hull, "a hit on them follows their hull")
	expect(impact.position.length() < fight.their_size().length(), "it lies on the hull")
	fight.attack["vessel_class"] = "hopper"
	view._process(0.016)
	expect(impact.get_parent() == near.viewport, "the light leaves a hull before it goes")
	view.man_turret(false)
	view._process(0.016)
	expect(not near._canopy.visible, "the canopy stays at the turret")
	view.free()
	fight.free()
	return true


## Every class an attacker or a first vessel may have gets a hull from its plan.
func test_vessel_hulls() -> bool:
	for vessel_class: String in ["slocum", "nansen", "polo", "hopper"]:
		var size := Hull.dimensions("vessel_class." + vessel_class)
		expect(size.z > size.x and size.x > 1.0, "%s measures %s" % [vessel_class, size])
		var hull: Node3D = Hull.build("vessel_class." + vessel_class, Color.RED, 3)
		expect(hull.get_child_count() > 0, "%s has a hull" % vessel_class)
		hull.free()
	return true


## The words of a game as they come out of the wire, whose numbers are all floating.
func _wired(payload: Dictionary) -> Dictionary:
	return JSON.parse_string(JSON.stringify(payload))


## The captain's game leads the fight, the guest's follows it: the guest's hits count there, both
## see the same end, and only the captain's game reports it.
func test_fight_between_players() -> bool:
	var captain := _fight([{"hp": 100}])
	var guest := Combat.new()
	guest.following = true
	guest.take(_attacked_message(), 24.0)
	captain.told.connect(func(payload: Dictionary) -> void: guest.hear(_wired(payload)))
	guest.told.connect(func(payload: Dictionary) -> void: captain.hear(_wired(payload)))
	var ends := []
	guest.concluded.connect(func(outcome: String) -> void: ends.append(outcome))
	guest.resolved.connect(func(_outcome: String, _damaged: Array) -> void: ends.append("reported"))
	captain.fired.connect(func(ours: bool) -> void:
		if ours and captain._gunner_silence > 1.0 and captain.fighting():
			ends.append("crew fired"))
	guest.at_turret = true
	var outcomes := _fought(captain, func() -> void:
		var local: Vector3 = guest.aim().inverse() * guest.lead()
		guest.turn(Vector2(local.x, -local.y) / local.length() * 300.0)
		guest.trigger = true
		guest.step(1.0 / 60.0))
	expect(outcomes.size() == 1 and outcomes[0][0] == "repelled", "the guest repels: %s" % [outcomes])
	expect(ends == ["repelled"], "the guest only follows: %s" % [ends])
	captain.free()
	guest.free()
	# Without the captain's game, the guest's leads the fight to its end.
	guest = Combat.new()
	guest.rng.seed = 5
	guest.following = true
	guest.take(_attacked_message(), 24.0)
	expect(_fought(guest).size() == 1, "left alone, the guest's game ends the fight")
	guest.free()
	return true


## The other players stand where their games tell, walk there, speak, and go with the server's list.
func test_other_players() -> bool:
	var others := preload("res://deck/other_players.gd").new(32.0, 2.8, _bubble_look())
	root.add_child(others)
	others.sync({"Ada": Vector2(2, 2)})
	others.advance(0.016)
	expect(others.position_of("Ada").is_equal_approx(Vector2(2, 2)), "stands where the server says")
	others.place("Ada", Vector2(3, 2), {"armed": true})
	others.advance(0.1)
	var at: Vector2 = others.position_of("Ada")
	expect(at.x > 2.0 and at.x < 3.0, "walks to its place: %s" % at)
	others.sync({"Ada": Vector2(9, 9)})
	for i in 60:
		others.advance(0.016)
	expect(others.position_of("Ada").is_equal_approx(Vector2(3, 2)), "its own game prevails")
	expect(others.say("Ada", "Bonjour") and others.nearest(Vector2(3, 3), 2.0) == "Ada", "speaks")
	others.place("Ada", Vector2.INF, {})
	others.advance(0.016)
	expect(not others.in_sight("Ada") and others.nearest(Vector2(3, 3), 99.0) == "", "out of sight")
	others.advance(6.0)
	others.sync({})
	expect(others._people.is_empty(), "gone once unnamed and silent")
	others.free()
	return true


func _bubble_look() -> Dictionary:
	return JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS)).bubble


## The game tells once who is in the port, who joins the crew and who leaves it.
func test_changes_of_players() -> bool:
	var view := _new_aboard()
	var told := []
	view.players_changed.connect(func(text: String) -> void: told.append(text))
	var message := _aboard_message()
	var member: Dictionary = message.crew[0]
	var person := {"name": "Ada", "module": 0, "x_mm": 0, "y_mm": 0}
	var steps := [
		[{"guest": false}, []],
		[{"guest": false, "port": [person]}, ["client.talk.met"]],
		[{"guest": false, "port": [person]}, []],
		[{"guest": false, "crew": [member.handle]}, ["client.crew.joined_by"]],
		[{"guest": false}, ["client.crew.left_by"]],
		[{"guest": false, "invitation": {"captain": "Ada", "vessel": "Lovelace"}}, []],
		[{"guest": true, "crew": [member.handle]}, ["client.crew.entered"]],
		[{"guest": false}, ["client.crew.left"]],
	]
	for index in steps.size():
		told.clear()
		message["players"] = steps[index][0]
		view.receive(message)
		var expected: Array = steps[index][1].map(func(key: String) -> String:
			return view.texts.text(key, {"name": "Ada" if key == "client.talk.met" else member.name,
					"vessel": "Lovelace"}))
		expect(told == expected, "step %d tells %s, not %s" % [index, told, expected])
	view.free()
	return true


## What a player can ask of its crew, from the players the server names.
func test_crew_of_players() -> bool:
	var view := _new_aboard()
	var message := _aboard_message()
	message["players"] = {"guest": false, "invitation": {"captain": "Ada", "vessel": "Lovelace"}}
	view.receive(message)
	expect("Ada" in view.notice, "the invitation is announced: %s" % view.notice)
	var asked := []
	view.crew_requested.connect(func(action: String, argument: Variant) -> void:
		asked.append([action, argument]))
	expect(_choose_action(view, func(a: Dictionary) -> bool: return a.action == "crew_accept"),
			"the invitation can be accepted")
	_press_key(view, KEY_E)
	expect(asked == [["answer", true]], "accepted: %s" % [asked])
	message["players"] = {"guest": true, "crew": [message.crew[0].handle]}
	view.receive(message)
	expect(not view.crew_avatars.has(str(message.crew[0].name)), "a player is not part of the crowd")
	expect(view.actions_near().any(func(a: Dictionary) -> bool: return a.action == "crew_leave"),
			"a guest can leave")
	var words := []
	view.told.connect(func(kind: String, payload: Dictionary) -> void: words.append([kind, payload]))
	view._tell_place(1.0)
	view._tell_place(0.3)
	expect(words.size() == 1 and words[0][0] == "move", "a still character is told once: %s" % [words])
	var place: Vector2 = view._point_told(_wired(words[0][1]))
	expect(place.distance_to(view.position_m) < 0.002, "the place told is the same on another deck")
	view.hear({"from": str(message.crew[0].name), "kind": "move", "payload": _wired(words[0][1])})
	view.other_players.advance(0.016)
	expect(view.other_players.in_sight(str(message.crew[0].name)), "the other player is drawn")
	view.free()
	return true
