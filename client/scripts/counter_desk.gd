extends Control
## CounterDesk: the commercial counter of a station (specs/noyau/comptoir-et-terminal-commercial.md,
## R17 to R19). The character enters the counter, talks to the clerk (offers, terminal, contracts,
## leave) or works at the terminal: prices read, offers, a basket submitted in one batch. Every
## sentence comes from the client's .po file (A12); the server decides everything.

signal closed

const Figures := preload("res://pilot/figures.gd")
const Texts := preload("res://scripts/texts.gd")

const CommercialTerminal := preload("res://scripts/commercial_terminal.gd")
const CLERK_BACK := Color("23292e")
const CLERK_EDGE := Color("8aa3b3")
## The refusal of a terminal without prices to read: the station holds no market.
const NO_MARKET := "market_none_here"

## The agent the requests go through (scripts/feed.gd).
var feed: RefCounted
var texts: Texts
## Provided by the aboard scene when the counter opens; the terminal works without its clerk.
var clerk_available := true
## Seller faction remembered for commission; every counter shows the station contract list.
var issuer := 0

var _thread: Thread
var _frame := PanelContainer.new()
var _body := VBoxContainer.new()
var _contracts: Dictionary = {}
## The terminal, drawn like an MFD with its own identity (R17).
var _unit: CommercialTerminal = CommercialTerminal.new()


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
	_style()
	_unit.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_unit.visible = false
	_unit.submit_asked.connect(_submit)
	_unit.left.connect(_leave_terminal)


func _ready() -> void:
	_unit.texts = texts
	add_child(_unit)


func set_clerk_available(value: bool) -> void:
	if clerk_available == value:
		return
	clerk_available = value
	if not value and not _unit.visible and _thread == null:
		leave()


## Opens the counter: `start` is "dialogue" (the clerk) or "terminal".
func open(start: String) -> void:
	_message(texts.text("client.counter.entering"))
	_run(func() -> Dictionary:
		var view: Dictionary = feed.request("delivery_contracts")
		if view.get("type") != "view":
			return view
		if view.get("counter") == null:
			return {"type": "refusal", "reason": "client.counter.none"}
		var entered: Dictionary = feed.counter_enter(int(view.counter), issuer) if issuer > 0 else feed.counter_enter(int(view.counter))
		if entered.get("type") == "refusal" or entered.get("outcome") == "rejected":
			return entered
		return feed.request("delivery_contracts"),
		func(answer: Dictionary) -> void:
			if _refused(answer):
				return
			_contracts = _for_issuer(answer)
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
		var reason := texts.text(str(answer.get("reason", "panel.error.unreadable")),
				answer.get("params", {}))
		if _unit.visible:
			_unit.report(reason, true)
		else:
			_message(reason)
		return true
	return false


# ------------------------------------------------------------------ The clerk (R19)

func _dialogue() -> void:
	if not clerk_available:
		leave()
		return
	_show_terminal(false)
	_clear()
	_label(texts.text("client.counter.clerk.greeting"))
	_button(texts.text("client.counter.clerk.offers"), _offers)
	_button(texts.text("client.counter.clerk.terminal"), _open_terminal)
	_button(texts.text("client.counter.clerk.contracts"), _own_contracts)
	_button(texts.text("client.counter.clerk.leave"), leave)


func _leave_terminal() -> void:
	if clerk_available:
		_dialogue()
	else:
		leave()


## The open offers, read out by the clerk.
func _offers() -> void:
	_clear()
	var shown := 0
	for contract: Dictionary in _contracts.get("contracts", []):
		if contract.get("status") != "available":
			continue
		var reserved: bool = contract.get("reserved", false)
		_label(_describe(contract) + ("\n" + texts.text("delivery_reputation_insufficient")
				if reserved else ""))
		shown += 1
	if shown == 0:
		_label(texts.text("client.counter.offers.none"))
	var elsewhere: Array = _contracts.get("elsewhere", [])
	if not elsewhere.is_empty():
		_label(texts.text("client.counter.offers.elsewhere", {"stations": ", ".join(
				elsewhere.map(func(station: Dictionary) -> String:
					return texts.text("client.counter.offers.station", {
						"station": str(station.name),
						"distance": Figures.whole(float(station.distance) / 1000.0)})))}))
	_button(texts.text("client.counter.back"), _dialogue)


## The clerk reads out the contracts taken by a vessel, from a fresh view of the counter.
func _own_contracts() -> void:
	_run(func() -> Dictionary: return feed.request("delivery_contracts"),
		func(answer: Dictionary) -> void:
			if _refused(answer):
				return
			_contracts = _for_issuer(answer)
			_list_own_contracts())


func _list_own_contracts() -> void:
	_clear()
	var shown := 0
	for contract: Dictionary in _contracts.get("contracts", []):
		if contract.get("vessel") == null:
			continue
		_label(texts.text("client.counter.own_contract", {
			"good": texts.text(str(contract.good_designation)),
			"quantity": int(contract.quantity),
			"unit": texts.text(str(contract.unit)),
			"origin": str(contract.get("origin_name", "")),
			"destination": contract.destination_name,
			"payment": _money(int(contract.payment)),
			"status": texts.text("delivery.status." + str(contract.status)),
		}))
		shown += 1
	if shown == 0:
		_label(texts.text("client.counter.own_contracts.none"))
	_button(texts.text("client.counter.back"), _dialogue)


func _describe(contract: Dictionary) -> String:
	var terms: Dictionary = contract.get("terms", {})
	return texts.text("client.counter.offer", {
		"good": texts.text(str(contract.good_designation)),
		"quantity": int(terms.get("remainder", contract.quantity)),
		"unit": texts.text(str(contract.unit)),
		"origin": str(contract.get("origin_name", "")),
		"destination": contract.destination_name,
		"payment": _money(int(contract.payment)),
		"net": _money(CommercialTerminal.net(contract, int(contract.payment),
				int(_contracts.get("commission_rate", 0)))),
		"deposit": _money(int(terms.get("deposit", 0))),
		"due": int(terms.get("due_at", 0)),
		"distance": Figures.whole(float(contract.get("distance", 0)) / 1000.0),
		"status": texts.text("delivery.status." + str(contract.status)),
	})


# ------------------------------------------------------------------ The terminal (R8 to R16)

## Opens the terminal; `said` stays on its status line (the clerk's word after a deal).
func _open_terminal(said := "") -> void:
	_message(texts.text("client.counter.terminal.opening"))
	_run(func() -> Dictionary:
		var opened: Dictionary = feed.terminal_open()
		# A station without a market still has offers: its terminal opens on them.
		var marketless: bool = opened.get("reason", "") == NO_MARKET
		if not marketless and (opened.get("type") == "refusal" or opened.get("outcome") == "rejected"):
			return opened
		var prices: Dictionary = feed.request("market_prices")
		if prices.get("type") != "view":
			return prices
		var contracts: Dictionary = feed.request("delivery_contracts")
		if contracts.get("type") != "view":
			return contracts
		return {"type": "view", "prices": prices, "contracts": contracts, "marketless": marketless},
		func(answer: Dictionary) -> void: _terminal_read(answer, said))


## The terminal shows what was read, and the clerk's word if there is one.
func _terminal_read(answer: Dictionary, said: String) -> void:
	if _refused(answer):
		return
	_contracts = _for_issuer(answer.contracts)
	_unit.prices = answer.prices
	_unit.contracts = _contracts
	_show_terminal(true)
	if answer.get("marketless", false):
		_unit.page = "offers"
		if said.is_empty():
			said = texts.text(NO_MARKET)
	_unit.report(said)


func _for_issuer(view: Dictionary) -> Dictionary:
	return view


func _show_terminal(shown: bool) -> void:
	_unit.visible = shown
	_frame.visible = not shown


func _submit() -> void:
	var lines: Array = []
	for id: int in _unit.basket:
		lines.append({"contract": id, "quantity": int(_unit.basket[id])})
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
	_unit.verdicts = []
	if answer.get("type") == "basket.revised":
		_unit.verdicts = answer.get("lines", [])
		for review: Dictionary in _unit.verdicts:
			var id := int(review.contract)
			if review.verdict == "unavailable" or int(review.get("available", 1)) <= 0:
				_unit.basket.erase(id)
			elif review.has("available") and _unit.basket.has(id):
				_unit.basket[id] = int(review.available)
		_unit.report(texts.text("basket.revised"), true)
		return
	if _refused(answer):
		return
	_unit.basket.clear()
	_open_terminal(texts.text("client.delivery.basket_accepted"))


# ------------------------------------------------------------------ Drawing

func _style() -> void:
	var box := StyleBoxFlat.new()
	box.bg_color = CLERK_BACK
	box.border_color = CLERK_EDGE
	box.set_border_width_all(3)
	box.set_corner_radius_all(12)
	box.set_content_margin_all(18)
	_frame.add_theme_stylebox_override("panel", box)


func _clear() -> void:
	for child in _body.get_children():
		child.queue_free()


## A sentence for the character: on the terminal's status line while it is open, else in the
## clerk's frame.
func _message(text: String) -> void:
	if _unit.visible:
		_unit.report(text)
		return
	_clear()
	_label(text)
	_button(texts.text("client.counter.back"), _back)


func _back() -> void:
	if _contracts.is_empty():
		closed.emit()
	else:
		_dialogue()


func _label(text: String) -> void:
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.text = text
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
	return CommercialTerminal.money(value, int(_contracts.get("payment_decimals", 0)))
