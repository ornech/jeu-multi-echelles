extends RefCounted
## Throwaway trial: who the vessel is, what it carries, and its equipment.

const SENSOR := "cargo"
const TYPES := {"light_freighter": "Cargo léger"}
const GOODS := {"good.textile": "Textile", "good.sugar": "Sucre", "good.metal": "Métaux"}
const HOLD := Rect2(8, 270, 584, 190)
const DOUBT_AREA := HOLD


static func paint(screen: Control) -> void:
	var vessel: Dictionary = screen.vessel
	var mass := 0
	for each in vessel.caracteristiques:
		if each.propriete == "mass":
			mass = int(each.valeur)
	screen.column(8, 90, "--IDENTITÉ--", screen.GREEN, [
		["Nom", vessel.nom],
		["Immatric.", vessel.immatriculation],
		["Type", TYPES.get(vessel.type, vessel.type)],
		["Pavillon", vessel.pavillon],
		["Propriét.", "aucun" if vessel.proprietaire == null else vessel.proprietaire],
	], [], true)
	screen.column(310, 90, "--MASSES--", screen.YELLOW, [
		["Vaisseau", "%.0f t" % (mass / 1000.0)],
		["Réservoir", "%.0f t max" % (vessel.capacite_reservoir / 1000.0)],
		["Par caisson", "%.0f t max" % (vessel.capacite_caisson / 1000.0)],
	], [], true)

	var shown := _containers(screen, screen.shown_ms())
	var live := _containers(screen, int(screen.time_ms))
	var colour: Color = screen.tone(screen.GREEN)
	screen.text(8, HOLD.position.y - 8, "--CARGAISON--", colour)
	screen.draw_rect(HOLD, colour, false, 1.5)
	var width := (HOLD.size.x - 8.0) / maxi(shown.size(), 1)
	for at in shown.size():
		var box := Rect2(HOLD.position.x + 8 + at * width, HOLD.position.y + 10, width - 8,
				HOLD.size.y - 20)
		var content: Array = shown[at]
		if not content.is_empty():
			screen.draw_rect(box, Color(colour, 0.2))
		screen.draw_rect(box, Color(colour, 0.5) if content.is_empty() else colour, false, 1.0)
		var lines: Array = ["vide"] if content.is_empty() else content
		for row in lines.size():
			_centred(screen, box, 54 + row * 26, lines[row], colour)
		if screen.revealing() and at < live.size() and live[at] != content:
			var real: Array = ["vide"] if live[at].is_empty() else live[at]
			for row in real.size():
				_centred(screen, box, 130 + row * 14, real[row], screen.RED)
	_equipment(screen, vessel)


## Contents of each container at a time: [good, mass, recipient], empty without
## any.
static func _containers(screen: Control, time_ms: int) -> Array:
	var containers: Array = []
	for point in screen.vessel.points:
		if point.t_ms > time_ms:
			break
		containers = point.caissons
	var names := {}
	for good in screen.data.goods:
		names[int(good.id)] = GOODS.get(good.designation, good.designation)
	return containers.map(func(each: Dictionary) -> Array:
		if each.bien == null or each.quantite == 0:
			return []
		return [names.get(int(each.bien), "?"), "%.1f t" % (each.quantite / 1000.0),
				"" if each.destinataire == null
				else screen.data.stations[int(each.destinataire)]])


## A count, and one line for each module that is not operational.
static func _equipment(screen: Control, vessel: Dictionary) -> void:
	var count := 0
	var failed: Array = []
	for system in vessel.systemes:
		for module in system.modules:
			count += 1
			if module.etat != "operational":
				failed.append("%s : %s" % [module.modele, module.etat])
	screen.text(8, 496, "--ÉQUIPEMENTS--", screen.YELLOW)
	screen.text(8, 520, "%d sur %d en état" % [count - failed.size(), count], screen.YELLOW)
	for at in failed.size():
		screen.text(8, 542 + at * 18, failed[at], screen.RED)


static func _centred(screen: Control, box: Rect2, y: float, content: String,
		colour: Color) -> void:
	screen.draw_string(screen.font, box.position + Vector2(0, y), content,
			HORIZONTAL_ALIGNMENT_CENTER, box.size.x, screen.SMALL_SIZE, colour)
