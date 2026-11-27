extends "res://scripts/view_panel.gd"
## A panel only the tests register (PN-T04).


func conforms(view: Dictionary) -> bool:
	return is_view(view, "zz_added", ["word"])


func display(view: Dictionary, _texts: Texts) -> void:
	add_line(view.word)
