extends PanelContainer
## The Datapad screen (specs/noyau/datapad.md): the portable terminal the character always carries.
## A bezel around a dark screen, a status bar (network, throughput), a row of page tabs and the
## page body, in the colours of the other terminals. Display only: the model (scripts/datapad.gd)
## holds the data; the order and labels of the pages come from the model's settings. It asks,
## through signals, for the one command of the Contracts page.

const Datapad := preload("res://scripts/datapad.gd")
const Amounts := preload("res://scripts/amounts.gd")

const BACK := Color("#120d07")
const BEZEL := Color("#2b2319")
const EDGE := Color("#0a0704")
const AMBER := Color("#ffb000")
const INK := Color("#ffd98a")
const DIM := Color("#8a6a35")
const GOOD := Color("#a8e070")
const BAD := Color("#ff6a4d")
const SIZE := Vector2(560, 420)

signal close_requested(contract: int)

var model: Datapad
var texts
var page := ""
## Rows of the Logbook page, as the `logbook` view gives them (empty when never read).
var logbook_lines: Array = []
var seconds := 0.0
var where := {}
var _tabs: HBoxContainer
var _body: VBoxContainer
var _status: Label


func setup(new_model: Datapad, new_texts) -> void:
	model = new_model
	texts = new_texts
	custom_minimum_size = SIZE
	add_theme_stylebox_override("panel", _box(BEZEL, 16, 10, EDGE, 4))
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 6)
	add_child(column)
	_status = _label(texts.text("client.datapad.title"), AMBER)
	column.add_child(_status)
	var screen := PanelContainer.new()
	screen.size_flags_vertical = Control.SIZE_EXPAND_FILL
	screen.add_theme_stylebox_override("panel", _box(BACK, 8, 8, DIM, 1))
	column.add_child(screen)
	var inside := VBoxContainer.new()
	screen.add_child(inside)
	_tabs = HBoxContainer.new()
	inside.add_child(_tabs)
	for id: String in model.pages():
		var tab := Button.new()
		tab.name = "tab_" + id
		tab.text = texts.text("client.datapad.page." + id)
		tab.flat = true
		tab.focus_mode = Control.FOCUS_NONE
		tab.pressed.connect(show_page.bind(id))
		_tabs.add_child(tab)
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	inside.add_child(scroll)
	_body = VBoxContainer.new()
	_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_body.add_theme_constant_override("separation", 8)
	scroll.add_child(_body)
	column.add_child(_label(texts.text("client.datapad.hint"), DIM))
	show_page(model.pages()[0])


## Keeps the status bar current: the network reached and the throughput, 0 without a network
## (datapad.md, R12 to R14).
func _process(_delta: float) -> void:
	if _status == null:
		return
	var reached: Array = Datapad.networks(where)
	var network: String = texts.text("client.datapad.channel.none_short") if reached.is_empty() \
			else " + ".join(reached.map(func(id: String) -> String:
					return texts.text("client.datapad.channel." + id)))
	_status.text = "%s   ·   %s   ·   %s" % [texts.text("client.datapad.title"), network,
			texts.text("client.datapad.channel.throughput",
					{"value": model.throughput(reached, seconds)})]


func show_page(id: String) -> void:
	page = id
	refresh()


## Redraws the page from the model.
func refresh() -> void:
	for tab: Button in _tabs.get_children():
		var current: bool = tab.name == "tab_" + page
		tab.add_theme_color_override("font_color", AMBER if current else DIM)
		tab.add_theme_color_override("font_hover_color", INK)
		tab.add_theme_color_override("font_pressed_color", AMBER)
	for child in _body.get_children():
		child.queue_free()
		_body.remove_child(child)
	match page:
		"contracts":
			_contracts(model.active_rows(), "client.datapad.contracts.empty")
		"history":
			_contracts(model.history_rows(), "client.datapad.history.empty")
		"messages":
			_line(texts.text("client.datapad.messages.empty"), DIM)
		"logbook":
			_logbook()
		"credits":
			_credits()
		"channel":
			_channel()


func _box(color: Color, radius: int, margin: int, edge: Color, width: int) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = color
	box.set_corner_radius_all(radius)
	box.set_content_margin_all(margin)
	box.border_color = edge
	box.set_border_width_all(width)
	return box


func _label(text: String, color: Color) -> Label:
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_color_override("font_color", color)
	return label


func _line(text: String, color := INK) -> Label:
	var label := _label(text, color)
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_body.add_child(label)
	return label


## Why the contracts are not shown yet: never read, or the last read was refused.
func _unread() -> String:
	if not model.refusal.is_empty():
		return texts.text("client.datapad.contracts.refused", {"reason": model.refusal})
	return "" if model.loaded else texts.text("client.datapad.contracts.reading")


func _contracts(rows: Array, empty_key: String) -> void:
	if rows.is_empty():
		_line(_unread() if not _unread().is_empty() else texts.text(empty_key), DIM)
		return
	if not model.refusal.is_empty():
		_line(_unread(), BAD)
	for row: Dictionary in rows:
		_card(row)


## One contract: what is carried, where, the due tick, the payment, the state.
func _card(row: Dictionary) -> void:
	var card := VBoxContainer.new()
	card.name = "contract_%d" % row.contract
	_body.add_child(card)
	var ended: bool = row.state in ["closed", "expired"]
	var state_color := GOOD if row.state == "closed" else (BAD if row.state == "expired" else AMBER)
	card.add_child(_label(texts.text("client.datapad.contracts.title", {
			"contract": row.contract, "good": texts.text(str(row.good)),
			"destination": row.destination}), AMBER))
	card.add_child(_label(texts.text("client.datapad.contracts.cargo", {
			"received": row.received, "quantity": row.quantity,
			"unit": texts.text(str(row.unit))}), INK))
	var details := [Amounts.credit(int(row.payment), model.payment_decimals)]
	if int(row.due_at) > 0:
		details.append(texts.text("client.datapad.contracts.due", {"tick": row.due_at}))
	card.add_child(_label("%s — %s" % [texts.text("client.datapad.state." + str(row.state)),
			"  ·  ".join(details)], state_color if ended or row.state == "closing" else DIM))
	if row.closable:
		var button := Button.new()
		button.name = "close"
		button.text = texts.text("client.datapad.close_partial")
		button.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
		button.pressed.connect(func() -> void: close_requested.emit(int(row.contract)))
		card.add_child(button)


## One line of the Contracts page, as plain text (tests and notices).
func describe(row: Dictionary) -> String:
	var parts := [texts.text("client.datapad.contracts.line", {
			"good": texts.text(str(row.good)), "destination": row.destination,
			"received": row.received, "quantity": row.quantity,
			"unit": texts.text(str(row.unit))}),
			texts.text("client.datapad.state." + str(row.state))]
	if int(row.due_at) > 0:
		parts.append(texts.text("client.datapad.contracts.due", {"tick": row.due_at}))
	parts.append(Amounts.credit(int(row.payment), model.payment_decimals))
	return " — ".join(parts)


func _logbook() -> void:
	if logbook_lines.is_empty():
		_line(texts.text("client.datapad.logbook.empty"), DIM)
	for text: String in logbook_lines:
		_line(text)


## The Credits page: what the contracts carry as payment, one line per contract with its state
## (due, paid, lost). No balance is shown: no view gives it, so it stays absent, not zero
## (datapad.md, R4 and R11); no total either, the client computes none.
func _credits() -> void:
	_line(texts.text("client.datapad.credits.balance_unread"), DIM)
	var rows := model.rows()
	if rows.is_empty():
		_line(_unread() if not _unread().is_empty() else texts.text("client.datapad.credits.empty"), DIM)
	for row: Dictionary in rows:
		var color := GOOD if row.state == "closed" else (BAD if row.state == "expired" else INK)
		_line(texts.text("client.datapad.credits.line", {
				"contract": row.contract, "good": texts.text(str(row.good)),
				"amount": Amounts.credit(int(row.payment), model.payment_decimals),
				"state": texts.text("client.datapad.credits." + _payment_state(row))}), color)


func _payment_state(row: Dictionary) -> String:
	match str(row.state):
		"closed":
			return "paid"
		"expired":
			return "lost"
	return "due"


func _channel() -> void:
	var reached := Datapad.networks(where)
	if reached.is_empty():
		_line(texts.text("client.datapad.channel.none"), DIM)
	for id: String in reached:
		_line(texts.text("client.datapad.channel." + id))
	_line(texts.text("client.datapad.channel.throughput",
			{"value": model.throughput(reached, seconds)}))
