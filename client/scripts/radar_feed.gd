extends Node
## RadarFeed: runs the agent in following mode and hands each radar image to the main thread
## (specs/noyau/radar-mfd.md, section 3.2). A reading thread takes the lines one by one: a line is
## never cut. A line that is no radar image is skipped and counted.

signal image(message: Dictionary)
signal ended

## Lines skipped: unreadable, or of another type.
var skipped := 0
var _pid := -1
var _thread: Thread
var _stopping := false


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
	_thread = Thread.new()
	_thread.start(_read.bind(process["stdio"]))
	return true


func running() -> bool:
	return _thread != null


## Stops the agent and waits for the reading thread.
func stop() -> void:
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


func _read(stdio: FileAccess) -> void:
	while true:
		var line := stdio.get_line()
		if not line.is_empty():
			_take.call_deferred(line)
		if stdio.get_error() != OK:
			break
	_finish.call_deferred()


func _take(line: String) -> void:
	var json := JSON.new()
	if json.parse(line) == OK and json.data is Dictionary and json.data.get("type") == "radar":
		image.emit(json.data)
	else:
		skipped += 1
		printerr("radar feed: line skipped")


func _finish() -> void:
	if _stopping:
		return
	_thread.wait_to_finish()
	_thread = null
	_pid = -1
	ended.emit()
