extends Control
## The screen of an MFD and what its pages share (specs/noyau/mfd-pilote.md, 3.2), after the
## prototype (tools/deck/mfd/mfd_screen.gd). Layout and colours after the MFDs of Orbiter (MIT
## licence, (c) 2000-2026 Martin Schweiger). The keys on both sides of the screen set the page
## shown, and first which of its sub-pages: what does not fit at a size one can read goes to another
## sub-page, never to smaller characters. Every value of the world comes from the messages the sky state keeps.

const InstrumentFont := preload("res://pilot/instrument_font.gd")
const Figures := preload("res://pilot/figures.gd")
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
## DÉPART pressed on PLAN at a berth: the clearance from the berth before a jump to the station `to`
## (specs/noyau/saut-et-emergence.md, rule 1 bis).
signal clearance_asked(to: String, acceleration_mm_s2: int, distance_m: int)
## The jump to `to` set on PLAN, on DÉPART or off a berth: the overdrive, in percent, and the orbit
## to take around a body without station, {altitude_m, retrograde}, empty for a station
## (specs/noyau/mise-en-orbite.md).
signal jump_tuned(to: String, overdrive_pct: int, orbit: Dictionary)
## RESET NAV pressed on PLAN: the engines stop and the programming is cleared.
signal nav_reset_asked
## The key of the transponder pressed on COMM: the state wanted.
signal transponder_asked(on: bool)
## The key of the radar pressed on COMM or RADAR: whether it sends or only listens.
signal radar_asked(on: bool)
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
## The key that sends the order of the page: DÉPART, JOINDRE, CERCLE...
const ORDER_KEY := 10
## The three sizes of text, in drawing units: nothing is ever written smaller than FONT_SIZE.
const FONT_SIZE := 25
const TITLE_SIZE := 28
const BIG := 52
const LINE := 38.0
## The baseline of the first line under the title, and the left and right margins.
const TOP := 128.0
const MARGIN := 12.0
const BACK := Color8(3, 8, 10)
const GREEN := Color8(122, 240, 178)
## The names of the parameters.
const LABEL := Color8(166, 190, 188)
const GREEN_DIM := Color8(38, 116, 92)
const YELLOW := Color8(255, 214, 92)
const GREY := Color8(222, 230, 230)
const GREY_DIM := Color8(132, 146, 150)
const RED := Color8(255, 92, 78)
const AMBER := Color8(255, 158, 44)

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
## What the side keys set, page by page. The sub-page chosen on each page, by its name.
var chosen_subs: Dictionary = {}
## The view of the NAV map, -1 until a key sets it.
var view := -1
var map_zoom := 1.0
var show_vectors := true
var show_orbits := true
## Temporary J1 comparison: surface for same-body ground flights, inertial otherwise.
var surface_reference := true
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
## The slot chosen on CARGO, from 0.
var slot_at := 0
## RAVIT pressed once: the second press orders.
var refuel_armed := false
var font: Font = InstrumentFont.SCREEN
## The texts of the last image, in the order drawn.
var drawn := PackedStringArray()
## Where each text of `drawn` starts, in the same order: its left edge and its baseline.
var drawn_at := PackedVector2Array()
## The size of each, and its box on the 600-unit drawing.
var drawn_sizes := PackedInt32Array()
var drawn_boxes: Array[Rect2] = []


func _process(_delta: float) -> void:
	if is_visible_in_tree():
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
	drawn_sizes.clear()
	drawn_boxes.clear()
	if sky == null:
		return
	draw_set_transform(_origin(), 0.0, Vector2(_scale(), _scale()))
	draw_rect(Rect2(0, 0, SIDE, SIDE), BACK)
	text(MARGIN, 32, "%s %s" % [texts.text("client.pilot.page." + page),
			t("sub." + sub()) if not sub().is_empty() else ""], GREY, TITLE_SIZE)
	right(SIDE - MARGIN, 32, clock(time_ms()), GREY)
	draw_line(Vector2(0, 46), Vector2(SIDE, 46), GREEN_DIM, 2.0)
	if ended:
		title(t("feed_ended"), RED)
	elif not sky.on():
		title(t("waiting"), YELLOW)
	elif page != RADAR:
		PAGES[page].paint(self)


## The sub-pages of the page shown, as things stand.
func subs() -> Array:
	if page == RADAR:
		return RadarPanel.SUBS
	return PAGES[page].subs(self) if sky != null and sky.on() else []


## The sub-page shown: the one chosen, or the first when things no longer offer it.
func sub() -> String:
	var offered := subs()
	if offered.is_empty():
		return ""
	var wanted := str(chosen_subs.get(page, ""))
	return wanted if wanted in offered else str(offered[0])


func show_sub(name: String) -> void:
	chosen_subs[page] = name
	typing = false
	refuel_armed = false
	if page == RADAR and radar != null:
		radar.sub = name


## The side keys of the page shown, six on the left then six on the right:
## slot -> [label, lit, action]. `lit` tells whether a setting is on, and is null for a key that
## only acts or changes a unit. A slot without entry has no key. On the left the sub-pages, on the
## right the settings of the one shown; the order of a page is always on ORDER_KEY.
func keys() -> Dictionary:
	var found := {
		5: [t("key.dim"), null, _dim.bind(-0.15)],
		11: [t("key.brighten"), null, _dim.bind(0.15)],
	}
	var offered := subs()
	if offered.size() > 1:
		for at in offered.size():
			found[at] = [t("key.sub." + offered[at]), offered[at] == sub(), show_sub.bind(offered[at])]
	match page:
		"nav":
			if sub() == "map":
				var view_key := str(NavPage.VIEWS[NavPage.view_of(self)])
				found[6] = [t("key.view", {"v": t("key." + view_key)}), null, _next_view]
				found[7] = [t("key.vectors"), show_vectors, _flip.bind("show_vectors")]
				if NavPage.can_surface_reference(self) and NavPage.view_of(self) == NavPage.VIEWS.find("route"):
					found[8] = [t("key.reference", {"v": t("key.surface") if surface_reference
							else t("key.inertial")}), surface_reference, _flip.bind("surface_reference")]
				else:
					found[8] = [t("key.orbits"), show_orbits, _flip.bind("show_orbits")]
				found[9] = [t("key.zoom_in"), null, _magnify.bind(1.5)]
				found[10] = [t("key.zoom_out"), null, _magnify.bind(1.0 / 1.5)]
		"prop":
			if sub() == "engine":
				found[6] = [t("key.acceleration", {"unit": t("unit.g" if acceleration_in_g
						else "unit.m_s2")}), null, _flip.bind("acceleration_in_g")]
				found[7] = [t("key.flow", {"unit": t("unit.kg_s_short" if flow_in_kg_s
						else "unit.pct")}), null, _flip.bind("flow_in_kg_s")]
		"data":
			_data_keys(found)
		"comm":
			if sub() == "transponder":
				found[6] = [t("key.transponder", {"v": t("key.off" if CommPage.mute(self) else "key.on")}),
						not CommPage.mute(self), _switch_transponder]
				found[7] = _radar_key()
		"cargo":
			if sub() != "" and CargoPage.slots(aboard).size() > 1:
				found[6] = [t("key.previous_slot"), null, _scroll.bind(-1)]
				found[7] = [t("key.next_slot"), null, _scroll.bind(1)]
		"plan":
			_plan_keys(found)
		RADAR:
			if radar != null:
				_radar_keys(found)
	return found


func _data_keys(found: Dictionary) -> void:
	if sub() == "refuel":
		if DataPage.refuel(self).get("status") == "offered":
			found[ORDER_KEY] = [t("key.confirm" if refuel_armed else "key.refuel"), refuel_armed,
					_refuel]
		return
	if DataPage.found(self).size() > 1:
		found[6] = [t("key.previous_vessel"), null, _link.bind(-1)]
		found[7] = [t("key.next_vessel"), null, _link.bind(1)]
	if DataPage.can_join(self):
		found[ORDER_KEY] = [t("key.join"), null, _join]
	elif DataPage.can_give(self):
		found[8] = [t("key.quantity"), null, _more_fuel]
		found[ORDER_KEY] = [t("key.give_fuel"), null, _give_fuel]


func _plan_keys(found: Dictionary) -> void:
	found[4] = [t("key.nav_reset"), null, _reset_nav]
	# One key for every destination: DÉPART flies there, or gets clear for the jump.
	if PlanPage.can_depart(self):
		found[ORDER_KEY] = [t("key.depart"), null, _depart]
	elif PlanPage.can_clear(self):
		found[ORDER_KEY] = [t("key.depart"), null, _clear]
	if sub() == "destinations":
		found[6] = [t("key.previous"), null, _choose.bind(-1)]
		found[7] = [t("key.next"), null, _choose.bind(1)]
		found[8] = [t("key.search"), typing, _type]
		found[9] = [t("key.body"), not body_filter.is_empty(), _next_body]
		return
	if sub() == "trip" or PlanPage.moored(self):
		var at := PlanPage.step_index(self)
		if at >= 0:
			found[3] = [t("key.profile", {"v": t("profile." + PlanPage.profiles(self)[at].key)}),
					null, _next_profile]
	if sub() == "trip":
		return
	if PlanPage.can_clear(self) and PlanPage.moored(self):
		found[6] = [t("key.distance", {"km": PlanPage.clearance_distance(self) / 1000}), null, _farther]
	if not PlanPage.chosen(self).is_empty() and not PlanPage.overdrives(self).is_empty():
		found[7] = [t("key.overdrive", {"v": PlanPage.factor(self, PlanPage.overdrive(self))}), null,
				_overdrive]
	if PlanPage.is_orbit(PlanPage.chosen(self)):
		found[8] = [t("key.altitude"), null, _higher]
		found[9] = [t("key.direction", {"v": t("key.retrograde" if retrograde else "key.prograde")}),
				null, _turn_back]


## The same on COMM and on RADAR, lit while the radar sends.
func _radar_key() -> Array:
	var passive := CommPage.passive(self)
	return [t("key.radar", {"v": t("key.passive" if passive else "key.active")}), not passive,
			_switch_radar]


func _radar_keys(found: Dictionary) -> void:
	found[4] = _radar_key()
	if not radar.targets().is_empty():
		found[8] = [t("key.previous_vessel"), null, radar.choose.bind(-1)]
		found[9] = [t("key.next_vessel"), null, radar.choose.bind(1)]
	if sub() == "circle":
		found[6] = [t("key.range_auto") if radar.automatic else t("key.range",
				{"km": Figures.whole(radar.scales[radar.scale_index])}), null, radar.next_scale]
		found[7] = [t("key.labels", {"shown": t("radar.labels.%d" % radar.labels)}), null,
				radar.next_labels]
	if not meeting().is_empty():
		found[ORDER_KEY] = [t("key.join"), null, _join_target]
	var plan := circle()
	if not plan.has("possible"):
		return
	if plan.possible:
		found[ORDER_KEY] = [t("key.circle"), null, _circle]
	if sub() == "target":
		found[2] = [t("key.direction", {"v": t("key.retrograde" if circle_retrograde
				else "key.prograde")}), null, _flip.bind("circle_retrograde")]
		found[6] = [t("key.radius", {"v": Figures.short(plan.radius_m / 1000.0)}), null, _wider]
		found[7] = [t("key.lap", {"min": int(plan.lap_ms / 60000.0)}), null, _longer]


func press(slot: int) -> void:
	var found := keys()
	if found.has(slot):
		(found[slot][2] as Callable).call()
		queue_redraw()


## VUE: the next view of the map, back to the first after the last.
func _next_view() -> void:
	view = (NavPage.view_of(self) + 1) % NavPage.VIEWS.size()
	map_zoom = 1.0


func _scroll(by: int) -> void:
	slot_at = clampi(CargoPage.chosen(self) - 1 + by, 0, CargoPage.slots(aboard).size() - 1)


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


func _next_profile() -> void:
	step = (PlanPage.step_index(self) + 1) % PlanPage.profiles(self).size()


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


## The order given keeps the station chosen and ends the search that found it: a letter typed later
## would empty the list, and the page would tell no destination.
func _keep_choice() -> void:
	chosen_name = str(PlanPage.chosen(self).name)
	search = ""
	typing = false


func _depart() -> void:
	answer = {}
	_keep_choice()
	_tune()
	depart_asked.emit(str(PlanPage.chosen(self).name), PlanPage.acceleration(self))


func _clear() -> void:
	answer = {}
	_keep_choice()
	_tune()
	clearance_asked.emit(str(PlanPage.chosen(self).name), PlanPage.acceleration(self),
			PlanPage.clearance_distance(self))


## SURCH: the next overdrive offered, back to the first after the highest. Off the berth the lever
## takes it at once; at a berth DÉPART gives it.
func _overdrive() -> void:
	overdrive_at = (overdrive_at + 1) % PlanPage.overdrives(self).size()
	if not PlanPage.moored(self):
		_tune()


## ALT: the next altitude of the orbit, back to the lowest after the highest; SENS: the other
## direction. Off the berth the lever takes them at once, as the overdrive.
func _higher() -> void:
	altitude_at = (altitude_at + 1) % PlanPage.ALTITUDES
	if not PlanPage.moored(self):
		_tune()


func _turn_back() -> void:
	retrograde = not retrograde
	if not PlanPage.moored(self):
		_tune()


func _switch_transponder() -> void:
	transponder_asked.emit(CommPage.mute(self))


func _switch_radar() -> void:
	radar_asked.emit(CommPage.passive(self))


func _reset_nav() -> void:
	clear_plan()
	if sky != null:
		sky.clear_last_flight()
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


func _tune() -> void:
	var dock := PlanPage.chosen(self)
	jump_tuned.emit(str(dock.name), PlanPage.overdrive(self), PlanPage.orbit(self, dock))


func _flip(property: String) -> void:
	set(property, not get(property))


## Brightness of the screen and of what it shows.
func _dim(by: float) -> void:
	brightness = clampf(brightness + by, 0.4, 1.0)
	modulate = Color(brightness, brightness, brightness)


## A world time as day and hour.
func clock(at_ms: float) -> String:
	return Figures.clock(texts, at_ms)


## A length of time as hh:mm:ss.
static func span(length_ms: float) -> String:
	var seconds := int(maxf(length_ms, 0.0) / 1000.0)
	return "%02d:%02d:%02d" % [seconds / 3600, seconds / 60 % 60, seconds % 60]


## Draws a text and keeps it among those of the image.
func say(at: Vector2, content: String, alignment: HorizontalAlignment, width: float, size: int,
		colour: Color) -> void:
	var room := width_of(content, size)
	var left := at.x
	if alignment == HORIZONTAL_ALIGNMENT_RIGHT:
		left = at.x + width - room
	elif alignment == HORIZONTAL_ALIGNMENT_CENTER:
		left = at.x + (width - room) / 2.0
	drawn.append(content)
	drawn_at.append(at)
	drawn_sizes.append(size)
	drawn_boxes.append(Rect2(left, at.y - size, room, size))
	# The glyphs are drawn at the size they have on the screen, not stretched to it.
	draw_string(font, at, content, alignment, width, size, colour, TextServer.JUSTIFICATION_NONE,
			TextServer.DIRECTION_AUTO, TextServer.ORIENTATION_HORIZONTAL, _scale())


func width_of(content: String, size := FONT_SIZE) -> float:
	return font.get_string_size(content, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x


## `content` cut to hold in `width`, with an ellipsis: it is never written smaller.
func cut(content: String, width: float, size := FONT_SIZE) -> String:
	if width_of(content, size) <= width:
		return content
	while not content.is_empty() and width_of(content + "…", size) > width:
		content = content.left(-1)
	return content.strip_edges(false) + "…"


func text(x: float, y: float, content: String, colour: Color, size := FONT_SIZE) -> void:
	say(Vector2(x, y), cut(content, SIDE - MARGIN - x, size), HORIZONTAL_ALIGNMENT_LEFT, -1, size,
			colour)


func right(x: float, y: float, content: String, colour: Color, size := FONT_SIZE) -> void:
	say(Vector2(x - 400, y), content, HORIZONTAL_ALIGNMENT_RIGHT, 400, size, colour)


func centred(x: float, y: float, content: String, colour: Color, size := FONT_SIZE) -> void:
	say(Vector2(x - 300, y), content, HORIZONTAL_ALIGNMENT_CENTER, 600, size, colour)


## What the sub-page is about, on the line under the header.
func title(content: String, colour := YELLOW) -> void:
	text(MARGIN, 82, content, colour, TITLE_SIZE)


## A flight named on the title line: where from and where to, or where to only when both do not hold.
func trip(from: String, to: String) -> String:
	var whole := t("trip", {"from": texts.place(from), "to": texts.place(to)})
	return whole if width_of(whole, TITLE_SIZE) <= SIDE - 2.0 * MARGIN \
			else t("trip_to", {"to": texts.place(to)})


## A parameter and its value on one line; gives the baseline of the next one. A name too long gives
## way to the value.
func row(y: float, label: String, value: String, colour := GREEN) -> float:
	var room := SIDE - 2.0 * MARGIN
	var shown := cut(value, room * 0.75)
	text(MARGIN, y, cut(label, room - width_of(shown) - (16.0 if not shown.is_empty() else 0.0)),
			LABEL)
	right(SIDE - MARGIN, y, shown, colour)
	return y + LINE


## A line of a list, the one chosen framed and marked.
func choice(y: float, label: String, value: String, chosen: bool, colour := GREEN) -> float:
	if chosen:
		draw_rect(Rect2(4, y - 27, SIDE - 8, LINE - 2), Color(YELLOW, 0.16))
	var room := SIDE - 2.0 * MARGIN
	text(MARGIN, y, cut(("▶ " if chosen else "  ") + label, room - width_of(value) - 16.0),
			YELLOW if chosen else LABEL)
	right(SIDE - MARGIN, y, value, YELLOW if chosen else colour)
	return y + LINE


## A level from 0 to 1.
func bar(area: Rect2, share: float, colour: Color) -> void:
	draw_rect(Rect2(area.position, Vector2(area.size.x * clampf(share, 0.0, 1.0), area.size.y)),
			Color(colour, 0.45))
	draw_rect(area, colour, false, 2.0)


## What a page answers to an order, over the bottom of the screen, on as many lines as it takes.
func note(content: String, colour: Color) -> void:
	var lines := PackedStringArray([""])
	for word in content.split(" "):
		var longer := (lines[-1] + " " + word).strip_edges()
		if width_of(longer) <= SIDE - 2.0 * MARGIN or lines[-1].is_empty():
			lines[-1] = longer
		else:
			lines.append(word)
	var top := SIDE - 10.0 - lines.size() * 32.0
	draw_rect(Rect2(0, top, SIDE, SIDE - top), BACK)
	draw_line(Vector2(0, top), Vector2(SIDE, top), colour, 2.0)
	for at in lines.size():
		text(MARGIN, top + 28.0 + at * 32.0, lines[at], colour)


## The screen point of a point of the 600-unit drawing.
func on_screen(point: Vector2) -> Vector2:
	return _origin() + point * _scale()


func _scale() -> float:
	return minf(size.x, size.y) / SIDE


func _origin() -> Vector2:
	return (size - Vector2(SIDE, SIDE) * _scale()) / 2.0
