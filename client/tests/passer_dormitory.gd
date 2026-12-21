extends SceneTree
const PortPlan = preload("res://deck/port_plan.gd")
const DeckPlan = preload("res://deck/deck_plan.gd")
const WalkGrid = preload("res://deck/walk_grid.gd")
const Passers = preload("res://deck/port_passers.gd")
var failures := 0
func _initialize() -> void:
	call_deferred("run")
func run() -> void:
	for module_name: String in ["compact_dortoir", "dortoir"]:
		var layout := {"public_hall": 0, "modules": [{"id": 0, "module": module_name, "function": "dortoir", "role": "service", "rect": [0,0,9000,8000], "joints": []}]}
		var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
		var plan := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
		var grid := WalkGrid.new(plan, 0.1)
		var passers := Passers.new()
		passers.configure(plan, grid, layout)
		root.add_child(passers)
		passers.sync([{"slot":0,"room":"port_0_room","alive":true}], {})
		var slept := false
		var woke := false
		for frame in 1800:
			passers.advance(1.0 / 30.0)
			while passers.paths_pending():
				await process_frame
			var actor = passers.avatar_of(0)
			if actor.pose == "rest":
				slept = true
			elif slept:
				woke = true
		if not slept or not woke:
			failures += 1
			printerr(module_name, " rest cycle incomplete")
		passers.free()
		await process_frame
	print("dormitory failures: ", failures)
	quit(failures)
