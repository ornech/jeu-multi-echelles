extends Node2D
## The gangway between the airlock of the vessel and its dock (specs/noyau/placement-a-quai.md,
## PQ-R4 to PQ-R7). It slides back into the dock once its two doors are shut, and lets people
## through only when it is laid. PROVISIONAL representation in primitives, like the cargo ramp.

const PX := 96.0
const Layer := preload("res://deck/layer.gd")

const LAY_SECONDS := 2.8
## Spacing and margins of the guide lamps along the two edges, in pixels.
const LAMP_STEP := 28.0
const LAMP_MARGIN := 12.0
const LAMP_EDGE := 5.0
## Pace of the light that runs along the lamps: seconds from one to the next, pause at each end.
const WAVE_STEP := 0.055
const WAVE_PAUSE := 0.20

## The passage once laid, in metres.
var passage := Rect2()

var _towards_dock := Vector2.DOWN
var _floor: Texture2D
var _wanted := true
## The part of the length that is out of the dock, from 0 to 1.
var _laid := 1.0
var _light_time := 0.0
var _plate: Layer
var _lamps: Layer


func configure(area: Rect2, towards_dock: Vector2, floor_texture: Texture2D, open: bool) -> void:
	passage = area
	_towards_dock = Vector2(signf(towards_dock.x), 0.0) \
			if absf(towards_dock.x) > absf(towards_dock.y) else Vector2(0.0, signf(towards_dock.y))
	_floor = floor_texture
	_plate = _layer(-8, _paint_plate)
	_plate.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	_plate.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	_lamps = _layer(1, _paint_lamps)
	var unshaded := CanvasItemMaterial.new()
	unshaded.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_lamps.material = unshaded
	settle(open)


## Lays or puts away the gangway at once, with no movement shown.
func settle(open: bool) -> void:
	_wanted = open
	_laid = 1.0 if open else 0.0
	_redraw()


## Asks for the gangway to be laid or put away.
func request(open: bool) -> void:
	_wanted = open


## Laid and asked to stay so: the only state in which its doors may open.
func is_open() -> bool:
	return _wanted and _laid >= 1.0


## Whether the plate or its doors have still to move; `doors_shut` when both doors are.
func is_moving(doors_shut: bool) -> bool:
	return _laid < 1.0 if _wanted else _laid > 0.0 or not doors_shut


## Whether the plate itself slides.
func is_sliding() -> bool:
	return _laid > 0.0 and _laid < 1.0


## Whether someone at `point` stands on the gangway or in one of its doorways.
func holds(point: Vector2, margin: float) -> bool:
	return passage.grow(margin).has_point(point)


func advance(delta: float, doors_shut: bool) -> void:
	_light_time += delta
	_lamps.queue_redraw()
	var target := 1.0 if _wanted else 0.0
	if is_equal_approx(_laid, target) or (not _wanted and not doors_shut):
		return
	_laid = move_toward(_laid, target, delta / LAY_SECONDS)
	_redraw()


## What is out of the dock now, in pixels.
func shown_rect() -> Rect2:
	var hidden := passage.size * _towards_dock.abs() * (1.0 - _laid)
	var shown := Rect2(passage.position, passage.size - hidden)
	if _towards_dock.x + _towards_dock.y > 0.0:
		shown.position += hidden
	return Rect2(shown.position * PX, shown.size * PX)


func _layer(z: int, painter: Callable) -> Layer:
	var layer := Layer.new()
	layer.z_index = z
	layer.painter = painter
	add_child(layer)
	return layer


func _redraw() -> void:
	_plate.queue_redraw()
	_lamps.queue_redraw()


func _paint_plate(c: CanvasItem) -> void:
	if _laid > 0.0:
		c.draw_texture_rect(_floor, shown_rect(), true)


func _paint_lamps(c: CanvasItem) -> void:
	var shown := shown_rect()
	var along := _towards_dock.abs()
	var across := Vector2.ONE - along
	var count := int((shown.size.dot(along) - LAMP_MARGIN) / LAMP_STEP) + 1
	if _laid <= 0.0 or count <= 0 or shown.size.dot(along) <= LAMP_MARGIN:
		return
	var wave := _wave(count)
	for index in count:
		var glow := clampf(1.0 - absf(float(index) - wave) * 0.35, 0.16, 1.0)
		var at := shown.position + along * (LAMP_MARGIN + index * LAMP_STEP)
		for side: float in [LAMP_EDGE, shown.size.dot(across) - LAMP_EDGE]:
			c.draw_circle(at + across * side, 6.0, Color("#4fe58b", 0.16 * glow))
			c.draw_circle(at + across * side, 3.0, Color("#57e88d", glow))


## The place of the light that runs to one end, waits, and comes back.
func _wave(count: int) -> float:
	var travel := WAVE_STEP * float(count - 1)
	var phase := fmod(_light_time, (travel + WAVE_PAUSE) * 2.0)
	if phase >= travel + WAVE_PAUSE:
		phase = maxf(0.0, travel * 2.0 + WAVE_PAUSE - phase)
	return minf(phase, travel) / WAVE_STEP
