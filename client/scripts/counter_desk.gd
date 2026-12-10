extends Control
## CounterDesk: the commercial counter of a station (specs/noyau/comptoir-et-terminal-commercial.md,
## R17 to R19). The character enters the counter, talks to the clerk (offers, terminal, contracts,
## leave) or works at the terminal: prices read, offers, a basket submitted in one batch. Every
## sentence comes from the client's .po file (A12); the server decides everything.

signal closed
## The clerk is asked for the contracts of the character: their documents and completion.
signal contracts_requested

const Texts := preload("res://scripts/texts.gd")

## The terminal's own identity (R17): its frame, palette and type, not the cockpit's.
const TERMINAL_BACK := Color("1c1712")
const TERMINAL_EDGE := Color("d79a3c")
const TERMINAL_INK := Color("f1e4c8")
const TERMINAL_DIM := Color("a8977a")
const CLERK_BACK := Color("23292e")
const CLERK_EDGE := Color("8aa3b3")

## The agent the requests go through (scripts/feed.gd).
var feed: RefCounted
var texts: Texts
## Gives the identifiers of the vessel's empty containers, one per basket line.
var empty_containers: Callable

var _thread: Thread
var _frame := PanelContainer.new()
var _body := VBoxContainer.new()
var _contracts: Dictionary = {}
var _prices: Dictionary = {}
## Quantities in the basket, by contract.
var _basket: Dictionary = {}
var _series := -1
var _verdicts: Array = []


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	_frame.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	_frame.custom_minimum_size = Vector2(760, 520)
	_frame.position = -_frame.custom_minimum_size * 0.5
	_frame.set_anchors_preset(Control.PRESET_CENTER)
	add_child(_frame)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_body)
	_frame.add_child(scroll)


## Opens the counter: `start` is "dialogue" (the clerk) or "terminal".
func open(start: String) -> void:
	_message(texts.text("client.counter.entering"))
	_run(func() -> Dictionary:
		var view: Dictionary = feed.request("delivery_contracts")
		if view.get("type") != "view":
			return view
		if view.get("counter") == null:
			return {"type": "refusal", "reason": "client.counter.none"}
		var entered: Dictionary = feed.counter_enter(int(view.counter))
		if entered.get("type") == "refusal" or entered.get("outcome") == "rejected":
			return entered
		return feed.request("delivery_contracts"),
		func(answer: Dictionary) -> void:
			if _refused(answer):
				return
			_contracts = answer
			if start == "terminal":
				_open_terminal()
			else:
				_dialogue())


## Leaves the counter, then closes.
func leave() -> void:
	if _thread != null:
		return
	_run(func() -> Dictionary: return feed.counter_leave(),
		func(_answer: Dictionary) -> void: closed.emit())


func _exit_tree() -> void:
	if _thread != null:
		_thread.wait_to_finish()
		_thread = null


## Runs `work` off the main thread, then `done` with its answer on the main thread.
func _run(work: Callable, done: Callable) -> void:
	if _thread != null:
		return
	_thread = Thread.new()
	_thread.start(func() -> void: _finish.call_deferred(work.call(), done))


func _finish(answer: Dictionary, done: Callable) -> void:
	if _thread != null:
		_thread.wait_to_finish()
		_thread = null
	done.call(answer)


func _refused(answer: Dictionary) -> bool:
	if answer.get("type") == "refusal" or answer.get("outcome") == "rejected":
		_message(texts.text(str(answer.get("reason", "panel.error.unreadable"))))
		return true
	return false


# ------------------------------------------------------------------ The clerk (R19)

func _dialogue() -> void:
	_style(CLERK_BACK, CLERK_EDGE)
	_clear()
	_label(texts.text("client.counter.clerk.greeting"))
	_button(texts.text("client.counter.clerk.offers"), _offers)
	_button(texts.text("client.counter.clerk.terminal"), _open_terminal)
	_button(texts.text("client.counter.clerk.contracts"), contracts_requested.emit)
	_button(texts.text("client.counter.clerk.leave"), leave)


## The open offers, read out by the clerk.
func _offers() -> void:
	_clear()
	var shown := 0
	for contract: Dictionary in _contracts.get("contracts", []):
		if contract.get("status") != "available":
			continue
		_label(_describe(contract))
		shown += 1
	if shown == 0:
		_label(texts.text("client.counter.offers.none"))
	_button(texts.text("client.counter.back"), _dialogue)


func _describe(contract: Dictionary) -> String:
	var terms: Dictionary = contract.get("terms", {})
	return texts.text("client.counter.offer", {
		"good": texts.text(str(contract.good_designation)),
		"quantity": int(terms.get("remainder", contract.quantity)),
		"unit": texts.text(str(contract.unit)),
		"destination": contract.destination_name,
		"payment": _money(int(contract.payment)),
		"deposit": _money(int(terms.get("deposit", 0))),
		"due": int(terms.get("due_at", 0)),
		"distance": int(contract.get("distance", 0)) / 1000,
		"status": texts.text("delivery.status." + str(contract.status)),
	})


# ------------------------------------------------------------------ The terminal (R8 to R16)

func _open_terminal() -> void:
	_message(texts.text("client.counter.terminal.opening"))
	_run(func() -> Dictionary:
		var opened: Dictionary = feed.terminal_open()
		if opened.get("type") == "refusal" or opened.get("outcome") == "rejected":
			return opened
		var prices: Dictionary = feed.request("market_prices")
		if prices.get("type") != "view":
			return prices
		var contracts: Dictionary = feed.request("delivery_contracts")
		if contracts.get("type") != "view":
			return contracts
		return {"type": "view", "prices": prices, "contracts": contracts},
		func(answer: Dictionary) -> void:
			if _refused(answer):
				return
			_prices = answer.prices
			_contracts = answer.contracts
			_terminal())


func _terminal() -> void:
	_style(TERMINAL_BACK, TERMINAL_EDGE)
	_clear()
	_label(texts.text("client.terminal.title", {"tick": int(_contracts.get("tick", 0))}), true)
	_label(texts.text("client.terminal.prices"), true)
	var readings: Array = _prices.get("prices", [])
	if readings.is_empty():
		_label(texts.text("view.market_prices.empty"))
	for index in readings.size():
		var reading: Dictionary = readings[index]
		var local: bool = int(reading.station) == int(_prices.get("station", 0))
		var line := texts.text("view.market_price.local" if local else "view.market_price.remote", {
			"station": reading.station_name,
			"good": texts.text(str(reading.good_designation)),
			"unit": texts.text(str(reading.unit)),
			"price": _money(int(reading.price)),
			"age": int(_prices.get("tick", 0)) - int(reading.read_at),
			"readings": reading.series.size()})
		_button(line, _select_series.bind(index))
	if _series >= 0 and _series < readings.size():
		var graph := SeriesGraph.new()
		graph.points = readings[_series].series
		graph.ink = TERMINAL_EDGE
		_body.add_child(graph)
	_label(texts.text("client.terminal.offers"), true)
	var open := 0
	for contract: Dictionary in _contracts.get("contracts", []):
		if contract.get("status") != "available":
			continue
		open += 1
		_offer_row(contract)
	if open == 0:
		_label(texts.text("client.counter.offers.none"))
	_basket_summary()
	_button(texts.text("client.counter.back"), _dialogue)


func _select_series(index: int) -> void:
	_series = -1 if _series == index else index
	_terminal()


func _offer_row(contract: Dictionary) -> void:
	var id := int(contract.contract)
	var remainder := int(contract.get("terms", {}).get("remainder", contract.quantity))
	var row := HBoxContainer.new()
	var take := CheckBox.new()
	take.button_pressed = _basket.has(id)
	var amount := SpinBox.new()
	amount.min_value = 1
	amount.max_value = maxi(remainder, 1)
	amount.value = int(_basket.get(id, remainder))
	take.toggled.connect(func(on: bool) -> void:
		if on:
			_basket[id] = int(amount.value)
		else:
			_basket.erase(id)
		_terminal())
	amount.value_changed.connect(func(value: float) -> void:
		if _basket.has(id):
			_basket[id] = int(value))
	var text := Label.new()
	text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	text.text = _describe(contract)
	text.add_theme_color_override("font_color", TERMINAL_INK)
	row.add_child(take)
	row.add_child(text)
	row.add_child(amount)
	_body.add_child(row)


## The basket (R16): lines, estimated payment and deposits, verdicts of the last refusal.
func _basket_summary() -> void:
	_label(texts.text("client.terminal.basket"), true)
	var payment := 0
	var deposit := 0
	for contract: Dictionary in _contracts.get("contracts", []):
		var id := int(contract.contract)
		if not _basket.has(id):
			continue
		var terms: Dictionary = contract.get("terms", {})
		var remainder := maxi(int(terms.get("remainder", contract.quantity)), 1)
		payment += int(contract.payment) * int(_basket[id]) / remainder
		deposit += int(terms.get("deposit", 0)) * int(_basket[id]) / remainder
	_label(texts.text("client.terminal.basket.totals", {
		"lines": _basket.size(), "payment": _money(payment), "deposit": _money(deposit)}))
	for review: Dictionary in _verdicts:
		_label(texts.text("basket.line", {
			"contract": int(review.contract),
			"verdict": texts.text("basket.verdict." + str(review.verdict)),
			"available": str(int(review.available)) if review.has("available") else ""}))
	if not _basket.is_empty():
		_button(texts.text("client.terminal.basket.submit"), _submit)


func _submit() -> void:
	var free: Array = empty_containers.call()
	if free.size() < _basket.size():
		_verdicts = []
		_message(texts.text("client.delivery.no_container"))
		return
	var lines: Array = []
	var index := 0
	for id: int in _basket:
		lines.append({"contract": id, "container": int(free[index]), "quantity": int(_basket[id])})
		index += 1
	_message(texts.text("client.delivery.processing"))
	_run(func() -> Dictionary:
		var vessel: Dictionary = feed.request("vessel")
		if vessel.get("type") != "view":
			return vessel
		return feed.basket_submit(int(vessel.get("vessel", 0)), lines),
		_submitted)


## A basket accepted empties; a revised one keeps its lines at the quantities still possible
## and waits for a new confirmation (R14).
func _submitted(answer: Dictionary) -> void:
	_verdicts = []
	if answer.get("type") == "basket.revised":
		_verdicts = answer.get("lines", [])
		for review: Dictionary in _verdicts:
			var id := int(review.contract)
			if review.verdict == "unavailable":
				_basket.erase(id)
			elif review.has("available") and _basket.has(id):
				_basket[id] = int(review.available)
		_terminal()
		return
	if _refused(answer):
		return
	_basket.clear()
	_open_terminal()


# ------------------------------------------------------------------ Drawing

func _style(back: Color, edge: Color) -> void:
	var box := StyleBoxFlat.new()
	box.bg_color = back
	box.border_color = edge
	box.set_border_width_all(3)
	box.set_corner_radius_all(2 if back == TERMINAL_BACK else 12)
	box.set_content_margin_all(18)
	_frame.add_theme_stylebox_override("panel", box)


func _clear() -> void:
	for child in _body.get_children():
		child.queue_free()


func _message(text: String) -> void:
	_clear()
	_label(text)
	_button(texts.text("client.counter.back"), _back)


func _back() -> void:
	if _contracts.is_empty():
		closed.emit()
	else:
		_dialogue()


func _label(text: String, heading := false) -> void:
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.text = text
	if heading:
		label.add_theme_color_override("font_color", TERMINAL_EDGE)
		label.add_theme_font_size_override("font_size", 20)
	_body.add_child(label)


func _button(text: String, action: Callable) -> void:
	var button := Button.new()
	button.text = text
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	button.pressed.connect(action)
	_body.add_child(button)


## An amount in the world's credit, at the scale its unit declares (payment_decimals).
func _money(value: int) -> String:
	var decimals := int(_contracts.get("payment_decimals", 0))
	if decimals <= 0:
		return str(value)
	var digits := str(absi(value)).pad_zeros(decimals + 1)
	var cut := digits.length() - decimals
	return ("-" if value < 0 else "") + digits.substr(0, cut) + "," + digits.substr(cut)


## The series of the readings of one station and good (R9): price over tick.
class SeriesGraph extends Control:
	var points: Array = []
	var ink := Color.WHITE

	func _init() -> void:
		custom_minimum_size = Vector2(0, 120)

	func _draw() -> void:
		if points.size() < 2:
			return
		var low := INF
		var high := -INF
		for point: Dictionary in points:
			low = minf(low, float(point.price))
			high = maxf(high, float(point.price))
		var first := float(points[0].tick)
		var span := maxf(float(points[-1].tick) - first, 1.0)
		var height := maxf(high - low, 1.0)
		var line := PackedVector2Array()
		for point: Dictionary in points:
			line.append(Vector2((float(point.tick) - first) / span * size.x,
					size.y - (float(point.price) - low) / height * size.y))
		draw_polyline(line, ink, 2.0)
