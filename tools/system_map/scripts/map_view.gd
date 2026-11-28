extends RefCounted
## Perspective view of the 3D system, centred on the selected body: markers,
## picking and orbit lines. Positions stay in 64-bit floats, relative to the
## centred body, until they become screen coordinates. The vertical axis of the
## view is ecliptic north (+z). No display node here.

const Orbit := preload("res://scripts/orbit.gd")
const World := preload("res://scripts/world.gd")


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
	var centre := Orbit.position(state.model, state.selected_id, state.jd)
	var symbols: Array = []
	var discs: Array = []
	for type in state.settings.type_priority:
		if not state.shown_types[type]:
			continue
		for id in state.model.ids:
			if state.model.bodies[id].type != type:
				continue
			var at := Orbit.position(state.model, id, state.jd)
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
	for index in found.size():
		var marker: Dictionary = found[index]
		var type: String = marker.type
		var named: bool = state.asteroid_names if type == "asteroid" else state.major_names
		var covered: bool = not marker.true_size and _overlaps(found.slice(0, index), marker)
		marker.name_shown = marker.id == state.selected_id or (named and not covered)
	return World.markers(state, view, centre) + found


## Whether a disc lies between the camera and the centre of a marker.
static func _hidden(discs: Array, marker: Dictionary) -> bool:
	for disc in discs:
		var reach: float = disc.diameter / 2.0
		if marker.depth > disc.depth and disc.position.distance_to(marker.position) <= reach:
			return true
	return false


static func _overlaps(front_markers: Array, marker: Dictionary) -> bool:
	for front in front_markers:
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


## Bodies whose orbit is drawn.
static func orbit_ids(state: RefCounted) -> Array:
	return state.model.ids.filter(func(id: String) -> bool:
		var body: Dictionary = state.model.bodies[id]
		if not body.has("orbit") or not state.shown_types[body.type]:
			return false
		return body.type != "asteroid" or state.all_asteroid_orbits or id == state.selected_id)


## Number of segments of a body's orbit line.
static func segments(state: RefCounted, id: String) -> int:
	if state.model.bodies[id].type == "asteroid" and id != state.selected_id:
		return state.settings.asteroid_orbit_points
	return state.settings.orbit_points


## Screen strips of one orbit line, cut at the near plane and around the view.
## local is the line relative to the central body (Orbit.line).
static func orbit_strips(state: RefCounted, size: Vector2, id: String,
		local: PackedFloat64Array) -> Array[PackedVector2Array]:
	var view := camera(state, size)
	var centre := Orbit.position(state.model, state.selected_id, state.jd)
	var parent := Orbit.position(state.model, state.model.bodies[id].centre, state.jd)
	var offset := PackedFloat64Array([
		parent[0] - centre[0], parent[1] - centre[1], parent[2] - centre[2]])
	var area := Rect2(Vector2.ZERO, size).grow(state.settings.camera.screen_margin_px)
	var strips: Array[PackedVector2Array] = []
	var strip := PackedVector2Array()
	var previous := PackedFloat64Array()
	for index in range(0, local.size(), 3):
		var current := view_coordinates(view, local[index] + offset[0],
				local[index + 1] + offset[1], local[index + 2] + offset[2])
		if not previous.is_empty():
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
	_close(strips, strip)
	return strips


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
