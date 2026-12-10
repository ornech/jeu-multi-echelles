extends RefCounted
## COMM: communications and transponder status.


static func paint(screen: Control) -> void:
	screen.text(8, 62, screen.t("comm.title"), screen.GREEN)
	screen.column(8, 96, screen.t("comm.transponder"), screen.GREEN, [
		[screen.t("comm.state"), screen.t("comm.unavailable")],
		[screen.t("comm.code"), screen.t("comm.unavailable")],
	])
	screen.text(8, 214, screen.t("comm.modes"), screen.GREEN)
	screen.text(18, 244, screen.t("comm.modes_list"), screen.GREY_DIM)
	screen.text(8, 326, screen.t("comm.messages"), screen.GREEN)
	screen.text(18, 356, screen.t("comm.waiting_server"), screen.AMBER)
