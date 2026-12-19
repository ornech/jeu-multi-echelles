extends Label
## Time read on a carried watch: shown while a carried item has the client function `lire_heure`.

const READ_TIME := "lire_heure"
const MS_PER_MINUTE := 60_000
const MINUTES_PER_DAY := 1_440

var texts: RefCounted


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	hide()


## Takes one `aboard` message: the world time and the functions of the carried items.
func receive(message: Dictionary) -> void:
	var functions: Array = message.get("me", {}).get("functions", [])
	visible = functions.has(READ_TIME)
	if visible:
		text = texts.text("item.function.read_time",
			{"time": reading(int(message.get("world_time_ms", 0)))})


## Hours and minutes of the day at `world_time_ms`, tick 0 being midnight.
static func reading(world_time_ms: int) -> String:
	var minutes := (world_time_ms / MS_PER_MINUTE) % MINUTES_PER_DAY
	return "%02d:%02d" % [minutes / 60, minutes % 60]
