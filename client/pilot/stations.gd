extends Node3D
## The stations in orbit near our vessel, in its frame: each one stands on the port side of its
## berth, turned the way a vessel moored there looks, and lets it come and go without a hull in its way.

const SkyState := preload("res://pilot/sky_state.gd")
const Station := preload("res://pilot/station.gd")
const Windshield := preload("res://pilot/windshield.gd")
## A station is built when it comes within the first distance, dropped beyond the second.
const SEEN_M := Vector2(60000.0, 80000.0)
## The world is known by images, and in floats: a station shown follows its place, over this time, and
## goes there at once from farther than JUMP_M.
const SETTLES_S := 0.15
const JUMP_M := 5000.0
## Where a station is seen from when we wait for a berth, within WAITING_M of it, and the time to go there.
const ASIDE := Vector3(-520.0, -90.0, -1100.0)
const WAITING_M := 3000.0
const ASIDE_S := 6.0

var _settings: Dictionary
## By name: {node, known, offset, held, flight, aside}; `offset` from us in the scene, `held` its axes
## there before it turns around its body, for the `flight` that leads to it.
var _shown := {}


## `bases` tells what the goods in store look like (pilote.json).
func _init(bases: Dictionary) -> void:
	_settings = bases


## The stations around at `now_ms`, for the vessel whose eye is at `eye` and whose axes in the scene of
## the windshield are `attitude`, its middle at `middle` from the eye and its hull `half` as wide.
func follow(sky: SkyState, now_ms: int, eye: Vector2, attitude: Basis, middle: Vector3, half: float,
		route: Dictionary, delta: float) -> void:
	var time := sky.world_ms(now_ms)
	var berth := str(sky.pilot.vessel.berth) if sky.moored() else ""
	var kept := {}
	for dock: Dictionary in sky.docks if sky.on() else []:
		var named := str(dock.name)
		if dock.get("latitude_ndeg") != null:
			continue
		var there := sky.dock_at(dock, time)
		var away := there - eye
		if berth != named and away.length() > (SEEN_M.y if _shown.has(named) else SEEN_M.x):
			continue
		kept[named] = true
		var known := _known(sky, named)
		if not _shown.has(named):
			_shown[named] = {"known": null, "node": null, "offset": away, "held": null,
					"flight": {}, "aside": 0.0}
		var one: Dictionary = _shown[named]
		if one.known != known:
			_build(one, named, known)
		_place(one, sky, dock, time, away, attitude, berth == named, route, delta)
		var aside := smoothstep(0.0, 1.0, float(one.aside))
		var axes: Basis = attitude.inverse() * _turned(sky, dock, time) * (one.held as Basis)
		one.node.transform = Transform3D(axes, middle + attitude.inverse() * Windshield.in_scene(one.offset)
				+ axes * (ASIDE * aside + Vector3(-half, 0, 0)))
		one.node.berth(berth == named)
	for named: String in _shown.keys():
		if not kept.has(named):
			_shown[named].node.queue_free()
			_shown.erase(named)


## Whether a station is near enough to be seen.
func any() -> bool:
	return not _shown.is_empty()


## The station `named`, null when it is too far to be shown.
func shown(named: String) -> Station:
	return _shown[named].node if _shown.has(named) else null


## How far the nearest station reaches from the eye.
func reach_m() -> float:
	var nearest := INF
	for one: Dictionary in _shown.values():
		nearest = minf(nearest, one.node.position.length() + one.node.reach())
	return nearest if _shown.size() > 0 else 0.0


func _build(one: Dictionary, named: String, known: Dictionary) -> void:
	if one.node != null:
		remove_child(one.node)
		one.node.queue_free()
	one.known = known.duplicate(true)
	one.node = Station.new(named, known, _settings)
	add_child(one.node)


## Moves what is shown of a station towards its place `away` from us, and its axes, while we are there,
## towards ours; on the way, they are those we shall have at the end.
func _place(one: Dictionary, sky: SkyState, dock: Dictionary, time: float, away: Vector2,
		attitude: Basis, ours: bool, route: Dictionary, delta: float) -> void:
	var wanted := Vector2.ZERO if ours else away
	var share := 1.0 - exp(-delta / SETTLES_S)
	one.offset = wanted if (one.offset as Vector2).distance_to(wanted) > JUMP_M \
			else (one.offset as Vector2).lerp(wanted, share)
	var waits: bool = not ours and sky.pilot.get("flight", {}).is_empty() and away.length() < WAITING_M
	one.aside = move_toward(float(one.aside), 1.0 if waits else 0.0, delta / ASIDE_S)
	if ours:
		# Held together: the station turns with us in the sky while we take our place at the berth.
		var axes := (_turned(sky, dock, time).inverse() * attitude).orthonormalized()
		one.held = axes if one.held == null \
				else (one.held as Basis).slerp(axes, minf(delta, 1.0)).orthonormalized()
		return
	var flight: Dictionary = sky.pilot.get("flight", {})
	var leads: bool = str(flight.get("to", "")) == str(dock.name) and flight != one.flight
	if one.held != null and not leads:
		return
	one.flight = flight
	# The way up is that of our vessel when nothing below tells it.
	var berth := sky.berth_axes(dock, time, route)
	var up := Windshield.upright(berth.aim,
			Windshield.level(berth.aim, berth.down, 0.0 if attitude.x.y > 0.0 else 180.0))
	one.held = (_turned(sky, dock, berth.time_ms).inverse()
			* Basis.looking_at(Windshield.in_scene(berth.aim), up)).orthonormalized()


## How a station has turned around its body, in the scene.
func _turned(sky: SkyState, dock: Dictionary, time: float) -> Basis:
	var out := sky.dock_at(dock, time) - sky.from_frame(str(dock.body), time)
	return Basis(Vector3.UP, out.angle())


func _known(sky: SkyState, named: String) -> Dictionary:
	for one: Dictionary in sky.pilot.get("establishments", []):
		if one.name == named:
			return one
	return {}
