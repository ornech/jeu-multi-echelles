extends Control

func _ready() -> void:
	$StartButton.pressed.connect(_enter_ship)

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		_enter_ship()

func _enter_ship() -> void:
	get_tree().change_scene_to_file("res://main.tscn")
