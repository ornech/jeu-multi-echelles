extends SceneTree

const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")

var failures := 0

func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)

func _initialize() -> void:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var source := {"pieces": [
		{"piece": "hall", "kind": "airlock", "rect": [0, 0, 8, 6], "furnished": true,
		"props": [{"kind": "crate", "centre": [2, 2], "size": [1, 1], "solid": true}]},
		{"piece": "neighbor", "kind": "airlock", "rect": [8, 0, 8, 6], "furnished": true}],
		"doors": [{"between": ["hall", "neighbor"], "rect": [7.5, 2, 1, 2]}]}
	var plan := DeckPlan.new(source, settings)
	var grid := WalkGrid.new(plan, 0.1)
	check(not grid.is_free(Vector2(2, 2)), "original counter occupies floor")
	var moved: Dictionary = plan.props[0].duplicate(true)
	moved.rect.position += Vector2(2, 0)
	plan.replace_furniture("hall", [moved])
	grid.refresh_obstacles(plan.piece_named("hall").rect)
	check(grid.is_free(Vector2(2, 2)), "moved counter releases its original floor")
	check(not grid.is_free(Vector2(4, 2)), "moved counter blocks its new floor")
	var rebuilt := WalkGrid.new(plan, 0.1)
	var cells_match := true
	for x in range(grid._region.position.x, grid._region.end.x):
		for y in range(grid._region.position.y, grid._region.end.y):
			var cell := Vector2i(x, y)
			cells_match = cells_match and grid._grid.is_point_solid(cell) == rebuilt._grid.is_point_solid(cell)
	check(cells_match, "local update has exactly the same navigable cells as a fresh grid, including room borders")
	var path := grid.path(Vector2(2, 2), Vector2(12, 3))
	check(not path.is_empty(), "route through neighboring door survives furniture update")
	for point: Vector2 in path:
		check(grid.is_free(point), "updated path avoids current counter and walls")
	plan.replace_furniture("hall", [])
	grid.refresh_obstacles(plan.piece_named("hall").rect)
	check(grid.is_free(Vector2(4, 2)), "removing counter clears its collision")
	_test_collision_boundary(settings)
	print("walk grid updates: %d failures" % failures)
	quit(1 if failures else 0)


func _test_collision_boundary(settings: Dictionary) -> void:
	# A long wall aligned with the clearance of a cell row at large port coordinates.
	var plan := DeckPlan.new({"pieces": [{"piece": "hall", "kind": "airlock",
		"rect": [24, 192, 14, 12], "furnished": true}]}, settings)
	var wall := {"piece": "hall", "kind": "shop_wall", "solid": true,
		"rect": Rect2(27.25, 194.41, 3.0, 0.18)}
	plan.props.append(wall)
	var grid := WalkGrid.new(plan, 0.1)
	var from := Vector2(26.85, 194.15)
	var to := Vector2(33.65, 194.15)
	var route := grid.grid_path(from, to)
	check(not route.is_empty(), "a route around the kiosk wall exists")
	for at: Vector2 in route:
		var rect: Rect2 = wall.rect
		check(at.distance_to(at.clamp(rect.position, rect.end)) > DeckPlan.RADIUS,
			"grid route has positive collision clearance at %s" % at)
