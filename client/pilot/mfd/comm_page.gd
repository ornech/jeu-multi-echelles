extends RefCounted
## COMM (specs/noyau/mfd-pilote.md, 3.6): kept empty until its specification, as in the prototype.


static func paint(screen: Control) -> void:
	screen.say(Vector2(0, 300), screen.t("comm.todo"),
			HORIZONTAL_ALIGNMENT_CENTER, screen.SIDE, screen.FONT_SIZE, screen.GREY_DIM)
