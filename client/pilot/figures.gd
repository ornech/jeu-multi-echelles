extends RefCounted
## The one way the cockpit writes numbers (specs/noyau/mfd-pilote.md, 3.2): a decimal comma, digits
## in threes, one form for each quantity whatever the page.

## A tick of the world, as the deadlines of the contracts count them.
const TICK_MS := 60000.0
## Below, a distance keeps one decimal.
const NEAR_KM := 100.0
## Below, a speed is told to the metre per second.
const NEAR_KM_S := 100.0
## From here on, a mass is told in tonnes.
const HEAVY_KG := 100000.0


## `value` with `places` decimals; `signed`: a plus before what is above zero.
static func decimal(value: float, places: int, signed := false) -> String:
	var written := String.num(absf(value), places).pad_decimals(places)
	var parts := written.split(".")
	var digits := parts[0]
	for cut in range(digits.length() - 3, 0, -3):
		digits = digits.insert(cut, " ")
	if places > 0:
		digits += "," + parts[1]
	if written.to_float() == 0.0:
		return digits
	return "−" + digits if value < 0.0 else "+" + digits if signed else digits


static func whole(value: float, signed := false) -> String:
	return decimal(value, 0, signed)


## One decimal, none when it is zero: ×2, ×1,5.
static func short(value: float) -> String:
	return decimal(value, 1).trim_suffix(",0")


static func kilometres(texts: RefCounted, metres: float) -> String:
	var km := metres / 1000.0
	return texts.text("client.mfd.unit.km", {"v": decimal(km, 1 if absf(km) < NEAR_KM else 0)})


static func speed(texts: RefCounted, metres_per_second: float) -> String:
	var km_s := metres_per_second / 1000.0
	return texts.text("client.mfd.unit.km_s",
			{"v": decimal(km_s, 3 if absf(km_s) < NEAR_KM_S else 1)})


static func mass(texts: RefCounted, kilograms: float, signed := false) -> String:
	if absf(kilograms) >= HEAVY_KG:
		return texts.text("client.mfd.unit.t_value", {"v": decimal(kilograms / 1000.0, 1, signed)})
	return texts.text("client.mfd.unit.kg_value", {"v": whole(kilograms, signed)})


## A world time as day and hour.
static func clock(texts: RefCounted, at_ms: float) -> String:
	var seconds := int(maxf(at_ms, 0.0) / 1000.0)
	return texts.text("client.pilot.clock", {"day": seconds / 86400,
			"time": "%02d:%02d:%02d" % [seconds / 3600 % 24, seconds / 60 % 60, seconds % 60]})


## The deadline of a contract as day and hour.
static func due(texts: RefCounted, tick: float) -> String:
	return clock(texts, tick * TICK_MS)
