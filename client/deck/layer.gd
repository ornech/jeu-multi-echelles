@tool
extends Node2D
## A drawing layer of the aboard view, as in `tools/deck`: the owner gives the function that paints it.

var painter: Callable


func _draw() -> void:
	painter.call(self)
