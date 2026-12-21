extends RefCounted
## Local presentation of passers drinking at a bar. It sends no world messages.

var _rooms: Dictionary = {}
var _visits: Dictionary = {}
var _seats: Dictionary = {}
var _settings: Dictionary


func configure(plan, rooms: Array[String], settings: Dictionary, walkable: Callable, route: Callable) -> void:
	_rooms.clear()
	_seats.clear()
	_visits.clear()
	_settings = settings.duplicate(true)
	for room: String in rooms:
		for prop: Dictionary in plan.props:
			if str(prop.piece) != room or prop.kind != settings.service_kind:
				continue
			var counter: Rect2 = prop.rect
			var along := Vector2.DOWN if counter.size.y > counter.size.x else Vector2.RIGHT
			var normal := Vector2.LEFT if along == Vector2.DOWN else Vector2.UP
			if (plan.centre_of(room) - counter.get_center()).dot(normal) < 0.0:
				normal = -normal
			var depth: float = counter.size.x if along == Vector2.DOWN else counter.size.y
			var service := counter.get_center() + normal * (depth * 0.5 + float(settings.approach_distance_m))
			if walkable.call(service):
				var seats: Array = []
				for chair: Dictionary in plan.props:
					if str(chair.piece) != room or chair.kind != "bar_stool":
						continue
					var sitting: Vector2 = (chair.rect as Rect2).get_center()
					var nearest := Vector2.INF
					for table: Dictionary in plan.props:
						if str(table.piece) == room and table.kind == "bar_table":
							var at: Vector2 = (table.rect as Rect2).get_center()
							if not nearest.is_finite() or sitting.distance_to(at) < sitting.distance_to(nearest):
								nearest = at
					if not nearest.is_finite():
						continue
					var facing := (nearest - sitting).normalized()
					var approach := Vector2.INF
					for direction_index in 12:
						var candidate := sitting + (-facing).rotated(TAU * float(direction_index) / 12.0) * 0.5
						if walkable.call(candidate) and not route.call(service, candidate).is_empty():
							approach = candidate
							break
					if approach.is_finite():
						seats.append({"sitting": sitting, "approach": approach, "facing": facing, "key": str(sitting)})
				if not seats.is_empty():
					_rooms[room] = {"service": service, "seats": seats}
			break


func supports(room: String) -> bool:
	return _rooms.has(room)


func has_visit(slot: int) -> bool:
	return _visits.has(slot)


func start(slot: int, room: String, visit_index: int) -> bool:
	if _visits.has(slot) or not supports(room):
		return false
	var seat: Dictionary = {}
	for candidate: Dictionary in _rooms[room].seats:
		if not _seats.has(candidate.key):
			seat = candidate
			break
	if seat.is_empty():
		return false
	_seats[seat.key] = slot
	var minimum := int(_settings.glasses_min)
	var maximum := int(_settings.glasses_max)
	var spread := maxi(1, maximum - minimum + 1)
	var glasses := minimum + posmod(hash("bar-glasses:%d:%d:%s" % [slot, visit_index, room]), spread)
	_visits[slot] = {"room": room, "service": _rooms[room].service, "seat": seat, "glasses": glasses,
		"drunk": false, "phase": "approach", "remaining": 0.0,
		"vomit": false, "drinks_completed": 0}
	return true


func state_of(slot: int) -> Dictionary:
	return _visits.get(slot, {}).duplicate(true)


func cancel(slot: int) -> void:
	if _visits.has(slot):
		_seats.erase(_visits[slot].seat.key)
	_visits.erase(slot)


func advance(slot: int, delta: float, position: Vector2, idle: bool) -> Dictionary:
	if not _visits.has(slot):
		return {}
	var visit: Dictionary = _visits[slot]
	visit.remaining = float(visit.remaining) - delta
	if visit.phase == "approach":
		if idle and position.distance_to(visit.service) <= float(_settings.arrival_radius_m):
			visit.phase = "to_seat"
			visit.remaining = float(_settings.drink_seconds)
			return {"goal": visit.seat.approach, "carrying_glass": true}
		return {"goal": visit.service, "glasses": visit.glasses}
	if visit.phase == "to_seat":
		if idle and position.distance_to(visit.seat.approach) <= float(_settings.arrival_radius_m):
			visit.phase = "drink"
			visit.remaining = float(_settings.drink_seconds)
		else:
			return {"goal": visit.seat.approach, "carrying_glass": true}
	if visit.phase == "refill":
		if visit.remaining <= 0.0:
			visit.phase = "drink"
			visit.remaining = float(_settings.drink_seconds)
			return {"pose": "drink", "glasses": visit.glasses,
				"drunk": visit.drunk, "drinks_completed": visit.drinks_completed}
		return {"pose": "refill", "glasses": visit.glasses,
			"drunk": visit.drunk, "drinks_completed": visit.drinks_completed}
	if visit.phase == "drink" and visit.remaining <= 0.0:
		visit.drinks_completed = int(visit.drinks_completed) + 1
		visit.drunk = int(visit.drinks_completed) >= int(_settings.drunk_threshold)
		if int(visit.drinks_completed) < int(visit.glasses):
			visit.phase = "refill"
			visit.remaining = float(_settings.refill_pause_seconds)
			return {"pose": "refill", "glasses": visit.glasses, "drunk": visit.drunk,
				"drinks_completed": visit.drinks_completed}
		if visit.drunk:
			var roll := posmod(hash("bar-vomit:%d:%s:%d" % [slot, visit.room, int(visit.glasses)]), 100)
			visit.vomit = roll < int(_settings.vomit_chance_percent)
			visit.phase = "vomit" if visit.vomit else "stagger"
			visit.remaining = float(_settings.vomit_seconds if visit.vomit else _settings.stagger_seconds)
			return {"pose": "vomit" if visit.vomit else "drunk", "drunk": true,
				"glasses": visit.glasses, "drinks_completed": visit.drinks_completed}
		cancel(slot)
		return {"done": true, "glasses": visit.glasses}
	if visit.phase == "vomit" or visit.phase == "stagger":
		if visit.remaining <= 0.0:
			cancel(slot)
			return {"done": true, "glasses": visit.glasses}
		return {"pose": "vomit" if visit.phase == "vomit" else "drunk", "drunk": true,
			"glasses": visit.glasses, "drinks_completed": visit.drinks_completed}
	return {"pose": "drink", "drunk": visit.drunk, "drinks_completed": visit.drinks_completed}
