extends RefCounted
## What an attack leaves behind, put into words: the people hurt, the goods lost, the bounty of the
## State that controls the place, the bail its navy collected.

const Amounts := preload("res://scripts/amounts.gd")


## One line per consequence, a name and its value, under the name of the sound that goes with it.
static func lines(aftermath: Dictionary, texts: RefCounted) -> Dictionary[String, String]:
	var told: Dictionary[String, String] = {}
	var hurt := PackedStringArray()
	if aftermath.get("self_wounded", false):
		hurt.append(texts.text("client.combat.aftermath.you"))
	hurt.append_array(PackedStringArray(aftermath.get("wounded", [])))
	if not hurt.is_empty():
		told["wounded"] = texts.text("client.combat.aftermath.wounded", {"names": ", ".join(hurt)})
	var lost := PackedStringArray()
	for goods: Dictionary in aftermath.get("lost", []):
		lost.append(texts.text("client.combat.aftermath.goods", {
				"good": texts.text(str(goods.good_designation)), "quantity": int(goods.quantity),
				"unit": texts.text(str(goods.unit))}))
	if not lost.is_empty():
		told["lost"] = texts.text("client.combat.aftermath.lost", {"goods": ", ".join(lost)})
	elif str(aftermath.get("outcome", "")) in ["surrendered", "defeated"] \
			and not aftermath.has("bail") and not aftermath.get("customs", false):
		told["notice"] = texts.text("client.combat.aftermath.empty")
	var bounty: Dictionary = aftermath.get("bounty", {})
	if not bounty.is_empty():
		var decimals := int(bounty.decimals)
		var paid := int(bounty.paid)
		var due := int(bounty.due)
		var key := "paid" if paid >= due else "short" if paid > 0 else "unpaid"
		told["bounty" if paid > 0 else "notice"] = texts.text(
				"client.combat.aftermath.bounty_" + key, {"state": str(bounty.state),
				"paid": Amounts.credit(paid, decimals), "due": Amounts.credit(due, decimals)})
	var bail: Dictionary = aftermath.get("bail", {})
	if not bail.is_empty():
		var rest := int(bail.due) - int(bail.paid)
		told["notice"] = texts.text("client.combat.aftermath.bail_" + ("debt" if rest > 0 else "paid"), {
				"state": str(bail.state), "paid": Amounts.credit(int(bail.paid), int(bail.decimals)),
				"rest": Amounts.credit(rest, int(bail.decimals))})
	return told


## What the customs found aboard: nothing, or the containers they seized, the fine, and the ports of
## their State now closed.
static func inspection(found: Dictionary, texts: RefCounted) -> String:
	var said := {"state": str(found.state), "seized": int(found.seized)}
	if int(found.seized) == 0:
		return texts.text("client.pilot.inspection_clear", said)
	var told := PackedStringArray([texts.text("client.pilot.inspection_seized", said)])
	if found.has("fine"):
		var decimals := int(found.fine.decimals)
		var rest := int(found.fine.due) - int(found.fine.paid)
		told.append(texts.text("client.pilot.inspection_fine",
				{"due": Amounts.credit(int(found.fine.due), decimals)}))
		if rest > 0:
			told.append(texts.text("client.pilot.inspection_debt",
					{"rest": Amounts.credit(rest, decimals)}))
	if found.has("closed_until_ms"):
		told.append(texts.text("client.pilot.inspection_closed", said))
	return " · ".join(told)
