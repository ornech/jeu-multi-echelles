extends "res://scripts/view_panel.gd"
## Panel of the view `vessel`: the sheet of the character's vessel (the DATA screen).


func conforms(view: Dictionary) -> bool:
	return is_view(view, "vessel", [
				"vessel", "name", "vessel_class", "class_designation", "module_places",
				"properties", "categories", "modules",
			]) \
			and is_count(view.vessel) and is_name(view.name) \
			and is_name(view.vessel_class) and is_name(view.class_designation) \
			and is_count(view.module_places) \
			and view.properties is Array and view.properties.all(_is_property) \
			and view.categories is Array and view.categories.all(_is_category) \
			and view.modules is Array and view.modules.all(_is_module)


func display(view: Dictionary, texts: Texts) -> void:
	add_line(texts.text("view.vessel", {
		"name": view.name,
		"class": texts.text(view.class_designation),
	}))
	add_line(texts.text("view.vessel.module_places", {"places": int(view.module_places)}))
	add_line(texts.text("view.vessel.properties"))
	for property: Dictionary in view.properties:
		add_line(_property(property, texts))
	add_line(texts.text("view.vessel.systems"))
	for category: Dictionary in view.categories:
		add_line(texts.text("system_category." + category.category))
		for system: Dictionary in category.systems:
			add_line(_counted(system.designation, system.count, texts))
	add_line(texts.text("view.vessel.modules"))
	for module: Dictionary in view.modules:
		add_line(_counted(module.designation, module.count, texts))


## The declared class value when it differs, then the vessel value; otherwise one value.
func _property(property: Dictionary, texts: Texts) -> String:
	var class_value: Variant = property.get("class_value")
	if class_value != null and float(class_value) != float(property.value):
		return texts.text("view.vessel.property_class", {
			"designation": texts.text(property.designation),
			"class_value": int(class_value),
			"value": int(property.value),
			"unit": texts.text(property.unit),
		})
	return texts.text("view.vessel.property", {
		"designation": texts.text(property.designation),
		"value": int(property.value),
		"unit": texts.text(property.unit),
	})


func _counted(designation: String, count: Variant, texts: Texts) -> String:
	return texts.text("view.vessel.count", {
		"designation": texts.text(designation),
		"count": int(count),
	})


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
