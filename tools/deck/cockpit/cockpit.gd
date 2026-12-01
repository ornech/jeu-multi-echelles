extends Control
## Throwaway mock-up: the pilot's view. The windshield shows space from the position the flight data
## give, the three displays below are the MFD pages of tools/panel_test. The client computes here
## what the server would give in the game.

const FlightData := preload("res://mfd/flight_data.gd")
const Navigation := preload("res://mfd/navigation.gd")
const MfdUnit := preload("res://mfd/mfd_unit.gd")
const PanelButton := preload("res://panel_button.gd")
const BoardState := preload("res://mfd/board_state.gd")
const Layer := preload("res://layer.gd")

signal leave
## The mock-up control going to the next moment of the flight.
signal skip_asked

const SIZE := Vector2(1600, 900)
const VIEW_CENTRE := Vector2(800, 215)
const FOCAL := 1040.0
## World seconds by real second.
const SPEEDS := [1, 10, 60, 600]
## Screens of the three displays; six keys flank each side and the page keys run below.
const MFD_AT := [Rect2(81, 440, 390, 390), Rect2(605, 440, 390, 390), Rect2(1129, 440, 390, 390)]
const ALARM_AT := Rect2(600, 6, 400, 38)
## Master alarm lamp by alert level: word and colour.
const ALERTS := {BoardState.ALARM: ["ALARME", Color("ff4536")],
		BoardState.CAUTION: ["PRÉCAUTION", Color("ffae1f")],
		BoardState.ADVISORY: ["INFORMATION", Color("dfe6ec")]}
const MFD_PAGES := ["NAV", "PROP", "DATA"]
const ZOOMED := Rect2(370, 8, 860, 860)
## The camera never goes below this share of the Martian radius (the history places a station of
## Mars at the centre of the planet).
const LOWEST := 1.12
const HUD := Color("7ff0c8")
const FRAME := Color("161c23")
const EDGE := Color("55646f")

var data := FlightData.new()
var board := BoardState.new()
var message := ""
var vessel: Dictionary
var time_ms := 0.0
## How many times the time was moved by hand.
var jumps := 0
var playing := true
var speed_at := 1
## World seconds by real second imposed from outside (sleep, meal), or zero.
var time_rate := 0.0
var units: Array[MfdUnit] = []
## The avionics are fed: without them the displays go dark.
var powered := true
var _dark: Array[ColorRect] = []
var zoomed := -1
var _space: ShaderMaterial
var _glass: Node2D
var _dash: Node2D
var _fade: ColorRect
var _shade: ColorRect
var _yaw := 0.0
var _since_redraw := 0.0
var _elapsed := 0.0
var _own := {}
var _bodies := {}
var _play_button: Button
var _speed_button: Button


func _ready() -> void:
	size = SIZE
	var root := ProjectSettings.globalize_path("res://").simplify_path()
	message = data.load_files(
			root.path_join("../../data/astronomy/map_history.json").simplify_path(),
			root.path_join("../../data/astronomy/map_export.json").simplify_path())
	if message.is_empty():
		vessel = data.vessels[0]
		# A flight towards Mars, accelerating, with the planet ahead of the nose.
		go_to_share(0.36)
	_build_space()
	_glass = _layer(_paint_glass)
	_dash = _layer(_paint_dash)
	_shade = ColorRect.new()
	_shade.size = SIZE
	_shade.color = Color(0, 0, 0, 0.72)
	_shade.visible = false
	_build_screens()
	add_child(_shade)
	_build_toolbar()
	_fade = ColorRect.new()
	_fade.size = SIZE
	_fade.color = Color.BLACK
	_fade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_fade)
	_update_world(1.0)


## Jumps into the second flight of the history, `share` of the way through.
func go_to_share(share: float) -> void:
	if not message.is_empty():
		return
	var flight: Dictionary = vessel.vols[1]
	jump_to(lerpf(flight.depart_ms, flight.fin_ms, share))


## Moves the world time by hand.
func jump_to(to_ms: float) -> void:
	time_ms = to_ms
	jumps += 1
	board.reset()
	_own = {}
	_since_redraw = 1.0


## Called each time the character sits down.
func enter() -> void:
	_fade.color.a = 1.0
	_set_zoom(-1)


## Closes an enlarged display; false when there was none.
func close_zoom() -> bool:
	if zoomed < 0:
		return false
	_set_zoom(-1)
	return true


func date_text() -> String:
	return data.date_text(time_ms) if message.is_empty() else ""


## Whether the ship raises a true alarm.
func alarm() -> bool:
	return message.is_empty() and board.alerts(vessel, int(time_ms)).any(
			func(found: Array) -> bool: return found[0] == BoardState.ALARM)


## The flight goes on whether or not the pilot's post is occupied.
func _process(delta: float) -> void:
	for dark in _dark:
		dark.visible = not powered
	_elapsed += delta
	var rate: float = time_rate if time_rate > 0.0 else float(SPEEDS[speed_at]) if playing else 0.0
	if message.is_empty():
		time_ms = minf(time_ms + delta * 1000.0 * rate, data.end_ms)
	if not is_visible_in_tree():
		return
	_fade.color.a = move_toward(_fade.color.a, 0.0, delta * 2.6)
	_update_world(delta)
	_since_redraw += delta
	if _since_redraw >= 0.2:
		_since_redraw = 0.0
		for unit in units:
			unit.screen.time_ms = time_ms
			unit.screen.queue_redraw()
	_glass.queue_redraw()
	_dash.queue_redraw()


func _unhandled_input(event: InputEvent) -> void:
	if not is_visible_in_tree() or not event is InputEventKey or not event.pressed or event.echo:
		return
	match event.keycode:
		KEY_SPACE:
			_toggle_play()
		KEY_LEFT:
			_step_flight(-1)
		KEY_RIGHT:
			_step_flight(1)
		KEY_S:
			_next_speed()


# ---------------------------------------------------------------- world

## The windshield looks along the nose, and the nose follows the flight alone: along the thrust,
## kept as it was with the engines off.
func _wanted_yaw() -> float:
	var thrust: Vector2 = _own.thrust
	return thrust.angle() if thrust.length() > 0.001 else _yaw


func _destination() -> String:
	var index := maxi(FlightData.flight_index(vessel, int(time_ms)), 0)
	return data.places[int(vessel.vols[index].destination)]


func _update_world(delta: float) -> void:
	if not message.is_empty():
		return
	var index := maxi(FlightData.flight_index(vessel, int(time_ms)), 0)
	var first := _own.is_empty()
	_own = Navigation.ship(data, vessel.vols[index], time_ms).duplicate()
	var lowest := Navigation.radius(data, "mars") * LOWEST
	if _own.position.length() < lowest:
		var away: Vector2 = _own.position.normalized() if _own.position.length() > 1.0 \
				else Vector2.RIGHT
		_own.position = away * lowest
	for body: String in ["mars", "phobos", "deimos"]:
		_bodies[body] = Navigation.body_state(data, body, time_ms)
	# The turn at the flip is shown over a moment; a jump in time shows the attitude at once.
	_yaw = _wanted_yaw() if first else lerp_angle(_yaw, _wanted_yaw(), 1.0 - exp(-2.0 * delta))
	var forward := Vector3(cos(_yaw), sin(_yaw), 0.0)
	var right := Vector3(sin(_yaw), -cos(_yaw), 0.0)
	_space.set_shader_parameter("forward", forward)
	_space.set_shader_parameter("right", right)
	_space.set_shader_parameter("up", Vector3(0.0, 0.0, 1.0))
	var distances := Vector3.ZERO
	var at := 0
	for body: String in ["mars", "phobos", "deimos"]:
		var offset: Vector2 = _bodies[body].position - _own.position
		var distance := maxf(offset.length(), 1.0)
		var sine := minf(Navigation.radius(data, body) / distance, 0.99)
		# Standing on the destination: nothing to show of it.
		if distance < Navigation.radius(data, body) * 1.05:
			sine = 0.0
		var direction := offset / distance
		_space.set_shader_parameter(body, Vector4(direction.x, direction.y, 0.0, sine))
		distances[at] = distance / 1000.0
		at += 1
	_space.set_shader_parameter("distances", distances)


## Where a direction falls on the windshield; INF behind the pilot.
func _on_glass(direction: Vector3) -> Vector2:
	var forward: Vector3 = _space.get_shader_parameter("forward")
	var depth := direction.dot(forward)
	if depth <= 0.05:
		return Vector2.INF
	var right: Vector3 = _space.get_shader_parameter("right")
	var up: Vector3 = _space.get_shader_parameter("up")
	return VIEW_CENTRE + Vector2(direction.dot(right), -direction.dot(up)) * (FOCAL / depth)


# ---------------------------------------------------------------- build

func _build_space() -> void:
	var rect := ColorRect.new()
	rect.size = SIZE
	rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_space = ShaderMaterial.new()
	_space.shader = preload("res://cockpit/space.gdshader")
	_space.set_shader_parameter("screen_size", SIZE)
	_space.set_shader_parameter("view_centre", VIEW_CENTRE)
	_space.set_shader_parameter("focal", FOCAL)
	var surface := _mars_surface()
	_space.set_shader_parameter("mars_textured", surface != null)
	_space.set_shader_parameter("mars_map", surface)
	rect.material = _space
	add_child(rect)


## The map of Mars the system map names (tools/system_map/textures.json), or null when its file
## is not on this machine: the painted pattern then stays.
func _mars_surface() -> Texture2D:
	var catalog_directory := ProjectSettings.globalize_path("res://") \
			.path_join("../system_map").simplify_path()
	var catalog: Variant = JSON.parse_string(
			FileAccess.get_file_as_string(catalog_directory.path_join("textures.json")))
	if not catalog is Dictionary or not catalog.get("bodies", {}).has("mars"):
		return null
	var path: String = catalog_directory.path_join(catalog.directory) \
			.path_join(catalog.bodies.mars.file).simplify_path()
	if not FileAccess.file_exists(path):
		return null
	var image := Image.load_from_file(path)
	if image == null:
		return null
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)


func _layer(painter: Callable) -> Node2D:
	var node := Layer.new()
	node.painter = painter
	add_child(node)
	return node


func _build_screens() -> void:
	for i in MFD_AT.size():
		var unit := MfdUnit.new()
		unit.screen.data = data
		unit.screen.message = message
		unit.screen.board = board
		unit.screen.page = MFD_PAGES[i]
		unit.screen.vessel = vessel
		unit.screen.time_ms = time_ms
		unit.key_pressed.connect(_refresh_keys)
		unit.enlarge_asked.connect(func() -> void: _set_zoom(-1 if zoomed == i else i))
		add_child(unit)
		units.append(unit)
		var dark := ColorRect.new()
		dark.color = Color("030405")
		dark.visible = false
		dark.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		unit.screen.add_child(dark)
		_dark.append(dark)
	_set_zoom(-1)


## Presses a side key of a display.
func press(which: int, slot: int) -> void:
	units[which].press(slot)


## The sensors are shared: a key of one display may change the others.
func _refresh_keys() -> void:
	for unit in units:
		unit.refresh()


func _set_zoom(which: int) -> void:
	zoomed = which
	for i in units.size():
		units[i].visible = which < 0 or which == i
		units[i].place(ZOOMED if i == which else MFD_AT[i], 6.0 if i == which else 8.0)
	_shade.visible = which >= 0
	if which >= 0:
		move_child(_shade, -1)
		move_child(units[which], -1)
		if _fade != null:
			move_child(_fade, -1)
	_refresh_keys()


## Controls of the mock-up, not of the ship: they drive the replay of the history.
func _build_toolbar() -> void:
	var bar := HBoxContainer.new()
	bar.position = Vector2(500, 875)
	bar.size = Vector2(600, 22)
	bar.alignment = BoxContainer.ALIGNMENT_CENTER
	bar.add_theme_constant_override("separation", 6)
	add_child(bar)
	move_child(bar, _shade.get_index())
	var title := Label.new()
	title.text = "MAQUETTE · TEMPS "
	title.add_theme_font_size_override("font_size", 10)
	title.add_theme_color_override("font_color", Color("6c7985"))
	bar.add_child(title)
	PanelButton.make(bar, "◀ VOL", _step_flight.bind(-1))
	_play_button = PanelButton.make(bar, "PAUSE", _toggle_play)
	_speed_button = PanelButton.make(bar, "x%d" % SPEEDS[speed_at], _next_speed)
	PanelButton.make(bar, "VOL ▶", _step_flight.bind(1))
	PanelButton.make(bar, "PHASE ▶▶", func() -> void: skip_asked.emit())
	PanelButton.make(bar, "SE LEVER", func() -> void: leave.emit())
	for child: Control in bar.get_children():
		child.add_theme_font_size_override("font_size", 10)


func _toggle_play() -> void:
	playing = not playing
	_play_button.text = "PAUSE" if playing else "LECTURE"


func _next_speed() -> void:
	speed_at = (speed_at + 1) % SPEEDS.size()
	_speed_button.text = "x%d" % SPEEDS[speed_at]


## Goes to the departure of the flight before or after the one shown.
func _step_flight(by: int) -> void:
	if not message.is_empty():
		return
	var flights: Array = vessel.vols
	var index := clampi(FlightData.flight_index(vessel, int(time_ms)) + by, 0, flights.size() - 1)
	jump_to(flights[index].depart_ms)
	_refresh_keys()


# ---------------------------------------------------------------- symbology on the glass

func _paint_glass(c: CanvasItem) -> void:
	var font := ThemeDB.fallback_font
	var faint := Color(HUD, 0.55)
	# Boresight.
	c.draw_arc(VIEW_CENTRE, 9.0, 0.0, TAU, 32, faint, 1.2, true)
	for side: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP]:
		c.draw_line(VIEW_CENTRE + side * 14.0, VIEW_CENTRE + side * 30.0, faint, 1.2, true)
	if _own.is_empty():
		c.draw_string(font, Vector2(400, 60), message, HORIZONTAL_ALIGNMENT_CENTER, 800, 14,
				Color("ff7a7a"))
		return
	var destination := _destination()
	for body: String in ["mars", "phobos", "deimos"]:
		var offset: Vector2 = _bodies[body].position - _own.position
		var distance := offset.length()
		if distance < Navigation.radius(data, body) * 1.05:
			continue
		var direction := offset / distance
		var at := _on_glass(Vector3(direction.x, direction.y, 0.0))
		if at.x < 190.0 or at.x > SIZE.x - 190.0 or at.y < 66.0 or at.y > 390.0:
			if body == destination:
				var forward: Vector3 = _space.get_shader_parameter("forward")
				var turn := Vector2(forward.x, forward.y).angle_to(direction)
				var side := -signf(turn)
				var tip := Vector2(800.0 + side * 520.0, 215.0)
				c.draw_polyline(PackedVector2Array([tip + Vector2(-16 * side, -14), tip,
						tip + Vector2(-16 * side, 14)]), HUD, 2.5, true)
				var angle := absi(roundi(rad_to_deg(turn)))
				c.draw_string(font, tip + Vector2(-100, 34), "%s %s%d°" % [body.capitalize(),
						"derrière · " if angle > 90 else "", angle],
						HORIZONTAL_ALIGNMENT_CENTER, 200, 13, HUD)
			continue
		var colour := HUD if body == destination else faint
		var half := 16.0 if body == destination else 9.0
		for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]:
			var point := at + corner * half
			c.draw_polyline(PackedVector2Array([point - Vector2(corner.x * 7, 0), point,
					point - Vector2(0, corner.y * 7)]), colour, 1.6, true)
		c.draw_string(font, at + Vector2(half + 8, -4), body.capitalize(),
				HORIZONTAL_ALIGNMENT_LEFT, -1, 13, colour)
		c.draw_string(font, at + Vector2(half + 8, 13), "%s km" % _grouped(distance / 1000.0),
				HORIZONTAL_ALIGNMENT_LEFT, -1, 12, colour)


func _grouped(value: float) -> String:
	var text := str(roundi(value))
	var i := text.length() - 3
	while i > 0:
		text = text.insert(i, " ")
		i -= 3
	return text


# ---------------------------------------------------------------- canopy and console

func _shape(c: CanvasItem, points: PackedVector2Array, top: Color, bottom: Color) -> void:
	var low := INF
	var high := -INF
	for p in points:
		low = minf(low, p.y)
		high = maxf(high, p.y)
	var colours := PackedColorArray()
	for p in points:
		colours.append(top.lerp(bottom, (p.y - low) / maxf(high - low, 1.0)))
	c.draw_polygon(points, colours)
	var closed := points.duplicate()
	closed.append(points[0])
	c.draw_polyline(closed, Color("05080b"), 3.0, true)


func _paint_dash(c: CanvasItem) -> void:
	# Canopy: the beam that carries the alarm lamp, and two struts.
	_shape(c, PackedVector2Array([Vector2(0, 0), Vector2(1600, 0), Vector2(1600, 62),
			Vector2(1040, 50), Vector2(560, 50), Vector2(0, 62)]), Color("0b0f14"),
			Color("202932"))
	for mirror: float in [0.0, 1.0]:
		var flip := func(x: float, y: float) -> Vector2:
			return Vector2(x if mirror == 0.0 else 1600.0 - x, y)
		_shape(c, PackedVector2Array([flip.call(170, 57), flip.call(222, 56),
				flip.call(86, 410), flip.call(14, 410)]), Color("222b35"), Color("10151b"))
		c.draw_line(flip.call(219, 60), flip.call(85, 404), Color(EDGE, 0.8), 2.0, true)
	# Glare shield and console.
	var rim := PackedVector2Array([Vector2(0, 404), Vector2(360, 418), Vector2(1240, 418),
			Vector2(1600, 404)])
	var console := rim.duplicate()
	console.append(Vector2(1600, 900))
	console.append(Vector2(0, 900))
	_shape(c, console, Color("2b3540"), FRAME)
	c.draw_polyline(rim, Color("8fa2b0"), 2.0, true)
	var under := PackedVector2Array()
	for p in rim:
		under.append(p + Vector2(0, 8))
	c.draw_polyline(under, Color(0, 0, 0, 0.55), 6.0, true)
	# One housing for each display and its keys.
	for area: Rect2 in MFD_AT:
		_housing(c, area.grow_individual(MfdUnit.KEY.x + 13, 9, MfdUnit.KEY.x + 13, 40), 10)
		c.draw_rect(area.grow(3.0), Color("05080a"))
	_paint_alarm(c)


func _housing(c: CanvasItem, area: Rect2, corner: int) -> void:
	var style := StyleBoxFlat.new()
	style.bg_color = Color("0e1318")
	style.border_color = Color("48545f")
	style.set_border_width_all(2)
	style.set_corner_radius_all(corner)
	style.shadow_color = Color(0, 0, 0, 0.45)
	style.shadow_size = 10
	c.draw_style_box(style, area)


## The only lamp of the cockpit: dark until the ship has something to report.
func _paint_alarm(c: CanvasItem) -> void:
	var font := ThemeDB.fallback_font
	var found: Array = board.alerts(vessel, int(time_ms)) if message.is_empty() else []
	_housing(c, ALARM_AT, 7)
	var lens := ALARM_AT.grow(-5.0)
	if found.is_empty():
		c.draw_rect(lens, Color("21100f"))
		c.draw_string(font, Vector2(lens.position.x, lens.position.y + 20), "ALARME",
				HORIZONTAL_ALIGNMENT_CENTER, lens.size.x, 14, Color("5a3330"))
		return
	var level: Array = ALERTS[found[0][0]]
	var colour: Color = level[1]
	# A true alarm flashes; the lesser levels stay steady.
	if found[0][0] == BoardState.ALARM and fmod(_elapsed, 0.8) > 0.4:
		colour = colour.darkened(0.65)
	c.draw_rect(lens.grow(4.0), Color(colour, 0.22))
	c.draw_rect(lens, colour)
	var more := "" if found.size() == 1 else "  (+%d)" % (found.size() - 1)
	c.draw_string(font, Vector2(lens.position.x, lens.position.y + 20), "%s · %s%s" % [level[0],
			found[0][1], more], HORIZONTAL_ALIGNMENT_CENTER, lens.size.x, 14, Color("140a06"))
