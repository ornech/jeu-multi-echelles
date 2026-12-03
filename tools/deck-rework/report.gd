extends RefCounted
## Throwaway mock-up: what the other crew member says of the flight and of the alerts aboard. It
## reads the same history and the same alerts as the cockpit; the wording is the mock-up's own.

const FlightData := preload("res://mfd/flight_data.gd")
const Events := preload("res://sound/events.gd")
const BoardState := preload("res://mfd/board_state.gd")


## The phase of the flight at a time, in one sentence.
static func phase(events: Events, vessel: Dictionary, now: float) -> String:
	if events == null:
		return "Pas de données de vol."
	var index := FlightData.flight_index(vessel, int(now))
	if index < 0:
		return "Moteurs coupés, en attente du premier départ."
	var flight: Dictionary = vessel.vols[index]
	var cutoff := float(flight.fin_ms)
	if now >= cutoff:
		if flight.panne:
			return "Panne sèche, moteurs coupés."
		var next := events.next_after(now)
		if next.is_empty():
			return "Moteurs coupés, aucun départ prévu."
		return "Moteurs coupés, prochain départ dans %s." % _span(next.t_ms - now)
	var flip := float(flight.bascule_ms)
	if flip >= cutoff:
		return "Vaisseau en poussée, arrêt des moteurs dans %s." % _span(cutoff - now)
	if now < flip:
		return "Vaisseau en accélération, renversement dans %s." % _span(flip - now)
	var approach := events.between(flip, cutoff).filter(func(moment: Dictionary) -> bool:
		return moment.kind == "approach")
	if not approach.is_empty() and now < approach[0].t_ms:
		return "Vaisseau en freinage, approche dans %s." % _span(approach[0].t_ms - now)
	var stage := "en approche" if not approach.is_empty() else "en freinage"
	return "Vaisseau %s, arrêt des moteurs dans %s." % [stage, _span(cutoff - now)]


## What there is to report from the alerts aboard, in one sentence; `more` comes first.
static func remarks(board: BoardState, vessel: Dictionary, now: float, more: Array = []) -> String:
	var found: Array = board.alerts(vessel, int(now)) if not vessel.is_empty() else []
	var texts: Array = more + found.map(func(alert: Array) -> String: return alert[1])
	if texts.is_empty():
		return "Rien à signaler."
	return "À signaler : %s." % ", ".join(PackedStringArray(texts))


## A duration in words: hours and minutes, or seconds under a minute.
static func _span(ms: float) -> String:
	var seconds := int(ms / 1000.0)
	if seconds < 60:
		return "%d s" % seconds
	var minutes := seconds / 60
	if minutes < 60:
		return "%d min" % minutes
	if minutes < 48 * 60:
		return "%d h %02d" % [minutes / 60, minutes % 60]
	return "%d jours" % (minutes / 1440)
