extends RefCounted
## CARGO: a read-only display of the hold (specs/noyau/mfd-cargo.md): the slots, then the label of
## the container in the one chosen.
## It reads the same vessel view as the aboard view (`screen.aboard`), so it shows what the
## character believes.

## The list shows this many slots at once and scrolls with the choice.
const Figures := preload("res://pilot/figures.gd")
const LISTED := 9


static func subs(screen: Control) -> Array:
	return [] if screen.aboard == null else ["slots", "label"]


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


## What the card above a container in the hold shows: contract, sender, destination and contents,
## from a text source and the market lines of an aboard view.
static func lines_of(texts: Object, market: Array, item: Dictionary) -> PackedStringArray:
	var lines := PackedStringArray()
	if item.has("contract"):
		lines.append(texts.text("client.mfd.cargo.contract", {"id": item.contract}))
	if item.has("sender"):
		lines.append(texts.text("client.mfd.cargo.sender", {"name": item.sender}))
	if item.has("destination"):
		lines.append(texts.text("client.mfd.cargo.destination", {"name": item.destination}))
	lines.append(texts.text("client.mfd.cargo.goods", {"good": _designation(texts, market, item),
			"mass": Figures.mass(texts, float(item.get("quantity_kg", 0)))}))
	return lines


## The designation of the good of a container, from the market lines of the aboard view; the
## number of the good when no line names it.
static func _designation(texts: Object, market: Array, item: Dictionary) -> String:
	for line: Dictionary in market:
		if int(line.get("good", -1)) == int(item.get("good", 0)):
			return texts.text(str(line.get("good_designation", "")))
	return "#%d" % int(item.get("good", 0))


## The container in the slot `number`, or empty.
static func held_in(aboard: Object, number: int) -> Dictionary:
	for item: Dictionary in aboard.cargo:
		if int(item.get("slot", 0)) == number:
			return item
	return {}


## The slot chosen, a number among those shown; 0 without any.
static func chosen(screen: Control) -> int:
	var listed := slots(screen.aboard)
	return 0 if listed.is_empty() else int(listed[clampi(screen.slot_at, 0, listed.size() - 1)])


static func paint(screen: Control) -> void:
	var aboard: Object = screen.aboard
	if aboard == null:
		screen.title(screen.t("cargo.no_data"))
		return
	if screen.sub() == "label":
		_label(screen, aboard)
		return
	screen.title(screen.t("cargo.ramp_open" if aboard.ramp == 2 else "cargo.ramp_closed"),
			screen.AMBER if aboard.ramp == 2 else screen.GREY)
	var listed := slots(aboard)
	var at := chosen(screen) - 1
	var first := clampi(at - LISTED / 2, 0, maxi(listed.size() - LISTED, 0))
	var y: float = screen.TOP
	for index in range(first, mini(first + LISTED, listed.size())):
		var held := held_in(aboard, listed[index])
		var locked := bool(held.get("locked", false))
		y = screen.choice(y, "%d  %s" % [listed[index], screen.t("cargo.free") if held.is_empty()
				else _designation(screen.texts, aboard.market, held)],
				"" if held.is_empty() else screen.t("cargo.locked" if locked else "cargo.unlocked"),
				index == at, screen.GREEN if held.is_empty() or locked else screen.AMBER)
	screen.row(screen.SIDE - 52, screen.t("cargo.on_drop_zone"), "%d" % aboard.drop_zone.size())
	screen.row(screen.SIDE - 14, screen.t("cargo.tasks"), "%d" % aboard.handling.size())


## The label of the container in the slot chosen. A field the character does not know is left out.
static func _label(screen: Control, aboard: Object) -> void:
	var number := chosen(screen)
	var held := held_in(aboard, number)
	screen.title(screen.t("cargo.slot", {"n": number}))
	if held.is_empty():
		screen.text(12, screen.TOP, screen.t("cargo.free"), screen.LABEL)
		return
	var y: float = screen.row(screen.TOP, screen.t("cargo.label.good"),
			_designation(screen.texts, aboard.market, held))
	y = screen.row(y, screen.t("cargo.label.quantity"), Figures.mass(screen.texts,
			float(held.get("quantity_kg", 0))))
	for field: Array in [["destination", "destination"], ["sender", "sender"],
			["contract", "contract"], ["due_tick", "due"], ["id", "id"]]:
		if held.has(field[0]):
			y = screen.row(y, screen.t("cargo.label." + field[1]), str(held[field[0]])
					if field[0] != "due_tick" else Figures.due(screen.texts, float(held.due_tick)))
	var locked := bool(held.get("locked", false))
	screen.row(y, screen.t("cargo.label.lashing"), screen.t("cargo.locked" if locked
			else "cargo.unlocked"), screen.GREEN if locked else screen.AMBER)
