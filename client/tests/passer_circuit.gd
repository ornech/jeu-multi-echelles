extends SceneTree

const PortPlan := preload("res://deck/port_plan.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Passers := preload("res://deck/port_passers.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var layout := {"information_terminals": [], "modules": [
		{"id": 0, "module": "noeud", "function": "bar", "role": "service", "rect": [0, 0, 4000, 4000], "joints": [
			{"peer": 1, "side": 1, "at": [4000, 2000]}]},
		{"id": 1, "module": "noeud", "rect": [4000, 0, 4000, 4000], "joints": [
			{"peer": 0, "side": 3, "at": [4000, 2000]},
			{"peer": 2, "side": 1, "at": [8000, 2000]}]},
		{"id": 2, "module": "noeud", "function": "cantine", "role": "service", "rect": [8000, 0, 4000, 4000], "joints": [
			{"peer": 1, "side": 3, "at": [8000, 2000]}]},
	]}
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var plan := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
	var grid := WalkGrid.new(plan, 0.1)
	var passers := Passers.new()
	passers.configure(plan, grid, layout)
	root.add_child(passers)
	var entries := [{"slot": 0, "room": "port_0_room", "alive": true}]
	passers.sync(entries, {})
	var visited := {}
	var transitions := 0
	var previous := "port_0_room"
	var valid := true
	for frame in 3600:
		passers.advance(1.0 / 30.0)
		var wait_until := Time.get_ticks_msec() + 5000
		while passers.paths_pending() and Time.get_ticks_msec() < wait_until:
			await process_frame
		if passers.paths_pending():
			valid = false
			break
		var actor = passers.avatar_of(0)
		valid = valid and grid.is_free(actor.position / 96.0)
		var room := passers.room_of_avatar(actor)
		visited[room] = true
		if room != previous:
			transitions += 1
			previous = room
		if frame % 30 == 0:
			passers.sync(entries, {})
		if frame == 600:
			var state := passers.snapshot()
			passers.free()
			passers = Passers.new()
			passers.configure(plan, grid, layout)
			passers.restore(state)
			root.add_child(passers)
			passers.sync(entries, {})
	valid = valid and visited.size() == 3 and transitions >= 6
	print("passer circuit: rooms=%s transitions=%d valid=%s" % [visited.keys(), transitions, valid])
	passers.free()
	quit(0 if valid else 1)
