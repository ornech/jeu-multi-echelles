extends RefCounted
## What the map reads in a history: times, filtered facts, values at the displayed
## date, curves and their texts. No display node here.

const Calendar := preload("res://scripts/calendar.gd")
const Distances := preload("res://scripts/distances.gd")
const Loader := preload("res://scripts/history_loader.gd")

const DAY_MS := 86400000
## Quantities and amounts are written in thousandths of the unit shown.
const THOUSAND := 1000


## World time of a Julian day, zero at the date the map opens on.
static func time_of(state: RefCounted, jd: float) -> int:
	return roundi((jd - state.opening_jd) * DAY_MS)


static func jd_of(state: RefCounted, time_ms: int) -> float:
	return state.opening_jd + float(time_ms) / DAY_MS


static func covers(history: Dictionary, time_ms: int) -> bool:
	return time_ms >= 0 and time_ms <= history.end_ms


## Index of the last time at time_ms or before; -1 when there is none.
static func last_at(times: PackedInt64Array, time_ms: int) -> int:
	return times.bsearch(time_ms, false) - 1


## Indexes of the facts of the shown categories between two world times, both
## included, in their order.
static func filtered(history: Dictionary, hidden: Dictionary, from_ms: int,
		to_ms: int) -> PackedInt32Array:
	var found := PackedInt32Array()
	for index in history.facts.size():
		var fact: Dictionary = history.facts[index]
		if not hidden.has(fact.category) and fact.t_ms >= from_ms and fact.t_ms <= to_ms:
			found.append(index)
	return found


## The label of an identifier of the data, or the identifier without one.
static func label(texts: RefCounted, key: String, identifier: String) -> String:
	return texts.text(key) if texts.has(key) else identifier


static func station_name(history: Dictionary, station: int) -> String:
	return history.stations.get(station, "")


static func date_and_time(state: RefCounted, time_ms: int) -> Array:
	var jd := jd_of(state, time_ms)
	return [Calendar.format(Calendar.from_jd(jd)), Calendar.clock(jd)]


static func fact_row(state: RefCounted, texts: RefCounted, index: int) -> String:
	var fact: Dictionary = state.history.facts[index]
	var when := date_and_time(state, fact.t_ms)
	return texts.text("format.fact_row", {
		"date": when[0], "time": when[1],
		"category": label(texts, "fact_category." + fact.category, fact.category),
		"type": label(texts, "fact." + fact.type, fact.type),
		"station": station_name(state.history, fact.station),
	})


## A whole number with its digits grouped by three.
static func whole(value: int) -> String:
	var digits := str(absi(value))
	for at in range(digits.length() - 3, 0, -3):
		digits = digits.insert(at, " ")
	return ("-" if value < 0 else "") + digits


## A number of thousandths as a unit with three decimals.
static func thousandths(value: int) -> String:
	var size := absi(value)
	return "%s%s.%03d" % ["-" if value < 0 else "", whole(size / THOUSAND), size % THOUSAND]


## A value of a field as it is recorded; whole numbers without a decimal point.
static func raw(value: Variant) -> String:
	if value is float and value == floorf(value):
		return "%d" % value
	if value is String:
		return value
	if value is Array:
		return "[%s]" % ", ".join(value.map(raw))
	if value is Dictionary:
		var parts: Array = value.keys().map(func(key: String) -> String:
			return "%s: %s" % [key, raw(value[key])])
		return "{%s}" % ", ".join(parts)
	return JSON.stringify(value)


## Lines of the selected fact: when, what, where, then its fields.
static func fact_lines(state: RefCounted, texts: RefCounted) -> Array[String]:
	var lines: Array[String] = []
	if state.selected_fact < 0:
		return lines
	var fact: Dictionary = state.history.facts[state.selected_fact]
	lines.append(texts.text("group.fact").to_upper())
	lines.append(fact_row(state, texts, state.selected_fact))
	for field in fact.fields:
		lines.append(texts.text("format.row", {"label": field, "value": raw(fact.fields[field])}))
	lines.append("")
	return lines


## The station whose sheet is open, if the history knows it; NO_STATION otherwise.
static func selected_station(state: RefCounted) -> int:
	if state.history.is_empty() or not state.selected_object.begins_with("station:"):
		return Loader.NO_STATION
	var station := int(state.selected_object.get_slice(":", 1))
	return station if state.history.stations.has(station) else Loader.NO_STATION


## Values of the selected station after every fact of the displayed instant.
static func station_lines(state: RefCounted, texts: RefCounted) -> Array[String]:
	var lines: Array[String] = []
	var station := selected_station(state)
	if station == Loader.NO_STATION:
		return lines
	var history: Dictionary = state.history
	lines.append(texts.text("group.values").to_upper())
	var time := time_of(state, state.jd)
	if not covers(history, time):
		lines.append(texts.text("value.outside_history"))
		return lines
	var markets: Dictionary = history.markets.get(station, {})
	for good in markets:
		var series: Dictionary = markets[good]
		var at := last_at(series.t_ms, time)
		if at < 0:
			continue
		var designation: String = history.goods[good]
		var values := {
			"good": label(texts, designation, designation),
			"stock": thousandths(series.stock[at]), "price": thousandths(series.price[at]),
			"unmet": thousandths(series.unmet[at]),
		}
		lines.append(texts.text("format.market_unmet" if series.unmet[at] != 0
				else "format.market", values))
	var residents: Dictionary = history.residents.get(station, {})
	for category in residents:
		var series: Dictionary = residents[category]
		var at := last_at(series.t_ms, time)
		if at < 0:
			continue
		var designation: String = history.categories[category]
		lines.append(texts.text("format.residents", {
			"category": label(texts, designation, designation),
			"adults": whole(series.adults[at]), "children": whole(series.children[at]),
		}))
	var account: Dictionary = history.accounts.get(station, {})
	if not account.is_empty():
		var at := last_at(account.t_ms, time)
		if at >= 0:
			lines.append(texts.text("format.account",
					{"balance": thousandths(account.balance[at])}))
	return lines


## The curves of a station: for each good, its stock then its price.
static func curves(history: Dictionary, texts: RefCounted, station: int) -> Array:
	var found: Array = []
	var markets: Dictionary = history.markets.get(station, {})
	for good in markets:
		var designation: String = history.goods[good]
		for pair in [["stock", "format.curve_stock"], ["price", "format.curve_price"]]:
			var value: String = pair[0]
			var values: PackedInt64Array = markets[good][value]
			var highest := 0
			for each in values:
				highest = maxi(highest, each)
			found.append({
				"title": texts.text(pair[1], {
					"good": label(texts, designation, designation),
					"highest": thousandths(highest),
				}),
				"t_ms": markets[good].t_ms, "values": values, "highest": highest,
			})
	return found


## Points of a curve in a drawing of the given size: time across the whole
## history, values upwards from zero.
static func shape(curve: Dictionary, end_ms: int, size: Vector2) -> PackedVector2Array:
	var points := PackedVector2Array()
	for index in curve.t_ms.size():
		var across: float = float(curve.t_ms[index]) / end_ms if end_ms > 0 else 0.0
		var up: float = float(curve.values[index]) / curve.highest if curve.highest > 0 else 0.0
		points.append(Vector2(across * size.x, size.y - up * size.y))
	return points


## Abscissa of the mark of the displayed date; negative outside the history.
static func mark(time_ms: int, end_ms: int, width: float) -> float:
	if time_ms < 0 or time_ms > end_ms:
		return -1.0
	return float(time_ms) / end_ms * width if end_ms > 0 else 0.0
