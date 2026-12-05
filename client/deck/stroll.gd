extends RefCounted
## The moves of a crew member at its place (specs/noyau/marche-de-l-equipage.md, 3.10): after a
## while at its place it walks to another, stays a moment and comes back. Display only; the draws
## come from a generator of its own, seeded by its handle.

## The place of its task, and the other places it may walk to.
var home := Vector2.ZERO
var spots: Array = []
var settings: Dictionary
var away := false
var _rng := RandomNumberGenerator.new()
var _left := 0.0


func _init(handle: int, at: Vector2, others: Array, stroll: Dictionary) -> void:
	_rng.seed = handle
	home = at
	spots = others
	settings = stroll
	_left = _draw(settings.every)


## Counts the time spent standing, then sends `walker` to another place or back home.
func advance(delta: float, walker) -> void:
	if spots.is_empty() or walker.walking():
		return
	_left -= delta
	if _left > 0.0:
		return
	if away:
		walker.go_to(home)
		_left = _draw(settings.every)
	else:
		walker.go_to(spots[_rng.randi() % spots.size()])
		_left = _draw(settings.pause)
	away = not away


func _draw(bounds: Array) -> float:
	return _rng.randf_range(float(bounds[0]), float(bounds[1]))
