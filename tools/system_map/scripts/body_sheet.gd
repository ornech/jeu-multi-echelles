extends RefCounted
## Content of the sheet of the selected body: sections {"title": key,
## "rows": [[label key, value text]]}. A missing value is shown as absent.

const Listing := preload("res://scripts/listing.gd")
const Orientation := preload("res://scripts/orientation.gd")

const ORBIT_FIELDS := [
	["label.a_km", "a_km"], ["label.e", "e"], ["label.i_deg", "i_deg"],
	["label.node_deg", "node_deg"], ["label.peri_arg_deg", "peri_arg_deg"],
	["label.mean_anomaly_deg", "mean_anomaly_deg"],
	["label.mean_motion_deg_per_day", "mean_motion_deg_per_day"],
	["label.frame", "frame"], ["label.epoch_jd_tdb", "epoch_jd_tdb"],
]
const COMPOSITION_FIELDS := [
	["label.albedo", "albedo"],
	["label.spectral_class_smass", "spectral_class_smass"],
	["label.spectral_class_tholen", "spectral_class_tholen"],
]
## What a surface is, and why a real map is not shown.
const SURFACE_KEYS := {"real": "value.surface_real", "generic": "value.surface_generic",
		"plain": "value.surface_plain"}
const REFUSAL_KEYS := {"missing": "value.surface_missing", "hash": "value.surface_hash"}
const REAL_FIELDS := [
	["label.source_status", "status"], ["label.credit", "credit"],
	["label.licence", "licence"], ["label.source_key", "key"],
]
const SOURCE_FIELDS := [
	["label.source_key", "cle"], ["label.source_file", "fichier"],
	["label.source_date", "consultee_le"], ["label.source_status", "statut"],
]


static func sections(state: RefCounted, texts: RefCounted) -> Array:
	var id: String = state.selected_id
	var model: Dictionary = state.model
	var body: Dictionary = model.bodies[id]
	var absent: String = texts.text("value.absent")
	var centre: String = Listing.display_name(model, texts, body.centre) \
			if body.has("centre") else absent
	var found: Array = [{"title": "group.identity", "rows": [
		["label.name", Listing.display_name(model, texts, id)],
		["label.type", texts.text("type." + body.type)],
		["label.centre", centre],
	]}]

	var orbit_rows: Array = []
	if body.has("orbit"):
		orbit_rows = _rows(ORBIT_FIELDS, body.orbit, absent)
		orbit_rows.append(["label.epoch_offset", signed(state.epoch_offset(id))])
	else:
		orbit_rows = [["label.orbit", absent]]
	found.append(_section("group.orbit", orbit_rows, body.get("orbit"), model, absent))

	var size: Variant = body.get("size")
	if size != null and size.has("estimated_from"):
		found.append(_estimated_size(size, absent))
	else:
		var size_rows: Array = [["label.radius", absent]]
		if size != null and size.has("radii_km"):
			size_rows = [["label.radii_km", value_text(size.radii_km)]]
		elif size != null and size.has("mean_radius_km"):
			size_rows = [["label.mean_radius_km", value_text(size.mean_radius_km)]]
		found.append(_section("group.size", size_rows, size, model, absent))

	var gm: Variant = body.get("gm")
	found.append(_section("group.gm",
			_rows([["label.gm_km3_s2", "km3_s2"]], gm, absent), gm, model, absent))

	var rotation: Variant = body.get("rotation")
	found.append(_section("group.rotation",
			_rows([["label.period_hours", "period_hours"]], rotation, absent),
			rotation, model, absent))

	var composition: Variant = body.get("composition")
	found.append(_section("group.composition",
			_rows(COMPOSITION_FIELDS, composition, absent), composition, model, absent))

	found.append(_category(body.get("category"), texts, absent))

	var own: Array = []
	if state.is_sized(id):
		var surface: Dictionary = state.surfaces.of(model, id)
		found.append(_surface(state, surface, id, texts, absent))
		if surface.kind == "generic":
			own.append("generic_surface")
		elif surface.entry.has("simplification"):
			own.append(surface.entry.simplification)
		if not Orientation.is_published(model, id):
			own.append("unknown_orientation")

	var simplifications: Array = []
	for entry in model.provisional:
		if id in entry.concerne:
			simplifications.append(_simplification(entry.id, entry.remplace_par, texts))
	for name in own:
		simplifications.append(_simplification(name, state.surfaces.replacement(name), texts))
	if not simplifications.is_empty():
		found.append({"title": "group.simplifications", "rows": simplifications})
	return found


static func _simplification(name: String, phenomenon: String, texts: RefCounted) -> Array:
	return ["simplification." + name,
			texts.text("format.replaced_by", {"phenomenon": phenomenon})]


## What is shown on the body, with the credit of a real map; an invented surface
## is said to be so.
static func _surface(state: RefCounted, surface: Dictionary, id: String,
		texts: RefCounted, absent: String) -> Dictionary:
	var shown: String = texts.text(SURFACE_KEYS[surface.kind])
	if not surface.refused.is_empty():
		shown = texts.text("format.surface_refused",
				{"surface": shown, "reason": texts.text(REFUSAL_KEYS[surface.refused])})
	var rows: Array = [["label.surface", shown]]
	if surface.kind == "real":
		rows.append_array(_rows(REAL_FIELDS, surface.entry, absent))
	elif surface.kind == "generic":
		rows.append(["label.source_status", state.surfaces.generic_status()])
	var orientation := "value.orientation_published" \
			if Orientation.is_published(state.model, id) else "value.orientation_unknown"
	rows.append(["label.orientation", texts.text(orientation)])
	return {"title": "group.surface", "rows": rows}


## An estimated size carries what it was drawn from, its status and no source.
static func _estimated_size(size: Dictionary, absent: String) -> Dictionary:
	var rows := _rows([["label.estimated_radius_km", "mean_radius_km"]], size, absent)
	rows.append_array(_rows([["label.magnitude_h", "h"], ["label.drawn_albedo", "albedo"]],
			size.estimated_from, absent))
	rows.append_array(_rows([["label.source_status", "statut"]], size, absent))
	return {"title": "group.size", "rows": rows}


## A design decision: it carries its status and no source.
static func _category(category: Variant, texts: RefCounted, absent: String) -> Dictionary:
	var rows: Array = [["label.category", absent]]
	if category != null:
		rows = [
			["label.category", texts.text("category." + str(category.get("value")))],
			["label.source_status", str(category.get("statut", absent))],
		]
	return {"title": "group.category", "rows": rows}


## The export value as written, without rounding.
static func value_text(value: Variant) -> String:
	if value is String:
		return value
	if value is Array:
		return " ; ".join(value.map(value_text))
	return JSON.stringify(value, "", true, true)


static func signed(days: float) -> String:
	if days == roundf(days):
		return "%+d" % int(days)
	return ("+" if days > 0.0 else "") + value_text(days)


static func _rows(fields: Array, group: Variant, absent: String) -> Array:
	return fields.map(func(field: Array) -> Array:
		var present: bool = group != null and group.has(field[1])
		return [field[0], value_text(group[field[1]]) if present else absent])


## Adds the source of a present group.
static func _section(title: String, rows: Array, group: Variant,
		model: Dictionary, absent: String) -> Dictionary:
	if group != null:
		rows.append_array(_rows(
				SOURCE_FIELDS, model.sources.get(group.get("source")), absent))
	return {"title": title, "rows": rows}
