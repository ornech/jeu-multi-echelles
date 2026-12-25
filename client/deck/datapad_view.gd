extends PanelContainer
## The Datapad screen (specs/noyau/datapad.md): the portable terminal the character always carries.
## A bezel around a dark screen, a status bar (network, throughput), a column of page keys on each side
## and the page body, in the colours of the other terminals. Display only: the model (scripts/datapad.gd)
## holds the data; the order and labels of the pages come from the model's settings. It asks,
## through signals, for the one command of the Contracts page.

const Figures := preload("res://pilot/figures.gd")
const Datapad := preload("res://scripts/datapad.gd")
const Amounts := preload("res://scripts/amounts.gd")
const QuestTexts := preload("res://scripts/quest_texts.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")

const BACK := Color("#120d07")
const BEZEL := Color("#2b2319")
const EDGE := Color("#0a0704")
const AMBER := Color("#ffb000")
const INK := Color("#ffd98a")
const DIM := Color("#8a6a35")
const GOOD := Color("#a8e070")
const BAD := Color("#ff6a4d")
const RIM := Color("#4a3c28")
const DIM_EDGE := Color("#5a4524")
const CARD := Color("#1d1509")
const SIZE := Vector2(780, 420)

signal close_requested(contract: int)

var model: Datapad
var texts
var page := ""
var seconds := 0.0
var where := {}
var _keys: Array[Button] = []
var _page_labels: Array[Label] = []
var _body: VBoxContainer
var _status: Label
var _title: Label


func setup(new_model: Datapad, new_texts) -> void:
	model = new_model
	texts = new_texts
	custom_minimum_size = SIZE
	# Centred whatever the size the content settles on.
	grow_horizontal = Control.GROW_DIRECTION_BOTH
	grow_vertical = Control.GROW_DIRECTION_BOTH
	var bezel := _box(BEZEL, 22, 20, RIM, 2)
	bezel.shadow_color = Color(0, 0, 0, 0.6)
	bezel.shadow_size = 28
	add_theme_stylebox_override("panel", bezel)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 12)
	add_child(column)
	# The status bar: a dark strip with the network and the throughput.
	var strip := PanelContainer.new()
	strip.add_theme_stylebox_override("panel", _box(EDGE, 8, 8, DIM_EDGE, 1, 14))
	column.add_child(strip)
	_status = _label(texts.text("client.datapad.title"), AMBER)
	_status.autowrap_mode = TextServer.AUTOWRAP_OFF
	_status.add_theme_font_size_override("font_size", 13)
	strip.add_child(_status)
	# The page keys stand on both sides of the screen, as on the other terminals; the key of the
	# page shown is lit.
	var middle := HBoxContainer.new()
	middle.size_flags_vertical = Control.SIZE_EXPAND_FILL
	middle.add_theme_constant_override("separation", 12)
	column.add_child(middle)
	var ids: Array = model.pages()
	var left := _key_column(middle)
	var screen := PanelContainer.new()
	screen.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	screen.add_theme_stylebox_override("panel", _box(BACK, 10, 18, DIM_EDGE, 2, 16))
	middle.add_child(screen)
	var right := _key_column(middle)
	# On the screen, the name of each page stands level with its key, on the key's side.
	var across := HBoxContainer.new()
	across.add_theme_constant_override("separation", 18)
	screen.add_child(across)
	var left_names := _key_column(across)
	var inside := VBoxContainer.new()
	inside.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	inside.add_theme_constant_override("separation", 8)
	across.add_child(inside)
	var right_names := _key_column(across)
	for index in ids.size():
		var on_left: bool = index < (ids.size() + 1) / 2
		# The key carries only an arrow towards the screen; the page it shows is named on the screen.
		var key := PanelButton.make(left if on_left else right, ">" if on_left else "<",
				show_page.bind(ids[index]))
		key.name = "tab_" + ids[index]
		key.custom_minimum_size = Vector2(40, 40)
		key.add_theme_font_size_override("font_size", 18)
		_keys.append(key)
		var name_label := _label(texts.text("client.datapad.page." + ids[index]), DIM)
		name_label.name = "name_" + ids[index]
		name_label.autowrap_mode = TextServer.AUTOWRAP_OFF
		name_label.add_theme_font_size_override("font_size", 13)
		name_label.custom_minimum_size = Vector2(84, 40)
		name_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		name_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT if on_left \
				else HORIZONTAL_ALIGNMENT_RIGHT
		(left_names if on_left else right_names).add_child(name_label)
		_page_labels.append(name_label)
	# The title of the page shown, underlined, then the page.
	_title = _label("", AMBER)
	_title.autowrap_mode = TextServer.AUTOWRAP_OFF
	_title.add_theme_font_size_override("font_size", 18)
	inside.add_child(_title)
	var rule := HSeparator.new()
	var line := StyleBoxLine.new()
	line.color = DIM_EDGE
	line.thickness = 1
	rule.add_theme_stylebox_override("separator", line)
	inside.add_child(rule)
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	inside.add_child(scroll)
	_body = VBoxContainer.new()
	_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_body.add_theme_constant_override("separation", 10)
	scroll.add_child(_body)
	var hint := _label(texts.text("client.datapad.hint"), DIM)
	hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	hint.add_theme_font_size_override("font_size", 11)
	column.add_child(hint)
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
	for key: Button in _keys:
		PanelButton.style(key, key.name == "tab_" + page)
	_title.text = texts.text("client.datapad.page." + page)
	for name_label: Label in _page_labels:
		name_label.add_theme_color_override("font_color",
				AMBER if name_label.name == "name_" + page else DIM)
	for child in _body.get_children():
		child.queue_free()
		_body.remove_child(child)
	match page:
		"contracts":
			_contracts(model.active_rows(), "client.datapad.contracts.empty")
		"quests":
			_quests()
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


func _key_column(parent: Node) -> VBoxContainer:
	var column := VBoxContainer.new()
	column.alignment = BoxContainer.ALIGNMENT_CENTER
	column.add_theme_constant_override("separation", 12)
	parent.add_child(column)
	return column


func _box(color: Color, radius: int, margin: int, edge: Color, width: int, side := -1) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = color
	box.set_corner_radius_all(radius)
	box.set_content_margin_all(margin)
	if side >= 0:
		box.content_margin_left = side
		box.content_margin_right = side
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


## The engagements taken: what for, whom to see, where, by when, and what comes in return.
func _quests() -> void:
	if model.quests.is_empty():
		_line(texts.text("client.datapad.quests.empty"), DIM)
		return
	for quest: Dictionary in model.quests:
		var row := QuestTexts.params(texts, quest)
		row.due = int(quest.get("due", 0))
		var key := "client.datapad.quests.row_here" if bool(quest.get("here", false)) \
				else "client.datapad.quests.row"
		_line(texts.text(key, row), INK)
		if quest.has("reward") or quest.has("reward_credits"):
			_line(texts.text("client.datapad.quests.reward", row), DIM)


## One contract: what is carried, where, the due tick, the payment, the state.
func _card(row: Dictionary) -> void:
	var ended: bool = row.state in ["closed", "expired"]
	var state_color := GOOD if row.state == "closed" else (BAD if row.state == "expired" else AMBER)
	var frame := PanelContainer.new()
	frame.name = "contract_%d" % row.contract
	var box := _box(CARD, 6, 12, state_color, 0, 16)
	box.border_width_left = 4
	frame.add_theme_stylebox_override("panel", box)
	_body.add_child(frame)
	var card := VBoxContainer.new()
	card.add_theme_constant_override("separation", 4)
	frame.add_child(card)
	card.add_child(_label(texts.text("client.datapad.contracts.title", {
			"contract": row.contract, "good": texts.text(str(row.good)),
			"destination": row.destination}), AMBER))
	if not str(row.origin).is_empty():
		card.add_child(_label(texts.text("client.datapad.contracts.route", {
			"origin": row.origin, "destination": row.destination}), INK))
	card.add_child(_label(texts.text("client.datapad.contracts.cargo", {
			"received": row.received, "quantity": row.quantity,
			"unit": texts.text(str(row.unit))}), INK))
	var details := [Amounts.credit(int(row.payment), model.payment_decimals)]
	if int(row.due_at) > 0:
		details.append(texts.text("client.datapad.contracts.due", {"due": Figures.due(texts, float(row.due_at))}))
	card.add_child(_label("%s — %s" % [texts.text("client.datapad.state." + str(row.state)),
			"  ·  ".join(details)], state_color if ended or row.state == "closing" else DIM))
	if row.closable:
		var button := Button.new()
		button.name = "close"
		button.text = texts.text("client.datapad.close_partial")
		button.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
		button.focus_mode = Control.FOCUS_NONE
		button.custom_minimum_size = Vector2(0, 32)
		button.add_theme_font_size_override("font_size", 13)
		PanelButton.style(button)
		for state: String in ["normal", "hover", "pressed", "disabled"]:
			(button.get_theme_stylebox(state) as StyleBoxFlat).set_content_margin_all(8)
		button.pressed.connect(func() -> void: close_requested.emit(int(row.contract)))
		card.add_child(button)


## One line of the Contracts page, as plain text (tests and notices).
func describe(row: Dictionary) -> String:
	var parts := [texts.text("client.datapad.contracts.line", {
			"good": texts.text(str(row.good)), "origin": row.origin,
			"destination": row.destination, "received": row.received, "quantity": row.quantity,
			"unit": texts.text(str(row.unit))}),
			texts.text("client.datapad.state." + str(row.state))]
	if int(row.due_at) > 0:
		parts.append(texts.text("client.datapad.contracts.due", {"due": Figures.due(texts, float(row.due_at))}))
	parts.append(Amounts.credit(int(row.payment), model.payment_decimals))
	return " — ".join(parts)


func _logbook() -> void:
	if not model.logbook_refusal.is_empty():
		# No Logbook held by the character is a state of the world, not a forbidden reading.
		var held_none := model.logbook_refusal == "logbook.reader_not_rights_holder"
		_line(texts.text(model.logbook_refusal), DIM if held_none else BAD)
	elif model.logbook_lines.is_empty():
		_line(texts.text("client.datapad.logbook.empty"), DIM)
	for text: String in model.logbook_lines:
		_line(text)


## The Credits page: the own balance as the `balance` view gives it (and what can be spent, when
## it differs), then what the contracts carry as payment, one line per contract with its state
## (due, paid, lost). A balance never read stays absent, not zero (datapad.md, R4 and R11); a
## refused reading says why and keeps the last figures; no total, the client computes none.
func _credits() -> void:
	for entry: Dictionary in model.wanted:
		_line(texts.text("client.datapad.credits.wanted", {"authority": str(entry.authority),
				"amount": Amounts.credit(int(entry.bail), int(entry.decimals))}), BAD)
	if model.balance_read:
		var scale := model.balance_decimals
		_line(texts.text("client.datapad.credits.balance",
				{"amount": Amounts.credit(model.balance, scale)}))
		if model.available != model.balance:
			_line(texts.text("client.datapad.credits.available",
					{"amount": Amounts.credit(model.available, scale)}))
		if model.fines > 0:
			_line(texts.text("client.datapad.credits.fines",
					{"amount": Amounts.credit(model.fines, scale)}), BAD)
	else:
		_line(texts.text("client.datapad.credits.balance_unread"), DIM)
	if not model.balance_refusal.is_empty():
		_line(texts.text(model.balance_refusal), BAD)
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
