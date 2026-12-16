extends RefCounted
## Shared local state for non-police NPCs that flee a gunshot, wait, then resume their own task.

const CALM_SECONDS := 15.0

var phase := "idle"
var remaining := 0.0


func start() -> void:
	phase = "fleeing"
	remaining = CALM_SECONDS


func reached_safety() -> void:
	if phase == "fleeing":
		phase = "waiting"


func advance(delta: float) -> bool:
	if phase != "waiting":
		return false
	remaining -= delta
	if remaining > 0.0:
		return false
	phase = "idle"
	return true


func active() -> bool:
	return phase != "idle"
