extends Control
## The jump lever of the cockpit (specs/noyau/saut-et-emergence.md): two times, ARMER then TIRER,
## and a lamp that tells the charge of the reserve, PRÊT, or why the jump cannot start. The lamp is
## a display estimate from the last pushed values; the kernel alone decides, at the order, and its
## refusal replaces the estimate until the lever is armed again. It lies on the dashboard: the target
## and the lamp above the two keys.

## TIRER pressed while armed: the jump to the station `to`, at the overdrive `overdrive_pct`, or to a
## body and the orbit to take around it, {altitude_m, retrograde} (specs/noyau/mise-en-orbite.md).
signal fire_asked(to: String, overdrive_pct: int, orbit: Dictionary)

const PanelButton := preload("res://pilot/mfd/panel_button.gd")
const READY := "ready"
const NO_TARGET := "no_target"
const TOO_CLOSE := "too_close"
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
var armed := false
## The state the lamp shows, one of the constants above.
var state := NO_TARGET
var _title := Label.new()
var _target_label := Label.new()
var _lamp := Label.new()
var _arm: Button
var _fire: Button
## The reason of the last refusal of the kernel, told by PLAN; the lamp says REFUSÉ until the lever is
## armed again.
var _refusal := ""
## The vessel of the last pilot message, for the charge shown.
var _vessel: Dictionary = {}
## The flight under way, empty without one.
var _flight: Dictionary = {}
var _too_fast := false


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
	_arm = PanelButton.make(self, texts.text("client.pilot.jump.arm"), func() -> void: pass)
	_arm.toggle_mode = true
	_arm.toggled.connect(_armed)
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
	var x := 0.0
	for button: Button in [_arm, _fire]:
		PanelButton.fit(button, zoom)
		button.position = Vector2(x, line + 6.0 * zoom)
		x += button.size.x + 6.0 * zoom
	_lamp.position = Vector2(x, line + 6.0 * zoom)
	_lamp.size = Vector2(size.x - x, PanelButton.KEY.y * zoom)


## The station of the jump, its distance, the overdrive and the orbit, as PLAN chose them.
func aim(to: String, distance: float, overdrive: int = 100, around: Dictionary = {}) -> void:
	orbit = around
	target = to
	distance_m = distance
	overdrive_pct = overdrive
	_refusal = ""
	state = lamp(_vessel, _flight, target, _need(), _too_fast)
	_show()


## No target any more: RESET NAV.
func clear() -> void:
	_disarm()
	aim("", 0.0)


## The lamp from the vessel of the last pilot message and its flight under way: at a berth or
## flying its clearance, too close; a reserve below the distance, charging, or never enough; above
## the entry speed, braking first; otherwise ready. TIRER cuts the engines, so thrust blocks nothing.
func follow(vessel: Dictionary, flight: Dictionary, too_fast := false) -> void:
	_vessel = vessel
	_flight = flight
	_too_fast = too_fast
	state = lamp(vessel, flight, target, _need(), too_fast)
	_show()


## The reserve the jump burns, in metres.
func _need() -> float:
	return distance_m * overdrive_pct / 100.0


## The answer of the kernel to the jump: a refusal is shown, and disarms the lever.
func result(answer: Dictionary) -> void:
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		_refusal = ""
	else:
		_refusal = str(answer.get("reason", "client.feed_failed"))
	_disarm()
	_show()


## The state of the lamp, from the values the server pushed and the reserve the jump burns.
static func lamp(vessel: Dictionary, flight: Dictionary, to: String, distance: float,
		too_fast := false) -> String:
	if to.is_empty():
		return NO_TARGET
	var berth: Variant = vessel.get("berth")
	if berth != null and not str(berth).is_empty():
		return TOO_CLOSE
	if bool(flight.get("braking", false)):
		return BRAKING
	if bool(flight.get("clearance", false)):
		return TOO_CLOSE
	if float(vessel.get("jump_reserve_capacity_m", 0)) < distance:
		return RESERVE_NEVER
	if float(vessel.get("jump_reserve_m", 0)) < distance:
		return CHARGING
	return BRAKES_FIRST if too_fast else READY


## The share of the reserve charged, in percent.
static func charge(vessel: Dictionary) -> int:
	var capacity := float(vessel.get("jump_reserve_capacity_m", 0))
	return floori(clampf(float(vessel.get("jump_reserve_m", 0)) / capacity, 0.0, 1.0) * 100.0) \
			if capacity > 0.0 else 0


func _armed(on: bool) -> void:
	armed = on
	if on:
		_refusal = ""
	_show()


func _fired() -> void:
	if not armed or target.is_empty():
		return
	_disarm()
	fire_asked.emit(target, overdrive_pct, orbit)


func _disarm() -> void:
	armed = false
	_arm.set_pressed_no_signal(false)


func _show() -> void:
	_target_label.text = texts.text("client.pilot.jump.target", {"name": texts.place(target),
			"v": "%d" % (overdrive_pct / 100) if overdrive_pct % 100 == 0
			else "%.1f" % (overdrive_pct / 100.0)}) \
			if not target.is_empty() else texts.text("client.pilot.jump.no_target")
	var colour := Color("#e0b040")
	if not _refusal.is_empty():
		_lamp.text = texts.text("client.pilot.jump.refused")
		colour = Color("#e05040")
	elif state == READY:
		_lamp.text = texts.text("client.pilot.jump.ready")
		colour = Color("#50d070")
	elif state == BRAKES_FIRST or state == BRAKING:
		_lamp.text = texts.text("client.pilot.jump." + state)
	elif state == CHARGING:
		_lamp.text = texts.text("client.pilot.jump.charging", {"n": charge(_vessel)})
	elif state == NO_TARGET:
		_lamp.text = ""
		colour = Color("#7f9aab")
	else:
		_lamp.text = texts.text("client.pilot.jump." + state)
		colour = Color("#e05040")
	_lamp.add_theme_color_override("font_color", colour)
	PanelButton.style(_arm, armed)
	PanelButton.style(_fire, true if armed else null)
	_arm.disabled = target.is_empty()
	_fire.disabled = not armed or target.is_empty()
