extends RefCounted
## Distances shown by the map.

const Orbit := preload("res://scripts/orbit.gd")


## Between the centres of two bodies at the displayed date, in km.
static func between(state: RefCounted, first: String, second: String) -> float:
	var a := Orbit.position(state.model, first, state.jd)
	var b := Orbit.position(state.model, second, state.jd)
	var x := a[0] - b[0]
	var y := a[1] - b[1]
	var z := a[2] - b[2]
	return sqrt(x * x + y * y + z * z)


## "au (6 significant digits) — km (integer)".
static func text(state: RefCounted, texts: RefCounted, km: float) -> String:
	return texts.text("format.distance", {
		"au": significant(km / state.model.au_km, 6), "km": "%d" % roundi(km)})


static func significant(value: float, digits: int) -> String:
	if value == 0.0:
		return "%.*f" % [digits - 1, 0.0]
	var scale := pow(10.0, digits - 1 - _exponent(value))
	var rounded := roundf(value * scale) / scale
	return "%.*f" % [maxi(digits - 1 - _exponent(rounded), 0), rounded]


static func _exponent(value: float) -> int:
	var magnitude := absf(value)
	var exponent := floori(log(magnitude) / log(10.0))
	if magnitude >= pow(10.0, exponent + 1):
		return exponent + 1
	if magnitude < pow(10.0, exponent):
		return exponent - 1
	return exponent


## Whole digits grouped by three; a number below one as written.
static func grouped(number: float) -> String:
	if number < 1.0:
		return String.num(number, 6)
	var digits := str(roundi(number))
	for at in range(digits.length() - 3, 0, -3):
		digits = digits.insert(at, " ")
	return digits
