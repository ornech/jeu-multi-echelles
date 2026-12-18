@tool
extends Control
## One door of a class interior (specs/noyau/amenagement-des-classes.md, 3.1): its rectangle, snapped
## to the metre, and either the two pieces it joins or the piece it opens to the outside.

const PX := 96.0
const OUTLINE := Color(1.0, 0.7, 0.28, 0.8)

@export var between := PackedStringArray()
@export var exterior := ""
## The service a door is reserved to (specs/noyau/capacites-des-objets.md, rule 4), empty when
## anyone may pass.
@export var service := ""

## Problems found by the root (a piece absent from the scene), shown as warnings.
var problems := PackedStringArray()


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_snap()


func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED or what == NOTIFICATION_TRANSFORM_CHANGED:
		_snap()


func _snap() -> void:
	var at := (position / PX).round() * PX
	var span := (size / PX).round().max(Vector2.ONE) * PX
	if at != position:
		position = at
	if span != size:
		size = span


func metres() -> Array:
	return [int(round(position.x / PX)), int(round(position.y / PX)),
			maxi(int(round(size.x / PX)), 1), maxi(int(round(size.y / PX)), 1)]


func set_metres(rect: Array) -> void:
	position = Vector2(float(rect[0]), float(rect[1])) * PX
	size = Vector2(float(rect[2]), float(rect[3])) * PX


func _draw() -> void:
	if Engine.is_editor_hint():
		draw_rect(Rect2(Vector2.ZERO, size), OUTLINE, false, 3.0)


func _get_configuration_warnings() -> PackedStringArray:
	return problems
