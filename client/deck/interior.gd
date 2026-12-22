@tool
extends Node2D
## The interior of one class of vessel, edited in Godot (specs/noyau/amenagement-des-classes.md):
## its plan (pieces and doors, judged by the loader alone) and the look of each piece. In the
## editor, the deck is drawn under the nodes by the code of the aboard view.

const DeckPlan := preload("res://deck/deck_plan.gd")
const DeckDrawing := preload("res://deck/deck_drawing.gd")
const DeckLights := preload("res://deck/deck_lights.gd")
const Piece := preload("res://deck/interior_piece.gd")
const Door := preload("res://deck/interior_door.gd")
const SETTINGS := "res://data/bord.json"
const SHEETS := "data/catalogue/vaisseaux"
const PX := 96.0
## Ambient light of the preview, as in the aboard view.
const AMBIENT := Color(0.44, 0.49, 0.60)

## Identifier of the class sheet.
@export var vessel_class := ""
## Label key of the class, the one `aboard.vessel_class` carries.
@export var designation := ""
## Length and width of the hull in metres, copied from the sheet.
@export var hull := Vector2i.ZERO
@export_tool_button("Recharger le plan") var reload_button := reload
@export_tool_button("Vérifier le plan") var check_button := check
@export_tool_button("Écrire le plan") var write_button := write

var _settings := {}
var _sheet_pieces := PackedStringArray()
var _preview: Node2D
var _signature := ""
var _wait := 0.0


func _ready() -> void:
	if Engine.is_editor_hint():
		_sheet_pieces = _sheet_piece_ids()
		_refresh()


func _process(delta: float) -> void:
	if not Engine.is_editor_hint():
		return
	_wait -= delta
	if _wait > 0.0:
		return
	_wait = 0.25
	_refresh()


func pieces() -> Array:
	return get_children().filter(func(child: Node) -> bool: return child.get_script() == Piece)


func doors() -> Array:
	return get_children().filter(func(child: Node) -> bool: return child.get_script() == Door)


## The plan in the format of the `plan` field of the sheet, in the order of the nodes (3.5).
func plan_sheet() -> Dictionary:
	var listed := []
	var joined := []
	var exits := []
	for piece: Piece in pieces():
		var entry := {"id": str(piece.name), "genre": piece.genre}
		if piece.categorie != "":
			entry["categorie"] = piece.categorie
		if piece.private_to_captain:
			entry["private_to_captain"] = true
		entry["rect"] = piece.metres()
		listed.append(entry)
	for door: Door in doors():
		if door.exterior != "":
			exits.append({"piece": door.exterior, "rect": door.metres()})
		else:
			joined.append({"entre": Array(door.between), "rect": door.metres()})
	var plan := {"pieces": listed, "portes": joined}
	if not exits.is_empty():
		plan["portes_exterieures"] = exits
	return plan


## The plan as the `aboard` message carries it, for the preview and the warnings.
func aboard_plan() -> Dictionary:
	var listed := []
	var joined := []
	var exits := []
	for piece: Piece in pieces():
		listed.append({"piece": str(piece.name), "kind": piece.genre, "rect": piece.metres(),
				"category": piece.categorie, "private_to_captain": piece.private_to_captain})
	for door: Door in doors():
		if door.exterior != "":
			exits.append({"piece": door.exterior, "rect": door.metres()})
		else:
			joined.append({"between": Array(door.between), "rect": door.metres()})
	return {"pieces": listed, "doors": joined, "exterior_doors": exits}


## The look and furniture of each piece, by piece id, as `deck_plan.gd` takes them.
func layout() -> Dictionary:
	var found := {}
	for piece: Piece in pieces():
		found[str(piece.name)] = piece.layout()
	return found


## Gives the scene the plan `built` of the class (one entry of the output of `plans`), `sheet` being
## the class sheet: designation and hull; genre, category and rectangle of each piece, missing
## pieces created in the order of the sheet; every door replaced (3.2).
func apply_plan(built: Dictionary, sheet: Dictionary) -> void:
	designation = str(sheet.get("designation", ""))
	hull = Vector2i(int(built.hull[0]), int(built.hull[1]))
	var by_id := {}
	var private_rooms := {}
	for original: Dictionary in sheet.get("plan", {}).get("pieces", []):
		private_rooms[str(original.id)] = bool(original.get("private_to_captain", false))
	for entry: Dictionary in built.pieces:
		by_id[str(entry.piece)] = entry
	var order: Array = []
	for entry: Dictionary in sheet.get("plan", {}).get("pieces", []):
		if by_id.has(str(entry.id)):
			order.append(str(entry.id))
	for id: String in by_id:
		if not order.has(id):
			order.append(id)
	var keeper: Node = owner if owner != null else self
	for index in order.size():
		var id: String = order[index]
		var piece := get_node_or_null(NodePath(id)) as Piece
		if piece == null:
			piece = Piece.new()
			piece.name = id
			add_child(piece)
			piece.owner = keeper
		var entry: Dictionary = by_id[id]
		piece.genre = str(entry.kind)
		piece.private_to_captain = bool(private_rooms.get(id, false))
		piece.categorie = str(entry.get("category", ""))
		piece.set_metres(entry.rect)
		move_child(piece, index)
	for door: Door in doors():
		remove_child(door)
		door.free()
	for entry: Dictionary in built.get("doors", []):
		_add_door(keeper, "%s_%s" % entry.between, entry.rect, PackedStringArray(entry.between), "")
	for entry: Dictionary in built.get("exterior_doors", []):
		_add_door(keeper, "exit_%s" % entry.piece, entry.rect, PackedStringArray(), str(entry.piece))
	_sheet_pieces = PackedStringArray(order)
	_signature = ""


func _add_door(keeper: Node, label: String, rect: Array, between: PackedStringArray,
		exterior: String) -> void:
	var door := Door.new()
	door.name = label
	door.between = between
	door.exterior = exterior
	door.set_metres(rect)
	add_child(door, true)
	door.owner = keeper


## Inspector button: the plan of the sheet as the loader builds it (3.2).
func reload() -> void:
	var root := repository()
	var output := []
	var code := OS.execute("cargo", ["run", "-q", "--manifest-path", root.path_join("Cargo.toml"),
			"-p", "world", "--bin", "plans", "--", root], output, true)
	var text: String = output[0] if not output.is_empty() else ""
	var start := text.find("{")
	var parsed: Variant = JSON.parse_string(text.substr(start, text.rfind("}") - start + 1)) \
			if code == 0 and start >= 0 else null
	if not parsed is Dictionary or not (parsed as Dictionary).has(vessel_class):
		_show("Rechargement impossible (code %d) :\n%s" % [code, text])
		return
	apply_plan(parsed[vessel_class], _sheet())
	_show("Plan rechargé depuis la fiche %s." % vessel_class)


## Inspector button: the plan of the scene judged by the loader, nothing written (3.5).
func check() -> void:
	_judge(false)


## Inspector button: the plan of the scene judged, written to the sheet if accepted (3.5).
func write() -> void:
	if _judge(true):
		reload()


func _judge(writing: bool) -> bool:
	var path := ProjectSettings.globalize_path("user://interior_plan.json")
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(JSON.stringify(plan_sheet(), "", false))
	file.close()
	var arguments := [repository().path_join("tools/plan.py"), "essayer", vessel_class, path]
	if writing:
		arguments.append("--ecrire")
	var output := []
	var code := OS.execute("python3", arguments, output, true)
	_show(("Accepté" if code == 0 else "Refusé ou échec (code %d)" % code) + " :\n"
			+ (output[0] if not output.is_empty() else ""))
	return code == 0


## The root of the repository, the parent of the Godot project.
static func repository() -> String:
	return ProjectSettings.globalize_path("res://").trim_suffix("/").get_base_dir()


## The class sheet whose `id` is `vessel_class`, or an empty dictionary.
func _sheet() -> Dictionary:
	var folder := repository().path_join(SHEETS)
	var names := Array(DirAccess.get_files_at(folder))
	names.sort()
	for file: String in names:
		if file.ends_with(".json"):
			var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(folder.path_join(file)))
			if parsed is Dictionary and str(parsed.get("id", "")) == vessel_class:
				return parsed
	return {}


func _sheet_piece_ids() -> PackedStringArray:
	var ids := PackedStringArray()
	for entry: Dictionary in _sheet().get("plan", {}).get("pieces", []):
		ids.append(str(entry.id))
	return ids


func _show(message: String) -> void:
	print(message)
	if not Engine.is_editor_hint():
		return
	var editor := Engine.get_singleton("EditorInterface")
	var dialog := AcceptDialog.new()
	dialog.dialog_text = message
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	editor.popup_dialog_centered(dialog)


func settings() -> Dictionary:
	if _settings.is_empty():
		_settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	return _settings


## Redraws the preview and the warnings when the plan or the furniture changed.
func _refresh() -> void:
	var plan := aboard_plan()
	var own := layout()
	var signature := JSON.stringify([plan, _without_lights(own)])
	if signature == _signature:
		return
	_signature = signature
	if _preview != null:
		_preview.free()
	_preview = Node2D.new()
	_preview.z_index = -20
	add_child(_preview, false, Node.INTERNAL_MODE_FRONT)
	var model := DeckPlan.new(plan, settings(), own)
	var ambient := CanvasModulate.new()
	ambient.color = AMBIENT
	_preview.add_child(ambient)
	var drawing := DeckDrawing.new()
	_preview.add_child(drawing)
	drawing.build(model)
	DeckLights.light_rooms(_preview, model, settings().get("default", {}).get("light", "#ffffff"),
			own, false)
	_warn(DeckPlan.new(plan, settings()))


func _without_lights(own: Dictionary) -> Dictionary:
	var kept := {}
	for id: String in own:
		var entry: Dictionary = own[id].duplicate()
		entry.lights = entry.lights.size()
		kept[id] = entry
	return kept


## The warnings of 3.2, each on the node that causes it; `bare` is the plan without furniture.
func _warn(bare: DeckPlan) -> void:
	update_configuration_warnings()
	var materials: Dictionary = settings().get("materials", {})
	var names := PackedStringArray()
	for piece: Piece in pieces():
		names.append(str(piece.name))
	for piece: Piece in pieces():
		var found := PackedStringArray()
		if not _sheet_pieces.is_empty() and not _sheet_pieces.has(str(piece.name)):
			found.append("Pièce absente de la fiche %s." % vessel_class)
		for chosen: String in [piece.floor_material, piece.wall_material]:
			if chosen != "" and not materials.has(chosen):
				found.append("Matériau inconnu : %s." % chosen)
		_set_problems(piece, found)
		var corner := Vector2(piece.metres()[0], piece.metres()[1])
		var room := Rect2(corner, Vector2(piece.metres()[2], piece.metres()[3]))
		for child in piece.get_children():
			if not child.has_method("footprint"):
				continue
			var issues := PackedStringArray()
			var spot: Rect2 = child.footprint()
			spot.position += corner
			var in_bridge_nose: bool = child.console \
					and bare.fits_in_bridge_nose(spot)
			if not room.encloses(spot) and not in_bridge_nose:
				issues.append("Le meuble déborde de sa pièce.")
			if bare.blocks_a_door(spot):
				issues.append("Le meuble bloque une porte.")
			if child.image == "" and not DeckDrawing.KINDS.has(child.kind):
				issues.append("Dessin inconnu sans image : %s." % child.kind)
			_set_problems(child, issues)
	for door: Door in doors():
		var issues := PackedStringArray()
		for id: String in Array(door.between) + ([door.exterior] if door.exterior != "" else []):
			if not names.has(id):
				issues.append("La porte nomme une pièce absente de la scène : %s." % id)
		_set_problems(door, issues)


func _set_problems(node: Node, found: PackedStringArray) -> void:
	if node.problems != found:
		node.problems = found
		node.update_configuration_warnings()


func _get_configuration_warnings() -> PackedStringArray:
	return PackedStringArray(["La désignation est vide."]) if designation == "" else PackedStringArray()
