extends ColorRect
## The hyperspace passage over the windshield. `show_phase` is given the phase of the jump and
## its progress; the effect is a drawing and holds no value of the world.

## The phases of a jump, in order: the charge bends the sky then draws the veil, the transit
## holds the veil, the emergence lifts it and the sky straightens.
const OFF := "off"
const CHARGE := "charge"
const TRANSIT := "transit"
const EMERGENCE := "emergence"

var phase := OFF
var progress := 0.0
var _material := ShaderMaterial.new()
var _clock := 0.0


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	color = Color.WHITE
	_material.shader = preload("res://pilot/hyperspace.gdshader")
	material = _material
	visible = false


## The bending of the sky, the cover of the transit veil and the soft light of the emergence for
## a phase and its progress. Every curve starts and ends flat, so no phase change cuts.
static func intensity(of_phase: String, of_progress: float) -> Dictionary:
	var t := clampf(of_progress, 0.0, 1.0)
	match of_phase:
		CHARGE:
			return {"warp": smoothstep(0.0, 1.0, t), "veil": smoothstep(0.55, 1.0, t), "glow": 0.0}
		TRANSIT:
			return {"warp": 1.0, "veil": 1.0, "glow": 0.0}
		EMERGENCE:
			return {
				"warp": 1.0 - smoothstep(0.0, 1.0, t),
				"veil": 1.0 - smoothstep(0.0, 0.6, t),
				"glow": 0.35 * sin(PI * t),
			}
	return {"warp": 0.0, "veil": 0.0, "glow": 0.0}


## The phase and progress at the world time `now_ms` of a jump `window` (`started_ms`,
## `emerges_ms`): the charge then the emergence last `durations` real milliseconds (`charge`,
## `emergence`), the world running `rate` times faster than real time.
static func phase_at(window: Dictionary, now_ms: float, rate: float, durations: Dictionary) -> Array:
	if window.is_empty():
		return [OFF, 0.0]
	var pace := maxf(rate, 0.001)
	var since := (now_ms - float(window.get("started_ms", 0))) / pace
	var after := (now_ms - float(window.get("emerges_ms", 0))) / pace
	var charge := maxf(float(durations.get("charge", 0)), 1.0)
	var emergence := maxf(float(durations.get("emergence", 0)), 1.0)
	if since < 0.0:
		return [OFF, 0.0]
	if after < 0.0:
		return [CHARGE, since / charge] if since < charge else [TRANSIT, 0.0]
	if after < emergence:
		return [EMERGENCE, after / emergence]
	return [OFF, 0.0]


func show_phase(of_phase: String, of_progress: float) -> void:
	phase = of_phase
	progress = of_progress
	visible = of_phase != OFF
	var level := intensity(of_phase, of_progress)
	for key: String in level:
		_material.set_shader_parameter(key, level[key])


func _process(delta: float) -> void:
	if visible:
		_clock += delta
		_material.set_shader_parameter("clock", _clock)
		var screen := get_viewport_rect().size
		if size.y > 0.0 and screen.x > 0.0 and screen.y > 0.0:
			_material.set_shader_parameter("aspect", size.x / size.y)
			_material.set_shader_parameter("span", size / screen)
