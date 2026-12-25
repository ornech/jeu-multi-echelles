extends Control
## The jump lever of the cockpit (specs/noyau/saut-et-emergence.md): DÉPART on PLAN prepares the jump,
## the lamp tells the step under way, or what holds the jump back, then PRÊT, and TIRER fires it. The
## lamp follows the last values pushed; the kernel alone decides, at the order, and its refusal
## shows until the state changes. It lies on the dashboard: the target above the key and the lamp.

## TIRER pressed while lit: the jump to the station `to`, at the overdrive `overdrive_pct`, or to a
## body and the orbit to take around it, {altitude_m, retrograde} (specs/noyau/mise-en-orbite.md).
signal fire_asked(to: String, overdrive_pct: int, orbit: Dictionary)

const Figures := preload("res://pilot/figures.gd")
const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const PanelButton := preload("res://pilot/mfd/panel_button.gd")
const READY := "ready"
const NO_TARGET := "no_target"
## What `jump_hold` says of a vessel that only has to brake first.
const TOO_FAST := "departure.too_fast"
## At a berth, before DÉPART.
const MOORED := "moored"
## On the way to the point of the jump.
const CLEARING := "clearing"
## Something else holds the jump back: `jump_hold` of the vessel says what.
const HELD := "held"
## TIRER brakes the vessel first, then the jump starts by itself.
const BRAKES_FIRST := "brakes_first"
## That braking is under way.
const BRAKING := "braking"
const RESERVE_NEVER := "reserve_too_low"
const CHARGING := "charging"

var texts: RefCounted
## The station of the jump, chosen on PLAN, its distance when chosen and the overdrive set, in
## percent: the jump burns the distance times the overdrive (specs/noyau/saut-et-emergence.md, rule 3).
var target := ""
var distance_m := 0.0
var overdrive_pct := 100
## The orbit to take at the emergence; empty for a station.
var orbit: Dictionary = {}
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
## The flight under way, empty without one, and what is left of it, in world ms.
var _flight: Dictionary = {}
var _left_ms := 0.0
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


## The station of the jump, its distance, the overdrive and the orbit, as PLAN chose them.
func aim(to: String, distance: float, overdrive: int = 100, around: Dictionary = {}) -> void:
	orbit = around
	target = to
	distance_m = distance
	overdrive_pct = overdrive
	_refusal = ""
	_asked = false
	state = lamp(_vessel, _flight, target, _need())
	_show()


## No target any more: RESET NAV, another departure, or the jump under way.
func clear() -> void:
	aim("", 0.0)


## The lamp from the vessel of the last pilot message, its flight under way and what is left of it.
func follow(vessel: Dictionary, flight: Dictionary, left_ms := 0.0) -> void:
	_vessel = vessel
	_flight = flight
	_left_ms = left_ms
	if not target.is_empty() and not (vessel.get("jump", {}) as Dictionary).is_empty():
		clear()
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
	if to.is_empty():
		return NO_TARGET
	var berth: Variant = vessel.get("berth")
	if berth != null and not str(berth).is_empty():
		return MOORED
	if bool(flight.get("braking", false)):
		return BRAKING
	if bool(flight.get("clearance", false)):
		return CLEARING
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
			CLEARING:
				_lamp.text = texts.text("client.pilot.jump.clearing", {"time": MfdScreen.span(_left_ms)})
			CHARGING:
				_lamp.text = texts.text("client.pilot.jump.charging", {"n": charge(_vessel)})
			NO_TARGET:
				_lamp.text = ""
			MOORED:
				_lamp.text = texts.text("client.pilot.jump.moored")
				colour = Color("#7f9aab")
			HELD:
				_lamp.text = texts.text("client.pilot.jump.held." + _hold(_vessel))
				colour = Color("#e05040")
			RESERVE_NEVER:
				_lamp.text = texts.text("client.pilot.jump.reserve_too_low")
				colour = Color("#e05040")
			_:
				_lamp.text = texts.text("client.pilot.jump." + state)
	_lamp.add_theme_color_override("font_color", colour)
	PanelButton.style(_fire, true if can_fire() else null)
	_fire.disabled = not can_fire()
