extends "res://scripts/view_panel.gd"
## Panel of the view `vessel`: the deck of the character's vessel in three-quarter view
## (specs/noyau/interieur-du-vaisseau.md). The bridge post opens DATA, which shows the sheet of the
## vessel line by line. Every declared screen opens full screen: DATA shows the sheet, the others
## show their name and a waiting mention, never an invented value (TQ6, IT-I8).

const VesselPlan := preload("res://panels/vessel_plan.gd")

## The genres a piece of the deck may have (schemas/views/vessel.schema.json).
const KINDS := [
	"bridge", "airlock", "corridor", "quarters", "mess", "module_bay", "system_room",
]

var plan: VesselPlan
## Whether a screen is open, and which one.
var screen_open := false
var screen_id := ""

var _stage: Control
var _where: Label
var _screen: ScrollContainer
var _sheet: Dictionary
var _texts: Texts


func conforms(view: Dictionary) -> bool:
	var modules := _ids(view.get("modules"), "module")
	var categories := _ids(view.get("categories"), "category")
	var fields := ["vessel", "name", "vessel_class", "class_designation", "module_places",
		"crew", "properties", "categories", "modules", "screens", "plan"]
	if not view.get("crew") is Array or not view.crew.all(_is_crew_member):
		return false
	return is_view(view, "vessel", fields) \
			and is_count(view.vessel) and is_name(view.name) \
			and is_name(view.vessel_class) and is_name(view.class_designation) \
			and is_count(view.module_places) \
			and view.properties is Array and view.properties.all(_is_property) \
			and view.categories is Array and view.categories.all(_is_category) \
			and view.modules is Array and view.modules.all(_is_module) \
			and view.screens is Array and view.screens.all(_is_screen.bind(modules)) \
			and _is_plan(view.plan, modules, categories)


func _is_crew_member(member: Variant) -> bool:
	if not member is Dictionary:
		return false
	var fields := ["id", "name", "role"] if member.has("role") else ["id", "name"]
	return has_exactly(member, fields) and is_count(member.id) and is_name(member.name) \
		and (not member.has("role") or is_name(member.role))


func display(view: Dictionary, texts: Texts) -> void:
	_sheet = view
	_texts = texts
	_build()
	plan.setup(view.plan, view.screens, view.modules, texts)
	_update_where()


## Opens the screen of the post the character stands at, or closes the open one.
func interact() -> void:
	if screen_open:
		_close_screen()
		return
	var post := plan.post_here()
	if not post.is_empty():
		_open_screen(post)


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo \
			and event.is_action("ui_accept"):
		interact()


func _build() -> void:
	lines.visible = false
	vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_stage = Control.new()
	_stage.clip_contents = true
	_stage.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_stage.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(_stage)
	plan = VesselPlan.new()
	plan.name = "Plan"
	_stage.add_child(plan)
	plan.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	plan.moved.connect(_on_moved)
	_where = Label.new()
	_where.position = Vector2(12, 10)
	_where.z_index = 100
	_where.add_theme_color_override("font_color", Color("c8d2dd"))
	_where.add_theme_font_size_override("font_size", 14)
	_stage.add_child(_where)


func _on_moved(_piece: String) -> void:
	_update_where()


func _update_where() -> void:
	_where.text = _texts.text("interior.where", {
		"piece": plan.piece_name(plan.player_piece),
	})


func _open_screen(post: Dictionary) -> void:
	screen_open = true
	screen_id = post.screen
	plan.visible = false
	_where.visible = false
	_screen = ScrollContainer.new()
	_screen.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_screen.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_stage.add_child(_screen)
	var box := VBoxContainer.new()
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_screen.add_child(box)
	_line(box, _texts.text(post.designation))
	if post.screen == "data":
		_data_lines(box)
	else:
		_line(box, _texts.text("interior.screen_waiting"))


func _data_lines(box: Node) -> void:
	_line(box, _texts.text("view.vessel", {
		"name": _sheet.name,
		"class": _texts.text(_sheet.class_designation),
	}))
	_line(box, _texts.text("view.vessel.module_places", {"places": int(_sheet.module_places)}))
	_line(box, _texts.text("view.vessel.properties"))
	for property: Dictionary in _sheet.properties:
		_line(box, _property(property))
	_line(box, _texts.text("view.vessel.systems"))
	for category: Dictionary in _sheet.categories:
		_line(box, _texts.text("system_category." + category.category))
		for system: Dictionary in category.systems:
			_line(box, _counted(system.designation, system.count))
	_line(box, _texts.text("view.vessel.modules"))
	for module: Dictionary in _sheet.modules:
		_line(box, _counted(module.designation, module.count))


func _close_screen() -> void:
	screen_open = false
	screen_id = ""
	if _screen != null:
		_stage.remove_child(_screen)
		_screen.queue_free()
		_screen = null
	plan.visible = true
	_where.visible = true


func _line(parent: Node, text: String) -> void:
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.text = text
	parent.add_child(label)


## The declared class value when it differs, then the vessel value; otherwise one value.
func _property(property: Dictionary) -> String:
	var class_value: Variant = property.get("class_value")
	if class_value != null and float(class_value) != float(property.value):
		return _texts.text("view.vessel.property_class", {
			"designation": _texts.text(property.designation),
			"class_value": int(class_value),
			"value": int(property.value),
			"unit": _texts.text(property.unit),
		})
	return _texts.text("view.vessel.property", {
		"designation": _texts.text(property.designation),
		"value": int(property.value),
		"unit": _texts.text(property.unit),
	})


func _counted(designation: String, count: Variant) -> String:
	return _texts.text("view.vessel.count", {
		"designation": _texts.text(designation),
		"count": int(count),
	})


## The identifiers a list of the view gives under `field`.
func _ids(entries: Variant, field: String) -> Dictionary:
	var found := {}
	if entries is Array:
		for entry: Variant in entries:
			if entry is Dictionary and is_name(entry.get(field)):
				found[entry[field]] = true
	return found


func _is_plan(plan_view: Variant, modules: Dictionary, categories: Dictionary) -> bool:
	if not has_exactly(plan_view, ["hull", "pieces", "doors"]):
		return false
	if not plan_view.hull is Array or plan_view.hull.size() != 2 \
			or not plan_view.hull.all(func(value: Variant) -> bool: return is_count(value)):
		return false
	if not plan_view.pieces is Array or not plan_view.doors is Array:
		return false
	var pieces := {}
	for piece: Variant in plan_view.pieces:
		if not _is_piece(piece, modules, categories):
			return false
		pieces[piece.piece] = true
	for door: Variant in plan_view.doors:
		if not _is_door(door, pieces):
			return false
	return true


func _is_piece(value: Variant, modules: Dictionary, categories: Dictionary) -> bool:
	if not value is Dictionary or not is_name(value.get("piece")) \
			or not is_name(value.get("kind")) or not KINDS.has(value.kind) \
			or not _is_rect(value.get("rect")):
		return false
	match value.kind:
		"system_room":
			return has_exactly(value, ["piece", "kind", "rect", "category"]) \
					and is_name(value.category) and categories.has(value.category)
		"module_bay":
			if not value.has("module"):
				return has_exactly(value, ["piece", "kind", "rect"])
			return has_exactly(value, ["piece", "kind", "rect", "module"]) \
					and is_name(value.module) and modules.has(value.module)
		_:
			return has_exactly(value, ["piece", "kind", "rect"])


func _is_door(value: Variant, pieces: Dictionary) -> bool:
	if not has_exactly(value, ["between", "rect"]) or not _is_rect(value.rect):
		return false
	var between: Variant = value.between
	return between is Array and between.size() == 2 \
			and between.all(func(name: Variant) -> bool: return is_name(name) and pieces.has(name))


func _is_rect(value: Variant) -> bool:
	return value is Array and value.size() == 4 \
			and value.all(func(part: Variant) -> bool: return is_count(part))


func _is_screen(value: Variant, modules: Dictionary) -> bool:
	return has_exactly(value, ["screen", "designation", "where"]) \
			and is_name(value.screen) and is_name(value.designation) and is_name(value.where) \
			and (value.where == "bridge" or modules.has(value.where))


func _is_property(value: Variant) -> bool:
	if not has_exactly(value, ["property", "designation", "unit", "value"]) \
			and not has_exactly(value,
					["property", "designation", "unit", "class_value", "value"]):
		return false
	if value.has("class_value") and not is_count(value.class_value):
		return false
	return is_name(value.property) and is_name(value.designation) \
			and is_name(value.unit) and is_count(value.value)


func _is_category(value: Variant) -> bool:
	return has_exactly(value, ["category", "systems"]) and is_name(value.category) \
			and value.systems is Array and not value.systems.is_empty() \
			and value.systems.all(_is_system)


func _is_system(value: Variant) -> bool:
	return has_exactly(value, ["onboard_system", "designation", "count"]) \
			and is_name(value.onboard_system) and is_name(value.designation) \
			and _is_quantity(value.count)


func _is_module(value: Variant) -> bool:
	return has_exactly(value, ["module", "designation", "count"]) \
			and is_name(value.module) and is_name(value.designation) \
			and _is_quantity(value.count)


## A whole number, one or more: a counted model at least once aboard.
func _is_quantity(value: Variant) -> bool:
	return is_count(value) and value >= 1
