extends RefCounted
## Throwaway mock-up: the second crew member. Left to itself it lives in the cabin and the passage
## on a fixed round: a walk, a meal, a sleep. The player may give it an order, which it carries out
## before going back to its round; it greets the player when they meet. In the game its actions
## would come from the world, not from a script.

const Ship := preload("res://ship.gd")
const Power := preload("res://power/power.gd")

const SPEED := 1.8
## Walking grid over the whole vessel, bow bay included.
const CELL := 0.1
const CELLS := Rect2i(-16, 0, 240, 80)
## Two characters on foot do not come closer than this, in metres.
const GAP := 0.5
## Real seconds.
const EATING := 8.0
const SLEEPING := 14.0
const START := Vector2(8.2, 5.2)
const BESIDE_TABLE := Vector2(6.5, 3.35)
## Real seconds of the orders that end by themselves, and of putting out a fire.
const REPAIRING := 20.0
const EXTINGUISHING := 8.0
const PAUSING := 12.0
## The places it looks at in the hold, between the containers.
const HOLD_ROUND: Array[Vector2] = [Vector2(10.6, 2.6), Vector2(13.6, 2.6), Vector2(15.4, 2.6),
	Vector2(15.4, 5.4), Vector2(12.4, 5.4), Vector2(10.4, 5.4)]
## It greets the player within this distance, in the same room, once per meeting.
const GREET_REACH := 2.0
## The player has to be this far away before a new meeting may begin.
const GREET_RESET := 3.5
const GREETINGS := ["Mon Commandant.", "Bonjour, mon Commandant.",
	"Mon Commandant, rien à signaler."]
## Real seconds a speech bubble stays, and more for each character of a long speech.
const SPEECH := 2.8
const SPEECH_BY_CHARACTER := 0.055
## What the player may order, by key: [order, prompt].
const ORDERS := [["engine", "RÉPARER LE MOTEUR"], ["hold", "VÉRIFIER LA SOUTE"],
	["helm", "PRENDRE LES COMMANDES"], ["pause", "FAIRE UNE PAUSE"]]

var ship: Ship
## The electrical system and the fire, or null.
var power: Power
var position_m := START
## What it is doing, in a few words.
var status := ""
var carrying := false
## Lying behind the curtain, out of sight.
var asleep := false
## Seat taken at the table, or below zero.
var seat := -1
## In the pilot's seat.
var helm := false
## The order being carried out, empty while on its round.
var order := ""
## Waiting for an order, turned towards the player.
var listening := false
## What it says aloud, shown in a bubble while `speech_left` lasts.
var speech := ""
var speech_left := 0.0
var heading := Vector2.ZERO
## Where it looks while it stands still, or zero.
var facing := Vector2.ZERO
var _grid := AStarGrid2D.new()
var _steps: Array = []
var _path := PackedVector2Array()
var _wait := 0.0
var _round := 0
var _eaten := 0.0
var _blocked := 0.0
var _slipping := 0.0
var _berth := {}
var _greeted := false
var _status_before := ""
var _greetings := 0


func _init(vessel: Ship, delay := 0.0) -> void:
	ship = vessel
	_wait = delay
	_grid.region = CELLS
	_grid.cell_size = Vector2(CELL, CELL)
	_grid.diagonal_mode = AStarGrid2D.DIAGONAL_MODE_ONLY_IF_NO_OBSTACLES
	_grid.update()
	var open := []
	open.resize(Ship.DOORS.size())
	open.fill(1.0)
	for x in range(CELLS.position.x, CELLS.end.x):
		for y in range(CELLS.position.y, CELLS.end.y):
			_grid.set_point_solid(Vector2i(x, y), not ship.is_free(Vector2(x, y) * CELL, open))


## On its feet, so in the way of others.
func standing() -> bool:
	return not asleep and seat < 0 and not helm


## Whether the player at `other` may give it an order.
func can_take_order(other: Vector2, reach: float) -> bool:
	return not asleep and position_m.distance_to(other) < reach and in_room_of(other)


## Whether `point` is in the room where it stands; it is heard only there.
func in_room_of(point: Vector2) -> bool:
	return ship.piece_at(point).get("piece", "") == ship.piece_at(position_m).get("piece", "")


## Says something aloud.
func speak(text: String) -> void:
	speech = text
	speech_left = maxf(SPEECH, text.length() * SPEECH_BY_CHARACTER)
	# Something said on meeting stands for the greeting.
	_greeted = true


## Falls silent at once: nobody is there to hear.
func hush() -> void:
	speech_left = 0.0


## What it is busy with, in its own words.
func doing() -> String:
	return {"engine": "Je m'occupe du moteur.", "hold": "Je vérifie la soute.",
			"helm": "Je tiens les commandes.", "pause": "Je suis en pause."}.get(order,
			"Aucune tâche en cours.")


## The orders that make sense now: [order, prompt], without the one being carried out.
func orders() -> Array:
	return ORDERS.filter(func(entry: Array) -> bool: return entry[0] != order)


## Stops to hear the player, or goes back to what it was doing.
func listen(value: bool, other := Vector2.ZERO) -> void:
	listening = value
	if value:
		_status_before = status
		status = "écoute vos ordres"
		speak("Mon Commandant ?")
		if standing():
			facing = (other - position_m).normalized()
	else:
		status = _status_before


## Drops what it is doing, says so, and carries out the order.
func obey(what: String) -> void:
	listening = false
	_interrupt()
	order = what
	speak("À vos ordres, mon Commandant.")
	match what:
		"engine":
			var post := _station("engine")
			_steps = [["say", "va à la salle des machines"], ["walk", post.point],
				["face", Vector2.DOWN]]
			if power != null and power.fire:
				_steps += [["say", "éteint l'incendie"], ["wait", EXTINGUISHING],
					["do", power.put_out_fire], ["speak", "Incendie éteint, je répare."]]
			_steps += [["say", "répare le moteur"], ["wait", REPAIRING], ["do", _repair],
				["speak", "Moteur réparé, mon Commandant."], ["say", "a réparé le moteur"],
				["wait", 1.5]]
		"hold":
			_steps = [["say", "va vérifier la soute"]]
			for place in HOLD_ROUND:
				_steps += [["walk", place], ["say", "vérifie la soute"], ["wait", 1.6]]
			_steps += [["speak", "Soute vérifiée, rien à signaler."], ["say", "a vérifié la soute"],
				["wait", 1.5]]
		"helm":
			# It keeps the helm until another order.
			_steps = [["say", "va prendre les commandes"],
				["walk", ship.pilot_seat + Vector2(0.75, 0.0)], ["do", _take_helm],
				["say", "tient les commandes"], ["hold"]]
		"pause":
			_steps = [["say", "va faire une pause"], ["walk", BESIDE_TABLE],
				["do", _sit_down.bind(false)], ["say", "fait une pause"], ["wait", PAUSING],
				["do", _leave_table], ["wait", 0.8]]


## Places to walk through from one point to another, empty if there is no way.
func path(from: Vector2, to: Vector2) -> PackedVector2Array:
	return _grid.get_point_path(_cell(from), _cell(to))


func advance(delta: float, openness: Array, other: Vector2, other_standing: bool) -> void:
	heading = Vector2.ZERO
	_slipping = maxf(_slipping - delta, 0.0)
	speech_left = maxf(speech_left - delta, 0.0)
	_greet(other, other_standing)
	if listening:
		return
	if _wait > 0.0:
		_wait -= delta
		return
	if _steps.is_empty():
		order = ""
		_plan()
	var step: Array = _steps[0]
	var done := true
	match step[0]:
		"say":
			status = step[1]
		"speak":
			speak(step[1])
		"wait":
			_wait = step[1]
		"face":
			facing = step[1]
		"hold":
			done = false
		"walk":
			facing = Vector2.ZERO
			done = _walk(delta, step[1], openness, other, other_standing)
		"do":
			# An act that can no longer be done drops the rest of the activity.
			if not (step[1] as Callable).call():
				_steps.clear()
				carrying = false
				return
		"eat":
			_eaten += delta
			_table().meals[seat] = clampf(1.0 - _eaten / EATING, 0.0, 1.0)
			done = _eaten >= EATING
	if done:
		_steps.pop_front()


func _walk(delta: float, to: Vector2, openness: Array, other: Vector2, other_standing: bool) -> bool:
	if _path.is_empty():
		_path = path(position_m, to)
		if _path.is_empty():
			return true
	var next := position_m.move_toward(_path[0], SPEED * delta)
	# A closed door: wait for it to slide away.
	if not ship.is_free(next, openness):
		return false
	var apart := next.distance_to(other)
	if other_standing and _slipping == 0.0 and apart < GAP \
			and apart < position_m.distance_to(other):
		# Give way, then squeeze past rather than wait for ever.
		_blocked += delta
		if _blocked > 1.5:
			_slipping = 1.2
		return false
	_blocked = 0.0
	if not next.is_equal_approx(position_m):
		heading = (next - position_m).normalized()
	position_m = next
	if position_m.distance_to(_path[0]) < 0.01:
		_path.remove_at(0)
	return _path.is_empty()


## The next activity of the round.
func _plan() -> void:
	match _round % 3:
		0:
			_steps = [["say", "va chercher un repas"], ["walk", _station("galley").point],
				["say", "prépare un repas"], ["wait", 1.2], ["do", _take_tray],
				["say", "passe à table"], ["walk", BESIDE_TABLE], ["do", _sit_down],
				["say", "mange"], ["eat"], ["do", _leave_table], ["wait", 0.8]]
		1:
			_steps = [["say", "va se coucher"], ["do", _choose_berth],
				["walk", Vector2.ZERO], ["do", _open_curtain], ["wait", 0.9], ["do", _lie_down],
				["say", "dort"], ["wait", SLEEPING], ["do", _get_up], ["say", "se lève"],
				["wait", 0.9], ["do", _close_curtain]]
		2:
			_steps = [["say", "fait un tour"], ["walk", Vector2(8.2, 5.4)], ["wait", 2.5],
				["walk", Vector2(5.6, 5.2)], ["wait", 2.0]]
	_round += 1


func _take_tray() -> bool:
	if power != null and not power.powered("galley"):
		status = "trouve la cuisine hors tension"
		return false
	carrying = true
	return true


## Mends what the fire damaged, if anything; a routine overhaul otherwise.
func _repair() -> bool:
	if power != null:
		power.repair()
	return true


## Sits at the table, with the tray it carries or without one for a pause.
func _sit_down(with_meal := true) -> bool:
	var table := _table()
	for i: int in [1, 0]:
		if table.seats[i] == "":
			seat = i
			table.seats[i] = "crew"
			table.meals[i] = 1.0 if with_meal else -1.0
			table.opened = true
			position_m = ship.table_seats[i]
			carrying = false
			_eaten = 0.0
			return true
	return false


func _leave_table() -> bool:
	var table := _table()
	table.seats[seat] = ""
	table.meals[seat] = -1.0
	seat = -1
	position_m = BESIDE_TABLE
	# Fold the table behind oneself when nobody else is at it.
	table.opened = table.seats.any(func(who: String) -> bool: return who != "")
	return true


## Prefers the second berth, and takes the other one if it is taken.
func _choose_berth() -> bool:
	var found := ship.stations.filter(func(station: Dictionary) -> bool:
		return station.kind == "berth" and ship.props[station.prop].user == "")
	if found.is_empty():
		return false
	_berth = found[-1]
	for step: Array in _steps:
		if step[0] == "walk":
			step[1] = _berth.point
	return true


func _open_curtain() -> bool:
	var prop: Dictionary = ship.props[_berth.prop]
	if prop.user != "":
		return false
	prop.opened = true
	return true


func _lie_down() -> bool:
	var prop: Dictionary = ship.props[_berth.prop]
	if prop.user != "":
		return false
	prop.user = "crew"
	prop.opened = false
	asleep = true
	return true


func _get_up() -> bool:
	var prop: Dictionary = ship.props[_berth.prop]
	prop.user = ""
	prop.opened = true
	asleep = false
	return true


func _close_curtain() -> bool:
	ship.props[_berth.prop].opened = false
	return true


func _take_helm() -> bool:
	var chair := ship.prop_of("seat")
	if chair.user != "":
		speak("Le poste est occupé, mon Commandant.")
		return false
	chair.user = "crew"
	helm = true
	position_m = ship.pilot_seat
	return true


func _leave_helm() -> void:
	ship.prop_of("seat").user = ""
	helm = false
	position_m = ship.pilot_seat + Vector2(0.75, 0.0)


## Leaves its seat, puts down its tray and forgets the activity under way.
func _interrupt() -> void:
	if seat >= 0:
		_leave_table()
	if helm:
		_leave_helm()
	carrying = false
	facing = Vector2.ZERO
	_steps.clear()
	_path = PackedVector2Array()
	_wait = 0.0


## Greets the player on foot once per meeting, when they are close by in the same room.
func _greet(other: Vector2, other_standing: bool) -> void:
	var apart := position_m.distance_to(other)
	if apart > GREET_RESET or not in_room_of(other):
		_greeted = false
	if _greeted or asleep or not other_standing or apart > GREET_REACH or not in_room_of(other):
		return
	_greeted = true
	if speech_left == 0.0:
		speak(GREETINGS[_greetings % GREETINGS.size()])
		_greetings += 1


func _station(kind: String) -> Dictionary:
	return ship.stations.filter(func(station: Dictionary) -> bool: return station.kind == kind)[0]


func _table() -> Dictionary:
	return ship.prop_of("table")


## The free cell of the grid closest to a point.
func _cell(point: Vector2) -> Vector2i:
	var centre := Vector2i((point / CELL).round())
	var best := centre
	var distance := INF
	for x in range(-3, 4):
		for y in range(-3, 4):
			var cell := centre + Vector2i(x, y)
			if CELLS.has_point(cell) and not _grid.is_point_solid(cell) \
					and (Vector2(cell) * CELL).distance_to(point) < distance:
				best = cell
				distance = (Vector2(cell) * CELL).distance_to(point)
	return best
