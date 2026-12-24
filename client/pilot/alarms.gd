extends RefCounted
## The proximity alarm (specs/noyau/interception.md, section 4): the level of what is near, 0 to 3,
## and the level of the alarm that sounds, which the player silences for the dangers of the moment.
## A danger that gets worse, or another one, sounds again.

const TRAFFIC := 1
const CAUTION := 2
const DANGER := 3

## The time a cause must be gone before it can sound again, in ms.
var hold_ms := 5000
var level := 0
## The level that sounds, 0 when there is nothing to hear.
var sounding := 0
var _causes: Dictionary[String, int] = {}
var _silenced: Dictionary[String, int] = {}
var _seen: Dictionary[String, int] = {}


## `causes`: the level of each contact on a conflicting course, by registration.
func take(causes: Dictionary[String, int], now_ms: int) -> void:
	_causes = causes
	level = 0
	sounding = 0
	for who: String in causes:
		_seen[who] = now_ms
		level = maxi(level, causes[who])
		if causes[who] > _silenced.get(who, 0):
			sounding = maxi(sounding, causes[who])
	for who: String in _seen.keys():
		if now_ms - _seen[who] > hold_ms:
			_seen.erase(who)
			_silenced.erase(who)


func acknowledge() -> void:
	for who: String in _causes:
		_silenced[who] = maxi(_causes[who], _silenced.get(who, 0))
	sounding = 0
