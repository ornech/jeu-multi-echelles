extends Control

const GroundBase := preload("res://pilot/ground_base.gd")
const SITE_M := GroundBase.SITE_M
const QUAY_RADIUS_M := GroundBase.PAD_RING_RADIUS_M
var state: RefCounted
var zoom := 1.0
var pan := Vector2.ZERO
var _panning := false
var _last_mouse := Vector2.ZERO
var _base_scale := 0.0
var _focus_pending := ""
var _map_revision := -1
var _local_route_key := ""
var _catalogue_radii := {}
var _catalogue_rotation := {}
var selected_site_kind := "departure"


func _ready() -> void:
	clip_contents = true
	mouse_filter = Control.MOUSE_FILTER_STOP
	focus_mode = Control.FOCUS_ALL
	var catalogue: Variant = JSON.parse_string(FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://../data/catalogue/corps.json")))
	if catalogue is Array:
		for body: Dictionary in catalogue:
			_catalogue_radii[str(body.designation)] = float(body.get("rayon_moyen", 0))
			_catalogue_rotation[str(body.designation)] = deg_to_rad(float(body.get("rotation_par_jour", 0)) / 1.0e9) / 86400000.0


func _process(_delta: float) -> void:
	queue_redraw()


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var button := event as InputEventMouseButton
		if button.button_index == MOUSE_BUTTON_WHEEL_UP and button.pressed:
			_zoom_at(button.position, 1.2)
			accept_event()
		elif button.button_index == MOUSE_BUTTON_WHEEL_DOWN and button.pressed:
			_zoom_at(button.position, 1.0 / 1.2)
			accept_event()
		elif button.button_index == MOUSE_BUTTON_MIDDLE:
			grab_focus()
			_panning = button.pressed
			_last_mouse = button.position
			accept_event()
	elif event is InputEventMouseMotion and _panning:
		var motion := event as InputEventMouseMotion
		pan += motion.position - _last_mouse
		_last_mouse = motion.position
		accept_event()
	elif event is InputEventKey and event.pressed and event.keycode == KEY_R:
		reset_view()
		accept_event()


func reset_view() -> void:
	zoom = 1.0
	pan = Vector2.ZERO
	_focus_pending = ""


func focus_site(which: String) -> void:
	selected_site_kind = which
	_focus_pending = which
	queue_redraw()


func _zoom_at(point: Vector2, factor: float) -> void:
	var next := clampf(zoom * factor, 0.05, 100000.0)
	pan = point - size / 2.0 - (point - size / 2.0 - pan) * (next / zoom)
	zoom = next


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("071019"))
	if state == null:
		return
	if state.view_mode == "site":
		_draw_ground_plan()
		return
	if state.view_mode == "exterior" and not _current_sample().is_empty():
		_draw_exterior_scene()
		return
	if state.view_mode in ["global", "comparison"] and not state.current_local_3d().is_empty():
		_draw_local_3d_map()
		return
	var all_points: Array[Vector2] = []
	var displayed: Array = [] if state.capture_active else state.trajectories
	for trajectory: Dictionary in displayed:
		for sample: Dictionary in trajectory.get("diagnostic", {}).get("samples", []):
			all_points.append(Vector2(float(sample.position_x_m), float(sample.position_y_m)))
	if all_points.is_empty():
		for sample: Dictionary in state.imported_capture.get("samples", []):
			if sample.get("projection_x_m") != null and sample.get("projection_y_m") != null:
				all_points.append(Vector2(float(sample.projection_x_m), float(sample.projection_y_m)))
	if all_points.is_empty():
		_draw_center_text("Aucun recalcul")
		return
	if _map_revision != state.data_revision:
		_map_revision = state.data_revision
		zoom = 1.0
		pan = Vector2.ZERO
	var bounds := _bounds(all_points)
	var body_radius: float = _body_radius()
	if body_radius > 0.0:
		bounds = bounds.expand(Vector2(-body_radius, -body_radius)).expand(Vector2(body_radius, body_radius))
	var origin: Vector2 = Vector2(bounds.position.x + bounds.size.x / 2.0, bounds.position.y + bounds.size.y / 2.0)
	_base_scale = minf(size.x / maxf(bounds.size.x, 1.0), size.y / maxf(bounds.size.y, 1.0)) * 0.82
	var sites := site_markers()
	if not _focus_pending.is_empty():
		for site in sites:
			if site.kind == _focus_pending:
				zoom = clampf(minf(size.x, size.y) * 0.52 / SITE_M / _base_scale, 0.05, 100000.0)
				pan = -Vector2(site.position.x - origin.x, origin.y - site.position.y) * _base_scale * zoom
				break
		_focus_pending = ""
	var scale: float = _base_scale * zoom
	var center: Vector2 = size / 2.0 + pan
	if body_radius > 0.0:
		var visual_radius: float = body_radius * scale
		var body_center := _map_point(Vector2.ZERO, origin, center, scale)
		_draw_body_disk(body_center, visual_radius)
	for index in displayed.size():
		var color: Color = [Color("65d6c6"), Color("f3b45b"), Color("d9789a"), Color("8aa8ff")][index % 4]
		var points: PackedVector2Array = []
		for sample: Dictionary in state.trajectories[index].get("diagnostic", {}).get("samples", []):
			points.append(_map_point(Vector2(float(sample.position_x_m), float(sample.position_y_m)), origin, center, scale))
		if points.size() > 1:
			draw_polyline(points, color, 2.0)
		if not points.is_empty():
			if QUAY_RADIUS_M * scale < 2.0:
				draw_circle(points[0], 4.0, color)
				draw_circle(points[-1], 4.0, color)
			var cursor := mini(state.current_sample, points.size() - 1)
			draw_circle(points[cursor], 2.0 if QUAY_RADIUS_M * scale >= 3.0 else 6.0, Color.WHITE)
			_draw_vector(points[cursor], _velocity_vector(state.trajectories[index], cursor), color)
			if index == 0 and not (QUAY_RADIUS_M * scale >= 3.0 and cursor in [0, points.size() - 1]):
				_draw_ship(points[cursor], _velocity_vector(state.trajectories[index], cursor), 12.0)
	if state.has_reference() and not state.capture_active:
		var reference_points: PackedVector2Array = []
		for sample: Dictionary in state.reference_trajectory().get("diagnostic", {}).get("samples", []):
			reference_points.append(_map_point(Vector2(float(sample.position_x_m), float(sample.position_y_m)), origin, center, scale))
		if reference_points.size() > 1:
			draw_polyline(reference_points, Color("d6dbe0"), 1.0)
	var capture_points: PackedVector2Array = []
	var capture_samples: Array = state.imported_capture.get("samples", []) if state.capture_active else []
	var capture_indices: Array[int] = []
	for sample_index in capture_samples.size():
		var sample: Dictionary = capture_samples[sample_index]
		if sample.get("projection_x_m") != null and sample.get("projection_y_m") != null:
			var captured := Vector2(float(sample.projection_x_m), float(sample.projection_y_m))
			capture_points.append(_map_point(captured, origin, center, scale))
			capture_indices.append(sample_index)
	if capture_points.size() > 1:
		draw_polyline(capture_points, Color("aab2bd"), 1.0)
	if not capture_points.is_empty():
		var point_index := capture_indices.bsearch(state.current_sample)
		point_index = mini(point_index, capture_indices.size() - 1)
		var captured: Dictionary = capture_samples[capture_indices[point_index]]
		_draw_captured_orientation(capture_points[point_index], captured, "visual_vessel_quaternion_xyzw", Color("f6dc75"))
		_draw_captured_orientation(capture_points[point_index], captured, "visual_camera_quaternion_xyzw", Color("9ab8ff"))
	if state.view_mode == "cockpit":
		_draw_cockpit_overlay(center)
	elif state.view_mode == "exterior":
		draw_string(ThemeDB.fallback_font, Vector2(12, size.y - 16), "VUE EXTÉRIEURE — vaisseau centré", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("c4d2dd"))
	elif state.view_mode == "approach":
		draw_string(ThemeDB.fallback_font, Vector2(12, size.y - 16), "VUE RAPPROCHÉE — décollage / amarrage", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("c4d2dd"))
	for site in sites:
		_draw_site_section(site, origin, center, scale)
	_draw_legend()
	_draw_scale(scale)
	draw_string(ThemeDB.fallback_font, Vector2(12, size.y - 34), "MOLETTE : zoom   •   BOUTON CENTRAL : déplacer   •   R : réinitialiser", HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color("9db0bd"))
	draw_string(ThemeDB.fallback_font, Vector2(size.x - 100, size.y - 34), "ZOOM %d%%" % int(zoom * 100.0), HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color("65d6c6"))


## Orthographic projection of actual body-fixed XYZ. The historical XY route stays
## on its equatorial plane, exposing the latitude mismatch without moving the globe.
func _draw_local_3d_map() -> void:
	var local: Dictionary = state.current_local_3d()
	var radius := float(local.body_radius_m)
	if radius <= 0.0:
		return
	var key := "%s|%s|%d" % [state.route_from, state.route_to, int(radius)]
	if key != _local_route_key:
		_local_route_key = key
		zoom = 1.0
		pan = Vector2.ZERO
	_base_scale = minf(size.x, size.y) * 0.76 / (2.0 * radius)
	var scale := _base_scale * zoom
	var center := size / 2.0 + pan
	var from_lat := deg_to_rad(float(local.departure_latitude_ndeg) / 1.0e9)
	var from_lon := deg_to_rad(float(local.departure_longitude_ndeg) / 1.0e9)
	var to_lat := deg_to_rad(float(local.arrival_latitude_ndeg) / 1.0e9)
	var to_lon := deg_to_rad(float(local.arrival_longitude_ndeg) / 1.0e9)
	var first := Vector3(cos(from_lat) * cos(from_lon), cos(from_lat) * sin(from_lon), sin(from_lat))
	var last := Vector3(cos(to_lat) * cos(to_lon), cos(to_lat) * sin(to_lon), sin(to_lat))
	var normal := first.cross(last).normalized()
	var sight := (first + last + normal * 0.6).normalized()
	var vertical := Vector3.UP if absf(sight.dot(Vector3.UP)) < 0.95 else Vector3.RIGHT
	var right := vertical.cross(sight).normalized()
	var screen_up := sight.cross(right).normalized()
	_draw_body_disk(center, radius * scale)
	var at_ms: float = state.elapsed_ms(_current_sample())
	for index in state.trajectories.size():
		var trajectory: Dictionary = state.trajectories[index]
		var route_3d: Dictionary = trajectory.get("local_3d", {})
		var path := PackedVector2Array()
		var samples: Array = route_3d.get("samples", []) if not route_3d.is_empty() else trajectory.get("diagnostic", {}).get("samples", [])
		var body: Dictionary = trajectory.get("diagnostic", {}).get("body", {})
		for sample: Dictionary in samples:
			var point := Vector3.ZERO
			if not route_3d.is_empty():
				var xyz: Array = sample.position_body_fixed_xyz_m
				point = Vector3(float(xyz[0]), float(xyz[1]), float(xyz[2]))
			else:
				var spin := deg_to_rad((float(local.rotation_initial_ndeg) + float(local.rotation_ndeg_per_day) * (float(state.replay_context.departure_ms) + float(sample.elapsed_ms)) / 86400000.0) / 1.0e9)
				var xy := (Vector2(float(sample.position_x_m) - float(body.get("center_x_m", 0)), float(sample.position_y_m) - float(body.get("center_y_m", 0)))).rotated(-spin)
				point = Vector3(xy.x, xy.y, 0.0)
			path.append(center + Vector2(point.dot(right), -point.dot(screen_up)) * scale)
		var source := str(route_3d.get("source", ""))
		var color := Color("f3b45b") if route_3d.is_empty() else Color("65d6c6") if source != "kernel_native_xyz_spline" else Color("9bc9ff") if float(route_3d.get("waypoint_offset_deg", 0.0)) == 0.0 else Color("e6a1e8")
		if path.size() > 1:
			draw_polyline(path, color, 2.5, true)
			var closest := 0
			while closest + 1 < samples.size() and float(samples[closest + 1].elapsed_ms) <= at_ms:
				closest += 1
			draw_circle(path[closest], 6.0 if index == state.selected_trajectory else 4.0, Color.WHITE if index == state.selected_trajectory else color)
			draw_circle(path[0], 4.0, color)
			draw_circle(path[-1], 4.0, color)
		var caption := "%s  %s" % ["XY HISTORIQUE" if route_3d.is_empty() else "XYZ NATIF" if source == "kernel_native_xyz_spline" else "GRAND CERCLE (XY projeté)", trajectory.get("profile_id", "")]
		draw_string(ThemeDB.fallback_font, Vector2(18, 30 + index * 23), caption, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, color)
	_draw_cross_track_inset()
	draw_string(ThemeDB.fallback_font, Vector2(18, size.y - 12), "PROJECTION ORTHOGRAPHIQUE XYZ • corps fixe • molette zoom / bouton central déplace", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("c4d2dd"))


func _draw_cross_track_inset() -> void:
	if size.x < 560.0 or size.y < 300.0:
		return
	var inset_width := minf(370.0, size.x * 0.43)
	var rect := Rect2(Vector2(size.x - inset_width - 12.0, size.y - 148.0), Vector2(inset_width, 112.0))
	draw_rect(rect, Color("071019", 0.92))
	draw_rect(rect, Color("31495b"), false, 1.0)
	var mid_y := rect.position.y + 62.0
	draw_line(Vector2(rect.position.x + 14.0, mid_y), Vector2(rect.end.x - 14.0, mid_y), Color("5d788a"), 1.0)
	draw_string(ThemeDB.fallback_font, rect.position + Vector2(12.0, 20.0), "ÉCART PHYSIQUE AU PLAN INITIAL (km)", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("c4d2dd"))
	var maximum := 1.0
	for trajectory: Dictionary in state.trajectories:
		var local: Dictionary = trajectory.get("local_3d", {})
		maximum = maxf(maximum, float(local.get("maximum_cross_track_m", 0.0)) / 1000.0)
	for trajectory: Dictionary in state.trajectories:
		var local: Dictionary = trajectory.get("local_3d", {})
		if local.is_empty():
			continue
		var samples: Array = local.get("samples", [])
		if samples.size() < 2:
			continue
		var start: Array = samples[0].get("position_body_fixed_xyz_m", [])
		var finish: Array = samples[-1].get("position_body_fixed_xyz_m", [])
		if start.size() != 3 or finish.size() != 3:
			continue
		var first := Vector3(float(start[0]), float(start[1]), float(start[2]))
		var last := Vector3(float(finish[0]), float(finish[1]), float(finish[2]))
		var normal := first.cross(last).normalized()
		if normal.length_squared() < 0.5:
			continue
		var path := PackedVector2Array()
		for i in samples.size():
			var coords: Array = samples[i].get("position_body_fixed_xyz_m", [])
			if coords.size() != 3:
				continue
			var point := Vector3(float(coords[0]), float(coords[1]), float(coords[2]))
			var cross_track_km := point.dot(normal) / 1000.0
			path.append(Vector2(lerpf(rect.position.x + 14.0, rect.end.x - 14.0, float(i) / float(samples.size() - 1)), mid_y - cross_track_km / maximum * 36.0))
		var native := str(local.get("source", "")) == "kernel_native_xyz_spline"
		var color := Color("9bc9ff") if native and float(local.get("waypoint_offset_deg", 0.0)) == 0.0 else Color("e6a1e8") if native else Color("65d6c6")
		draw_polyline(path, color, 2.0, true)
	draw_string(ThemeDB.fallback_font, Vector2(rect.position.x + 12.0, rect.end.y - 8.0), "± %.0f km   bleu direct · violet passage" % maximum, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("c4d2dd"))


## Dock positions from the actual endpoints, only when on the diagnostic body's surface.
func site_markers() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	if state == null:
		return result
	if state.capture_active:
		var metadata: Dictionary = state.imported_capture.get("metadata", {})
		var flight: Dictionary = metadata.get("flight_at_departure", {})
		var frame := str(metadata.get("flight_frame", ""))
		var radius := _capture_radius()
		if radius <= 0.0:
			return result
		for kind: String in ["departure", "arrival"]:
			var departure := kind == "departure"
			if str(flight.get("from_body" if departure else "to_body", "")) != frame:
				continue
			var x: Variant = flight.get(kind + "_x_m")
			var y: Variant = flight.get(kind + "_y_m")
			if x == null or y == null:
				continue
			var at := Vector2(float(x), float(y))
			if absf(at.length() - radius) <= 5.0:
				result.append({"kind": kind, "position": at, "radial": at.normalized(),
					"name": str(flight.get("from" if departure else "to", "")), "body": frame,
					"center": Vector2.ZERO, "epoch_ms": float(flight.get(kind + "_ms", 0))})
		return result
	for trajectory: Dictionary in state.trajectories:
		var diagnostic: Dictionary = trajectory.get("diagnostic", {})
		var body: Variant = diagnostic.get("body")
		var samples: Array = diagnostic.get("samples", [])
		if not body is Dictionary or samples.is_empty():
			continue
		var center := Vector2(float(body.center_x_m), float(body.center_y_m))
		for endpoint in [0, samples.size() - 1]:
			var sample: Dictionary = samples[endpoint]
			var at := Vector2(float(sample.position_x_m), float(sample.position_y_m))
			if absf((at - center).length() - float(body.radius_m)) > 5.0:
				continue
			var departure: bool = endpoint == 0
			var kind := "departure" if departure else "arrival"
			var duplicate := false
			for previous: Dictionary in result:
				if previous.kind == kind and (previous.position as Vector2).distance_to(at) <= 1.0:
					duplicate = true
					break
			if not duplicate:
				result.append({"kind": kind, "position": at, "radial": (at - center).normalized(),
					"name": state.route_from if departure else state.route_to, "profile": str(trajectory.get("profile_id", "")),
					"body": str(body.designation), "center": center,
					"epoch_ms": float(diagnostic.get("departure_ms", 0)) + float(sample.elapsed_ms)})
	return result


func _draw_site_section(site: Dictionary, origin: Vector2, center: Vector2, scale: float) -> void:
	var at := _map_point(site.position, origin, center, scale)
	var radial := Vector2(site.radial.x, -site.radial.y)
	var tangent := radial.orthogonal()
	var color := Color("78dcd0") if site.kind == "departure" else Color("f3b45b")
	# In the flight's vertical section, both ground-plane footprints are edge-on.
	var half := SITE_M * scale * 0.5
	draw_line(at - tangent * half, at + tangent * half, color, 1.5, true)
	draw_line(at - tangent * QUAY_RADIUS_M * scale, at + tangent * QUAY_RADIUS_M * scale, Color.WHITE, 2.0, true)
	if half > 8.0:
		draw_string(ThemeDB.fallback_font, at + Vector2(8, -8), str(site.name) + " • emprise au sol", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, color)
	if QUAY_RADIUS_M * scale > 3.0:
		draw_string(ThemeDB.fallback_font, at + Vector2(QUAY_RADIUS_M * scale + 7, 4), "Quai Ø 86,6 m " + str(site.get("profile", "")), HORIZONTAL_ALIGNMENT_LEFT, -1, 11, color)


func _draw_ground_plan() -> void:
	var sites := site_markers()
	var site := {}
	for candidate in sites:
		if candidate.kind == selected_site_kind:
			site = candidate
			break
	if site.is_empty():
		_draw_center_text("Emprise de base indisponible")
		return
	if not _focus_pending.is_empty() or _map_revision != state.data_revision:
		_map_revision = state.data_revision
		zoom = 1.0
		pan = Vector2.ZERO
		_focus_pending = ""
	_base_scale = minf(size.x, size.y) * 0.72 / SITE_M
	var scale := _base_scale * zoom
	var quay := size / 2.0 + pan - Vector2(0, GroundBase.SITE_AT.z * scale)
	var site_center := quay + Vector2(0, GroundBase.SITE_AT.z * scale)
	var footprint := Rect2(site_center - Vector2.ONE * SITE_M * scale * 0.5, Vector2.ONE * SITE_M * scale)
	var color := Color("78dcd0") if site.kind == "departure" else Color("f3b45b")
	draw_rect(footprint, Color("253c3c"))
	draw_rect(footprint, color, false, 1.5)
	draw_circle(quay, QUAY_RADIUS_M * scale, Color("52686e"))
	draw_arc(quay, QUAY_RADIUS_M * scale, 0.0, TAU, 64, Color.WHITE, 1.5, true)
	# The kernel supplies a flight plane, so the perpendicular ground coordinate is zero.
	var sample := _current_sample()
	var along := _ground_plan_x(site, sample)
	var ship := quay + Vector2(along * scale, 0.0)
	draw_line(Vector2(0, quay.y), Vector2(size.x, quay.y), Color("59767e"), 1.0)
	var samples: Array = state.playback_samples()
	var low := INF
	var high := -INF
	for step: Dictionary in samples:
		var x := _ground_plan_x(site, step)
		if is_finite(x):
			low = minf(low, x)
			high = maxf(high, x)
	if is_finite(low) and is_finite(high):
		var start := clampf(quay.x + low * scale, 0.0, size.x)
		var finish := clampf(quay.x + high * scale, 0.0, size.x)
		draw_line(Vector2(start, quay.y), Vector2(finish, quay.y), Color("65d6c6"), 1.5, true)
	if is_finite(along) and Rect2(Vector2.ZERO, size).has_point(ship):
		draw_circle(ship, 3.0, Color("65d6c6"))
	draw_string(ThemeDB.fallback_font, Vector2(12, 22), "PLAN AU SOL • " + str(site.name), HORIZONTAL_ALIGNMENT_LEFT, -1, 14, color)
	draw_string(ThemeDB.fallback_font, Vector2(12, 42), "Limites du décor : 5 000 × 5 000 m • quai Ø 86,6 m", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color.WHITE)
	draw_string(ThemeDB.fallback_font, Vector2(12, 62), "Projection de la trajectoire sur le plan tangent au quai", HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color("9db0bd"))
	draw_string(ThemeDB.fallback_font, quay + Vector2(QUAY_RADIUS_M * scale + 8, -6), "QUAI", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color.WHITE)
	draw_string(ThemeDB.fallback_font, Vector2(12, size.y - 20), "Altitude de l'échantillon : %s m" % str(sample.get("altitude_m", "—")), HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("9db0bd"))
	_draw_scale(scale)


func _ground_plan_x(site: Dictionary, sample: Dictionary) -> float:
	var at := Vector2.ZERO
	var epoch := 0.0
	if state.capture_active:
		var course: Variant = sample.get("course_position_m")
		if not course is Array or course.size() != 2 or str(sample.get("frame", "")) != str(site.body):
			return NAN
		at = Vector2(float(course[0]), float(course[1]))
		epoch = float(sample.get("simulation_ms", site.epoch_ms))
	else:
		at = Vector2(float(sample.get("position_x_m", 0)), float(sample.get("position_y_m", 0)))
		epoch = float(state.current_diagnostic().get("departure_ms", 0)) + float(sample.get("elapsed_ms", 0))
	var center: Vector2 = site.center
	var rotation := float(_catalogue_rotation.get(site.body, 0.0)) * (float(site.epoch_ms) - epoch)
	var stationary := center + (at - center).rotated(rotation)
	return (stationary - (site.position as Vector2)).dot((site.radial as Vector2).orthogonal())


func _draw_scale(scale: float) -> void:
	if scale <= 0.0:
		return
	var metres := pow(10.0, floor(log(100.0 / scale) / log(10.0)))
	var length := metres * scale
	var at := Vector2(size.x - 18.0 - length, size.y - 57.0)
	draw_line(at, at + Vector2(length, 0), Color.WHITE, 2.0)
	draw_line(at - Vector2(0, 4), at + Vector2(0, 4), Color.WHITE)
	draw_line(at + Vector2(length, -4), at + Vector2(length, 4), Color.WHITE)
	draw_string(ThemeDB.fallback_font, at + Vector2(0, -7), ("%.0f km" % (metres / 1000.0)) if metres >= 1000.0 else ("%.1f m" % metres), HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color.WHITE)


## Tessellate only the visible slice, sharing the same boundary for fill and outline.
## This keeps the ground correct at quay-scale zoom without a coarse full-disk polygon.
func _draw_body_disk(center: Vector2, radius: float) -> void:
	if radius <= 0.0:
		return
	var dy := clampf(center.y, 0.0, size.y) - center.y
	if absf(dy) >= radius:
		return
	var extent := sqrt(maxf(radius * radius - dy * dy, 0.0))
	var left := maxf(center.x - extent, 0.0)
	var right := minf(center.x + extent, size.x)
	if right <= left:
		return
	var steps := maxi(2, ceili((right - left) / 2.0))
	var upper := PackedVector2Array()
	var lower := PackedVector2Array()
	var top_edge := PackedVector2Array()
	var bottom_edge := PackedVector2Array()
	for i in range(steps + 1):
		var x := lerpf(left, right, float(i) / steps)
		var dx := x - center.x
		var height := sqrt(maxf(radius * radius - dx * dx, 0.0))
		var top := center.y - height
		var bottom := center.y + height
		upper.append(Vector2(x, clampf(top, 0.0, size.y)))
		lower.append(Vector2(x, clampf(bottom, 0.0, size.y)))
		if top >= 0.0 and top <= size.y:
			top_edge.append(Vector2(x, top))
		elif top_edge.size() > 1:
			draw_polyline(top_edge, Color("8ca5b8"), 1.0, true)
			top_edge.clear()
		if bottom >= 0.0 and bottom <= size.y:
			bottom_edge.append(Vector2(x, bottom))
		elif bottom_edge.size() > 1:
			draw_polyline(bottom_edge, Color("8ca5b8"), 1.0, true)
			bottom_edge.clear()
	var polygon := Geometry2D.convex_hull(upper + lower)
	if polygon.size() > 3:
		polygon.remove_at(polygon.size() - 1)
		draw_colored_polygon(polygon, Color("273849"))
	if top_edge.size() > 1:
		draw_polyline(top_edge, Color("8ca5b8"), 1.0, true)
	if bottom_edge.size() > 1:
		draw_polyline(bottom_edge, Color("8ca5b8"), 1.0, true)


func _map_point(point: Vector2, origin: Vector2, center: Vector2, scale: float) -> Vector2:
	match state.view_mode:
		"exterior", "approach":
			var current := _current_point()
			return center + Vector2(point.x - current.x, current.y - point.y) * scale
		_:
			return center + Vector2(point.x - origin.x, -(point.y - origin.y)) * scale


func _current_sample() -> Dictionary:
	var samples: Array = state.playback_samples()
	return samples[clampi(state.current_sample, 0, samples.size() - 1)] if not samples.is_empty() else {}


func _draw_exterior_scene() -> void:
	for index in 30:
		var star := Vector2(fposmod(float(index * 83), max(size.x, 1.0)), fposmod(float(index * 47), max(size.y * 0.62, 1.0)))
		draw_circle(star, 1.0 if index % 3 else 1.5, Color("9db0bd"))
	var horizon := size.y * 0.72
	var ground := PackedVector2Array()
	for index in 25:
		var x := size.x * float(index) / 24.0
		var y := horizon + 40.0 - 120.0 * sin(PI * float(index) / 24.0)
		ground.append(Vector2(x, y))
	ground.append(Vector2(size.x, size.y))
	ground.append(Vector2(0, size.y))
	draw_colored_polygon(ground, Color("3d4c55"))
	for index in 7:
		var crater := Vector2(70.0 + index * 130.0, horizon + 65.0 - (index % 2) * 25.0)
		draw_ellipse(crater, 23.0 + index, 7.0, Color("26343b"))
	var ship_center := Vector2(size.x * 0.5, horizon - 70.0)
	var sample := _current_sample()
	var frame: Dictionary = state.displayed_attitude_frame(state.current_sample)
	var up: Vector3 = frame.get("up", Vector3.ZERO)
	var velocity := Vector2(float(sample.get("velocity_x_mm_s", 0)), float(sample.get("velocity_y_mm_s", 0))) / 1000.0
	var vector_3d := Vector3(velocity.x, 0, -velocity.y)
	if sample.has("ground_velocity_xyz_m_s"):
		var xyz: Array = sample.ground_velocity_xyz_m_s
		vector_3d = Vector3(float(xyz[0]), float(xyz[2]), -float(xyz[1]))
		velocity = Vector2(vector_3d.x, vector_3d.z)
	if state.capture_active:
		var recorded: Variant = sample.get("ground_velocity_xy_m_s", sample.get("course_velocity_m_s"))
		if recorded is Array and recorded.size() == 2:
			velocity = Vector2(float(recorded[0]), float(recorded[1]))
	if frame.has("basis") and not up.is_zero_approx():
		var basis: Basis = frame.basis
		var east := Vector3.UP.cross(up).normalized()
		var direction := Vector2((-basis.z).dot(east), -(-basis.z).dot(up))
		var velocity_screen := Vector2(vector_3d.dot(east), -vector_3d.dot(up))
		var length := clampf(size.x * 0.11, 35.0, 100.0)
		_draw_ship(ship_center, direction, length)
		var wing := Vector2(basis.x.dot(east), -basis.x.dot(up)) * length * 0.65
		draw_line(ship_center - wing, ship_center + wing, Color("9ab8c3"), 5.0, true)
		_draw_vector(ship_center, velocity_screen.normalized() * 80.0, Color("f3b45b"))
	draw_string(ThemeDB.fallback_font, Vector2(14, 24), "MAQUETTE • ORIENTATION VISUELLE / HORIZON LOCAL", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("65d6c6"))
	var speed_value := velocity.length()
	var altitude: Variant = sample.get("altitude_m")
	_draw_tape(Vector2(28, size.y * 0.45), speed_value, "m/s", 50.0)
	if altitude != null:
		_draw_tape(Vector2(size.x - 85, size.y * 0.45), float(altitude) / 1000.0, "km", 5.0)
	draw_string(ThemeDB.fallback_font, Vector2(14, size.y - 42), _flight_status(), HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("c4d2dd"))
	draw_string(ThemeDB.fallback_font, Vector2(size.x - 140, size.y - 42), "ZOOM %d%%" % int(zoom * 100.0), HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color("65d6c6"))


func _draw_tape(center: Vector2, value: float, unit: String, step: float) -> void:
	var color := Color("9edbd9")
	draw_string(ThemeDB.fallback_font, center + Vector2(0, -89), unit, HORIZONTAL_ALIGNMENT_LEFT, -1, 13, color)
	for index in range(-3, 4):
		var y := center.y - index * 23.0
		draw_line(Vector2(center.x + 48, y), Vector2(center.x + 60, y), color)
		if index != 0:
			draw_string(ThemeDB.fallback_font, Vector2(center.x, y + 4), "%.0f" % (value + index * step), HORIZONTAL_ALIGNMENT_LEFT, -1, 11, color)
	var box := Rect2(center + Vector2(-5, -12), Vector2(66, 26))
	draw_rect(box, Color("10252f"))
	draw_rect(box, color, false)
	draw_string(ThemeDB.fallback_font, center + Vector2(2, 6), "%.1f" % value, HORIZONTAL_ALIGNMENT_LEFT, -1, 16, color)


func _velocity_direction(sample: Dictionary) -> Vector2:
	var direction := Vector2(float(sample.get("velocity_x_mm_s", 0)), -float(sample.get("velocity_y_mm_s", 0)))
	return direction.normalized() if direction.length() > 0.1 else Vector2.RIGHT


func _flight_status() -> String:
	var sample := _current_sample()
	var surface_speed: Variant = state.surface_speed(sample, state.current_diagnostic(), state.capture_active)
	if surface_speed != null:
		return "VITESSE SOL %.1f m/s   •   ALTITUDE %s m" % [float(surface_speed), str(sample.get("altitude_m", "—"))]
	var speed := Vector2(float(sample.get("velocity_x_mm_s", 0)), float(sample.get("velocity_y_mm_s", 0))).length() / 1000.0
	return "VITESSE INER %.1f m/s   •   ALTITUDE %s m" % [speed, str(sample.get("altitude_m", "—"))]


func _current_point() -> Vector2:
	var sample := _current_sample()
	return Vector2(float(sample.get("position_x_m", sample.get("projection_x_m", 0)) if sample.get("projection_x_m", 0) != null else 0), float(sample.get("position_y_m", sample.get("projection_y_m", 0)) if sample.get("projection_y_m", 0) != null else 0))


func _velocity_vector(trajectory: Dictionary, index: int) -> Vector2:
	var samples: Array = trajectory.get("diagnostic", {}).get("samples", [])
	if samples.is_empty():
		return Vector2.ZERO
	var sample: Dictionary = samples[mini(index, samples.size() - 1)]
	return Vector2(float(sample.velocity_x_mm_s), -float(sample.velocity_y_mm_s)).normalized() * 28.0


func _body_radius() -> float:
	if state.capture_active:
		return _capture_radius()
	for trajectory: Dictionary in state.trajectories:
		var body: Dictionary = trajectory.get("diagnostic", {}).get("body", {})
		if not body.is_empty():
			return float(body.get("radius_m", 0))
	return 0.0


func _capture_radius() -> float:
	var metadata: Dictionary = state.imported_capture.get("metadata", {})
	var frame := str(metadata.get("flight_frame", ""))
	var samples: Array = state.playback_samples()
	if samples.is_empty() or str(samples.front().get("frame", "")) != frame or str(samples.back().get("frame", "")) != frame:
		return 0.0
	return float(_catalogue_radii.get(frame, 0))


func _bounds(points: Array[Vector2]) -> Rect2:
	var result := Rect2(points[0], Vector2.ZERO)
	for point in points:
		result = result.expand(point)
	return result


func _draw_vector(point: Vector2, vector: Vector2, color: Color) -> void:
	if vector.length() < 1.0:
		return
	draw_line(point, point + vector, color, 2.0)


func _draw_ship(point: Vector2, direction: Vector2, length: float) -> void:
	if direction.length() < 0.1:
		return
	var axis := direction.normalized()
	var side := Vector2(-axis.y, axis.x)
	var nose := point + axis * length
	var tail := point - axis * length * 0.7
	var body := PackedVector2Array([nose, point + side * length * 0.25, tail + side * length * 0.18,
		tail - side * length * 0.18, point - side * length * 0.25])
	draw_colored_polygon(body, Color("cbd7dc"))
	var cabin := PackedVector2Array([point + axis * length * 0.45, point + side * length * 0.19, point - axis * length * 0.22, point - side * length * 0.19])
	draw_colored_polygon(cabin, Color("304956"))
	draw_line(tail + side * length * 0.14, tail - side * length * 0.14, Color("65d6c6"), 3.0)
	draw_polyline(PackedVector2Array([nose, point + side * length * 0.25, tail + side * length * 0.18,
		tail - side * length * 0.18, point - side * length * 0.25, nose]), Color("65d6c6"), 1.5)
	draw_circle(point + axis * length * 0.25, 2.0, Color("f3b45b"))


func _draw_legend() -> void:
	if state.capture_active:
		draw_string(ThemeDB.fallback_font, Vector2(12, 24), "Capture • projection enregistrée", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color.WHITE)
		return
	for index in state.trajectories.size():
		var color: Color = [Color("65d6c6"), Color("f3b45b"), Color("d9789a"), Color("8aa8ff")][index % 4]
		draw_string(ThemeDB.fallback_font, Vector2(12, 24 + index * 18), str(state.trajectories[index].get("profile_id", "Noyau")), HORIZONTAL_ALIGNMENT_LEFT, -1, 13, color)


func _draw_center_text(value: String) -> void:
	draw_string(ThemeDB.fallback_font, size / 2.0, value, HORIZONTAL_ALIGNMENT_CENTER, -1, 18, Color("c4d2dd"))


func _draw_cockpit_overlay(center: Vector2) -> void:
	draw_line(Vector2(0, center.y), Vector2(size.x, center.y), Color("55717d"), 1.0)
	draw_line(Vector2(center.x, 0), Vector2(center.x, size.y), Color("55717d"), 1.0)
	draw_circle(center, 20.0, Color.TRANSPARENT, false, 1.0, true)
	draw_string(ThemeDB.fallback_font, Vector2(12, size.y - 16), "VUE COCKPIT — orientation visuelle capturée si disponible", HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("c4d2dd"))


func _draw_captured_orientation(point: Vector2, sample: Dictionary, field: String, color: Color) -> void:
	var values: Array = sample.get(field, [])
	if values.size() != 4:
		return
	var basis := Basis(Quaternion(float(values[0]), float(values[1]), float(values[2]), float(values[3])))
	var forward_scene := basis * Vector3(0.0, 0.0, -1.0)
	var forward := Vector2(forward_scene.x, -forward_scene.z).normalized() * 30.0
	draw_line(point, point + Vector2(forward.x, -forward.y), color, 2.0)
