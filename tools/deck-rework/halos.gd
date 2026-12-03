extends Node2D
## Throwaway mock-up: a faint halo on the floor at each place where something can be done, pulsing
## slowly so it is seen at once without drawing the eye away.

const PX := 96.0
## Radius of a halo, in metres, and pulses by second.
const RADIUS := 0.42
const PULSE := 0.7
const COLOUR := Color("5fe0f0")

## Points of the floor, in metres.
var points: Array[Vector2] = []
var _time := 0.0


func _process(delta: float) -> void:
	_time += delta
	queue_redraw()


func _draw() -> void:
	var glow := 0.5 + 0.5 * sin(_time * TAU * PULSE)
	for point in points:
		var at := point * PX
		for ring in 6:
			var share := 1.0 - ring / 6.0
			draw_circle(at, RADIUS * PX * (0.35 + 0.65 * (1.0 - share)),
					Color(COLOUR, 0.05 * share * (0.4 + 0.6 * glow)))
		draw_arc(at, RADIUS * PX * (0.8 + 0.12 * glow), 0.0, TAU, 40,
				Color(COLOUR, 0.18 + 0.22 * glow), 2.0, true)
