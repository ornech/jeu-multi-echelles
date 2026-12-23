extends RefCounted
## Amounts as the player reads them. An amount is an integer in the indivisible unit of its type;
## how many decimals that integer displays comes from the world's data (`data/catalogue/unite.json`,
## `specs/noyau/conservation.md`), never from this file.

## Sign of the credit: a C struck through where the dollar's S stands (U+20A1).
const CREDIT_SIGN := "\u20A1"
## Thousands are grouped by a non-breaking space, so an amount never wraps.
const GROUP_SEPARATOR := "\u00A0"
const DECIMAL_SEPARATOR := ","


## `milliemes` in credits, at the declared display scale, with the credit sign.
static func credit(milliemes: int, decimals: int) -> String:
	assert(decimals >= 0)
	var sign := "-" if milliemes < 0 else ""
	return sign + CREDIT_SIGN + _digits(absi(milliemes), decimals)


## `value` with its `decimals` decimals, thousands grouped. A whole amount shows none: after a grouped
## number, ",000" reads as three more digits.
static func _digits(value: int, decimals: int) -> String:
	var scale := 1
	for _i in decimals:
		scale *= 10
	var text := _grouped(value / scale)
	if value % scale != 0:
		text += DECIMAL_SEPARATOR + str(value % scale).pad_zeros(decimals)
	return text


static func _grouped(value: int) -> String:
	var digits := str(value)
	var out := ""
	for i in range(digits.length()):
		if i > 0 and (digits.length() - i) % 3 == 0:
			out += GROUP_SEPARATOR
		out += digits[i]
	return out
