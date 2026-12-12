extends RefCounted
## Geometry of the dock tarmac markings, in metres (specs/noyau/marquages-du-tarmac.md). All of it
## is derived from the hull of the vessel, so a vessel keeps the same place in its stand at every
## dock. Presentation values come from `res://data/tarmac.json`.

const CONFIG := "res://data/tarmac.json"


static func config() -> Dictionary:
	return JSON.parse_string(FileAccess.get_file_as_string(CONFIG))


## The axis-aligned direction of the bow: from the hull centre towards the mean of the nose
## points; west when the plan has no nose.
static func nose_direction(hull: Rect2, nose: PackedVector2Array) -> Vector2:
	if nose.is_empty():
		return Vector2.LEFT
	var mean := Vector2.ZERO
	for point in nose:
		mean += point
	var way := mean / nose.size() - hull.get_center()
	if absf(way.x) >= absf(way.y):
		return Vector2.RIGHT if way.x >= 0.0 else Vector2.LEFT
	return Vector2.DOWN if way.y >= 0.0 else Vector2.UP


## The markings of a hull. `cargo` and `gangway` are hatches ({"rect", "outward"}) or empty.
## Result: frame, stop_bar (two points), axis (two points), handling, gangway, exclusion (rects;
## empty when there is no hatch), number_at (where the number starts: beyond the tip of the glazed
## nose when `nose_points` is given, so the nose never covers it).
static func compute(hull: Rect2, nose_dir: Vector2, cargo: Dictionary, gangway: Dictionary,
		cfg: Dictionary, nose_points := PackedVector2Array()) -> Dictionary:
	var margin := float(cfg.margin_m)
	var frame := hull.grow(margin)
	var centre := hull.get_center()
	var across := Vector2(absf(nose_dir.y), absf(nose_dir.x))
	var half_long := absf(nose_dir.x) * hull.size.x * 0.5 + absf(nose_dir.y) * hull.size.y * 0.5
	var half_wide := absf(across.x) * hull.size.x * 0.5 + absf(across.y) * hull.size.y * 0.5
	var bar_centre := centre + nose_dir * (half_long + margin)
	var tail_edge := centre - nose_dir * half_long
	var depth := float(cfg.exclusion_depth_m)
	var reach := 0.0
	for point: Vector2 in nose_points:
		reach = maxf(reach, (point - centre).dot(nose_dir) - half_long)
	var behind := Rect2(tail_edge - nose_dir * depth - across * half_wide,
			Vector2(absf(nose_dir.x) * depth + absf(across.x) * half_wide * 2.0,
					absf(nose_dir.y) * depth + absf(across.y) * half_wide * 2.0))
	return {
		"frame": frame,
		"stop_bar": [bar_centre - across * (half_wide + margin), bar_centre + across * (half_wide + margin)],
		"axis": [tail_edge, bar_centre],
		"handling": _zone(cargo, float(cfg.handling_depth_m), float(cfg.zone_side_m)),
		"gangway": _zone(gangway, float(cfg.gangway_depth_m), float(cfg.zone_side_m)),
		"exclusion": behind.abs(),
		"number_at": bar_centre + nose_dir * (reach + float(cfg.number_offset_m)),
	}


## The service rectangle against a hatch, on its outward side; empty when there is no hatch.
static func _zone(hatch: Dictionary, depth: float, side: float) -> Rect2:
	if hatch.is_empty():
		return Rect2()
	var rect: Rect2 = hatch.rect
	var outward: Vector2 = hatch.outward
	if outward.y > 0.0:
		return Rect2(rect.position.x - side, rect.end.y, rect.size.x + side * 2.0, depth)
	if outward.y < 0.0:
		return Rect2(rect.position.x - side, rect.position.y - depth, rect.size.x + side * 2.0, depth)
	if outward.x > 0.0:
		return Rect2(rect.end.x, rect.position.y - side, depth, rect.size.y + side * 2.0)
	return Rect2(rect.position.x - depth, rect.position.y - side, depth, rect.size.y + side * 2.0)
