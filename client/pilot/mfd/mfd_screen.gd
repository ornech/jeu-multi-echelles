extends Control
## The screen of an MFD and what its pages share (specs/noyau/mfd-pilote.md, 3.2), after the
## prototype (tools/deck/mfd/mfd_screen.gd). Layout and colours after the MFDs of Orbiter (MIT
## licence, (c) 2000-2026 Martin Schweiger). The keys on both sides of the screen set what the
## page shows. Every value of the world comes from the messages the sky state keeps.

const Courses := preload("res://panels/courses.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")
const SkyState := preload("res://pilot/sky_state.gd")
const NavPage := preload("res://pilot/mfd/nav_page.gd")
const PropPage := preload("res://pilot/mfd/prop_page.gd")
const DataPage := preload("res://pilot/mfd/data_page.gd")
const CommPage := preload("res://pilot/mfd/comm_page.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const ProgPage := preload("res://pilot/mfd/prog_page.gd")
const CargoPage := preload("res://pilot/mfd/cargo_page.gd")
const Circling := preload("res://pilot/circling.gd")

## DÉPART was pressed on PLAN (specs/noyau/ordre-de-depart.md, 3.4): the station and the step.
signal depart_asked(to: String, acceleration_mm_s2: int)
## DÉGAGER pressed on PLAN: the clearance from the berth before a jump to the station `to`
## (specs/noyau/saut-et-emergence.md, rule 1 bis).
signal clearance_asked(to: String, acceleration_mm_s2: int, distance_m: int)
## DÉGAGER, CIBLE or SURCH pressed on PLAN: the station of the jump the lever fires, at
## `distance_m`, the overdrive set, in percent, and the orbit to take around a body without station,
## {altitude_m, retrograde}, empty for a station (specs/noyau/mise-en-orbite.md).
signal jump_target_chosen(to: String, distance_m: float, overdrive_pct: int, orbit: Dictionary)
## RESET NAV pressed on PLAN: the engines stop and the programming is cleared.
signal nav_reset_asked
## The key of the transponder pressed on COMM: the state wanted.
signal transponder_asked(on: bool)
## JOINDRE pressed on DATA or RADAR, and DONNER on DATA: the other vessel, by its registration.
signal join_asked(registration: String, acceleration_mm_s2: int)
## CERCLE pressed on RADAR: around the vessel alongside, under thrust.
signal circle_asked(radius_m: int, lap_s: int, retrograde: bool)
signal fuel_gift_asked(registration: String, quantity_kg: int)
## RAVIT confirmed on DATA: a tanker is called to the vessel in flight.
signal refuel_asked

## The pages drawn here; RADAR is a panel the pilot view puts on the screen.
const PAGES := {"nav": NavPage, "prop": PropPage, "data": DataPage, "comm": CommPage,
		"plan": PlanPage, "prog": ProgPage, "cargo": CargoPage}
const RADAR := "radar"
## Side of the screen in drawing units; the control scales it.
const SIDE := 600.0
## The key that sends the order of the page: JOINDRE or CERCLE on RADAR.
const JOIN_KEY := 8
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
## The view of the NAV map, -1 until a key sets it.
var view := -1
var map_zoom := 1.0
var show_vectors := true
var show_orbits := true
var acceleration_in_g := true
var flow_in_kg_s := false
var brightness := 1.0
## PLAN: the search typed, whether the keyboard goes to it, the station chosen in the list, the
## step set (-1 until a key sets it), the clearance distance set and the last answer to an order.
var search := ""
var typing := false
var chosen_name := ""
var body_filter := ""
var step := -1
var clearance_at := 0
## The overdrive set on PLAN, an index in the levels of `pilote.json`.
var overdrive_at := 0
## The orbit set on PLAN: the rank of its altitude, from the lowest, and its direction.
var altitude_at := PlanPage.ALTITUDES - 1
var retrograde := false
var answer: Dictionary = {}
## The circle set on RADAR, around the vessel alongside: the ranks of its radius and of the time of
## a lap in `pilote.json`, and its direction.
var radius_at := 0
var lap_at := 0
var circle_retrograde := false
## What DATA has chosen: the registration of a vessel and the rank of the share of fuel to give.
var linked := ""
var gift_at := 0
## RAVIT pressed once: the second press orders.
var refuel_armed := false
var font: Font
## The texts of the last image, in the order drawn.
var drawn := PackedStringArray()
## Where each text of `drawn` starts, in the same order: its left edge and its baseline.
var drawn_at := PackedVector2Array()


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
	drawn_at.clear()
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
				found[at] = [t("key." + NavPage.VIEWS[at]), NavPage.view_of(self) == at, _view.bind(at)]
			found[3] = [t("key.zoom_in"), null, _magnify.bind(1.5)]
			found[4] = [t("key.zoom_out"), null, _magnify.bind(1.0 / 1.5)]
			found[6] = [t("key.vectors"), show_vectors, _flip.bind("show_vectors")]
			found[7] = [t("key.orbits"), show_orbits, _flip.bind("show_orbits")]
		"prop":
			found[0] = [t("key.acceleration", {"unit": t("unit.g" if acceleration_in_g
					else "unit.m_s2")}), null, _flip.bind("acceleration_in_g")]
			found[1] = [t("key.flow", {"unit": t("unit.kg_s_short" if flow_in_kg_s
					else "unit.pct")}), null, _flip.bind("flow_in_kg_s")]
		"data":
			if DataPage.found(self).size() > 1:
				found[1] = [t("key.previous_vessel"), null, _link.bind(-1)]
				found[2] = [t("key.next_vessel"), null, _link.bind(1)]
			if DataPage.can_join(self):
				found[8] = [t("key.join"), null, _join]
			elif DataPage.can_give(self):
				found[7] = [t("key.quantity"), null, _more_fuel]
				found[8] = [t("key.give_fuel"), null, _give_fuel]
			if DataPage.refuel(self).get("status") == "offered":
				found[10] = [t("key.confirm" if refuel_armed else "key.refuel"), refuel_armed, _refuel]
		"comm":
			found[0] = [t("key.transponder"), not CommPage.mute(self), _switch_transponder]
		"plan":
			found[0] = [t("key.search"), typing, _type]
			found[1] = [t("key.previous"), null, _choose.bind(-1)]
			found[2] = [t("key.next"), null, _choose.bind(1)]
			found[3] = [t("key.body"), not body_filter.is_empty(), _next_body]
			if PlanPage.is_orbit(PlanPage.chosen(self)):
				found[6] = [t("key.altitude"), null, _higher]
				found[7] = [t("key.direction", {"v": PlanPage.direction(self)}), null, _turn_back]
			else:
				found[6] = [t("key.slower"), null, _step.bind(-1)]
				found[7] = [t("key.faster"), null, _step.bind(1)]
			found[10] = [t("key.nav_reset"), null, _reset_nav]
			if PlanPage.can_depart(self):
				found[8] = [t("key.depart"), null, _depart]
			elif PlanPage.can_clear(self):
				found[8] = [t("key.clear"), null, _clear]
				found[4] = [t("key.distance", {"km": PlanPage.clearance_distance(self) / 1000}),
						null, _farther]
			elif PlanPage.can_jump(self) and not PlanPage.moored(self):
				found[8] = [t("key.target"), null, _target]
			if PlanPage.can_jump(self) and not PlanPage.overdrives(self).is_empty():
				found[9] = [t("key.overdrive", {"v": PlanPage.factor(self,
						PlanPage.overdrive(self))}), null, _overdrive]
		RADAR:
			if radar != null:
				found[0] = [t("key.range_auto") if radar.automatic else t("key.range",
						{"km": int(radar.scales[radar.scale_index])}), null, radar.next_scale]
				found[1] = [t("key.labels", {"shown": t("radar.labels.%d" % radar.labels)}), null,
						radar.next_labels]
				if not radar.targets().is_empty():
					found[2] = [t("key.previous_vessel"), null, radar.choose.bind(-1)]
					found[3] = [t("key.next_vessel"), null, radar.choose.bind(1)]
				if not meeting().is_empty():
					found[JOIN_KEY] = [t("key.join"), null, _join_target]
				var plan := circle()
				if plan.has("possible"):
					found[4] = [t("key.radius", {"v": _kilometres(plan.radius_m)}), null, _wider]
					found[6] = [t("key.lap", {"min": int(plan.lap_ms / 60000.0)}), null, _longer]
					found[7] = [t("key.direction", {"v": t("plan.retrograde" if circle_retrograde
							else "plan.prograde")}), null, _flip.bind("circle_retrograde")]
					if plan.possible:
						found[JOIN_KEY] = [t("key.circle"), null, _circle]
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
		_:
			if event.unicode >= 32:
				search += char(event.unicode)
	queue_redraw()
	return true


func _choose(by: int) -> void:
	var found := PlanPage.matches(self)
	if not found.is_empty():
		var at := clampi(PlanPage.chosen_index(self, found) + by, 0, found.size() - 1)
		chosen_name = str(found[at].name)


## CORPS: every body, then each body with a station in turn, nearest first.
func _next_body() -> void:
	var listed := PlanPage.bodies(self)
	var at := listed.find(body_filter)
	body_filter = listed[at + 1] if at + 1 < listed.size() else ""
	chosen_name = ""


func _step(by: int) -> void:
	var permitted := PlanPage.profiles(self)
	if not permitted.is_empty():
		step = clampi(PlanPage.step_index(self) + by, 0, permitted.size() - 1)


## DIST: the next clearance distance offered, back to the least after the farthest.
func _farther() -> void:
	var offered := PlanPage.clearance_distances(self)
	if not offered.is_empty():
		clearance_at = (clearance_at + 1) % offered.size()


func _link(by: int) -> void:
	var links := DataPage.found(self)
	linked = str(links[posmod(DataPage.chosen_index(self) + by, links.size())].registration)


func _join() -> void:
	answer = {}
	join_asked.emit(str(DataPage.chosen(self).registration), PlanPage.acceleration(self))


## What it takes to join the vessel chosen on RADAR at the profile of PLAN, as things stand:
## {duration_ms, fuel_kg, dry}; empty when it cannot be asked.
func meeting() -> Dictionary:
	var known: Dictionary = radar.target() if radar != null else {}
	var thrust := PlanPage.acceleration(self)
	if known.is_empty() or thrust <= 0 or _alongside(known):
		return {}
	var image_s: float = radar.duration_ms / 1000.0 * sky.time_rate
	var velocity := [0.0, 0.0]
	if not known.vector.is_empty():
		velocity = [known.vector[0] / image_s, known.vector[1] / image_s]
	var seconds := Courses.meeting_s(known.to, velocity, thrust / 1000.0)
	var share := minf(thrust / maxf(float(vessel().get("max_acceleration_mm_s2", 0)), 1.0), 1.0)
	var burned := ceilf(float(vessel().get("fuel_flow_g_s", 0)) / 1000.0 * share * seconds)
	return {"duration_ms": seconds * 1000.0, "fuel_kg": burned,
			"dry": burned > float(vessel().get("fuel_kg", 0))}


## Whether `known`, a contact of the radar, is the vessel ours has joined and drifts with.
func _alongside(known: Dictionary) -> bool:
	if known.is_empty() or known.registration.is_empty() or not sky.adrift():
		return false
	for link: Dictionary in DataPage.found(self):
		if link.registration == known.registration:
			return link.status == "alongside"
	return Courses.away(known.to) <= RadarPanel.HELD_M


## The circle around the vessel chosen on RADAR: {radius_m, lap_ms, thrust_m_s2, flow_kg_h, left_ms},
## the last being how long the fuel lasts. The one under way or, alongside, the one set, whose
## `possible` tells whether the engines can hold it. Empty otherwise.
func circle() -> Dictionary:
	var known: Dictionary = radar.target() if radar != null else {}
	var held := sky.circling()
	var found := {}
	if not held.is_empty() and str(held.registration) == radar.chosen:
		found = {"radius_m": float(held.radius_m), "lap_ms": float(held.lap_ms),
				"thrust": float(held.acceleration_mm_s2)}
	elif _alongside(known):
		var radius_m := float(settings.circle_radii_m[radius_at])
		var lap_s := float(settings.circle_laps_min[lap_at]) * 60.0
		var thrust := Circling.acceleration(radius_m, lap_s)
		found = {"radius_m": radius_m, "lap_ms": lap_s * 1000.0, "thrust": float(thrust),
				"possible": thrust <= int(vessel().get("max_acceleration_mm_s2", 0))
						and float(vessel().get("fuel_kg", 0)) > 0.0}
	if found.is_empty():
		return {}
	var burned_kg_h: float = float(vessel().get("fuel_flow_g_s", 0)) * 3.6 * found.thrust \
			/ maxf(float(vessel().get("max_acceleration_mm_s2", 0)), 1.0)
	found.merge({"thrust_m_s2": found.thrust / 1000.0, "flow_kg_h": burned_kg_h,
			"left_ms": float(vessel().get("fuel_kg", 0)) / maxf(burned_kg_h, 0.001) * 3600000.0})
	if not found.has("possible"):
		found.left_ms = maxf(float(held.dry_ms) - time_ms(), 0.0)
	return found


func _circle() -> void:
	var plan := circle()
	answer = {}
	radar.answer = {}
	circle_asked.emit(int(plan.radius_m), int(plan.lap_ms / 1000.0), circle_retrograde)


## RAYON and TOUR: the next value offered, back to the first after the last.
func _wider() -> void:
	radius_at = (radius_at + 1) % settings.circle_radii_m.size()


func _longer() -> void:
	lap_at = (lap_at + 1) % settings.circle_laps_min.size()


static func _kilometres(metres: float) -> String:
	return String.num(metres / 1000.0, 1).trim_suffix(".0").replace(".", ",")


func _join_target() -> void:
	answer = {}
	radar.answer = {}
	join_asked.emit(radar.chosen, PlanPage.acceleration(self))


func _more_fuel() -> void:
	gift_at = (gift_at + 1) % settings.fuel_gift_shares_pct.size()


func _give_fuel() -> void:
	answer = {}
	fuel_gift_asked.emit(str(DataPage.chosen(self).registration), DataPage.gift_kg(self))


## The first press shows what is about to be ordered, the second orders it.
func _refuel() -> void:
	answer = {}
	refuel_armed = not refuel_armed
	if not refuel_armed:
		refuel_asked.emit()


func _depart() -> void:
	answer = {}
	depart_asked.emit(str(PlanPage.chosen(self).name), PlanPage.acceleration(self))


func _clear() -> void:
	answer = {}
	_target()
	clearance_asked.emit(str(PlanPage.chosen(self).name), PlanPage.acceleration(self),
			PlanPage.clearance_distance(self))


## SURCH: the next overdrive offered, back to the first after the highest. Off the berth the lever
## takes it at once; at a berth DÉGAGER gives it.
func _overdrive() -> void:
	overdrive_at = (overdrive_at + 1) % PlanPage.overdrives(self).size()
	if not PlanPage.moored(self):
		_target()


## ALT: the next altitude of the orbit, back to the lowest after the highest; SENS: the other
## direction. Off the berth the lever takes them at once, as the overdrive.
func _higher() -> void:
	altitude_at = (altitude_at + 1) % PlanPage.ALTITUDES
	if not PlanPage.moored(self):
		_target()


func _turn_back() -> void:
	retrograde = not retrograde
	if not PlanPage.moored(self):
		_target()


func _switch_transponder() -> void:
	transponder_asked.emit(CommPage.mute(self))


func _reset_nav() -> void:
	clear_plan()
	nav_reset_asked.emit()


## Clears what PLAN programmed (RESET NAV), whatever the kernel answers.
func clear_plan() -> void:
	search = ""
	typing = false
	chosen_name = ""
	body_filter = ""
	step = -1
	clearance_at = 0
	overdrive_at = 0
	altitude_at = PlanPage.ALTITUDES - 1
	retrograde = false
	radius_at = 0
	lap_at = 0
	circle_retrograde = false
	answer = {}


func _target() -> void:
	var dock := PlanPage.chosen(self)
	jump_target_chosen.emit(str(dock.name), float(dock.distance_m), PlanPage.overdrive(self),
			PlanPage.orbit(self, dock))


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
	drawn_at.append(at)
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
