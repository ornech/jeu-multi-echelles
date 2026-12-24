@tool
extends RefCounted
## The deck of the vessel, built from the plan of an `aboard` message and the display settings of
## `client/data/bord.json` (specs/noyau/bord-du-vaisseau.md, 3.4): rooms, doors, walls, hull,
## furniture and the console. Taken from `ship.gd` of the `tools/deck` mock-up, whose plan was
## written by hand. No genre, class nor room is named here: all come from the plan and settings.

const WALL := 0.24
const RADIUS := 0.26
const DOOR_PASSABLE := 0.6
## Corner assistance of the walk: the farthest sideways offset, in metres, that is corrected
## when a step is blocked by a corner, and the offsets tried one after the other.
const NUDGE_MAX := 0.45
const NUDGE_STEP := 0.05
## The plan is snapped to whole metres; the client gives human doors 25% more useful width.
const DOOR_PASSAGE_SCALE := 1.25
## Margin of the hull around the rooms, in metres.
const HULL_MARGIN := 0.55
## How far the outer shell stands from the rooms, and from the cockpit and the engine pods, which
## come out of it, and how much of the depth of these it covers, all but the depth in metres.
const SHELL_MARGIN := 1.05
const SHELL_COLLAR := 0.3
const SHELL_COVER := 0.55
## Distance from the console's edge to the place where the character uses it, in metres.
const CONSOLE_STEP := 0.55

## `{piece, kind, rect, look}`, `look` being the settings of its genre.
var pieces: Array = []
## `{between, axis, line, lo, hi, centre}`: `axis` v, the door stands in the vertical wall
## x = line and spans y from lo to hi; h, the other way round.
var doors: Array = []
## Non-wall transitions between connected station modules.
var portals: Array = []
var walls: Array[Rect2] = []
## Exterior doors, set in an opening cut into the hull wall of their room
## (specs/noyau/porte-exterieure.md, PE2): `{piece, rect, axis, line, lo, hi}`.
var hatches: Array = []
## Which exterior doors stand open, by index in `hatches`; a closed one stops the character like a
## wall, as the opening it fills would otherwise let him through.
var hatch_open := {}
## Outlines of the hull, in metres.
var hull: Array[PackedVector2Array] = []
## The outer shell of a vessel, in metres, from `build_shell`; the hatches open in recesses of it.
var shell: Array[PackedVector2Array] = []
## The glazed nose before the room whose genre has one (3.4): its outline from one end of the opening
## to the other, the indices of its glazed segments, the room and the opening cut in its wall.
var nose := PackedVector2Array()
var glazed: Array = []
var nose_piece := {}
var _cockpit_collision: Array[PackedVector2Array] = []
## The vessel's own rooms when the class interior names them: berthed, the plan also holds the
## station, whose rooms must not move the middle of the ship.
var _ship_ids := {}
var openings: Array = []
## `{kind, rect, solid, variant, piece, turns, image}`; `turns` in quarter turns, `image` a path or "".
var props: Array = []


## Stable key of a physical piece of furniture across view reconstruction.
static func prop_contact_id(prop: Dictionary) -> int:
	var rect: Rect2 = prop.rect
	var stable := "%s|%s|%d|%d|%d|%d" % [str(prop.piece), str(prop.kind),
			roundi(rect.position.x * 1000.0), roundi(rect.position.y * 1000.0),
			roundi(rect.size.x * 1000.0), roundi(rect.size.y * 1000.0)]
	return (stable.hash() & 0x7fffffff) + 1
## The pieces of furniture and the nodes of an interior that could not be placed, each a sentence
## (specs/noyau/amenagement-des-classes.md, 3.3).
var reports: Array = []
## The console, if a genre of the plan carries one: `{rect, point, piece}`.
var console := {}
var settings: Dictionary


## `interior` is the layout of the class's interior scene, if any: piece id ->
## `{floor, wall, light, furnished, props, lights}` (specs/noyau/amenagement-des-classes.md, 3.1).
func _init(plan: Dictionary, display: Dictionary, interior := {}) -> void:
	settings = display
	for id: String in interior:
		_ship_ids[id] = true
	for piece: Dictionary in plan.get("pieces", []):
		var kind := str(piece.get("kind", ""))
		var genres: Dictionary = display.get("genres", {})
		var look: Dictionary = genres.get(kind, display.get("default", {}))
		if piece.get("look", {}) is Dictionary:
			look = look.merged(piece.get("look", {}), true)
		if interior.has(str(piece.piece)):
			look = _own_look(look, interior[str(piece.piece)])
		pieces.append({"piece": str(piece.piece), "kind": kind, "rect": _rect(piece.rect),
				"look": look, "category": piece.get("category", ""), "module": piece.get("module", ""),
				"private_to_captain": bool(piece.get("private_to_captain", false)),
				"local_only": bool(piece.get("local_only", false)),
				"open_deck": bool(piece.get("open_deck", false)),
				"furnished": bool(piece.get("furnished", false)),
				"props": piece.get("props", [])})
	for door: Dictionary in plan.get("doors", []):
		var found := _door(door)
		if not found.is_empty():
			doors.append(found)
	portals = plan.get("portals", []).duplicate(true)
	for door: Dictionary in plan.get("exterior_doors", []):
		var found := _hatch(door)
		if not found.is_empty():
			hatches.append(found)
	for piece: Dictionary in pieces:
		if piece.look.has("nose"):
			_build_nose(piece)
			break
	_build_walls()
	_build_hull()
	for id: String in interior:
		if piece_named(id).is_empty():
			reports.append("piece %s is not in the plan" % id)
	for piece: Dictionary in pieces:
		var own: Dictionary = interior.get(piece.piece, {})
		_place_own(piece, own.get("props", []) + piece.get("props", []))
		if not own.get("furnished", false) and not piece.get("furnished", false):
			_furnish(piece)


## The look of a genre with the settings of a piece of the interior that are not empty.
func _own_look(genre: Dictionary, own: Dictionary) -> Dictionary:
	var look := genre.duplicate()
	for key: String in ["floor", "wall", "light"]:
		if str(own.get(key, "")) != "":
			look[key] = str(own[key])
	for key: String in ["floor_texture", "wall_cap_texture", "airlock_texture"]:
		if own.get(key) is Texture2D:
			look[key] = own[key]
	if own.has("flickering_wall_lamps"):
		look["flickering_wall_lamps"] = own.flickering_wall_lamps
	if own.get("nose", {}) is Dictionary and not own.get("nose", {}).is_empty():
		look["nose"] = own.nose.duplicate(true)
		if own.get("cockpit_texture") is Texture2D:
			look["cockpit_texture"] = own.cockpit_texture
			look["cockpit_rect"] = own.cockpit_rect
			look["cockpit_obstacles"] = own.cockpit_obstacles
	return look


## Places the furniture of the interior scene in its piece; an item marked `console` is the console.
func _place_own(piece: Dictionary, own: Array) -> void:
	var room: Rect2 = piece.rect
	for item: Dictionary in own:
		var size := _vector2(item.size)
		var turns := int(item.get("quarter_turns", 0)) % 4
		var footprint := Vector2(size.y, size.x) if turns % 2 == 1 else size
		var rect := Rect2(room.position + _vector2(item.centre) - footprint * 0.5, footprint)
		var in_bridge_nose: bool = not nose.is_empty() and item.get("console", false) \
				and fits_in_bridge_nose(rect)
		if not room.encloses(rect) and not in_bridge_nose:
			reports.append("%s of %s overflows its piece" % [item.kind, piece.piece])
			continue
		if bool(item.get("solid", true)) and item.get("kind", "") != "intercom" \
				and blocks_a_door(rect):
			reports.append("%s of %s blocks a door" % [item.kind, piece.piece])
			continue
		props.append({"kind": str(item.kind), "rect": rect, "solid": bool(item.get("solid", true)),
				"variant": int(item.get("variant", 0)), "piece": piece.piece, "turns": turns,
				"service_id": str(item.get("service_id", "")),
				"repairable": bool(item.get("repairable", false)),
				"service_label": str(item.get("service_label", "")),
				"image": str(item.get("image", "")),
				"interaction_id": str(item.get("interaction_id", "")),
				"screen": str(item.get("screen", "")),
				"page": str(item.get("page", "")),
				"subject": str(item.get("subject", "")),
				"action": str(item.get("action", ""))})
		if item.get("console", false) and console.is_empty():
			_set_console(rect, piece)


func _vector2(value: Variant) -> Vector2:
	if value is Vector2:
		return value
	if value is Array and value.size() == 2:
		return Vector2(float(value[0]), float(value[1]))
	return Vector2.ZERO

## Replace furniture without changing rooms, doors, hull or display identity.
func replace_furniture(room: String, incoming: Array) -> void:
	props = props.filter(func(prop: Dictionary) -> bool: return str(prop.piece) != room)
	props.append_array(incoming.duplicate(true))


## Geometry snapshot for a worker-owned walking grid. No scene nodes or mutable hatch state.
func navigation_copy(room_ids: Array = []):
	var copy = get_script().new({}, {})
	copy.pieces = pieces.filter(func(piece: Dictionary) -> bool:
		return room_ids.is_empty() or room_ids.has(str(piece.piece))).duplicate(true)
	var bounds := Rect2()
	for piece: Dictionary in copy.pieces:
		bounds = piece.rect if bounds.size == Vector2.ZERO else bounds.merge(piece.rect)
	copy.walls = walls.filter(func(wall: Rect2) -> bool:
		return room_ids.is_empty() or bounds.grow(1.0).intersects(wall, true))
	copy.props = props.filter(func(prop: Dictionary) -> bool:
		return room_ids.is_empty() or room_ids.has(str(prop.piece))).duplicate(true)
	copy.portals = portals.filter(func(portal: Dictionary) -> bool:
		return room_ids.is_empty() or (room_ids.has(str(portal.get("piece", ""))) \
			and room_ids.has(str(portal.get("target_piece", ""))))).duplicate(true)
	if room_ids.is_empty() or room_ids.has(str(nose_piece.get("piece", ""))):
		copy.nose = nose.duplicate()
		copy.nose_piece = nose_piece.duplicate(true)
	return copy


## The room under `point`, or an empty dictionary.
func piece_at(point: Vector2) -> Dictionary:
	for piece: Dictionary in pieces:
		if (piece.rect as Rect2).has_point(point):
			return piece
	if not nose_piece.is_empty() and Geometry2D.is_point_in_polygon(point, nose):
		return nose_piece
	return {}


func piece_named(name: String) -> Dictionary:
	for piece: Dictionary in pieces:
		if piece.piece == name:
			return piece
	return {}


## A bridge console may stand in the glazed half-hexagonal nose, outside its rectangular room.
func fits_in_bridge_nose(rect: Rect2) -> bool:
	if nose.is_empty():
		return false
	for corner in [rect.position, Vector2(rect.end.x, rect.position.y),
			Vector2(rect.position.x, rect.end.y), rect.end]:
		if not Geometry2D.is_point_in_polygon(corner, nose):
			return false
	return true


## Whether a point is in the walkable nose, outside the rectangular bridge room.
func in_bridge_nose(point: Vector2) -> bool:
	return not nose_piece.is_empty() and Geometry2D.is_point_in_polygon(point, nose)


func door_rect(index: int) -> Rect2:
	var door: Dictionary = doors[index]
	var length: float = door.hi - door.lo
	if door.axis == "v":
		return Rect2(door.line - WALL * 0.5, door.lo, WALL, length)
	return Rect2(door.lo, door.line - WALL * 0.5, length, WALL)


## The first door between the two rooms, or an empty dictionary.
func door_between(a: String, b: String) -> Dictionary:
	for door: Dictionary in doors:
		if a in door.between and b in door.between:
			return door
	return {}


## Whether the character may stand at `point`; `openness` gives each door from 0 to 1.
func is_free(point: Vector2, openness: Array) -> bool:
	if piece_at(point).is_empty():
		return false
	if (in_bridge_nose(point) and _touches_nose_wall(point)) or _touches_cockpit_console(point):
		return false
	for wall in walls:
		if _touches(wall, point):
			return false
	for prop: Dictionary in props:
		if prop.solid and _touches(prop.rect, point):
			return false
	for i in doors.size():
		if openness[i] < DOOR_PASSABLE and _touches(door_rect(i), point):
			return false
	for i in hatches.size():
		if not bool(hatch_open.get(i, false)) and _touches(hatches[i].rect, point):
			return false
	return true


## Short fist travel must not cross a wall, a closed door or solid furniture.
func clear_melee(from: Vector2, to: Vector2, openness: Array) -> bool:
	var steps := maxi(2, ceili(from.distance_to(to) / 0.1))
	for index in range(1, steps):
		if not is_free(from.lerp(to, float(index) / float(steps)), openness):
			return false
	return true


## The glazed outline is a physical wall, not walkable floor up to the centre of its stroke.
func _touches_nose_wall(point: Vector2) -> bool:
	var width := float(nose_piece.look.get("nose", {}).get("wall", 0.2)) * 0.5 + RADIUS
	for index in maxi(nose.size() - 1, 0):
		var nearest := Geometry2D.get_closest_point_to_segment(point, nose[index], nose[index + 1])
		if point.distance_to(nearest) < width:
			return true
	return false


## The two angled wings of a class-specific cockpit console are solid even though their visual
## footprint follows the nose rather than one axis-aligned furniture rectangle.
func _touches_cockpit_console(point: Vector2) -> bool:
	if not _cockpit_collision.is_empty():
		for outline in _cockpit_collision:
			if Geometry2D.is_point_in_polygon(point, outline):
				return true
		return false
	if not props.any(func(prop: Dictionary) -> bool: return prop.kind == "cockpit_console"):
		return false
	var middle := Vector2.ZERO
	for nose_point: Vector2 in nose:
		middle += nose_point / float(nose.size())
	for index: int in [0, 1, 3, 4]:
		if index >= nose.size() - 1:
			continue
		var a := nose[index]
		var b := nose[index + 1]
		var inward := (b - a).orthogonal().normalized()
		if inward.dot(middle - a) < 0.0:
			inward = -inward
		var wing := PackedVector2Array([a + inward * 0.12, b + inward * 0.12,
				b + inward * 0.76, a + inward * 0.76])
		for grown: PackedVector2Array in Geometry2D.offset_polygon(wing, RADIUS):
			if Geometry2D.is_point_in_polygon(point, grown):
				return true
	return false


## One step, axis by axis, so the character slides along what it hits. When a move along one
## axis is blocked only by a corner (a doorway of one cell, a wall end), the character is also
## nudged sideways toward the opening, so that being a little off the axis never stops it.
func step(from: Vector2, delta: Vector2, openness: Array) -> Vector2:
	var at := from
	var along := [Vector2(delta.x, 0.0), Vector2(0.0, delta.y)]
	for i in 2:
		var move: Vector2 = along[i]
		if move == Vector2.ZERO:
			continue
		if is_free(at + move, openness):
			at += move
			continue
		var other: Vector2 = along[1 - i]
		at = _nudged(at, move, other, openness)
	return at


## `at` moved sideways, towards the nearest side where `move` would be free, when that side is
## within NUDGE_MAX and the character is not pushing the other way; then advanced along `move`
## if the way is open from there. `at` itself when no opening is that near.
func _nudged(at: Vector2, move: Vector2, other: Vector2, openness: Array) -> Vector2:
	var side := Vector2(0.0, 1.0) if move.x != 0.0 else Vector2(1.0, 0.0)
	var pushed := other.dot(side)
	var shift := move.length()
	var k := NUDGE_STEP
	while k <= NUDGE_MAX:
		var choice := 0.0
		for sign in [1.0, -1.0]:
			if pushed * sign < 0.0:
				continue
			if is_free(at + side * sign * k + move, openness) \
					and is_free(at + side * sign * minf(k, shift), openness):
				if choice == 0.0 or pushed * sign > 0.0:
					choice = sign
		if choice != 0.0:
			at += side * choice * minf(k, shift)
			if is_free(at + move, openness):
				at += move
			return at
		k += NUDGE_STEP
	return at


## A free point near the centre of a room, for a character placed there.
func centre_of(name: String) -> Vector2:
	var piece := piece_named(name)
	if piece.is_empty():
		return Vector2.ZERO
	var rect: Rect2 = piece.rect
	var all_open := []
	all_open.resize(doors.size())
	all_open.fill(1.0)
	var centre := rect.get_center()
	for ring in 12:
		for k in 8:
			var at := centre + Vector2.from_angle(TAU * k / 8.0) * 0.4 * ring
			if rect.has_point(at) and is_free(at, all_open):
				return at
	return centre


func _rect(values: Array) -> Rect2:
	return Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))


## A door of the plan as a wall opening, from the two rooms it joins: the shared edge gives its
## axis, so a square door rectangle is read without doubt.
func _door(door: Dictionary) -> Dictionary:
	var between: Array = door.get("between", [])
	if between.size() != 2:
		return {}
	var a := piece_named(str(between[0]))
	var b := piece_named(str(between[1]))
	if a.is_empty() or b.is_empty():
		return {}
	var ra: Rect2 = a.rect
	var rb: Rect2 = b.rect
	var r := _rect(door.rect)
	var found := {"between": [str(between[0]), str(between[1])]}
	if door.has("service"):
		found["service"] = str(door.service)
	var extra := 0.0
	if is_equal_approx(ra.end.x, rb.position.x) or is_equal_approx(rb.end.x, ra.position.x):
		var line := ra.end.x if is_equal_approx(ra.end.x, rb.position.x) else rb.end.x
		extra = r.size.y * (DOOR_PASSAGE_SCALE - 1.0) * 0.5
		r.position.y -= extra
		r.size.y += extra * 2.0
		found.merge({"axis": "v", "line": line, "lo": r.position.y, "hi": r.end.y})
	else:
		var line := ra.end.y if is_equal_approx(ra.end.y, rb.position.y) else rb.end.y
		extra = r.size.x * (DOOR_PASSAGE_SCALE - 1.0) * 0.5
		r.position.x -= extra
		r.size.x += extra * 2.0
		found.merge({"axis": "h", "line": line, "lo": r.position.x, "hi": r.end.x})
	var mid: float = (found.lo + found.hi) * 0.5
	found["centre"] = Vector2(found.line, mid) if found.axis == "v" else Vector2(mid, found.line)
	return found


## An exterior door of the plan on the edge of its room: the edge its rectangle lies on gives its
## axis, as for a door between two rooms. A door off the edges of a drawn room is not drawn.
func _hatch(door: Dictionary) -> Dictionary:
	var piece := piece_named(str(door.get("piece", "")))
	if piece.is_empty():
		return {}
	var room: Rect2 = piece.rect
	var r := _rect(door.rect)
	var lo: float
	var hi: float
	var line: float
	var axis: String
	# The opening is the cell beyond the edge of the room or the last cell inside it.
	if is_equal_approx(r.size.y, 1.0) and (is_equal_approx(r.position.y, room.position.y)
			or is_equal_approx(r.position.y, room.end.y) or is_equal_approx(r.end.y, room.end.y)):
		axis = "h"
		line = room.end.y if is_equal_approx(r.end.y, room.end.y) else r.position.y
		lo = r.position.x
		hi = r.end.x
	elif is_equal_approx(r.size.x, 1.0) and (is_equal_approx(r.position.x, room.position.x)
			or is_equal_approx(r.position.x, room.end.x) or is_equal_approx(r.end.x, room.end.x)):
		axis = "v"
		line = room.end.x if is_equal_approx(r.end.x, room.end.x) else r.position.x
		lo = r.position.y
		hi = r.end.y
	else:
		return {}
	var depth := WALL * 1.6
	var rect := Rect2(line - depth * 0.5, lo, depth, hi - lo) if axis == "v" \
			else Rect2(lo, line - depth * 0.5, hi - lo, depth)
	return {"piece": piece.piece, "rect": rect, "axis": axis, "line": line, "lo": lo, "hi": hi}


## Walls are the union of the room edges, minus the doorways.
func _build_walls() -> void:
	var lines := {}
	for piece: Dictionary in pieces:
		if bool(piece.get("open_deck", false)):
			continue
		var r: Rect2 = piece.rect
		_add_edge(lines, "v", r.position.x, r.position.y, r.end.y)
		_add_edge(lines, "v", r.end.x, r.position.y, r.end.y)
		_add_edge(lines, "h", r.position.y, r.position.x, r.end.x)
		_add_edge(lines, "h", r.end.y, r.position.x, r.end.x)
	for key: String in lines:
		var entry: Dictionary = lines[key]
		var spans: Array = entry.spans
		spans.sort_custom(func(a: Vector2, b: Vector2) -> bool: return a.x < b.x)
		var merged: Array = []
		for span: Vector2 in spans:
			if not merged.is_empty() and span.x <= merged[-1].y + 0.001:
				merged[-1] = Vector2(merged[-1].x, maxf(merged[-1].y, span.y))
			else:
				merged.append(span)
		for door: Dictionary in doors + openings + hatches:
			if door.axis != entry.axis or not is_equal_approx(door.line, entry.line):
				continue
			var cut: Array = []
			for span: Vector2 in merged:
				if door.hi <= span.x or door.lo >= span.y:
					cut.append(span)
					continue
				if door.lo > span.x:
					cut.append(Vector2(span.x, door.lo))
				if door.hi < span.y:
					cut.append(Vector2(door.hi, span.y))
			merged = cut
		for span: Vector2 in merged:
			var from := span.x - WALL * 0.5
			var length := span.y - span.x + WALL
			if entry.axis == "v":
				walls.append(Rect2(entry.line - WALL * 0.5, from, WALL, length))
			else:
				walls.append(Rect2(from, entry.line - WALL * 0.5, length, WALL))


func _add_edge(lines: Dictionary, axis: String, line: float, lo: float, hi: float) -> void:
	var key := "%s%.3f" % [axis, line]
	if not lines.has(key):
		lines[key] = {"axis": axis, "line": line, "spans": []}
	lines[key].spans.append(Vector2(lo, hi))


## The direction, among the four, in which `room` looks away from the middle of the ship.
func outward(room: Rect2) -> Vector2:
	var ship := room
	for other: Dictionary in pieces:
		if _ship_ids.is_empty() or _ship_ids.has(other.piece):
			ship = ship.merge(other.rect)
	var away := room.get_center() - ship.get_center()
	var normal := Vector2.LEFT
	for side: Vector2 in [Vector2.RIGHT, Vector2.UP, Vector2.DOWN]:
		if side.dot(away) > normal.dot(away):
			normal = side
	return normal


## The outline of the hull around one room; an engine pod hugs its room and is chamfered.
func _room_outline(piece: Dictionary) -> PackedVector2Array:
	var pod: Dictionary = piece.look.get("pod", {})
	var margin := float(pod.get("margin", HULL_MARGIN))
	var r: Rect2 = (piece.rect as Rect2).grow(margin)
	var cut := float(pod.get("chamfer", 0.0))
	if cut <= 0.0:
		return PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end,
				Vector2(r.position.x, r.end.y)])
	return PackedVector2Array([r.position + Vector2(cut, 0), Vector2(r.end.x - cut, r.position.y),
			Vector2(r.end.x, r.position.y + cut), r.end - Vector2(0, cut), r.end - Vector2(cut, 0),
			Vector2(r.position.x + cut, r.end.y), Vector2(r.position.x, r.end.y - cut),
			r.position + Vector2(0, cut)])


## The nose stands on the wall of the room that looks away from the middle of the ship; its points
## are given across the opening (along it, outwards), in lengths of the opening.
func _build_nose(piece: Dictionary) -> void:
	var r: Rect2 = piece.rect
	var normal := outward(r)
	var shape: Dictionary = piece.look.nose
	var vertical := normal.y == 0.0
	var line := (r.position.x if normal.x < 0.0 else r.end.x) if vertical \
			else (r.position.y if normal.y < 0.0 else r.end.y)
	var lo := r.position.y if vertical else r.position.x
	var length := r.size.y if vertical else r.size.x
	var span := length * float(shape.span)
	lo += (length - span) * 0.5
	var along := Vector2.DOWN if vertical else Vector2.RIGHT
	var start := Vector2(line, lo) if vertical else Vector2(lo, line)
	for point: Array in shape.points:
		nose.append(start + along * span * float(point[1]) + normal * span * float(point[0]))
	glazed = shape.get("glazed", [])
	nose_piece = piece
	for footprint: PackedVector2Array in piece.look.get("cockpit_obstacles", []):
		var obstacle := footprint.duplicate()
		for index in obstacle.size():
			obstacle[index] += r.position
		_cockpit_collision.append_array(Geometry2D.offset_polygon(obstacle, RADIUS))
	openings.append({"axis": "v" if vertical else "h", "line": line, "lo": lo, "hi": lo + span})


## The hull: the union of the rooms, each grown by its margin; holes are dropped.
func _build_hull() -> void:
	var shapes: Array[PackedVector2Array] = []
	for piece: Dictionary in pieces:
		if bool(piece.get("open_deck", false)) or piece.look.has("cockpit_texture"):
			continue
		shapes.append(_room_outline(piece))
	if not nose.is_empty() and not nose_piece.look.has("cockpit_texture"):
		shapes.append_array(Geometry2D.offset_polygon(nose, HULL_MARGIN))
	for each in shapes:
		var shape := each
		var kept: Array[PackedVector2Array] = []
		for other in hull:
			if Geometry2D.intersect_polygons(shape, other).is_empty():
				kept.append(other)
				continue
			var largest := PackedVector2Array()
			for part: PackedVector2Array in Geometry2D.merge_polygons(shape, other):
				if _area(part) > _area(largest):
					largest = part
			shape = largest
		kept.append(shape)
		hull = kept


## The room of the cockpit: the one of the nose or, without a nose, of the console.
func _cockpit() -> Dictionary:
	return nose_piece if not nose_piece.is_empty() else piece_named(str(console.get("piece", "")))


## The way the bow points, among the four.
func bow() -> Vector2:
	var cockpit := _cockpit()
	return outward(cockpit.rect) if not cockpit.is_empty() else Vector2.LEFT


## The outer shell: one tapered body around the rooms, the same on both sides of the axis of the
## vessel, which the cockpit and the engine pods come out of.
func build_shell() -> void:
	shell.clear()
	if pieces.is_empty():
		return
	var cockpit := _cockpit()
	var forward := bow()
	var points := PackedVector2Array()
	for piece: Dictionary in pieces:
		if bool(piece.get("open_deck", false)):
			continue
		var rect: Rect2 = piece.rect
		var ahead := Vector2.ZERO
		if piece == cockpit:
			ahead = forward
		elif piece.look.has("pod"):
			ahead = outward(rect)
		if ahead != Vector2.ZERO:
			var hidden := rect.size * ahead.abs() * (1.0 - SHELL_COVER)
			rect.size -= hidden
			rect.position += hidden * Vector2(float(ahead.x < 0.0), float(ahead.y < 0.0))
			rect = rect.grow(SHELL_COLLAR - SHELL_MARGIN)
		for corner: Vector2 in [rect.position, Vector2(rect.end.x, rect.position.y), rect.end,
				Vector2(rect.position.x, rect.end.y)]:
			points.append(corner)
	var middle: Vector2 = cockpit.rect.get_center() if not cockpit.is_empty() \
			else (pieces[0].rect as Rect2).get_center()
	for index in points.size():
		points.append(points[index] - 2.0 * (points[index] - middle) * (Vector2.ONE - forward.abs()))
	shell = Geometry2D.offset_polygon(Geometry2D.convex_hull(points), SHELL_MARGIN,
			Geometry2D.JOIN_SQUARE)
	for hatch: Dictionary in hatches:
		var recess: Rect2 = hatch.rect
		var beyond: Vector2 = recess.get_center() - piece_named(hatch.piece).rect.get_center()
		var out := Vector2(signf(beyond.x), 0) if hatch.axis == "v" else Vector2(0, signf(beyond.y))
		recess = recess.grow_individual(0.25 * absf(out.y), 0.25 * absf(out.x),
				0.25 * absf(out.y), 0.25 * absf(out.x))
		recess = recess.expand(recess.get_center() + out * 1000.0)
		var cut: Array[PackedVector2Array] = []
		for part in shell:
			cut.append_array(Geometry2D.clip_polygons(part, PackedVector2Array([recess.position,
					Vector2(recess.end.x, recess.position.y), recess.end,
					Vector2(recess.position.x, recess.end.y)])))
		shell = cut


func _area(polygon: PackedVector2Array) -> float:
	var sum := 0.0
	for i in polygon.size():
		sum += polygon[i].cross(polygon[(i + 1) % polygon.size()])
	return absf(sum) * 0.5


## Places the furniture of the room's genre; the console is the item marked `console`.
func _furnish(piece: Dictionary) -> void:
	var room: Rect2 = piece.rect
	var inner := room.grow(-WALL * 0.5)
	for item: Dictionary in piece.look.get("furniture", []):
		var size := Vector2(float(item.size[0]), float(item.size[1]))
		if size.x <= 0.0:
			size.x += inner.size.x
		if size.y <= 0.0:
			size.y += inner.size.y
		size = size.clamp(Vector2(0.1, 0.1), inner.size)
		var at := Vector2(float(item.at[0]), float(item.at[1]))
		var rect := Rect2(inner.position + (inner.size - size) * at, size)
		if bool(item.get("solid", true)) and blocks_a_door(rect):
			continue
		if item.get("console", false) and console.get("piece", "") == piece.piece:
			continue
		props.append({"kind": str(item.prop), "rect": rect, "solid": bool(item.get("solid", true)),
				"variant": int(item.get("variant", 0)), "piece": piece.piece, "turns": 0, "image": "",
				"interaction_id": str(item.get("interaction_id", "")),
				"screen": str(item.get("screen", "")),
				"page": str(item.get("page", "")),
				"subject": str(item.get("subject", "")),
				"action": str(item.get("action", ""))})
		if item.get("console", false) and console.is_empty():
			_set_console(rect, piece)


## The console stands at `rect`; the point to use it is on the side facing the room's centre.
func _set_console(rect: Rect2, piece: Dictionary) -> void:
	var towards := ((piece.rect as Rect2).get_center() - rect.get_center()).normalized()
	var half := rect.size * 0.5
	var reach := minf(half.x / maxf(absf(towards.x), 0.001), half.y / maxf(absf(towards.y), 0.001))
	console = {"rect": rect, "piece": piece.piece,
			"point": rect.get_center() + towards * (reach + CONSOLE_STEP)}


## Furniture never stands in front of a door, inner or exterior.
func blocks_a_door(rect: Rect2) -> bool:
	for i in doors.size():
		if rect.intersects(door_rect(i).grow(0.7)):
			return true
	for hatch: Dictionary in hatches:
		if rect.intersects((hatch.rect as Rect2).grow(0.7)):
			return true
	return false


func _touches(rect: Rect2, point: Vector2) -> bool:
	var nearest := point.clamp(rect.position, rect.end)
	return nearest.distance_to(point) < RADIUS
