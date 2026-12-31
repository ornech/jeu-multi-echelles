extends Control
## The pilot view (specs/noyau/vue-pilote.md, section 3.5), opened by E at the console of the
## bridge. The pilot looks outside, over the dashboard, or at the board: two large MFDs under a strip
## of the windshield; the key V changes. The MFDs follow specs/noyau/mfd-pilote.md. It
## writes nothing in the world and sends no request: every value comes from the pushed messages.

signal closed
## DÉPART was pressed on a PLAN page (specs/noyau/ordre-de-depart.md, 3.4).
signal depart_asked(to: String, acceleration_mm_s2: int)
## TIRER was pressed on the lever: the station and the overdrive, in percent
## (specs/noyau/saut-et-emergence.md).
signal jump_asked(to: String, overdrive_pct: int, orbit: Dictionary)
## DÉPART on PLAN towards a jump: the vessel leaves its berth for a point far enough to jump.
signal clearance_asked(to: String, acceleration_mm_s2: int, distance_m: int)
## The thrust lever was moved: the pilot flies by hand with that share of the highest thrust, from 0
## to 10 000 (specs/noyau/pilotage-auto-manuel.md).
signal thrust_asked(setpoint: int, backward: bool)
## AUTO: the autopilot flies again.
signal auto_asked
## RESET NAV on PLAN: the engines stop and the nav computer is cleared.
signal nav_reset_asked
## The transponder key of COMM: the state wanted.
signal transponder_asked(on: bool)
## The radar key of COMM and RADAR: whether it sends or only listens.
signal radar_asked(on: bool)
## JOINDRE and DONNER on DATA: the vessel of another player, by its registration.
signal join_asked(registration: String, acceleration_mm_s2: int)
## CERCLE on RADAR: around the vessel alongside, under thrust.
signal circle_asked(radius_m: int, lap_s: int, retrograde: bool)
signal fuel_gift_asked(registration: String, quantity_kg: int)
## RAVIT confirmed on DATA: a tanker is called to the vessel in flight.
signal refuel_asked

const SETTINGS := "res://data/pilote.json"
const WorldStore := preload("res://scripts/world_store.gd")
const Windshield := preload("res://pilot/windshield.gd")
const Hyperspace := preload("res://pilot/hyperspace.gd")
const JumpPassage := preload("res://pilot/jump_passage.gd")
const Glass := preload("res://pilot/glass.gd")
const MfdUnit := preload("res://pilot/mfd/mfd_unit.gd")
const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const PanelRegistry := preload("res://scripts/panel_registry.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")
const Alarms := preload("res://pilot/alarms.gd")
const ThrottleControl := preload("res://pilot/throttle_control.gd")
const JumpLever := preload("res://pilot/jump_lever.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const Dashboard := preload("res://pilot/dashboard.gd")
const PanelKeys := preload("res://pilot/mfd/panel_button.gd")
const Cabin := preload("res://pilot/cabin.gd")
const CockpitSound := preload("res://pilot/cockpit_sound.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const FlightCapture := preload("res://pilot/flight_capture.gd")
const Circling := preload("res://pilot/circling.gd")
const Motion := preload("res://pilot/motion.gd")
const Combat := preload("res://pilot/combat.gd")
const NearField := preload("res://pilot/near_field.gd")
const Gunsight := preload("res://pilot/gunsight.gd")
const TurretInstruments := preload("res://pilot/turret_instruments.gd")
const Annunciator := preload("res://pilot/annunciator.gd")
const AlertStrip := preload("res://pilot/mfd/alert_strip.gd")
const AlarmLamp := preload("res://pilot/mfd/alarm_lamp.gd")

const InstrumentFont := preload("res://pilot/instrument_font.gd")

const FRAME := Color("161c23")
## What is painted on the metal: the left post, the right one, the left wing, the right one.
const MARKS := ["oxygen", "exit", "breakers", "supply"]
## What the red light makes of the metal of the cabin, and how fast it comes.
const RED_LIGHT := Color(2.0, 0.42, 0.36)
const RED_PER_S := 0.8
## The height of the windshield left above the MFDs, for a window 900 pixels high.
const BOARD_GLASS := 128.0
## The distance under which the radar shows a vessel as being alongside, in metres.
const ALONGSIDE_M := 1000.0
## Left on each side of an MFD.
const GAP := 5.0

var texts: RefCounted
var settings: Dictionary
var sky := WorldStore.new()
var windshield: Windshield
## The hyperspace passage over the windshield, off outside a jump.
var hyperspace := Hyperspace.new()
var glass := Glass.new()
var units: Array[MfdUnit] = []
var radar: RadarPanel
## The proximity alarm, heard until the player silences it.
var alarms := Alarms.new()
var hint := Label.new()
var _hint_until_ms := 0
var _notice := ""
## Whether the pilot looks at the MFDs rather than outside.
var at_board := false
var cabin := Cabin.new()
var dashboard: Dashboard
var throttle: ThrottleControl
var jump_lever: JumpLever
## True while the last order sent is a jump: its answer goes to the lever.
var _jump_pending := false
## The course of the jump of the `pilot` messages.
var _passage := JumpPassage.new()
var sound: CockpitSound
## The attack under way, given by `watch_combat`, with what shows it.
var combat: Combat
var near_field: NearField
var gunsight := Gunsight.new()
var instruments := TurretInstruments.new()
## What presses, shown by the strip of each MFD, by that of the gunner and by the lamp.
var annunciator: Annunciator
var gunner_strip: AlertStrip
var lamp: AlarmLamp
## How red the light of the vessel is, 0 to 1.
var red_share := 0.0
var _red := false
## True at the gunner's post: the sky fills the view and turns with the turret.
var manned := false
## Whether something over the view needs the mouse; the turret then lets it go.
var covered := false
## The scale of the drawing outside among those of `pilote.json`, and the images counted since the
## last decision.
var _drawing := 0
var _images := 0
var _images_s := 0.0
## The time the notice of an arrival stays shown.
var _notice_until_ms := 0
## When the answer to the last order leaves the pages; 0 without one.
var _answer_until_ms := 0
## Local diagnostic only; absent in normal play.
var _capture: FlightCapture
var _capture_departure_ms := -1


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	theme = Theme.new()
	theme.default_font = InstrumentFont.PANEL
	settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	if OS.get_environment("SILLAGE_NAV_CAPTURE") == "1":
		_capture = FlightCapture.new()
		sky.decision_trace_enabled = true
	var back := ColorRect.new()
	back.color = FRAME
	add_child(back)
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	windshield = Windshield.new(settings)
	windshield.capture_enabled = _capture != null
	add_child(windshield)
	near_field = NearField.new(settings.hull_light, settings.bases)
	add_child(near_field)
	add_child(hyperspace)
	glass.texts = texts
	sky.aim_settings = settings.aim
	glass.sky = sky
	glass.camera = windshield.camera
	add_child(glass)
	gunsight.texts = texts
	add_child(gunsight)
	instruments.texts = texts
	add_child(instruments)
	gunsight.target_stepped.connect(instruments.step_target)
	gunsight.target_nearest_asked.connect(instruments.select_nearest)
	gunsight.lock_asked.connect(instruments.lock)
	gunsight.range_asked.connect(instruments.next_range)
	radar = PanelRegistry.PANELS["radar"].instantiate()
	radar.texts = texts
	radar.traffic_entered.connect(_tell_traffic)
	alarms.hold_ms = int(float(radar.limits.hold_s) * 1000.0)
	glass.radar = radar
	annunciator = Annunciator.new(texts)
	annunciator.radar = radar
	glass.contact_settings = settings.contacts
	cabin.marks = PackedStringArray(MARKS.map(
			func(name: String) -> String: return texts.text("client.pilot.mark." + name)))
	add_child(cabin)
	# The left MFD is removed from the cockpit. The two retained positions are NAV and PROP.
	for first: String in settings.pages:
		var unit := MfdUnit.new(settings.page_keys, texts, units.size() + 1)
		unit.screen.sky = sky
		unit.screen.settings = settings
		unit.page_chosen.connect(show_page.bind(units.size()))
		unit.screen.depart_asked.connect(depart_asked.emit)
		unit.screen.clearance_asked.connect(clearance_asked.emit)
		unit.screen.jump_tuned.connect(_tune)
		unit.screen.nav_reset_asked.connect(_reset_nav)
		unit.screen.transponder_asked.connect(transponder_asked.emit)
		unit.screen.radar_asked.connect(radar_asked.emit)
		unit.screen.join_asked.connect(join_asked.emit)
		unit.screen.circle_asked.connect(circle_asked.emit)
		unit.screen.fuel_gift_asked.connect(fuel_gift_asked.emit)
		unit.screen.refuel_asked.connect(refuel_asked.emit)
		unit.strip.silence_asked.connect(silence_alarm)
		unit.strip.surrender_asked.connect(func() -> void: combat.surrender())
		add_child(unit)
		units.append(unit)
		show_page(first, units.size() - 1)
	hint.text = texts.text("client.aboard.close_screens")
	hint.add_theme_color_override("font_color", Color("#7f9aab"))
	hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(hint)
	visibility_changed.connect(_show_hint)
	dashboard = Dashboard.new(texts)
	dashboard.gaze_asked.connect(turn_eyes)
	dashboard.element_switched.connect(switch_element)
	dashboard.strip.silence_asked.connect(silence_alarm)
	dashboard.strip.surrender_asked.connect(func() -> void: combat.surrender())
	dashboard.show_elements(glass.shown)
	add_child(dashboard)
	lamp = dashboard.lamp
	lamp.pressed.connect(silence_alarm)
	gunner_strip = AlertStrip.new(texts)
	gunner_strip.bare = true
	add_child(gunner_strip)
	throttle = dashboard.throttle
	throttle.thrust_chosen.connect(thrust_asked.emit)
	dashboard.auto_asked.connect(auto_asked.emit)
	jump_lever = dashboard.jump_lever
	jump_lever.fire_asked.connect(_fire)
	sound = CockpitSound.new(settings.sound)
	add_child(sound)
	sound.danger_told.connect(silence_alarm)
	resized.connect(_lay_out)


func _ready() -> void:
	_lay_out()


## How to leave, told for a while when the view opens.
func _show_hint() -> void:
	hint.show()
	_hint_until_ms = Time.get_ticks_msec() + int(settings.hint_ms)


func _exit_tree() -> void:
	_arm(false)
	if _capture != null:
		_capture.stop()


## Shows the attacks `fight` plays, from the cockpit and from the turret.
func watch_combat(fight: Combat) -> void:
	combat = fight
	settings.sound.merge(fight.settings.sound)
	gunsight.combat = fight
	instruments.combat = fight
	fight.struck.connect(near_field.strike)
	fight.blown.connect(near_field.blast)
	annunciator.combat = fight


## Goes to the gunner's post, or back to the controls. The crew stops shooting while the player is
## at the turret.
func man_turret(taken: bool) -> void:
	manned = taken
	combat.at_turret = taken
	combat.trigger = false
	combat.release()
	gunsight.manned = taken
	if not taken:
		_arm(false)
	_lay_out()


## The angle of view of the post taken, in degrees along the width.
func field_of_view() -> float:
	return float(combat.settings.player.field_of_view if manned else settings.field_of_view)


## Gives the mouse to the turret, or back to the screen.
func _arm(wanted: bool) -> void:
	if gunsight.armed == wanted:
		return
	gunsight.armed = wanted
	if not wanted:
		combat.trigger = false
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED if wanted else Input.MOUSE_MODE_VISIBLE


## The scale of the cockpit: the one it is drawn at in a window 900 pixels high, less when the
## dashboard would be wider than the view.
func _zoom() -> float:
	return clampf(minf(size.y / 900.0, size.x / Dashboard.ROOM.x), 0.7, 1.6)


## Looking outside, the windshield down to the dashboard; looking at the board, a strip of it over
## the two MFDs, as large as they hold; at the turret, the sky alone.
func _lay_out() -> void:
	var zoom := _zoom()
	var top := size.y if manned else roundf(BOARD_GLASS * zoom) if at_board \
			else size.y - Dashboard.ROOM.y * zoom
	cabin.visible = not manned
	cabin.size = size
	cabin.zoom = zoom
	cabin.bar = 0.0 if at_board else 30.0 * zoom
	cabin.dash = top
	cabin.slope = 0.0 if at_board else 68.0 * zoom
	cabin.hump = 400.0 * zoom
	var room := (PanelKeys.KEY.x + 24.0) * zoom
	cabin.pillar = Vector2(room, room) if at_board else Vector2(30.0, 76.0) * zoom
	cabin.queue_redraw()
	var upper := Rect2(0, 0, size.x, top if manned else top + cabin.slope)
	for part: Control in [windshield, near_field, hyperspace, glass, gunsight, instruments]:
		part.position = upper.position
		part.size = upper.size
	glass.zoom = zoom
	glass.figures = not at_board
	glass.clear = Rect2(cabin.pillar.y + 18.0 * zoom, cabin.bar,
			size.x - 2.0 * (cabin.pillar.y + 18.0 * zoom), upper.size.y - cabin.bar - 14.0 * zoom)
	glass.sill = Rect2(size.x / 2.0 - cabin.hump * 1.2, top - 44.0 * zoom, cabin.hump * 2.4, size.y)
	glass.manned = manned
	if manned:
		glass.clear = Rect2(Vector2.ZERO, upper.size).grow(-50.0 * zoom)
		glass.sill = Rect2()
	hint.add_theme_font_size_override("font_size", roundi(PanelKeys.FONT_SIZE * zoom))
	hint.position = Vector2(0.0, 0.0)
	hint.size = Vector2(size.x, 30.0 * zoom)
	gunner_strip.position = Vector2(0.0, 14.0)
	gunner_strip.size = Vector2(size.x, 52.0 * zoom)
	dashboard.size = size
	if at_board:
		dashboard.place_board(top, zoom)
	else:
		dashboard.place_outside(top, zoom)
	for index in units.size():
		var width := size.x / units.size()
		units[index].size = size
		units[index].visible = at_board and not manned
		units[index].place(Rect2(width * index + GAP, top + 6.0, width - 2.0 * GAP,
				size.y - top - 10.0), zoom)
	dashboard.visible = not manned
	gunner_strip.visible = manned
	instruments.visible = manned
	_refresh_keys()


## Turns the eyes to the MFDs, or back outside.
func turn_eyes() -> void:
	at_board = not at_board
	for unit in units:
		unit.screen.typing = false
	_lay_out()


## Looks outside again; false when the pilot already did.
func look_outside() -> bool:
	if not at_board:
		return false
	turn_eyes()
	return true


## Shows or hides an element of the windshield.
func switch_element(element: String) -> void:
	glass.shown[element] = not glass.shown[element]
	dashboard.show_elements(glass.shown)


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
	screen.refuel_armed = false
	if page == MfdScreen.RADAR:
		screen.radar = radar
		radar.font = screen.font
		screen.add_child(radar)
		radar.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_refresh_keys()


func _refresh_keys() -> void:
	for unit in units:
		unit.refresh()


## Whether a PLAN search takes the keys.
func typing() -> bool:
	return units.any(func(unit: MfdUnit) -> bool: return unit.screen.typing)


## A key of the keyboard: true when a PLAN search being typed took it (Escape and E included).
func take_key(event: InputEventKey) -> bool:
	for unit in units:
		if unit.screen.typing:
			unit.screen.type_key(event)
			unit.refresh()
			return true
	return false


## The vessels of the other players the data link and the radio reach.
func linked_vessels() -> Array:
	return sky.operational().get("vessel", {}).get("links", [])


## The class of the vessel held alongside ours, the tanker filling our tank or the one we go around;
## empty without one, or when the radar does not show it.
func _class_beside() -> String:
	var held: Array[String] = []
	var apart: Array[String] = []
	for link: Dictionary in linked_vessels():
		(held if link.status in ["alongside", "joined"] else apart).append(str(link.registration))
	# The message names the tanker by its name, the radar by its registration: it is the one here.
	var filling: bool = sky.operational().get("vessel", {}).get("refuel", {}).get("status") == "filling"
	for blip: Dictionary in radar.blips:
		var away := Vector2(blip.to[0], blip.to[1]).length()
		# A vessel without a player is in no link: it drifts with ours.
		var joined: bool = sky.adrift() and not combat.showing() and away <= RadarPanel.HELD_M \
				and not str(blip.registration) in apart
		if str(blip.registration) in held or filling and away < ALONGSIDE_M or joined \
				or _centre_of(blip, away):
			return str(blip.vessel_class)
	return ""


## Whether `blip`, `away` metres from ours, is the vessel we go around and is still at the centre.
func _centre_of(blip: Dictionary, away: float) -> bool:
	var circle := sky.circling()
	return not circle.is_empty() and str(blip.registration) == str(circle.registration) \
			and away <= 2.0 * float(circle.radius_m)


## Where the vessel we go around is seen from ours, for the radar and the near field.
func _follow_circle(now: int) -> void:
	var circle := sky.circling()
	radar.companion = {}
	near_field.around = {}
	if circle.is_empty():
		return
	var time := sky.world_ms(now)
	var out: Vector2 = Motion.position(Circling.out(circle, time))
	near_field.around = {"distance": out.length(), "radius": float(circle.radius_m),
			"turned": Circling.turned(circle, time)}
	for blip: Dictionary in radar.blips:
		if blip.registration != "" and _centre_of(blip, Vector2(blip.to[0], blip.to[1]).length()):
			radar.companion = {"registration": str(circle.registration), "at": [-out.x, -out.y]}


## What the game has to tell, shown on the strip of an MFD until `clear_notice`.
func show_notice(text: String) -> void:
	_notice_until_ms = 0
	_notice = text


func clear_notice(text: String) -> void:
	if _notice == text:
		_notice = ""


## The answer to an order, shown on every PLAN, DATA and RADAR page, and on the lever for a jump.
func depart_result(answer: Dictionary) -> void:
	if answer.get("type") != "intent.result" or answer.get("outcome") != "accepted":
		_say("notice")
	if _jump_pending:
		_jump_pending = false
		jump_lever.result(answer)
	var accepted: bool = answer.get("type") == "intent.result" and answer.get("outcome") == "accepted"
	radar.answer = {"refused": not accepted, "text": texts.text("client.mfd.plan.accepted") if accepted
			else texts.text(str(answer.get("reason", "client.feed_failed")), answer.get("params", {}))}
	_answer_until_ms = Time.get_ticks_msec() + int(settings.answer_ms)
	for unit in units:
		unit.screen.answer = answer
		unit.refresh()


func _clear_answer() -> void:
	_answer_until_ms = 0
	radar.answer = {}
	for unit in units:
		unit.screen.answer = {}
	_refresh_keys()


func take_sky(message: Dictionary) -> void:
	sky.take_sky(message)


## A `pilot` message: kept; `unavailable` while the view is open closes it.
func take_pilot(message: Dictionary, now_ms: int) -> void:
	if message.get("state") == "on":
		_resume_feed()
	var known := sky.on()
	var moored := sky.moored()
	var cut_short := sky.cut_short
	sky.take_pilot(message, now_ms)
	_capture_projection(message)
	if known and sky.on():
		if sky.moored() != moored:
			_say("release" if moored else "clamp")
			if not moored:
				_tell_arrival(now_ms)
		if sky.cut_short and not cut_short:
			_say("notice")
	_follow_lever(now_ms)
	# What a page can do changes with the berth and the flight.
	_refresh_keys()
	if message.get("state") != "on" and visible and not manned:
		closed.emit()


## A flight ends by itself at the berth: whoever is at the controls or at the turret is told.
func _tell_arrival(now_ms: int) -> void:
	show_notice(texts.text("client.pilot.docked",
			{"station": str(sky.pilot.vessel.berth)}))
	_notice_until_ms = now_ms + int(settings.docked_notice_ms)


func take_systems(message: Dictionary, now_ms: int) -> void:
	if message.get("state") == "on":
		_resume_feed()
	sky.take_systems(message, now_ms)
	_capture_projection(message)
	_follow_lever(now_ms)
	_refresh_keys()


## The first projection of a departure freezes the complete flight and profile for this capture.
func _capture_projection(message: Dictionary) -> void:
	if _capture == null or message.get("state") != "on":
		return
	var flight: Dictionary = message.get("flight", {})
	if not flight.is_empty():
		var departure_ms := int(flight.get("departure_ms", -1))
		if departure_ms >= 0 and departure_ms != _capture_departure_ms:
			_capture_departure_ms = departure_ms
			_capture.begin(flight, str(message.get("frame", "")), sky.time_rate)
	elif _capture.active():
		if sky.moored():
			_capture.finish("docked")
		elif sky.cut_short:
			_capture.finish("flight_interrupted")


func _resume_feed() -> void:
	sky.stopped = false
	for unit in units:
		unit.screen.ended = false


## The answer to an order of the thrust lever: a refusal is shown like that of a departure.
func thrust_result(answer: Dictionary) -> void:
	if answer.get("type") != "intent.result" or answer.get("outcome") != "accepted":
		throttle.give_up()
		depart_result(answer)


## When the flight under way arrives, in world ms; 0 without one, or by hand, which leads nowhere by
## itself.
func _arrival_ms() -> float:
	var flight: Dictionary = sky.pilot.get("flight", {})
	return 0.0 if flight.has("manual") else float(flight.get("arrival_ms", 0))


## The lamp of the lever from the vessel pushed last: with its flight not yet arrived.
func _follow_lever(now_ms: int) -> void:
	var flight: Dictionary = sky.pilot.get("flight", {})
	if sky.world_ms(now_ms) >= float(flight.get("arrival_ms", 0)):
		flight = {}
	var preparing := jump_lever.state in [JumpLever.CHARGING, JumpLever.HELD]
	jump_lever.follow(sky.operational().get("vessel", {}), flight)
	if preparing and jump_lever.state == JumpLever.READY:
		_say("ready")


## A sound played once, for whoever sits at the controls only.
func _say(what: String) -> void:
	if visible:
		sound.play(what)


## The engines and the jump field heard at `now_ms`, the thrust lever at what the engines give or
## what the pilot commands: nothing once the view is closed.
func _hear(now_ms: int, delta: float) -> void:
	var heard := visible and sky.on()
	var vessel: Dictionary = sky.pilot.get("vessel", {})
	var flight: Dictionary = sky.pilot.get("flight", {})
	var given := Flight.signed_share(sky, sky.world_ms(now_ms),
			float(vessel.get("max_acceleration_mm_s2", 0))) if heard else 0.0
	var thrust := absf(given)
	if heard:
		thrust = maxf(thrust, Flight.circling_thrust(sky, sky.world_ms(now_ms)) * 1000.0
				/ maxf(float(vessel.get("max_acceleration_mm_s2", 0)), 1.0))
	var field: float = Hyperspace.intensity(hyperspace.phase, hyperspace.progress).warp \
			if heard else 0.0
	sound.follow(thrust, field, delta)
	if heard and flight.has("manual") and not sky.ran_dry(now_ms):
		var command := float(flight.manual.setpoint) / 10000.0
		throttle.follow(-command if bool(flight.manual.get("backward", false)) else command)
	else:
		throttle.follow(given if given != 0.0 else thrust)
	dashboard.show_autopilot(heard and not flight.is_empty() and not flight.has("manual")
			and sky.world_ms(now_ms) < float(flight.arrival_ms))


## The jump as PLAN sets it, given to the lever.
func _tune(to: String, overdrive_pct: int, orbit: Dictionary) -> void:
	jump_lever.tune(to, overdrive_pct, orbit)


## RESET NAV: every PLAN page loses its programming; the kernel forgets the destination.
func _reset_nav() -> void:
	for unit in units:
		unit.screen.clear_plan()
		unit.refresh()
	nav_reset_asked.emit()


## TIRER. A body no orbit was set for takes the one PLAN opens with.
func _fire(to: String, overdrive_pct: int, orbit: Dictionary) -> void:
	_jump_pending = true
	if orbit.is_empty():
		orbit = PlanPage.opening_orbit(sky, to)
	jump_asked.emit(to, overdrive_pct, orbit)


## The passage over the windshield from the jump of the last `pilot` message, played until
## the emergence ends.
func _play_jump(now_ms: int) -> void:
	var vessel: Dictionary = sky.pilot.get("vessel", {})
	var window: Dictionary = vessel.get("jump", {})
	var shown := _passage.at(window, sky.world_ms(now_ms), sky.time_rate,
			settings.get("jump_effect_ms", {}))
	if shown[0] != hyperspace.phase or shown[0] != Hyperspace.OFF:
		show_jump(shown[0], shown[1])


## The phase of a jump and its progress, 0 to 1: the passage over the windshield.
func show_jump(phase: String, progress: float) -> void:
	hyperspace.show_phase(phase, progress)


func take_radar(message: Dictionary) -> bool:
	sky.take_radar(message)
	radar.time_rate = sky.time_rate
	radar.quiet = _converging_place(Time.get_ticks_msec())
	radar.passive = combat != null and combat.passive
	var taken: bool = radar.receive(message, Time.get_ticks_msec())
	# A vessel that appears or is lost changes what the page can do.
	_refresh_keys()
	return taken


## The agent has ended: the time stops at the last message, the MFDs say so.
func end() -> void:
	sky.stopped = true
	if _capture != null and _capture.active():
		_capture.finish("feed_interrupted")
		_capture_departure_ms = -1
	for unit in units:
		unit.screen.ended = true
	radar.end()


## What the turret can select: the attacker, then the contacts of the radar, in the frame of the
## vessel. Nothing when the radar is out of order: the gunner then aims by eye.
func _targets(now: int) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	if not combat.radar_works():
		return found
	var attacker := str(combat.attack.get("registration", "")) if combat.showing() else ""
	if combat.showing():
		found.append({"id": attacker, "vessel_class": str(combat.attack.get("vessel_class", "")),
				"at": combat.attacker, "hostile": true,
				"closing_m_s": combat.closing_m_s()})
	if not sky.on():
		return found
	var vessel := windshield.camera.basis * windshield.turn.inverse()
	var world_s := maxf(float(radar.duration_ms) / 1000.0 * sky.time_rate, 0.001)
	for contact: Dictionary in glass.contacts(now):
		var blip: Dictionary = contact.blip
		if combat.showing() and str(blip.registration) == attacker:
			continue
		var way := vessel.inverse() * (contact.way as Vector3)
		found.append({"id": str(blip.registration), "vessel_class": str(blip.vessel_class),
				"at": way * float(contact.distance), "hostile": false,
				"closing_m_s": (Vector2(blip.from[0], blip.from[1]).length()
						- Vector2(blip.to[0], blip.to[1]).length()) / world_s})
	return found


## The unit that shows RADAR, or null.
func _radar_unit() -> MfdUnit:
	for unit in units:
		if unit.screen.radar != null:
			return unit
	return null


func _tell_traffic() -> void:
	if visible and combat != null and combat.radar_works() and not combat.fighting() \
			and alarms.sounding == 0:
		_say("traffic")


## Stops the alarm of the dangers of the moment; what tells them on the screens stays.
func silence_alarm() -> void:
	alarms.acknowledge()


## Whether every course converges here by nature: at a berth, at the end of a flight, beside a
## station. No alert is given there.
func _converging_place(now: int) -> bool:
	if not sky.on() or sky.moored():
		return true
	var near := _stations_near(now)
	radar.take_stations(near)
	var left := _arrival_ms() - sky.world_ms(now)
	if left > 0.0 and left < float(radar.limits.within_s) * 1000.0 * sky.time_rate:
		return true
	var port_m := float(radar.limits.port_km) * 1000.0
	for station: Dictionary in near:
		if Vector2(station.at[0], station.at[1]).length() < port_m:
			return true
	return false


## The stations in orbit within the farthest scale of the radar, each {name, at} from the vessel.
func _stations_near(now: int) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	var time := sky.world_ms(now)
	var farthest := float(radar.scales[-1]) * 1000.0
	for dock: Dictionary in sky.docks:
		if dock.get("latitude_ndeg") != null:
			continue
		var there := sky.to_dock(dock, time)
		if there.length() <= farthest:
			found.append({"name": str(dock.name), "at": [there.x, there.y]})
	return found


## Gives the alarm what comes at the vessel: the attacker, heard all over the vessel, or, from the
## cockpit, the contacts on a conflicting course.
func _follow_alarm(now: int) -> void:
	var causes: Dictionary[String, int] = {}
	if combat != null and combat.fighting():
		causes[str(combat.attack.get("registration", ""))] = _threat_level()
	elif visible:
		for alert: Dictionary in radar.alerts:
			causes[str(alert.blip.registration)] = int(alert.level)
		if not _braking(now).is_empty():
			causes["braking"] = Alarms.CAUTION
		if _ground(now).has("in_s"):
			causes["ground"] = Alarms.DANGER
	alarms.take(causes, now)
	sound.warn(alarms.sounding)
	_red = alarms.level == Alarms.DANGER and (_red or alarms.sounding < Alarms.DANGER)


## The braking the pilot must not miss: {in_s, missed}, from the warning of the kernel to the braking
## point; empty otherwise.
func _braking(now: int) -> Dictionary:
	var hand := Flight.by_hand(sky.pilot.get("flight", {}))
	if not sky.on() or not hand.has("warned") and not hand.has("missed"):
		return {}
	return {"missed": bool(hand.get("missed", false)), "in_s": maxf(float(hand.get("braking_ms", 0))
			- sky.world_ms(now), 0.0) / 1000.0 / maxf(sky.time_rate, 0.001)}


## The body a vessel nobody steers falls on (specs/noyau/pilotage-auto-manuel.md, 4.5): {in_s} from
## the warning of the kernel to the braking off it, {tug} when a tug does it; empty otherwise.
func _ground(now: int) -> Dictionary:
	if not sky.on():
		return {}
	if sky.pilot.has("ground_ms"):
		return {"in_s": maxf(float(sky.pilot.ground_ms) - sky.world_ms(now), 0.0) / 1000.0
				/ maxf(sky.time_rate, 0.001)}
	return {"tug": true} if bool(sky.pilot.get("flight", {}).get("assisted", false)) else {}


## The light of a submarine at action stations: red once the danger has been told, or silenced,
## and as long as it lasts. The screens and the keys, lit from inside, keep their colours.
func _redden(delta: float) -> void:
	red_share = move_toward(red_share, 1.0 if _red else 0.0, delta * RED_PER_S)
	var light := Color.WHITE.lerp(RED_LIGHT, red_share)
	cabin.modulate = light
	dashboard.self_modulate = light


## An attacker is a danger once it can fire.
func _threat_level() -> int:
	return Alarms.CAUTION if combat.approaching() or combat.warned() else Alarms.DANGER


## Shows on the radar and on the glass who comes at the vessel: the attacker, or else the contacts
## on a conflicting course.
func _watch(now: int) -> void:
	var threat := {}
	if combat.fighting() and combat.radar_works():
		var out := windshield.camera.basis * windshield.turn.inverse() * combat.attacker
		threat = {"registration": str(combat.attack.get("registration", "")),
				"vessel_class": str(combat.attack.get("vessel_class", "")), "at": [out.x, -out.z],
				"level": _threat_level()}
	radar.threat = threat
	if combat.fighting() or not combat.radar_works():
		radar.alerts.clear()
	else:
		radar.alerts = radar.conflicts(now)
	var unit := _radar_unit()
	radar.meeting = {} if unit == null else unit.screen.meeting()
	radar.circle = {} if unit == null else unit.screen.circle()


## What presses the most, as the annunciator reads it.
func alert_said(now: int) -> Dictionary:
	return annunciator.read(sky.ran_dry(now), _braking(now), _ground(now))


## Shows what presses on the strips and the lamp. The last MFD and the strip of the dashboard tell
## what the game has to tell only when no alert is on.
func _tell_alerts(now: int) -> void:
	var said := alert_said(now)
	var pressing: bool = said.level >= Alarms.CAUTION
	var sounds := alarms.sounding >= Alarms.CAUTION
	var yielding := annunciator.yielding()
	for index in units.size():
		units[index].strip.tell(said, sounds, _notice if index == units.size() - 1
				and not pressing else "", yielding)
	dashboard.strip.tell(said, sounds, "" if pressing else _notice, yielding)
	if manned:
		gunner_strip.tell(said if pressing or not said.idle else {"level": 0, "cells": []}, sounds,
				"" if pressing else _notice)
	lamp.level = said.level


## The world time left before the arrival, as NAV writes it; empty without a flight under way.
func _time_to_arrival(now: int) -> String:
	var left := _arrival_ms() - sky.world_ms(now)
	return MfdScreen.span(left) if sky.on() and left > 0.0 else ""


## Draws what is outside with fewer pixels when the images take too long to come: the scale steps
## down each time their mean over a while exceeds the limit, and never goes up again.
func _lighten(delta: float) -> void:
	var limits: Dictionary = settings.drawing
	if not visible or delta > float(limits.pause_s):
		return
	_images += 1
	_images_s += delta
	if _images_s < float(limits.over_s):
		return
	var slow := _images_s / _images * 1000.0 > float(limits.slow_ms)
	_images = 0
	_images_s = 0.0
	if slow and _drawing + 1 < limits.scales.size():
		_drawing += 1
		windshield.viewport.scaling_3d_scale = limits.scales[_drawing]
		near_field.viewport.scaling_3d_scale = limits.scales[_drawing]


func _process(delta: float) -> void:
	_lighten(delta)
	var now := Time.get_ticks_msec()
	var look := combat.aim() if manned else Basis.IDENTITY
	var angle := field_of_view()
	_follow_circle(now)
	if visible and sky.on():
		if _capture != null and _capture.active():
			sky.nose_decision = {}
			sky.horizon_decision = {}
		windshield.turn = look
		windshield.camera.fov = angle
		glass.scene = windshield.show_sky(sky, now)
		if _capture != null and _capture.active():
			_capture.sample_frame(sky, windshield, glass.scene, now,
					"turret" if manned else "board" if at_board else "cockpit")
		elif _capture != null and sky.moored():
			_capture.stage_predeparture(sky, windshield, now)
		_play_jump(now)
	elif _capture != null and _capture.active():
		_capture.not_rendered()
	if combat != null and visible:
		combat.moored = sky.on() and sky.moored()
		_watch(now)
		if manned:
			instruments.show_targets(_targets(now), radar.state)
			instruments.arrival = _time_to_arrival(now)
			combat.designate(instruments.target())
		gunsight.target = instruments.target()
		glass.radar_works = combat.radar_works()
		glass.marked.clear()
		if combat.showing():
			glass.marked.append(str(combat.attack.get("registration", "")))
		if manned and not gunsight.target.is_empty():
			glass.marked.append(str(gunsight.target.id))
		gunsight.field_of_view = angle
		near_field.beside = _class_beside()
		near_field.show_stations(combat, sky, now, glass.scene, windshield.attitude, delta)
		near_field.show_fight(combat, look, windshield.sunlight, angle, delta)
		_arm(manned and not covered)
	_follow_alarm(now)
	_redden(delta)
	if _notice_until_ms > 0 and now > _notice_until_ms:
		show_notice("")
	if _answer_until_ms > 0 and now > _answer_until_ms:
		_clear_answer()
	if visible:
		hint.visible = now < _hint_until_ms
		_tell_alerts(now)
	_hear(now, delta)
