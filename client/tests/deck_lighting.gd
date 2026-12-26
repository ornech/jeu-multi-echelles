extends SceneTree
## The cost of the lamps of a deck joined to a port: the layers as large as the deck read the light
## map and no lamp of the rooms lights them pixel by pixel (specs/noyau/bord-du-vaisseau.md, 3.4).

const Aboard := preload("res://deck/aboard_view.gd")
const LightMap := preload("res://deck/light_map.gd")
const Layer := preload("res://deck/layer.gd")
const Texts := preload("res://scripts/texts.gd")

var failures := 0


func check(condition: bool, message: String) -> void:
	if not condition:
		failures += 1
		printerr("FAIL " + message)


func _init() -> void:
	run()


func run() -> void:
	await process_frame
	var fixture: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	view.receive(fixture.aboard)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": str(fixture.port.layout.name)}})
	var map: LightMap = view._light_map
	map.set_process(false)
	var room_lamps := 0
	var on_layers := 0
	for lamp: PointLight2D in view._world.find_children("*", "PointLight2D", true, false):
		if lamp.is_queued_for_deletion():
			continue
		if lamp.get_parent() == view._world:
			room_lamps += 1
			check(lamp.range_item_cull_mask & LightMap.SHEET_LIGHTS != 0, "a room lamp misses the map")
			on_layers += int(lamp.range_item_cull_mask & LightMap.LAYER_LIGHTS != 0)
	check(room_lamps > 10, "the port and the vessel have lamps")
	check(on_layers == 0, "%d room lamps light the large layers one by one" % on_layers)
	check(view._hand_lamp.range_item_cull_mask & LightMap.LAYER_LIGHTS != 0,
			"the torch does not light the floor")
	for drawing: Node in [view._drawing, view._station_drawing]:
		for layer: Node in drawing.get_children():
			if layer is Layer:
				check(layer.material != null, "a large layer is lit by every lamp")
	await _bakes(view, map)
	await _rests(view)
	view.queue_free()
	await process_frame
	print("Deck lighting: %d lamps, %d failures" % [room_lamps, failures])
	quit(1 if failures else 0)


func _stale(map: LightMap) -> bool:
	return map._all_stale or not map._stale.is_empty()


## The map is drawn once, then only after a door has moved, and not at every frame.
func _bakes(view: Aboard, map: LightMap) -> void:
	map._process(1.0)
	check(not _stale(map), "the map is not drawn")
	map._process(1.0)
	check(not _stale(map), "the map is drawn again with nothing changed")
	var door: Node2D = view.doors[0]
	door.advance(0.1, not door.wanted_open)
	check(_stale(map), "a door that moves leaves the light as it was")
	map._process(LightMap.DRAWN_EVERY * 0.1)
	map.touch(door.position)
	map._process(0.001)
	check(_stale(map), "the map is drawn at every frame of a door")
	map.shown_area = Rect2(door.position + Vector2(1e6, 0.0), Vector2.ONE)
	map._process(1.0)
	check(_stale(map), "a door out of sight draws the map again")
	map.shown_area = Rect2(door.position, Vector2.ONE)
	map._process(1.0)
	check(not _stale(map), "the light of a moved door is never drawn")
	var again := map._tiles.filter(func(tile: Polygon2D) -> bool: return tile.visible).size()
	check(again > 0 and again * 2 < map._tiles.size(),
			"a door draws %d of the %d sheets again" % [again, map._tiles.size()])
	map._process(0.0)
	var burning := map._lamps.filter(func(lamp: PointLight2D) -> bool: return lamp.visible).size()
	check(burning > 0 and burning * 2 < map._lamps.size(),
			"%d of the %d lamps burn for one door" % [burning, map._lamps.size()])
	var red := map.ambient
	view.red_share = 1.0
	check(map.ambient != red, "the red light does not reach the map")
	await process_frame


## A deck where nothing moves is not painted again: its largest layers cost milliseconds each.
func _rests(view: Aboard) -> void:
	view._update_hatch_state()
	view._follow_cargo_drawing()
	await process_frame
	await process_frame
	var painted: Array[String] = []
	var still: Array[Node] = [view._cargo_layer, view._ramp_layer, view._drawing._wall_layer]
	still.append_array(view._station_drawing._furniture_layers)
	for layer: Node in still:
		layer.draw.connect(func() -> void: painted.append(str(layer.painter)))
	view._update_hatch_state()
	view._follow_cargo_drawing()
	await process_frame
	await process_frame
	check(painted.is_empty(), "a deck at rest is painted again: %s" % [painted])
	view._ramp_fraction = 0.5 if view._ramp_fraction != 0.5 else 0.6
	view._follow_cargo_drawing()
	await process_frame
	await process_frame
	check(painted.size() == 2, "the ramp that moves is not painted: %s" % [painted])
