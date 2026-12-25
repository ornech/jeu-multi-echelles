extends Control
## The commercial terminal of a counter (specs/noyau/comptoir-et-terminal-commercial.md, R9 to
## R17). It works like an MFD: a drawn screen, six keys on each side and the page keys below. Its
## frame, palette (amber on brown-black) and lettering are its own, not the cockpit's. It shows
## the prices read, the open offers and the basket; the counter (scripts/counter_desk.gd) talks
## to the server.

## The basket is to be submitted in one batch.
signal submit_asked
## The character turns from the terminal back to the clerk.
signal left

## The MFD's key mechanism (make); the look is the terminal's own (_style).
const Figures := preload("res://pilot/figures.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")
## The screen is drawn on a square of this many units, then scaled.
const SIDE := 600.0
const KEY := Vector2(96, 50)
const GAP := 8.0
const BAR := 36.0
const ROW := 30.0
const ROWS := 7
const SIZE := 19
const SMALL := 15
const BACK := Color("120d07")
const BEZEL := Color("2b2319")
const AMBER := Color("ffb000")
const INK := Color("ffd98a")
const DIM := Color("8a6a35")
const GOOD := Color("a8e070")
const BAD := Color("ff6a4d")
const PAGES := ["prices", "offers", "basket"]
const FAMILIES := ["DejaVu Sans Mono", "Liberation Mono", "Ubuntu Mono", "Noto Mono",
		"Courier New", "monospace"]

var texts: RefCounted
## The market_prices view and the delivery_contracts view.
var prices: Dictionary = {}
var contracts: Dictionary = {}
## Quantities in the basket, by contract.
var basket: Dictionary = {}
## The lines of the last revised basket.
var verdicts: Array = []
var status := ""
var status_bad := false
var page := "prices"
var cursor := {"prices": 0, "offers": 0, "basket": 0}
## The texts of the last image, for the tests.
var drawn := PackedStringArray()

var _screen := Control.new()
var _keys: Array[Button] = []
var _bar := HBoxContainer.new()
var _font: Font


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	var system := SystemFont.new()
	system.font_names = PackedStringArray(FAMILIES)
	_font = system
	_screen.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_screen.clip_contents = true
	_screen.draw.connect(_paint)
	add_child(_screen)
	for slot in 12:
		_keys.append(PanelButton.make(self, "", press.bind(slot)))
	_bar.add_theme_constant_override("separation", 8)
	_bar.alignment = BoxContainer.ALIGNMENT_CENTER
	add_child(_bar)
	resized.connect(_place)


## Builds the page keys once the texts are known.
func _ready() -> void:
	for name: String in PAGES:
		var button := PanelButton.make(_bar, t("client.terminal.page." + name),
				show_page.bind(name))
		button.custom_minimum_size.x = 110
		button.set_meta("page", name)
	PanelButton.make(_bar, t("client.terminal.key.leave"), left.emit).custom_minimum_size.x = 110
	_place()
	refresh()


func t(key: String, params: Dictionary = {}) -> String:
	return texts.text(key, params)


## An amount in the world's credit, at the scale its unit declares (payment_decimals).
static func money(value: int, decimals: int) -> String:
	if decimals <= 0:
		return str(value)
	var digits := str(absi(value)).pad_zeros(decimals + 1)
	var cut := digits.length() - decimals
	return ("-" if value < 0 else "") + digits.substr(0, cut) + "," + digits.substr(cut)


func _money(value: int) -> String:
	return money(value, int(contracts.get("payment_decimals", 0)))


func show_page(name: String) -> void:
	page = name
	refresh()


## A line under the screen: what the terminal is doing, or why the server refused.
func report(text: String, bad := false) -> void:
	status = text
	status_bad = bad
	refresh()


# ------------------------------------------------------------------ Keys

## The keys the page offers: slot (0 to 5 on the left, 6 to 11 on the right) -> [label, lit].
func keys() -> Dictionary:
	var found := {}
	if _rows().size() > 1:
		found[0] = [t("client.terminal.key.up"), null]
		found[1] = [t("client.terminal.key.down"), null]
	var row := current()
	if page == "offers" and not row.is_empty() and not row.get("reserved", false):
		var taken := basket.has(int(row.contract))
		found[6] = [t("client.terminal.key.take"), taken]
		if taken:
			found[7] = [t("client.terminal.key.more"), null]
			found[8] = [t("client.terminal.key.less"), null]
			found[9] = [t("client.terminal.key.all"), null]
	elif page == "basket" and not row.is_empty():
		found[6] = [t("client.terminal.key.remove"), null]
		found[10] = [t("client.terminal.key.clear"), null]
		found[11] = [t("client.terminal.key.submit"), null]
	return found


func press(slot: int) -> void:
	if not keys().has(slot):
		return
	var row := current()
	match slot:
		0:
			cursor[page] = maxi(int(cursor[page]) - 1, 0)
		1:
			cursor[page] = int(cursor[page]) + 1
		6:
			var id := int(row.contract)
			if page == "offers" and not basket.has(id):
				basket[id] = remainder(row)
			else:
				basket.erase(id)
		7, 8:
			var id := int(row.contract)
			var step := maxi(remainder(row) / 10, 1)
			basket[id] = clampi(int(basket[id]) + (step if slot == 7 else -step), 1, remainder(row))
		9:
			basket[int(row.contract)] = remainder(row)
		10:
			basket.clear()
		11:
			submit_asked.emit()
	refresh()


## The terminal's own keys (R17): square brass-edged keys, the label amber when lit, dark when
## off, ink when the key only acts.
func _style(button: Button, lit: Variant = null) -> void:
	var on: bool = lit == true
	var label := INK
	if lit != null:
		label = AMBER if on else DIM
	for name: String in ["font_color", "font_hover_color", "font_pressed_color",
			"font_hover_pressed_color", "font_focus_color"]:
		button.add_theme_color_override(name, label)
	button.add_theme_color_override("font_disabled_color", DIM.darkened(0.4))
	button.add_theme_font_override("font", _font)
	button.add_theme_font_size_override("font_size", 16)
	for state: String in ["normal", "hover", "pressed", "disabled"]:
		var box := StyleBoxFlat.new()
		box.bg_color = Color("1b150e")
		if state == "disabled":
			box.bg_color = Color("16110b")
		elif state != "normal":
			box.bg_color = Color("3a2c18")
		box.border_color = AMBER if on else Color("5a4528")
		box.set_border_width_all(1)
		box.border_width_bottom = 3 if state != "pressed" else 1
		box.content_margin_left = 4
		box.content_margin_right = 4
		button.add_theme_stylebox_override(state, box)


## Labels and lamps of the keys follow the page; the screen is drawn again.
func refresh() -> void:
	var rows := _rows()
	cursor[page] = clampi(int(cursor[page]), 0, maxi(rows.size() - 1, 0))
	var found := keys()
	for slot in 12:
		_keys[slot].disabled = not found.has(slot)
		_keys[slot].text = found[slot][0] if found.has(slot) else ""
		_style(_keys[slot], found[slot][1] if found.has(slot) else null)
	for button: Node in _bar.get_children():
		_style(button, button.get_meta("page") == page if button.has_meta("page") else null)
	_screen.queue_redraw()
	queue_redraw()


# ------------------------------------------------------------------ What the pages list

func _rows() -> Array:
	match page:
		"prices":
			return prices.get("prices", [])
		"offers":
			return contracts.get("contracts", []).filter(
					func(contract: Dictionary) -> bool: return contract.get("status") == "available" \
						and int(contract.get("origin", contracts.get("station", 0))) == int(contracts.get("station", 0)))
		_:
			return contracts.get("contracts", []).filter(
					func(contract: Dictionary) -> bool: return basket.has(int(contract.contract)))


## The row under the cursor of the page, or an empty one.
func current() -> Dictionary:
	var rows := _rows()
	if rows.is_empty():
		return {}
	return rows[clampi(int(cursor[page]), 0, rows.size() - 1)]


static func remainder(contract: Dictionary) -> int:
	return maxi(int(contract.get("terms", {}).get("remainder", contract.get("quantity", 1))), 1)


## Payment, deposit and net gain of the basket at the quantities taken.
func totals() -> Array:
	var payment := 0
	var deposit := 0
	var gain := 0
	for contract: Dictionary in _rows() if page == "basket" else contracts.get("contracts", []):
		var id := int(contract.contract)
		if not basket.has(id):
			continue
		var part := int(contract.payment) * int(basket[id]) / remainder(contract)
		payment += part
		gain += net(contract, part, int(contracts.get("commission_rate", 0)))
		deposit += int(contract.get("terms", {}).get("deposit", 0)) * int(basket[id]) \
				/ remainder(contract)
	return [payment, deposit, gain]


## What the carrier keeps of a contract of `payment`, in the order of the settlement: the
## commission of the seller, the trip in proportion to the cargo taken (`terms` gives it for the
## whole remainder, as the payment of the contract), then the crew's share of the rest.
static func net(contract: Dictionary, payment: int, commission_rate: int) -> int:
	var terms: Dictionary = contract.get("terms", {})
	var rest := payment - payment * commission_rate / 100
	var trip := int(terms.get("trip_expense", 0)) * payment / maxi(int(contract.payment), 1)
	rest -= clampi(trip, 0, rest)
	return rest - rest * int(terms.get("crew_share", 0)) / 1000


# ------------------------------------------------------------------ Frame

func _place() -> void:
	var room := size - Vector2(2.0 * (KEY.x + GAP) + 80.0, BAR + 100.0)
	var side := maxf(minf(room.x, room.y), 240.0)
	_screen.size = Vector2(side, side)
	_screen.position = Vector2((size.x - side) * 0.5, (size.y - side - BAR - 16.0) * 0.5)
	var key := Vector2(KEY.x, minf(KEY.y, side / 6.0 - 6.0))
	var step := side / 6.0
	for slot in 12:
		_keys[slot].position = Vector2(
				_screen.position.x - GAP - key.x if slot < 6 else _screen.position.x + side + GAP,
				_screen.position.y + step * (slot % 6) + (step - key.y) * 0.5)
		_keys[slot].size = key
	_bar.position = Vector2(_screen.position.x - KEY.x, _screen.position.y + side + 16.0)
	_bar.size = Vector2(side + 2.0 * KEY.x, BAR)
	queue_redraw()


## The room darkened, and the bezel of the terminal around its screen and keys.
func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0, 0, 0, 0.6))
	var margin := Vector2(KEY.x + GAP + 16.0, 22.0)
	var bezel := Rect2(_screen.position - margin,
			_screen.size + Vector2(2.0 * margin.x, margin.y + BAR + 38.0))
	draw_rect(bezel, BEZEL)
	draw_rect(bezel, AMBER.darkened(0.55), false, 2.0)
	draw_rect(Rect2(_screen.position - Vector2(3, 3), _screen.size + Vector2(6, 6)),
			Color.BLACK, false, 3.0)


# ------------------------------------------------------------------ Screen

func _paint() -> void:
	drawn.clear()
	var scale := _screen.size.x / SIDE
	_screen.draw_set_transform(Vector2.ZERO, 0.0, Vector2(scale, scale))
	_screen.draw_rect(Rect2(0, 0, SIDE, SIDE), BACK)
	for line in range(0, int(SIDE), 4):
		_screen.draw_line(Vector2(0, line), Vector2(SIDE, line), Color(0, 0, 0, 0.18))
	_say(14, 30, t("client.terminal.title"), AMBER, SIZE + 3)
	_right(586, 30, t("client.terminal.tick", {"tick": int(contracts.get("tick", 0))}), DIM, SMALL)
	_screen.draw_line(Vector2(10, 42), Vector2(590, 42), AMBER.darkened(0.4), 1.0)
	match page:
		"prices":
			_paint_prices()
		"offers":
			_paint_offers()
		_:
			_paint_basket()
	_screen.draw_line(Vector2(10, 560), Vector2(590, 560), AMBER.darkened(0.4), 1.0)
	var said := _wrap(status, 62)
	for index in mini(said.size(), 2):
		_say(14, (586.0 if said.size() == 1 else 576.0) + 18.0 * index, said[index],
				BAD if status_bad else INK, SMALL)


func _paint_prices() -> void:
	_say(14, 72, t("client.terminal.prices"), AMBER)
	var rows := _rows()
	if rows.is_empty():
		_say(14, 134, t("view.market_prices.empty"), DIM)
		return
	_heads([[14, "client.terminal.col.station"], [200, "client.terminal.col.good"],
			[-450, "client.terminal.col.price"], [-586, "client.terminal.col.age"]])
	var here := int(prices.get("station", 0))
	_list(rows, func(row: Dictionary, y: float, ink: Color) -> void:
		_say(14, y, _fit(str(row.station_name), 15), ink)
		_say(200, y, _fit(t(str(row.good_designation)), 12), ink)
		_right(450, y, _money(int(row.price)), ink)
		if int(row.station) == here:
			_right(586, y, t("client.terminal.now"), GOOD)
		else:
			_right(586, y, t("client.terminal.age",
					{"age": int(prices.get("tick", 0)) - int(row.read_at)}), ink))
	_graph(current())


## The series of the readings of one station and good (R9): price over tick.
func _graph(row: Dictionary) -> void:
	var box := Rect2(80, 400, 490, 120)
	_say(14, 376, _fit(t("client.terminal.series", {"station": row.station_name,
			"good": t(str(row.good_designation)), "readings": row.series.size()}), 52), AMBER)
	_screen.draw_rect(box, DIM, false, 1.0)
	var points: Array = row.series
	if points.size() < 2:
		_say(box.position.x + 12, box.get_center().y, t("client.terminal.series.single"), DIM)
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
		line.append(box.position + Vector2((float(point.tick) - first) / span * box.size.x,
				box.size.y - (float(point.price) - low) / height * box.size.y))
	_screen.draw_polyline(line, AMBER, 2.0)
	for dot in line:
		_screen.draw_circle(dot, 3.0, INK)
	_right(box.position.x - 6, box.position.y + 10, _money(int(high)), DIM, SMALL)
	_right(box.position.x - 6, box.end.y, _money(int(low)), DIM, SMALL)
	_say(box.position.x, box.end.y + 18, t("client.terminal.tick", {"tick": int(first)}),
			DIM, SMALL)
	_right(box.end.x, box.end.y + 18, t("client.terminal.tick", {"tick": int(points[-1].tick)}),
			DIM, SMALL)


func _paint_offers() -> void:
	_say(14, 72, t("client.terminal.offers"), AMBER)
	var rows := _rows()
	if rows.is_empty():
		_say(14, 134, _fit(t("client.counter.offers.none"), 52), DIM)
		var elsewhere: Array = contracts.get("elsewhere", [])
		if not elsewhere.is_empty():
			_say(14, 178, t("client.terminal.offers.elsewhere"), AMBER)
		for index in elsewhere.size():
			_say(26, 206 + index * 24, _fit(t("client.counter.offers.station", {
					"station": str(elsewhere[index].name),
					"distance": Figures.whole(float(elsewhere[index].distance) / 1000.0)}), 50), INK)
		return
	_heads([[26, "client.terminal.col.good"], [-250, "client.terminal.col.quantity"],
			[262, "client.terminal.col.destination"], [-470, "client.terminal.col.distance"],
			[-586, "client.terminal.col.payment"]])
	_list(rows, func(row: Dictionary, y: float, ink: Color) -> void:
		if basket.has(int(row.contract)):
			_screen.draw_rect(Rect2(11, y - 13, 10, 10), GOOD)
		if row.get("reserved", false):
			ink = DIM
		_say(26, y, _fit(t(str(row.good_designation)), 11), ink)
		_right(250, y, str(remainder(row)), ink)
		_say(262, y, _fit(str(row.destination_name), 10), ink)
		_right(470, y, Figures.whole(float(row.get("distance", 0)) / 1000.0), ink)
		_right(586, y, _money(int(row.payment)), ink))
	var row := current()
	var terms: Dictionary = row.get("terms", {})
	var gain := net(row, int(row.payment), int(contracts.get("commission_rate", 0)))
	var y := 380.0
	for line: String in [
			t("client.terminal.detail.route", {"origin": str(row.get("origin_name", "")), "destination": row.destination_name,
				"distance": Figures.whole(float(row.get("distance", 0)) / 1000.0)}),
			t("client.terminal.detail.cargo", {"good": t(str(row.good_designation)),
				"quantity": remainder(row), "unit": t(str(row.unit))}),
			t("client.terminal.detail.money", {"payment": _money(int(row.payment)),
				"deposit": _money(int(terms.get("deposit", 0)))}),
			t("client.terminal.detail.net", {"net": _money(gain),
				"kept": _money(int(row.payment) - gain)}),
			t("client.terminal.detail.due", {"due": Figures.due(texts, float(terms.get("due_at", 0)))})]:
		for part: String in _wrap(line, 52):
			_say(14, y, part, INK)
			y += ROW - 2
	if row.get("reserved", false):
		for part: String in _wrap(t("delivery_reputation_insufficient"), 52):
			_say(14, y + 8, part, BAD)
			y += ROW - 2
	elif basket.has(int(row.contract)):
		_say(14, y + 8, t("client.terminal.detail.taken", {"quantity": int(basket[int(row.contract)]),
				"remainder": remainder(row), "unit": t(str(row.unit))}), GOOD)


func _paint_basket() -> void:
	_say(14, 72, t("client.terminal.basket"), AMBER)
	var rows := _rows()
	if rows.is_empty():
		_say(14, 134, _fit(t("client.terminal.basket.empty"), 52), DIM)
	else:
		_heads([[14, "client.terminal.col.contract"], [132, "client.terminal.col.good"],
				[-380, "client.terminal.col.quantity"], [-586, "client.terminal.col.payment"]])
		_list(rows, func(row: Dictionary, y: float, ink: Color) -> void:
			var id := int(row.contract)
			_say(14, y, str(id), ink, SMALL)
			_say(132, y, _fit(t(str(row.good_designation)), 10), ink)
			_right(380, y, "%d/%d" % [int(basket[id]), remainder(row)], ink)
			_right(586, y, _money(int(row.payment) * int(basket[id]) / remainder(row)), ink))
		var sums := totals()
		var y := 368.0
		for line: String in _wrap(t("client.terminal.basket.totals", {"lines": basket.size(),
				"payment": _money(sums[0]), "deposit": _money(sums[1]), "net": _money(sums[2])}), 52):
			_say(14, y, line, INK)
			y += ROW - 4
	var y := 440.0
	for review: Dictionary in verdicts:
		_say(14, y, _fit(t("basket.line", {"contract": int(review.contract),
				"verdict": t("basket.verdict." + str(review.verdict)),
				"available": str(int(review.available)) if review.has("available") else ""}), 52),
				GOOD if review.verdict == "accepted" else BAD)
		y += ROW


## Column heads: [x, key]; a negative x aligns the column on its right edge at -x.
func _heads(columns: Array) -> void:
	for column: Array in columns:
		if column[0] < 0:
			_right(-column[0], 100, t(column[1]), DIM, SMALL)
		else:
			_say(column[0], 100, t(column[1]), DIM, SMALL)
	_screen.draw_line(Vector2(10, 108), Vector2(590, 108), DIM, 1.0)


## The rows around the cursor, ROWS at most; the cursor row is lit.
func _list(rows: Array, paint: Callable) -> void:
	var chosen := clampi(int(cursor[page]), 0, rows.size() - 1)
	var first := clampi(chosen - ROWS + 1, 0, maxi(rows.size() - ROWS, 0))
	for index in range(first, mini(first + ROWS, rows.size())):
		var y := 134.0 + (index - first) * ROW
		var lit := index == chosen
		if lit:
			_screen.draw_rect(Rect2(8, y - 21, 584, ROW - 3), AMBER.darkened(0.7))
			_screen.draw_rect(Rect2(8, y - 21, 584, ROW - 3), AMBER, false, 1.0)
		paint.call(rows[index], y, INK if lit else INK.darkened(0.25))
	if rows.size() > ROWS:
		_right(586, 134.0 + ROWS * ROW, t("client.terminal.more",
				{"from": first + 1, "to": mini(first + ROWS, rows.size()), "of": rows.size()}),
				DIM, SMALL)


func _say(x: float, y: float, content: String, colour: Color, size := SIZE) -> void:
	drawn.append(content)
	_screen.draw_string(_font, Vector2(x, y), content, HORIZONTAL_ALIGNMENT_LEFT, -1, size, colour)


func _right(x: float, y: float, content: String, colour: Color, size := SIZE) -> void:
	drawn.append(content)
	_screen.draw_string(_font, Vector2(x - 300, y), content, HORIZONTAL_ALIGNMENT_RIGHT, 300,
			size, colour)


## Words of `text` in lines of `chars` at most.
static func _wrap(text: String, chars: int) -> PackedStringArray:
	var lines := PackedStringArray()
	var line := ""
	for word in text.split(" ", false):
		if not line.is_empty() and line.length() + 1 + word.length() > chars:
			lines.append(line)
			line = ""
		line = word if line.is_empty() else line + " " + word
	if not line.is_empty():
		lines.append(line)
	return lines


static func _fit(text: String, chars: int) -> String:
	return text if text.length() <= chars else text.substr(0, chars - 1) + "…"
