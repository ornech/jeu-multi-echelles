extends VBoxContainer
## The jump lever of the cockpit (specs/noyau/saut-et-emergence.md): two times, ARMER then TIRER,
## and a lamp that tells the charge of the reserve, PRÊT, or why the jump cannot start. The lamp is
## a display estimate from the last pushed values; the kernel alone decides, at the order, and its
## refusal replaces the estimate until the lever is armed again.

## TIRER pressed while armed: the jump to the station `to`, at the overdrive `overdrive_pct`.
signal fire_asked(to: String, overdrive_pct: int)

const READY := "ready"
const NO_TARGET := "no_target"
const TOO_CLOSE := "too_close"
const UNDER_THRUST := "under_thrust"
const TOO_FAST := "too_fast"
const RESERVE_NEVER := "reserve_too_low"
const CHARGING := "charging"

var texts: RefCounted
## The station of the jump, chosen on PLAN, its distance when chosen and the overdrive set, in
## percent: the jump burns the distance times the overdrive (specs/noyau/saut-et-emergence.md, rule 3).
var target := ""
var distance_m := 0.0
var overdrive_pct := 100
var armed := false
## The state the lamp shows, one of the constants above.
var state := NO_TARGET
var _title := Label.new()
var _target_label := Label.new()
var _lamp := Label.new()
var _arm := Button.new()
var _fire := Button.new()
## The reason of the last refusal of the kernel, shown until the lever is armed again.
var _refusal := ""
## The vessel of the last pilot message, for the charge shown.
var _vessel: Dictionary = {}
var _flying := false
var _too_fast := false


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	add_theme_constant_override("separation", 6)
	_title.text = texts.text("client.pilot.jump.title")
	_title.add_theme_color_override("font_color", Color("#7f9aab"))
	add_child(_title)
	_target_label.add_theme_color_override("font_color", Color("#b7c8d1"))
	add_child(_target_label)
	_lamp.add_theme_font_size_override("font_size", 15)
	add_child(_lamp)
	_arm.text = texts.text("client.pilot.jump.arm")
	_arm.toggle_mode = true
	_arm.toggled.connect(_armed)
	add_child(_arm)
	_fire.text = texts.text("client.pilot.jump.fire")
	_fire.pressed.connect(_fired)
	add_child(_fire)
	_show()


## The station of the jump, its distance and the overdrive, as PLAN chose them.
func aim(to: String, distance: float, overdrive: int = 100) -> void:
	target = to
	distance_m = distance
	overdrive_pct = overdrive
	_refusal = ""
	state = lamp(_vessel, _flying, target, _need(), _too_fast)
	_show()


## No target any more: RESET NAV.
func clear() -> void:
	_disarm()
	aim("", 0.0)


## The lamp from the vessel of the last pilot message: at a berth or flying its clearance, too
## close; drifting above the entry speed, too fast; a reserve below the distance, charging, or never enough; otherwise ready.
func follow(vessel: Dictionary, flying: bool, too_fast := false) -> void:
	_vessel = vessel
	_flying = flying
	_too_fast = too_fast
	state = lamp(vessel, flying, target, _need(), too_fast)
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
static func lamp(vessel: Dictionary, flying: bool, to: String, distance: float,
		too_fast := false) -> String:
	if to.is_empty():
		return NO_TARGET
	var berth: Variant = vessel.get("berth")
	if berth != null and not str(berth).is_empty():
		return TOO_CLOSE
	if flying:
		return UNDER_THRUST
	if too_fast:
		return TOO_FAST
	if float(vessel.get("jump_reserve_capacity_m", 0)) < distance:
		return RESERVE_NEVER
	if float(vessel.get("jump_reserve_m", 0)) < distance:
		return CHARGING
	return READY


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
	fire_asked.emit(target, overdrive_pct)


func _disarm() -> void:
	armed = false
	_arm.set_pressed_no_signal(false)


func _show() -> void:
	_target_label.text = texts.text("client.pilot.jump.target", {"name": target,
			"v": "%d" % (overdrive_pct / 100) if overdrive_pct % 100 == 0
			else "%.1f" % (overdrive_pct / 100.0)}) \
			if not target.is_empty() else texts.text("client.pilot.jump.no_target")
	var colour := Color("#e0b040")
	if not _refusal.is_empty():
		_lamp.text = texts.text(_refusal)
		colour = Color("#e05040")
	elif state == READY:
		_lamp.text = texts.text("client.pilot.jump.ready")
		colour = Color("#50d070")
	elif state == CHARGING:
		_lamp.text = texts.text("client.pilot.jump.charging", {"n": charge(_vessel)})
	else:
		_lamp.text = texts.text("client.pilot.jump." + state)
		colour = Color("#7f9aab") if state == NO_TARGET else Color("#e05040")
	_lamp.add_theme_color_override("font_color", colour)
	_arm.disabled = target.is_empty()
	_fire.disabled = not armed or target.is_empty()
