extends Control

signal seek_requested(simulated_seconds: float)
var state: RefCounted
var display_mode := ""
var zoom := Vector2.ONE
var offset := Vector2.ZERO
var hover := Vector2(-1, -1)
var dragging := false
var plot := Rect2()
var domain := Rect2()
var curves: Array[Dictionary] = []
var cache_key := ""
const COLORS := [Color("65d6c6"), Color("f3b45b"), Color("d9789a"), Color("8aa8ff")]
const GRID := Color("30434f")
const TEXT := Color("aabfcc")


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	clip_contents = true
	focus_mode = Control.FOCUS_CLICK
	mouse_exited.connect(func() -> void: hover = Vector2(-1, -1))


func _process(_delta: float) -> void:
	queue_redraw()


func reset_view() -> void:
	zoom = Vector2.ONE
	offset = Vector2.ZERO


func _gui_input(event: InputEvent) -> void:
	if plot.size.x <= 0.0 or plot.size.y <= 0.0:
		return
	if event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_MIDDLE:
			dragging = event.pressed
		elif event.pressed and event.button_index == MOUSE_BUTTON_LEFT and plot.has_point(event.position):
			seek_requested.emit(domain.position.x + (event.position.x - plot.position.x) / plot.size.x * domain.size.x)
		elif event.pressed and event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			var factor: float = 1.25 if event.button_index == MOUSE_BUTTON_WHEEL_UP else 0.8
			var anchor := (Vector2(event.position) - plot.position) / plot.size
			anchor.y = 1.0 - anchor.y
			var next := zoom
			if not event.shift_pressed:
				next.x = clampf(zoom.x * factor, 1.0, 100.0)
			if not event.ctrl_pressed:
				next.y = clampf(zoom.y * factor, 1.0, 100.0)
			offset += anchor / zoom - anchor / next
			zoom = next
		accept_event()
	elif event is InputEventMouseMotion:
		hover = event.position
		if dragging:
			offset += Vector2(-event.relative.x, event.relative.y) / plot.size / zoom
		queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("0b151d"))
	if state == null or size.x < 100 or size.y < 55:
		return
	_refresh()
	plot = Rect2(46, 8, size.x - 56, size.y - 39)
	if curves.is_empty():
		_label(Vector2(8, size.y * 0.5), "Données indisponibles")
		return
	var legend_height := 16.0 if size.x > 500 or display_mode == "Tangage / roulis" else 0.0
	plot.position.y += legend_height
	plot.size.y -= legend_height
	if legend_height > 0:
		var legend_x := 48.0
		for curve in curves:
			draw_line(Vector2(legend_x, 9), Vector2(legend_x + 14, 9), curve.color, 2.0)
			_label(Vector2(legend_x + 18, 12), curve.name)
			legend_x += 32.0 + ThemeDB.fallback_font.get_string_size(curve.name, HORIZONTAL_ALIGNMENT_LEFT, -1, 10).x
	var low := INF
	var high := -INF
	var duration := 0.0
	for curve in curves:
		for p: Vector2 in curve.points:
			low = minf(low, p.y)
			high = maxf(high, p.y)
			duration = maxf(duration, p.x)
	var full := Vector2(maxf(duration, 1.0), maxf(high - low, 1.0))
	domain = Rect2(Vector2(0, low) + offset * full, full / zoom)
	var y_ticks := maxi(2, int(plot.size.y / 35))
	var x_ticks := maxi(2, int(plot.size.x / 110))
	for i in range(y_ticks + 1):
		var f := float(i) / y_ticks
		var y := plot.end.y - f * plot.size.y
		draw_line(Vector2(plot.position.x, y), Vector2(plot.end.x, y), GRID)
		_label(Vector2(2, y + 4), "%.1f" % (domain.position.y + f * domain.size.y))
	for i in range(x_ticks + 1):
		var f := float(i) / x_ticks
		var x := plot.position.x + f * plot.size.x
		var t := domain.position.x + f * domain.size.x
		draw_line(Vector2(x, plot.position.y), Vector2(x, plot.end.y), GRID)
		_label(Vector2(clampf(x - 15, 0, size.x - 45), plot.end.y + 13), "%.0fs" % t)
		_label(Vector2(clampf(x - 15, 0, size.x - 45), plot.end.y + 26), "%.1fs" % _real_seconds(t))
	for curve in curves:
		var points: PackedVector2Array = curve.points
		for i in range(1, points.size()):
			if curve.get("breaks", {}).has(i):
				continue
			var a := _screen(points[i - 1])
			var b := _screen(points[i])
			var clipped := _clip(a, b)
			if clipped.size() == 2:
				draw_line(clipped[0], clipped[1], curve.color, 1.5, true)
	var samples: Array = state.playback_samples()
	if not samples.is_empty():
		var cursor := _screen(Vector2(state.elapsed_ms(samples[clampi(state.current_sample, 0, samples.size() - 1)]) / 1000.0, domain.position.y)).x
		if cursor >= plot.position.x and cursor <= plot.end.x:
			draw_line(Vector2(cursor, plot.position.y), Vector2(cursor, plot.end.y), Color.WHITE)
	if plot.has_point(hover):
		var t := domain.position.x + (hover.x - plot.position.x) / plot.size.x * domain.size.x
		draw_line(Vector2(hover.x, plot.position.y), Vector2(hover.x, plot.end.y), TEXT)
		var lines := ["%.2f s sim. / %.2f s réel" % [t, _real_seconds(t)]]
		for curve in curves:
			var points: PackedVector2Array = curve.points
			var nearest := _nearest(points, t)
			lines.append("%s : %.3f" % [curve.name, nearest.y])
		var box := Rect2(Vector2(clampf(hover.x + 8, 0, maxf(size.x - 220, 0)), 4), Vector2(minf(size.x, 220), 16 * lines.size() + 8))
		draw_rect(box, Color("182b36"))
		for i in lines.size():
			_label(box.position + Vector2(5, 14 + i * 16), lines[i])


func _screen(p: Vector2) -> Vector2:
	var f := (p - domain.position) / domain.size
	return plot.position + Vector2(f.x, 1.0 - f.y) * plot.size


func _real_seconds(t: float) -> float:
	var samples: Array = state.playback_samples()
	if not state.capture_active or samples.is_empty():
		return t / state.time_rate()
	var left := 0
	var right := samples.size() - 1
	while left < right:
		var mid := (left + right) / 2
		if state.elapsed_ms(samples[mid]) < t * 1000.0:
			left = mid + 1
		else:
			right = mid
	if left == 0:
		return state.current_real_seconds(samples[0])
	var a: Dictionary = samples[left - 1]
	var b: Dictionary = samples[left]
	var dt: float = state.elapsed_ms(b) - state.elapsed_ms(a)
	var fraction := clampf((t * 1000.0 - state.elapsed_ms(a)) / dt, 0.0, 1.0) if dt > 0 else 0.0
	return lerpf(state.current_real_seconds(a), state.current_real_seconds(b), fraction)


func _clip(a: Vector2, b: Vector2) -> PackedVector2Array:
	var d := b - a
	var start := 0.0
	var end := 1.0
	for axis in 2:
		if absf(d[axis]) < 0.00001:
			if a[axis] < plot.position[axis] or a[axis] > plot.end[axis]:
				return []
		else:
			var t1 := (plot.position[axis] - a[axis]) / d[axis]
			var t2 := (plot.end[axis] - a[axis]) / d[axis]
			start = maxf(start, minf(t1, t2))
			end = minf(end, maxf(t1, t2))
	if start > end:
		return []
	return PackedVector2Array([a + d * start, a + d * end])


func _nearest(points: PackedVector2Array, t: float) -> Vector2:
	var left := 0
	var right := points.size() - 1
	while left < right:
		var mid := (left + right) / 2
		if points[mid].x < t:
			left = mid + 1
		else:
			right = mid
	if left > 0 and absf(points[left - 1].x - t) < absf(points[left].x - t):
		left -= 1
	return points[left]


func _refresh() -> void:
	var key := str(state.data_revision) + display_mode
	if key == cache_key:
		return
	cache_key = key
	curves.clear()
	if display_mode != "Tangage / roulis" and not state.capture_active:
		for i in state.trajectories.size():
			var trajectory: Dictionary = state.trajectories[i]
			var local: Dictionary = trajectory.get("local_3d", {})
			var samples: Array = local.get("samples", []) if not local.is_empty() else trajectory.get("diagnostic", {}).get("samples", [])
			_add_curve(samples, str(trajectory.profile_id), COLORS[i % 4], false, 0, trajectory.get("diagnostic", {}))
	var captured: Array = state.imported_capture.get("samples", []) if state.capture_active else []
	if display_mode == "Tangage / roulis":
		var samples: Array = state.playback_samples()
		_add_curve(samples, "Tangage", COLORS[0], state.capture_active, 0)
		_add_curve(samples, "Roulis continu", COLORS[1], state.capture_active, 1)
	else:
		_add_curve(captured, "Capture", COLORS[2], true)


func _add_curve(samples: Array, name: String, color: Color, captured: bool, axis := 0, diagnostic: Dictionary = {}) -> void:
	if samples.is_empty():
		return
	var points := PackedVector2Array()
	var attitudes: Array = state.visual_frames() if display_mode == "Tangage / roulis" else []
	var previous_roll: Variant = null
	var breaks := {}
	var gap := false
	var origin := float(samples[0].get("simulation_ms", 0))
	for i in samples.size():
		var s: Dictionary = samples[i]
		var t := (float(s.get("simulation_ms", 0)) - origin if captured else float(s.get("elapsed_ms", 0))) / 1000.0
		var value: Variant = null
		match display_mode:
			"Tangage / roulis":
				var angles: Variant = []
				if i < attitudes.size():
					var key := "vessel_angles" if not state.current_local_3d().is_empty() else "angles"
					angles = attitudes[i].get(key, [])
				if angles is Array and angles.size() == 3:
					value = angles[axis]
			"Altitude":
				value = s.get("altitude_m")
			"Vitesse au sol":
				value = state.surface_speed(s, diagnostic, captured)
			"Accélération":
				if captured:
					var a: Variant = s.get("reconstructed_thrust_m_s2")
					if a is Array and a.size() == 2:
						value = Vector2(a[0], a[1]).length()
				elif s.has("acceleration_xyz_m_s2"):
					var a: Array = s.acceleration_xyz_m_s2
					value = Vector3(float(a[0]), float(a[1]), float(a[2])).length()
				elif i > 0:
					var p: Dictionary = samples[i - 1]
					var dt := (float(s.elapsed_ms) - float(p.elapsed_ms)) / 1000.0
					if dt > 0:
						value = Vector2(s.velocity_x_mm_s - p.velocity_x_mm_s, s.velocity_y_mm_s - p.velocity_y_mm_s).length() / 1000.0 / dt
		if value != null:
			if gap and not points.is_empty():
				breaks[points.size()] = true
			gap = false
			if display_mode == "Tangage / roulis" and axis == 1:
				if previous_roll != null:
					value = float(previous_roll) + wrapf(float(value) - float(previous_roll), -180.0, 180.0)
				previous_roll = value
			points.append(Vector2(t, float(value)))
		else:
			gap = true
			previous_roll = null
	if not points.is_empty():
		curves.append({"name": name, "color": color, "points": points, "breaks": breaks})


func _label(at: Vector2, value: String) -> void:
	draw_string(ThemeDB.fallback_font, at, value, HORIZONTAL_ALIGNMENT_LEFT, -1, 10, TEXT)
