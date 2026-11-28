extends RefCounted
## Proleptic Gregorian dates, years 0000 to 9999, and times of day, TDB.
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


## Whole minutes from 00:00 of Julian day origin_jd; negative before it.
static func minutes_since(origin_jd: float, jd: float) -> int:
	# The margin absorbs the rounding of a Julian day on an exact minute.
	return floori((jd - origin_jd) * 1440.0 + 0.001)


## Hours and minutes of the Julian day.
static func clock(jd: float) -> String:
	var minute := posmod(minutes_since(-0.5, jd), 1440)
	return "%02d:%02d" % [minute / 60, minute % 60]
