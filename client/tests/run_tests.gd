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
const VesselPlan := preload("res://panels/vessel_plan.gd")
const AddedPanel := preload("res://tests/added_panel.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")
const RadarFeed := preload("res://scripts/radar_feed.gd")

const TESTS := [
	"test_default_launch", "test_examples", "test_refusals", "test_added_panel", "test_catalogue_only",
	"test_missing_translations", "test_area_sizes", "test_feed", "test_single_connection_crew",
	"test_interior_pieces",
	"test_interior_posts", "test_generated_deck", "test_plan_variants", "test_plan_refusals",
	"test_plan_from_view", "test_walls", "test_no_writes", "test_same_model",
	"test_projection", "test_camera", "test_deck_sprites", "test_asset_provenance",
	"test_first_increment",
	"test_radar_feed", "test_radar_scales", "test_radar_states", "test_radar_vectors",
	"test_radar_interpolation", "test_radar_cost", "test_radar_texts",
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
	expect(main.list.item_count == 0, "the default launch does not list examples")
	expect(main.connection_fields.size() == 4 and main.connect_button.is_visible_in_tree(),
		"the default launch shows the connection form")
	main.connect_button.pressed.emit()
	_expect_refused(main.host, "client.connection_key_required", "missing device key")
	var agent := _stub("form_position", """#!/bin/sh
if [ "$2" = "/a" ] && [ "$4" = "position" ] && [ "$6" = "localhost:8443" ] && [ "$8" = "/t" ]; then
  printf '{"type":"view","request":0,"view":"position","place":1,"name":"Base"}'
else
  printf '{"type":"refusal","reason":"auth.unknown_device"}'
fi
""")
	main.connection_fields["server"].text = "localhost:8443"
	main.connection_fields["agent"].text = agent
	main.connection_fields["key"].text = "/a"
	main.connection_fields["trust"].text = "/t"
	main.connect_button.pressed.emit()
	await process_frame
	expect(main.list.item_count == Main.VIEWS.size(), "a successful connection shows the view list")
	expect(main.host.panel != null and main.host.panel.get_script() == PositionPanel,
		"a successful connection opens the position panel")
	expect(_shown(main.host) == ["Vous êtes à Base."],
		"a successful connection shows the current position")
	expect(main.connection_background == null and main.layout.is_visible_in_tree(),
		"a successful connection hides the connection form")
	main.feed.key = "/unknown"
	main.list.item_selected.emit(0)
	_expect_refused(main.host, "auth.unknown_device", "the connected view displays authentication refusals")
	main.free()
	var reopened := Main.new()
	reopened.connection_config_path = config_path
	root.add_child(reopened)
	await process_frame
	expect(reopened.connection_fields["server"].text == "localhost:8443"
		and reopened.connection_fields["agent"].text == agent
		and reopened.connection_fields["key"].text == "/a"
		and reopened.connection_fields["trust"].text == "/t",
		"the next launch restores the last successful connection")
	reopened.free()
	return true


# PN-T02, and section 6: an empty logbook, no example, the same view twice. VV-T08
# (`specs/noyau/vue-du-vaisseau.md`): the vessel sheet is shown as expected.
func test_examples() -> bool:
	var main := await _open_main("res://examples")
	var expected := {
		"logbook.json": [LogbookPanel, [
			"0. [Navigation, tick 120] Personnage d'exemple : Le vaisseau Vaisseau d'exemple a quitté la base Base d'exemple.",
			"1. [Veille, tick 135] un robot : Le vaisseau Vaisseau d'exemple est arrivé à la base Base d'exemple.",
		]],
		"logbook_empty.json": [LogbookPanel, ["Le journal est vide."]],
		"position.json": [PositionPanel, ["Vous êtes à Halte d'exemple."]],
		"vessel.json": [VesselPanel, ["Lieu : Passerelle"]],
		"vessel_belt_shuttle.json": [VesselPanel, ["Lieu : Passerelle"]],
	}
	var names := expected.keys()
	names.sort()
	expect(_items(main.list) == names, "the list shows %s" % [_items(main.list)])
	expect(main.host.panel == null and main.host.get_child_count() == 0, "the area is not empty")
	for index in main.list.item_count:
		var file := main.list.get_item_text(index)
		for pass_number in 2:
			main.list.item_selected.emit(index)
			var host: PanelHost = main.host
			expect(host.refusal.is_empty(), "%s is refused: %s" % [file, host.refusal])
			expect(host.get_child_count() == 1, "%s: not exactly one panel" % file)
			expect(host.panel != null and host.panel.get_script() == expected[file][0],
					"%s: wrong panel" % file)
			expect(_shown(host) == expected[file][1], "%s shows %s" % [file, _shown(host)])
	expect(main.texts.missing.is_empty(), "missing: %s" % [main.texts.missing])
	main.free()
	var empty := folder.get_current_dir().path_join("none")
	DirAccess.make_dir_absolute(empty)
	main = await _open_main(empty)
	expect(main.list.item_count == 0 and main.host.get_child_count() == 0,
			"without examples, something is shown")
	main.free()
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
	var main := Main.new()
	main.examples = folder.get_current_dir().path_join("marked")
	DirAccess.make_dir_absolute(main.examples)
	var hostile := "<b>{name}</b> [color=red]{author}{text}"
	var position := _example("position.json")
	position.name = hostile
	var logbook := _example("logbook.json")
	logbook.entries[0].author.name = hostile
	logbook.entries[0].content.claim.params.base = "{vessel}"
	for pair: Array in [["a.json", position], ["b.json", logbook]]:
		var file := FileAccess.open(main.examples.path_join(pair[0]), FileAccess.WRITE)
		file.store_string(JSON.stringify(pair[1]))
		file.close()

	main.texts = Texts.new()
	main.host.texts = main.texts
	main.texts.translation = _marked(main.texts.translation)
	root.add_child(main)
	await process_frame
	expect(main.get_window().title == OPEN_MARK + CLOSE_MARK, "the title is not from the catalogue")
	var data := ["a.json", "b.json"]
	_strings(position, data)
	_strings(logbook, data)
	var markers := 0
	var seen := ""
	for index in main.list.item_count:
		main.list.item_selected.emit(index)
		expect(main.host.refusal.is_empty(), "refused: %s" % main.host.refusal)
		for line: String in _shown(main.host) + _items(main.list):
			seen += line + "\n"
			markers += line.count(OPEN_MARK)
			for piece in _pieces(line):
				expect(data.has(piece), "text outside the catalogue: '%s'" % piece)
	main.host.show_file(main.examples.path_join("absent.json"))
	for line: String in _shown(main.host):
		expect(_pieces(line).is_empty(), "a refusal outside the catalogue: " + line)
	expect(markers > 0, "no sentence of the catalogue")
	expect(seen.contains(hostile) and seen.contains("{vessel}"), "data is not shown as it is")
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

	# Without key or trust, the launch is refused before it starts.
	var bare := Feed.new()
	bare.configure(PackedStringArray(["--agent", view_stub]))
	answer = bare.request("position")
	expect(answer.get("type") == "refusal" and answer.get("reason") == "client.feed_configure",
			"an incomplete agent answers %s" % [answer])

	# The three views, chosen in the list, fill the area.
	var main := Main.new()
	main.arguments = PackedStringArray(["--agent", view_stub, "--key", "/k", "--trust", "/t"])
	root.add_child(main)
	await process_frame
	expect(_items(main.list) == ["Position", "Journal de bord", "Fiche du vaisseau", "Radar"],
			"the list shows %s" % [_items(main.list)])
	main.list.item_selected.emit(0)
	expect(main.host.refusal.is_empty() and main.host.panel != null
			and main.host.panel.get_script() == PositionPanel, "position: %s" % [main.host.refusal])
	expect(_shown(main.host) == ["Vous êtes à Aube."], "position shows %s" % [_shown(main.host)])
	main.list.item_selected.emit(1)
	expect(main.host.panel != null and main.host.panel.get_script() == LogbookPanel,
			"logbook: %s" % [main.host.refusal])
	expect(_shown(main.host) == ["Le journal est vide."], "logbook shows %s" % [_shown(main.host)])
	main.list.item_selected.emit(2)
	expect(main.host.panel != null and main.host.panel.get_script() == VesselPanel,
			"vessel: %s" % [main.host.refusal])
	expect(_shown(main.host) == [
		"Lieu : Passerelle",
	], "vessel shows %s" % [_shown(main.host)])
	main.free()

	# An incomplete launch says so, and nothing else.
	main = Main.new()
	main.arguments = PackedStringArray(["--agent", view_stub])
	root.add_child(main)
	await process_frame
	expect(main.host.refusal == "client.feed_configure" and main.host.panel == null,
			"an incomplete launch shows %s" % [main.host.refusal])
	expect(_shown(main.host) == [main.texts.text("client.feed_configure")],
			"an incomplete launch shows %s" % [_shown(main.host)])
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
if [ "$2" = "/a" ]; then
  printf '%%s\\n' '%s'
else
  printf '{"type":"refusal","reason":"auth.unknown_device"}'
fi
""" % [calls, view])
	var main := Main.new()
	main.arguments = PackedStringArray(["--agent", agent, "--key", "/a", "--trust", "/t"])
	root.add_child(main)
	await process_frame
	expect(Array(_items(main.list)) == ["Position", "Journal de bord", "Fiche du vaisseau", "Radar"],
		"one connection offers the normal view list")
	main.list.item_selected.emit(2)
	expect(main.host.panel != null and main.host.panel.get_script() == VesselPanel,
		"the connection does not show its vessel")
	var sheet: Dictionary = main.host.panel.get("_sheet")
	expect(sheet.get("name") == "Aube" and sheet.get("crew", []).size() == 1
		and sheet.crew[0].name == "Alma", "the connection shows the current vessel and crew")
	expect(FileAccess.get_file_as_string(calls).split("\n", false) == PackedStringArray(["/a", "/a"]),
		"each view request uses the same active player key")
	main.feed.key = "/unknown"
	main.list.item_selected.emit(2)
	_expect_refused(main.host, "auth.unknown_device", "a refused connection clears the vessel")
	main.free()
	return true


# IT-T01 (specs/noyau/interieur-du-vaisseau.md, section 5): on the example, the pieces of the view
# are drawn, a system room the view does not give does not appear, and every name is translated.
func test_interior_pieces() -> bool:
	var host := _new_host()
	var view := _example("vessel.json")
	host.show_view(view)
	expect(host.refusal.is_empty(), "the vessel view is refused: %s" % host.refusal)
	var plan := _vessel_plan(host)
	var drawn: Array = plan.call("pieces_geometry")
	expect(drawn.size() == view.plan.pieces.size(), "drawn %d pieces" % drawn.size())
	for index in mini(drawn.size(), view.plan.pieces.size()):
		var piece: Dictionary = drawn[index]
		var expected: Dictionary = view.plan.pieces[index]
		expect(piece.piece == expected.piece and piece.kind == expected.kind
				and piece.rect == expected.rect, "piece %d: %s" % [index, piece])
	var names := []
	for piece: Dictionary in view.plan.pieces:
		names.append(plan.call("piece_name", piece.piece))
	expect(names == [
		"Soute", "Infirmerie", "Place libre", "Place libre", "Passerelle", "Coursive",
		"Carré", "Énergie", "Propulsion", "Quartiers",
	], "names: %s" % [names])
	expect(not names.has("Sécurité"), "a system room the view does not give appears")
	expect(_plan_labels(plan).is_empty(), "a name is painted on the floor: %s"
			% [_plan_labels(plan)])
	host.free()
	return true


# IT-T02 (specs/noyau/interieur-du-vaisseau.md, section 5) and IT-T16: the bridge post opens
# DATA; a module place whose screen the view declares opens that screen, with no invented value;
# an empty place has no post.
func test_interior_posts() -> bool:
	var host := _new_host()
	var view := _example("vessel.json")
	host.show_view(view)
	var plan := _vessel_plan(host)
	var posts: Array = plan.get("posts")
	expect(_post_pieces(posts) == ["bridge", "bay_1"], "post pieces: %s" % [_post_pieces(posts)])
	var panel: Node = host.panel
	panel.call("interact")
	expect(panel.get("screen_open") == true and panel.get("screen_id") == "data",
			"the bridge post does not open DATA")
	expect(_shown(host).front() == "Données", "DATA shows %s" % [_shown(host)])
	panel.call("interact")
	expect(panel.get("screen_open") == false, "DATA does not close")
	expect(_walk_to(plan, [
		Vector2(8.5, 9), Vector2(45, 9), Vector2(45, 7.5), Vector2(46.5, 7.5),
		Vector2(49, 4.5),
	]), "the character cannot reach the hold: %s" % plan.get("player"))
	expect(plan.get("player_piece") == "bay_1", "the character is in %s" % plan.get("player_piece"))
	panel.call("interact")
	expect(panel.get("screen_open") == true and panel.get("screen_id") == "cargo",
			"the hold post does not open the cargo screen")
	expect(_shown(host) == ["Soute", "Écran en attente de contenu."],
			"the cargo screen shows %s" % [_shown(host)])
	host.free()
	return true


# IT-T10 (specs/noyau/interieur-du-vaisseau.md, section 5): on a second generated deck, the belt
# shuttle, every room is drawn, named, reachable by its door, and the bridge post opens DATA.
func test_generated_deck() -> bool:
	var host := _new_host()
	var view := _example("vessel_belt_shuttle.json")
	host.show_view(view)
	expect(host.refusal.is_empty(), "the belt shuttle view is refused: %s" % host.refusal)
	var plan := _vessel_plan(host)
	expect(plan.call("pieces_geometry").size() == 10, "drawn %d pieces"
			% plan.call("pieces_geometry").size())
	var names := []
	for piece: Dictionary in view.plan.pieces:
		names.append(plan.call("piece_name", piece.piece))
	expect(names == [
		"Place libre", "Passerelle", "Coursive", "Évacuation de chaleur", "Support de vie",
		"Carré", "Navigation", "Énergie", "Propulsion", "Quartiers",
	], "names: %s" % [names])
	var panel: Node = host.panel
	panel.call("interact")
	expect(panel.get("screen_open") == true and panel.get("screen_id") == "data",
			"the bridge post does not open DATA")
	expect(_shown(host).any(func(line: String) -> bool:
			return line.contains("Navette de ceinture")),
			"DATA does not name the class: %s" % [_shown(host)])
	panel.call("interact")
	expect(panel.get("screen_open") == false, "DATA does not close")
	# The visit: each room and the empty bay, through the corridor and its door.
	expect(_walk_to(plan, [
		Vector2(11, 9), Vector2(11, 14),
		Vector2(11, 9), Vector2(11, 4),
		Vector2(11, 9), Vector2(19, 9), Vector2(19, 14),
		Vector2(19, 9), Vector2(25, 9), Vector2(25, 14),
		Vector2(25, 9), Vector2(31, 9), Vector2(31, 14),
		Vector2(31, 9), Vector2(19, 9), Vector2(19, 4),
		Vector2(19, 9), Vector2(25, 9), Vector2(25, 4),
		Vector2(25, 9), Vector2(34.5, 7.5), Vector2(37, 5),
	]), "the character cannot visit every room: %s" % plan.get("player"))
	expect(plan.get("player_piece") == "bay_1",
			"the character ends in %s" % plan.get("player_piece"))
	host.free()
	return true


# IT-T03: two views of the same class whose plans differ give two different drawings, each of the
# pieces of its view (IT-I5).
func test_plan_variants() -> bool:
	var host := _new_host()
	var first := _example("vessel.json")
	var second := first.duplicate(true)
	second.plan.pieces[6].rect = [8, 2, 6, 4]
	host.show_view(first)
	var drawn_first: Array = _vessel_plan(host).call("pieces_geometry")
	host.show_view(second)
	var drawn_second: Array = _vessel_plan(host).call("pieces_geometry")
	expect(drawn_first.size() == drawn_second.size(), "the two drawings differ in size")
	expect(drawn_first[6].rect != drawn_second[6].rect, "the changed piece is drawn the same")
	expect(drawn_second[6].rect == second.plan.pieces[6].rect, "the drawn rect is not the view's")
	host.free()
	return true


# IT-T04: a view without `plan`, a piece without `rect` and an unknown category are refused,
# without anything of the previous view (section 3.3).
func test_plan_refusals() -> bool:
	var host := _new_host()
	var view := _example("vessel.json")
	var missing_plan := view.duplicate(true)
	missing_plan.erase("plan")
	var no_rect := view.duplicate(true)
	no_rect.plan.pieces[0].erase("rect")
	var unknown_category := view.duplicate(true)
	unknown_category.plan.pieces[7].category = "zz_unknown"
	for faulty: Dictionary in [missing_plan, no_rect, unknown_category]:
		host.show_view(view)
		host.show_view(faulty)
		_expect_refused(host, "panel.error.invalid_view", str(faulty))
	host.free()
	return true


# IT-T05: the panel draws from the view alone; it reads no file of data/ and holds no layout
# of its own (IT-I4, A15).
func test_plan_from_view() -> bool:
	var host := _new_host()
	host.show_view(_example("vessel.json"))
	expect(host.refusal.is_empty() and _vessel_plan(host) != null, "the plan is not drawn")
	for path: String in ["res://panels/vessel_panel.gd", "res://panels/vessel_plan.gd"]:
		var source := FileAccess.get_file_as_string(path)
		expect(not source.contains("data/"), "%s reads data/" % path)
		expect(not source.contains("FileAccess") and not source.contains("DirAccess"),
				"%s reads a file" % path)
	host.free()
	return true


# IT-T07: the walls stop the character and it never leaves the deck.
func test_walls() -> bool:
	var host := _new_host()
	var view := _example("vessel.json")
	host.show_view(view)
	var plan := _vessel_plan(host)
	plan.call("walk", Vector2(-50, 0))
	expect(plan.get("player").x >= 2.0 - 0.001,
			"the character crosses the wall at %s" % plan.get("player"))
	plan.call("walk", Vector2(0, -50))
	expect(plan.get("player").y >= 6.0 - 0.001,
			"the character crosses the wall above the bridge")
	plan.call("walk", Vector2(0, 50))
	expect(plan.get("player").y <= 12.0 + 0.001,
			"the character crosses the wall below the bridge")
	host.show_view(view)
	plan = _vessel_plan(host)
	plan.call("walk", Vector2(10, 0))
	expect(plan.get("player").x > 9.0 and plan.get("player_piece") == "corridor",
			"the bridge door is closed: %s" % plan.get("player"))
	for direction: Vector2 in [
		Vector2(50, 0), Vector2(-50, 0), Vector2(0, 50), Vector2(0, -50),
		Vector2(30, 30), Vector2(-30, -30),
	]:
		plan.call("walk", direction)
		var player: Vector2 = plan.get("player")
		expect(plan.call("is_walkable", player), "the character leaves the deck at %s" % player)
		expect(player.x >= 0.0 and player.x <= 60.0 and player.y >= 0.0 and player.y <= 18.0,
				"the character leaves the hull at %s" % player)
	host.free()
	return true


# IT-T08: walking, opening and closing a screen send no request and write no fact (IT-I2).
func test_no_writes() -> bool:
	var calls := folder.get_current_dir().path_join("member_calls.txt")
	var body := "#!/bin/sh\necho \"$4\" >> '%s'\nprintf '%%s\\n' '%s'\n" % [calls, _vessel_stub()]
	var stub := _stub("member", body)
	var main := Main.new()
	main.arguments = PackedStringArray(["--agent", stub, "--key", "/k", "--trust", "/t"])
	root.add_child(main)
	await process_frame
	main.list.item_selected.emit(2)
	expect(main.host.refusal.is_empty(), "vessel: %s" % main.host.refusal)
	var before := _count_lines(calls)
	var panel: Node = main.host.panel
	var plan := _vessel_plan(main.host)
	plan.call("walk", Vector2(2, 0))
	panel.call("interact")
	panel.call("interact")
	await process_frame
	expect(_count_lines(calls) == before,
			"%d request(s) sent by walking or opening" % (_count_lines(calls) - before))
	main.free()
	return true


# IT-T09: two modules of the same model occupy two places, each with its post; no quantity shows.
func test_same_model() -> bool:
	var host := _new_host()
	var view := _example("vessel.json")
	view.modules[0].count = 2
	view.plan.pieces[2].module = "hold"
	host.show_view(view)
	expect(host.refusal.is_empty(), "the view is refused: %s" % host.refusal)
	var posts: Array = _vessel_plan(host).get("posts")
	var holds := posts.filter(func(post: Dictionary) -> bool: return post.where == "hold")
	expect(holds.size() == 2, "%d hold post(s)" % holds.size())
	if holds.size() == 2:
		expect(holds[0].piece == "bay_1" and holds[1].piece == "bay_3",
				"hold posts: %s" % [holds])
	var plan := _vessel_plan(host)
	expect(plan.call("piece_name", "bay_1") == "Soute"
			and plan.call("piece_name", "bay_3") == "Soute", "the two holds are not named")
	for label: String in _shown(host):
		expect(not label.contains("×"), "a quantity is shown: %s" % label)
	host.free()
	return true


# IT-T12 (specs/noyau/interieur-du-vaisseau.md, section 5): the projection is the one of the
# section, and the character sprite is anchored on the projected character.
func test_projection() -> bool:
	var host := _new_host()
	host.show_view(_example("vessel.json"))
	var plan := _vessel_plan(host)
	var p00: Vector2 = plan.call("project", Vector2(0, 0))
	var p20: Vector2 = plan.call("project", Vector2(2, 0))
	var p22: Vector2 = plan.call("project", Vector2(2, 2))
	var p02: Vector2 = plan.call("project", Vector2(0, 2))
	var width: float = p20.x - p02.x
	var height: float = p22.y - p00.y
	expect(width > 0.0 and is_equal_approx(width / height, 2.0),
			"a 2 m tile is not a 2:1 diamond: %s x %s" % [width, height])
	var character: Sprite2D = plan.get("_character")
	var projected: Vector2 = plan.call("project", plan.get("player"))
	var anchor: Vector2 = character.position + VesselPlan.ANCHOR_PX
	expect(anchor.is_equal_approx(projected * VesselPlan.PX_PER_UNIT),
			"the character anchor is %s, the projection %s"
			% [anchor, projected * VesselPlan.PX_PER_UNIT])
	host.free()
	return true


# IT-T13 (section 5): after a walk, the camera follows the character, keeps it in the visible
# area, and the zoom stays inside its bounds.
func test_camera() -> bool:
	var host := _new_host()
	host.size = Vector2(800, 600)
	host.show_view(_example("vessel.json"))
	await process_frame
	var plan := _vessel_plan(host)
	var start: Vector2 = plan.get("camera_center")
	plan.call("walk", Vector2(3, 0))
	var target: Vector2 = plan.call("project", plan.get("player"))
	for i in 5:
		plan.call("_follow", 0.5)
	var center: Vector2 = plan.get("camera_center")
	expect(center.distance_to(start) > 0.5, "the camera does not follow: %s" % center)
	expect(center.distance_to(target) < 0.2, "the camera lags at %s, target %s"
			% [center, target])
	var screen: Vector2 = plan.size * 0.5 + (target - center) * float(plan.get("zoom"))
	expect(Rect2(Vector2.ZERO, plan.size).has_point(screen),
			"the character leaves the view at %s" % screen)
	plan.call("set_zoom", 1000.0)
	expect(plan.get("zoom") == VesselPlan.ZOOM_MAX, "zoom above its bound: %s" % plan.get("zoom"))
	plan.call("set_zoom", 1.0)
	expect(plan.get("zoom") == VesselPlan.ZOOM_MIN, "zoom below its bound: %s" % plan.get("zoom"))
	host.free()
	return true


# IT-T11, IT-T14 (section 5): the deck is tiled to the piece edges, far walls and the hull are
# there, door panels and posts are drawn, and no 3D model is loaded at run time (IT-I7).
func test_deck_sprites() -> bool:
	var host := _new_host()
	var view := _example("vessel.json")
	host.show_view(view)
	var plan := _vessel_plan(host)
	expect(plan.call("assets_ready"), "a sprite of the deck is missing")
	expect(plan.call("floor_tiles", "bridge") == 9, "bridge tiles: %s"
			% plan.call("floor_tiles", "bridge"))
	expect(plan.call("floor_tiles", "corridor") == 57, "corridor tiles: %s"
			% plan.call("floor_tiles", "corridor"))
	expect(plan.call("sprite_count", "wall_x_2m") > 0, "no north wall")
	expect(plan.call("sprite_count", "wall_z_2m") > 0, "no west wall")
	expect(plan.call("sprite_count", "trim_x_2m") + plan.call("sprite_count", "trim_x_1m") > 0,
			"no low south edge")
	expect(plan.call("sprite_count", "hull_floor_2m") > 0, "no hull floor")
	expect(plan.call("sprite_count", "hull_wall_z_2m") > 0, "no hull wall")
	expect(plan.call("hull_visible"), "the hull is not drawn")
	var doors := 0
	for name: String in ["door_x_1m", "door_x_2m", "door_z_1m", "door_z_2m"]:
		doors += plan.call("sprite_count", name)
	expect(doors == view.plan.doors.size(), "%d door panels for %d doors"
			% [doors, view.plan.doors.size()])
	expect(plan.call("sprite_count", "console") == plan.get("posts").size(),
			"the posts do not all carry a console")
	var models := []
	_scan("res://", [".glb", ".gltf"], models)
	expect(models.is_empty(), "a 3D model is in the client: %s" % [models])
	for path: String in ["res://panels/vessel_panel.gd", "res://panels/vessel_plan.gd"]:
		var source := FileAccess.get_file_as_string(path)
		expect(not source.contains("GLTF") and not source.contains("Camera3D")
				and not source.contains("MeshInstance3D"), "%s loads a 3D scene" % path)
	host.free()
	return true


# IT-T15 (section 5, IT-I10): the provenance names the author, the licence, the source and the
# verification status, and lists every sprite.
func test_asset_provenance() -> bool:
	var text := FileAccess.get_file_as_string("res://assets/deck/PROVENANCE.md")
	expect(text.contains("Quaternius"), "the provenance does not name the author")
	expect(text.contains("CC0 1.0"), "the provenance does not name the licence")
	expect(text.contains("https://quaternius.com/packs/ultimatemodularscifi.html"),
			"the provenance does not name the source")
	expect(text.contains("a-verifier"), "the provenance does not give the status")
	var pngs := []
	_scan("res://assets/deck", [".png"], pngs)
	expect(pngs.size() >= 33, "%d sprite(s)" % pngs.size())
	for path: String in pngs:
		var base := path.get_file()
		expect(text.contains(base), "%s is not listed in PROVENANCE.md" % base)
	return true


# IT-T14 (section 5): the first increment dresses the bridge and the corridor; the other rooms
# are tiled and closed, with their post when a screen is declared.
func test_first_increment() -> bool:
	var host := _new_host()
	var view := _example("vessel.json")
	host.show_view(view)
	var plan := _vessel_plan(host)
	expect(plan.call("furnished") == ["bridge", "corridor"], "furnished: %s"
			% [plan.call("furnished")])
	var posts: Array = plan.get("posts")
	expect(_post_pieces(posts) == ["bridge", "bay_1"], "post pieces: %s" % [_post_pieces(posts)])
	for piece: Dictionary in view.plan.pieces:
		expect(plan.call("floor_tiles", piece.piece) > 0,
				"piece %s has no floor" % piece.piece)
	expect(plan.call("sprite_count", "console") == 2, "consoles: %d"
			% plan.call("sprite_count", "console"))
	host.free()
	return true


## Every file under `path` ending with one of `suffixes`, hidden folders left out.
func _scan(path: String, suffixes: Array, found: Array) -> void:
	var dir := DirAccess.open(path)
	if dir == null:
		return
	dir.list_dir_begin()
	var name := dir.get_next()
	while name != "":
		if not name.begins_with("."):
			var full := path.path_join(name)
			if dir.current_is_dir():
				_scan(full, suffixes, found)
			else:
				for suffix: String in suffixes:
					if name.ends_with(suffix):
						found.append(full)
						break
		name = dir.get_next()
	dir.list_dir_end()


## The plan the vessel panel holds.
func _vessel_plan(host: PanelHost) -> Node:
	return host.panel.get("plan")


## The texts of the plan, in order; a hidden one does not show.
func _plan_labels(plan: Node) -> Array:
	var labels := plan.find_children("*", "Label", true, false)
	return labels.filter(func(label: Label) -> bool: return label.is_visible_in_tree()) \
			.map(func(label: Label) -> String: return label.text)


## The pieces of the posts, in order.
func _post_pieces(posts: Array) -> Array:
	return posts.map(func(post: Dictionary) -> String: return post.piece)


## Walks the character through waypoints, in metres, and says whether it arrived.
func _walk_to(plan: Node, waypoints: Array) -> bool:
	for target: Vector2 in waypoints:
		var guard := 0
		var player: Vector2 = plan.get("player")
		while player.distance_to(target) > 0.01 and guard < 400:
			var step: Vector2 = target - player
			plan.call("walk", step.normalized() * minf(0.15, step.length()))
			player = plan.get("player")
			guard += 1
		if player.distance_to(target) > 0.01:
			return false
	return true


## A conforming vessel view with a small deck, for the agent of a test.
func _vessel_stub() -> String:
	return '{"type":"view","request":0,"view":"vessel","vessel":5,"name":"Aube",' \
			+ '"crew":[],' \
			+ '"vessel_class":"light_freighter","class_designation":"vessel_class.light_freighter",' \
			+ '"module_places":4,"properties":[],"categories":[],"modules":[],' \
			+ '"screens":[],"plan":{"hull":[10,4],"pieces":[{"piece":"bridge","kind":"bridge",' \
			+ '"rect":[0,0,4,4]},{"piece":"corridor","kind":"corridor","rect":[4,1,6,2]}],"doors":[]}}'


## The lines of a file, zero when it does not exist.
func _count_lines(path: String) -> int:
	if not FileAccess.file_exists(path):
		return 0
	return FileAccess.get_file_as_string(path).count("\n")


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


func _new_host() -> PanelHost:
	var host := PanelHost.new()
	host.texts = Texts.new()
	root.add_child(host)
	return host


func _open_main(examples: String) -> Main:
	var main := Main.new()
	main.examples = examples
	root.add_child(main)
	await process_frame
	return main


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


func _items(list: ItemList) -> Array:
	return range(list.item_count).map(func(i: int) -> String: return list.get_item_text(i))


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
	var agent := _stub("radar", "#!/bin/sh\nprintf '%s\\n'\nprintf 'zz not json\\n'\nprintf '%s\\n'\n"
			% [first, second])
	var radar_feed := RadarFeed.new()
	root.add_child(radar_feed)
	var ticks := []
	var ended := [false]
	radar_feed.image.connect(func(message: Dictionary) -> void: ticks.append(message.tick))
	radar_feed.ended.connect(func() -> void: ended[0] = true)
	expect(radar_feed.start(agent, PackedStringArray()), "the agent does not start")
	await _until(func() -> bool: return ended[0])
	expect(ended[0], "the end of the agent is not seen")
	expect(ticks == [1.0, 2.0], "the images received are %s" % [ticks])
	expect(radar_feed.skipped == 1, "skipped: %d" % radar_feed.skipped)
	radar_feed.free()

	var main := Main.new()
	main.arguments = PackedStringArray(["--agent", agent, "--key", "/k", "--trust", "/t"])
	root.add_child(main)
	await process_frame
	expect(_items(main.list).size() == 4
			and _items(main.list)[3] == main.texts.text("client.view.radar"),
			"the list shows %s" % [_items(main.list)])
	main.list.item_selected.emit(3)
	await _until(func() -> bool: return main.host.radar != null and main.host.radar.state == "ended")
	expect(main.host.radar != null and main.host.radar.state == "ended", "the radar did not end")
	expect(main.host.radar != null
			and main.host.radar.status.text == main.texts.text("client.radar.feed_ended"),
			"the end is not shown")
	main.free()

	main = Main.new()
	main.arguments = PackedStringArray(["--agent", agent])
	root.add_child(main)
	await process_frame
	main.list.item_selected.emit(3)
	expect(main.host.refusal == "client.feed_configure" and main.host.radar == null,
			"an incomplete launch shows %s" % [main.host.refusal])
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
