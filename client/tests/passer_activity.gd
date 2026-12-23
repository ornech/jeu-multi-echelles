extends SceneTree

const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Passers := preload("res://deck/port_passers.gd")

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _run() -> void:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var plan := DeckPlan.new({"pieces": [
		{"piece": "port_0_room", "kind": "station_room", "rect": [0, 0, 12, 12], "furnished": true,
			"props": [{"kind": "crate", "centre": [6, 6], "size": [2, 2], "solid": true}]},
		{"piece": "port_1_room", "kind": "station_corridor", "rect": [12, 4, 28, 4], "furnished": true},
		{"piece": "port_2_room", "kind": "station_room", "rect": [40, 0, 12, 12], "furnished": true},
		{"piece": "port_3_room", "kind": "station_room", "rect": [0, 14, 12, 12], "furnished": true},
		{"piece": "port_4_room", "kind": "station_room", "rect": [52, 4, 4, 4], "furnished": true}],
		"portals": [
			{"piece": "port_0_room", "at": Vector2(6, 6), "target": Vector2(2, 20), "target_piece": "port_3_room"},
			{"piece": "port_3_room", "at": Vector2(2, 20), "target": Vector2(6, 6), "target_piece": "port_0_room"}],
		"doors": [
			{"between": ["port_0_room", "port_1_room"], "rect": [11.8, 5, 0.4, 2]},
			{"between": ["port_1_room", "port_2_room"], "rect": [39.8, 5, 0.4, 2]},
			{"between": ["port_2_room", "port_4_room"], "rect": [51.8, 5, 0.4, 2]}]}, settings)
	var layout := {"modules": [
		{"id": 0, "module": "hall"}, {"id": 1, "module": "galerie"},
		{"id": 2, "module": "bar", "role": "service"}, {"id": 3, "module": "commissariat", "role": "authority"},
		{"id": 4, "module": "sas", "terminal": true}]}
	var grid := WalkGrid.new(plan, 0.2)
	var passers := Passers.new()
	passers.configure(plan, grid, layout)
	root.add_child(passers)
	plan.pieces.append({"piece": "port_3_cell_1"})
	check(not passers._interest_rooms().has("port_3_cell_1"), "prison cells are not public destinations")
	plan.pieces.pop_back()
	var leisure := 0
	var constraint := 0
	for journey in 10000:
		var destination := passers._next_interest_room(Vector2(2, 2), 17, journey, "port_0_room")
		if destination == "port_2_room":
			leisure += 1
		elif destination == "port_3_room":
			constraint += 1
		else:
			check(false, "destination belongs to the available services")
	check(leisure > 7200 and leisure < 7800, "leisure receives its three-to-one attraction weight")
	check(constraint > 2200 and constraint < 2800, "constraint still receives visits")
	print("weighted destinations: leisure=%d constraint=%d" % [leisure, constraint])
	var entries: Array = []
	var distances: Array[float] = []
	var still: Array[float] = []
	var longest_still: Array[float] = []
	var visits: Array[Dictionary] = []
	for slot in 6:
		entries.append({"slot": slot, "room": "port_%d_room" % (0 if slot < 3 else 2), "alive": true})
		distances.append(0.0)
		still.append(0.0)
		longest_still.append(0.0)
		visits.append({})
	passers.sync(entries, {})
	check(passers._people.size() == 6, "all passers appear")
	var activity_frames := 0
	var corridor_stops := 0
	for frame in 10800:
		var before: Array[Vector2] = []
		for slot in 6:
			before.append(passers.avatar_of(slot).position / 96.0)
		passers.advance(1.0 / 30.0)
		var deadline := Time.get_ticks_msec() + 5000
		while passers.paths_pending() and Time.get_ticks_msec() < deadline:
			await process_frame
		if passers.paths_pending():
			check(false, "navigation finishes within five seconds")
			break
		for slot in 6:
			var position := passers.avatar_of(slot).position / 96.0
			var moved := position.distance_to(before[slot])
			distances[slot] += moved
			still[slot] = still[slot] + 1.0 / 30.0 if moved < 0.001 else 0.0
			longest_still[slot] = maxf(longest_still[slot], still[slot])
			var room := passers.room_of_avatar(passers.avatar_of(slot))
			check(grid.is_free(position), "passer stays on walkable floor")
			var under: String = str(plan.piece_at(position).get("piece", room))
			check(room == under, "the room of a passer is the one it stands in")
			var destination: String = str(passers._people[slot].get("attraction_room", ""))
			check(destination.is_empty() or destination in passers._interest_rooms(), "destination is always a service")
			if room != "port_1_room":
				activity_frames += 1
				visits[slot][room] = true
			elif moved < 0.001 and still[slot] > 0.5:
				corridor_stops += 1
		if frame % 30 == 0:
			passers.sync(entries, {})
		if frame == 1800:
			var state := passers.snapshot()
			passers.free()
			passers = Passers.new()
			passers.configure(plan, grid, layout)
			passers.restore(state)
			root.add_child(passers)
			passers.sync(entries, {})
	for slot in 6:
		print("passer %d: distance=%.1fm longest stop=%.1fs activities=%s" % [
			slot, distances[slot], longest_still[slot], visits[slot].keys()])
		check(distances[slot] > 90.0, "each passer keeps circulating for three minutes")
		check(longest_still[slot] < 5.0, "no passer remains stuck")
		check(visits[slot].has("port_0_room") and visits[slot].has("port_2_room"), "each passer visits both activities")
		check(visits[slot].has("port_3_room"), "each passer uses the lift to visit the upstairs service")
		check(not visits[slot].has("port_4_room"), "no passer wanders into the dock airlock")
	var activity_share := float(activity_frames) / (10800 * 6)
	print("activity occupancy=%.1f%% corridor stops=%d" % [activity_share * 100.0, corridor_stops])
	check(not passers._interest_rooms().has("port_4_room"), "dock airlock is never a destination")
	check(corridor_stops == 0, "corridors are crossed without prolonged stops")
	passers.free()
	await process_frame
	print("passer activity: %d failures" % failures)
	quit(1 if failures else 0)
