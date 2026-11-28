extends RefCounted
## What the map reads in a history: times, filtered facts, numbers and curves. No
## display node here.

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


## The selected station or vessel the history knows, as {"kind", "id"}; empty
## otherwise.
static func subject(state: RefCounted) -> Dictionary:
	if state.history.is_empty() or state.selected_object.is_empty():
		return {}
	var kind: String = state.selected_object.get_slice(":", 0)
	var id := int(state.selected_object.get_slice(":", 1))
	var known: Dictionary = state.history.get("%ss" % kind, {})
	return {"kind": kind, "id": id} if known.has(id) else {}


## Indexes of the facts of the shown categories between two world times, both
## included, in their order; with a subject, of its facts only.
static func filtered(history: Dictionary, hidden: Dictionary, from_ms: int, to_ms: int,
		only := {}) -> PackedInt32Array:
	var found := PackedInt32Array()
	for index in history.facts.size():
		var fact: Dictionary = history.facts[index]
		if not hidden.has(fact.category) and fact.t_ms >= from_ms and fact.t_ms <= to_ms \
				and (only.is_empty() or fact[only.kind] == only.id):
			found.append(index)
	return found


## The departure of a vessel nearest to a time, strictly before it (-1) or after
## it (1); NONE without one.
static func departure(vessel: Dictionary, time_ms: int, side: int) -> int:
	var times: PackedInt64Array = vessel.departures
	var at := times.bsearch(time_ms) - 1 if side < 0 else times.bsearch(time_ms, false)
	return times[at] if at >= 0 and at < times.size() else Loader.NONE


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


## Corners of a curve in a drawing of the given size: time across the whole
## history, values between the lowest and the highest; a constant curve runs at
## mid height. As the value shown at a date, each value holds until the next one,
## the last one until the end of the history: two corners by value.
static func shape(curve: Dictionary, end_ms: int, size: Vector2) -> PackedVector2Array:
	var points := PackedVector2Array()
	var spread: float = curve.highest - curve.lowest
	for index in curve.t_ms.size():
		var until: int = curve.t_ms[index + 1] if index + 1 < curve.t_ms.size() else end_ms
		var up: float = (curve.values[index] - curve.lowest) / spread if spread > 0.0 else 0.5
		for time in [curve.t_ms[index], until]:
			var across: float = float(time) / end_ms if end_ms > 0 else 0.0
			points.append(Vector2(across * size.x, size.y - up * size.y))
	return points


## Abscissa of the mark of the displayed date; negative outside the history.
static func mark(time_ms: int, end_ms: int, width: float) -> float:
	if time_ms < 0 or time_ms > end_ms:
		return -1.0
	return float(time_ms) / end_ms * width if end_ms > 0 else 0.0
