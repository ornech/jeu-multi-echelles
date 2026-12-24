extends RefCounted
## The course of a jump as it is shown, from the `jump` window of the `pilot` messages: the cockpit
## and the view of the deck play the same one.

const Hyperspace := preload("res://pilot/hyperspace.gd")

## The window of the last jump seen: kept to play the emergence once the vessel is out of it.
var _window: Dictionary = {}
## The jump of that window has placed the vessel: its emergence plays.
var _emerged := true


## The phase and progress at the world time `time`; `window` is empty outside a jump.
func at(window: Dictionary, time: float, rate: float, durations: Dictionary) -> Array:
	if not window.is_empty():
		_window = window.duplicate()
		_emerged = false
		# The veil holds until the message that places the vessel at the end of the jump.
		time = minf(time, float(window.get("emerges_ms", 0)) - 1.0)
	elif not _emerged:
		_emerged = true
		_window.emerges_ms = maxf(float(_window.get("emerges_ms", 0)), time)
	var shown := Hyperspace.phase_at(_window, time, rate, durations)
	if shown[0] == Hyperspace.OFF and window.is_empty():
		_window = {}
	return shown
