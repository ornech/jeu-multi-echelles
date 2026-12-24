extends PanelContainer
## TalkLine: the line where the player writes what the character says to the players at hand.

signal said(words: String)
signal closed

## A signal carries a short payload: a longer sentence would be refused by the server.
const LONGEST := 160

var texts
var _line := LineEdit.new()


func _ready() -> void:
	custom_minimum_size.x = 520
	_line.max_length = LONGEST
	_line.placeholder_text = texts.text("client.talk.hint")
	_line.text_submitted.connect(_submit)
	add_child(_line)
	hide()


func open() -> void:
	_line.clear()
	show()
	_line.grab_focus()


func close() -> void:
	if not visible:
		return
	hide()
	_line.release_focus()
	closed.emit()


func _submit(words: String) -> void:
	if not words.strip_edges().is_empty():
		said.emit(words.strip_edges())
	close()
