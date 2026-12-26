extends RefCounted
## Serial path requests on a private grid. Workers never touch scene nodes or the live grid.

const WalkGrid := preload("res://deck/walk_grid.gd")

var _plan
var _cell := 0.1
var _grids := {}
var _mutex := Mutex.new()
var _requests: Array = []
var _results: Array = []
var _running := false
var _closed := false


func _init(plan, cell: float) -> void:
	_plan = plan.navigation_copy()
	_cell = cell


func submit(slot: int, version: int, from: Vector2, goals: Array, urgent := false, variation := {}) -> void:
	_mutex.lock()
	if _closed:
		_mutex.unlock()
		return
	for index in range(_requests.size() - 1, -1, -1):
		if int(_requests[index].slot) == slot:
			_requests.remove_at(index)
	var request := {"slot": slot, "version": version, "from": from, "goals": goals.duplicate(), "variation": variation.duplicate()}
	if urgent:
		_requests.push_front(request)
	else:
		_requests.append(request)
	var start := not _running
	_running = true
	_mutex.unlock()
	if start:
		WorkerThreadPool.add_task(_run.bind(self))


func collect() -> Array:
	_mutex.lock()
	var results := _results
	_results = []
	_mutex.unlock()
	return results


func cancel() -> void:
	_mutex.lock()
	_closed = true
	_requests.clear()
	_results.clear()
	_mutex.unlock()


func idle() -> bool:
	_mutex.lock()
	var result := not _running
	_mutex.unlock()
	return result


## The task holds the search until it ends: its owner may let it go while it still works.
func _run(_held: RefCounted) -> void:
	while true:
		_mutex.lock()
		if _closed or _requests.is_empty():
			_running = false
			_mutex.unlock()
			_reap.call_deferred(WorkerThreadPool.get_caller_task_id())
			return
		var request: Dictionary = _requests.pop_front()
		_mutex.unlock()
		var path := PackedVector2Array()
		for goal: Vector2 in request.goals:
			var grid = _grid_for(request.from, goal)
			if grid == null:
				continue
			path = grid.path(request.from, goal)
			if not path.is_empty():
				if not request.variation.is_empty():
					path = varied_path(grid, request.from, path, request.variation)
				break
		_mutex.lock()
		if not _closed:
			_results.append({"slot": request.slot, "version": request.version, "path": path})
		_mutex.unlock()


## The calculation has ended before this deferred cleanup; release the pool's task resources.
func _reap(task: int) -> void:
	var _keep_alive: RefCounted = self
	WorkerThreadPool.wait_for_task_completion(task)


func _grid_for(from: Vector2, to: Vector2):
	var a: Dictionary = _plan.piece_at(from)
	var b: Dictionary = _plan.piece_at(to)
	if a.is_empty() or b.is_empty():
		return null
	var rooms: Array = [str(a.piece)]
	if a.piece != b.piece:
		rooms.append(str(b.piece))
	rooms.sort()
	var key := str(rooms)
	if not _grids.has(key):
		_grids[key] = WalkGrid.new(_plan.navigation_copy(rooms), _cell)
	return _grids[key]


## Checked visual waypoints, computed once in the existing worker, never per frame.
static func varied_path(grid, start: Vector2, path: PackedVector2Array, settings: Dictionary) -> PackedVector2Array:
	var amplitude := maxf(0, float(settings.get("amplitude", 0)))
	var spacing := float(settings.get("spacing", 0))
	if amplitude <= 0 or spacing <= 0:
		return path
	var result := PackedVector2Array()
	var from := start
	var serial := 0
	for end: Vector2 in path:
		var offset := end - from
		var count := floori(offset.length() / spacing)
		for step in range(1, count + 1):
			var base := from.lerp(end, float(step) / (count + 1))
			serial += 1
			var phase := float(hash("%s:%d" % [str(settings.get("seed", 0)), serial]) % 1001) / 500.0 - 1.0
			var point := base + offset.normalized().orthogonal() * amplitude * phase
			var previous := start if result.is_empty() else result[result.size() - 1]
			if grid.plan.piece_at(base).get("piece", "") == grid.plan.piece_at(point).get("piece", "") \
					and grid.is_clear(previous, point) and grid.is_clear(point, end):
				result.append(point)
		result.append(end)
		from = end
	return result
