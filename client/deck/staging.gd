extends RefCounted
## The containers on the loading ground, as shown: which place each one holds as long as it is
## there, which ones the carrier brings or fetches, and which ones rest on the ground. The views of
## the server say what is staged; nothing here changes it.

const LoadingGround := preload("res://deck/loading_ground.gd")
const StraddleCarrier := preload("res://deck/straddle_carrier.gd")

var ground: LoadingGround
var carrier: StraddleCarrier

var _spots := {}  # container id -> its place, in metres
var _known := {}  # container id -> what the last view said of it
var _held := {}  # containers in the hold or in the hands at the last view
var _unloaded := {}  # containers that came out of the hold here: they stand on the pad
var _collected := {}  # containers the carrier took away while the views still list them
var _seen := false


## Another ground (vessel, dock, hatch): the places are given again.
func take_ground(new_ground: LoadingGround) -> void:
	ground = new_ground
	_spots.clear()


func take_carrier(new_carrier: StraddleCarrier) -> void:
	carrier = new_carrier
	carrier.taken.connect(_on_taken)
	_known.clear()
	_held.clear()
	_unloaded.clear()
	_collected.clear()
	_spots.clear()
	_seen = false


func _on_taken(id: int) -> void:
	_spots.erase(id)
	if _known.has(id):
		_collected[id] = true


## The place of a container, the same as long as it stays on the ground.
func spot(id: int) -> Vector2:
	if _spots.has(id):
		return _spots[id]
	var candidates: Array[Vector2] = []
	if _unloaded.has(id):
		candidates.append_array(ground.pad_places)
	candidates.append_array(ground.places)
	var found: Vector2 = candidates[-1]
	for place in candidates:
		if not _spots.values().has(place):
			found = place
			break
	_spots[id] = found
	ground.reach(found)
	return found


## Marks a container set down from the hold; `back` when it is in the hands again after all.
func unload(id: int, back := false) -> void:
	_spots.erase(id)
	if back:
		_unloaded.erase(id)
	else:
		_unloaded[id] = true


## Whether the container rests on the ground, neither on the carrier nor gone with it.
func on_ground(id: int) -> bool:
	return not _collected.has(id) and (carrier == null or not carrier.brings(id))


## Whether the character can take it: not the ones the carrier is to fetch.
func takeable(id: int) -> bool:
	return on_ground(id) and (carrier == null or not carrier.fetches(id))


## Compares a view with the previous one. `held` are the ids in the hold, in the hands or on the
## way between them; `received` tells the containers the station has received for good.
func follow(staged: Array, held: Dictionary, received: Callable) -> void:
	if ground == null or carrier == null:
		return
	var present := {}
	for item: Dictionary in staged:
		var id := int(item.get("id", 0))
		present[id] = item
		if held.has(id):
			continue
		if _held.has(id) and not _known.has(id) or received.call(item):
			if not _unloaded.has(id):
				unload(id)
		if received.call(item):
			if not _collected.has(id):
				_send(id, item, false)
		elif _seen and not _known.has(id) and not _unloaded.has(id):
			_send(id, item, true)
		else:
			spot(id)
	for id: int in _known:
		if present.has(id):
			continue
		if carrier.brings(id):
			carrier.forget(id)
			_spots.erase(id)
		elif held.has(id) or _collected.has(id):
			_spots.erase(id)
		elif _spots.has(id):
			_send(id, _known[id], false)
		_collected.erase(id)
	for id: int in held:
		_unloaded.erase(id)
	_known = present
	_held = held
	_seen = true


func _send(id: int, item: Dictionary, bring: bool) -> void:
	var at := spot(id)
	var entry := ground.way_in(at, StraddleCarrier.APPROACH, StraddleCarrier.SIDE)
	if bring:
		carrier.bring(id, item, at, entry, ground.crate)
	else:
		carrier.fetch(id, item, at, entry, ground.crate)
