extends Control
## Compact flight-instrument mock-up synchronized with the visualizer cursor.

var state: RefCounted

const BACKGROUND := Color("071116")
const GRID := Color("294957")
const ACCENT := Color("65d6c6")
const VECTOR := Color("f3b45b")
const MUTED := Color("9db0bd")


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(_delta: float) -> void:
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), BACKGROUND)
	draw_rect(Rect2(Vector2.ZERO, size), GRID, false, 1.0)
	if state == null:
		return
	var sample := _sample()
	if sample.is_empty():
		_draw_text(Vector2(10, 22), "Aucun échantillon", MUTED, 13)
		return
	var schematic_width: float = min(size.x * 0.34, 92.0)
	var center := Vector2(schematic_width * 0.5, size.y * 0.5)
	_draw_schematic(center, schematic_width * 0.46, sample)
	var x := schematic_width + 10.0
	_draw_value(Vector2(x, 10), "VITESSE", _speed(sample), "m/s")
	_draw_value(Vector2(x, 30), "VECTEUR V", _vector(sample), "m/s")
	_draw_value(Vector2(x, 50), "ALTITUDE", _number(sample.get("altitude_m"), "—"), "m")
	_draw_value(Vector2(x, 70), "TANGAGE", _angle(sample, 0), "°")
	_draw_value(Vector2(x, 90), "ROULIS", _angle(sample, 1), "°")
	_draw_value(Vector2(x, 110), "LACET", _angle(sample, 2), "°")
	_draw_value(Vector2(x, 130), "INCLINAISON", _inclination(sample), "°")
	_draw_value(Vector2(x, 150), "AXE LONGITUDINAL", _axis(sample), "°")
	_draw_text(Vector2(x, size.y - 5), _source(sample), MUTED, 9)


func _sample() -> Dictionary:
	if not state.trajectories.is_empty():
		var samples: Array = state.current_diagnostic().get("samples", [])
		if not samples.is_empty():
			return samples[mini(state.current_sample, samples.size() - 1)]
	var captured: Array = state.imported_capture.get("samples", [])
	if not captured.is_empty():
		return captured[mini(state.current_sample, captured.size() - 1)]
	return {}


func _draw_schematic(center: Vector2, radius: float, sample: Dictionary) -> void:
	if radius < 1.0:
		return
	var axis := _axis_vector(sample)
	var velocity := _velocity_vector(sample)
	var side := Vector2(-axis.y, axis.x)
	var nose := center + axis * radius * 0.95
	var tail := center - axis * radius * 0.75
	var body := PackedVector2Array([nose, center + side * radius * 0.24, tail + side * radius * 0.18,
		tail - side * radius * 0.18, center - side * radius * 0.24])
	draw_colored_polygon(body, Color("cbd7dc"))
	draw_polyline(PackedVector2Array([nose, center + side * radius * 0.24, tail + side * radius * 0.18,
		tail - side * radius * 0.18, center - side * radius * 0.24, nose]), Color("65d6c6"), 1.5)
	var wing_front := center - axis * radius * 0.05
	draw_colored_polygon(PackedVector2Array([wing_front + side * radius * 0.12, wing_front + side * radius * 0.65,
		tail + side * radius * 0.18, tail + side * radius * 0.12]), Color("718894"))
	draw_colored_polygon(PackedVector2Array([wing_front - side * radius * 0.12, tail - side * radius * 0.12,
		tail - side * radius * 0.18, wing_front - side * radius * 0.65]), Color("718894"))
	draw_circle(center + axis * radius * 0.25, 3.0, Color("f3b45b"))
	_draw_arrow(center, center + axis * radius * 0.95, ACCENT)
	_draw_arrow(center, center + velocity * radius * 0.95, VECTOR)
	_draw_text(Vector2(8, size.y - 32), "MAQUETTE", ACCENT, 10)
	_draw_text(Vector2(8, size.y - 17), "AXE / V", VECTOR, 10)


func _axis_vector(sample: Dictionary) -> Vector2:
	var values: Array = sample.get("visual_vessel_quaternion_xyzw", [])
	if values.size() == 4:
		var basis := Basis(Quaternion(float(values[0]), float(values[1]), float(values[2]), float(values[3])))
		var forward := basis * Vector3(0.0, 0.0, -1.0)
		return Vector2(forward.x, -forward.z).normalized()
	return _velocity_vector(sample)


func _velocity_vector(sample: Dictionary) -> Vector2:
	var x := float(sample.get("velocity_x_mm_s", 0))
	var y := float(sample.get("velocity_y_mm_s", 0))
	if abs(x) < 0.001 and abs(y) < 0.001:
		return Vector2.RIGHT
	return Vector2(x, -y).normalized()


func _speed(sample: Dictionary) -> String:
	if sample.has("ground_speed_m_s"):
		return "%.2f" % float(sample.ground_speed_m_s)
	return "%.2f" % (Vector2(float(sample.get("velocity_x_mm_s", 0)), float(sample.get("velocity_y_mm_s", 0))).length() / 1000.0)


func _vector(sample: Dictionary) -> String:
	if sample.has("ground_velocity_x_m_s"):
		return "(%+.1f, %+.1f)" % [float(sample.ground_velocity_x_m_s), float(sample.get("ground_velocity_y_m_s", 0))]
	return "(%+.1f, %+.1f)" % [float(sample.get("velocity_x_mm_s", 0)) / 1000.0, float(sample.get("velocity_y_mm_s", 0)) / 1000.0]


func _angle(sample: Dictionary, index: int) -> String:
	var values: Array = sample.get("visual_vessel_euler_pitch_roll_yaw_deg", [])
	if values.size() == 3:
		return "%.2f" % float(values[index])
	return "indisponible"


func _axis(sample: Dictionary) -> String:
	if sample.has("visual_vessel_euler_pitch_roll_yaw_deg"):
		var values: Array = sample.visual_vessel_euler_pitch_roll_yaw_deg
		if values.size() == 3:
			return "%.2f" % float(values[2])
	return "dérivé de V"


func _inclination(sample: Dictionary) -> String:
	if not sample.has("visual_vessel_euler_pitch_roll_yaw_deg"):
		return "indisponible"
	return "%.2f" % rad_to_deg(abs(_axis_vector(sample).angle_to(_velocity_vector(sample))))


func _number(value: Variant, fallback: String) -> String:
	return fallback if value == null else "%.1f" % float(value)


func _source(sample: Dictionary) -> String:
	if sample.has("visual_vessel_euler_pitch_roll_yaw_deg"):
		return "VISUEL CAPTURÉ"
	return "NOYAU • AXE DÉRIVÉ DE V • ATTITUDE INDISPONIBLE"


func _draw_value(position: Vector2, label: String, value: String, unit: String) -> void:
	_draw_text(position, label, MUTED, 9)
	_draw_text(position + Vector2(0, 14), value + " " + unit, ACCENT, 13)


func _draw_arrow(start: Vector2, end: Vector2, color: Color) -> void:
	draw_line(start, end, color, 2.0)
	var direction := (start - end).normalized()
	draw_line(end, end + direction.rotated(0.5) * 7.0, color, 2.0)
	draw_line(end, end + direction.rotated(-0.5) * 7.0, color, 2.0)


func _draw_text(position: Vector2, value: String, color: Color, font_size: int) -> void:
	draw_string(ThemeDB.fallback_font, position, value, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
