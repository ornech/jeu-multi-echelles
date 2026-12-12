extends PanelContainer
## The Datapad screen (specs/noyau/datapad.md): a row of page tabs and the page body. Display
## only: the model (scripts/datapad.gd) holds the data; the order and labels of the pages come
## from the model's settings. It asks, through signals, for the one command of the Contracts page.

const Datapad := preload("res://scripts/datapad.gd")
const Amounts := preload("res://scripts/amounts.gd")

signal close_requested(contract: int)

var model: Datapad
var texts
var page := ""
## Rows of the Logbook page, as the `logbook` view gives them (empty when never read).
var logbook_lines: Array = []
var payment_decimals := 0
var seconds := 0.0
var where := {}
var _tabs: HBoxContainer
var _body: VBoxContainer


func setup(new_model: Datapad, new_texts) -> void:
	model = new_model
	texts = new_texts
	custom_minimum_size = Vector2(640, 360)
	var column := VBoxContainer.new()
	add_child(column)
	_tabs = HBoxContainer.new()
	column.add_child(_tabs)
	_body = VBoxContainer.new()
	_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.add_child(_body)
	for id: String in model.pages():
		var tab := Button.new()
		tab.name = "tab_" + id
		tab.text = texts.text("client.datapad.page." + id)
		tab.pressed.connect(show_page.bind(id))
		_tabs.add_child(tab)
	show_page(model.pages()[0])


func show_page(id: String) -> void:
	page = id
	refresh()


## Redraws the page from the model.
func refresh() -> void:
	for child in _body.get_children():
		child.queue_free()
		_body.remove_child(child)
	match page:
		"contracts":
			_contracts()
		"messages":
			_line(texts.text("client.datapad.messages.empty"))
		"logbook":
			_logbook()
		"finances":
			_line(texts.text("client.datapad.finances.empty"))
		"channel":
			_channel()


func _line(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_body.add_child(label)
	return label


func _contracts() -> void:
	var rows := model.rows()
	if rows.is_empty():
		_line(texts.text("client.datapad.contracts.empty"))
	for row: Dictionary in rows:
		var line := HBoxContainer.new()
		line.name = "contract_%d" % row.contract
		_body.add_child(line)
		var label := Label.new()
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		label.text = describe(row)
		line.add_child(label)
		if row.closable:
			var button := Button.new()
			button.name = "close"
			button.text = texts.text("client.datapad.close_partial")
			button.pressed.connect(func() -> void: close_requested.emit(int(row.contract)))
			line.add_child(button)


## One line of the Contracts page: good, destination, quantities, due tick, state, payment.
func describe(row: Dictionary) -> String:
	var parts := [texts.text("client.datapad.contracts.line", {
		"good": texts.text(str(row.good)), "destination": row.destination,
		"received": row.received, "quantity": row.quantity,
		"unit": texts.text(str(row.unit))}),
		texts.text("client.datapad.state." + str(row.state))]
	if int(row.due_at) > 0:
		parts.append(texts.text("client.datapad.contracts.due", {"tick": row.due_at}))
	parts.append(Amounts.credit(int(row.payment), payment_decimals))
	return " — ".join(parts)


func _logbook() -> void:
	if logbook_lines.is_empty():
		_line(texts.text("client.datapad.logbook.empty"))
	for text: String in logbook_lines:
		_line(text)


func _channel() -> void:
	var reached := Datapad.networks(where)
	if reached.is_empty():
		_line(texts.text("client.datapad.channel.none"))
	for id: String in reached:
		_line(texts.text("client.datapad.channel." + id))
	_line(texts.text("client.datapad.channel.throughput",
			{"value": model.throughput(reached, seconds)}))
