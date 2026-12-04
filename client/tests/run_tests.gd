extends SceneTree
## Acceptance tests of the client panels (specs/noyau/client-panneaux.md, section 5); PN-T01 and
## PN-T08 are in tests/tools/test_client_panels.py.
## Run: godot --headless --path client --script res://tests/run_tests.gd

const Main := preload("res://scripts/main.gd")
const Feed := preload("res://scripts/feed.gd")
const PanelHost := preload("res://scripts/panel_host.gd")
const PanelRegistry := preload("res://scripts/panel_registry.gd")
const Texts := preload("res://scripts/texts.gd")
const LogbookPanel := preload("res://panels/logbook_panel.gd")
const PositionPanel := preload("res://panels/position_panel.gd")
const VesselPanel := preload("res://panels/vessel_panel.gd")
const AddedPanel := preload("res://tests/added_panel.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")
const FollowFeed := preload("res://scripts/follow_feed.gd")
const AboardView := preload("res://deck/aboard_view.gd")

const TESTS := [
	"test_default_launch", "test_examples", "test_refusals", "test_added_panel", "test_catalogue_only",
	"test_missing_translations", "test_area_sizes", "test_feed", "test_single_connection_crew",
	"test_radar_feed", "test_radar_scales", "test_radar_states", "test_radar_vectors",
	"test_radar_interpolation", "test_radar_cost", "test_radar_texts",
	"test_aboard_drawing", "test_aboard_move", "test_aboard_walls", "test_aboard_console",
	"test_aboard_texts",
]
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
	for test in TESTS:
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
	await process_frame
	# CL-T04: no key nor certificate to choose; the agent gets neither.
	expect(main.connection_fields.keys() == ["server", "agent"]
		and main.connect_button.is_visible_in_tree() and main.aboard == null,
		"the default launch shows the connection form: %s" % [main.connection_fields.keys()])
	var agent := _stub("form_position", """#!/bin/sh
if [ "$1" = "view" ] && [ "$2" = "position" ] && [ "$4" = "localhost:8443" ]; then
  printf '{"type":"view","request":0,"view":"position","place":1,"name":"Base"}'
elif [ "$1" = "follow" ] && [ "$3" = "localhost:8443" ]; then
  cat '%s'
  sleep 5
else
  printf '{"type":"refusal","reason":"auth.unknown_device"}'
fi
""" % _aboard_file(_aboard_message()))
	main.connection_fields["server"].text = "elsewhere:1"
	main.connection_fields["agent"].text = agent
	main.connect_button.pressed.emit()
	expect(main.refusal == "auth.unknown_device" and main.aboard == null
		and main.connection_notice.text == main.texts.text("auth.unknown_device"),
		"a refused connection stays on the form: %s" % main.refusal)
	main.connection_fields["server"].text = "localhost:8443"
	main.connect_button.pressed.emit()
	await _until(func() -> bool: return main.aboard != null and main.aboard.state == "aboard")
	# BV-T10: after the connection, the aboard view and nothing else.
	expect(main.aboard != null and main.aboard.state == "aboard", "the aboard view is not shown")
	expect(main.connection_background == null, "the connection form stays")
	expect(main.find_children("*", "ItemList", true, false).is_empty(), "a list of views is shown")
	expect(main.screens != null and not main.screens.visible, "the screens are open at once")
	main.free()
	var reopened := Main.new()
	reopened.connection_config_path = config_path
	root.add_child(reopened)
	await process_frame
	expect(reopened.connection_fields["server"].text == "localhost:8443"
		and reopened.connection_fields["agent"].text == agent,
		"the next launch restores the last successful connection")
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
		[["plan", "hull"], [60]], [["plan", "hull"], [-1, 18]],
		[["plan", "pieces", 0, "rect"], [46, 1, 7, -1]],
		[["plan", "pieces", 0, "kind"], "zz_kind"],
		[["plan", "pieces", 0, "module"], "zz_module"],
		[["plan", "pieces", 7, "category"], "zz_category"],
		[["plan", "doors", 0, "between"], ["bridge", "zz_absent"]],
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
	var host: PanelHost = main.host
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
  vessel) printf '{"type":"view","request":0,"view":"vessel","vessel":5,"name":"Aube","crew":[],"vessel_class":"light_freighter","class_designation":"vessel_class.light_freighter","module_places":4,"properties":[],"categories":[],"modules":[],"screens":[],"plan":{"hull":[10,4],"pieces":[{"piece":"bridge","kind":"bridge","rect":[0,0,4,4]},{"piece":"corridor","kind":"corridor","rect":[4,1,6,2]}],"doors":[]}}' ;;
  *) printf '{"type":"view","request":0,"view":"logbook","entries":[]}' ;;
esac
""")

	# The launch is asked, and complete.
	var feed := Feed.new()
	feed.configure(PackedStringArray(["--agent", view_stub, "--key", "/k", "--trust", "/t"]))
	expect(feed.enabled and feed.configured(), "the agent is not configured from the arguments")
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

	# The views open on the screens of the console, one tab each (bord-du-vaisseau.md, 3.5).
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("feed.cfg")
	main.arguments = PackedStringArray(["--agent", view_stub, "--key", "/k", "--trust", "/t"])
	root.add_child(main)
	await process_frame
	expect(main.aboard != null, "the connection is refused: %s" % main.refusal)
	main.open_screens()
	main.show_screen("position")
	expect(main.host.refusal.is_empty() and main.host.panel != null
			and main.host.panel.get_script() == PositionPanel, "position: %s" % [main.host.refusal])
	expect(_shown(main.host) == ["Vous êtes à Aube."], "position shows %s" % [_shown(main.host)])
	main.show_screen("logbook")
	expect(main.host.panel != null and main.host.panel.get_script() == LogbookPanel,
			"logbook: %s" % [main.host.refusal])
	expect(_shown(main.host) == ["Le journal est vide."], "logbook shows %s" % [_shown(main.host)])
	main.show_screen("vessel")
	expect(main.host.panel != null and main.host.panel.get_script() == VesselPanel,
			"vessel: %s" % [main.host.refusal])
	expect(_shown(main.host).slice(0, 1) == [main.texts.text("view.vessel", {"name": "Aube",
			"class": main.texts.text("vessel_class.light_freighter")})],
			"vessel shows %s" % [_shown(main.host)])
	main.free()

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
	main.open_screens()
	main.show_screen("vessel")
	expect(main.host.panel != null and main.host.panel.get_script() == VesselPanel,
		"the connection does not show its vessel: %s" % main.host.refusal)
	var sheet: Dictionary = main.host.panel.get("_sheet") if main.host.panel != null else {}
	expect(sheet.get("name") == "Aube" and sheet.get("crew", []).size() == 1
		and sheet.crew[0].name == "Alma", "the connection shows the current vessel and crew")
	var keys := FileAccess.get_file_as_string(calls).split("\n", false)
	expect(keys.size() >= 2 and Array(keys).all(func(key: String) -> bool: return key == "/a"),
		"each request uses the same active player key: %s" % [keys])
	main.feed.key = "/unknown"
	main.show_screen("vessel")
	_expect_refused(main.host, "auth.unknown_device", "a refused connection clears the vessel")
	main.free()
	return true


## A conforming vessel view with a small deck, for the agent of a test.
func _vessel_stub() -> String:
	return '{"type":"view","request":0,"view":"vessel","vessel":5,"name":"Aube",' \
			+ '"crew":[],' \
			+ '"vessel_class":"light_freighter","class_designation":"vessel_class.light_freighter",' \
			+ '"module_places":4,"properties":[],"categories":[],"modules":[],' \
			+ '"screens":[],"plan":{"hull":[10,4],"pieces":[{"piece":"bridge","kind":"bridge",' \
			+ '"rect":[0,0,4,4]},{"piece":"corridor","kind":"corridor","rect":[4,1,6,2]}],"doors":[]}}'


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
		"plan": plan, "me": {"room": start},
		"crew": [{"name": "Alma", "room": start}, {"name": "Iris", "room": start},
			{"name": "Noor", "room": next}]}


## The room of the plan whose genre carries the console.
func _console_room(plan: Dictionary) -> String:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(AboardView.SETTINGS))
	for piece: Dictionary in plan.pieces:
		var look: Dictionary = settings.genres.get(piece.kind, {})
		for item: Dictionary in look.get("furniture", []):
			if item.get("console", false):
				return piece.piece
	return ""


## A room joined to `room` by a door.
func _neighbour(plan: Dictionary, room: String) -> String:
	for door: Dictionary in plan.doors:
		if room in door.between:
			return door.between[1] if door.between[0] == room else door.between[0]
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
	main.open_screens()
	expect(main.tabs.get_tab_title(0) == main.texts.text("client.view.radar")
			and main.host.radar != null, "the screens do not open on the radar")
	expect(main.host.radar != null and main.host.radar.state == "ended", "the radar did not end")
	expect(main.host.radar != null
			and main.host.radar.status.text == main.texts.text("client.radar.feed_ended"),
			"the end is not shown")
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


# RF-T05
func test_radar_states() -> bool:
	for state: String in ["off", "unavailable"]:
		var panel := _radar_panel()
		panel.receive(_radar_message(1, [_blip(10, 10, "A")]), 0)
		var message := _radar_message(2, [])
		message.state = state
		expect(panel.receive(message, 1000), "%s is refused" % state)
		expect(panel.frame(1000).is_empty(), "%s shows blips" % state)
		expect(panel.status.text == panel.texts.text("client.radar." + state),
				"%s shows %s" % [state, panel.status.text])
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
	var start := Time.get_ticks_usec()
	var shown := panel.frame(1500)
	var spent := Time.get_ticks_usec() - start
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
	expect(ids.size() >= 8, "the panel uses %s" % [ids])
	for id: String in ids + ["client.view.radar"]:
		expect(not String(texts.translation.get_message(id)).is_empty(), "untranslated: " + id)
	expect(not source.contains("vessel_class."), "the panel names a class key")
	for id in texts.translation.get_message_list():
		if String(id).begins_with("vessel_class.") and String(id).count(".") == 1:
			var label := String(texts.translation.get_message(id))
			expect(not source.contains('"%s"' % label), "the panel names " + label)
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
	expect(view.doors.size() == message.plan.doors.size(),
			"%d doors for %d" % [view.doors.size(), message.plan.doors.size()])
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
	# A crew member gone is no longer drawn; ashore, nothing is.
	var fewer := message.duplicate(true)
	fewer.crew.pop_back()
	view.receive(fewer)
	expect(view.crew_avatars.size() == fewer.crew.size(), "a crew member gone stays drawn")
	view.receive({"type": "aboard", "tick": 2, "state": "ashore"})
	expect(view.state == "ashore" and view.plan == null, "ashore, the deck stays drawn")
	view.free()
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
	# Accepted: the character stays where it walked, until the server says it arrived.
	moves.clear()
	_cross(view, start, next)
	view.move_result({"type": "intent.result", "request": 2, "outcome": "accepted"})
	var walking := message.duplicate(true)
	walking.tick = 2
	walking.me = {"walking_to": next}
	view.receive(walking)
	var arrived := message.duplicate(true)
	arrived.tick = 3
	arrived.me = {"room": next}
	view.receive(arrived)
	expect(moves == [next] and view.shown_room == next and view.pending.is_empty(),
			"after the arrival: moves %s, room %s" % [moves, view.shown_room])
	# The server puts the character elsewhere: it is drawn there.
	view.receive(message)
	expect(view.shown_room == start and moves == [next], "the server's room is not followed")
	expect(view.texts.missing.is_empty(), "missing: %s" % [view.texts.missing])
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
	view.position_m = view.plan.centre_of(view.shown_room)
	for frame in 300:
		view.advance(1.0 / 30.0, Vector2.UP)
	expect((room.rect as Rect2).has_point(view.position_m), "the character went through a wall")
	view.free()
	return true


# BV-T08 (3.5): near the console, E opens the screens with the tabs Radar, Fiche, Journal,
# Position; E or Escape closes them; far from the console, E opens nothing.
func test_aboard_console() -> bool:
	var agent := _stub("console", """#!/bin/sh
if [ "$1" = "view" ]; then
  printf '{"type":"view","request":0,"view":"position","place":2,"name":"Aube"}'
  exit 0
fi
cat '%s'
sleep 5
""" % _aboard_file(_aboard_message()))
	var main := Main.new()
	main.connection_config_path = folder.get_current_dir().path_join("console.cfg")
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await _until(func() -> bool: return main.aboard != null and main.aboard.state == "aboard")
	var view: AboardView = main.aboard
	expect(view != null and view.plan != null and not view.plan.console.is_empty(), "no console")
	if view == null or view.plan == null or view.plan.console.is_empty():
		main.free()
		return true
	var press := InputEventKey.new()
	press.pressed = true
	press.physical_keycode = KEY_E
	var far := view.plan.centre_of(_neighbour(_aboard_message().plan, view.shown_room))
	view.position_m = far
	view._unhandled_input(press)
	expect(not main.screens.visible, "E far from the console opens the screens")
	view.position_m = view.plan.console.point
	expect(view.near_console(), "the place of the console is not near it")
	view._unhandled_input(press)
	expect(main.screens.visible and view.frozen, "E near the console does not open the screens")
	var titles := range(main.tabs.tab_count).map(func(i: int) -> String: return main.tabs.get_tab_title(i))
	expect(titles == ["Radar", "Fiche du vaisseau", "Journal de bord", "Position"],
			"the tabs are %s" % [titles])
	main._unhandled_input(press)
	expect(not main.screens.visible and not view.frozen, "E does not close the screens")
	view._unhandled_input(press)
	var escape := InputEventKey.new()
	escape.pressed = true
	escape.keycode = KEY_ESCAPE
	main._unhandled_input(escape)
	expect(not main.screens.visible, "Escape does not close the screens")
	main.free()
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
			expect(not source.contains('"%s"' % name), "%s names %s" % [path, name])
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
