extends Control
## The cabin drawn around the windshield (specs/noyau/vue-pilote.md, 3.5): a bar above, a pillar on
## each side and the dashboard below, higher in its middle.

const METAL_LIGHT := Color("2b3640")
const METAL := Color("1c252d")
const METAL_DARK := Color("11171c")
const EDGE := Color("4b5a67")
const STEPS := 48

## The height of the bar above, the place of the top of the dashboard in its middle, how much lower
## it is at the sides, and the width of the pillars at the top and at the dashboard.
var bar := 26.0
var dash := 700.0
var slope := 0.0
var hump := 400.0
var pillar := Vector2(30.0, 70.0)


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## The edge of the dashboard at `x`.
func edge(x: float) -> float:
	return dash + slope * smoothstep(hump, hump * 1.2, absf(x - size.x / 2.0))


func _draw() -> void:
	var line := PackedVector2Array()
	for step in STEPS + 1:
		var x := size.x * step / STEPS
		line.append(Vector2(x, edge(x)))
	for side: float in [0.0, 1.0]:
		var into := 1.0 - 2.0 * side
		var outer := size.x * side
		var foot := edge(outer)
		draw_polygon(PackedVector2Array([Vector2(outer, 0.0), Vector2(outer + into * pillar.x, 0.0),
				Vector2(outer + into * pillar.y, foot + 2.0), Vector2(outer, foot + 2.0)]),
				PackedColorArray([METAL_LIGHT, METAL, METAL_DARK, METAL]))
		draw_line(Vector2(outer + into * pillar.x, 0.0), Vector2(outer + into * pillar.y, foot),
				EDGE, 2.0, true)
	var above := PackedVector2Array([Vector2(size.x, 0.0), Vector2.ZERO])
	for step in STEPS + 1:
		var share := float(step) / STEPS
		above.append(Vector2(size.x * share, bar * (1.0 - 0.15 * sin(PI * share))))
	draw_colored_polygon(above, METAL)
	draw_polyline(above.slice(2), EDGE, 2.0, true)
	var below := line.duplicate()
	below.append(size)
	below.append(Vector2(0.0, size.y))
	var colours := PackedColorArray()
	for at in line.size():
		colours.append(METAL_LIGHT)
	colours.append(METAL_DARK)
	colours.append(METAL_DARK)
	draw_polygon(below, colours)
	draw_polyline(line, EDGE, 2.0, true)
