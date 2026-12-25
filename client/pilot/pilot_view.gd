extends Control
## The pilot view (specs/noyau/vue-pilote.md, section 3.5), opened by E at the console of the
## bridge: the windshield above, with its symbols, the two right MFDs below, laid out as in
## the prototype (tools/deck/cockpit/cockpit.gd). The MFDs follow specs/noyau/mfd-pilote.md. It
## writes nothing in the world and sends no request: every value comes from the pushed messages.

signal closed
## DÉPART was pressed on a PLAN page (specs/noyau/ordre-de-depart.md, 3.4).
signal depart_asked(to: String, acceleration_mm_s2: int)
## TIRER was pressed on the lever: the station and the overdrive, in percent
## (specs/noyau/saut-et-emergence.md).
signal jump_asked(to: String, overdrive_pct: int, orbit: Dictionary)
## DÉGAGER on PLAN: the vessel leaves its berth for a point far enough to jump.
signal clearance_asked(to: String, acceleration_mm_s2: int, distance_m: int)
signal propulsion_set_asked(target: String, value: String)
## RESET NAV on PLAN: the engines stop and the nav computer is cleared.
signal nav_reset_asked
## The transponder key of COMM: the state wanted.
signal transponder_asked(on: bool)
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
const CockpitSound := preload("res://pilot/cockpit_sound.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const Circling := preload("res://pilot/circling.gd")
const Combat := preload("res://pilot/combat.gd")
const NearField := preload("res://pilot/near_field.gd")
const Gunsight := preload("res://pilot/gunsight.gd")
const TurretInstruments := preload("res://pilot/turret_instruments.gd")
const Annunciator := preload("res://pilot/annunciator.gd")
const AlertStrip := preload("res://pilot/mfd/alert_strip.gd")
const AlarmLamp := preload("res://pilot/mfd/alarm_lamp.gd")

## The share of the height given to the windshield.
const GLASS := 0.46
const FRAME := Color("161c23")
## The distance under which the radar shows a vessel as being alongside, in metres.
const ALONGSIDE_M := 1000.0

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
var _notice := ""
## The MFD shown enlarged, or -1.
var zoomed := -1
var _shade := ColorRect.new()
var throttle_bar := VBoxContainer.new()
## The right column: the throttle, then the jump lever under it.
var controls := VBoxContainer.new()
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


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	var back := ColorRect.new()
	back.color = FRAME
	add_child(back)
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	windshield = Windshield.new(settings)
	add_child(windshield)
	near_field = NearField.new(Color(settings.ambient_light))
	add_child(near_field)
	add_child(hyperspace)
	glass.texts = texts
	sky.route_settings = settings.get("route", {})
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
	radar.join_pressed.connect(_join_from_radar)
	radar.traffic_entered.connect(_tell_traffic)
	alarms.hold_ms = int(float(radar.limits.hold_s) * 1000.0)
	glass.radar = radar
	annunciator = Annunciator.new(texts)
	annunciator.radar = radar
	glass.contact_settings = settings.contacts
	_shade.color = Color(0, 0, 0, 0.72)
	_shade.visible = false
	add_child(_shade)
	# The left MFD is removed from the cockpit. The two retained positions are NAV and PROP.
	for first: String in settings.pages.slice(0, 2):
		var unit := MfdUnit.new(settings.page_keys, texts)
		unit.screen.sky = sky
		unit.screen.settings = settings
		unit.page_chosen.connect(show_page.bind(units.size()))
		unit.enlarge_asked.connect(_enlarge.bind(units.size()))
		unit.screen.depart_asked.connect(depart_asked.emit)
		unit.screen.clearance_asked.connect(clearance_asked.emit)
		unit.screen.jump_target_chosen.connect(_aim)
		unit.screen.nav_reset_asked.connect(_reset_nav)
		unit.screen.transponder_asked.connect(transponder_asked.emit)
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
	add_child(hint)
	lamp = AlarmLamp.new(texts)
	lamp.pressed.connect(silence_alarm)
	add_child(lamp)
	gunner_strip = AlertStrip.new(texts)
	gunner_strip.bare = true
	add_child(gunner_strip)
	throttle_bar.alignment = BoxContainer.ALIGNMENT_BEGIN
	throttle_bar.add_theme_constant_override("separation", 8)
	controls.add_theme_constant_override("separation", 24)
	controls.add_child(throttle_bar)
	jump_lever = JumpLever.new(texts)
	jump_lever.fire_asked.connect(_fire)
	controls.add_child(jump_lever)
	add_child(controls)
	sound = CockpitSound.new(settings.sound)
	add_child(sound)
	resized.connect(_lay_out)


func _ready() -> void:
	_lay_out()


func _exit_tree() -> void:
	_arm(false)


## Shows the attacks `fight` plays, from the cockpit and from the turret.
func watch_combat(fight: Combat) -> void:
	combat = fight
	settings.sound.merge(fight.settings.sound)
	gunsight.combat = fight
	instruments.combat = fight
	fight.struck.connect(near_field.strike)
	annunciator.combat = fight


## Goes to the gunner's post, or back to the controls. The crew stops shooting while the player is
## at the turret.
func man_turret(taken: bool) -> void:
	manned = taken
	zoomed = -1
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


## The windshield on the upper part, the three MFDs side by side below, each a square; an
## enlarged MFD in the middle, over the rest darkened.
func _lay_out() -> void:
	var upper := Rect2(0, 0, size.x, size.y * (1.0 if manned else GLASS))
	for part: Control in [windshield, near_field, hyperspace, glass, gunsight, instruments]:
		part.position = upper.position
		part.size = upper.size
	hint.position = Vector2(12, 8)
	gunner_strip.position = Vector2(0.0, 14.0)
	gunner_strip.size = Vector2(size.x, 40.0)
	_shade.position = Vector2.ZERO
	_shade.size = size
	var lower := size.y - upper.end.y
	var controls_width := 190.0
	var gap := 28.0
	var side := minf(lower - MfdUnit.BAR - 32.0,
			(size.x - controls_width - gap) / 2.0 - 2.0 * (MfdUnit.KEY.x + 24.0))
	side = maxf(side, 40.0)
	for index in units.size():
		var unit := units[index]
		unit.size = size
		unit.visible = not manned and (zoomed < 0 or zoomed == index)
		if index == zoomed:
			var large := maxf(minf(size.y - MfdUnit.BAR - 40.0, size.x - 4.0 * MfdUnit.KEY.x), 40.0)
			unit.place(Rect2((size.x - large) / 2.0, 8.0, large, large), size.x, 6.0)
		else:
			var room := (size.x - controls_width - gap) / units.size()
			var middle := room * (index + 0.5)
			unit.place(Rect2(middle - side / 2.0, upper.end.y + 12.0, side, side), room - 8.0)
	# The lamp stands between the two MFDs, clear of their keys.
	var middle_gap := maxf((size.x - controls_width - gap) / units.size() - side
			- 2.0 * (MfdUnit.KEY.x + MfdUnit.GAP), 12.0)
	lamp.size = Vector2(minf(middle_gap - 8.0, 84.0), 36.0)
	lamp.position = Vector2((size.x - controls_width - gap) / 2.0 - lamp.size.x / 2.0,
			upper.end.y + 18.0)
	lamp.visible = not manned
	gunner_strip.visible = manned
	glass.visible = not manned
	instruments.visible = manned
	controls.visible = not manned
	controls.position = Vector2(size.x - controls_width, upper.end.y + 20.0)
	controls.size = Vector2(controls_width - 12.0, lower - 28.0)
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
	var out: Vector2 = Circling.state(circle, time).out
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
	for unit in units:
		unit.screen.answer = answer
		unit.refresh()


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
	if known and sky.on():
		if sky.moored() != moored:
			_say("release" if moored else "clamp")
			if not moored:
				_tell_arrival(now_ms)
		if sky.cut_short and not cut_short:
			_say("notice")
	_refresh_throttle()
	_follow_lever(now_ms)
	if message.get("state") != "on" and visible and not manned:
		closed.emit()


## A flight ends by itself at the berth: whoever is at the controls or at the turret is told.
func _tell_arrival(now_ms: int) -> void:
	show_notice(texts.text("client.pilot.docked",
			{"station": str(sky.operational().get("vessel", {}).get("berth", ""))}))
	_notice_until_ms = now_ms + int(settings.docked_notice_ms)


func take_systems(message: Dictionary, now_ms: int) -> void:
	if message.get("state") == "on":
		_resume_feed()
	sky.take_systems(message, now_ms)
	_follow_lever(now_ms)


func _resume_feed() -> void:
	sky.stopped = false
	for unit in units:
		unit.screen.ended = false


func _refresh_throttle() -> void:
	for child in throttle_bar.get_children():
		child.queue_free()
	var title := Label.new()
	title.text = "COMMANDES DE GAZ"
	title.add_theme_color_override("font_color", Color("#7f9aab"))
	throttle_bar.add_child(title)
	var vessel: Dictionary = sky.operational().get("vessel", {})
	var propulsion: Array = vessel.get("propulsion", [])
	var engine: Dictionary = propulsion[0] if not propulsion.is_empty() else {}
	var levels: Array = engine.get("levels", [])
	if levels.is_empty():
		# The control remains visible while the first authoritative systems projection is
		# unavailable. The server still validates the key against its catalogue.
		engine = {"engine": "thruster"}
		levels = [
			{"key": "idle", "label": "ARRÊT", "order": 0},
			{"key": "cruise", "label": "CROISIÈRE", "order": 1},
			{"key": "full", "label": "PLEINE PUISSANCE", "order": 2},
		]
	var control := ThrottleControl.new()
	control.configure(str(engine.get("engine", "")), levels)
	control.level_chosen.connect(propulsion_set_asked.emit)
	throttle_bar.add_child(control)


## The lamp of the lever from the vessel pushed last: with its flight not yet arrived.
func _follow_lever(now_ms: int) -> void:
	var flight: Dictionary = sky.pilot.get("flight", {})
	if sky.world_ms(now_ms) >= float(flight.get("arrival_ms", 0)):
		flight = {}
	var charging := jump_lever.state == JumpLever.CHARGING
	var speed: Array = sky.pilot.get("velocity_mm_s", [0, 0])
	# From an orbit the vessel jumps as it is: no braking.
	var too_fast := sky.orbiting().is_empty() \
			and Vector2(float(speed[0]), float(speed[1])).length() / 1000.0 \
			> float(settings.jump_entry_speed_m_s)
	jump_lever.follow(sky.operational().get("vessel", {}), flight, too_fast)
	if charging and jump_lever.state == JumpLever.READY:
		_say("ready")


## A sound played once, for whoever sits at the controls only.
func _say(what: String) -> void:
	if visible:
		sound.play(what)


## The engines and the jump field heard at `now_ms`: nothing once the view is closed.
func _hear(now_ms: int, delta: float) -> void:
	var heard := visible and sky.on()
	var vessel: Dictionary = sky.pilot.get("vessel", {})
	var thrust := Flight.thrust_share(sky.pilot.get("flight", {}), sky.world_ms(now_ms),
			float(vessel.get("max_acceleration_mm_s2", 0))) if heard else 0.0
	if heard:
		thrust = maxf(thrust, Flight.circling_thrust(sky, sky.world_ms(now_ms)) * 1000.0
				/ maxf(float(vessel.get("max_acceleration_mm_s2", 0)), 1.0))
	var field: float = Hyperspace.intensity(hyperspace.phase, hyperspace.progress).warp \
			if heard else 0.0
	sound.follow(thrust, field, delta)


## The station of the jump chosen on PLAN, given to the lever.
func _aim(to: String, distance_m: float, overdrive_pct: int, orbit: Dictionary) -> void:
	jump_lever.aim(to, distance_m, overdrive_pct, orbit)


## RESET NAV: the lever loses its target and every PLAN page its programming.
func _reset_nav() -> void:
	jump_lever.clear()
	for unit in units:
		unit.screen.clear_plan()
		unit.refresh()
	nav_reset_asked.emit()


func _fire(to: String, overdrive_pct: int, orbit: Dictionary) -> void:
	_jump_pending = true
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
	var taken: bool = radar.receive(message, Time.get_ticks_msec())
	# A vessel that appears or is lost changes what the page can do.
	for unit in units:
		if unit.screen.radar != null:
			unit.refresh()
	return taken


## The agent has ended: the time stops at the last message, the MFDs say so.
func end() -> void:
	sky.stopped = true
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


## JOINDRE pressed on the page itself does what its key does.
func _join_from_radar() -> void:
	var unit := _radar_unit()
	if unit != null:
		unit.press(MfdScreen.JOIN_KEY)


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
	var left := float(sky.pilot.get("flight", {}).get("arrival_ms", 0)) - sky.world_ms(now)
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
	var here := sky.vessel(now)
	var farthest := float(radar.scales[-1]) * 1000.0
	for dock: Dictionary in sky.docks:
		if dock.get("latitude_ndeg") != null:
			continue
		var there := sky.from_frame(str(dock.body), time) - here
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
	alarms.take(causes, now)
	sound.warn(alarms.sounding)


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


## Shows what presses on the strips and the lamp. The last MFD tells what the game has to tell; one
## enlarged tells it only when no alert is on.
func _tell_alerts(now: int) -> void:
	var said := annunciator.read(sky.ran_dry(now))
	var pressing: bool = said.level >= Alarms.CAUTION
	var sounds := alarms.sounding >= Alarms.CAUTION
	var yielding := annunciator.yielding()
	for index in units.size():
		var tells := not pressing if index == zoomed else index == units.size() - 1
		units[index].strip.tell(said, sounds, _notice if tells else "", yielding)
	if manned:
		gunner_strip.tell(said if pressing or not said.idle else {"level": 0, "cells": []}, sounds,
				"" if pressing else _notice)
	lamp.level = said.level


## The world time left before the arrival, as NAV writes it; empty without a flight under way.
func _time_to_arrival(now: int) -> String:
	var left := float(sky.pilot.get("flight", {}).get("arrival_ms", 0)) - sky.world_ms(now)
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
		windshield.turn = look
		windshield.camera.fov = angle
		glass.scene = windshield.show_sky(sky, now)
		_play_jump(now)
	if combat != null and visible:
		combat.moored = sky.on() and sky.moored()
		_watch(now)
		if manned:
			instruments.show_targets(_targets(now), radar.state)
			instruments.arrival = _time_to_arrival(now)
			combat.designate(instruments.target())
		gunsight.target = instruments.target()
		gunsight.field_of_view = angle
		near_field.beside = _class_beside()
		near_field.show_fight(combat, look, windshield.sunlight, angle, delta)
		_arm(manned and not covered)
	_follow_alarm(now)
	if _notice_until_ms > 0 and now > _notice_until_ms:
		show_notice("")
	if visible:
		_tell_alerts(now)
	_hear(now, delta)
