extends RefCounted
## Perspective view of the 3D system, centred on the selected body: markers,
## picking and orbit lines. Positions stay in 64-bit floats, relative to the
## centred body, until they become screen coordinates. The vertical axis of the
## view is ecliptic north (+z). No display node here.

const World := preload("res://scripts/world.gd")
const History := preload("res://scripts/history.gd")
const Traffic := preload("res://scripts/traffic.gd")


static func camera(state: RefCounted, size: Vector2) -> Dictionary:
	var yaw := deg_to_rad(state.yaw_deg)
	var pitch := deg_to_rad(state.pitch_deg)
	var forward := PackedFloat64Array([
		-cos(pitch) * cos(yaw), -cos(pitch) * sin(yaw), -sin(pitch)])
	var norm := sqrt(forward[0] * forward[0] + forward[1] * forward[1])
	var right := PackedFloat64Array([forward[1] / norm, -forward[0] / norm, 0.0])
	var up := PackedFloat64Array([
		right[1] * forward[2],
		-right[0] * forward[2],
		right[0] * forward[1] - right[1] * forward[0],
	])
	var distance: float = state.distance_au * state.model.au_km
	return {
		"forward": forward, "right": right, "up": up, "distance": distance,
		"near": distance * state.settings.camera.near_fraction,
		"focal": size.y / 2.0 / tan(deg_to_rad(state.settings.camera.fov_deg) / 2.0),
		"size": size,
	}


## [right, up, depth] of a point given relative to the centred body.
static func view_coordinates(view: Dictionary, x: float, y: float, z: float) -> PackedFloat64Array:
	var right: PackedFloat64Array = view.right
	var up: PackedFloat64Array = view.up
	var forward: PackedFloat64Array = view.forward
	return PackedFloat64Array([
		x * right[0] + y * right[1] + z * right[2],
		x * up[0] + y * up[1] + z * up[2],
		x * forward[0] + y * forward[1] + z * forward[2] + view.distance,
	])


## [x, y] in pixels of view coordinates in front of the near plane.
static func to_screen(view: Dictionary, point: PackedFloat64Array) -> PackedFloat64Array:
	var scale: float = view.focal / point[2]
	return PackedFloat64Array([
		view.size.x / 2.0 + point[0] * scale, view.size.y / 2.0 - point[1] * scale])


## Round length drawn at the bottom of the view, true at the depth of the centred
## body: {"pixels", "value", "unit": "au" or "km"}.
static func scale_bar(state: RefCounted, size: Vector2) -> Dictionary:
	var view := camera(state, size)
	var km_per_px: float = view.distance / view.focal
	var longest: float = state.settings.scale_bar.max_px * km_per_px
	var au_km: float = state.model.au_km
	var in_au: bool = longest >= state.settings.scale_bar.au_from * au_km
	var unit_km := au_km if in_au else 1.0
	var value := round_below(longest / unit_km)
	return {"pixels": value * unit_km / km_per_px, "value": value,
			"unit": "au" if in_au else "km"}


## Largest 1, 2 or 5 times a power of ten not above a positive number.
static func round_below(number: float) -> float:
	var power := pow(10.0, floorf(log(number) / log(10.0)))
	for digit in [5.0, 2.0]:
		if digit * power <= number:
			return digit * power
	return power


## Visible markers, front first: stations and vessels, then symbolic bodies by
## type priority and identifier, then bodies at true size, nearest first.
static func markers(state: RefCounted, size: Vector2) -> Array:
	var view := camera(state, size)
	var margin: float = state.settings.camera.screen_margin_px
	var area := Rect2(Vector2.ZERO, size).grow(margin)
	var centre: PackedFloat64Array = state.centre()
	var symbols: Array = []
	var discs: Array = []
	var by_type := {}
	for id in state.choice().ids:
		by_type.get_or_add(state.model.bodies[id].type, []).append(id)
	for type in state.settings.type_priority:
		if not state.shown_types[type]:
			continue
		for id in by_type.get(type, []):
			var at: PackedFloat64Array = state.position(id)
			var point := view_coordinates(
					view, at[0] - centre[0], at[1] - centre[1], at[2] - centre[2])
			if point[2] < view.near:
				continue
			var screen := to_screen(view, point)
			var position := Vector2(screen[0], screen[1])
			var symbol: float = state.settings.markers[type].diameter_px
			var true_diameter := apparent_diameter(view, state.radius_km(id), point[2])
			var diameter := maxf(symbol, true_diameter)
			# A disc may show while its centre is out of the view.
			if not area.grow(diameter / 2.0).has_point(position):
				continue
			var marker := {
				"id": id, "type": type, "position": position, "diameter": diameter,
				"depth": point[2], "true_size": true_diameter > symbol,
			}
			(discs if marker.true_size else symbols).append(marker)
	discs.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.depth < b.depth)
	var found: Array = symbols.filter(func(marker: Dictionary) -> bool:
		return not _hidden(discs, marker))
	found.append_array(discs)
	# Symbols in front, by cells no smaller than the reach of two of them.
	var cells := {}
	var cell := _largest_symbol(state)
	for marker in found:
		var named := _named(state, marker.id)
		if not marker.true_size:
			# Overlaps are only sought for the names that may be shown.
			named = named and not _covered(cells, cell, marker)
			cells.get_or_add(_cell_of(marker, cell), []).append(marker)
		marker.name_shown = named or marker.id == state.selected_id
	return World.markers(state, view, centre) + found


## Whether a disc lies between the camera and the centre of a marker.
static func _hidden(discs: Array, marker: Dictionary) -> bool:
	for disc in discs:
		var reach: float = disc.diameter / 2.0
		if marker.depth > disc.depth and disc.position.distance_to(marker.position) <= reach:
			return true
	return false


## Whether the filters show the name of a body that is not selected.
static func _named(state: RefCounted, id: String) -> bool:
	if state.is_small(id):
		return state.small_body_names
	if state.model.bodies[id].type == "satellite" and not state.is_sized(id):
		return false
	return state.major_names


static func _largest_symbol(state: RefCounted) -> float:
	var largest := 0.0
	for style in state.settings.markers.values():
		largest = maxf(largest, style.diameter_px)
	return largest


static func _cell_of(marker: Dictionary, cell: float) -> Vector2i:
	return Vector2i((marker.position / cell).floor())


## Whether a symbol overlaps one already in the cells.
static func _covered(cells: Dictionary, cell: float, marker: Dictionary) -> bool:
	var key := _cell_of(marker, cell)
	for dx in [-1, 0, 1]:
		for dy in [-1, 0, 1]:
			for front in cells.get(key + Vector2i(dx, dy), []):
				var reach: float = (front.diameter + marker.diameter) / 2.0
				if front.position.distance_to(marker.position) < reach:
					return true
	return false


## Diameter in pixels of a sphere at a depth; zero without a size, or when the
## camera plane cuts it.
static func apparent_diameter(view: Dictionary, radius_km: float, depth: float) -> float:
	if radius_km <= 0.0 or depth <= radius_km:
		return 0.0
	return 2.0 * view.focal * radius_km / sqrt(depth * depth - radius_km * radius_km)


## Identifier of the front marker under the point, or an empty string.
static func pick(front_first: Array, point: Vector2) -> String:
	for marker in front_first:
		if marker.position.distance_to(point) <= marker.diameter / 2.0:
			return marker.id
	return ""


## Bodies whose orbit is drawn in a view of the given size.
static func orbit_ids(state: RefCounted, size: Vector2) -> Array:
	var view := camera(state, size)
	var centre: PackedFloat64Array = state.centre()
	return state.choice().ids.filter(func(id: String) -> bool:
		var body: Dictionary = state.model.bodies[id]
		if not body.has("orbit") or not state.shown_types[body.type]:
			return false
		var satellite: bool = body.type == "satellite"
		if id != state.selected_id:
			if satellite and not (state.satellite_orbits or state.is_sized(id)):
				return false
			if state.is_small(id) and not state.small_body_orbits:
				return false
		return not (satellite and _under_marker(state, view, centre, id)))


## Depth of the central body of an orbit, and the farthest the orbit goes from it.
static func _orbit_extent(state: RefCounted, view: Dictionary, centre: PackedFloat64Array,
		id: String) -> Dictionary:
	var body: Dictionary = state.model.bodies[id]
	var parent: PackedFloat64Array = state.position(body.centre)
	var point := view_coordinates(view, parent[0] - centre[0], parent[1] - centre[1],
			parent[2] - centre[2])
	return {"depth": point[2], "reach": body.orbit.a_km * (1.0 + body.orbit.e)}


## Whether the whole orbit is hidden by the marker of its central body.
static func _under_marker(state: RefCounted, view: Dictionary, centre: PackedFloat64Array,
		id: String) -> bool:
	var extent := _orbit_extent(state, view, centre, id)
	if extent.depth <= extent.reach:
		return false
	var parent: Dictionary = state.model.bodies[state.model.bodies[id].centre]
	return apparent_diameter(view, extent.reach, extent.depth) \
			<= state.settings.markers[parent.type].diameter_px


## Number of segments of a body's orbit line, even. A line small on screen takes
## fewer: the longest chord stays within the tolerated sag.
static func segments(state: RefCounted, id: String, size: Vector2) -> int:
	var settings: Dictionary = state.settings
	var most: int = settings.orbit_points
	if state.is_small(id) and id != state.selected_id:
		most = settings.small_body_orbit_points
	var view := camera(state, size)
	var extent := _orbit_extent(state, view, state.centre(), id)
	if extent.depth <= extent.reach:
		return most
	var radius_px: float = view.focal * extent.reach / (extent.depth - extent.reach)
	# Orbit.line spaces its points up to three times the even step.
	var needed := int(ceilf(PI * sqrt(4.5 * radius_px / settings.orbit_sag_px)))
	needed += needed % 2
	return clampi(needed, int(settings.orbit_min_segments), most)


## Screen strips of one orbit line, cut at the near plane and around the view.
## local is the line relative to the central body (Orbit.line).
static func orbit_strips(state: RefCounted, size: Vector2, id: String,
		local: PackedFloat64Array) -> Array[PackedVector2Array]:
	var centre: PackedFloat64Array = state.centre()
	var parent: PackedFloat64Array = state.position(state.model.bodies[id].centre)
	return _strips(state, camera(state, size), local, PackedFloat64Array([
		parent[0] - centre[0], parent[1] - centre[1], parent[2] - centre[2]]))


## Screen strips of the track of each vessel in flight, split at the vessel:
## {"id", "travelled", "remaining"}.
static func tracks(state: RefCounted, size: Vector2) -> Array:
	var found: Array = []
	if not state.show_world or state.history.is_empty():
		return found
	var view := camera(state, size)
	var centre: PackedFloat64Array = state.centre()
	var offset := PackedFloat64Array([-centre[0], -centre[1], -centre[2]])
	var time := History.time_of(state, state.jd)
	for key in state.world.keys:
		if state.world.entries[key].kind != "vessel":
			continue
		var at := Traffic.situation(state.history, int(key.get_slice(":", 1)), time)
		if at.kind != "flying":
			continue
		var track := Traffic.track(state, at.flight, time)
		if track.is_empty():
			continue
		found.append({"id": key,
				"travelled": _strips(state, view, track.travelled, offset),
				"remaining": _strips(state, view, track.remaining, offset)})
	return found


## Screen strips of a line of points (flat x, y, z) once moved by an offset to be
## relative to the centre, cut at the near plane and around the view.
static func _strips(state: RefCounted, view: Dictionary, local: PackedFloat64Array,
		offset: PackedFloat64Array) -> Array[PackedVector2Array]:
	var size: Vector2 = view.size
	var area := Rect2(Vector2.ZERO, size).grow(state.settings.camera.screen_margin_px)
	var strips: Array[PackedVector2Array] = []
	var strip := PackedVector2Array()
	var previous := PackedFloat64Array()
	var previous_front := false
	var previous_inside := false
	var previous_side := 0
	var previous_screen := Vector2.ZERO
	var near: float = view.near
	for index in range(0, local.size(), 3):
		var current := view_coordinates(view, local[index] + offset[0],
				local[index + 1] + offset[1], local[index + 2] + offset[2])
		var front: bool = current[2] >= near
		var inside := false
		var screen := Vector2.ZERO
		var side := 0
		if front:
			var pixels := to_screen(view, current)
			screen = Vector2(pixels[0], pixels[1])
			side = _outside_sides(area, screen)
			inside = side == 0
		# Neither a segment wholly visible nor one wholly beyond a side needs clipping.
		if front and previous_front and side & previous_side != 0:
			_close(strips, strip)
			strip = PackedVector2Array()
		elif inside and previous_inside:
			if strip.is_empty() or not strip[strip.size() - 1].is_equal_approx(previous_screen):
				_close(strips, strip)
				strip = PackedVector2Array([previous_screen])
			strip.append(screen)
		elif not previous.is_empty():
			var segment := _screen_segment(view, area, previous, current)
			if segment.is_empty():
				_close(strips, strip)
				strip = PackedVector2Array()
			else:
				var from := Vector2(segment[0], segment[1])
				if strip.is_empty() or not strip[strip.size() - 1].is_equal_approx(from):
					_close(strips, strip)
					strip = PackedVector2Array([from])
				strip.append(Vector2(segment[2], segment[3]))
		previous = current
		previous_front = front
		previous_inside = inside
		previous_side = side
		previous_screen = screen
	_close(strips, strip)
	return strips


## One bit per side of the area the point lies beyond; zero inside.
static func _outside_sides(area: Rect2, point: Vector2) -> int:
	var end := area.end
	return (1 if point.x < area.position.x else 0) | (2 if point.x > end.x else 0) \
			| (4 if point.y < area.position.y else 0) | (8 if point.y > end.y else 0)


static func _close(strips: Array[PackedVector2Array], strip: PackedVector2Array) -> void:
	if strip.size() > 1:
		strips.append(strip)


## [x1, y1, x2, y2] of the visible part of a segment, or an empty array.
static func _screen_segment(view: Dictionary, area: Rect2,
		a: PackedFloat64Array, b: PackedFloat64Array) -> PackedFloat64Array:
	var near: float = view.near
	if a[2] < near and b[2] < near:
		return PackedFloat64Array()
	if a[2] < near:
		a = _at_depth(a, b, near)
	elif b[2] < near:
		b = _at_depth(b, a, near)
	var from := to_screen(view, a)
	var to := to_screen(view, b)
	# Liang-Barsky clipping against the area.
	var dx := to[0] - from[0]
	var dy := to[1] - from[1]
	var low := 0.0
	var high := 1.0
	var edges := [
		[-dx, from[0] - area.position.x], [dx, area.end.x - from[0]],
		[-dy, from[1] - area.position.y], [dy, area.end.y - from[1]],
	]
	for edge in edges:
		var direction: float = edge[0]
		var room: float = edge[1]
		if direction == 0.0:
			if room < 0.0:
				return PackedFloat64Array()
		elif direction < 0.0:
			low = maxf(low, room / direction)
		else:
			high = minf(high, room / direction)
	if low > high:
		return PackedFloat64Array()
	return PackedFloat64Array([
		from[0] + low * dx, from[1] + low * dy, from[0] + high * dx, from[1] + high * dy])


static func _at_depth(behind: PackedFloat64Array, front: PackedFloat64Array,
		depth: float) -> PackedFloat64Array:
	var t := (depth - behind[2]) / (front[2] - behind[2])
	return PackedFloat64Array([
		behind[0] + t * (front[0] - behind[0]), behind[1] + t * (front[1] - behind[1]), depth])
