extends Node2D
## Local choreography only: waiting, escort and nursing do not alter health on the server.
const Avatar = preload("res://deck/avatar.gd")
const PX := 96.0
var rooms: Dictionary = {}
var visits: Dictionary = {}
var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/clinic_activity.json"))
var _route: Callable
var _free: Callable

func configure(plan, room_names: Array[String], route: Callable, free_floor: Callable) -> void:
	_route = route
	_free = free_floor
	for child in get_children():
		child.queue_free()
	rooms.clear()
	visits.clear()
	for room: String in room_names:
		var beds: Array = []
		var seats: Array = []
		for prop: Dictionary in plan.props:
			if not str(prop.piece).begins_with(room.trim_suffix("room")):
				continue
			var rect: Rect2 = prop.rect
			if prop.kind == "clinic_bed":
				var approach := _approach(rect)
				if approach.is_finite():
					var room_centre: Vector2 = plan.centre_of(room)
					var head_angle := 0.0
					if rect.size.x > rect.size.y:
						head_angle = -PI * 0.5 if rect.get_center().x < room_centre.x else PI * 0.5
					elif rect.get_center().y > room_centre.y:
						head_angle = PI
					beds.append({"centre":rect.get_center(),"approach":approach,"head_angle":head_angle,"owner":-1})
			elif prop.kind == "clinic_wait":
				var approach := _approach(rect, 0.25)
				if approach.is_finite():
					seats.append({"centre":rect.get_center(),"approach":approach,"owner":-1})
		if beds.is_empty() or seats.is_empty():
			continue
		var doctor := _staff(beds[0].approach, Color("eee6d4"))
		var nurse_home: Vector2 = plan.centre_of(room)
		if not _free.call(nurse_home):
			nurse_home = beds[0].approach
		var nurse := _staff(nurse_home, Color("65aaa8"))
		rooms[room] = {"beds":beds,"seats":seats,"doctor":doctor,"doctor_owner":-1,"doctor_home":doctor.position / PX,"return_path":PackedVector2Array(),"nurse":nurse,"nurse_owner":-1,"nurse_home":nurse_home}

func _staff(at: Vector2, colour: Color) -> Avatar:
	var actor := Avatar.new()
	actor.position = at * PX
	actor.suit = colour
	actor.accent = Color("d6f1ef")
	actor.z_index = 9
	actor.light_mask = 2
	add_child(actor)
	return actor

func _approach(rect: Rect2, clearance := 0.5) -> Vector2:
	for index in 16:
		var normal := Vector2.from_angle(PI + TAU * float(index) / 16.0)
		var point := rect.get_center() + normal * (maxf(rect.size.x, rect.size.y) * 0.5 + clearance)
		if _free.call(point):
			return point
	return Vector2.INF

func start(slot: int, room: String, actor: Avatar) -> bool:
	if not rooms.has(room) or visits.has(slot):
		return false
	for seat: Dictionary in rooms[room].seats:
		if int(seat.owner) != -1:
			continue
		var path: PackedVector2Array = _route.call(actor.position / PX, seat.approach)
		if path.is_empty():
			continue
		seat.owner = slot
		visits[slot] = {"room":room,"actor":actor,"seat":seat,"bed":{},"phase":"arrival","path":path,"remaining":float(settings.wait_seconds)}
		return true
	return false

func cancel(slot: int) -> void:
	if not visits.has(slot):
		return
	var visit: Dictionary = visits[slot]
	var actor: Avatar = visit.actor
	if actor.pose == "patient":
		actor.position = Vector2(visit.bed.approach) * PX
	elif actor.seated:
		actor.position = Vector2(visit.seat.approach) * PX
	actor.pose = ""
	actor.seated = false
	if int(visit.seat.owner) == (-2 if slot == -1 else slot):
		visit.seat.owner = -1
	if not visit.bed.is_empty():
		visit.bed.owner = -1
		if int(rooms[visit.room].nurse_owner) == (-2 if slot == -1 else slot):
			rooms[visit.room].nurse_owner = -1
			(rooms[visit.room].nurse as Avatar).pose = ""
	if int(rooms[visit.room].doctor_owner) == (-3 if slot == -1 else slot):
		rooms[visit.room].doctor_owner = -1
	visits.erase(slot)

func _walk(actor: Avatar, path: PackedVector2Array, delta: float) -> PackedVector2Array:
	if path.is_empty():
		actor.advance(delta, Vector2.ZERO)
		return path
	var here := actor.position / PX
	var next := here.move_toward(path[0], float(settings.walking_speed) * delta)
	actor.position = next * PX
	actor.advance(delta, (next - here).normalized())
	if next.distance_to(path[0]) <= float(settings.arrival_m):
		path.remove_at(0)
	return path

func advance(slot: int, delta: float) -> bool:
	if not visits.has(slot):
		return false
	var v: Dictionary = visits[slot]
	var room: Dictionary = rooms[v.room]
	var actor: Avatar = v.actor
	var doctor: Avatar = room.doctor
	match str(v.phase):
		"arrival":
			v.path = _walk(actor, v.path, delta)
			if v.path.is_empty():
				actor.position = Vector2(v.seat.centre) * PX
				actor.seated = true
				v.phase = "waiting"
		"waiting":
			v.remaining -= delta
			if v.remaining > 0 or int(room.doctor_owner) != -1:
				return true
			for index in room.beds.size():
				var bed: Dictionary = room.beds[index]
				if int(bed.owner) != -1:
					continue
				var escort: PackedVector2Array = _route.call(v.seat.approach, bed.approach)
				var path: PackedVector2Array = _route.call(doctor.position / PX, v.seat.approach)
				if escort.is_empty() or path.is_empty():
					continue
				bed.owner = slot
				room.doctor_owner = slot
				v.bed = bed
				v.nurse = room.nurse
				v.path = path
				v.escort = escort
				v.phase = "fetch"
				break
		"fetch":
			v.path = _walk(doctor, v.path, delta)
			if v.path.is_empty():
				actor.seated = false
				actor.position = Vector2(v.seat.approach) * PX
				v.path = v.escort.duplicate()
				v.patient_path = v.escort.duplicate()
				v.remaining = 0.65
				v.phase = "escort"
		"escort":
			v.path = _walk(doctor, v.path, delta)
			v.remaining -= delta
			if v.remaining <= 0:
				v.patient_path = _walk(actor, v.patient_path, delta)
			if v.path.is_empty() and v.patient_path.is_empty():
				actor.position = Vector2(v.bed.centre) * PX
				actor.rotation = float(v.bed.head_angle)
				actor.moving = false
				actor.pose = "patient"
				actor.facing = Vector2.ZERO
				v.seat.owner = -1
				v.phase = "await_nurse"
				room.doctor_owner = -2
				room.return_path = _route.call(doctor.position / PX, room.doctor_home)
		"await_nurse":
			if int(room.nurse_owner) == -1:
				room.nurse_owner = -2 if slot == -1 else slot
				v.path = _route.call((v.nurse as Avatar).position / PX, v.bed.approach)
				v.phase = "nurse"
		"nurse":
			v.path = _walk(v.nurse, v.path, delta)
			if v.path.is_empty():
				v.phase = "care"
				v.remaining = float(settings.care_seconds)
		"care":
			var nurse: Avatar = v.nurse
			nurse.pose = "busy"
			nurse.facing = (Vector2(v.bed.centre) - nurse.position / PX).normalized()
			nurse.advance(delta, Vector2.ZERO)
			v.remaining -= delta
			if v.remaining <= 0:
				if slot == -1:
					nurse.pose = ""
					room.nurse_owner = -1
					v.phase = "player_done"
				else:
					cancel(slot)
					return false
	return true


func advance_staff(delta: float) -> void:
	advance_player(delta)
	for room: Dictionary in rooms.values():
		if int(room.doctor_owner) == -2:
			room.return_path = _walk(room.doctor, room.return_path, delta)
			if room.return_path.is_empty():
				room.doctor_owner = -1

func available_player_seats(room: String) -> Array:
	var result: Array = []
	if not rooms.has(room):
		return result
	for index in rooms[room].seats.size():
		var seat: Dictionary = rooms[room].seats[index]
		if int(seat.owner) == -1:
			result.append({"key": str(index), "centre": seat.centre, "approach": seat.approach})
	return result

func reserve_player_seat(room: String, key: String, actor: Avatar) -> Dictionary:
	if visits.has(-1) or not rooms.has(room):
		return {}
	var index := int(key)
	if index < 0 or index >= rooms[room].seats.size():
		return {}
	var seat: Dictionary = rooms[room].seats[index]
	if int(seat.owner) != -1:
		return {}
	seat.owner = -2
	visits[-1] = {"room": room, "actor": actor, "seat": seat, "bed": {},
		"phase": "player_wait", "remaining": float(settings.wait_seconds), "path": PackedVector2Array()}
	return {"centre": seat.centre, "approach": seat.approach}

func player_state() -> Dictionary:
	return visits.get(-1, {})

func player_stand() -> Vector2:
	if not visits.has(-1):
		return Vector2.INF
	var visit: Dictionary = visits[-1]
	var approach: Vector2 = visit.bed.approach if not visit.bed.is_empty() and visit.phase in ["player_done", "care", "nurse", "await_nurse"] else visit.seat.approach
	if visit.phase != "player_follow":
		cancel(-1)
	elif int(visit.seat.owner) == -2:
		visit.seat.owner = -1
	return approach

func player_lie() -> Vector2:
	if not visits.has(-1):
		return Vector2.INF
	var visit: Dictionary = visits[-1]
	if visit.phase != "player_follow" or visit.bed.is_empty():
		return Vector2.INF
	visit.phase = "await_nurse"
	visit.actor.rotation = float(visit.bed.head_angle)
	visit.actor.facing = Vector2.ZERO
	visit.actor.moving = false
	visit.actor.pose = "patient"
	return visit.bed.centre

func advance_player(delta: float) -> void:
	if not visits.has(-1):
		return
	var v: Dictionary = visits[-1]
	var room: Dictionary = rooms[v.room]
	var doctor: Avatar = room.doctor
	match str(v.phase):
		"player_wait":
			v.remaining -= delta
			if v.remaining > 0 or int(room.doctor_owner) != -1:
				return
			for bed: Dictionary in room.beds:
				if int(bed.owner) != -1:
					continue
				var path: PackedVector2Array = _route.call(doctor.position / PX, v.seat.approach)
				if path.is_empty():
					continue
				bed.owner = -2
				room.doctor_owner = -3
				v.bed = bed
				v.nurse = room.nurse
				v.path = path
				v.phase = "player_fetch"
				break
		"player_fetch":
			v.path = _walk(doctor, v.path, delta)
			if v.path.is_empty():
				v.path = _route.call(doctor.position / PX, v.bed.approach)
				v.phase = "player_follow"
		"player_follow":
			if not v.path.is_empty():
				v.path = _walk(doctor, v.path, delta)
				if v.path.is_empty():
					room.doctor_owner = -2
					room.return_path = _route.call(doctor.position / PX, room.doctor_home)
		"await_nurse", "nurse", "care":
			advance(-1, delta)
