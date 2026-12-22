@tool
extends "res://lieux/module.gd"
## A single place with a furniture partition separating waiting and treatment.
func geometry() -> Dictionary:
	var source: Dictionary = super.geometry()
	var rect: Array = source.pieces[0].rect
	var width := float(rect[2])
	var height := float(rect[3])
	var divider := 2.0 if width < 7 else 3.0
	var waiting: Array = []
	var care: Array = []
	for column in 2:
		for row in 4:
			var y := (0.7 + row * 0.8) if row < 2 else (height - 1.5 + (row - 2) * 0.8)
			waiting.append({"kind":"clinic_wait","centre":Vector2(0.7 if column == 0 else divider - 0.55, y),"size":Vector2(0.48,0.44),"solid":false})
	var step := (width - divider) / 2.0
	for index in 4:
		var at := Vector2(divider + step * (float(index % 2) + 0.5), 1.35 if index < 2 else height - 1.35)
		care.append({"kind":"clinic_bed","centre":at,"size":Vector2(0.68,1.55),"solid":true})
		care.append({"kind":"clinic_scope","centre":at + Vector2(0, -0.91 if index < 2 else 0.91),"size":Vector2(0.55,0.22),"solid":true})
	waiting.append({"kind":"clinic_plant","centre":Vector2(divider * 0.5, 0.34),"size":Vector2(0.38,0.38),"solid":false})
	waiting.append({"kind":"clinic_plant","centre":Vector2(divider * 0.5, height - 0.34),"size":Vector2(0.38,0.38),"solid":false})
	var passage_y := height * 0.65
	var gap := 1.4
	for span: Vector2 in [Vector2(0.25, passage_y - gap * 0.5), Vector2(passage_y + gap * 0.5, height - 0.25)]:
		waiting.append({"kind":"clinic_partition","centre":Vector2(divider, (span.x + span.y) * 0.5),"size":Vector2(0.16, span.y - span.x),"solid":true})
	waiting.append({"kind":"clinic_boundary","centre":Vector2(divider, passage_y),"size":Vector2(0.16,gap),"solid":false})
	waiting.append_array(care)
	return {"pieces":[{"id":"room","kind":"station_room","rect":[0,0,width,height],"props":waiting,"furnished":true,"look":{"floor":"clinic_floor","light":"#ffffff"}}],"doors":[]}
