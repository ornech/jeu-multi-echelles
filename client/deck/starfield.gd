extends ColorRect
## The starry sky under the deck, without an edge. The stars run from the bow to the stern while the
## vessel is under way, stand still when it is at rest, and stretch then vanish during a jump.

const Hyperspace := preload("res://pilot/hyperspace.gd")
## The pace of the nearest stars, in pixels per second, and how fast it is reached.
const PACE := 26.0
const GATHER := 20.0
## How much faster they run at the height of the jump field.
const JUMP_PACE := 900.0

## Where the bow points on the screen.
var bow := Vector2.LEFT
var under_way := false
var _pace := 0.0
var _run := 0.0
var _clock := 0.0
var _level := Hyperspace.intensity(Hyperspace.OFF, 0.0)
var _material := ShaderMaterial.new()


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_material.shader = preload("res://deck/starfield.gdshader")
	material = _material
	set_anchors_preset(Control.PRESET_FULL_RECT)


## The way the stars run, one unit long.
func course() -> Vector2:
	return -bow


func show_jump(phase: String, progress: float) -> void:
	_level = Hyperspace.intensity(phase, progress)


func advance(delta: float) -> void:
	_pace = move_toward(_pace, PACE if under_way else 0.0, GATHER * delta)
	_run += (_pace + JUMP_PACE * _level.warp) * delta
	_clock += delta
	_material.set_shader_parameter("axis", course())
	_material.set_shader_parameter("pixels", size)
	_material.set_shader_parameter("run", _run)
	_material.set_shader_parameter("clock", _clock)
	for key: String in _level:
		_material.set_shader_parameter(key, _level[key])
