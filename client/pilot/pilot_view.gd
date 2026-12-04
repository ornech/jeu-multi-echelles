extends Control
## The pilot view (specs/noyau/vue-pilote.md, section 3.5), opened by E at the console of the
## bridge: the windshield above, with its symbols and alarm lamp, three MFDs below, laid out as in
## the prototype (tools/deck/cockpit/cockpit.gd). The MFDs follow specs/noyau/mfd-pilote.md. It
## writes nothing in the world and sends no request: every value comes from the pushed messages.

signal closed
## DÉPART was pressed on a PLAN page (specs/noyau/ordre-de-depart.md, 3.4).
signal depart_asked(to: String, acceleration_mm_s2: int)

const SETTINGS := "res://data/pilote.json"
const SkyState := preload("res://pilot/sky_state.gd")
const Windshield := preload("res://pilot/windshield.gd")
const Glass := preload("res://pilot/glass.gd")
const MfdUnit := preload("res://pilot/mfd/mfd_unit.gd")
const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const PanelRegistry := preload("res://scripts/panel_registry.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")

## The share of the height given to the windshield.
const GLASS := 0.46
const FRAME := Color("161c23")

var texts: RefCounted
var settings: Dictionary
var sky := SkyState.new()
var windshield: Windshield
var glass := Glass.new()
var units: Array[MfdUnit] = []
var radar: RadarPanel
var hint := Label.new()
## The MFD shown enlarged, or -1.
var zoomed := -1
var _shade := ColorRect.new()


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	var back := ColorRect.new()
	back.color = FRAME
	add_child(back)
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	windshield = Windshield.new(settings)
	add_child(windshield)
	glass.texts = texts
	glass.sky = sky
	glass.camera = windshield.camera
	add_child(glass)
	radar = PanelRegistry.PANELS["radar"].instantiate()
	radar.texts = texts
	_shade.color = Color(0, 0, 0, 0.72)
	_shade.visible = false
	add_child(_shade)
	for first: String in settings.pages:
		var unit := MfdUnit.new(settings.page_keys, texts)
		unit.screen.sky = sky
		unit.screen.settings = settings
		unit.page_chosen.connect(show_page.bind(units.size()))
		unit.enlarge_asked.connect(_enlarge.bind(units.size()))
		unit.screen.depart_asked.connect(depart_asked.emit)
		add_child(unit)
		units.append(unit)
		show_page(first, units.size() - 1)
	hint.text = texts.text("client.aboard.close_screens")
	hint.add_theme_color_override("font_color", Color("#7f9aab"))
	add_child(hint)
	resized.connect(_lay_out)


func _ready() -> void:
	_lay_out()


## The windshield on the upper part, the three MFDs side by side below, each a square; an
## enlarged MFD in the middle, over the rest darkened.
func _lay_out() -> void:
	var upper := Rect2(0, 0, size.x, size.y * GLASS)
	for part: Control in [windshield, glass]:
		part.position = upper.position
		part.size = upper.size
	hint.position = Vector2(12, 8)
	_shade.position = Vector2.ZERO
	_shade.size = size
	var lower := size.y - upper.end.y
	var side := minf(lower - MfdUnit.BAR - 32.0, size.x / 3.0 - 2.0 * (MfdUnit.KEY.x + 24.0))
	side = maxf(side, 40.0)
	for index in units.size():
		var unit := units[index]
		unit.size = size
		unit.visible = zoomed < 0 or zoomed == index
		if index == zoomed:
			var large := maxf(minf(size.y - MfdUnit.BAR - 40.0, size.x - 4.0 * MfdUnit.KEY.x), 40.0)
			unit.place(Rect2((size.x - large) / 2.0, 8.0, large, large), 6.0)
		else:
			var middle := size.x * (index + 0.5) / units.size()
			unit.place(Rect2(middle - side / 2.0, upper.end.y + 12.0, side, side))
	_shade.visible = zoomed >= 0
	if zoomed >= 0:
		move_child(_shade, -1)
		move_child(units[zoomed], -1)
	_refresh_keys()


## Enlarges the MFD `index`, or gives it back its place.
func _enlarge(index: int) -> void:
	zoomed = -1 if zoomed == index else index
	_lay_out()


## Gives back its place to an enlarged MFD; false when none was.
func close_zoom() -> bool:
	if zoomed < 0:
		return false
	_enlarge(zoomed)
	return true


## Shows `page` on the MFD `index`. RADAR moves the radar panel onto that screen.
func show_page(page: String, index: int) -> void:
	var screen := units[index].screen
	if radar.get_parent() != null and (page == MfdScreen.RADAR or radar.get_parent() == screen):
		var holder: MfdScreen = radar.get_parent()
		holder.remove_child(radar)
		holder.radar = null
		if holder != screen:
			holder.page = "nav"
	screen.page = page
	screen.typing = false
	if page == MfdScreen.RADAR:
		screen.radar = radar
		screen.add_child(radar)
		radar.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_refresh_keys()


func _refresh_keys() -> void:
	for unit in units:
		unit.refresh()


## A key of the keyboard: true when a PLAN search being typed took it (Escape and E included).
func take_key(event: InputEventKey) -> bool:
	for unit in units:
		if unit.screen.typing:
			unit.screen.type_key(event)
			unit.refresh()
			return true
	return false


## The answer to an order, shown on every PLAN page.
func depart_result(answer: Dictionary) -> void:
	for unit in units:
		unit.screen.answer = answer
		unit.refresh()


func take_sky(message: Dictionary) -> void:
	sky.take_sky(message)


## A `pilot` message: kept; `unavailable` while the view is open closes it.
func take_pilot(message: Dictionary, now_ms: int) -> void:
	sky.take_pilot(message, now_ms)
	if message.get("state") != "on" and visible:
		closed.emit()


## The agent has ended: the time stops at the last message, the MFDs say so.
func end() -> void:
	sky.stopped = true
	for unit in units:
		unit.screen.ended = true
	radar.end()


func _process(_delta: float) -> void:
	if visible and sky.on():
		glass.scene = windshield.show_sky(sky, Time.get_ticks_msec())
