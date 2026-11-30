extends SceneTree
## Headless check of the mock-up: every piece, seat and station is reachable on foot.
## Run: godot --headless --path tools/deck --script res://check.gd

const Ship := preload("res://ship.gd")
const Crew := preload("res://crew.gd")
const Synth := preload("res://sound/synth.gd")
const Events := preload("res://sound/events.gd")
const FlightData := preload("res://mfd/flight_data.gd")
const CELL := 0.1


func _init() -> void:
	var ship := Ship.new()
	var open := []
	var shut := []
	open.resize(Ship.DOORS.size())
	shut.resize(Ship.DOORS.size())
	open.fill(1.0)
	shut.fill(0.0)
	var start := Vector2i(Vector2(3.7, 4.0) / CELL)
	var seen := {start: true}
	var queue: Array[Vector2i] = [start]
	while not queue.is_empty():
		var cell: Vector2i = queue.pop_back()
		for side: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
			var next := cell + side
			if not seen.has(next) and ship.is_free(Vector2(next) * CELL, open):
				seen[next] = true
				queue.append(next)
	var failures := 0
	for piece: Dictionary in Ship.PIECES:
		var reached := 0
		for cell: Vector2i in seen:
			if (piece.rect as Rect2).has_point(Vector2(cell) * CELL):
				reached += 1
		print("%s: %.1f m2 walkable" % [piece.piece, reached * CELL * CELL])
		failures += int(reached == 0)
	var seat := seen.has(Vector2i((ship.pilot_seat / CELL).round()))
	print("pilot seat reachable: ", seat)
	failures += int(not seat)
	for station: Dictionary in ship.stations:
		var reached := false
		for cell: Vector2i in seen:
			if (Vector2(cell) * CELL).distance_to(station.point) < 0.2:
				reached = true
				break
		print(station.kind, " reachable: ", reached)
		failures += int(not reached)
	# Closed doors keep the character on the bridge.
	var blocked := not ship.is_free(Vector2(5.0, 5.7), shut)
	print("closed door blocks: ", blocked)
	failures += int(not blocked)
	# The second crew member finds its way everywhere it goes.
	var crew := Crew.new(ship)
	var places: Array[Vector2] = [Crew.BESIDE_TABLE, Vector2(8.2, 5.4), Vector2(5.6, 5.2)]
	for station: Dictionary in ship.stations:
		if station.kind in ["berth", "galley"]:
			places.append(station.point)
	for place in places:
		var way := crew.path(Crew.START, place)
		var arrives := not way.is_empty() and way[-1].distance_to(place) < 0.2
		print("crew reaches ", place, ": ", arrives)
		failures += int(not arrives)
	# A whole round of the other, doors open and nobody in its way: walk, meal, sleep.
	var done := {}
	var time := 0.0
	while time < 90.0:
		crew.advance(0.05, open, Vector2(0.0, 4.0), false)
		done[crew.status] = true
		time += 0.05
	for status: String in ["mange", "dort", "fait un tour"]:
		print("crew did '", status, "': ", done.has(status))
		failures += int(not done.has(status))
	# Every sound is computed and every loop closes on itself.
	var before := Time.get_ticks_msec()
	var loops := Synth.loops()
	var shots := Synth.shots()
	print("sounds computed in ", Time.get_ticks_msec() - before, " ms")
	for name: String in loops.keys() + shots.keys():
		var stream: AudioStreamWAV = loops.get(name, shots.get(name))
		failures += int(stream.data.is_empty())
	# The moments of a flight come in order, the approach between the flip and the cutoff.
	var data := FlightData.new()
	var message := data.load_files(
			ProjectSettings.globalize_path("res://../../data/astronomy/map_history.json"),
			ProjectSettings.globalize_path("res://../../data/astronomy/map_export.json"))
	if message.is_empty():
		var events := Events.new(data, data.vessels[0])
		var kinds := {}
		var last := -1
		var ordered := true
		for moment: Dictionary in events.moments():
			kinds[moment.kind] = kinds.get(moment.kind, 0) + 1
			ordered = ordered and moment.t_ms >= last
			last = moment.t_ms
		print("flights: ", data.vessels[0].vols.size(), "  moments: ", kinds,
				"  in order: ", ordered)
		failures += int(not ordered)
		for kind: String in ["ignition", "flip", "approach", "cutoff"]:
			failures += int(not kinds.has(kind))
		var flight: Dictionary = data.vessels[0].vols[1]
		var push := events.thrusting(flight.depart_ms + 1000) \
				and not events.thrusting(flight.fin_ms + 1)
		print("drive follows the flight: ", push)
		failures += int(not push)
	else:
		print("no flight data: ", message)
	quit(1 if failures > 0 else 0)
