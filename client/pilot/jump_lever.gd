extends Control
## The jump lever of the cockpit (specs/noyau/saut-et-emergence.md): it fires the jump to the
## destination of the vessel, the one its engines go to as well. The lamp tells what holds the jump
## back, then PRÊT, and TIRER fires it. The lamp follows the last values pushed; the kernel alone
## decides, at the order, and its refusal shows until the state changes. It lies on the dashboard:
## the destination above the key and the lamp.

## TIRER pressed while lit: the jump to the station `to`, at the overdrive `overdrive_pct`, or to a
## body and the orbit to take around it, {altitude_m, retrograde} (specs/noyau/mise-en-orbite.md).
signal fire_asked(to: String, overdrive_pct: int, orbit: Dictionary)

const Figures := preload("res://pilot/figures.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")
const READY := "ready"
const NO_TARGET := "no_target"
## What `jump_hold` says of a vessel that only has to brake first.
const TOO_FAST := "departure.too_fast"
## What `jump_hold` says of a body or a station across the line to the destination.
const OBSTRUCTED := "departure.obstructed"
const TOO_CLOSE := "departure.too_close"
## At a berth, before DÉPART.
const MOORED := "moored"
## Something else holds the jump back: `jump_hold` of the vessel says what.
const HELD := "held"
## TIRER brakes the vessel first, then the jump starts by itself.
const BRAKES_FIRST := "brakes_first"
## That braking is under way.
const BRAKING := "braking"
const RESERVE_NEVER := "reserve_too_low"
const CHARGING := "charging"

var texts: RefCounted
## The destination of the vessel and its distance, as the kernel last gave them, and the overdrive, in
## percent: the jump burns the distance times the overdrive (specs/noyau/saut-et-emergence.md, rule 3).
var target := ""
var distance_m := 0.0
var overdrive_pct := 100
## The orbit to take at the emergence; empty for a station, or for the one a body opens with.
var orbit: Dictionary = {}
## The jump as PLAN set it, {to, overdrive_pct, orbit}: it holds for that destination only.
var _tuning: Dictionary = {}
## The state the lamp shows, one of the constants above.
var state := NO_TARGET
var _title := Label.new()
var _target_label := Label.new()
var _lamp := Label.new()
var _fire: Button
## The reason of the last refusal of the kernel, told by PLAN; the lamp says REFUSÉ until its state
## changes.
var _refusal := ""
## The vessel of the last pilot message, for the charge shown.
var _vessel: Dictionary = {}
## The flight under way, empty without one.
var _flight: Dictionary = {}
## TIRER pressed, the kernel has not answered yet.
var _asked := false

func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	_title.text = texts.text("client.pilot.jump.title")
	_title.add_theme_color_override("font_color", Color("#7f9aab"))
	_target_label.add_theme_color_override("font_color", Color("#b7c8d1"))
	for label: Label in [_title, _target_label, _lamp]:
		label.clip_text = true
		label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		add_child(label)
	_lamp.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	# A long name of an obstacle; PLAN writes it whole.
	_lamp.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_fire = PanelButton.make(self, texts.text("client.pilot.jump.fire"), _fired)
	_show()


## Lays the lever out in its width, `zoom` times the size it has in a window 900 pixels high.
func place(zoom: float) -> void:
	for label: Label in [_title, _target_label, _lamp]:
		label.add_theme_font_size_override("font_size", roundi(PanelButton.FONT_SIZE * zoom))
	var line := 24.0 * zoom
	var head := 60.0 * zoom
	_title.position = Vector2.ZERO
	_title.size = Vector2(head, line)
	_target_label.position = Vector2(head, 0.0)
	_target_label.size = Vector2(size.x - head, line)
	PanelButton.fit(_fire, zoom)
	_fire.position = Vector2(0.0, line + 6.0 * zoom)
	var x := _fire.size.x + 6.0 * zoom
	_lamp.position = Vector2(x, line + 6.0 * zoom)
	_lamp.size = Vector2(size.x - x, PanelButton.KEY.y * zoom)


## The overdrive and the orbit PLAN sets for the destination `to`.
func tune(to: String, overdrive: int, around: Dictionary) -> void:
	_tuning = {"to": to, "overdrive_pct": overdrive, "orbit": around}
	_refusal = ""
	_asked = false
	follow(_vessel, _flight)


## The destination and the lamp from the vessel of the last pilot message and its flight under way.
func follow(vessel: Dictionary, flight: Dictionary) -> void:
	_vessel = vessel
	_flight = flight
	var bound: Dictionary = vessel.get("destination", {}) \
			if (vessel.get("jump", {}) as Dictionary).is_empty() else {}
	target = str(bound.get("name", ""))
	distance_m = float(bound.get("length_m", 0))
	var tuned: bool = not target.is_empty() and _tuning.get("to", "") == target
	overdrive_pct = _tuning.overdrive_pct if tuned else 100
	orbit = _tuning.orbit if tuned else {}
	var now := lamp(vessel, flight, target, _need())
	if now != state:
		_refusal = ""
	state = now
	_show()


## The reserve the jump burns, in metres.
func _need() -> float:
	return distance_m * overdrive_pct / 100.0


## The answer of the kernel to the jump: a refusal is shown.
func result(answer: Dictionary) -> void:
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		_refusal = ""
	else:
		_refusal = str(answer.get("reason", "client.feed_failed"))
	_asked = false
	_show()


## The state of the lamp, from the values the server pushed and the reserve the jump burns.
static func lamp(vessel: Dictionary, flight: Dictionary, to: String, distance: float) -> String:
	var berth: Variant = vessel.get("berth")
	if berth != null and not str(berth).is_empty():
		return MOORED
	if to.is_empty():
		return NO_TARGET
	if bool(flight.get("braking", false)):
		return BRAKING
	var hold := _hold(vessel)
	if not hold.is_empty() and hold != TOO_FAST:
		return HELD
	if float(vessel.get("jump_reserve_capacity_m", 0)) < distance:
		return RESERVE_NEVER
	if float(vessel.get("jump_reserve_m", 0)) < distance:
		return CHARGING
	return BRAKES_FIRST if hold == TOO_FAST else READY


## Why the kernel would refuse any jump, empty when nothing holds the vessel back.
static func _hold(vessel: Dictionary) -> String:
	var hold: Variant = vessel.get("jump_hold")
	return "" if hold == null else str(hold)


## The name of what stands across the line, in capitals as the rest of the lamp.
func _obstacle() -> String:
	var bound: Dictionary = _vessel.get("destination", {})
	return texts.place(str(bound.get("obstacle", ""))).to_upper()


## The share of the reserve charged, in percent.
static func charge(vessel: Dictionary) -> int:
	var capacity := float(vessel.get("jump_reserve_capacity_m", 0))
	return floori(clampf(float(vessel.get("jump_reserve_m", 0)) / capacity, 0.0, 1.0) * 100.0) \
			if capacity > 0.0 else 0


## Whether TIRER fires: ready, or ready after a braking of its own.
func can_fire() -> bool:
	return not _asked and (state == READY or state == BRAKES_FIRST)


func _fired() -> void:
	if not can_fire():
		return
	_asked = true
	_refusal = ""
	_show()
	fire_asked.emit(target, overdrive_pct, orbit)


func _show() -> void:
	_target_label.text = texts.text("client.pilot.jump.target", {"name": texts.place(target),
			"v": Figures.short(overdrive_pct / 100.0)}) \
			if not target.is_empty() else texts.text("client.pilot.jump.no_target")
	var colour := Color("#e0b040")
	if not _refusal.is_empty():
		_lamp.text = texts.text("client.pilot.jump.refused")
		colour = Color("#e05040")
	else:
		match state:
			READY:
				_lamp.text = texts.text("client.pilot.jump.ready")
				colour = Color("#50d070")
			CHARGING:
				_lamp.text = texts.text("client.pilot.jump.charging", {"n": charge(_vessel)})
			NO_TARGET:
				_lamp.text = ""
			MOORED:
				_lamp.text = texts.text("client.pilot.jump.moored")
				colour = Color("#7f9aab")
			HELD:
				var hold := _hold(_vessel)
				_lamp.text = texts.text("client.pilot.jump.held." + hold, {"name": _obstacle()})
				# The flight under way gets past it by itself.
				if _flight.is_empty() or not hold in [TOO_CLOSE, OBSTRUCTED]:
					colour = Color("#e05040")
			RESERVE_NEVER:
				_lamp.text = texts.text("client.pilot.jump.reserve_too_low")
				colour = Color("#e05040")
			_:
				_lamp.text = texts.text("client.pilot.jump." + state)
	_lamp.add_theme_color_override("font_color", colour)
	PanelButton.style(_fire, true if can_fire() else null)
	_fire.disabled = not can_fire()
