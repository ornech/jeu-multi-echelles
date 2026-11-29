extends Node2D
## Throwaway trial: sliding doors of the deck. They open when the character
## comes near. The gap is always passable; the leaves are decoration.

var doors: Array = []
var avatar: Node2D
var open_distance := 2.9 * 56.0


func _process(delta: float) -> void:
	if avatar == null:
		return
	var changed := false
	for d in doors:
		var target := 1.0 if avatar.global_position.distance_to(d["center"]) < open_distance else 0.0
		if absf(float(d["open"]) - target) > 0.002:
			d["open"] = move_toward(float(d["open"]), target, delta * 2.4)
			changed = true
	if changed:
		queue_redraw()


func _draw() -> void:
	for d in doors:
		_draw_door(d)


func _draw_door(d: Dictionary) -> void:
	var c: Vector2 = d["center"]
	var half: float = float(d["width"]) * 0.5
	var leaves := float(d["open"])
	var horizontal: bool = d["horizontal"]
	var thick := 9.0
	var frame := 6.0
	var state := Color("#58d68d") if leaves > 0.5 else Color("#e0a63c")

	if horizontal:
		draw_rect(Rect2(c.x - half - frame, c.y - 13.0, float(d["width"]) + 2.0 * frame, 26.0), Color("#39434c"))
		draw_rect(Rect2(c.x - half, c.y - 9.0, float(d["width"]), 18.0), Color("#11161b"))
		var lx := c.x - half - leaves * half
		var rx := c.x + leaves * half
		draw_rect(Rect2(lx, c.y - thick * 0.5, half, thick), Color("#5a6672"))
		draw_rect(Rect2(rx, c.y - thick * 0.5, half, thick), Color("#5a6672"))
		draw_line(Vector2(lx + 3.0, c.y), Vector2(lx + half - 3.0, c.y), Color(0.8, 0.85, 0.9, 0.22), 1.0)
		draw_line(Vector2(rx + 3.0, c.y), Vector2(rx + half - 3.0, c.y), Color(0.8, 0.85, 0.9, 0.22), 1.0)
	else:
		draw_rect(Rect2(c.x - 13.0, c.y - half - frame, 26.0, float(d["width"]) + 2.0 * frame), Color("#39434c"))
		draw_rect(Rect2(c.x - 9.0, c.y - half, 18.0, float(d["width"])), Color("#11161b"))
		var ty := c.y - half - leaves * half
		var by := c.y + leaves * half
		draw_rect(Rect2(c.x - thick * 0.5, ty, thick, half), Color("#5a6672"))
		draw_rect(Rect2(c.x - thick * 0.5, by, thick, half), Color("#5a6672"))
		draw_line(Vector2(c.x, ty + 3.0), Vector2(c.x, ty + half - 3.0), Color(0.8, 0.85, 0.9, 0.22), 1.0)
		draw_line(Vector2(c.x, by + 3.0), Vector2(c.x, by + half - 3.0), Color(0.8, 0.85, 0.9, 0.22), 1.0)

	draw_circle(Vector2(c.x, c.y - 15.0), 3.6, Color(0, 0, 0, 0.5))
	draw_circle(Vector2(c.x, c.y - 15.0), 2.4, state)
