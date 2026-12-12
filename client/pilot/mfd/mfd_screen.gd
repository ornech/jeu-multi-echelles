extends Control
## The screen of an MFD and what its pages share (specs/noyau/mfd-pilote.md, 3.2), after the
## prototype (tools/deck/mfd/mfd_screen.gd). Layout and colours after the MFDs of Orbiter (MIT
## licence, (c) 2000-2026 Martin Schweiger). The keys on both sides of the screen set what the
## page shows. Every value of the world comes from the messages the sky state keeps.

const SkyState := preload("res://pilot/sky_state.gd")
const NavPage := preload("res://pilot/mfd/nav_page.gd")
const PropPage := preload("res://pilot/mfd/prop_page.gd")
const DataPage := preload("res://pilot/mfd/data_page.gd")
const CommPage := preload("res://pilot/mfd/comm_page.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const ProgPage := preload("res://pilot/mfd/prog_page.gd")
const CargoPage := preload("res://pilot/mfd/cargo_page.gd")

## DÉPART was pressed on PLAN (specs/noyau/ordre-de-depart.md, 3.4): the station and the step.
signal depart_asked(to: String, acceleration_mm_s2: int)

## The pages drawn here; RADAR is a panel the pilot view puts on the screen.
const PAGES := {"nav": NavPage, "prop": PropPage, "data": DataPage, "comm": CommPage,
		"plan": PlanPage, "prog": ProgPage, "cargo": CargoPage}
const RADAR := "radar"
## Side of the screen in drawing units; the control scales it.
const SIDE := 600.0
const LINE := 18.0
const FONT_SIZE := 14
const SMALL_SIZE := 11
const GREEN := Color8(0, 255, 0)
const GREEN_DIM := Color8(0, 128, 0)
const YELLOW := Color8(255, 255, 0)
const GREY := Color8(224, 224, 224)
const GREY_DIM := Color8(144, 144, 144)
const RED := Color8(255, 96, 96)
const AMBER := Color8(255, 176, 0)
## Installed families, the first found kept.
const FAMILIES := ["DejaVu Sans Mono", "Liberation Mono", "Ubuntu Mono", "Noto Mono",
		"Courier 10 Pitch", "FreeMono"]

var sky: SkyState
## The aboard view whose cargo the CARGO page shows (one source for the hold).
var aboard: Object
var texts: RefCounted
var settings: Dictionary
var page := "nav"
var subject := ""
## The radar panel, while RADAR is shown.
var radar: Control
## The agent has ended: the screen keeps its last image and says so.
var ended := false
## What the side keys set, page by page.
var view := 0
var map_zoom := 1.0
var show_vectors := true
var show_orbits := true
var acceleration_in_g := true
var flow_in_kg_s := false
var brightness := 1.0
## PLAN: the search typed, whether the keyboard goes to it, the station chosen in the list, the
## step set (-1 until a key sets it) and the last answer to an order.
var search := ""
var typing := false
var choice := 0
var step := -1
var answer: Dictionary = {}
var font: Font
## The texts of the last image, in the order drawn.
var drawn := PackedStringArray()


func _init() -> void:
	var installed := OS.get_system_fonts()
	font = ThemeDB.fallback_font
	for family: String in FAMILIES:
		if family in installed:
			var system := SystemFont.new()
			system.font_names = PackedStringArray([family])
			# Sharp at any size of the screen.
			system.multichannel_signed_distance_field = true
			font = system
			break


func _process(_delta: float) -> void:
	if is_visible_in_tree() and page != RADAR:
		queue_redraw()


## The world time shown.
func time_ms() -> float:
	return sky.world_ms(Time.get_ticks_msec())


## A display text of the MFDs.
func t(key: String, params: Dictionary = {}) -> String:
	return texts.text("client.mfd." + key, params)


## The vessel block of the last `pilot` message, or empty.
func vessel() -> Dictionary:
	return sky.operational(subject).get("vessel", {})


func _draw() -> void:
	drawn.clear()
	if page == RADAR or sky == null:
		return
	draw_set_transform(_origin(), 0.0, Vector2(_scale(), _scale()))
	draw_rect(Rect2(0, 0, SIDE, SIDE), Color.BLACK)
	text(8, 18, t("header", {"page": texts.text("client.pilot.page." + page),
			"name": vessel().get("name", "")}), GREY)
	right(SIDE - 8, 18, clock(time_ms()), GREY)
	if ended:
		text(8, 56, texts.text("client.feed_ended"), RED)
	if not sky.on():
		text(8, 38, texts.text("client.pilot.waiting"), YELLOW)
		return
	PAGES[page].paint(self)


## The side keys of the page shown, six on the left then six on the right:
## slot -> [label, lit, action]. `lit` tells whether a setting is on, and is null for a key that
## only acts or changes a unit. A slot without entry is a blank key.
func keys() -> Dictionary:
	var found := {
		5: [t("key.dim"), null, _dim.bind(-0.15)],
		11: [t("key.brighten"), null, _dim.bind(0.15)],
	}
	match page:
		"nav":
			for at in NavPage.VIEWS.size():
				found[at] = [t("key." + NavPage.VIEWS[at]), view == at, _view.bind(at)]
			found[3] = [t("key.zoom_in"), null, _magnify.bind(1.5)]
			found[4] = [t("key.zoom_out"), null, _magnify.bind(1.0 / 1.5)]
			found[6] = [t("key.vectors"), show_vectors, _flip.bind("show_vectors")]
			found[7] = [t("key.orbits"), show_orbits, _flip.bind("show_orbits")]
		"prop":
			found[0] = [t("key.acceleration", {"unit": t("unit.g" if acceleration_in_g
					else "unit.m_s2")}), null, _flip.bind("acceleration_in_g")]
			found[1] = [t("key.flow", {"unit": t("unit.kg_s_short" if flow_in_kg_s
					else "unit.pct")}), null, _flip.bind("flow_in_kg_s")]
		"plan":
			found[0] = [t("key.search"), typing, _type]
			found[1] = [t("key.previous"), null, _choose.bind(-1)]
			found[2] = [t("key.next"), null, _choose.bind(1)]
			found[6] = [t("key.slower"), null, _step.bind(-1)]
			found[7] = [t("key.faster"), null, _step.bind(1)]
			if PlanPage.can_depart(self):
				found[8] = [t("key.depart"), null, _depart]
		RADAR:
			if radar != null:
				found[0] = [t("key.range", {"km": int(radar.scales[radar.scale_index])}), null,
						radar.next_scale]
				found[1] = [t("key.labels", {"shown": t("radar.labels.%d" % radar.labels)}), null,
						radar.next_labels]
	return found


func press(slot: int) -> void:
	var found := keys()
	if found.has(slot):
		(found[slot][2] as Callable).call()
		queue_redraw()


func _view(which: int) -> void:
	view = which
	map_zoom = 1.0


func _magnify(by: float) -> void:
	map_zoom = clampf(map_zoom * by, 1.0 / 1.5 ** 2, 1.5 ** 6)


func _type() -> void:
	typing = not typing


## A key typed while the search is open: true when the search took it.
func type_key(event: InputEventKey) -> bool:
	if not typing:
		return false
	match event.keycode:
		KEY_ENTER, KEY_KP_ENTER, KEY_ESCAPE:
			typing = false
		KEY_BACKSPACE:
			search = search.left(-1)
			choice = 0
		_:
			if event.unicode >= 32:
				search += char(event.unicode)
				choice = 0
	queue_redraw()
	return true


func _choose(by: int) -> void:
	var found := PlanPage.matches(self)
	if not found.is_empty():
		choice = clampi(choice + by, 0, found.size() - 1)


func _step(by: int) -> void:
	var permitted := PlanPage.steps(self)
	if not permitted.is_empty():
		step = clampi(PlanPage.step_index(self) + by, 0, permitted.size() - 1)


func _depart() -> void:
	answer = {}
	depart_asked.emit(str(PlanPage.chosen(self).name), PlanPage.acceleration(self))


func _flip(property: String) -> void:
	set(property, not get(property))


## Brightness of the screen and of what it shows.
func _dim(by: float) -> void:
	brightness = clampf(brightness + by, 0.4, 1.0)
	modulate = Color(brightness, brightness, brightness)


## A world time as day and hour.
func clock(at_ms: float) -> String:
	var seconds := int(maxf(at_ms, 0.0) / 1000.0)
	return texts.text("client.pilot.clock", {"day": seconds / 86400,
			"time": "%02d:%02d:%02d" % [seconds / 3600 % 24, seconds / 60 % 60, seconds % 60]})


## A length of time as hh:mm:ss.
static func span(length_ms: float) -> String:
	var seconds := int(maxf(length_ms, 0.0) / 1000.0)
	return "%02d:%02d:%02d" % [seconds / 3600, seconds / 60 % 60, seconds % 60]


## Draws a text and keeps it among those of the image.
func say(at: Vector2, content: String, alignment: HorizontalAlignment, width: float, size: int,
		colour: Color) -> void:
	drawn.append(content)
	draw_string(font, at, content, alignment, width, size, colour)


func text(x: float, y: float, content: String, colour: Color, size := FONT_SIZE) -> void:
	say(Vector2(x, y), content, HORIZONTAL_ALIGNMENT_LEFT, -1, size, colour)


func right(x: float, y: float, content: String, colour: Color, size := 12) -> void:
	say(Vector2(x - 300, y), content, HORIZONTAL_ALIGNMENT_RIGHT, 300, size, colour)


func centred(x: float, y: float, content: String, colour: Color, size: int) -> void:
	say(Vector2(x - 100, y), content, HORIZONTAL_ALIGNMENT_CENTER, 200, size, colour)


## A titled list of [label, value].
func column(x: float, y: float, title: String, colour: Color, rows: Array) -> void:
	text(x, y, title, colour)
	for at in rows.size():
		y += LINE + 4.0
		text(x, y, rows[at][0], colour.darkened(0.3))
		text(x + 108.0, y, rows[at][1], colour)


## The screen point of a point of the 600-unit drawing.
func on_screen(point: Vector2) -> Vector2:
	return _origin() + point * _scale()


func _scale() -> float:
	return minf(size.x, size.y) / SIDE


func _origin() -> Vector2:
	return (size - Vector2(SIDE, SIDE) * _scale()) / 2.0
