extends "res://scripts/view_panel.gd"
## Panel of the view `position`: the place of the player's character.


func conforms(view: Dictionary) -> bool:
	return is_view(view, "position", ["place", "name"]) \
			and is_count(view.place) and is_name(view.name)


func display(view: Dictionary, texts: Texts) -> void:
	add_line(texts.text("view.position", {"name": view.name}))
