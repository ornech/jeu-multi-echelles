extends RefCounted
## COMM: the transponder, what it changes for the vessel, and the notices against the character.

const Amounts := preload("res://scripts/amounts.gd")
const PlanPage := preload("res://pilot/mfd/plan_page.gd")


## What the vessel knows of its transponder and of the port that keeps it away.
static func state(screen: Control) -> Dictionary:
	return screen.aboard.interception if screen.aboard != null else {}


static func mute(screen: Control) -> bool:
	return state(screen).get("mute", false)


static func subs(_screen: Control) -> Array:
	return ["transponder", "messages"]


static func paint(screen: Control) -> void:
	if screen.sub() == "messages":
		_messages(screen)
	else:
		_transponder(screen)
	PlanPage.paint_answer(screen)


static func _transponder(screen: Control) -> void:
	var off := mute(screen)
	screen.title(screen.t("comm.transponder"))
	screen.text(12, 150, screen.t("comm.off" if off else "comm.on"),
			screen.AMBER if off else screen.GREEN, screen.BIG)
	var y: float = screen.row(216, screen.t("comm.identity"),
			screen.t("comm.hidden" if off else "comm.broadcast"))
	y = screen.row(y, screen.t("comm.position"), screen.t("comm.hidden" if off else "comm.broadcast"))
	y = screen.row(y, screen.t("comm.docks"), screen.t("comm.docks_refused" if off
			else "comm.docks_open"), screen.AMBER if off else screen.GREEN)
	if state(screen).get("kept_out", false):
		screen.row(y + 16, screen.t("comm.kept_out"), screen.t("comm.kept_out_mute" if off
				else "comm.kept_out_navy"), screen.RED)


## The notices against the character: who wants it, for how much, where the bail is paid.
static func _messages(screen: Control) -> void:
	var notices: Array = screen.aboard.wanted if screen.aboard != null else []
	screen.title(screen.t("comm.messages", {"n": notices.size()}))
	if notices.is_empty():
		screen.text(12, screen.TOP, screen.t("comm.no_message"), screen.LABEL)
	var y: float = screen.TOP
	for entry: Dictionary in notices:
		y = screen.row(y, screen.t("comm.wanted"), str(entry.authority), screen.RED)
		y = screen.row(y, screen.t("comm.bail"), Amounts.credit(int(entry.bail),
				int(entry.decimals)), screen.AMBER)
		y = screen.row(y, screen.t("comm.paid_to"), screen.t("comm.paid_navy"
				if entry.get("navy", false) else "comm.paid_police"), screen.AMBER) + 16.0
