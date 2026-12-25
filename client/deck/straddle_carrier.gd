extends Node2D
## The automated straddle carrier of the dock: it brings each container the logistics of the
## station has staged to its place at the foot of the ramp, and comes to fetch the delivered ones
## on their pad. Display only: the server says which containers are there, the carrier says since
## when they rest on the ground. It passes over the containers and stops for whoever is ahead.

## A container it came to fetch has left the ground.
signal taken(id: int)
signal moved

const PX := 96.0
const SPEED := 3.6
const ACCELERATION := 2.4
const HANDLING_SECONDS := 1.4
const APPROACH := 30.0
## Overhang of the frame around the container, along the way and across it.
const LONG := 0.9
const SIDE := 0.7
const FADE := 3.0
const AHEAD := 1.7

enum Phase { AWAY, COMING, HANDLING, LEAVING }

## Draws a container: (canvas, rect in pixels, item).
var paint_crate := Callable()

var _jobs: Array[Dictionary] = []
var _phase := Phase.AWAY
var _at := Vector2.ZERO
var _entry := Vector2.ZERO
var _speed := 0.0
var _left := 0.0
var _crate := Vector2.ONE
var _clock := 0.0


func size() -> Vector2:
	return _crate + _along() * LONG + _aside() * SIDE


func working() -> bool:
	return not _jobs.is_empty()


## The solid ground it takes, empty when it is away.
func body() -> Rect2:
	return Rect2() if _phase == Phase.AWAY else Rect2(_at - size() * 0.5, size())


## Whether the container `id` waits for the carrier to bring it, or is on it.
func brings(id: int) -> bool:
	return _jobs.any(func(job: Dictionary) -> bool:
		return job.id == id and job.bring and not job.get("done", false))


func fetches(id: int) -> bool:
	return _jobs.any(func(job: Dictionary) -> bool: return job.id == id and not job.bring)


## The delivered containers still on the ground, with their place.
func resting() -> Array[Dictionary]:
	return _jobs.filter(func(job: Dictionary) -> bool:
		return not job.bring and not job.get("done", false))


func bring(id: int, item: Dictionary, at: Vector2, entry: Vector2, crate: Vector2) -> void:
	_add({"id": id, "item": item, "at": at, "entry": entry, "crate": crate, "bring": true})


func fetch(id: int, item: Dictionary, at: Vector2, entry: Vector2, crate: Vector2) -> void:
	_add({"id": id, "item": item, "at": at, "entry": entry, "crate": crate, "bring": false})


## The container is no longer to bring: it is loaded, or back in the storage.
func forget(id: int) -> void:
	for index in range(_jobs.size() - 1, -1, -1):
		if _jobs[index].id == id and not _jobs[index].get("done", false):
			if index == 0 and _phase != Phase.AWAY:
				_jobs[0].item = {}
				_jobs[0].done = true
				_phase = Phase.LEAVING
			else:
				_jobs.remove_at(index)
	moved.emit()


func _add(job: Dictionary) -> void:
	if _jobs.any(func(other: Dictionary) -> bool:
			return other.id == job.id and other.bring == job.bring and not other.get("done", false)):
		return
	_jobs.append(job)
	moved.emit()


## `walker` is the character on the ground, Vector2.INF when there is none.
func advance(delta: float, walker: Vector2) -> void:
	if _jobs.is_empty():
		return
	_clock += delta
	var job := _jobs[0]
	match _phase:
		Phase.AWAY:
			_at = job.entry
			_entry = job.entry
			_crate = job.crate
			_speed = 0.0
			_phase = Phase.COMING
		Phase.COMING:
			if _drive(job.at, delta, walker):
				_phase = Phase.HANDLING
				_left = HANDLING_SECONDS
		Phase.HANDLING:
			_left -= delta
			if _left <= 0.0:
				job["done"] = true
				_phase = Phase.LEAVING
				if not job.bring:
					taken.emit(int(job.id))
				moved.emit()
		Phase.LEAVING:
			if _drive(_entry, delta, walker):
				_jobs.pop_front()
				_phase = Phase.AWAY
				moved.emit()
	queue_redraw()


## One step towards `to`, slowing down before it; true once there.
func _drive(to: Vector2, delta: float, walker: Vector2) -> bool:
	var gap := _at.distance_to(to)
	if gap < 0.01:
		_at = to
		_speed = 0.0
		return true
	var wanted := minf(SPEED, sqrt(2.0 * ACCELERATION * gap))
	if blocked(to, walker):
		wanted = 0.0
	_speed = move_toward(_speed, wanted, ACCELERATION * delta * (4.0 if wanted < _speed else 1.0))
	_at = _at.move_toward(to, maxf(_speed, 0.05 if wanted > 0.0 else 0.0) * delta)
	return false


## Whether the character stands in the way, close ahead.
func blocked(to: Vector2, walker: Vector2) -> bool:
	if not walker.is_finite():
		return false
	var way := (to - _at).normalized()
	var apart := walker - _at
	var half := size() * 0.5
	return apart.dot(way) > 0.0 and apart.dot(way) < absf(half.dot(way.abs())) + AHEAD \
			and absf(apart.dot(way.orthogonal())) < absf(half.dot(way.orthogonal().abs())) + 0.35


func _along() -> Vector2:
	if _jobs.is_empty():
		return Vector2.RIGHT
	var way: Vector2 = (_jobs[0].at - _jobs[0].entry).abs()
	return Vector2.DOWN if way.y > way.x else Vector2.RIGHT


func _aside() -> Vector2:
	return Vector2.ONE - _along()


func _draw() -> void:
	if _phase == Phase.AWAY or _jobs.is_empty():
		return
	var job := _jobs[0]
	var shown := clampf(_at.distance_to(_entry) / FADE, 0.0, 1.0) if _phase != Phase.HANDLING else 1.0
	if _entry.is_equal_approx(job.at):
		shown = 1.0
	modulate.a = shown
	var loaded: bool = not job.item.is_empty() and job.bring != bool(job.get("done", false))
	# While it lowers or lifts a container, the container seems nearer the ground or the frame.
	var height := 1.0
	if _phase == Phase.HANDLING:
		height = _left / HANDLING_SECONDS if job.bring else 1.0 - _left / HANDLING_SECONDS
	elif not loaded:
		height = 0.0
	draw_set_transform(_at * PX, PI * 0.5 if _along() == Vector2.DOWN else 0.0)
	var frame := Vector2(_crate.dot(_along()) + LONG, _crate.dot(_aside()) + SIDE) * PX
	draw_rect(Rect2(-frame * 0.5 + Vector2(8, 10), frame), Color(0.01, 0.02, 0.03, 0.28))
	if (loaded or _phase == Phase.HANDLING) and paint_crate.is_valid() and not job.item.is_empty():
		draw_set_transform(_at * PX, 0.0, Vector2.ONE * (1.0 + 0.05 * height))
		var box := _crate * PX
		paint_crate.call(self, Rect2(-box * 0.5, box), job.item)
		draw_set_transform(_at * PX, PI * 0.5 if _along() == Vector2.DOWN else 0.0)
	_draw_frame(frame)
	draw_set_transform(Vector2.ZERO)


func _draw_frame(frame: Vector2) -> void:
	var half := frame * 0.5
	var steel := Color("#c9922f")
	var dark := Color("#20282c")
	# Four wheel sets, on both sides of the container.
	for x: float in [-half.x + 26.0, half.x - 26.0]:
		for y: float in [-half.y + 8.0, half.y - 8.0]:
			draw_rect(Rect2(x - 24.0, y - 9.0, 48.0, 18.0), Color("#0d1113"))
			draw_rect(Rect2(x - 20.0, y - 6.0, 40.0, 12.0), Color("#39444a"))
	# Two side beams, joined by three cross beams that leave the container visible.
	for y: float in [-half.y + 8.0, half.y - 8.0]:
		draw_rect(Rect2(-half.x + 6.0, y - 8.0, frame.x - 12.0, 16.0), steel)
		draw_line(Vector2(-half.x + 10.0, y - 3.0), Vector2(half.x - 10.0, y - 3.0),
				steel.lightened(0.35), 2.0)
		draw_rect(Rect2(-half.x + 6.0, y - 8.0, frame.x - 12.0, 16.0), dark, false, 2.0)
	for x: float in [-half.x + 26.0, 0.0, half.x - 26.0]:
		draw_rect(Rect2(x - 9.0, -half.y + 8.0, 18.0, frame.y - 16.0), steel.darkened(0.12))
		draw_rect(Rect2(x - 9.0, -half.y + 8.0, 18.0, frame.y - 16.0), dark, false, 2.0)
	# The control unit, its two scanners, and a calm amber light while it works.
	draw_rect(Rect2(-24.0, -17.0, 48.0, 34.0), dark)
	draw_rect(Rect2(-24.0, -17.0, 48.0, 34.0), Color("#8d9ba2"), false, 2.0)
	var glow := 0.55 + 0.45 * sin(_clock * 3.0)
	draw_circle(Vector2(0, 0), 13.0, Color(1.0, 0.68, 0.2, 0.16 * glow))
	draw_circle(Vector2(0, 0), 5.0, Color(1.0, 0.72, 0.25, 0.5 + 0.5 * glow))
	for x: float in [-half.x + 6.0, half.x - 6.0]:
		draw_circle(Vector2(x, 0.0), 7.0, dark)
		draw_circle(Vector2(x, 0.0), 3.5, Color("#56c8d8"))
