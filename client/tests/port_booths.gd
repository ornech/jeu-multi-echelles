extends SceneTree
## Run: godot --headless --path client --script res://tests/port_booths.gd

const PortPlan = preload("res://deck/port_plan.gd")
const DeckPlan = preload("res://deck/deck_plan.gd")
const WalkGrid = preload("res://deck/walk_grid.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var layout := {"modules": [{"id": 0, "module": "hall", "turns": 0,
		"rect": [0, 0, 32000, 28000], "joints": []}], "trade_counters": []}
	for index in 8:
		layout.trade_counters.append({"issuer": index + 1, "faction": "Test faction %d" % (index + 1),
			"kind": "organization", "contracts": [], "counter": 1,
			"hp": 3, "corpse_visible": false})
	var port: Dictionary = PortPlan.build(layout, 0, {})
	var deck := DeckPlan.new(port,
		JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json")))
	var booths: Array = deck.props.filter(func(prop: Dictionary) -> bool:
		return prop.kind == "shopfront")
	if booths.size() != 8:
		_fail("expected eight booths, got %d" % booths.size())
		return
	var grid := WalkGrid.new(deck, 0.1)
	for first_index in booths.size():
		var booth: Dictionary = booths[first_index]
		var neighbours := 0
		for second_index in booths.size():
			if first_index == second_index:
				continue
			var other: Rect2 = booths[second_index].rect
			var overlap_x := minf(booth.rect.end.x, other.end.x) \
				- maxf(booth.rect.position.x, other.position.x)
			var overlap_y := minf(booth.rect.end.y, other.end.y) \
				- maxf(booth.rect.position.y, other.position.y)
			if overlap_x > 0.001 and overlap_y > 0.001:
				_fail("booths overlap")
				return
			if (absf(booth.rect.end.x - other.position.x) < 0.01 \
					or absf(other.end.x - booth.rect.position.x) < 0.01) and overlap_y > 0.0:
				neighbours += 1
			elif (absf(booth.rect.end.y - other.position.y) < 0.01 \
					or absf(other.end.y - booth.rect.position.y) < 0.01) and overlap_x > 0.0:
				neighbours += 1
		if neighbours == 0:
			_fail("booth %s is separated from the others" % booth.subject)
			return
		var front: Vector2 = Vector2.DOWN.rotated(float(booth.turns) * PI * 0.5)
		var approach: Vector2 = booth.rect.get_center() + front * 3.0
		if grid.path(Vector2(16, 4), approach).is_empty():
			_fail("booth %s has no reachable entrance" % booth.subject)
			return
		for prop: Dictionary in deck.props:
			if str(prop.get("subject", "")) != str(booth.subject) \
					or str(prop.kind) not in ["service_counter", "console"]:
				continue
			if not booth.rect.grow(0.01).encloses(prop.rect):
				_fail("booth %s has furniture outside its footprint" % booth.subject)
				return
	print("Eight booths are adjacent, reachable, and furnished within their footprints.")
	quit()


func _fail(reason: String) -> void:
	printerr(reason)
	quit(1)
