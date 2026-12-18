@tool
extends Control
## One piece of a class interior (specs/noyau/amenagement-des-classes.md, 3.1): its part of the plan
## (genre, category, rectangle snapped to the metre) and its optional look. Its children are its
## furniture (`interior_prop.gd`) and its lights (PointLight2D), placed from its corner.

const DeckLights := preload("res://deck/deck_lights.gd")
const PX := 96.0
const OUTLINE := Color(0.37, 0.88, 0.94, 0.55)

@export var genre := ""
@export var categorie := ""
## True for the quarters reserved to the player captain.
@export var private_to_captain := false
## Name of a material of `bord.json`; empty: the genre's.
@export var floor_material := ""
@export var wall_material := ""
## Optional painted surfaces for the floor and existing wall spans.
@export var floor_texture: Texture2D
@export var wall_cap_texture: Texture2D
@export var airlock_texture: Texture2D
## Points on the wall spans whose guide lights flicker, relative to the room in metres.
@export var flickering_wall_lamps := PackedVector2Array()
## Tint of the automatic light; fully transparent: the genre's.
@export var light := Color(0, 0, 0, 0)
## Optional class-specific glazed nose, replacing the default shape of the room genre.
@export var nose: Dictionary = {}
## Painted cockpit, positioned in metres relative to the room's upper-left corner.
@export var cockpit_texture: Texture2D
@export var cockpit_rect := Rect2()
## Footprints of the built-in furniture and the glazed prow, relative to the room.
@export var cockpit_obstacles: Array[PackedVector2Array] = []
## True: the genre's furniture is not placed, only the children count.
@export var furnished := false

## Problems found by the root (absent from the sheet, unknown material), shown as warnings.
var problems := PackedStringArray()


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_snap()


func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED or what == NOTIFICATION_TRANSFORM_CHANGED:
		_snap()


## Rounds the rectangle to whole metres, one metre at least.
func _snap() -> void:
	var at := (position / PX).round() * PX
	var span := (size / PX).round().max(Vector2.ONE) * PX
	if at != position:
		position = at
	if span != size:
		size = span


## The rectangle in whole metres: `[x, y, w, h]`.
func metres() -> Array:
	return [int(round(position.x / PX)), int(round(position.y / PX)),
			maxi(int(round(size.x / PX)), 1), maxi(int(round(size.y / PX)), 1)]


## Sets the rectangle from whole metres.
func set_metres(rect: Array) -> void:
	position = Vector2(float(rect[0]), float(rect[1])) * PX
	size = Vector2(float(rect[2]), float(rect[3])) * PX


## The look and furniture of this piece, as `deck_plan.gd` takes them.
func layout() -> Dictionary:
	var props := []
	var lights := []
	for child in get_children():
		if child is PointLight2D:
			if child.texture == null:
				child.texture = DeckLights.texture()
			lights.append(child)
		elif child.has_method("entry"):
			props.append(child.entry())
	return {"floor": floor_material, "wall": wall_material, "nose": nose,
			"floor_texture": floor_texture, "wall_cap_texture": wall_cap_texture,
			"airlock_texture": airlock_texture,
			"flickering_wall_lamps": flickering_wall_lamps,
			"cockpit_texture": cockpit_texture, "cockpit_rect": cockpit_rect,
			"cockpit_obstacles": cockpit_obstacles,
			"light": "" if light.a == 0.0 else light.to_html(false),
			"furnished": furnished, "props": props, "lights": lights}


func _draw() -> void:
	if Engine.is_editor_hint():
		draw_rect(Rect2(Vector2.ZERO, size), OUTLINE, false, 2.0)


func _get_configuration_warnings() -> PackedStringArray:
	return problems
