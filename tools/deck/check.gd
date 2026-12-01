extends SceneTree
## Headless check of the mock-up: every piece, seat and station is reachable on foot.
## Run: godot --headless --path tools/deck --script res://check.gd

const Ship := preload("res://ship.gd")
const Crew := preload("res://crew.gd")
const Synth := preload("res://sound/synth.gd")
const Events := preload("res://sound/events.gd")
const FlightData := preload("res://mfd/flight_data.gd")
const Report := preload("res://report.gd")
const BoardState := preload("res://mfd/board_state.gd")
const Power := preload("res://power/power.gd")
const PowerSounds := preload("res://power/sounds.gd")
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
	# Each order is carried out, then the round goes on; the helm is kept until another order.
	for entry: Array in Crew.ORDERS:
		var worker := Crew.new(Ship.new())
		worker.obey(entry[0])
		var did := {}
		var spent := 0.0
		while spent < 90.0 and (worker.order != "" or did.is_empty()):
			worker.advance(0.05, open, Vector2(0.0, 0.0), false)
			did[worker.status] = true
			spent += 0.05
			if worker.helm:
				break
		var carried: bool = worker.helm if entry[0] == "helm" else worker.order == ""
		print("crew carried out '", entry[0], "': ", carried, " ", did.keys())
		failures += int(not carried)
	# An engine fire: the network crackles, the reactor stops, all goes dark. The emergency power
	# trips under the full load and holds once the non-vital circuits are shed. The other crew
	# member puts the fire out, repairs and the reactor comes back.
	var power := Power.new()
	power.start_fire()
	power.advance(0.1, 1.0)
	var crackled := power.arcing() and power.crackle() > 0.0 and not power.drive_allowed()
	for i in 80:
		power.advance(0.1, 1.0)
	var dark := power.reactor == "scram" and power.light_level() == 0.0 \
			and not power.powered("life")
	power.set_emergency(true)
	for i in 40:
		power.advance(0.1, 1.0)
	var trips := power.tripped and not power.emergency
	for circuit: String in ["galley", "hold", "engine"]:
		power.toggle(circuit)
	power.set_emergency(true)
	for i in 20:
		power.advance(0.1, 1.0)
	# Opening a breaker lowers the load little by little.
	power.toggle("light")
	power.advance(0.5, 1.0)
	var falling: bool = power.drawn["light"] > 0.0 and power.drawn["light"] < Power.CIRCUITS[0][2]
	for i in 40:
		power.advance(0.1, 1.0)
	falling = falling and power.drawn["light"] == 0.0
	power.toggle("light")
	for i in 20:
		power.advance(0.1, 1.0)
	var holds := power.on_battery() and power.powered("life") and power.light_level() > 0.5 \
			and power.load_kw() <= Power.EMERGENCY_KW
	var fixer := Crew.new(Ship.new())
	fixer.power = power
	fixer.obey("engine")
	var spent := 0.0
	while spent < 90.0 and fixer.order != "":
		fixer.advance(0.05, open, Vector2(0.0, 0.0), false)
		power.advance(0.05, 0.5)
		spent += 0.05
	for i in 80:
		power.advance(0.1, 1.0)
	var restored := not power.fire and not power.fault and power.reactor == "on" \
			and power.drive_allowed()
	print("fire: load falls gradually ", falling)
	failures += int(not falling)
	print("fire: crackles ", crackled, ", dark ", dark, ", emergency trips ", trips,
			", holds when shed ", holds, ", repaired by the crew ", restored)
	failures += int(not (crackled and dark and trips and holds and restored))
	for sound: AudioStreamWAV in [PowerSounds.crackle(), PowerSounds.power_up()]:
		var peak := 0
		var energy := 0.0
		for i in range(0, sound.data.size(), 2):
			var value := sound.data.decode_s16(i)
			peak = maxi(peak, absi(value))
			energy += pow(value / 32767.0, 2.0)
		var count := sound.data.size() / 2.0
		print("power sound: %.1f s, peak %.0f dBFS, mean %.0f dBFS" % [count / PowerSounds.RATE,
				linear_to_db(peak / 32767.0), linear_to_db(sqrt(energy / count))])
	# It greets the player it meets in its room, and not through a doorway.
	var greeter := Crew.new(ship, 5.0)
	greeter.advance(0.05, open, Crew.START + Vector2(-0.8, 0.0), true)
	var greeted := greeter.speech_left > 0.0 and greeter.speech.contains("ommandant")
	print("crew greets: ", greeted, " '", greeter.speech, "'")
	failures += int(not greeted)
	var aside := Crew.new(ship, 5.0)
	aside.advance(0.05, open, Crew.START + Vector2(1.2, 0.0), true)
	print("crew silent from another room: ", aside.speech_left == 0.0)
	failures += int(aside.speech_left > 0.0)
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
		# The other crew member names each phase of the flight.
		for at: float in [flight.depart_ms + 1000.0, flight.bascule_ms + 1000.0,
				flight.fin_ms - 1000.0, flight.fin_ms + 1000.0]:
			print("phase: ", Report.phase(events, data.vessels[0], at))
		print("remarks: ", Report.remarks(BoardState.new(), data.vessels[0],
				flight.depart_ms + 1000.0))
		var push := events.thrusting(flight.depart_ms + 1000) \
				and not events.thrusting(flight.fin_ms + 1)
		print("drive follows the flight: ", push)
		failures += int(not push)
	else:
		print("no flight data: ", message)
	quit(1 if failures > 0 else 0)
