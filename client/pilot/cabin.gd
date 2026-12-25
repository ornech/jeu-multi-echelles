extends Control
## The cabin drawn around the windshield (specs/noyau/vue-pilote.md, 3.5): a bar above with its
## breakers, a riveted post on each side and the dashboard below under its glare shield, higher in its
## middle. All of worn metal.

const Metal := preload("res://pilot/metal.gd")
const STEPS := 48
## The light set under the glare shield, that falls on the dashboard.
const GLOW := Color("e08a3c")
## Between two screws of a post, two seams of the dashboard and two breakers.
const SCREWS := 74.0
const SEAMS := 236.0
const BREAKERS := 17.0

## The height of the bar above, the place of the top of the dashboard in its middle, how much lower
## it is at the sides, and the width of the pillars at the top and at the dashboard.
var bar := 26.0
var dash := 700.0
var slope := 0.0
var hump := 400.0
var pillar := Vector2(30.0, 70.0)
var zoom := 1.0
## What is painted on the posts and the wings of the dashboard.
var marks := PackedStringArray()


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## The edge of the dashboard at `x`.
func edge(x: float) -> float:
	return dash + slope * smoothstep(hump, hump * 1.2, absf(x - size.x / 2.0))


func _draw() -> void:
	Metal.wear(self, zoom)
	for side: float in [0.0, 1.0]:
		_post(side)
	if bar > 0.0:
		_overhead()
	_dashboard()


## The post of a side, 0 on the left and 1 on the right.
func _post(side: float) -> void:
	var into := 1.0 - 2.0 * side
	var outer := size.x * side
	var foot := edge(outer)
	var high := Vector2(outer + into * pillar.x, 0.0)
	var low := Vector2(outer + into * pillar.y, foot + 2.0)
	var across := Vector2(into, 0.0) * zoom
	draw_polygon(PackedVector2Array([Vector2(outer, 0.0), high, low, Vector2(outer, foot + 2.0)]),
			PackedColorArray([Metal.DARK, Metal.LIGHT, Metal.FACE, Metal.DARK]))
	# The strip that holds the glass, screwed on the post, and its seal.
	draw_colored_polygon(PackedVector2Array([high - across * 21.0, high, low, low - across * 21.0]),
			Metal.FACE.lightened(0.06) if side == 0.0 else Metal.FACE)
	draw_line(high - across * 21.0, low - across * 21.0, Metal.SHADOW, 3.0 * zoom)
	draw_line(high - across * 19.0, low - across * 19.0, Metal.EDGE, 1.2 * zoom)
	draw_line(high - across * 2.5, low - across * 2.5, Metal.RUBBER, 7.0 * zoom)
	draw_line(high - across * 7.0, low - across * 7.0, Metal.EDGE, 1.2 * zoom)
	var length := foot - bar
	for at in floori(length / (SCREWS * zoom)):
		var share := (bar + (at + 0.5) * SCREWS * zoom) / foot
		Metal.screw(self, high.lerp(low, share) - across * 13.0, zoom)
	if bar <= 0.0:
		return
	# A gusset holds the corner of the bar.
	var corner := high.lerp(low, bar / foot)
	var reach := 58.0 * zoom
	var under := high.lerp(low, (bar + reach) / foot)
	var gusset := PackedVector2Array([corner, corner + Vector2(into * reach, 0.0), under])
	draw_colored_polygon(gusset, Metal.LIGHT)
	draw_line(gusset[1], gusset[2], Metal.RUBBER, 7.0 * zoom)
	draw_line(gusset[1] - across * 5.0, gusset[2] - across * 5.0, Metal.EDGE, 1.2 * zoom)
	Metal.screw(self, corner + Vector2(into * 15.0, 14.0) * zoom, zoom)
	if marks.size() > int(side):
		var share := 0.56
		var on_post := Vector2(outer + into * lerpf(pillar.x, pillar.y, share) * 0.36, foot * share)
		Metal.mark(self, on_post, marks[int(side)], 15.0 * zoom, -into * PI / 2.0)
	var band := foot * 0.8
	var wide := lerpf(pillar.x, pillar.y, 0.8) - 23.0 * zoom
	draw_rect(Rect2(outer if side == 0.0 else outer - wide, band, wide, 9.0 * zoom), Metal.ORANGE)


func _overhead() -> void:
	var points := PackedVector2Array([Vector2(size.x, 0.0), Vector2.ZERO])
	for step in STEPS + 1:
		var share := float(step) / STEPS
		points.append(Vector2(size.x * share, bar * (1.0 - 0.15 * sin(PI * share))))
	var colours := PackedColorArray([Metal.DARK, Metal.DARK])
	for step in STEPS + 1:
		colours.append(Metal.LIGHT)
	draw_polygon(points, colours)
	draw_polyline(points.slice(2), Metal.RUBBER, 6.0 * zoom)
	for side: float in [-1.0, 1.0]:
		var middle := size.x / 2.0 + side * size.x * 0.27
		for at in 9:
			var x := middle + (at - 4.0) * BREAKERS * zoom
			var hole := Vector2(x, 13.0 * zoom)
			draw_circle(hole, 6.0 * zoom, Metal.SHADOW)
			# One of them pulled, collared in orange.
			draw_circle(hole, 4.4 * zoom, Color("596168") if (at * 5 + int(side)) % 9 != 3
					else Color("a4521c"))
			draw_circle(hole - Vector2(0.0, 1.0) * zoom, 2.4 * zoom, Color("1c2125"))
		for end: float in [-1.0, 1.0]:
			Metal.screw(self, Vector2(middle + end * 5.4 * BREAKERS * zoom, 13.0 * zoom), zoom)


func _dashboard() -> void:
	var line := PackedVector2Array()
	for step in STEPS + 1:
		var x := size.x * step / STEPS
		line.append(Vector2(x, edge(x)))
	var shield := 11.0 * zoom
	var lit := 46.0 * zoom
	_band(line, shield, shield + lit, Metal.FACE.lerp(GLOW, 0.34), Metal.FACE)
	_band(line, shield + lit, size.y, Metal.FACE, Metal.DARK)
	for at in ceili(size.x / 2.0 / (SEAMS * zoom)):
		for side: float in [-1.0, 1.0]:
			var x := size.x / 2.0 + side * (at + 0.5) * SEAMS * zoom
			draw_line(Vector2(x, edge(x) + shield), Vector2(x, size.y), Metal.SHADOW, 2.0 * zoom)
			draw_line(Vector2(x + 1.6 * zoom, edge(x) + shield), Vector2(x + 1.6 * zoom, size.y),
					Metal.EDGE, zoom)
	# The glare shield: a lip of ribbed rubber, whose upper edge takes the light of the outside.
	_band(line, 0.0, shield, Color("1b1f22"), Metal.SHADOW)
	draw_polyline(line, Color("59646c"), 2.0 * zoom, true)
	if slope <= 0.0:
		return
	# Out of the plates: louvres and what is painted beside them.
	for side: float in [0.0, 1.0]:
		var free := size.x / 2.0 - hump * 1.62
		var wide := minf(free - 46.0 * zoom, 190.0 * zoom)
		if wide < 60.0 * zoom:
			continue
		var x := 30.0 * zoom if side == 0.0 else size.x - 30.0 * zoom - wide
		Metal.louvres(self, Rect2(x, edge(x) + 38.0 * zoom, wide, 40.0 * zoom), zoom)
		if marks.size() > 2 + int(side):
			Metal.mark(self, Vector2(x, edge(x) + 98.0 * zoom), marks[2 + int(side)], 13.0 * zoom)


## A band under `line`, from `high` to `low` below it, or down to the foot of the view.
func _band(line: PackedVector2Array, high: float, low: float, above: Color, below: Color) -> void:
	for at in line.size() - 1:
		draw_polygon(PackedVector2Array([line[at] + Vector2(0.0, high), line[at + 1] + Vector2(0.0, high),
				Vector2(line[at + 1].x, minf(line[at + 1].y + low, size.y + 1.0)),
				Vector2(line[at].x, minf(line[at].y + low, size.y + 1.0))]),
				PackedColorArray([above, above, below, below]))
