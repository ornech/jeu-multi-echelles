extends RefCounted
## Throwaway mock-up: the electrical system of the small vessel and the engine fire.
## The generator of the reactor feeds the main bus. A battery feeds the emergency bus once its
## guarded switch is on, but carries only a few kilowatts: the non-vital circuits must be shed
## first, or its breaker trips. Six breakers share the load.
## A fire in the engine room cuts the engines at once and shorts the circuit of the room: the
## network crackles and the lights waver until the reactor stops itself a few seconds later.
## Every figure here is a choice of the mock-up, not a game rule.

## [circuit, label, load in kW, vital].
const CIRCUITS := [
	["light", "ÉCLAIRAGE", 1.2, true],
	["life", "VIE À BORD", 3.0, true],
	["avionics", "AVIONIQUE", 0.8, true],
	["galley", "CUISINE", 2.0, false],
	["hold", "SOUTE", 1.5, false],
	["engine", "SALLE DES MACHINES", 4.0, false],
]
const GENERATOR_KW := 20.0
const BATTERY_KWH := 40.0
const EMERGENCY_KW := 6.0
const RECHARGE_KW := 4.0
## What the short circuit draws while it arcs.
const SHORT_KW := 3.0
## Real seconds: from the fire to the emergency stop of the reactor, of its restart after the
## repair, and of an overload before the emergency breaker trips.
const SCRAM_DELAY := 7.0
const RESTART := 6.0
const OVERLOAD_HOLD := 2.0
## Real seconds for a circuit to reach its full draw once fed, and to fall to nothing once cut:
## fans and pumps spin down, heaters cool.
const RISE := 1.2
const FALL := 3.5
## Brightness of the lights on the emergency bus.
const EMERGENCY_LIGHT := 0.7
## Flickers of a crackling network by real second.
const FLICKER_RATE := 14.0

var fire := false
## The circuit of the engine room is shorted.
var fault := false
## "on", "scram" (emergency stop) or "restart".
var reactor := "on"
## The guarded switch of the emergency power.
var emergency := false
## The emergency breaker opened itself on an overload.
var tripped := false
var charge_kwh := BATTERY_KWH * 0.92
## Circuit -> closed breaker.
var closed := {}
## Circuit -> what it draws now, in kW, following what it is fed with.
var drawn := {}
var _scram_in := 0.0
var _restart_in := 0.0
var _overload := 0.0
var _time := 0.0


func _init() -> void:
	for circuit: Array in CIRCUITS:
		closed[circuit[0]] = true
		drawn[circuit[0]] = circuit[2]


func start_fire() -> void:
	if fire:
		return
	fire = true
	fault = true
	if reactor == "on":
		_scram_in = SCRAM_DELAY


func put_out_fire() -> bool:
	fire = false
	return true


## Mends the shorted circuit and, the fire being out, restarts the reactor.
func repair() -> bool:
	if fire:
		return false
	fault = false
	if reactor == "scram":
		reactor = "restart"
		_restart_in = RESTART
	return true


func toggle(circuit: String) -> void:
	closed[circuit] = not closed[circuit]


func set_emergency(value: bool) -> void:
	emergency = value
	tripped = false
	_overload = 0.0


## `delta` in real seconds, `world_s` the world seconds gone by meanwhile.
func advance(delta: float, world_s: float) -> void:
	_time += delta
	if reactor == "on" and fire:
		_scram_in -= delta
		if _scram_in <= 0.0:
			reactor = "scram"
	elif reactor == "restart":
		_restart_in -= delta
		if _restart_in <= 0.0:
			reactor = "on"
	for circuit: Array in CIRCUITS:
		var fed: bool = powered(circuit[0])
		drawn[circuit[0]] = move_toward(drawn[circuit[0]], circuit[2] if fed else 0.0,
				circuit[2] * delta / (RISE if fed else FALL))
	if main_live():
		charge_kwh = minf(charge_kwh + RECHARGE_KW * world_s / 3600.0, BATTERY_KWH)
	elif on_battery():
		charge_kwh = maxf(charge_kwh - load_kw() * world_s / 3600.0, 0.0)
	if on_battery() and load_kw() > EMERGENCY_KW:
		_overload += delta
		if _overload >= OVERLOAD_HOLD:
			emergency = false
			tripped = true
			_overload = 0.0
	else:
		_overload = 0.0


func main_live() -> bool:
	return reactor == "on"


func on_battery() -> bool:
	return not main_live() and emergency and charge_kwh > 0.0


func live() -> bool:
	return main_live() or on_battery()


func powered(circuit: String) -> bool:
	return live() and closed[circuit]


## The engines may push: no fire and the reactor at work.
func drive_allowed() -> bool:
	return not fire and reactor == "on"


func arcing() -> bool:
	return fault and powered("engine")


func load_kw() -> float:
	if not live():
		return 0.0
	var total := SHORT_KW if arcing() else 0.0
	for circuit: Array in CIRCUITS:
		total += drawn[circuit[0]]
	return total


## What the live source may give, in kW.
func capacity_kw() -> float:
	if main_live():
		return GENERATOR_KW
	return EMERGENCY_KW if on_battery() else 0.0


## World hours the battery lasts at the present load, below zero when it does not discharge.
func autonomy_h() -> float:
	if not on_battery() or load_kw() <= 0.0:
		return -1.0
	return charge_kwh / load_kw()


## Brightness of the lights, from 0 to 1, wavering while the network crackles.
func light_level() -> float:
	if not powered("light"):
		return 0.0
	var level := 1.0 if main_live() else EMERGENCY_LIGHT
	return level * (0.25 + 0.75 * _flicker()) if arcing() else level


## Loudness of the crackle, from 0 to 1.
func crackle() -> float:
	return 0.45 + 0.55 * (1.0 - _flicker()) if arcing() else 0.0


## What the panel shows, the most serious first: [serious, text].
func alerts() -> Array:
	var found: Array = []
	if fire:
		found.append([true, "FEU SALLE DES MACHINES"])
	if reactor == "scram":
		found.append([true, "RÉACTEUR : ARRÊT D'URGENCE"])
	if not live():
		found.append([true, "PANNE GÉNÉRALE"])
	elif not powered("life"):
		found.append([true, "VIE À BORD HORS TENSION"])
	if fault:
		found.append([false, "COURT-CIRCUIT : SALLE DES MACHINES"])
	if tripped:
		found.append([false, "SECOURS DÉCLENCHÉ : SURCHARGE, DÉLESTER"])
	if reactor == "restart":
		found.append([false, "RÉACTEUR : REDÉMARRAGE"])
	if charge_kwh <= 0.0:
		found.append([false, "BATTERIE DE SECOURS VIDE"])
	return found


## The same, as the crew says it.
func remarks() -> Array:
	var found: Array = []
	if fire:
		found.append("feu en salle des machines")
	if reactor == "scram":
		found.append("réacteur à l'arrêt d'urgence")
	if not live():
		found.append("panne générale")
	elif not powered("life"):
		found.append("vie à bord hors tension")
	elif on_battery():
		found.append("nous sommes sur batterie")
	return found


## A steady pseudo-random value from 0 to 1, renewed FLICKER_RATE times a second.
func _flicker() -> float:
	var n := int(_time * FLICKER_RATE)
	n = (n * 1103515245 + 12345) & 0x7fffffff
	n = (n ^ (n >> 13)) * 1274126177 & 0x7fffffff
	var value := float(n % 1000) / 1000.0
	# Now and then the light nearly goes.
	return 0.05 if value < 0.12 else value
