extends RefCounted
## Two existing officers leave a local post, respond, then return out of sight.
## The room graph contains doors only: no route crosses a lift or another level.

signal returned(name: String)

var _plan
var _crowd
var _posts: Array
var _rooms := {}
var _people := {}
var _floors := {}


func _init(plan, crowd, posts: Array) -> void:
	_plan = plan
	_crowd = crowd
	_posts = posts
	for door: Dictionary in plan.doors:
		for side in 2:
			var room := str(door.between[side])
			if not _rooms.has(room):
				_rooms[room] = []
			_rooms[room].append(str(door.between[1 - side]))

	# Cache connected physical floors once. Lifts are deliberately absent from this graph.
	for room: String in _rooms:
		if _floors.has(room):
			continue
		var pending: Array = [room]
		_floors[room] = room
		while not pending.is_empty():
			var current: String = pending.pop_front()
			for next: String in _rooms.get(current, []):
				if not _floors.has(next):
					_floors[next] = room
					pending.append(next)


func sync(name: String, handle: int, goal: Vector2, active: bool) -> bool:
	var person: Dictionary = _people.get(name, {"active": false, "visible": false})
	if active:
		var walker = _crowd.walkers.get(name)
		if person.visible and walker != null:
			var from := str(_plan.piece_at(walker.position_m).get("piece", ""))
			var to := str(_plan.piece_at(goal).get("piece", ""))
			if not from.is_empty() and not to.is_empty() and _floors.get(from, from) != _floors.get(to, to):
				# Retire through the old post, then redeploy at the target's local post.
				person.active = false
				_people[name] = person
				_crowd.send(name, handle, person.post, person.post)
				return true
		if not person.visible:
			var post := _post_for(goal, handle)
			if not post.is_finite():
				return false
			person["post"] = post
			_crowd.forget(name)
			person.visible = true
		person.active = true
		_crowd.send(name, handle, person.post, goal)
	elif person.active:
		person.active = false
		_crowd.send(name, handle, person.post, person.post)
	elif not person.visible:
		_crowd.forget(name)
	_people[name] = person
	return bool(person.visible)


## On reconnect, custody reconstructs the guards beside their escorted target.
func escort(name: String, handle: int, start: Vector2, goal: Vector2) -> bool:
	if not visible(name):
		var post := _post_for(goal, handle)
		if not post.is_finite():
			return false
		_people[name] = {"active": true, "visible": true, "post": post}
		_crowd.forget(name)
		_crowd.send(name, handle, start, goal)
		return true
	return sync(name, handle, goal, true)


func advance() -> void:
	for name: String in _people:
		var person: Dictionary = _people[name]
		var walker = _crowd.walkers.get(name)
		if person.visible and not person.active and walker != null \
				and walker.position_m.distance_to(person.post) < 0.06:
			person.visible = false
			_crowd.forget(name)
			returned.emit(name)


func forget(name: String) -> void:
	_people.erase(name)


func visible(name: String) -> bool:
	return bool(_people.get(name, {}).get("visible", false))


func post_points(room: String) -> Array:
	for post: Dictionary in _posts:
		if str(post.room) == room:
			return post.points.duplicate()
	return []


func _post_for(goal: Vector2, handle: int) -> Vector2:
	var start := str(_plan.piece_at(goal).get("piece", ""))
	var reachable := {start: true}
	var pending: Array = [start]
	while not pending.is_empty():
		var room: String = pending.pop_front()
		for next: String in _rooms.get(room, []):
			if not reachable.has(next):
				reachable[next] = true
				pending.append(next)
	var best := Vector2.INF
	for post: Dictionary in _posts:
		if not reachable.has(post.room):
			continue
		var at: Vector2 = post.points[(handle - 1) % post.points.size()]
		if not best.is_finite() or goal.distance_squared_to(at) < goal.distance_squared_to(best):
			best = at
	return best
