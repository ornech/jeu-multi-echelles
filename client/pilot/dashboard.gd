extends Control
## The dashboard under the windshield (specs/noyau/vue-pilote.md, 3.5), when the pilot looks outside:
## the alerts and their lamp, the switches of what the windshield shows, the thrust lever with the key
## of the autopilot, the jump lever and the key that turns the eyes to the MFDs. When the pilot looks at the MFDs, the lamp and that key
## alone stay, on each side of the windshield.

signal gaze_asked
## A switch was pressed: the element of the windshield, one of `Glass.ELEMENTS`.
signal element_switched(element: String)
## The autopilot is wanted back.
signal auto_asked

const Glass := preload("res://pilot/glass.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")
const AlertStrip := preload("res://pilot/mfd/alert_strip.gd")
const AlarmLamp := preload("res://pilot/mfd/alarm_lamp.gd")
const ThrottleControl := preload("res://pilot/throttle_control.gd")
const JumpLever := preload("res://pilot/jump_lever.gd")
const Metal := preload("res://pilot/metal.gd")

## The size of the dashboard for a window 900 pixels high.
const ROOM := Vector2(1350, 184)
const GAP := 28.0
const STRIP := Vector2(620, 62)
const LAMP := Vector2(112, 50)
const THROTTLE := 290.0
const LEVER := 380.0

var strip: AlertStrip
var lamp: AlarmLamp
var throttle := ThrottleControl.new()
## Gives the thrust back to the autopilot; lit while it flies.
var auto_key: Button
var jump_lever: JumpLever
var gaze_key: Button
## The switch of each element of the windshield.
var switches: Dictionary[String, Button] = {}
var _titles: Array[Label] = []
## The plates under the instruments; the jump lever has the last one, banded black and yellow.
var _plates: Array[Rect2] = []
var _zoom := 1.0
var _words: RefCounted
var _autopilot := false


func _init(texts: RefCounted) -> void:
	_words = texts
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	strip = AlertStrip.new(texts)
	add_child(strip)
	lamp = AlarmLamp.new(texts)
	add_child(lamp)
	for element: String in Glass.ELEMENTS:
		switches[element] = PanelButton.make(self, texts.text("client.pilot.hud." + element),
				element_switched.emit.bind(element))
	throttle.labels = [texts.text("client.pilot.throttle.back"),
			texts.text("client.pilot.throttle.idle"), texts.text("client.pilot.throttle.ahead")]
	add_child(throttle)
	auto_key = PanelButton.make(self, texts.text("client.pilot.throttle.auto"), auto_asked.emit)
	jump_lever = JumpLever.new(texts)
	add_child(jump_lever)
	gaze_key = PanelButton.make(self, "", gaze_asked.emit)
	for name: String in ["client.pilot.hud.title", "client.pilot.throttle.title"]:
		var title := Label.new()
		title.text = texts.text(name)
		title.add_theme_color_override("font_color", Color("7f9aab"))
		title.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		add_child(title)
		_titles.append(title)


## Lights the switches of the elements shown.
func show_elements(shown: Dictionary[String, bool]) -> void:
	for element in switches:
		PanelButton.style(switches[element], shown[element])


## Lights the key of the autopilot while it flies the vessel.
func show_autopilot(flying: bool) -> void:
	if flying != _autopilot:
		_autopilot = flying
		PanelButton.style(auto_key, flying)


## The dashboard from the height `top` of the view down, `zoom` times its size.
func place_outside(top: float, zoom: float) -> void:
	_show_all(true)
	_zoom = zoom
	gaze_key.text = _words.text("client.pilot.gaze.board")
	var middle := size.x / 2.0
	var together := (STRIP.x + 16.0 + LAMP.x) * zoom
	strip.position = Vector2(middle - together / 2.0, top + 10.0 * zoom)
	strip.size = STRIP * zoom
	lamp.size = LAMP * zoom
	lamp.position = Vector2(middle + together / 2.0 - lamp.size.x, top + 16.0 * zoom)
	var key := PanelButton.KEY * zoom
	var gap := 6.0 * zoom
	var line := top + 86.0 * zoom
	var under := line + 30.0 * zoom
	var group := switches.size() * key.x + (switches.size() - 1) * gap
	var x := middle - (group + (THROTTLE + LEVER + 3.0 * GAP) * zoom + gap
			+ 2.0 * key.x) / 2.0
	_plates.clear()
	_place_title(0, Vector2(x, line), zoom)
	_plate(x, group, line, zoom)
	for element in switches:
		PanelButton.fit(switches[element], zoom)
		switches[element].position = Vector2(x, under)
		x += key.x + gap
	x += GAP * zoom - gap
	_place_title(1, Vector2(x, line), zoom)
	_plate(x, THROTTLE * zoom + gap + key.x, line, zoom)
	throttle.zoom = zoom
	throttle.position = Vector2(x, line + 20.0 * zoom)
	throttle.size = Vector2(THROTTLE, 66.0) * zoom
	x += THROTTLE * zoom + gap
	PanelButton.fit(auto_key, zoom)
	auto_key.position = Vector2(x, under)
	x += key.x + GAP * zoom
	_plate(x, LEVER * zoom, line, zoom)
	jump_lever.position = Vector2(x, line)
	jump_lever.size = Vector2(LEVER, 82.0) * zoom
	jump_lever.place(zoom)
	x += (LEVER + GAP) * zoom
	PanelButton.fit(gaze_key, zoom)
	gaze_key.position = Vector2(x, under)
	queue_redraw()


## The lamp and the key alone, on each side of a windshield `height` high.
func place_board(height: float, zoom: float) -> void:
	_show_all(false)
	_zoom = zoom
	_plates.clear()
	gaze_key.text = _words.text("client.pilot.gaze.outside")
	PanelButton.fit(gaze_key, zoom)
	lamp.size = PanelButton.KEY * zoom
	var y := (height - lamp.size.y) / 2.0
	lamp.position = Vector2(12.0 * zoom, y)
	gaze_key.position = Vector2(size.x - gaze_key.size.x - 12.0 * zoom, y)
	queue_redraw()


func _show_all(all: bool) -> void:
	for part: Control in [strip, throttle, auto_key, jump_lever]:
		part.visible = all
	for title in _titles:
		title.visible = all
	for element in switches:
		switches[element].visible = all


func _place_title(index: int, at: Vector2, zoom: float) -> void:
	_titles[index].add_theme_font_size_override("font_size", roundi(PanelButton.FONT_SIZE * zoom))
	_titles[index].position = at
	_titles[index].size = Vector2(100.0, 24.0) * zoom


func _plate(x: float, width: float, line: float, zoom: float) -> void:
	_plates.append(Rect2(x - 10.0 * zoom, line - 4.0 * zoom, width + 20.0 * zoom, 92.0 * zoom))


func _draw() -> void:
	Metal.wear(self, _zoom, 40.0)
	if _plates.is_empty():
		return
	Metal.plate(self, Rect2(strip.position, strip.size).merge(Rect2(lamp.position, lamp.size)).grow(
			9.0 * _zoom), _zoom, Metal.FACE, false)
	Metal.hollow(self, Rect2(strip.position, strip.size).grow(3.0 * _zoom), _zoom)
	for plate in _plates:
		Metal.plate(self, plate, _zoom, Metal.LIGHT, false)
	var last := _plates[-1]
	Metal.hazard(self, Rect2(last.position + Vector2(10.0, -7.0) * _zoom,
			Vector2(last.size.x - 20.0 * _zoom, 7.0 * _zoom)), _zoom)
