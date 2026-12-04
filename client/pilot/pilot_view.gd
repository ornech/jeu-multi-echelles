extends Control
## The pilot view (specs/noyau/vue-pilote.md, section 3.5), opened by E at the console of the
## bridge: the windshield above, three MFDs below, laid out as in the prototype
## (tools/deck/cockpit/cockpit.gd). It writes nothing in the world and sends no request: the
## pages of the right MFD are asked to the client by `page_asked`.

signal page_asked(page: String)
signal closed

const SETTINGS := "res://data/pilote.json"
const SkyState := preload("res://pilot/sky_state.gd")
const Windshield := preload("res://pilot/windshield.gd")
const MfdUnit := preload("res://pilot/mfd_unit.gd")
const NavPage := preload("res://pilot/nav_page.gd")
const PanelHost := preload("res://scripts/panel_host.gd")
const PanelRegistry := preload("res://scripts/panel_registry.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")

## The share of the height given to the windshield.
const GLASS := 0.46
const FRAME := Color("161c23")

var texts: RefCounted
var settings: Dictionary
var sky := SkyState.new()
var windshield: Windshield
var units: Array[MfdUnit] = []
var nav := NavPage.new()
var radar: RadarPanel
var host := PanelHost.new()
var hint := Label.new()


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	var back := ColorRect.new()
	back.color = FRAME
	add_child(back)
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	windshield = Windshield.new(settings)
	add_child(windshield)
	nav.sky = sky
	nav.texts = texts
	nav.settings = settings
	radar = PanelRegistry.PANELS["radar"].instantiate()
	radar.texts = texts
	host.texts = texts
	for pages: Array in settings.pages:
		var unit := MfdUnit.new(pages, texts)
		unit.page_chosen.connect(show_page.bind(units.size()))
		add_child(unit)
		units.append(unit)
	hint.text = texts.text("client.aboard.close_screens")
	hint.add_theme_color_override("font_color", Color("#7f9aab"))
	add_child(hint)
	for index in units.size():
		show_page(units[index].pages[0], index)
	resized.connect(_lay_out)


func _ready() -> void:
	_lay_out()


## The windshield on the upper part, the three MFDs side by side below, each a square.
func _lay_out() -> void:
	var glass := Rect2(0, 0, size.x, size.y * GLASS)
	windshield.position = glass.position
	windshield.size = glass.size
	hint.position = Vector2(12, 8)
	var lower := size.y - glass.end.y
	var side := minf(lower - MfdUnit.BAR - 40.0, size.x / 3.0 - 2.0 * (MfdUnit.KEY.x + 24.0))
	side = maxf(side, 40.0)
	for index in units.size():
		var middle := size.x * (index + 0.5) / units.size()
		units[index].size = size
		units[index].place(Rect2(middle - side / 2.0, glass.end.y + 16.0, side, side))


## Shows `page` on the MFD `index`. NAV and RADAR are drawn here; the other pages are views,
## asked by `page_asked` and shown by `host`.
func show_page(page: String, index: int) -> void:
	var unit := units[index]
	match page:
		"nav":
			_move(nav, unit, page)
		"radar":
			_move(radar, unit, page)
			var entries := {}
			for at in radar.scales.size():
				entries[at] = [texts.text("client.pilot.scale_key", {"km": int(radar.scales[at])}),
						radar.set_scale_index.bind(at)]
			unit.set_keys(entries)
		_:
			_move(host, unit, page)
			page_asked.emit(page)


## Moves `content` to the screen of `unit` without freeing it.
func _move(content: Control, unit: MfdUnit, page: String) -> void:
	for other in units:
		if other != unit and other.screen.get_children().has(content):
			other.screen.remove_child(content)
			other.page = ""
	if content.get_parent() == unit.screen:
		unit.screen.remove_child(content)
	for child in unit.screen.get_children().slice(1):
		unit.screen.remove_child(child)
	unit.show_page(page, content)


## Asks again the view of each MFD showing one: what it shows may have changed.
func refresh_views() -> void:
	for unit in units:
		if not unit.page in ["nav", "radar"]:
			page_asked.emit(unit.page)


func take_sky(message: Dictionary) -> void:
	sky.take_sky(message)


## A `pilot` message: kept; `unavailable` while the view is open closes it.
func take_pilot(message: Dictionary, now_ms: int) -> void:
	sky.take_pilot(message, now_ms)
	if message.get("state") != "on" and visible:
		closed.emit()


## The agent has ended: the time stops at the last message, the MFDs say so.
func end() -> void:
	nav.ended = true
	sky.stopped = true
	radar.end()


func _process(_delta: float) -> void:
	if visible and sky.on():
		windshield.show_sky(sky, Time.get_ticks_msec())
