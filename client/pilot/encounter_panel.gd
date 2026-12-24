extends PanelContainer
## The state of an attack at the top of the pilot view: who attacks, the time left to hold out, the
## two hulls, and the button that gives the cargo up, or oneself to the navy. Three levels of alert: a contact on
## a converging course, an attacker on its way, an attacker in range. Between fights, the systems out
## of order and the time before the crew has them repaired. Hidden when there is nothing to say.

const Combat := preload("res://pilot/combat.gd")
const HOSTILE := Color("ff6a4d")
const WATCH := Color("e8c070")
const OURS := Color("7ff0c8")
const SYSTEMS: Array[String] = ["propulsion", "turret", "radar"]

var texts: RefCounted
var combat: Combat
## At the turret the state is drawn straight on the view, and nothing can be given up: the mouse aims.
var manned := false:
	set(taken):
		manned = taken
		_dress()
## The contact on a converging course, as the radar gives it; empty when there is none.
var converging: Dictionary = {}
var surrender := Button.new()
var _plate := StyleBoxFlat.new()
var _title := Label.new()
var _detail := Label.new()
var _bars := HBoxContainer.new()
var _our_bar: ProgressBar
var _their_bar: ProgressBar


func _init(catalogue: RefCounted, fight: Combat) -> void:
	texts = catalogue
	combat = fight
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_plate.bg_color = Color("10161ce0")
	_plate.border_color = Color("2c3a45")
	_plate.set_border_width_all(1)
	_plate.set_corner_radius_all(4)
	_plate.set_content_margin_all(10)
	var lines := VBoxContainer.new()
	lines.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(lines)
	for label: Label in [_title, _detail]:
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
		lines.add_child(label)
	_title.add_theme_font_size_override("font_size", 17)
	_bars.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bars.add_theme_constant_override("separation", 18)
	lines.add_child(_bars)
	_our_bar = _bar("client.combat.our_hull", OURS)
	_their_bar = _bar("client.combat.their_hull", HOSTILE)
	surrender.focus_mode = Control.FOCUS_NONE
	surrender.pressed.connect(combat.surrender)
	lines.add_child(surrender)
	_dress()
	hide()


func _dress() -> void:
	add_theme_stylebox_override("panel", StyleBoxEmpty.new() if manned else _plate)
	_title.add_theme_font_size_override("font_size", 15 if manned else 17)
	for label: Label in [_title, _detail, _our_bar.get_meta("title"), _their_bar.get_meta("title")]:
		label.add_theme_constant_override("outline_size", 5 if manned else 0)
		label.add_theme_color_override("font_outline_color", Color(0.02, 0.03, 0.04, 0.75))
	for bar: ProgressBar in [_our_bar, _their_bar]:
		bar.custom_minimum_size = Vector2(150, 4) if manned else Vector2(170, 9)


func _bar(title: String, colour: Color) -> ProgressBar:
	var column := VBoxContainer.new()
	column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var name_label := Label.new()
	name_label.text = texts.text(title)
	name_label.add_theme_font_size_override("font_size", 12)
	name_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_child(name_label)
	var bar := ProgressBar.new()
	bar.show_percentage = false
	bar.custom_minimum_size = Vector2(170, 9)
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for part: Array in [["fill", colour], ["background", Color("26313a")]]:
		var fill := StyleBoxFlat.new()
		fill.bg_color = part[1]
		bar.add_theme_stylebox_override(part[0], fill)
	bar.set_meta("title", name_label)
	column.add_child(bar)
	_bars.add_child(column)
	return bar


func _process(_delta: float) -> void:
	refresh()


## Shows the state of the fight as it is now.
func refresh() -> void:
	var fighting := combat.fighting()
	var broken := broken_systems()
	visible = fighting or (combat.showing() and combat.outcome() != "") or not broken.is_empty() \
			or not converging.is_empty()
	if not visible:
		return
	_bars.visible = combat.showing() and not combat.approaching()
	surrender.visible = fighting and not manned
	_our_bar.value = combat.our_hull
	_their_bar.value = combat.their_hull
	var ended := combat.showing() and combat.outcome() != ""
	var lost: bool = combat.outcome() in ["surrendered", "defeated"] if ended else not broken.is_empty()
	_title.add_theme_color_override("font_color", HOSTILE if fighting or lost else OURS)
	if fighting and combat.approaching() and combat.navy() == "":
		surrender.text = texts.text("client.combat.surrender")
		_title.add_theme_color_override("font_color", WATCH)
		_title.text = texts.text("client.combat.coming", {
			"class": texts.text(str(combat.attack.vessel_class)),
			"registration": combat.attack.registration})
		_detail.text = texts.text("client.combat.in_range", {"seconds": ceili(combat.contact_s)})
	elif fighting:
		surrender.text = texts.text(combat.wording("surrender"))
		_title.text = texts.text(combat.wording("attacked_by"), {"state": combat.navy(),
			"class": texts.text(str(combat.attack.vessel_class)),
			"registration": combat.attack.registration})
		_detail.text = texts.text("client.combat.navy.warning", {"seconds": ceili(combat.warning_s)}) \
				if combat.warned() \
				else texts.text("client.combat.hold_out", {"seconds": ceili(maxf(combat.left_s, 0.0))})
	elif ended:
		_title.text = texts.text(combat.wording("outcome." + combat.outcome()))
		_detail.text = ""
	elif broken.is_empty():
		var blip: Dictionary = converging.blip
		_title.add_theme_color_override("font_color", WATCH)
		_title.text = texts.text("client.combat.converging", {"vessel":
				texts.text("client.radar.echo") if blip.registration == ""
				else texts.text("client.radar.label", {"class": texts.text(blip.vessel_class),
				"registration": blip.registration})})
		_detail.text = texts.text("client.combat.passes", {"seconds": ceili(converging.in_s),
				"km": roundi(converging.distance_m / 1000.0)})
	else:
		_title.text = texts.text("client.combat.damaged", {"systems": ", ".join(broken)})
		_detail.text = texts.text("client.combat.repaired_in", {"seconds": ceili(combat.repaired_in_s)})
	_detail.visible = _detail.text != ""
	reset_size()
	# The alarm lamp of the windshield stays in sight above.
	position.y = 14.0 if manned else 48.0
	position.x = (get_parent_control().size.x - size.x) / 2.0


## The names of the systems out of order.
func broken_systems() -> PackedStringArray:
	var names := PackedStringArray()
	for system in SYSTEMS:
		if combat.damage.get(system, false):
			names.append(texts.text("client.combat.system." + system))
	return names
