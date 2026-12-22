extends SceneTree
## Reload each interior from the class sheet and print the plans written by the scenes.

const Interior := preload("res://deck/interior.gd")


func _initialize() -> void:
	var repository_root: String = OS.get_cmdline_user_args()[0]
	var sheets := repository_root.path_join("data/catalogue/vaisseaux")
	var written := {}
	for file: String in DirAccess.get_files_at(sheets):
		if not file.ends_with(".json"):
			continue
		var vessel_class := file.trim_suffix(".json")
		var scene_path := "res://interieurs/%s.tscn" % vessel_class
		var scene: PackedScene = load(scene_path) if ResourceLoader.exists(scene_path) else null
		var interior: Interior = scene.instantiate() if scene != null else Interior.new()
		interior.vessel_class = vessel_class
		interior.reload()
		written[vessel_class] = interior.plan_sheet()
		interior.free()
	print(JSON.stringify(written))
	quit()
