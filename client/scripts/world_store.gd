extends "res://pilot/sky_state.gd"
## Client-side store of server projections. It keeps the last valid projection when access is
## temporarily unavailable and gives continuous projections their previous revision for display
## reconciliation. The store does not invent world data.

signal projection_updated(domain: String)

var projections: Dictionary = {}
var previous_projections: Dictionary = {}
var projection_status: Dictionary = {}
var projection_revisions: Dictionary = {}


func take_sky(message: Dictionary) -> void:
	super.take_sky(message)
	_store("sky", message, true)


func take_pilot(message: Dictionary, now_ms: int) -> void:
	var available: bool = message.get("state", "") == "on"
	if available:
		if projections.has("pilot"):
			previous_projections["pilot"] = projections["pilot"]
		projections["pilot"] = message.duplicate(true)
		super.take_pilot(message, now_ms)
		_store_status("pilot", message, true)
	else:
		_store_status("pilot", message, false)


func take_radar(message: Dictionary) -> void:
	var available: bool = message.get("state", "") == "on"
	if available:
		if projections.has("radar"):
			previous_projections["radar"] = projections["radar"]
		projections["radar"] = message.duplicate(true)
		_store_status("radar", message, true)
	else:
		_store_status("radar", message, false)


func take_systems(message: Dictionary, now_ms: int) -> void:
	var available: bool = message.get("state", "") == "on"
	if available:
		if projections.has("systems"):
			previous_projections["systems"] = projections["systems"]
		projections["systems"] = message.duplicate(true)
		super.take_pilot(message, now_ms)
		_store_status("systems", message, true)
	else:
		_store_status("systems", message, false)


func projection(domain: String) -> Dictionary:
	return projections.get(domain, {})


## The latest operational vessel projection. `pilot` is a compatibility fallback until every
## server and fixture sends `systems`.
func operational(subject := "") -> Dictionary:
	if not subject.is_empty() and projections.has(subject):
		return projections[subject]
	var systems := projection("systems")
	return systems if not systems.is_empty() else pilot


func previous(domain: String) -> Dictionary:
	return previous_projections.get(domain, {})


func status(domain: String) -> String:
	return str(projection_status.get(domain, "missing"))


func revision(domain: String) -> int:
	return int(projection_revisions.get(domain, 0))


func _store(domain: String, message: Dictionary, available: bool) -> void:
	projections[domain] = message.duplicate(true)
	_store_status(domain, message, available)


func _store_status(domain: String, message: Dictionary, available: bool) -> void:
	projection_status[domain] = "available" if available else "unavailable"
	var incoming := int(message.get("revision", message.get("tick", 0)))
	if incoming > revision(domain):
		projection_revisions[domain] = incoming
	projection_updated.emit(domain)
