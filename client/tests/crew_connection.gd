extends SceneTree
## Invoked by the Rust end-to-end test against its live server.

const Main := preload("res://scripts/main.gd")


func _initialize() -> void:
	_run()


func _run() -> void:
	var main := Main.new()
	main.arguments = OS.get_cmdline_user_args()
	root.add_child(main)
	await process_frame
	if main.list.item_count != 3:
		printerr("A connection must show the normal view list, not a profile selector")
		quit(1)
		return
	main.list.item_selected.emit(2)
	if main.host.panel == null:
		printerr("The current player's vessel did not open")
		quit(1)
		return
	var view: Dictionary = main.host.panel.get("_sheet")
	if view.get("view") != "vessel" or not view.get("crew") is Array:
		printerr("The current player's vessel or crew is missing")
		quit(1)
		return
	main.feed.key = OS.get_environment("SILLAGE_UNKNOWN_DEVICE")
	main.list.item_selected.emit(2)
	if main.host.refusal != "auth.unknown_device" \
			or main.host.panel != null:
		printerr("A refused connection did not clear the previous vessel")
		quit(1)
		return
	print("Godot received one player's vessel and crew.")
	quit(0)
