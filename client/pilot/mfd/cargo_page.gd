extends RefCounted
## CARGO: a plain read-only display of the hold, one label card per slot (specs/noyau/mfd-cargo.md).
## It reads the same vessel view as the aboard view (`screen.aboard`), so it shows what the
## character believes.

const TOP := 62.0
const CARD := 54.0


## The slot numbers to show: those holding a container, those being worked, then from 1 up to the
## highest of them.
static func slots(aboard: Object) -> Array:
	var highest := 0
	for item: Dictionary in aboard.cargo:
		highest = maxi(highest, int(item.get("slot", 0)))
	for task: Dictionary in aboard.handling:
		highest = maxi(highest, int(task.get("slot", 0)))
	var found := []
	for number in range(1, highest + 1):
		found.append(number)
	return found


## The label lines of a container: contract, sender, destination, goods and quantity, due tick,
## id. A field the character does not know is left out.
static func label_lines(screen: Control, item: Dictionary) -> PackedStringArray:
	return lines_of(screen.texts, screen.aboard.market, item)


## The same label lines from a text source and the market lines of an aboard view (also used to
## label the containers themselves in the aboard view).
## `short` keeps only what the card above a container in the hold shows: contract, sender,
## destination and contents.
static func lines_of(texts: Object, market: Array, item: Dictionary, short := false) -> PackedStringArray:
	var lines := PackedStringArray()
	if item.has("contract"):
		lines.append(texts.text("client.mfd.cargo.contract", {"id": item.contract}))
	if item.has("sender"):
		lines.append(texts.text("client.mfd.cargo.sender", {"name": item.sender}))
	if item.has("destination"):
		lines.append(texts.text("client.mfd.cargo.destination", {"name": item.destination}))
	lines.append(texts.text("client.mfd.cargo.goods", {"good": _designation(texts, market, item),
			"kg": int(item.get("quantity_kg", 0))}))
	if short:
		return lines
	if item.has("due_tick"):
		lines.append(texts.text("client.mfd.cargo.due", {"tick": item.due_tick}))
	lines.append(texts.text("client.mfd.cargo.id", {"id": item.get("id", 0)}))
	return lines


## The designation of the good of a container, from the market lines of the aboard view; the
## number of the good when no line names it.
static func _designation(texts: Object, market: Array, item: Dictionary) -> String:
	for line: Dictionary in market:
		if int(line.get("good", -1)) == int(item.get("good", 0)):
			return texts.text(str(line.get("good_designation", "")))
	return "#%d" % int(item.get("good", 0))


static func paint(screen: Control) -> void:
	var aboard: Object = screen.aboard
	if aboard == null:
		screen.text(8, TOP, screen.t("cargo.no_data"), screen.GREY_DIM)
		return
	screen.text(8, 38, screen.t("cargo.ramp_open" if aboard.ramp == 2 else "cargo.ramp_closed"),
			screen.GREEN if aboard.ramp == 2 else screen.AMBER)
	screen.right(screen.SIDE - 8, 38, screen.t("cargo.on_drop_zone",
			{"count": aboard.drop_zone.size()}), screen.GREY_DIM)
	var y := TOP
	for number: int in slots(aboard):
		var held := {}
		for item: Dictionary in aboard.cargo:
			if int(item.get("slot", 0)) == number:
				held = item
		var state := "cargo.free"
		var colour: Color = screen.GREY_DIM
		if not held.is_empty():
			state = "cargo.locked" if held.get("locked", false) else "cargo.unlocked"
			colour = screen.GREEN if held.get("locked", false) else screen.AMBER
		screen.text(8, y, screen.t("cargo.slot", {"n": number}) + " " + screen.t(state), colour)
		if not held.is_empty():
			var at := y
			for line in label_lines(screen, held):
				at += screen.LINE * 0.8
				screen.text(28, at, line, screen.GREY, screen.SMALL_SIZE)
			y = at + screen.LINE
		else:
			y += screen.LINE * 1.4
	screen.text(8, screen.SIDE - 12, screen.t("cargo.tasks", {"count": aboard.handling.size()}),
			screen.GREY_DIM)
