extends Node2D
## Throwaway mock-up: a fire seen from above, tongues of flame around a hot core under drifting
## smoke. Drawn in pixels around its node.

## Radius of the burning patch, in pixels.
var radius := 60.0
var _time := 0.0


func _process(delta: float) -> void:
	if visible:
		_time += delta
		queue_redraw()


func _draw() -> void:
	# Smoke spreads and thins as it drifts away.
	for i in 9:
		var age := fmod(_time * 0.35 + i / 9.0, 1.0)
		var angle := i * 2.4 + sin(_time * 0.3 + i) * 0.4
		var at := Vector2.from_angle(angle) * radius * (0.4 + 1.6 * age)
		draw_circle(at, radius * (0.5 + 0.9 * age), Color(0.16, 0.16, 0.17, 0.32 * (1.0 - age)))
	var layers := [[1.0, Color("b3261e")], [0.74, Color("f0641e")], [0.5, Color("ffb23c")],
			[0.26, Color("fff1a8")]]
	for layer: Array in layers:
		var points := PackedVector2Array()
		var count := 22
		for i in count:
			var angle := TAU * i / count
			# Tongues flicker in and out around the patch.
			var reach := 0.62 + 0.38 * absf(sin(_time * 7.0 + i * 1.7 + layer[0] * 5.0)) \
					* (1.0 if i % 2 == 0 else 0.55)
			points.append(Vector2.from_angle(angle) * radius * layer[0] * reach)
		draw_colored_polygon(points, layer[1])
