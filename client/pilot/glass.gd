extends Control
## What is drawn over the windshield (specs/noyau/mfd-pilote.md, 3.7), after the prototype
## (tools/deck/cockpit/cockpit.gd): the boresight, a bracket on each body with its name and
## distance, an arrow towards the destination body when it is out of the field, and the alarm
## lamp, lit when the flight runs dry.

const SkyState := preload("res://pilot/sky_state.gd")
const HUD := Color("7ff0c8")
const LAMP := Color("ff4536")
const LAMP_OFF := Color("21100f")
const LAMP_TEXT_OFF := Color("5a3330")
const HOUSING := Color("48545f")

var texts: RefCounted
var sky: SkyState
var camera: Camera3D
## The last scene of the windshield (`SkyState.scene`).
var scene: Dictionary = {}
var _elapsed := 0.0


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(delta: float) -> void:
	_elapsed += delta
	if is_visible_in_tree():
		queue_redraw()


## Whether the alarm lamp is lit at the time shown.
func alarm() -> bool:
	var flight: Dictionary = sky.pilot.get("flight", {}) if sky != null else {}
	return not flight.is_empty() and bool(flight.runs_dry) \
			and sky.world_ms(Time.get_ticks_msec()) >= float(flight.end_ms)


func _draw() -> void:
	var font := ThemeDB.fallback_font
	var centre := size / 2.0
	var faint := Color(HUD, 0.55)
	draw_arc(centre, 9.0, 0.0, TAU, 32, faint, 1.2, true)
	for side: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP]:
		draw_line(centre + side * 14.0, centre + side * 30.0, faint, 1.2, true)
	_paint_lamp(font)
	if camera == null or scene.is_empty():
		return
	var destination := str(sky.pilot.get("flight", {}).get("to_body", ""))
	var margin := Rect2(Vector2.ZERO, size).grow(-40.0)
	for placed: Dictionary in scene.bodies:
		var point := Vector3(placed.offset.x, 0.0, -placed.offset.y)
		var mine: bool = placed.body == destination
		var at := place(camera, point)
		if not margin.has_point(at):
			if mine:
				_arrow(font, placed)
			continue
		var colour := HUD if mine else faint
		var half := 16.0 if mine else 9.0
		for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]:
			var tip := at + corner * half
			draw_polyline(PackedVector2Array([tip - Vector2(corner.x * 7, 0), tip,
					tip - Vector2(0, corner.y * 7)]), colour, 1.6, true)
		draw_string(font, at + Vector2(half + 8, -4), texts.text(placed.body),
				HORIZONTAL_ALIGNMENT_LEFT, -1, 13, colour)
		draw_string(font, at + Vector2(half + 8, 13), texts.text("client.mfd.unit.km",
				{"v": _grouped(placed.distance / 1000.0)}), HORIZONTAL_ALIGNMENT_LEFT, -1, 12, colour)


## The place of a point on the screen, infinite when it is not ahead: a point in the plane of
## the camera has none, and Godot reports an error when it is asked for it.
static func place(view: Camera3D, point: Vector3) -> Vector2:
	return Vector2.INF if view.is_position_behind(point) else view.unproject_position(point)


## An arrow on the side to turn to, with the name of the body and the angle.
func _arrow(font: Font, placed: Dictionary) -> void:
	var aim: Vector2 = scene.camera.aim
	var turn := aim.angle_to(placed.offset)
	var side := -signf(turn) if turn != 0.0 else 1.0
	var tip := Vector2(size.x / 2.0 + side * (size.x / 2.0 - 60.0), size.y / 2.0)
	draw_polyline(PackedVector2Array([tip + Vector2(-16 * side, -14), tip,
			tip + Vector2(-16 * side, 14)]), HUD, 2.5, true)
	var angle := absi(roundi(rad_to_deg(turn)))
	draw_string(font, tip + Vector2(-100, 34), texts.text("client.mfd.glass.turn" if angle <= 90
			else "client.mfd.glass.turn_behind", {"body": texts.text(placed.body), "angle": angle}),
			HORIZONTAL_ALIGNMENT_CENTER, 200, 13, HUD)


## The only lamp: dark until the flight runs dry; then it flashes.
func _paint_lamp(font: Font) -> void:
	var lens := Rect2(size.x * 0.375, 8.0, size.x * 0.25, 28.0)
	draw_rect(lens.grow(3.0), HOUSING, false, 2.0)
	var lit := alarm()
	var colour := LAMP if lit and fmod(_elapsed, 0.8) <= 0.4 else LAMP.darkened(0.65)
	draw_rect(lens, colour if lit else LAMP_OFF)
	var words: String = texts.text("client.mfd.alarm.lit", {"text": texts.text(
			"client.mfd.dry")}) if lit else texts.text("client.mfd.alarm.off")
	draw_string(font, Vector2(lens.position.x, lens.position.y + 19), words,
			HORIZONTAL_ALIGNMENT_CENTER, lens.size.x, 14, Color("140a06") if lit else LAMP_TEXT_OFF)


static func _grouped(value: float) -> String:
	var digits := str(roundi(value))
	var i := digits.length() - 3
	while i > 0:
		digits = digits.insert(i, " ")
		i -= 3
	return digits
