extends Node2D
## Throwaway trial: a slow glow, used for the reactor and the holo table.

var tex: Texture2D
var radius := 80.0
var color := Color(0.4, 0.9, 1.0, 0.2)
var speed := 1.0
var phase := 0.0


func _process(delta: float) -> void:
	phase += delta * speed
	queue_redraw()


func _draw() -> void:
	if tex == null:
		return
	var a := 0.65 + 0.35 * sin(phase)
	draw_texture_rect(tex, Rect2(-Vector2(radius, radius), Vector2(radius * 2.0, radius * 2.0)), false, Color(color.r, color.g, color.b, color.a * a))
