extends RefCounted
## DATA (specs/noyau/mfd-pilote.md, 3.5), after the prototype (tools/deck/mfd/data_page.gd): who
## the vessel is, what it carries, and its equipment, from the `pilot` message.

const HOLD := Rect2(8, 270, 584, 190)


static func paint(screen: Control) -> void:
	var vessel: Dictionary = screen.vessel()
	if vessel.is_empty():
		screen.text(8, 38, screen.t("no_vessel"), screen.AMBER)
		return
	var containers: Array = vessel.containers
	var largest := 0.0
	for each: Dictionary in containers:
		largest = maxf(largest, float(each.capacity_kg))
	screen.column(8, 90, screen.t("data.identity"), screen.GREEN, [
		[screen.t("data.name"), vessel.name],
		[screen.t("data.class"), screen.texts.text(vessel["class"])],
	])
	screen.column(310, 90, screen.t("data.masses"), screen.YELLOW, [
		[screen.t("prop.vessel"), _mass(screen, float(vessel.dry_mass_kg))],
		[screen.t("data.tank"), screen.t("data.at_most",
				{"v": _mass(screen, float(vessel.tank_capacity_kg))})],
		[screen.t("data.per_container"), screen.t("data.at_most", {"v": _mass(screen, largest)})],
	])
	var colour: Color = screen.GREEN
	screen.text(8, HOLD.position.y - 8, screen.t("data.cargo"), colour)
	screen.draw_rect(HOLD, colour, false, 1.5)
	var width := (HOLD.size.x - 8.0) / maxi(containers.size(), 1)
	for at in containers.size():
		var box := Rect2(HOLD.position.x + 8 + at * width, HOLD.position.y + 10, width - 8,
				HOLD.size.y - 20)
		var each: Dictionary = containers[at]
		var full := int(each.quantity_kg) > 0
		if full:
			screen.draw_rect(box, Color(colour, 0.2))
		screen.draw_rect(box, colour if full else Color(colour, 0.5), false, 1.0)
		var lines: Array = [screen.t("data.empty")]
		if full:
			lines = [_mass(screen, float(each.quantity_kg)), str(each.get("recipient", ""))]
		for row in lines.size():
			_centred(screen, box, 54 + row * 26, lines[row], colour)
	_equipment(screen, vessel)


## A count, then, with the key, each model and how many.
static func _equipment(screen: Control, vessel: Dictionary) -> void:
	var total := 0
	for module: Dictionary in vessel.modules:
		total += int(module.count)
	screen.text(8, 486, screen.t("data.equipment", {"count": total}), screen.YELLOW)
	if not screen.all_equipment:
		return
	var listed: Array = vessel.modules
	for at in listed.size():
		var module: Dictionary = listed[at]
		screen.text(8 + (at / 5) * 196, 508 + (at % 5) * 19, screen.t("data.module",
				{"module": screen.texts.text(module.designation), "count": module.count}),
				screen.GREEN, screen.SMALL_SIZE)


## Masses of the message are in kilograms.
static func _mass(screen: Control, kilograms: float) -> String:
	if screen.masses_in_kg:
		return screen.t("unit.kg_value", {"v": roundi(kilograms)})
	return screen.t("unit.t_value", {"v": "%.1f" % (kilograms / 1000.0)})


static func _centred(screen: Control, box: Rect2, y: float, content: String,
		colour: Color) -> void:
	screen.say(box.position + Vector2(0, y), content,
			HORIZONTAL_ALIGNMENT_CENTER, box.size.x, screen.SMALL_SIZE, colour)
