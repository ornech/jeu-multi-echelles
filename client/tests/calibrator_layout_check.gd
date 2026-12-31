extends SceneTree
## Headless layout check for the four J5.4 workspaces.

const SIZES := [Vector2i(1280, 720), Vector2i(1920, 1080), Vector2i(2560, 1440)]
const Calibrator := preload("res://calibrator/calibrator.tscn")


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	for viewport_size: Vector2i in SIZES:
		var viewport := SubViewport.new()
		viewport.size = viewport_size
		root.add_child(viewport)
		var scene: Control = Calibrator.instantiate()
		viewport.add_child(scene)
		await process_frame
		await process_frame
		var screen := Rect2(Vector2.ZERO, Vector2(viewport_size))
		var button: Control = scene.recalculate_button
		var parent := button.get_parent()
		while parent != null and parent != scene:
			if parent is ScrollContainer:
				printerr("Recalculate must remain outside scrolling parameters")
				quit(1)
				return
			parent = parent.get_parent()
		for node in scene.find_children("*", "Control", true, false):
			var control := node as Control
			var scroll_child := false
			var ancestor: Node = control.get_parent()
			while ancestor != null and ancestor != scene:
				if ancestor is ScrollContainer:
					scroll_child = true
					break
				ancestor = ancestor.get_parent()
			if scroll_child:
				continue
			if control.visible and not screen.encloses(control.get_global_rect()):
				printerr("J5.4 off-screen: ", control.name, " rect=", control.get_global_rect(), " screen=", screen, " at ", viewport_size,
					" text=", control.text if control is Label else "")
				quit(1)
				return
		if viewport.gui_get_focus_owner() == null:
			printerr("J5.4 no focused control at ", viewport_size)
			quit(1)
			return
		var parameter_rect: Rect2 = scene.parameters_panel.get_global_rect()
		var graph_rect: Rect2 = scene.charts_panel.get_global_rect()
		var instrument_rect: Rect2 = scene.instruments_panel.get_global_rect()
		if parameter_rect.intersects(graph_rect) or instrument_rect.intersects(graph_rect):
			printerr("J5.4 overlapping panels at ", viewport_size, ": parameters=", parameter_rect,
				" instruments=", instrument_rect, " bottom=", graph_rect)
			quit(1)
			return
		scene.queue_free()
		viewport.queue_free()
	print("J5.4 layout: OK at ", SIZES)
	quit(0)
