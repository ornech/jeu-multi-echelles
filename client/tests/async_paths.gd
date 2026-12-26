extends SceneTree

const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const Passers := preload("res://deck/port_passers.gd")

class SlowSearch extends "res://deck/path_search.gd":
	var _began := false

	func _run(held: RefCounted) -> void:
		_mutex.lock()
		_began = true
		_mutex.unlock()
		OS.delay_msec(250)
		super._run(held)

	func began() -> bool:
		_mutex.lock()
		var value := _began
		_mutex.unlock()
		return value

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		printerr("FAIL: ", label)


func _run() -> void:
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	var plan := DeckPlan.new({"pieces": [{"piece": "port_0_room", "kind": "station_room",
		"rect": [0, 0, 12, 12], "furnished": true}]}, settings)
	var grid := WalkGrid.new(plan, 0.2)
	var layout := {"modules": [{"id": 0, "rect": [0, 0, 12000, 12000]}]}
	var passers := Passers.new()
	passers.pause_seconds = 0.0
	passers.configure(plan, grid, layout)
	passers._search.cancel()
	var search := SlowSearch.new(plan, 0.2)
	passers._search = search
	root.add_child(passers)
	passers.sync([{"slot": 0, "room": "port_0_room", "alive": true}], {})
	var start := Time.get_ticks_usec()
	passers.advance(0.0)
	var request_us := Time.get_ticks_usec() - start
	check(request_us < 100_000, "250 ms path job does not block the frame")
	var limit := Time.get_ticks_msec() + 3000
	while not search.began() and Time.get_ticks_msec() < limit:
		await process_frame
	check(search.began(), "worker started")
	passers.sync([{"slot": 0, "room": "port_0_room", "alive": false,
		"corpse_visible": true, "x_mm": 1000, "y_mm": 1000}], {})
	var body_position := passers.avatar_of(0).position
	while not search.idle() and Time.get_ticks_msec() < limit:
		await process_frame
	check(search.idle(), "worker completes")
	passers.advance(1.0)
	check(passers.avatar_of(0).position == body_position, "late route cannot move a dead passer")
	passers.free()
	passers = Passers.new()
	passers.pause_seconds = 0.0
	passers.configure(plan, grid, layout)
	passers._search.cancel()
	search = SlowSearch.new(plan, 0.2)
	passers._search = search
	root.add_child(passers)
	passers.sync([{"slot": 0, "room": "port_0_room", "alive": true}], {})
	passers.advance(0.0)
	limit = Time.get_ticks_msec() + 3000
	while not search.began() and Time.get_ticks_msec() < limit:
		await process_frame
	start = Time.get_ticks_usec()
	passers.free()
	var close_us := Time.get_ticks_usec() - start
	check(close_us < 100_000, "scene closes without waiting for the worker")
	while not search.idle() and Time.get_ticks_msec() < limit:
		await process_frame
	await process_frame
	search = SlowSearch.new(plan, 0.2)
	search.submit(0, 0, Vector2(1, 1), [Vector2(9, 9)])
	search.cancel()
	var let_go: WeakRef = weakref(search)
	search = null
	check(let_go.get_ref() != null, "a search let go lives as long as its worker")
	limit = Time.get_ticks_msec() + 3000
	while let_go.get_ref() != null and Time.get_ticks_msec() < limit:
		await process_frame
	check(let_go.get_ref() == null, "and no longer")
	print("async paths: failures=%d request=%.2f ms close=%.2f ms" % [
		failures, request_us / 1000.0, close_us / 1000.0])
	quit(1 if failures else 0)
