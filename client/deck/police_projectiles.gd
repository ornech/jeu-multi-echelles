extends Node2D
## Present server-approved shots with the same molten projectile and audio as the player.

signal impacted(point: Vector2)

const Visual := preload("res://deck/projectile_visual.gd")
const ShotSound := preload("res://deck/shot_sound.gd")
const PX := 96.0

@export var speed := 9.0

var _shots: Array = []
var _sound := ShotSound.new()


func _ready() -> void:
	z_index = 10
	light_mask = 2
	add_child(_sound)


func play_shot(from: Vector2, to: Vector2, seed: int) -> void:
	if not from.is_finite() or not to.is_finite() or from.distance_to(to) < 0.001:
		return
	var visual := Visual.new()
	visual.origin = from
	visual.endpoint = to
	visual.direction = (to - from).normalized()
	visual.flight_left = from.distance_to(to) / speed
	visual.kind = 2
	visual.seed = seed
	_shots.append(visual)
	_sound.play_shot()
	queue_redraw()


func active_count() -> int:
	return _shots.size()


func advance(delta: float) -> void:
	if _shots.is_empty():
		return
	for visual: Visual in _shots.duplicate():
		if visual.flight_left > 0:
			visual.distance = minf(visual.origin.distance_to(visual.endpoint), visual.distance + speed * delta)
			visual.flight_left = maxf(0, visual.origin.distance_to(visual.endpoint) - visual.distance) / speed
			if visual.flight_left <= 0:
				visual.impact_left = Visual.IMPACT_FLASH
				_sound.play_impact(2, visual.distance)
				impacted.emit(visual.endpoint)
		else:
			visual.impact_left = maxf(0, visual.impact_left - delta)
			if visual.impact_left <= 0:
				_shots.erase(visual)
	queue_redraw()


func _process(delta: float) -> void:
	advance(delta)


func _draw() -> void:
	for visual: Visual in _shots:
		visual.paint(self)
