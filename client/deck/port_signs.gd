extends Node2D
## Floor-level wayfinding panels derived from the same layout as the information kiosk.

const PX := 96.0
const PortPlan := preload("res://deck/port_plan.gd")

var _layout: Dictionary = {}
var _texts
var _plan


func configure(layout: Dictionary, texts, plan = null) -> void:
	_layout = layout.duplicate(true)
	_texts = texts
	_plan = plan
	queue_redraw()


func _draw() -> void:
	if _layout.is_empty() or _texts == null:
		return
	var font := ThemeDB.fallback_font
	for module: Dictionary in _layout.get("modules", []):
		if module.get("dock_number") != null and int(module.dock_number) > 0:
			continue
		var function_name := str(module.get("function", ""))
		var label := ""
		if int(module.get("id", -1)) == PortPlan.public_hall(_layout):
			label = _texts.text("client.port_info.sign_hall")
		elif function_name == "galerie":
			label = _texts.text("client.port_info.sign_corridor")
		else:
			label = function_name.to_upper()
		if label.is_empty():
			continue
		var rect := _rect(module)
		if rect.size == Vector2.ZERO:
			continue
		var center := rect.get_center() * PX
		var width := minf(4.0, maxf(2.0, float(label.length()) * 0.18)) * PX
		var board := Rect2(center - Vector2(width * 0.5, 28), Vector2(width, 56))
		draw_rect(board, Color("102b3b"))
		draw_rect(board, Color("7dcad8"), false, 3.0)
		draw_string(font, board.position + Vector2(9, 35), label,
			HORIZONTAL_ALIGNMENT_CENTER, width - 18, 22, Color("e8f4f6"))
		if function_name == "galerie":
			_draw_nearby_docks(module, rect, font)


func _draw_nearby_docks(module: Dictionary, rect: Rect2, font: Font) -> void:
	var center := rect.get_center()
	var neighbors := {}
	for joint: Dictionary in module.get("joints", []):
		neighbors[int(joint.get("peer", -1))] = true
	var index := 0
	for other: Dictionary in _layout.get("modules", []):
		if not neighbors.has(int(other.get("id", -1))):
			continue
		var dock := int(other.dock_number) if other.get("dock_number") != null else 0
		if dock <= 0:
			continue
		var direction := _rect(other).get_center() - center
		var arrow := "→" if direction.x > 0 else "←" if direction.x < 0 else \
			"↓" if direction.y > 0 else "↑"
		var label: String = _texts.text("client.port_info.sign_dock", {"arrow": arrow, "dock": dock})
		var at := center * PX + Vector2(-145, 66 + index * 30)
		draw_string(font, at, label, HORIZONTAL_ALIGNMENT_CENTER, 290, 19, Color("f6d487"))
		index += 1


func _rect(module: Dictionary) -> Rect2:
	if _plan != null:
		var piece: Dictionary = _plan.piece_named("port_%d_room" % int(module.get("id", -1)))
		if not piece.is_empty():
			return piece.rect
	var r: Array = module.get("rect", [])
	if r.size() != 4:
		return Rect2()
	return Rect2(Vector2(float(r[0]), float(r[1])) / 1000.0,
		Vector2(float(r[2]), float(r[3])) / 1000.0)
