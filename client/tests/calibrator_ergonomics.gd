extends SceneTree

func _initialize() -> void:
	_run.call_deferred()

func _run() -> void:
	var view := preload("res://calibrator/calibrator.tscn").instantiate()
	root.add_child(view)
	await process_frame
	for i in 200:
		if not view.recalculate_button.disabled:
			break
		await create_timer(0.05).timeout
	view._recalculate()
	for i in 400:
		if not view.busy:
			break
		await create_timer(0.05).timeout
	if view.state.sample_count() == 0:
		quit(1)
		return
	view.state.current_sample = view.state.sample_count() / 2
	view._update_timeline()
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path("res://../artifacts/j5.4-ergonomics"))
	for resolution in [Vector2i(1280,720), Vector2i(1920,1080), Vector2i(2560,1440)]:
		root.size = resolution
		for mode in ["exterior", "cockpit", "global", "comparison"]:
			view._select_view(mode)
			for instruments in [true, false]:
				view.instruments_panel.visible = instruments
				for frame in 4:
					await process_frame
				await RenderingServer.frame_post_draw
				root.get_texture().get_image().save_png("res://../artifacts/j5.4-ergonomics/%dx%d-%s-%s.png" % [resolution.x, resolution.y, mode, "pilotage" if instruments else "sans"])
	print("24 ergonomic screenshots exported")
	quit(0)
