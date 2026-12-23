@tool
extends Node2D
## One piece of furniture of a class interior (specs/noyau/amenagement-des-classes.md, 3.1, 3.4): a
## drawing of the client (`kind`) or an image, its size in metres, turned by quarter turns. Its
## position is its centre in its piece.

const PX := 96.0
const OUTLINE := Color(0.39, 0.9, 0.63, 0.7)

@export var kind := ""
@export var size := Vector2(1, 1):
	set(value):
		size = value
		queue_redraw()
@export_range(0, 3) var quarter_turns := 0:
	set(value):
		quarter_turns = value
		queue_redraw()
@export var solid := true
@export var console := false
@export var interaction_id := ""
## A hall counter is included only when the port layout advertises this service.
@export var service_id := ""
## The maintenance service may restore this prop after it is reported broken.
@export var repairable := false
@export var service_label := ""
@export var screen := ""
## A specialized post names the MFD page it shows alone (`screen = "mfd"`).
@export var page := ""
## The onboard system projection read by this control panel.
@export var subject := ""
## What E does with the object: "screen" when empty, "sit" or "sleep".
@export var action := ""
@export var variant := 0
@export_file("*.png") var image := ""

## Problems found by the root (overflow, blocked door, unknown kind), shown as warnings.
var problems := PackedStringArray()


## This item as `deck_plan.gd` takes it.
func entry() -> Dictionary:
	return {"kind": kind, "centre": position / PX, "size": size, "quarter_turns": quarter_turns,
			"solid": solid, "console": console, "interaction_id": interaction_id,
			"service_id": service_id, "service_label": service_label,
			"repairable": repairable,
			"screen": screen, "page": page, "subject": subject, "action": action,
			"variant": variant, "image": image}


## Its place on the floor of its piece, in metres from the piece's corner.
func footprint() -> Rect2:
	var span := Vector2(size.y, size.x) if quarter_turns % 2 == 1 else size
	return Rect2(position / PX - span * 0.5, span)


func _draw() -> void:
	if Engine.is_editor_hint():
		var span := Vector2(size.y, size.x) if quarter_turns % 2 == 1 else size
		draw_rect(Rect2(-span * PX * 0.5, span * PX), OUTLINE, false, 2.0)


func _get_configuration_warnings() -> PackedStringArray:
	return problems
