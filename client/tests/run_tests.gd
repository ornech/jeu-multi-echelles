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

const TESTS := [
	"test_examples", "test_refusals", "test_added_panel", "test_catalogue_only",
	"test_missing_translations", "test_area_sizes", "test_feed",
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
		"vessel.json": [VesselPanel, [
			"Fiche du vaisseau : Vaisseau d'exemple — Cargo léger",
			"Places de module : 4",
			"Propriétés",
			"Capacité d'un caisson : 10000 kilogramme",
			"Emplacements de caisson : 4 caissons",
			"Vitesse d'éjection : 1000000 mètre par seconde",
			"Capacité en carburant : 24000 kilogramme",
			"Masse : 15000 kilogramme (classe), 60000 kilogramme (vaisseau)",
			"Poussée : 1216440 newton",
			"Systèmes embarqués",
			"Propulsion",
			"Réservoir × 1",
			"Réacteur à fusion × 1",
			"Propulseur × 2",
			"Énergie",
			"Générateur × 1",
			"Modules",
			"Soute × 1",
			"Infirmerie × 1",
		]],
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
  vessel) printf '{"type":"view","request":0,"view":"vessel","vessel":5,"name":"Aube","vessel_class":"light_freighter","class_designation":"vessel_class.light_freighter","module_places":4,"properties":[],"categories":[],"modules":[]}' ;;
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
	expect(_items(main.list) == ["Position", "Journal de bord", "Fiche du vaisseau"],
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
		"Fiche du vaisseau : Aube — Cargo léger", "Places de module : 4",
		"Propriétés", "Systèmes embarqués", "Modules",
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


## The lines the area shows, in order.
func _shown(host: PanelHost) -> Array:
	var labels := host.find_children("*", "Label", true, false)
	return labels.map(func(label: Label) -> String: return label.text)


func _items(list: ItemList) -> Array:
	return range(list.item_count).map(func(i: int) -> String: return list.get_item_text(i))


func _expect_refused(host: PanelHost, id: String, case: String) -> void:
	expect(host.refusal == id and host.panel == null, "%s: %s" % [case, host.refusal])
	expect(_shown(host) == [host.texts.text(id)], "%s shows %s" % [case, _shown(host)])
	expect(host.get_child_count() == 1, "%s: something of the previous view stays" % case)


## Copies of `view` with one thing wrong. The parameters of a message are free, and so are the
## names of claim parameters; `class_value` is the only optional field.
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
			if not free_names and key != "class_value":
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
