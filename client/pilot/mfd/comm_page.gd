extends RefCounted
## COMM: the transponder, what it changes for the vessel, and the notices against the character.

const Amounts := preload("res://scripts/amounts.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")


## What the vessel knows of its transponder and of the port that keeps it away.
static func state(screen: Control) -> Dictionary:
	return screen.aboard.interception if screen.aboard != null else {}


static func mute(screen: Control) -> bool:
	return state(screen).get("mute", false)


static func paint(screen: Control) -> void:
	var off := mute(screen)
	screen.text(8, 62, screen.t("comm.title"), screen.GREEN)
	screen.column(8, 96, screen.t("comm.transponder"), screen.GREEN, [
		[screen.t("comm.state"), screen.t("comm.off" if off else "comm.on")],
	])
	var y := _lines(screen, 148, screen.t("comm.effect_off" if off else "comm.effect_on"), screen.GREY)
	if state(screen).get("kept_out", false):
		y = _lines(screen, y + 8, screen.t("comm.kept_out_mute" if off else "comm.kept_out_navy"),
				screen.AMBER)
	y += 24
	screen.text(8, y, screen.t("comm.messages"), screen.GREEN)
	y += 28
	var notices: Array = screen.aboard.wanted if screen.aboard != null else []
	if notices.is_empty():
		screen.text(18, y, screen.t("comm.no_message"), screen.GREY)
	for entry: Dictionary in notices:
		screen.text(18, y, screen.t("comm.wanted", {"authority": str(entry.authority)}), screen.RED)
		y = _lines(screen, y + 22, screen.t(
				"comm.wanted_navy" if entry.get("navy", false) else "comm.wanted_bail",
				{"amount": Amounts.credit(int(entry.bail), int(entry.decimals))}), screen.AMBER) + 12
	PlanPage.paint_answer(screen)


## Writes the lines of `content` from `y` down: where the next one goes.
static func _lines(screen: Control, y: float, content: String, colour: Color) -> float:
	for line in content.split("\n"):
		screen.text(18, y, line, colour)
		y += 20.0
	return y
