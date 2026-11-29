extends RefCounted
## What the dashboard of a station or a vessel shows at the displayed date
## (specs/noyau/carte-tableau-de-bord.md, carte-vaisseaux-en-mouvement.md): a list
## of tiles. No display node here.
##
## A tile is {"key", "title", "measures": [measure], "rows": [row],
## "buttons": [button]}. A row is {"text", "alert", "fill"}, fill being the filled
## share of a capacity, negative without one. A button is {"key": the object it
## selects, empty if the map does not show it, "text", "jump": the world time it
## places the map at, negative for a button that selects}. A measure is {"name",
## "value", "delta", "low", "high", "curve": {"t_ms", "values", "lowest",
## "highest"}}.

const History := preload("res://scripts/history.gd")
const Loader := preload("res://scripts/history_loader.gd")
const Listing := preload("res://scripts/listing.gd")
const World := preload("res://scripts/world.gd")
const Traffic := preload("res://scripts/traffic.gd")

## A value is compared with the one seven days before.
const DELTA_MS := 7 * History.DAY_MS
const NO_FILL := -1.0
## What a vessel in flight lets see (carte-vaisseaux-en-mouvement.md, 4), the
## place at the centre of a body being shown for every object.
const FLIGHT_SIMPLIFICATIONS := [
	["simplification.bodies_not_avoided", "value.bodies_not_avoided"],
	["simplification.central_gravity_ignored", "value.central_gravity_ignored"],
	["simplification.constant_acceleration", "value.constant_acceleration"],
	["simplification.instant_docking", "value.instant_docking"],
	["simplification.surface_landing_ignored", "value.surface_landing_ignored"],
]


## The tiles of the selected object, from top to bottom; none without a subject.
static func tiles(state: RefCounted, texts: RefCounted) -> Array:
	var found := History.subject(state)
	if found.is_empty():
		return []
	var time := History.time_of(state, state.jd)
	var own: Array = _station(state, texts, found.id, time) if found.kind == "station" \
			else _vessel(state, texts, found.id, time)
	var list: Array = [own.pop_front()]
	if state.selected_fact >= 0:
		var lines := History.fact_lines(state, texts)
		list.append(_tile("fact", texts.text("group.fact"), [],
				lines.slice(1, -1).map(_row)))
	list.append_array(own)
	var notes: Dictionary = World.sections(state, texts)[1]
	var rows: Array = notes.rows.duplicate()
	if found.kind == "vessel":
		# The characteristics of the kernel count a module whatever its state.
		rows.append(["simplification.module_state_ignored",
				texts.text("value.module_state_ignored")])
		if state.followed().kind == "flying":
			for pair in FLIGHT_SIMPLIFICATIONS:
				rows.append([pair[0], texts.text(pair[1])])
	list.append(_tile("simplifications", texts.text(notes.title), [],
			rows.map(func(row: Array) -> Dictionary: return _row(
					texts.text("format.row", {"label": texts.text(row[0]), "value": row[1]})))))
	return list


## The last value at a time or before, and what it changed in seven days; "value"
## and "delta" are null when there is none.
static func reading(times: PackedInt64Array, values: PackedInt64Array, time_ms: int) -> Dictionary:
	var at := History.last_at(times, time_ms)
	var before := History.last_at(times, time_ms - DELTA_MS)
	var value: Variant = null if at < 0 else values[at]
	var delta: Variant = null
	if value != null and before >= 0:
		delta = value - values[before]
	return {"value": value, "delta": delta}


## A measure of a series: unit is the translation key of its format; counted
## values are whole, the others are thousandths.
static func _measure(state: RefCounted, texts: RefCounted, name_key: String,
		times: PackedInt64Array, values: PackedInt64Array, unit: String,
		counted := false) -> Dictionary:
	var time := History.time_of(state, state.jd)
	var number := func(value: int) -> String:
		return texts.text(unit, {"value":
				History.whole(value) if counted else History.thousandths(value)})
	var lowest := 0
	var highest := 0
	if not values.is_empty():
		lowest = values[0]
		highest = values[0]
		for value in values:
			lowest = mini(lowest, value)
			highest = maxi(highest, value)
	var shown := ""
	var change := ""
	if not History.covers(state.history, time):
		shown = texts.text("value.outside_history")
	else:
		var found := reading(times, values, time)
		shown = texts.text("dashboard.no_value") if found.value == null \
				else number.call(found.value)
		if found.delta != null:
			if found.delta == 0:
				change = texts.text("dashboard.delta_same")
			else:
				change = texts.text(
						"dashboard.delta_up" if found.delta > 0 else "dashboard.delta_down",
						{"value": number.call(absi(found.delta))})
	return {
		"name": texts.text(name_key), "value": shown, "delta": change,
		"low": texts.text("dashboard.low", {"value": number.call(lowest)}),
		"high": texts.text("dashboard.high", {"value": number.call(highest)}),
		"curve": {"t_ms": times, "values": values, "lowest": lowest, "highest": highest},
	}


static func _station(state: RefCounted, texts: RefCounted, station: int, time: int) -> Array:
	var history: Dictionary = state.history
	var entry: Dictionary = state.world.entries[state.selected_object]
	var list: Array = [_tile("header", entry.name, [], [_row(texts.text("dashboard.body",
			{"body": Listing.display_name(state.model, texts, entry.body)}))])]
	var account: Dictionary = history.accounts.get(station, {})
	if not account.is_empty():
		list.append(_tile("account", texts.text("dashboard.account"), [_measure(state, texts,
				"dashboard.balance", account.t_ms, account.balance, "format.unit_cr")]))
	var residents: Dictionary = history.residents.get(station, {})
	for category in residents:
		var series: Dictionary = residents[category]
		var designation: String = history.categories[category]
		list.append(_tile("residents:%d" % category, texts.text("dashboard.population",
				{"category": History.label(texts, designation, designation)}), [
			_measure(state, texts, "dashboard.adults", series.t_ms, series.adults,
					"format.unit_people", true),
			_measure(state, texts, "dashboard.children", series.t_ms, series.children,
					"format.unit_people", true),
		]))
	var markets: Dictionary = history.markets.get(station, {})
	for good in markets:
		var series: Dictionary = markets[good]
		var designation: String = history.goods[good]
		var rows: Array = []
		if History.covers(history, time):
			var unmet: Variant = reading(series.t_ms, series.unmet, time).value
			if unmet != null and unmet != 0:
				rows.append(_row(texts.text("dashboard.unmet",
						{"value": History.thousandths(unmet)}), true))
		list.append(_tile("good:%d" % good, History.label(texts, designation, designation), [
			_measure(state, texts, "dashboard.stock", series.t_ms, series.stock,
					"format.unit_t"),
			_measure(state, texts, "dashboard.price", series.t_ms, series.price,
					"format.unit_cr_kg"),
		], rows))
	list.append(_docked(state, texts, station, time))
	return list


## The vessels moored at a station at a time.
static func _docked(state: RefCounted, texts: RefCounted, station: int, time: int) -> Dictionary:
	var buttons: Array = []
	var rows: Array = []
	if not History.covers(state.history, time):
		rows.append(_row(texts.text("value.outside_history")))
	else:
		for id in state.history.vessels:
			var vessel: Dictionary = state.history.vessels[id]
			var at := History.last_at(vessel.series.t_ms, time)
			if at >= 0 and vessel.series.station[at] == station:
				buttons.append(_button(state, "vessel:%d" % id, vessel.name))
		if buttons.is_empty():
			rows.append(_row(texts.text("dashboard.none_docked")))
	return _tile("docked", texts.text("dashboard.docked"), [], rows, buttons)


static func _vessel(state: RefCounted, texts: RefCounted, id: int, time: int) -> Array:
	var history: Dictionary = state.history
	var vessel: Dictionary = history.vessels[id]
	var series: Dictionary = vessel.series
	var inside := History.covers(history, time)
	var at := History.last_at(series.t_ms, time) if inside else -1
	var outside: String = "" if inside else texts.text("value.outside_history")

	var designation: String = history.vessel_classes.get(vessel.vessel_class, vessel.vessel_class)
	var rows: Array = [
		_row(texts.text("dashboard.identity", {"registration": vessel.registration,
				"vessel_class": History.label(texts, designation, vessel.vessel_class)})),
		_row(texts.text("dashboard.owner_unknown") if vessel.owner.is_empty()
				else texts.text("dashboard.owner", {"owner": vessel.owner})),
		_row(texts.text("dashboard.flag",
				{"flag": History.label(texts, "flag." + vessel.flag, vessel.flag)})),
	]
	var buttons: Array = []
	var situation := Traffic.situation(history, id, time)
	if not inside:
		rows.append(_row(outside))
	elif at < 0:
		rows.append(_row(texts.text("dashboard.no_value")))
	elif series.station[at] == Loader.NONE:
		match situation.kind:
			"flying":
				rows.append(_row(texts.text("dashboard.in_flight")))
			"arrived":
				rows.append(_row(texts.text("dashboard.arrived",
						{"station": History.station_name(history, situation.station)})))
			"adrift":
				rows.append(_row(texts.text("dashboard.adrift"), true))
			_:
				rows.append(_row(texts.text("dashboard.not_docked")))
	else:
		var station: int = series.station[at]
		buttons.append(_button(state, "station:%d" % station, texts.text("dashboard.moored_at",
				{"station": History.station_name(history, station)})))
	var list: Array = [_tile("header", vessel.name, [], rows, buttons)]
	if situation.kind == "flying":
		list.append(_flight(state, texts, situation.flight, time))
	list.append(_steps(state, texts, vessel, time))

	var times := PackedInt64Array()
	var fuel := PackedInt64Array()
	for index in series.t_ms.size():
		if series.fuel[index] != Loader.NONE:
			times.append(series.t_ms[index])
			fuel.append(series.fuel[index])
	if not times.is_empty():
		var capacity: Array = []
		if vessel.tank_capacity > 0:
			var held: Variant = reading(times, fuel, time).value if inside else null
			capacity.append(_row(texts.text("dashboard.capacity",
					{"value": History.thousandths(vessel.tank_capacity)}), false,
					NO_FILL if held == null else float(held) / vessel.tank_capacity))
		list.append(_tile("fuel", texts.text("dashboard.fuel"), [_measure(state, texts,
				"dashboard.on_board", times, fuel, "format.unit_t")], capacity))

	if not series.containers.is_empty() and not series.containers[0].is_empty():
		var boxes: Array = []
		if not inside or at < 0:
			boxes.append(_row(outside if not inside else texts.text("dashboard.no_value")))
		else:
			var number := 0
			for container in series.containers[at]:
				number += 1
				boxes.append(_container(history, texts, vessel, container, number))
		list.append(_tile("cargo", texts.text("dashboard.cargo"), [], boxes))

	var characteristics: Array = []
	for each in vessel.characteristics:
		var property: Dictionary = history.properties.get(each.property,
				{"designation": each.property, "unit": ""})
		characteristics.append(_row(texts.text("dashboard.characteristic", {
			"name": History.label(texts, property.designation, each.property),
			"value": History.whole(each.value),
			"unit": History.label(texts, property.unit, property.unit),
		})))
	list.append(_tile("characteristics", texts.text("dashboard.characteristics"), [],
			characteristics))

	var systems: Array = []
	for system in vessel.systems:
		systems.append(_system(state, texts, system))
	list.append(_tile("systems", texts.text("dashboard.systems"), [], systems))
	return list


## The flight under way at a time.
static func _flight(state: RefCounted, texts: RefCounted, flight: Dictionary,
		time: int) -> Dictionary:
	var history: Dictionary = state.history
	var at := Traffic.motion(flight, time)
	var speed := Vector2(at[2], at[3]).length()
	var left := History.date_and_time(state, flight.departure)
	var rows: Array = [
		_row(texts.text("dashboard.flight_from", {
			"station": History.station_name(history, flight.origin),
			"date": left[0], "time": left[1],
		})),
		_row(texts.text("dashboard.speed",
				{"value": History.thousandths(roundi(speed / History.THOUSAND))})),
	]
	var moments: Array = []
	# A vessel that runs dry first never switches.
	if flight.switch <= flight.end:
		moments.append(["dashboard.switch", flight.switch])
	moments.append(["dashboard.failure" if flight.dry else "dashboard.arrival", flight.end])
	for moment in moments:
		var when := History.date_and_time(state, moment[1])
		rows.append(_row(texts.text(moment[0], {"date": when[0], "time": when[1]}),
				moment[0] == "dashboard.failure"))
	var across: float = flight.to[0] - at[0]
	var up: float = flight.to[1] - at[1]
	rows.append(_row(texts.text("dashboard.straight_distance", {
		"value": History.whole(roundi(sqrt(across * across + up * up) / History.THOUSAND)),
	})))
	return _tile("flight", texts.text("dashboard.flight"), [], rows, [_button(state,
			"station:%d" % flight.destination, texts.text("dashboard.flight_to",
			{"station": History.station_name(history, flight.destination)}))])


## The last call steps of a vessel at a time or before, the newest first, and the
## buttons to the departures around it.
static func _steps(state: RefCounted, texts: RefCounted, vessel: Dictionary,
		time: int) -> Dictionary:
	var rows: Array = []
	if not History.covers(state.history, time):
		rows.append(_row(texts.text("value.outside_history")))
	else:
		var last := History.last_at(vessel.step_times, time)
		var count: int = state.settings.dashboard.step_count
		for index in range(last, maxi(last - count, -1), -1):
			rows.append(_row(_step_text(state, texts, vessel.step_facts[index])))
		if rows.is_empty():
			rows.append(_row(texts.text("dashboard.no_step")))
	rows.append(_row(texts.text("dashboard.docking_note")))
	var buttons: Array = []
	for side in [["ui.previous_departure", -1], ["ui.next_departure", 1]]:
		buttons.append({"key": "", "text": texts.text(side[0]),
				"jump": History.departure(vessel, time, side[1])})
	return _tile("steps", texts.text("dashboard.steps"), [], rows, buttons)


## When, what, where, and the good and quantity a step has.
static func _step_text(state: RefCounted, texts: RefCounted, index: int) -> String:
	var fact: Dictionary = state.history.facts[index]
	var step: Dictionary = fact.step
	var when := History.date_and_time(state, fact.t_ms)
	var parts: Array[String] = [when[0] + " " + when[1], texts.text("step." + step.kind)]
	if step.station != Loader.NONE:
		parts.append(History.station_name(state.history, step.station))
	if step.good != Loader.NONE:
		var designation: String = state.history.goods[step.good]
		parts.append(History.label(texts, designation, designation))
	if step.quantity != Loader.NONE:
		parts.append(texts.text("format.unit_t",
				{"value": History.thousandths(step.quantity)}))
	var line: String = parts[0]
	for part in parts.slice(1):
		line = texts.text("format.step_parts", {"first": line, "next": part})
	return line


static func _container(history: Dictionary, texts: RefCounted, vessel: Dictionary,
		container: Dictionary, number: int) -> Dictionary:
	var capacity: int = vessel.container_capacity
	var fill := NO_FILL if capacity <= 0 else float(container.quantity) / capacity
	if container.good == Loader.NONE:
		return _row(texts.text("dashboard.container_empty", {"number": number}), false, fill)
	var designation: String = history.goods[container.good]
	return _row(texts.text("dashboard.container", {
		"number": number, "good": History.label(texts, designation, designation),
		"quantity": History.thousandths(container.quantity),
		"capacity": texts.text("dashboard.no_value") if capacity <= 0
				else History.thousandths(capacity),
		"station": History.station_name(history, container.owner),
	}), false, fill)


## The modules of a system, the same models in the same state counted together; a
## state other than the nominal one is set apart.
static func _system(state: RefCounted, texts: RefCounted, system: Dictionary) -> Dictionary:
	var counts := {}
	var alert := false
	for module in system.modules:
		var key := [module.model, module.state]
		counts[key] = counts.get(key, 0) + 1
		alert = alert or module.state != state.settings.dashboard.nominal_state
	var parts: Array[String] = []
	for key in counts:
		var designation: String = state.history.models.get(key[0], key[0])
		parts.append(texts.text("dashboard.module", {
			"count": counts[key],
			"model": History.label(texts, designation, key[0]),
			"state": History.label(texts, "state." + key[1], key[1]),
		}))
	return _row(texts.text("format.row", {
		"label": History.label(texts, "system_category." + system.category, system.category),
		"value": ", ".join(parts),
	}), alert)


static func _tile(key: String, title: String, measures: Array = [], rows: Array = [],
		buttons: Array = []) -> Dictionary:
	return {"key": key, "title": title, "measures": measures, "rows": rows, "buttons": buttons}


static func _row(text: String, alert := false, fill := NO_FILL) -> Dictionary:
	return {"text": text, "alert": alert, "fill": fill}


static func _button(state: RefCounted, key: String, text: String) -> Dictionary:
	return {"key": key if state.world.entries.has(key) else "", "text": text,
			"jump": Loader.NONE}
