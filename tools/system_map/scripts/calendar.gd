extends RefCounted
## Proleptic Gregorian dates, years 0000 to 9999, at 00:00 TDB.
## A date is {"year", "month", "day"}.

const MONTH_DAYS := [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]


## Returns an empty dictionary when the text is not a valid YYYY-MM-DD date.
static func parse(text: String) -> Dictionary:
	var pattern := RegEx.create_from_string("^([0-9]{4})-([0-9]{2})-([0-9]{2})$")
	var found := pattern.search(text.strip_edges())
	if found == null:
		return {}
	var year := found.get_string(1).to_int()
	var month := found.get_string(2).to_int()
	var day := found.get_string(3).to_int()
	if month < 1 or month > 12 or day < 1 or day > days_in_month(year, month):
		return {}
	return {"year": year, "month": month, "day": day}


static func format(date: Dictionary) -> String:
	return "%04d-%02d-%02d" % [date.year, date.month, date.day]


static func days_in_month(year: int, month: int) -> int:
	var leap := year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
	return 29 if month == 2 and leap else MONTH_DAYS[month - 1]


## Julian day at 00:00 of the date.
static func to_jd(date: Dictionary) -> float:
	var a: int = (14 - date.month) / 12
	var y: int = date.year + 4800 - a
	var m: int = date.month + 12 * a - 3
	var number: int = date.day + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
	return number - 0.5


## Date containing the Julian day.
static func from_jd(jd: float) -> Dictionary:
	var a := floori(jd + 0.5) + 32044
	var b := (4 * a + 3) / 146097
	var c := a - 146097 * b / 4
	var d := (4 * c + 3) / 1461
	var e := c - 1461 * d / 4
	var m := (5 * e + 2) / 153
	return {
		"year": 100 * b + d - 4800 + m / 10,
		"month": m + 3 - 12 * (m / 10),
		"day": e - (153 * m + 2) / 5 + 1,
	}


## Moves by days, months or years. A day missing in the target month becomes its
## last day. A step leaving the supported years changes nothing.
static func step(jd: float, unit: String, amount: int) -> float:
	if unit == "day":
		var moved := jd + amount
		var year: int = from_jd(moved).year
		return moved if year >= 0 and year <= 9999 else jd
	var date := from_jd(jd)
	var months: int = date.year * 12 + date.month - 1 + amount * (12 if unit == "year" else 1)
	if months < 0 or months >= 10000 * 12:
		return jd
	var target := {"year": months / 12, "month": months % 12 + 1, "day": 1}
	target.day = mini(date.day, days_in_month(target.year, target.month))
	return to_jd(target)
