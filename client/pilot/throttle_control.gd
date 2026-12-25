extends Control
## The thrust lever lying on the dashboard (specs/noyau/pilotage-auto-manuel.md): full thrust
## backwards at its left end, nothing in the middle, full thrust ahead at its right end. Under the
## autopilot it follows the engines; moved by hand, it commands them.

## The lever was let go: the share of the highest thrust, from 0 to 10 000, and its sense.
signal thrust_chosen(setpoint: int, backward: bool)

const InstrumentFont := preload("res://pilot/instrument_font.gd")
const INK := Color("b7c8d1")
const RIM := Color("7f9aab")
## Nearer the middle than this the lever falls into its notch.
const NOTCH := 0.04
## How long the lever stays where the hand left it, waiting for the engines, in real ms.
const PATIENCE_MS := 6000

## The words under the left end, the middle and the right end.
var labels: Array[String] = ["", "", ""]
## From -1, full thrust backwards, to 1, full thrust ahead.
var lever_position := 0.0
var dragging := false
## Times the size of the drawing, laid out for a window 900 pixels high.
var zoom := 1.0
## Real time until which the lever waits for the engines to give what it asked; 0 when it does not.
var _waits_until_ms := 0


## The lever at the signed share of the highest thrust the engines give, unless a hand holds it or
## they have not taken its order yet.
func follow(share: float) -> void:
	if is_equal_approx(lever_position, share) or Time.get_ticks_msec() > _waits_until_ms:
		_waits_until_ms = 0
	if dragging or _waits_until_ms > 0 or is_equal_approx(lever_position, share):
		return
	lever_position = clampf(share, -1.0, 1.0)
	queue_redraw()


## The order of the lever was refused: it goes back to what the engines give.
func give_up() -> void:
	_waits_until_ms = 0


func _rail() -> Rect2:
	var margin := 34.0 * zoom
	return Rect2(margin, 16.0 * zoom, size.x - 2.0 * margin, 14.0 * zoom)


func _draw() -> void:
	var rail := _rail()
	draw_rect(rail, Color("0c1216"))
	draw_rect(rail, Color("55656f"), false, 1.5)
	var font := InstrumentFont.PANEL
	var height := roundi(16.0 * zoom)
	for index in labels.size():
		var x := rail.position.x + float(index) / (labels.size() - 1) * rail.size.x
		draw_line(Vector2(x, rail.position.y - 6.0 * zoom), Vector2(x, rail.end.y + 6.0 * zoom), RIM,
				2.0)
		var wide := font.get_string_size(labels[index], HORIZONTAL_ALIGNMENT_LEFT, -1, height).x
		draw_string(font, Vector2(clampf(x - wide / 2.0, 0.0, maxf(size.x - wide, 0.0)),
				rail.end.y + 28.0 * zoom), labels[index], HORIZONTAL_ALIGNMENT_LEFT, -1, height, INK)
	var at := rail.get_center().x + lever_position * rail.size.x / 2.0
	# What the lever commands, from its notch.
	draw_rect(Rect2(minf(at, rail.get_center().x), rail.position.y,
			absf(at - rail.get_center().x), rail.size.y), Color("8a6a2c"))
	var knob := Rect2(at - 11.0 * zoom, rail.get_center().y - 19.0 * zoom, 22.0 * zoom, 38.0 * zoom)
	# The handle: a knurled grip, a white line at its middle.
	draw_rect(knob.grow(2.0 * zoom), Color("050607"))
	draw_polygon(PackedVector2Array([knob.position, Vector2(knob.end.x, knob.position.y), knob.end,
			Vector2(knob.position.x, knob.end.y)]), PackedColorArray([Color("e0843a"), Color("c8641e"),
			Color("7c3a10"), Color("95481a")]))
	for groove in 5:
		var x := knob.position.x + knob.size.x * (groove + 0.5) / 5.0
		draw_line(Vector2(x, knob.position.y + 3.0 * zoom), Vector2(x, knob.end.y - 3.0 * zoom),
				Color("5e2b0b"), 1.4 * zoom)
	draw_line(Vector2(knob.get_center().x, knob.position.y), Vector2(knob.get_center().x, knob.end.y),
			Color("f0ede2"), 2.0 * zoom)


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		if event.pressed:
			dragging = true
			_hold(event.position.x)
		elif dragging:
			dragging = false
			_waits_until_ms = Time.get_ticks_msec() + PATIENCE_MS
			thrust_chosen.emit(roundi(absf(lever_position) * 10000.0), lever_position < 0.0)
		accept_event()
	elif event is InputEventMouseMotion and dragging:
		_hold(event.position.x)
		accept_event()


## The lever under the hand at `x`, on a whole percent.
func _hold(x: float) -> void:
	var rail := _rail()
	lever_position = snappedf(clampf((x - rail.get_center().x) / maxf(rail.size.x / 2.0, 1.0), -1.0,
			1.0), 0.01)
	if absf(lever_position) < NOTCH:
		lever_position = 0.0
	queue_redraw()
