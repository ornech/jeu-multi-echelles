extends CharacterBody2D
## Throwaway trial: the player's character walks the deck.
## Movement and appearance are client-side only; no world fact is produced.

var input_enabled := true
var speed_mps := 2.35
var px_per_m := 56.0
var facing := PI
var walk_phase := 0.0
var moving := false

const SUIT := Color("#77828d")
const SUIT_DARK := Color("#4c565f")
const OUTLINE := Color("#0d1216")
const VISOR := Color("#1d3d49")
const CYAN := Color("#59d6e8")
const GOLD := Color("#c8a24a")


func _physics_process(delta: float) -> void:
	var dir := Vector2.ZERO
	if input_enabled:
		dir = Input.get_vector("move_left", "move_right", "move_up", "move_down")
	if dir.length() > 0.01:
		dir = dir.normalized()
		velocity = dir * speed_mps * px_per_m
		facing = dir.angle()
		moving = true
		walk_phase += delta * 9.5
	else:
		velocity = velocity.move_toward(Vector2.ZERO, 1400.0 * delta)
		moving = velocity.length() > 6.0
		if moving:
			walk_phase += delta * 9.5
	move_and_slide()
	queue_redraw()


func _draw() -> void:
	# soft shadow on the floor
	draw_set_transform(Vector2(0, 20), 0.0, Vector2(1.5, 0.78))
	draw_circle(Vector2.ZERO, 19.0, Color(0, 0, 0, 0.38))
	draw_set_transform(Vector2.ZERO, facing + PI * 0.5, Vector2(1.5, 1.5))

	var step := sin(walk_phase) * 4.5 if moving else 0.0
	var bob: float = abs(sin(walk_phase)) * 1.4 if moving else sin(Time.get_ticks_msec() / 1000.0 * 1.6) * 0.5
	var base := Vector2(0, -bob)

	# legs
	_capsule(base + Vector2(-6, 4 - step), base + Vector2(-6, 13 - step), 4.0, OUTLINE)
	_capsule(base + Vector2(6, 4 + step), base + Vector2(6, 13 + step), 4.0, OUTLINE)
	_capsule(base + Vector2(-6, 4 - step), base + Vector2(-6, 12 - step), 3.0, SUIT_DARK)
	_capsule(base + Vector2(6, 4 + step), base + Vector2(6, 12 + step), 3.0, SUIT_DARK)
	draw_circle(base + Vector2(-6, 13 - step), 4.0, OUTLINE)
	draw_circle(base + Vector2(6, 13 + step), 4.0, OUTLINE)

	# backpack
	_rounded_rect(base + Vector2(-9, 4), Vector2(18, 10), 4.0, OUTLINE)
	_rounded_rect(base + Vector2(-8, 5), Vector2(16, 8), 3.0, Color("#313a42"))
	draw_circle(base + Vector2(-5, 9), 2.0, Color("#20262c"))
	draw_circle(base + Vector2(5, 9), 2.0, Color("#20262c"))
	draw_circle(base + Vector2(0, 9), 1.6, CYAN)

	# arms
	var arm_l := Vector2(-11, 8 + step * 0.7)
	var arm_r := Vector2(11, 8 - step * 0.7)
	_capsule(base + Vector2(-9, 1), base + arm_l, 3.6, OUTLINE)
	_capsule(base + Vector2(9, 1), base + arm_r, 3.6, OUTLINE)
	_capsule(base + Vector2(-9, 1), base + arm_l, 2.6, SUIT)
	_capsule(base + Vector2(9, 1), base + arm_r, 2.6, SUIT)
	draw_circle(base + arm_l, 3.2, OUTLINE)
	draw_circle(base + arm_r, 3.2, OUTLINE)

	# torso
	_capsule(base + Vector2(0, 0), base + Vector2(0, 7), 9.5, OUTLINE)
	_capsule(base + Vector2(0, 0), base + Vector2(0, 7), 8.3, SUIT)
	_rounded_rect(base + Vector2(-5, -1), Vector2(10, 7), 2.0, Color("#2b353e"))
	draw_line(base + Vector2(-3, 2), base + Vector2(3, 2), CYAN, 1.2)
	draw_circle(base + Vector2(0, 5), 1.4, CYAN)
	draw_rect(Rect2(base + Vector2(4.5, -3), Vector2(2, 1.4)), GOLD)
	draw_rect(Rect2(base + Vector2(4.5, -1), Vector2(2, 1.4)), GOLD)

	# helmet and visor
	draw_circle(base + Vector2(0, -6), 9.8, OUTLINE)
	draw_circle(base + Vector2(0, -6), 8.8, Color("#c9d2d8"))
	draw_circle(base + Vector2(0, -7), 6.6, Color("#9ea9b1"))
	_rounded_rect(base + Vector2(-6, -12), Vector2(12, 6), 3.0, VISOR)
	draw_line(base + Vector2(-3.5, -11), base + Vector2(2.5, -11), Color(0.7, 0.9, 0.95, 0.55), 1.0)
	draw_arc(base + Vector2(0, -6), 8.8, -PI * 0.85, -PI * 0.15, 16, Color(0.25, 0.3, 0.34, 0.9), 1.2)


func _capsule(a: Vector2, b: Vector2, r: float, color: Color) -> void:
	draw_circle(a, r, color)
	draw_circle(b, r, color)
	var d := b - a
	if d.length() < 0.01:
		return
	var n := Vector2(-d.y, d.x).normalized() * r
	draw_colored_polygon(PackedVector2Array([a + n, b + n, b - n, a - n]), color)


func _rounded_rect(p: Vector2, s: Vector2, r: float, color: Color) -> void:
	r = minf(r, minf(s.x, s.y) * 0.5)
	draw_rect(Rect2(p + Vector2(r, 0), Vector2(s.x - 2.0 * r, s.y)), color)
	draw_rect(Rect2(p + Vector2(0, r), Vector2(s.x, s.y - 2.0 * r)), color)
	draw_circle(p + Vector2(r, r), r, color)
	draw_circle(p + Vector2(s.x - r, r), r, color)
	draw_circle(p + Vector2(r, s.y - r), r, color)
	draw_circle(p + Vector2(s.x - r, s.y - r), r, color)
