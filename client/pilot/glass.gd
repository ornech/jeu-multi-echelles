extends Control
## What is drawn over the windshield (specs/noyau/mfd-pilote.md, 3.7), after the prototype
## (tools/deck/cockpit/cockpit.gd): the boresight, a bracket on each body with its name and
## distance, an arrow towards the destination body when it is out of the field.
## It shows symbols, parameters and values only: alerts are told by the dashboard and the MFDs. The
## vessels the radar sees are lights in their true direction, the nearest ones in a frame with their
## registration, class and distance. Each element is switched on or off from the dashboard.


const InstrumentFont := preload("res://pilot/instrument_font.gd")
const Figures := preload("res://pilot/figures.gd")
const SkyState := preload("res://pilot/sky_state.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")
const HudNav := preload("res://pilot/hud_nav.gd")
## What can be shown or hidden: the small NAV and the way to the destination, the other bodies, the
## vessels around, and the figures of our own.
const ELEMENTS := ["nav", "bodies", "traffic", "speed"]
## The characters, for a window 900 pixels high.
const FONT_SIZE := 16
const LINE := 23.0
const MAP := Vector2(230, 130)
## The width of the figures.
const COLUMN := 190.0
## Half the side of the room the aim at the centre keeps.
const AIM := 34.0
const HUD := Color("7ff0c8")
const DRIVE := Color("bfe0ff")

var texts: RefCounted
var sky: SkyState
var camera: Camera3D
## The last scene of the windshield (`SkyState.scene`).
var scene: Dictionary = {}
var radar: RadarPanel
## The "contacts" settings of pilote.json.
var contact_settings: Dictionary = {}
var shown: Dictionary[String, bool] = {"nav": true, "bodies": true, "traffic": true, "speed": true}
## The part of the glass clear of the cabin, whether the small NAV and the figures hold in it, and
## the scale of the drawing.
var clear := Rect2()
## The rise of the dashboard in the middle, that hides what is behind.
var sill := Rect2()
var figures := true
## At the turret: the vessels alone, seen as from the cockpit.
var manned := false
## Without a radar a vessel is a light, without mark nor name.
var radar_works := true
## The vessels the sight already marks, by registration.
var marked: Array[String] = []
var zoom := 1.0
## The room taken by the aim, then by each label written.
var _labels: Array[Rect2] = []


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(_delta: float) -> void:
	if is_visible_in_tree():
		queue_redraw()


func _draw() -> void:
	var font := InstrumentFont.PANEL
	var centre := size / 2.0
	if manned:
		_labels = [Rect2(centre, Vector2.ZERO).grow(AIM)]
		_paint_contacts(font)
		return
	var faint := Color(HUD, 0.55)
	draw_arc(centre, 9.0, 0.0, TAU, 32, faint, 1.2, true)
	for side: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP]:
		draw_line(centre + side * 14.0, centre + side * (AIM - 4.0), faint, 1.2, true)
	if camera == null or scene.is_empty():
		return
	# A windshield thinner than its own margins has no room for a mark.
	if minf(clear.size.x, clear.size.y) <= 48.0:
		return
	if figures:
		_paint_figures(font)
	# The aim at the centre keeps its room: a label of a mark there moves under it.
	_labels = [Rect2(centre, Vector2.ZERO).grow(AIM)]
	var destination := str(sky.pilot.get("flight", {}).get("to_body", ""))
	var margin := clear.grow(-24.0)
	var height := _height()
	for placed: Dictionary in scene.bodies:
		var point := Vector3(placed.offset.x, 0.0, -placed.offset.y)
		var mine: bool = placed.body == destination
		var at := place(camera, point)
		if not shown.bodies and not (mine and shown.nav):
			continue
		if sill.has_point(at):
			continue
		if not margin.has_point(at):
			if mine and shown.nav:
				_arrow(font, placed)
			continue
		var colour := HUD if mine else faint
		var half := 16.0 if mine else 9.0
		for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]:
			var tip := at + corner * half
			draw_polyline(PackedVector2Array([tip - Vector2(corner.x * 7, 0), tip,
					tip - Vector2(0, corner.y * 7)]), colour, 1.6, true)
		var body: String = texts.text(placed.body)
		var box := free_box(Rect2(at + Vector2(half + 8, -2 - height), Vector2(font.get_string_size(body,
				HORIZONTAL_ALIGNMENT_LEFT, -1, height).x, height * 2.4)), _labels, clear.end.y)
		_labels.append(box)
		_write(font, box.position + Vector2(0, height), body, colour)
		_write(font, box.position + Vector2(0, height * 2.2), Figures.kilometres(texts, placed.distance),
				colour)
	_paint_contacts(font)


func _height() -> int:
	return roundi(FONT_SIZE * zoom)


## Letters with a dark edge, to be read over a bright ground.
func _write(font: Font, at: Vector2, words: String, colour: Color) -> void:
	draw_string_outline(font, at, words, HORIZONTAL_ALIGNMENT_LEFT, -1, _height(), 4,
			Color(0.02, 0.03, 0.04, 0.7))
	draw_string(font, at, words, HORIZONTAL_ALIGNMENT_LEFT, -1, _height(), colour)


## The small NAV at the bottom left, the speed at the bottom right.
func _paint_figures(font: Font) -> void:
	var time := sky.world_ms(Time.get_ticks_msec())
	var line := LINE * zoom
	if shown.speed:
		var lines := HudNav.motion(sky, texts, time)
		_paint_lines(font, Vector2(clear.end.x - COLUMN * zoom,
				_foot(clear.end.x - COLUMN * zoom) - lines.size() * line), lines)
	var nav := HudNav.read(sky, texts, time) if shown.nav else {}
	if nav.is_empty():
		return
	var at := Vector2(clear.position.x, _foot(clear.position.x + COLUMN * zoom) - (nav.lines.size() + 1) * line)
	HudNav.paint(self, Rect2(at - Vector2(0.0, (MAP.y + 20.0) * zoom), MAP * zoom), sky, time, HUD)
	_write(font, at + Vector2(0.0, line * 0.7), nav.to, HudNav.MARK)
	_paint_lines(font, at + Vector2(0.0, line), nav.lines)


## Where figures reaching `x` end: at the dashboard, or above its rise when they would meet it.
func _foot(x: float) -> float:
	return sill.position.y if sill.has_point(Vector2(x, sill.position.y)) else clear.end.y


## Lines of a parameter and its value, from `at` down.
func _paint_lines(font: Font, at: Vector2, lines: Array) -> void:
	var y := at.y + LINE * zoom * 0.7
	for line: Array in lines:
		_write(font, Vector2(at.x, y), line[0], Color(HUD, 0.85))
		_write(font, Vector2(at.x + 78.0 * zoom, y), line[1], HUD)
		y += LINE * zoom


## The vessels of the last radar image seen through the windshield at `now_ms`, nearest first:
## the blip, its direction in the plane, the way it is seen, and its distance in metres. A vessel
## behind a body is not seen. The world is a plane: for the eye, each vessel keeps a gap of its own
## around its direction, that goes as it comes near.
func contacts(now_ms: int) -> Array[Dictionary]:
	var seen: Array[Dictionary] = []
	if radar == null or radar.state != "on":
		return seen
	for blip: Dictionary in radar.blips:
		if blip.group == 0:
			continue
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


## Whether `contact` is drawn on the windshield: near enough or chosen; on a conflicting course, even
## when the traffic is switched off.
func is_drawn(contact: Dictionary) -> bool:
	if radar.level_of(contact.blip) > 0:
		return true
	return shown.traffic and (light_of(contact.distance) > 0.0 \
			or not radar.chosen.is_empty() and contact.blip.registration == radar.chosen)


func _hidden(way: Vector3, distance: float) -> bool:
	for placed: Dictionary in scene.get("bodies", []):
		var offset := Vector3(placed.offset.x, 0.0, -placed.offset.y)
		if distance > float(placed.distance) and way.dot(offset) > 0.0 \
				and way.cross(offset).length() < float(placed.radius):
			return true
	return false


func _paint_contacts(font: Font) -> void:
	var margin := clear.grow(-16.0)
	var height := _height()
	var framed := 0
	var seen := contacts(Time.get_ticks_msec()).filter(is_drawn)
	# Those on a conflicting course are framed before the nearest ones.
	var pressing := seen.filter(func(contact: Dictionary) -> bool:
			return radar.level_of(contact.blip) > 0)
	for contact: Dictionary in pressing + seen.filter(func(contact: Dictionary) -> bool:
			return radar.level_of(contact.blip) == 0):
		var at := place(camera, contact.way)
		if not margin.has_point(at) or sill.has_point(at):
			continue
		var light := light_of(contact.distance)
		if light > 0.0:
			draw_circle(at, 2.0 + 3.0 * light, Color(DRIVE, 0.3 * light), true, -1.0, true)
			draw_circle(at, 1.0 + light, Color(DRIVE, light), true, -1.0, true)
		if framed >= int(contact_settings.framed) or not radar_works \
				or contact.blip.registration in marked:
			continue
		framed += 1
		var danger := radar.level_of(contact.blip)
		var colour := RadarPanel.level_colour(danger) if danger > 0 else HUD
		var arm := 16.0 if danger > 0 else 9.0
		draw_polyline(PackedVector2Array([at + Vector2(0, -arm), at + Vector2(arm, 0),
				at + Vector2(0, arm), at + Vector2(-arm, 0), at + Vector2(0, -arm)]),
				Color(colour, 0.7 if danger == 0 else 1.0), 1.2 if danger == 0 else 2.5, true)
		var label: String = texts.text("client.radar.echo") \
				if contact.blip.registration == "" else texts.text("client.radar.label", {
				"class": texts.text(contact.blip.vessel_class),
				"registration": radar.name_of(contact.blip)})
		var box := free_box(Rect2(at + Vector2(24, -height), Vector2(font.get_string_size(label,
				HORIZONTAL_ALIGNMENT_LEFT, -1, height).x, height * 2.4)), _labels, clear.end.y)
		_labels.append(box)
		draw_line(at + Vector2(arm, 0), box.position + Vector2(-4, height), Color(colour, 0.3), 1.0, true)
		_write(font, box.position + Vector2(0, height), label, Color(colour, 0.8 if danger == 0 else 1.0))
		_write(font, box.position + Vector2(0, height * 2.2), Figures.kilometres(texts, contact.distance),
				Color(colour, 0.6 if danger == 0 else 1.0))


## `box` moved down until it covers none of the `taken` ones, or up when it would pass `foot`.
static func free_box(box: Rect2, taken: Array[Rect2], foot: float) -> Rect2:
	for down: bool in [true, false]:
		var found := box
		for other: Rect2 in taken:
			for each: Rect2 in taken:
				if found.intersects(each):
					found.position.y = each.end.y + 2.0 if down else each.position.y - found.size.y - 2.0
		if found.end.y <= foot:
			return found
		box.position.y = minf(box.position.y, foot - box.size.y)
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
	var tip := Vector2(size.x / 2.0 + side * (clear.size.x / 2.0 - 30.0), size.y / 2.0)
	draw_polyline(PackedVector2Array([tip + Vector2(-16 * side, -14), tip,
			tip + Vector2(-16 * side, 14)]), HUD, 2.5, true)
	var angle := absi(roundi(rad_to_deg(turn)))
	var words: String = texts.text("client.mfd.glass.turn" if angle <= 90
			else "client.mfd.glass.turn_behind", {"body": texts.text(placed.body), "angle": angle})
	var wide := font.get_string_size(words, HORIZONTAL_ALIGNMENT_LEFT, -1, _height()).x
	_write(font, Vector2(clampf(tip.x - wide / 2.0, clear.position.x, clear.end.x - wide),
			tip.y + 22.0 + _height()), words, HUD)
