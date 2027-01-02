extends Node
## Non-blocking JSONL bridge to the Rust calibrator process.

signal response_received(response: Dictionary)
signal process_error(message: String)

@export var binary_path := "res://../target/debug/navigation_calibrator"
var _pipe: Dictionary
var _stdio: FileAccess
var _reader_thread: Thread
var _reading := false
var _mutex := Mutex.new()
var _responses: Array[Dictionary] = []
var _next_id := 1
var _pending: Dictionary = {}


func start(data_path: String) -> void:
	if _stdio != null:
		return
	var executable := ProjectSettings.globalize_path(binary_path)
	_pipe = OS.execute_with_pipe(executable, ["--interactive", "--data", data_path], false)
	_stdio = _pipe.get("stdio") as FileAccess
	if _stdio == null:
		process_error.emit("Impossible de démarrer navigation_calibrator")
		return
	_reader_thread = Thread.new()
	_reading = true
	_reader_thread.start(_read_loop)


func request(payload: Dictionary) -> int:
	if _stdio == null:
		process_error.emit("Calibrateur Rust indisponible")
		return -1
	var request_id := _next_id
	_next_id += 1
	payload["id"] = request_id
	_pending[request_id] = true
	_stdio.store_line(JSON.stringify(payload))
	_stdio.flush()
	return request_id


func _process(_delta: float) -> void:
	if _stdio == null:
		return
	_mutex.lock()
	var responses := _responses
	_responses = []
	_mutex.unlock()
	for response: Dictionary in responses:
		var response_id := int(response.get("id", -1))
		_pending.erase(response_id)
		response_received.emit(response)


func _read_loop() -> void:
	var pending := PackedByteArray()
	while _reading and _stdio != null:
		var chunk := _stdio.get_buffer(4096)
		if chunk.is_empty() and _stdio.eof_reached():
			break
		if chunk.is_empty():
			OS.delay_msec(10)
			continue
		var previous_size := pending.size()
		pending.append_array(chunk)
		# Search only newly received bytes while assembling a large JSONL response.
		var newline := pending.find(10, previous_size)
		while newline >= 0:
			var line := pending.slice(0, newline).get_string_from_utf8()
			pending = pending.slice(newline + 1)
			var parsed: Variant = JSON.parse_string(line)
			if parsed is Dictionary:
				_mutex.lock()
				_responses.append(parsed)
				_mutex.unlock()
			newline = pending.find(10)


func stop() -> void:
	if _stdio == null:
		return
	request({"op": "shutdown"})
	_reading = false
	if _reader_thread != null:
		_reader_thread.wait_to_finish()
		_reader_thread = null
	_stdio.close()
	_stdio = null
