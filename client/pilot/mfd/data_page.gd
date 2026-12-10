extends RefCounted
## DATA LINK: authorization link status. World data is not a ship technical sheet.

static func paint(screen: Control) -> void:
	screen.text(8, 62, screen.t("data.link_title"), screen.GREEN)
	screen.column(8, 96, screen.t("data.link_target"), screen.GREEN, [
		[screen.t("data.link_detection"), screen.t("data.link_no_targets")],
		[screen.t("data.link_selected"), screen.t("data.link_none")],
	])
	screen.text(8, 190, screen.t("data.link_state_title"), screen.GREEN)
	screen.text(18, 220, screen.t("data.link_state_unavailable"), screen.AMBER)
	screen.text(8, 274, screen.t("data.link_challenge"), screen.GREEN)
	screen.text(18, 304, screen.t("data.link_waiting_server"), screen.GREY_DIM)
	screen.text(8, 382, screen.t("data.link_scratchpad"), screen.YELLOW)
	screen.text(18, 412, screen.t("data.link_keyboard"), screen.GREY_DIM)
