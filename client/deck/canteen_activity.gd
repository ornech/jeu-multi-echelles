extends RefCounted
## Client-only dining visits. Geometry and timing are injected; no world message is sent.

var _rooms: Dictionary = {}
var _visits: Dictionary = {}
var _seats: Dictionary = {}
var _servers: Dictionary = {}
var _settings: Dictionary


func configure(plan, rooms: Array[String], settings: Dictionary, walkable: Callable, route: Callable) -> void:
	_rooms.clear()
	_visits.clear()
	_seats.clear()
	_servers.clear()
	_settings = settings.duplicate(true)
	for room: String in rooms:
		var counters: Array = []
		var benches: Array = []
		var tables: Array = []
		for prop: Dictionary in plan.props:
			if str(prop.piece) != room:
				continue
			if prop.kind == settings.service_kind:
				counters.append(prop)
			elif prop.kind == settings.seat_kind:
				benches.append(prop)
			elif prop.kind == settings.table_kind:
				tables.append(prop)
		if counters.is_empty() or tables.is_empty():
			continue
		var counter: Rect2 = counters[0].rect
		var centre: Vector2 = plan.centre_of(room)
		var along := Vector2.DOWN if counter.size.y > counter.size.x else Vector2.RIGHT
		var normal := Vector2.LEFT if along == Vector2.DOWN else Vector2.UP
		if (centre - counter.get_center()).dot(normal) < 0.0:
			normal = -normal
		var depth: float = counter.size.x if along == Vector2.DOWN else counter.size.y
		var service := counter.get_center() + normal * (depth * 0.5 + float(settings.approach_distance_m))
		var returns := service + along * float(settings.return_offset_m)
		if not walkable.call(returns):
			returns = service - along * float(settings.return_offset_m)
		if not walkable.call(service) or not walkable.call(returns):
			continue
		var seats: Array = []
		for bench: Dictionary in benches:
			var rect: Rect2 = bench.rect
			var axis := Vector2.RIGHT if rect.size.x >= rect.size.y else Vector2.DOWN
			var length: float = maxf(rect.size.x, rect.size.y)
			for sign_value: float in [-1.0, 1.0]:
				var approach := rect.get_center() + axis * sign_value * (length * 0.5 + float(settings.approach_distance_m))
				if not walkable.call(approach) or str(plan.piece_at(approach).get("piece", "")) != room:
					continue
				var path: PackedVector2Array = route.call(service, approach)
				if path.is_empty():
					continue
				var sitting := rect.get_center() + axis * sign_value * maxf(0.0, length * 0.5 - float(settings.seat_edge_margin_m))
				var table: Dictionary = tables[0]
				for candidate: Dictionary in tables:
					if (candidate.rect as Rect2).get_center().distance_to(sitting) < (table.rect as Rect2).get_center().distance_to(sitting):
						table = candidate
				var tabletop: Rect2 = table.rect
				var facing := Vector2(-axis.y, axis.x)
				if (tabletop.get_center() - sitting).dot(facing) < 0.0:
					facing = -facing
				var half_length := (tabletop.size.x if axis == Vector2.RIGHT else tabletop.size.y) * 0.5
				var half_depth := (tabletop.size.y if axis == Vector2.RIGHT else tabletop.size.x) * 0.5
				var along_table := clampf((sitting - tabletop.get_center()).dot(axis),
					-maxf(0.0, half_length - 0.25), maxf(0.0, half_length - 0.25))
				var tray := tabletop.get_center() + axis * along_table - facing * maxf(0.0, half_depth - 0.2)
				# A bench with no table in front of it is a waiting bench: nobody eats there.
				if sitting.distance_to(tray) > float(settings.tray_reach_m):
					continue
				seats.append({"key": "%s:%d" % [room, seats.size()], "approach": approach,
					"sitting": sitting, "facing": facing, "tray": tray, "table": tabletop})
				break # One reservation per physical banquette in this first activity.
		if not seats.is_empty():
			_rooms[room] = {"service": service, "returns": returns, "seats": seats}


func has_visit(slot: int) -> bool:
	return _visits.has(slot)


func supports(room: String) -> bool:
	return _rooms.has(room)


func start(slot: int, room: String, occupied: Callable) -> bool:
	if _visits.has(slot) or not _rooms.has(room):
		return false
	for seat: Dictionary in _rooms[room].seats:
		if _seats.has(seat.key) or occupied.call(seat.sitting) or occupied.call(seat.approach):
			continue
		_seats[seat.key] = slot
		_visits[slot] = {"room": room, "seat": seat, "phase": "to_wait", "requested": false,
			"remaining": float(_settings.travel_timeout_seconds), "carrying": false, "food_left": 1.0}
		if not _servers.has(room):
			_servers[room] = slot
			_visits[slot].phase = "to_service"
		return true
	return false


func state_of(slot: int) -> Dictionary:
	return _visits.get(slot, {}).duplicate(true)


## Cancelling also returns the walkable point from which the avatar sat down.
func cancel(slot: int) -> Vector2:
	if not _visits.has(slot):
		return Vector2.INF
	var visit: Dictionary = _visits[slot]
	_seats.erase(visit.seat.key)
	if _servers.get(visit.room, -1) == slot:
		_servers.erase(visit.room)
	_visits.erase(slot)
	return visit.seat.approach if visit.phase == "eat" else Vector2.INF


func _phase(visit: Dictionary, phase: String, seconds: float) -> void:
	visit.phase = phase
	visit.remaining = seconds
	visit["duration"] = seconds
	visit.requested = false


func advance(slot: int, delta: float, position: Vector2, idle: bool) -> Dictionary:
	if not _visits.has(slot):
		return {}
	var visit: Dictionary = _visits[slot]
	var room: Dictionary = _rooms[visit.room]
	visit.remaining = float(visit.remaining) - delta
	if visit.phase == "eat":
		visit.food_left = clampf(float(visit.remaining) / maxf(float(visit.duration), 0.001), 0.0, 1.0)
	if visit.remaining <= 0.0:
		match str(visit.phase):
			"collect":
				visit.carrying = true
				_servers.erase(visit.room)
				_phase(visit, "to_seat", float(_settings.travel_timeout_seconds))
			"eat":
				_phase(visit, "to_return", float(_settings.travel_timeout_seconds))
				return {"stand": visit.seat.approach, "carrying": true, "food_left": 0.0}
			"clear":
				cancel(slot)
				return {"done": true}
			_:
				var stand := cancel(slot)
				return {"done": true, "stand": stand}
	if visit.phase == "waiting" and not _servers.has(visit.room):
		_servers[visit.room] = slot
		_phase(visit, "to_service", float(_settings.travel_timeout_seconds))
	var goal: Vector2 = Vector2.INF
	match str(visit.phase):
		"to_service": goal = room.service
		"to_wait", "to_seat": goal = visit.seat.approach
		"to_return": goal = room.returns
	if goal.is_finite():
		if idle and position.distance_to(goal) <= float(_settings.arrival_radius_m):
			match str(visit.phase):
				"to_service": _phase(visit, "collect", float(_settings.service_seconds))
				"to_wait": _phase(visit, "waiting", float(_settings.wait_timeout_seconds))
				"to_seat": _phase(visit, "eat", float(_settings.meal_seconds) + float(slot % 5) * float(_settings.meal_variation_seconds) / 4.0)
				"to_return": _phase(visit, "clear", float(_settings.clear_seconds))
		elif not bool(visit.requested):
			visit.requested = true
			return {"goal": goal, "carrying": visit.carrying, "food_left": visit.food_left}
	var result := {"carrying": visit.carrying, "seated": visit.phase == "eat", "food_left": visit.food_left}
	if visit.phase == "eat":
		result["position"] = visit.seat.sitting
		result["facing"] = visit.seat.facing
		result["tray"] = visit.seat.tray
	return result


func available_seats(room: String) -> Array:
	var result: Array = []
	for seat: Dictionary in _rooms.get(room, {}).get("seats", []):
		if not _seats.has(seat.key):
			result.append(seat.duplicate(true))
	return result


func reserve_player_seat(room: String, key: String) -> Dictionary:
	for seat: Dictionary in available_seats(room):
		if seat.key == key:
			_seats[key] = -1
			return seat
	return {}


func release_player_seat(key: String) -> void:
	if _seats.get(key, 0) == -1:
		_seats.erase(key)
