extends Node
## FollowFeed: runs the agent in following mode and hands each message the server sends at each
## tick to the main thread: radar images (specs/noyau/radar-mfd.md, section 3.2), `aboard`
## messages (specs/noyau/bord-du-vaisseau.md, section 3.3), and the `sky` and `pilot` messages
## (specs/noyau/vue-pilote.md, sections 3.2 and 3.3). A reading thread takes the lines one by
## one: a line is never cut. A line of another type, or unreadable, is skipped and counted.

signal image(message: Dictionary)
signal aboard(message: Dictionary)
signal sky(message: Dictionary)
signal pilot(message: Dictionary)
signal systems(message: Dictionary)
signal port_layout(message: Dictionary)
## What the game of another player at hand tells: `from`, `kind`, `payload`.
signal heard(message: Dictionary)
signal ended

## Lines skipped: unreadable, or of another type.
var skipped := 0
var _pid := -1
var _thread: Thread
var _stopping := false
var _generation := 0
var _stdio: FileAccess


## Starts `agent` with `arguments`; false if it cannot be launched.
func start(agent: String, arguments: PackedStringArray) -> bool:
	stop()
	if not FileAccess.file_exists(agent):
		return false
	var process := OS.execute_with_pipe(agent, arguments)
	if process.is_empty():
		return false
	_pid = process["pid"]
	_stopping = false
	_generation += 1
	_trace("follow %s" % String(" ").join(arguments))
	_thread = Thread.new()
	_stdio = process["stdio"]
	_thread.start(_read.bind(_stdio, _generation))
	return true


## Tells the games of the players at hand something; lost when the agent does not run.
func tell(kind: String, payload: Dictionary) -> void:
	if _thread == null or _stopping:
		return
	_stdio.store_line(JSON.stringify({"kind": kind, "payload": payload}))
	_stdio.flush()


func running() -> bool:
	return _thread != null


## Stops the agent and waits for the reading thread.
func stop() -> void:
	_generation += 1
	if _thread == null:
		return
	_stopping = true
	if OS.is_process_running(_pid):
		OS.kill(_pid)
	_thread.wait_to_finish()
	_thread = null
	_pid = -1


func _exit_tree() -> void:
	stop()


func _read(stdio: FileAccess, generation: int) -> void:
	while true:
		var line := stdio.get_line()
		if not line.is_empty():
			_take.call_deferred(line, generation)
		if stdio.get_error() != OK:
			break
	_finish.call_deferred(generation)


func _take(line: String, generation: int) -> void:
	if generation != _generation or _stopping:
		return
	_trace(line)
	var json := JSON.new()
	var kind: Variant = json.data.get("type") if json.parse(line) == OK \
			and json.data is Dictionary else null
	if kind == "radar":
		image.emit(json.data)
	elif kind == "aboard":
		aboard.emit(json.data)
	elif kind == "sky":
		sky.emit(json.data)
	elif kind == "pilot":
		pilot.emit(json.data)
	elif kind == "systems":
		systems.emit(json.data)
	elif kind == "port_layout":
		port_layout.emit(json.data)
	elif kind == "signal":
		heard.emit(json.data)
	else:
		skipped += 1
		printerr("follow feed: line skipped")


func _finish(generation: int) -> void:
	if generation != _generation or _stopping:
		return
	_thread.wait_to_finish()
	_thread = null
	_pid = -1
	ended.emit()


## Prints a line of the following agent, when `POLO_TRACE=1`: the console shows the stream the
## game reads, which Godot would otherwise keep for itself.
func _trace(text: String) -> void:
	if OS.get_environment("POLO_TRACE") == "1":
		print("[polo.trace] follow " + text)
