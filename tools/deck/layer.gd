extends Node2D
## A drawing layer: the owner gives the function that paints it.

var painter: Callable


func _draw() -> void:
	painter.call(self)
