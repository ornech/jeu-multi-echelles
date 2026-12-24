extends Control
## What is drawn over the windshield (specs/noyau/mfd-pilote.md, 3.7), after the prototype
## (tools/deck/cockpit/cockpit.gd): the boresight, a bracket on each body with its name and
## distance, an arrow towards the destination body when it is out of the field, and the alarm
## lamp, lit when the flight runs dry. The vessels the radar sees are lights in their true
## direction, the nearest ones in a frame with their registration, class and distance.

const SkyState := preload("res://pilot/sky_state.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")
const HUD := Color("7ff0c8")
const DRIVE := Color("bfe0ff")
const LAMP := Color("ff4536")
const LAMP_OFF := Color("21100f")
const LAMP_TEXT_OFF := Color("5a3330")
const HOUSING := Color("48545f")

var texts: RefCounted
var sky: SkyState
var camera: Camera3D
## The last scene of the windshield (`SkyState.scene`).
var scene: Dictionary = {}
var radar: RadarPanel
## The "contacts" settings of pilote.json.
var contact_settings: Dictionary = {}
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
	_paint_contacts(font)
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


## The vessels of the last radar image seen through the windshield at `now_ms`, nearest first:
## the blip, its direction in the plane, the way it is seen, and its distance in metres. A vessel
## behind a body is not seen. The world is a plane: for the eye, each vessel keeps a gap of its own
## around its direction, that goes as it comes near.
func contacts(now_ms: int) -> Array[Dictionary]:
	var seen: Array[Dictionary] = []
	if radar == null or radar.state != "on":
		return seen
	for blip: Dictionary in radar.blips:
		var at := radar.at(blip, now_ms)
		var distance := sqrt(at[0] * at[0] + at[1] * at[1])
		if distance > 0.0:
			var towards := Vector2(at[0] / distance, at[1] / distance)
			var way := Vector3(towards.x, 0.0, -towards.y)
			var gap := _gap(blip, distance)
			way = way.rotated(Vector3.UP, gap.x)
			way = way * cos(gap.y) + Vector3.UP * sin(gap.y)
			if not _hidden(way, distance):
				seen.append({"blip": blip, "towards": towards, "way": way, "distance": distance})
	seen.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.distance < b.distance)
	return seen


## The angles, in radians, `blip` is shown at beside its direction and above the plane, always the
## same for a vessel. They fill a disc: on one axis alone, the vessels bound for one place would draw
## a line.
func _gap(blip: Dictionary, distance: float) -> Vector2:
	var draw := str(blip.registration).md5_buffer()
	var away := sqrt(draw.decode_u16(0) / 65535.0)
	return Vector2.from_angle(draw.decode_u16(2) / 65535.0 * TAU) * away \
			* deg_to_rad(float(contact_settings.get("spread_deg", 0.0))) \
			* minf(distance / float(contact_settings.get("level_m", 1.0)), 1.0)


## The share of its light the eye gets from a vessel at `distance` metres: none past `faint_m`.
func light_of(distance: float) -> float:
	return clampf(1.0 - distance / float(contact_settings.faint_m), 0.0, 1.0)


func _hidden(way: Vector3, distance: float) -> bool:
	for placed: Dictionary in scene.get("bodies", []):
		var offset := Vector3(placed.offset.x, 0.0, -placed.offset.y)
		if distance > float(placed.distance) and way.dot(offset) > 0.0 \
				and way.cross(offset).length() < float(placed.radius):
			return true
	return false


func _paint_contacts(font: Font) -> void:
	var margin := Rect2(Vector2.ZERO, size).grow(-20.0)
	var framed := 0
	var labels: Array[Rect2] = []
	for contact: Dictionary in contacts(Time.get_ticks_msec()):
		var at := place(camera, contact.way)
		if not margin.has_point(at):
			continue
		var light := light_of(contact.distance)
		if light > 0.0:
			draw_circle(at, 2.0 + 3.0 * light, Color(DRIVE, 0.3 * light), true, -1.0, true)
			draw_circle(at, 1.0 + light, Color(DRIVE, light), true, -1.0, true)
		if framed >= int(contact_settings.framed):
			continue
		framed += 1
		draw_polyline(PackedVector2Array([at + Vector2(0, -9), at + Vector2(9, 0),
				at + Vector2(0, 9), at + Vector2(-9, 0), at + Vector2(0, -9)]),
				Color(HUD, 0.7), 1.2, true)
		var label: String = texts.text(contact.blip.vessel_class) \
				if contact.blip.registration == "" else texts.text("client.radar.label", {
				"class": texts.text(contact.blip.vessel_class),
				"registration": contact.blip.registration})
		var box := free_box(Rect2(at + Vector2(24, -14), Vector2(font.get_string_size(label,
				HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x, 30.0)), labels)
		labels.append(box)
		draw_line(at + Vector2(9, 0), box.position + Vector2(-4, 14), Color(HUD, 0.3), 1.0, true)
		draw_string(font, box.position + Vector2(0, 12), label,
				HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color(HUD, 0.8))
		draw_string(font, box.position + Vector2(0, 26), texts.text("client.mfd.unit.km",
				{"v": _grouped(contact.distance / 1000.0)}), HORIZONTAL_ALIGNMENT_LEFT, -1, 11,
				Color(HUD, 0.6))


## `box` moved down until it covers none of the `taken` ones.
static func free_box(box: Rect2, taken: Array[Rect2]) -> Rect2:
	for other: Rect2 in taken.duplicate():
		for each: Rect2 in taken:
			if box.intersects(each):
				box.position.y = each.end.y + 2.0
	return box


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
