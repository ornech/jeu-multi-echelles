extends SceneTree

const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const PathSearch := preload("res://deck/path_search.gd")

var failures := 0

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)

func _initialize() -> void:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var plan := DeckPlan.new({"pieces": [{"piece": "hall", "kind": "station_corridor",
		"rect": [0, 0, 20, 6], "furnished": true, "props": [
		{"kind": "crate", "centre": [10, 4], "size": [2, 1], "solid": true}]}], "doors": []}, settings)
	var grid := WalkGrid.new(plan, 0.1)
	var start := Vector2(1, 2)
	var end := Vector2(19, 2)
	var base := grid.path(start, end)
	var first := PathSearch.varied_path(grid, start, base, {"amplitude": 0.35, "spacing": 2.5, "seed": "1:1"})
	var second := PathSearch.varied_path(grid, start, base, {"amplitude": 0.35, "spacing": 2.5, "seed": "1:2"})
	check(first.size() > base.size(), "long straight route receives intermediate visual waypoints")
	check(first != second, "successive journeys do not follow the exact same axis")
	check(first == PathSearch.varied_path(grid, start, base, {"amplitude": 0.35, "spacing": 2.5, "seed": "1:1"}), "same request is reproducible")
	check(first[first.size() - 1] == base[base.size() - 1], "destination is preserved")
	var previous := start
	for point: Vector2 in first:
		check(grid.is_clear(previous, point), "each varied path segment remains clear")
		check(absf(point.y - 2) <= 0.36, "variation remains small")
		previous = point
	var near_wall := grid.path(Vector2(1, 0.45), Vector2(19, 0.45))
	previous = Vector2(1, 0.45)
	for point: Vector2 in PathSearch.varied_path(grid, previous, near_wall, {"amplitude": 0.35, "spacing": 2.5, "seed": "2:7"}):
		check(grid.is_clear(previous, point), "variation beside a wall never crosses it")
		previous = point
	check(base == PathSearch.varied_path(grid, start, base, {}), "urgent direct navigation remains unchanged without variation")
	print("passer variation: %d failures" % failures)
	quit(1 if failures else 0)
