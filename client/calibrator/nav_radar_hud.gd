extends Control
## Transparent diagnostic HUD. Its inputs are explicit snapshots of the existing replay.

const VisualAttitude := preload("res://calibrator/visual_attitude.gd")
const NAV := Color("#57efb5")
const RADAR := Color("#a0bdc9")
const DESTINATION := Color("#57efb5")
const MUTED := Color("#93aeb5")
const MIN_DIRECTION_M_S := 0.01

var snapshot: Dictionary = {}
var field_of_view_deg := 80.0


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	clip_contents = true


func present(data: Dictionary) -> void:
	snapshot = data
	queue_redraw()


static func limb_directions(center: Vector3, radius: float, count: int = 128) -> Array[Vector3]:
	var result: Array[Vector3] = []
	var distance := center.length()
	if radius <= 0.0 or distance <= radius or count < 3:
		return result
	var axis := center / distance
	var tangent := axis.cross(Vector3.UP)
	if tangent.length_squared() < 1.0e-8:
		tangent = axis.cross(Vector3.RIGHT)
	tangent = tangent.normalized()
	var other := axis.cross(tangent).normalized()
	var half_angle := asin(clampf(radius / distance, 0.0, 1.0))
	for i in count:
		var phase := TAU * float(i) / float(count)
		result.append(axis * cos(half_angle) + (tangent * cos(phase) + other * sin(phase)) * sin(half_angle))
	return result


func project(world_direction: Vector3, camera_basis: Basis) -> Vector2:
	if size.x <= 0.0 or size.y <= 0.0:
		return Vector2.INF
	var local := camera_basis.inverse() * world_direction.normalized()
	if local.z >= -0.001:
		return Vector2.INF
	var focal := size.x * 0.5 / tan(deg_to_rad(field_of_view_deg) * 0.5)
	return size * 0.5 + Vector2(local.x, -local.y) * focal / -local.z


func _visible(point: Vector2, margin: float = 0.0) -> bool:
	return point.is_finite() and point.x >= margin and point.x <= size.x - margin \
		and point.y >= margin and point.y <= size.y - margin


func _hud_scale() -> float:
	return clampf(minf(size.x / 930.0, size.y / 530.0), 0.9, 1.4)


func _draw() -> void:
	if snapshot.is_empty() or size.x < 260.0 or size.y < 180.0:
		return
	var camera_basis: Basis = snapshot.camera_basis
	var ship_basis: Basis = snapshot.get("vessel_basis", camera_basis)
	var up: Vector3 = snapshot.get("up", Vector3.ZERO)
	var ground_velocity: Variant = snapshot.get("ground_velocity")
	var ship_valid := bool(snapshot.get("ship_orientation_valid", false))
	var angles: Array = snapshot.get("ship_angles", [])
	var nose := -ship_basis.z.normalized()
	var center := size * 0.5
	if up.length_squared() > 0.5:
		var limb_y := _draw_limb(camera_basis)
		if ship_valid:
			_draw_pitch_ladder(camera_basis, nose, up, angles)
			_draw_roll_scale(angles, limb_y)
			_draw_heading_tape(angles)
	if ship_valid:
		_draw_reticle(project(nose, camera_basis))
	if ground_velocity is Vector3 and ground_velocity.length() >= MIN_DIRECTION_M_S:
		_draw_flight_marker(project(ground_velocity, camera_basis))
	_draw_contacts(camera_basis, center)
	_draw_readouts(ground_velocity, angles, ship_valid)


func _draw_limb(camera_basis: Basis) -> float:
	var bodies: Array = snapshot.get("bodies", [])
	var nearest := INF
	var selected: Dictionary = {}
	for body: Dictionary in bodies:
		var offset: Vector3 = body.get("offset", Vector3.ZERO)
		var radius := float(body.get("radius", 0.0))
		if radius > 0.0 and offset.length() > radius and offset.length() - radius < nearest:
			nearest = offset.length() - radius
			selected = body
	if selected.is_empty():
		return INF
	var directions := limb_directions(selected.offset, float(selected.radius))
	if directions.is_empty():
		return INF
	var segments: Array[Dictionary] = []
	var previous := project(directions[directions.size() - 1], camera_basis)
	for direction: Vector3 in directions:
		var point := project(direction, camera_basis)
		if _visible(point, 5.0) and _visible(previous, 5.0):
			var midpoint := (point + previous) * 0.5
			var score := midpoint.distance_to(size * 0.5)
			segments.append({"a": previous, "b": point, "score": score})
		previous = point
	if segments.is_empty():
		return INF
	segments.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.score < b.score)
	var closest: Dictionary = segments[0]
	var limb_point: Vector2 = (closest.a + closest.b) * 0.5
	var tangent: Vector2 = (closest.b - closest.a).normalized()
	if tangent.length_squared() < 0.5:
		return INF
	var scale := _hud_scale()
	var span := minf(size.x * 0.16, 125.0 * scale)
	for sign_value: float in [-1.0, 1.0]:
		var from_point: Vector2 = limb_point + tangent * (32.0 * scale * sign_value)
		var to_point: Vector2 = limb_point + tangent * (span * sign_value)
		draw_line(from_point, to_point, NAV, 2.0, true)
	return limb_point.y


func _draw_reticle(point: Vector2) -> void:
	var scale := _hud_scale()
	if not _visible(point, 32.0 * scale):
		return
	for side in [-1.0, 1.0]:
		var inner := point + Vector2(15.0 * scale * side, 0.0)
		var elbow := point + Vector2(31.0 * scale * side, 0.0)
		var outer := point + Vector2(57.0 * scale * side, 0.0)
		draw_line(inner, elbow, NAV, 2.0, true)
		draw_line(elbow, elbow + Vector2(0, 7 * scale), NAV, 2.0, true)
		draw_line(elbow + Vector2(0, 7 * scale), outer + Vector2(0, 7 * scale), NAV, 2.0, true)


func _draw_flight_marker(point: Vector2) -> void:
	var scale := _hud_scale()
	if not _visible(point, 20.0 * scale):
		return
	draw_arc(point, 10.0 * scale, 0.0, TAU, 30, NAV, 2.0, true)
	draw_line(point + Vector2(-27, 0) * scale, point + Vector2(-10, 0) * scale, NAV, 2.0, true)
	draw_line(point + Vector2(10, 0) * scale, point + Vector2(27, 0) * scale, NAV, 2.0, true)
	draw_line(point + Vector2(0, -22) * scale, point + Vector2(0, -10) * scale, NAV, 2.0, true)


func _draw_pitch_ladder(camera_basis: Basis, nose: Vector3, up: Vector3, angles: Array) -> void:
	if angles.is_empty():
		return
	var horizontal := nose - up * nose.dot(up)
	if horizontal.length_squared() < 1.0e-8:
		return
	horizontal = horizontal.normalized()
	var current := float(angles[0])
	var candidates: Array[int] = []
	for unit in range(ceili((current - 12.0) / 5.0), floori((current + 12.0) / 5.0) + 1):
		var pitch := unit * 5
		if pitch == 0 or abs(pitch) > 85 or absf(float(pitch) - current) < 2.5:
			continue
		candidates.append(pitch)
	candidates.sort_custom(func(a: int, b: int) -> bool:
		if absf(float(a) - current) == absf(float(b) - current):
			return a > b
		return absf(float(a) - current) < absf(float(b) - current))
	for i in mini(3, candidates.size()):
		var pitch := candidates[i]
		var radians := deg_to_rad(float(pitch))
		var direction := horizontal * cos(radians) + up * sin(radians)
		var point := project(direction, camera_basis)
		if not _visible(point, 42.0) or _important_contact_near(point, camera_basis):
			continue
		var side_world := horizontal.cross(up).normalized()
		var right_point := project(direction + side_world * 0.04, camera_basis)
		var left_point := project(direction - side_world * 0.04, camera_basis)
		var tangent := (right_point - left_point).normalized()
		if tangent.length_squared() < 0.5:
			tangent = Vector2.RIGHT
		var scale := _hud_scale()
		var inner := 30.0 * scale
		var outer := (63.0 if pitch % 10 == 0 else 50.0) * scale
		for side: float in [-1.0, 1.0]:
			if pitch > 0:
				draw_line(point + tangent * side * inner, point + tangent * side * outer, NAV, 1.7, true)
			else:
				for segment in 3:
					var start := inner + segment * (outer - inner) / 3.0
					draw_line(point + tangent * side * start,
						point + tangent * side * (start + (outer - inner) / 5.0), NAV, 1.7, true)
			if pitch > 0 or side < 0.0:
				var label := ("+" if pitch > 0 else "") + str(pitch)
				var text_at := point + tangent * side * (outer + 11.0 * scale) + Vector2(-11, 5) * scale
				_text(text_at, label, NAV, 13)


func _draw_roll_scale(angles: Array, limb_y: float) -> void:
	if angles.size() < 2 or angles[1] == null:
		return
	var radius := minf(size.x * 0.12, size.y * 0.18)
	var center := Vector2(size.x * 0.5, size.y * 0.31)
	if limb_y < size.y * 0.10:
		radius = minf(radius, size.y * 0.13)
		center.y = size.y * 0.25
	elif limb_y < size.y * 0.32:
		radius = minf(radius, maxf(30.0, (limb_y - 24.0) * 1.5))
		center.y = radius + 12.0
	var curve := PackedVector2Array()
	for degree in range(-55, 56, 3):
		var radians := deg_to_rad(float(degree))
		curve.append(center + Vector2(sin(radians), -cos(radians)) * radius)
	draw_polyline(curve, NAV, 1.5, true)
	for degree in range(-60, 61, 10):
		var radians := deg_to_rad(float(degree))
		var radial := Vector2(sin(radians), -cos(radians))
		var end := center + radial * radius
		draw_line(center + radial * (radius - (11.0 if degree % 30 == 0 else 6.0)), end, NAV, 1.3, true)
	var radians := deg_to_rad(clampf(float(angles[1]), -55.0, 55.0))
	var radial := Vector2(sin(radians), -cos(radians))
	var index := center + radial * (radius - 2.0)
	draw_colored_polygon(PackedVector2Array([index, index + radial * 12.0 + radial.orthogonal() * 7.0,
		index + radial * 12.0 - radial.orthogonal() * 7.0]), NAV)


func _draw_heading_tape(angles: Array) -> void:
	if angles.size() < 3 or angles[2] == null:
		return
	var heading := float(angles[2])
	var y := size.y * 0.855
	var width := minf(size.x * 0.29, 255.0)
	draw_line(Vector2(size.x * 0.5 - width * 0.5, y), Vector2(size.x * 0.5 + width * 0.5, y), NAV, 1.4, true)
	for offset in range(-20, 26, 5):
		var absolute := floori(heading / 5.0) * 5 + offset
		var dx := (float(absolute) - heading) * width / 35.0
		var x := size.x * 0.5 + dx
		if x < size.x * 0.5 - width * 0.5 or x > size.x * 0.5 + width * 0.5:
			continue
		draw_line(Vector2(x, y), Vector2(x, y - (12.0 if absolute % 15 == 0 else 7.0)), NAV, 1.3, true)
		if absolute % 15 == 0:
			_text_center(x, y + 20.0, "%03d" % posmod(absolute, 360), NAV, 14)
	var tip := Vector2(size.x * 0.5, y - 3.0)
	draw_colored_polygon(PackedVector2Array([tip, tip + Vector2(-7, 11), tip + Vector2(7, 11)]), NAV)
	_text_center(size.x * 0.5, y + 36.0, "%03d" % posmod(int(roundf(heading)), 360), NAV, 22)


func _draw_contacts(camera_basis: Basis, center: Vector2) -> void:
	for body: Dictionary in snapshot.get("bodies", []):
		var offset: Vector3 = body.get("offset", Vector3.ZERO)
		var radius := float(body.get("radius", 0.0))
		if radius <= 0.0 or offset.length() <= radius:
			continue
		var point := project(offset, camera_basis)
		var angular := asin(clampf(radius / offset.length(), 0.0, 1.0))
		var apparent := size.x * 0.5 * tan(angular) / tan(deg_to_rad(field_of_view_deg) * 0.5)
		if not _visible(point, 0.0) or apparent > size.y * 0.34:
			continue
		if apparent < 20.0:
			draw_arc(point, clampf(apparent, 9.0, 17.0), 0.0, TAU, 30, RADAR, 1.5, true)
			if point.distance_to(center) > 72.0:
				_draw_brackets(point, 24.0 * _hud_scale(), RADAR)
			continue
		var alpha := clampf((size.y * 0.34 - apparent) / (size.y * 0.12), 0.0, 1.0)
		var half := clampf(apparent, 17.0, minf(size.x, size.y) * 0.28)
		var length := clampf(half * 0.24, 8.0, 23.0)
		for sx in [-1.0, 1.0]:
			for sy in [-1.0, 1.0]:
				var corner := point + Vector2(sx * half, sy * half)
				if corner.distance_to(center) < 72.0:
					continue
				draw_line(corner, corner - Vector2(sx * length, 0.0), Color(RADAR, alpha), 1.5, true)
				draw_line(corner, corner - Vector2(0.0, sy * length), Color(RADAR, alpha), 1.5, true)
	for contact: Dictionary in snapshot.get("contacts", []):
		var direction: Vector3 = contact.get("direction", Vector3.ZERO)
		if direction.length_squared() < 1.0e-12:
			continue
		var point := project(direction, camera_basis)
		var destination := bool(contact.get("destination", false))
		if not _visible(point, 27.0):
			if destination:
				_draw_offscreen(direction, camera_basis)
			continue
		if point.distance_to(center) < 32.0 and not destination:
			continue
		var color := DESTINATION if destination else RADAR
		var marker := point
		if destination and point.distance_to(center) < minf(size.x, size.y) * 0.15:
			marker = Vector2(minf(point.x + size.x * 0.24, size.x - 75.0 * _hud_scale()),
				minf(point.y + size.y * 0.16, size.y - 100.0 * _hud_scale()))
			var leader := (marker - point).normalized()
			draw_line(point + leader * 25.0 * _hud_scale(), marker - leader * 28.0 * _hud_scale(),
				Color(color, 0.55), 1.1, true)
		_draw_contact_symbol(marker, str(contact.get("kind", "")), color)
		if destination or bool(contact.get("selected", false)):
			var name := str(contact.get("name", ""))
			if name.begins_with("Colonie de "):
				name = "BASE " + name.trim_prefix("Colonie de ").to_upper()
			elif name.begins_with("Base de "):
				name = "BASE " + name.trim_prefix("Base de ").to_upper()
			var label_center := marker.x
			_text_center(label_center, marker.y + 43.0 * _hud_scale(), name, color, 14)
			if contact.has("distance_m"):
				_text_center(label_center, marker.y + 62.0 * _hud_scale(), _distance_text(contact.distance_m), color, 13)


func _important_contact_near(point: Vector2, camera_basis: Basis) -> bool:
	for contact: Dictionary in snapshot.get("contacts", []):
		if not bool(contact.get("destination", false)) and not bool(contact.get("selected", false)):
			continue
		var direction: Vector3 = contact.get("direction", Vector3.ZERO)
		if direction.length_squared() < 1.0e-12:
			continue
		var contact_point := project(direction, camera_basis)
		if _visible(contact_point) and contact_point.distance_to(point) < 58.0:
			return true
	return false


func _draw_contact_symbol(point: Vector2, kind: String, color: Color) -> void:
	var scale := _hud_scale()
	match kind:
		"base":
			draw_polyline(PackedVector2Array([point + Vector2(-9, 8) * scale, point + Vector2(0, -8) * scale, point + Vector2(9, 8) * scale]), color, 1.5, true)
			draw_line(point + Vector2(-12, 9) * scale, point + Vector2(12, 9) * scale, color, 1.5, true)
		"station":
			draw_rect(Rect2(point - Vector2(8, 8) * scale, Vector2(16, 16) * scale), color, false, 1.5)
			draw_line(point + Vector2(-17, 0) * scale, point + Vector2(-8, 0) * scale, color, 1.5)
			draw_line(point + Vector2(8, 0) * scale, point + Vector2(17, 0) * scale, color, 1.5)
		"vessel":
			draw_polyline(PackedVector2Array([point + Vector2(0, -10) * scale, point + Vector2(10, 0) * scale, point + Vector2(0, 10) * scale, point + Vector2(-10, 0) * scale, point + Vector2(0, -10) * scale]), color, 1.5, true)


func _draw_brackets(point: Vector2, half: float, color: Color) -> void:
	var tick := 7.0 * _hud_scale()
	for sx in [-1.0, 1.0]:
		for sy in [-1.0, 1.0]:
			var corner := point + Vector2(sx * half, sy * half)
			draw_line(corner, corner - Vector2(sx * tick, 0), color, 1.5)
			draw_line(corner, corner - Vector2(0, sy * tick), color, 1.5)


func _draw_offscreen(direction: Vector3, camera_basis: Basis) -> void:
	var local := camera_basis.inverse() * direction.normalized()
	var toward := Vector2(local.x, -local.y)
	if local.z > -0.001:
		toward = -toward
	if toward.length_squared() < 1.0e-8:
		return
	var edge := size * 0.5 + toward.normalized() * minf(size.x, size.y) * 0.42
	edge = edge.clamp(Vector2(28, 35), size - Vector2(28, 45))
	var axis := toward.normalized()
	var perpendicular := axis.orthogonal()
	for offset: float in [0.0, 7.0]:
		var tip: Vector2 = edge - axis * offset
		draw_line(tip - axis * 10.0 + perpendicular * 7.0, tip, DESTINATION, 2.0, true)
		draw_line(tip - axis * 10.0 - perpendicular * 7.0, tip, DESTINATION, 2.0, true)


func _draw_readouts(ground_velocity: Variant, angles: Array, ship_valid: bool) -> void:
	var left_x := size.x * 0.25
	var right_x := size.x * 0.78
	var y := size.y * 0.49
	var speed_text := "—"
	if ground_velocity is Vector3:
		speed_text = "%.2f" % ground_velocity.length() if ground_velocity.length() < 1.0 else "%.1f" % ground_velocity.length()
	_text_center(left_x, y, speed_text, NAV, 32)
	_text_center(left_x, y + 23.0, "m/s", NAV, 15)
	var altitude: Variant = snapshot.get("altitude_m")
	var vertical: Variant = snapshot.get("vertical_speed_m_s")
	var altitude_text := _distance_text(altitude)
	var parts := altitude_text.split(" ")
	_text_center(right_x, y, parts[0], NAV, 32)
	_text_center(right_x, y + 23.0, parts[1] if parts.size() > 1 else "", NAV, 15)
	var vertical_text := "—"
	if vertical != null:
		vertical_text = ("↑ " if float(vertical) >= 0.0 else "↓ ") + "%.1f m/s" % absf(float(vertical))
	_text_center(right_x, y + 47.0, vertical_text, NAV, 16)
	if not ship_valid:
		_text(Vector2(14, size.y - 18), "AXE —", MUTED, 12)
	if angles.size() >= 3 and angles[2] == null:
		_text_center(size.x * 0.5, size.y - 14.0, "CAP —", MUTED, 14)


func _distance_text(value: Variant) -> String:
	if value == null:
		return "—"
	var metres := float(value)
	return "%.1f km" % (metres / 1000.0) if absf(metres) >= 10000.0 else "%.0f m" % metres


func _text(at: Vector2, message: String, color: Color, font_size: int) -> void:
	draw_string(ThemeDB.fallback_font, at, message, HORIZONTAL_ALIGNMENT_LEFT, -1, roundi(font_size * _hud_scale()), color)


func _text_center(x: float, y: float, message: String, color: Color, font_size: int) -> void:
	var width := ThemeDB.fallback_font.get_string_size(message, HORIZONTAL_ALIGNMENT_LEFT, -1, roundi(font_size * _hud_scale())).x
	_text(Vector2(x - width * 0.5, y), message, color, font_size)
