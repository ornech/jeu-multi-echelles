extends Node2D
## Throwaway mock-up: walk a tiny vessel seen from above and live aboard. Nothing here touches the
## world: no server, no fact. A second crew member lives its own round, greets the player, reports
## when they come into its room and takes their orders (R near it, then a number). It is heard only
## in its room. The electrical panel of the bridge works the breakers and the emergency power; * sets
## the engine room on fire (mock-up control). Options after `--`: --spawn x,y   --shot file.png
## --after seconds   --do E,E (actions taken at start)   --pilot   --at share   --keys d.s,...
## --demo   --life   --sound (a tour of the rooms and of the moments of a flight)   --fire

const Ship := preload("res://ship.gd")
const Deck := preload("res://deck.gd")
const Door := preload("res://door.gd")
const Avatar := preload("res://avatar.gd")
const Hud := preload("res://hud.gd")
const Cockpit := preload("res://cockpit/cockpit.gd")
const EnginePanel := preload("res://engine/engine_panel.gd")
const SleepView := preload("res://sleep.gd")
const Crew := preload("res://crew.gd")
const Sound := preload("res://sound/sound.gd")
const Report := preload("res://report.gd")
const Power := preload("res://power/power.gd")
const PowerPanel := preload("res://power/power_panel.gd")
const Fire := preload("res://power/fire.gd")
const PowerSounds := preload("res://power/sounds.gd")
const Halos := preload("res://halos.gd")

const PX := 96.0
const SPEED := 2.8
const DOOR_REACH := 1.5
## An open door waits for one to be a little farther before it closes, so it does not hesitate.
const DOOR_LEAVE := 1.9
const SEAT_REACH := 1.0
const STATION_REACH := 0.75
## Close enough to the other crew member to give it an order.
const ORDER_REACH := 1.6
const ZOOM_MIN := 0.55
const ZOOM_MAX := 1.8
## World seconds by real second while sleeping and while eating.
const SLEEP_RATE := 1800.0
const MEAL_RATE := 200.0
## Real seconds of a meal.
const MEAL_LENGTH := 6.0
## Colour of the whole picture with the lights on, and in the dark.
const AMBIENT := Color(0.44, 0.49, 0.60)
const AMBIENT_DARK := Color(0.09, 0.09, 0.12)
## Loudness of the crackle by room, in decibels: it is loudest by the shorted circuit.
const CRACKLE_DB := {"engine": -8.0, "hold": -16.0, "passage": -20.0, "cabin": -22.0,
	"bridge": -22.0}
## Demonstrations: places to walk to, in metres; "E" and "F" press a key, "test" tries the gauge and
## a number waits that many seconds.
const DEMO := [Vector2(4.4, 5.7), Vector2(7.0, 5.7), Vector2(7.0, 3.3), Vector2(6.1, 3.3), "E",
	1.6, Vector2(7.0, 3.3), Vector2(7.0, 5.7), Vector2(10.0, 5.7), Vector2(10.6, 3.9),
	Vector2(14.6, 4.0), Vector2(10.6, 3.9), Vector2(10.0, 5.7), Vector2(7.0, 5.7),
	Vector2(4.2, 5.7), Vector2(3.4, 4.0), Vector2(0.35, 4.0)]
## A day aboard: a meal shared with the other, a sleep, then the fuel gauge.
const LIFE := [Vector2(6.7, 5.95), 0.8, "E", 1.0, Vector2(7.0, 5.0), Vector2(7.0, 3.4),
	Vector2(5.75, 3.4), 0.8, "E", 7.0, Vector2(6.4, 3.15), "E", 1.2, "E", 8.0, "E", 1.0,
	Vector2(7.0, 3.4), Vector2(7.0, 5.7), Vector2(10.0, 5.7), Vector2(10.6, 4.0),
	Vector2(16.0, 4.0), Vector2(18.0, 4.0), Vector2(18.6, 5.7), 0.8, "E", 1.5, "test", 4.5, "E",
	1.0]

## A tour to listen to: each room, then the flip, the approach, the cutoff and the next departure.
const TOUR := [3.5, Vector2(4.4, 5.7), Vector2(7.0, 5.7), 3.0, Vector2(10.0, 5.7),
	Vector2(10.6, 4.0), Vector2(13.0, 4.0), 4.0, Vector2(16.0, 4.0), Vector2(18.6, 4.4), 4.0, "N",
	20.0, "N", 10.0, "N", 10.0, "N", 10.0]

var ship := Ship.new()
var position_m := Vector2(3.7, 4.0)
var avatar: Avatar
var deck: Deck
var doors: Array[Door] = []
var camera: Camera2D
var hud: Hud
var cockpit: Cockpit
var engine: EnginePanel
var sleep_view: SleepView
## What the character is doing: "" when on foot, else "pilot", "engine", "power", "sleep", "meal"
## or "orders" (choosing what to order the other crew member).
var activity := ""
## The tray carried from the galley to the table.
var meal := false
var _hud_layer: CanvasLayer
var _panel_layer: CanvasLayer
var _sleep_layer: CanvasLayer
var crew: Crew
var sound: Sound
var power := Power.new()
var power_panel: PowerPanel
var _ambient: CanvasModulate
## Lights of the rooms, [light, energy with full power].
var _room_lights: Array = []
## Red marker lights by the doors, on their own cells: they glow when the lighting fails.
var _beacons: Array[PointLight2D] = []
var _fire: Fire
var _fire_light: PointLight2D
var _crackle: AudioStreamPlayer
## The systems coming back, heard when the bus is fed again or a breaker closes on it.
var _power_up: AudioStreamPlayer
var _live_was := true
var _closed_was := {}
## Shares of the reactor hum and of the ventilation still heard.
var _hum := 1.0
var _vent := 1.0
## The drive is held off by the mock-up's power cut.
var _drive_cut := false
var _reactor_was := "on"
var _tripped_was := false
var _time_was := -1.0
var _jumps_was := 0
var _engine_lights: Array[PointLight2D] = []
var _caption := ""
var _caption_left := 0.0
var _crew_avatar: Avatar
## The room the character was in at the last frame.
var _room := ""
var _berth := {}
var _seat := 0
var _before_meal := Vector2.ZERO
var _meal_time := 0.0
var _slept_from := 0.0
var _woken_by_alarm := 0.0
var _shot_after := 1.2
var _shot := ""
var _script: Array = []
var _step := 0
var _wait := 0.0
## Share of the flight already flown at start, or below zero for the cockpit's own choice.
var _flight_share := -1.0
var _demo_seated := 0.0
var _demo_pilot := false
var _elapsed := 0.0
var _light_texture: GradientTexture2D


func _ready() -> void:
	var pilot_at_start := false
	var keys := ""
	var actions := ""
	var crew_delay := 0.0
	var fire_at_start := false
	var args := OS.get_cmdline_user_args()
	for i in args.size():
		match args[i]:
			"--spawn":
				var parts := args[i + 1].split(",")
				position_m = Vector2(float(parts[0]), float(parts[1]))
			"--shot":
				_shot = args[i + 1]
			"--after":
				_shot_after = float(args[i + 1])
			"--at":
				_flight_share = float(args[i + 1])
			"--keys":
				keys = args[i + 1]
			"--do":
				actions = args[i + 1]
			"--pilot":
				pilot_at_start = true
			"--toggle":
				for prop: Dictionary in ship.props:
					prop.opened = true
			"--demo":
				_script = DEMO
				_demo_pilot = true
			"--life":
				_script = LIFE
				position_m = Vector2(7.6, 5.7)
				crew_delay = 3.0
			"--sound":
				_script = TOUR
			"--fire":
				fire_at_start = true
	_build_background()
	_ambient = CanvasModulate.new()
	_ambient.color = AMBIENT
	add_child(_ambient)
	deck = Deck.new()
	add_child(deck)
	deck.build(ship)
	for data: Dictionary in Ship.DOORS:
		var door := Door.new()
		add_child(door)
		door.setup(data)
		doors.append(door)
	avatar = _add_avatar(position_m)
	crew = Crew.new(ship, crew_delay)
	crew.power = power
	_crew_avatar = _add_avatar(crew.position_m)
	_crew_avatar.suit = Color("4a7f9c")
	_crew_avatar.accent = Color("4fa8cc")
	_crew_avatar.lamp = Color("ffb347")
	_build_lights()
	_build_power()
	# A halo on the floor wherever something can be done: each station and the pilot's seat.
	var halos := Halos.new()
	halos.z_index = 3
	halos.points.append(ship.pilot_seat + Vector2(0.55, 0.0))
	for station: Dictionary in ship.stations:
		halos.points.append(station.point)
	add_child(halos)
	camera = Camera2D.new()
	camera.position = avatar.position
	camera.zoom = Vector2.ONE * 1.35
	add_child(camera)
	camera.make_current()
	_hud_layer = _canvas(10, true)
	hud = Hud.new()
	_hud_layer.add_child(hud)
	hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_sleep_layer = _canvas(15, false)
	sleep_view = SleepView.new()
	_sleep_layer.add_child(sleep_view)
	sleep_view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_panel_layer = _canvas(20, true)
	cockpit = Cockpit.new()
	cockpit.visible = false
	cockpit.leave.connect(_sit.bind(false))
	_panel_layer.add_child(cockpit)
	engine = EnginePanel.new()
	engine.flight = cockpit
	engine.visible = false
	engine.leave.connect(_consult.bind(false))
	_panel_layer.add_child(engine)
	power_panel = PowerPanel.new()
	power_panel.power = power
	power_panel.visible = false
	power_panel.leave.connect(_open_panel.bind(false))
	_panel_layer.add_child(power_panel)
	sound = Sound.new()
	sound.flight = cockpit
	sound.announced.connect(_announce)
	add_child(sound)
	cockpit.skip_asked.connect(sound.skip)
	if _flight_share >= 0.0:
		cockpit.go_to_share(_flight_share)
	if pilot_at_start:
		_sit(true)
		_shot_after = maxf(_shot_after, 1.6)
		for key in keys.split(",", false):
			cockpit.press(int(key.get_slice(".", 0)), int(key.get_slice(".", 1)))
	# Starting in a room is not coming into it.
	_room = ship.piece_at(position_m).get("piece", "")
	if fire_at_start:
		_start_fire()
	for key in actions.split(",", false):
		_press(key)


func _process(delta: float) -> void:
	_elapsed += delta
	var heading := Vector2.ZERO
	if not _script.is_empty():
		heading = _follow_script(delta)
	elif activity.is_empty():
		heading = _input_heading()
	var on_foot := activity in ["", "orders"]
	if heading != Vector2.ZERO:
		var before := position_m
		position_m = ship.step(position_m, heading * SPEED * delta, _openness())
		# Characters on foot do not walk through each other.
		var apart := position_m.distance_to(crew.position_m)
		if crew.standing() and apart < Crew.GAP and apart < before.distance_to(crew.position_m):
			position_m = before
		if position_m.is_equal_approx(before):
			heading = Vector2.ZERO
	_hear_crew()
	crew.advance(delta, _openness(), position_m, on_foot)
	if activity == "orders" and not crew.can_take_order(position_m, ORDER_REACH):
		_give_order("")
	_show_crew(delta)
	for door in doors:
		var reach := DOOR_LEAVE if door.wanted_open else DOOR_REACH
		var wanted := position_m.distance_to(door.centre) < reach \
				or crew.standing() and crew.position_m.distance_to(door.centre) < reach
		if wanted != door.wanted_open:
			sound.door(position_m.distance_to(door.centre))
		door.advance(delta, wanted)
	_run_power(delta)
	_run_sound(delta)
	avatar.position = position_m * PX
	avatar.carrying = meal and activity != "meal"
	avatar.advance(delta, heading)
	camera.position = camera.position.lerp(position_m * PX, 1.0 - exp(-5.0 * delta))
	match activity:
		"sleep":
			_run_sleep()
		"meal":
			_run_meal(delta)
	_woken_by_alarm = maxf(_woken_by_alarm - delta, 0.0)
	hud.room = ship.piece_at(position_m).get("name", "")
	hud.date = cockpit.date_text()
	_caption_left = maxf(_caption_left - delta, 0.0)
	hud.notice = "RÉVEIL : ALARME" if _woken_by_alarm > 0.0 \
			else _caption if _caption_left > 0.0 else ""
	hud.prompts = _actions()
	hud.alerts = power.alerts()
	hud.crew = crew.status
	hud.speech = crew.speech if crew.speech_left > 0.0 and _crew_avatar.visible else ""
	hud.speech_at = get_viewport().get_canvas_transform() * (_crew_avatar.position
			+ Vector2(0.0, -34.0))
	deck.redraw_props()
	hud.queue_redraw()
	if _demo_pilot and activity == "pilot":
		_play_cockpit(delta)
	if _shot != "" and _elapsed > _shot_after:
		get_viewport().get_texture().get_image().save_png(_shot)
		_shot = ""
		get_tree().quit()


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_ESCAPE:
			if not activity.is_empty():
				_press("E")
		elif event.physical_keycode == KEY_E:
			_press("E")
		elif event.physical_keycode == KEY_F:
			_press("F")
		elif event.physical_keycode == KEY_R:
			_press("R")
		elif event.unicode == ord("*") or event.keycode in [KEY_ASTERISK, KEY_KP_MULTIPLY]:
			_start_fire()
		elif event.physical_keycode >= KEY_1 and event.physical_keycode <= KEY_5:
			_press(str(event.physical_keycode - KEY_0))
		elif event.physical_keycode >= KEY_KP_1 and event.physical_keycode <= KEY_KP_5:
			_press(str(event.physical_keycode - KEY_KP_0))
		elif event.keycode == KEY_N:
			sound.skip()
		elif event.keycode == KEY_M:
			AudioServer.set_bus_mute(0, not AudioServer.is_bus_mute(0))
	elif event is InputEventMouseButton and event.pressed and activity.is_empty():
		var factor := 0.0
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			factor = 1.1
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			factor = 1.0 / 1.1
		if factor > 0.0:
			camera.zoom = Vector2.ONE * clampf(camera.zoom.x * factor, ZOOM_MIN, ZOOM_MAX)


func _input_heading() -> Vector2:
	var heading := Vector2.ZERO
	# Physical keys: WASD positions, which are ZQSD on a French keyboard.
	if Input.is_physical_key_pressed(KEY_D) or Input.is_physical_key_pressed(KEY_RIGHT):
		heading.x += 1.0
	if Input.is_physical_key_pressed(KEY_A) or Input.is_physical_key_pressed(KEY_LEFT):
		heading.x -= 1.0
	if Input.is_physical_key_pressed(KEY_S) or Input.is_physical_key_pressed(KEY_DOWN):
		heading.y += 1.0
	if Input.is_physical_key_pressed(KEY_W) or Input.is_physical_key_pressed(KEY_UP):
		heading.y -= 1.0
	return heading.normalized()


# ---------------------------------------------------------------- actions

## What the keys do here and now: [key, prompt, action].
func _actions() -> Array:
	if activity.is_empty():
		var found := _station_actions()
		if crew.can_take_order(position_m, ORDER_REACH):
			found.append(["R", "DONNER UN ORDRE", _listen])
		return found
	match activity:
		"orders":
			var found := [["1", "RAPPORT DE SITUATION", _give_order.bind("report")]]
			var orders := crew.orders()
			for i in orders.size():
				found.append([str(i + 2), orders[i][1], _give_order.bind(orders[i][0])])
			found.append(["E", "ANNULER", _give_order.bind("")])
			return found
		"pilot":
			return [["E", "SE LEVER", func() -> void:
				if not cockpit.close_zoom():
					_sit(false)]]
		"engine":
			return [["E", "QUITTER LE PUPITRE", _consult.bind(false)]]
		"power":
			return [["E", "QUITTER LE TABLEAU", _open_panel.bind(false)]]
		"sleep":
			return [["E", "SE RÉVEILLER", _wake.bind(false)]]
		"meal":
			return [["E", "SE LEVER DE TABLE", _end_meal]]
	return []


## What may be done on foot at the closest seat or station.
func _station_actions() -> Array:
	if position_m.distance_to(ship.pilot_seat) < SEAT_REACH:
		if crew.helm:
			return [["", "POSTE TENU PAR L'ÉQUIPIER", Callable()]]
		return [["E", "PRENDRE LE POSTE DE PILOTAGE", _sit.bind(true)]]
	var station := _near_station()
	if station.is_empty():
		return []
	var prop: Dictionary = ship.props[station.prop]
	match station.kind:
		"berth":
			if prop.user != "":
				return [["", "COUCHETTE OCCUPÉE", Callable()]]
			if prop.opened:
				return [["E", "SE COUCHER", _lie_down.bind(prop)],
						["F", "FERMER LE RIDEAU", _set_opened.bind(prop, false)]]
			return [["E", "OUVRIR LE RIDEAU", _set_opened.bind(prop, true)]]
		"table":
			var seat := _free_seat(prop)
			if meal and seat >= 0:
				return [["E", "MANGER", _eat.bind(prop, seat)]]
			if prop.seats.any(func(who: String) -> bool: return who != ""):
				return []
			return [["E", "REPLIER LA TABLE" if prop.opened else "DÉPLIER LA TABLE",
					_set_opened.bind(prop, not prop.opened)]]
		"galley":
			if not meal and not power.powered("galley"):
				return [["", "CUISINE HORS TENSION", Callable()]]
			return [["E", "RANGER LE PLATEAU" if meal else "PRENDRE UN REPAS",
					func() -> void: meal = not meal]]
		"engine":
			if not power.powered("engine"):
				return [["", "PUPITRE HORS TENSION", Callable()]]
			return [["E", "CONSULTER LE PUPITRE MACHINE", _consult.bind(true)]]
		"power":
			return [["E", "OUVRIR LE TABLEAU ÉLECTRIQUE", _open_panel.bind(true)]]
	return []


func _press(key: String) -> void:
	for action: Array in _actions():
		if action[0] == key:
			(action[2] as Callable).call()
			return


## The closest station within reach; with a tray in hand, the table comes first.
func _near_station() -> Dictionary:
	var found := {}
	var best := STATION_REACH
	for station: Dictionary in ship.stations:
		var distance: float = position_m.distance_to(station.point)
		if meal and station.kind == "table":
			distance *= 0.3
		if distance < best:
			best = distance
			found = station
	return found


## The free seat of the table closest to the character, or below zero.
func _free_seat(table: Dictionary) -> int:
	var found := -1
	for i in ship.table_seats.size():
		if table.seats[i] == "" and (found < 0 or position_m.distance_to(ship.table_seats[i])
				< position_m.distance_to(ship.table_seats[found])):
			found = i
	return found


## Calls the other crew member, which stops to hear the order.
func _listen() -> void:
	activity = "orders"
	crew.listen(true, position_m)


## Gives an order, asks for a report, or neither, and lets the other crew member go.
func _give_order(order: String) -> void:
	activity = ""
	if order.is_empty() or order == "report":
		crew.listen(false)
	else:
		crew.obey(order)
	if order == "report":
		crew.speak("Mon Commandant. %s %s %s" % [crew.doing(), _phase(), _remarks()])


## The other crew member is heard only in its room. When the character comes in, it reports: the
## phase of the flight from the pilot's seat, else whether there is anything to report.
func _hear_crew() -> void:
	var room: String = ship.piece_at(position_m).get("piece", "")
	var entered := room != _room
	_room = room
	if not crew.in_room_of(position_m):
		crew.hush()
	elif entered and not crew.asleep:
		var said := _phase() if crew.helm else _remarks()
		if crew.helm and _remarks() != "Rien à signaler.":
			said += " " + _remarks()
		crew.speak("Mon Commandant, " + said.left(1).to_lower() + said.substr(1))


func _phase() -> String:
	if power.reactor == "restart":
		return "Moteurs coupés, le réacteur redémarre."
	if not power.drive_allowed():
		return "Moteurs coupés, réacteur à l'arrêt."
	return Report.phase(sound.events, cockpit.vessel, cockpit.time_ms)


func _remarks() -> String:
	return Report.remarks(cockpit.board, cockpit.vessel, cockpit.time_ms, power.remarks())


# ---------------------------------------------------------------- power

## Mock-up control: the engine room catches fire.
func _start_fire() -> void:
	if power.fire:
		return
	power.start_fire()
	_announce("FEU EN SALLE DES MACHINES")
	if activity == "sleep":
		_wake(true)


## The electrical system goes on in world time; lights, displays and fire follow it.
func _run_power(delta: float) -> void:
	var world_s := 0.0
	if _time_was >= 0.0 and cockpit.jumps == _jumps_was:
		world_s = maxf(cockpit.time_ms - _time_was, 0.0) / 1000.0
	_time_was = cockpit.time_ms
	_jumps_was = cockpit.jumps
	power.advance(delta, world_s)
	if power.reactor != _reactor_was:
		_announce({"scram": "ARRÊT D'URGENCE DU RÉACTEUR", "restart": "REDÉMARRAGE DU RÉACTEUR",
				"on": "RÉACTEUR EN SERVICE"}[power.reactor])
		_reactor_was = power.reactor
	# The systems are heard coming back: the whole bus, or one circuit closed on it.
	var closing := power.live() and power.closed.keys().any(func(circuit: String) -> bool:
		return power.closed[circuit] and not _closed_was[circuit])
	if power.live() and not _live_was or closing:
		_power_up.volume_db = -12.0 if power.live() and not _live_was else -20.0
		_power_up.play()
	_live_was = power.live()
	_closed_was = power.closed.duplicate()
	if power.tripped and not _tripped_was:
		_announce("SECOURS DÉCLENCHÉ : SURCHARGE")
	_tripped_was = power.tripped
	var level := power.light_level()
	_ambient.color = AMBIENT_DARK.lerp(AMBIENT, level)
	for entry: Array in _room_lights:
		entry[0].energy = entry[1] * level
	for beacon in _beacons:
		beacon.energy = 0.6 * (1.0 - level)
	cockpit.powered = power.powered("avionics")
	_fire.visible = power.fire
	_fire_light.visible = power.fire
	_fire_light.energy = 1.3 + 0.35 * sin(_elapsed * 11.0) * sin(_elapsed * 4.3)


func _set_opened(prop: Dictionary, value: bool) -> void:
	prop.opened = value


func _sit(value: bool) -> void:
	activity = "pilot" if value else ""
	ship.prop_of("seat").user = "player" if value else ""
	cockpit.visible = value
	_hud_layer.visible = not value
	if value:
		cockpit.enter()
	avatar.seated = value
	if value:
		position_m = ship.pilot_seat
		avatar.position = position_m * PX
		avatar.rotation = -PI * 0.5
	else:
		position_m = ship.pilot_seat + Vector2(0.75, 0.0)
	avatar.queue_redraw()


func _consult(value: bool) -> void:
	activity = "engine" if value else ""
	engine.visible = value
	_hud_layer.visible = not value
	if value:
		engine.enter()


func _open_panel(value: bool) -> void:
	activity = "power" if value else ""
	power_panel.visible = value
	_hud_layer.visible = not value
	if value:
		power_panel.enter()


func _lie_down(prop: Dictionary) -> void:
	activity = "sleep"
	_berth = prop
	prop.user = "player"
	prop.opened = false
	avatar.visible = false
	_hud_layer.visible = false
	_sleep_layer.visible = true
	sleep_view.enter()
	_slept_from = cockpit.time_ms
	cockpit.time_rate = SLEEP_RATE
	_woken_by_alarm = 0.0


func _run_sleep() -> void:
	sleep_view.date = cockpit.date_text()
	sleep_view.slept_ms = cockpit.time_ms - _slept_from
	if cockpit.alarm():
		_wake(true)


func _wake(by_alarm: bool) -> void:
	activity = ""
	_berth.user = ""
	_berth.opened = true
	avatar.visible = true
	_hud_layer.visible = true
	_sleep_layer.visible = false
	cockpit.time_rate = 0.0
	_woken_by_alarm = 6.0 if by_alarm else 0.0


func _eat(table: Dictionary, seat: int) -> void:
	activity = "meal"
	_seat = seat
	table.opened = true
	table.seats[seat] = "player"
	table.meals[seat] = 1.0
	_meal_time = 0.0
	_before_meal = position_m
	position_m = ship.table_seats[seat]
	avatar.seated = true
	avatar.rotation = -PI * 0.5
	cockpit.time_rate = MEAL_RATE


func _run_meal(delta: float) -> void:
	_meal_time += delta
	ship.prop_of("table").meals[_seat] = clampf(1.0 - _meal_time / MEAL_LENGTH, 0.0, 1.0)
	if _meal_time >= MEAL_LENGTH:
		_end_meal()


func _end_meal() -> void:
	activity = ""
	meal = false
	var table := ship.prop_of("table")
	table.seats[_seat] = ""
	table.meals[_seat] = -1.0
	position_m = _before_meal
	avatar.seated = false
	cockpit.time_rate = 0.0


# ---------------------------------------------------------------- sound

## The character listens from where it is, or from where its activity puts it.
func _run_sound(delta: float) -> void:
	var room := _listening_room()
	# sound.gd is left as it is: the power cut holds its drive off and quietens its layers here.
	if not power.drive_allowed():
		sound._held = true
		_drive_cut = true
	elif _drive_cut:
		sound._held = false
		_drive_cut = false
	sound.advance(delta, room, activity == "sleep")
	_hum = move_toward(_hum, 1.0 if power.reactor == "on" else 0.0, delta * 0.8)
	_vent = move_toward(_vent, 1.0 if power.powered("life") else 0.0, delta * 1.5)
	_quieten("reactor", _hum)
	_quieten("vent", _vent)
	var crackle := power.crackle() * db_to_linear(CRACKLE_DB.get(room, -20.0))
	_crackle.volume_db = maxf(linear_to_db(maxf(crackle, 0.00001)), Sound.SILENT)
	deck.drive = sound.drive
	for light in _engine_lights:
		light.energy = 1.2 * sound.drive


func _listening_room() -> String:
	var room: String = {"pilot": "bridge", "engine": "engine", "power": "bridge",
			"sleep": "cabin", "meal": "cabin"}.get(activity, "")
	if room.is_empty():
		room = "bridge" if ship.in_nose(position_m) \
				else ship.piece_at(position_m).get("piece", "passage")
	return room


func _quieten(layer: String, share: float) -> void:
	var player: AudioStreamPlayer = sound._loops.get(layer)
	if player != null:
		player.volume_db = maxf(player.volume_db + linear_to_db(maxf(share, 0.00001)),
				Sound.SILENT)


func _announce(text: String) -> void:
	_caption = text
	_caption_left = 4.0
	if not _script.is_empty():
		print("demo %.1f s: announced %s" % [_elapsed, text])


# ---------------------------------------------------------------- demonstrations

## Walks to the next place of the script, or does what it says.
func _follow_script(delta: float) -> Vector2:
	if _wait > 0.0:
		_wait -= delta
		return Vector2.ZERO
	if _step >= _script.size():
		if _demo_pilot and activity.is_empty():
			_press("E")
		return Vector2.ZERO
	var entry: Variant = _script[_step]
	if entry is float:
		_wait = entry
	elif entry is String:
		if entry == "N":
			sound.skip()
		elif entry == "test":
			engine.gauge.start_test()
		else:
			_press(entry)
			print("demo %.1f s: %s -> %s, other %s" % [_elapsed, entry,
					activity if not activity.is_empty() else "on foot", crew.status])
	else:
		var toward: Vector2 = entry - position_m
		if toward.length() >= 0.12:
			return toward.normalized()
		print("demo %.1f s: at %s" % [_elapsed, position_m.snappedf(0.1)])
	_step += 1
	return Vector2.ZERO


## The cockpit part of the demonstration: enlarge a display, close it, then stand up.
func _play_cockpit(delta: float) -> void:
	var before := _demo_seated
	_demo_seated += delta
	if before == 0.0:
		print("demo: seated at ", snappedf(_elapsed, 0.1), " s")
	# NAV: trajectory view and zoom. PROP: the sensor degrades, then is lost.
	for step: Array in [[2.0, 0, 1], [3.0, 0, 3], [4.5, 1, 10], [6.0, 1, 10]]:
		if before < step[0] and _demo_seated >= step[0]:
			cockpit.press(step[1], step[2])
	if before < 7.5 and _demo_seated >= 7.5:
		cockpit._set_zoom(0)
	if before < 10.0 and _demo_seated >= 10.0:
		cockpit.close_zoom()
	if before < 11.5 and _demo_seated >= 11.5:
		_sit(false)
		_demo_pilot = false
		_script = []
		print("demo: standing at ", snappedf(_elapsed, 0.1), " s in ",
				ship.piece_at(position_m).get("piece", "?"))


func _openness() -> Array:
	var found := []
	for door in doors:
		found.append(door.openness)
	return found


# ---------------------------------------------------------------- scene

func _add_avatar(at: Vector2) -> Avatar:
	var found := Avatar.new()
	found.z_index = 5
	# Its own light mask: the carried lamp lights the deck, not the characters.
	found.light_mask = 2
	found.self_modulate = Color(0.84, 0.84, 0.86)
	found.rotation = -PI * 0.5
	add_child(found)
	found.position = at * PX
	return found


func _show_crew(delta: float) -> void:
	_crew_avatar.visible = not crew.asleep
	_crew_avatar.position = crew.position_m * PX
	_crew_avatar.carrying = crew.carrying
	_crew_avatar.seated = crew.seat >= 0 or crew.helm
	if _crew_avatar.seated:
		_crew_avatar.rotation = -PI * 0.5
	elif crew.heading == Vector2.ZERO and crew.facing != Vector2.ZERO:
		_crew_avatar.rotation = lerp_angle(_crew_avatar.rotation, crew.facing.angle() + PI * 0.5,
				1.0 - exp(-8.0 * delta))
	_crew_avatar.advance(delta, crew.heading)

## The fire of the engine room, the marker lights and the crackle, all waiting for the power to fail.
func _build_power() -> void:
	for door in doors:
		_beacons.append(_light(door.centre, 1.1, Color("ff3b30"), 0.0, false))
	var reactor: Rect2 = ship.prop_of("reactor").rect
	_fire = Fire.new()
	_fire.z_index = 4
	_fire.position = (reactor.get_center() + Vector2(-0.3, 0.35)) * PX
	_fire.visible = false
	add_child(_fire)
	_fire_light = _light(reactor.get_center() + Vector2(-0.3, 0.35), 3.6, Color("ff8a3d"), 1.3)
	_fire_light.visible = false
	_crackle = AudioStreamPlayer.new()
	_crackle.stream = PowerSounds.crackle()
	_crackle.volume_db = Sound.SILENT
	add_child(_crackle)
	_crackle.play()
	_power_up = AudioStreamPlayer.new()
	_power_up.stream = PowerSounds.power_up()
	add_child(_power_up)
	_closed_was = power.closed.duplicate()


func _canvas(order: int, shown: bool) -> CanvasLayer:
	var layer := CanvasLayer.new()
	layer.layer = order
	layer.visible = shown
	add_child(layer)
	return layer


func _build_background() -> void:
	var layer := _canvas(-5, true)
	var stars := preload("res://layer.gd").new()
	stars.painter = func(c: CanvasItem) -> void:
		var area := Vector2(2200, 1400)
		c.draw_rect(Rect2(Vector2.ZERO, area), Color("03050a"))
		var rng := RandomNumberGenerator.new()
		rng.seed = 7
		for i in 420:
			var at := Vector2(rng.randf() * area.x, rng.randf() * area.y)
			var bright := rng.randf()
			c.draw_circle(at, 0.5 + bright * bright * 1.5,
					Color(0.75, 0.83, 1.0, 0.15 + bright * 0.6))
	layer.add_child(stars)


func _light(at: Vector2, radius: float, colour: Color, energy: float, shadows := true) -> PointLight2D:
	if _light_texture == null:
		var gradient := Gradient.new()
		gradient.offsets = PackedFloat32Array([0.0, 0.35, 0.7, 1.0])
		gradient.colors = PackedColorArray([Color(1, 1, 1, 1), Color(1, 1, 1, 0.65),
				Color(1, 1, 1, 0.18), Color(1, 1, 1, 0)])
		_light_texture = GradientTexture2D.new()
		_light_texture.gradient = gradient
		_light_texture.width = 256
		_light_texture.height = 256
		_light_texture.fill = GradientTexture2D.FILL_RADIAL
		_light_texture.fill_from = Vector2(0.5, 0.5)
		_light_texture.fill_to = Vector2(1.0, 0.5)
	var light := PointLight2D.new()
	light.texture = _light_texture
	light.position = at * PX
	light.texture_scale = radius * PX / 128.0
	light.color = colour
	light.energy = energy
	light.height = 55.0
	light.range_item_cull_mask = 3
	light.shadow_enabled = shadows
	light.shadow_filter = PointLight2D.SHADOW_FILTER_PCF13
	light.shadow_filter_smooth = 3.0
	light.shadow_color = Color(0, 0, 0, 0.82)
	add_child(light)
	return light


func _build_lights() -> void:
	# Bridge: cool ceiling lamp and the glow of the console.
	_light(Vector2(2.4, 4.0), 4.6, Color("b9d4ff"), 1.0)
	_light(Vector2(-0.8, 4.0), 2.2, Color("49d6ee"), 0.9)
	# Cabin: one warm strip over the aisle and the lamp of the table.
	_light(Vector2(6.9, 3.4), 2.8, Color("ffd9ae"), 0.95)
	_light(Vector2(5.5, 3.2), 1.4, Color("ffa94d"), 0.7)
	# Passage, with the lamp over the galley.
	_light(Vector2(6.1, 5.4), 2.8, Color("c4dcf2"), 0.8)
	_light(Vector2(8.2, 5.75), 2.2, Color("c4dcf2"), 0.5)
	_light(Vector2(6.7, 6.2), 1.3, Color("ffc27a"), 0.7)
	# Hold: two overhead lamps.
	_light(Vector2(11.4, 4.0), 4.8, Color("e9f0ff"), 1.0)
	_light(Vector2(14.8, 4.0), 4.6, Color("fff0d0"), 0.9)
	# Engine room: ceiling lamp, reactor and post.
	_light(Vector2(18.4, 4.0), 3.8, Color("ffe3bd"), 0.9)
	_light(Vector2(20.75, 4.1), 2.4, Color("7d8cff"), 1.0, false)
	_light(Vector2(18.6, 5.9), 1.5, Color("49d6ee"), 0.8)
	# Engines on the hull.
	for y: float in [2.25, 5.75]:
		_engine_lights.append(_light(Vector2(23.7, y), 2.6, Color("5aa7ff"), 1.2, false))
	# Every light so far is a light of the rooms, on the lighting circuit.
	for child in get_children():
		if child is PointLight2D and not child in _engine_lights:
			_room_lights.append([child, child.energy])
	# A faint light carried by the character, so it never disappears in a dark corner.
	var carried := _light(Vector2.ZERO, 1.5, Color("dfeaff"), 0.35, false)
	carried.range_item_cull_mask = 1
	remove_child(carried)
	avatar.add_child(carried)
