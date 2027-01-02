extends RefCounted
## What the plates of the cockpit are drawn with (specs/noyau/vue-pilote.md, 3.5): cut corners, bare
## edges, screws, louvres, black and yellow bands and painted marks. `metal.gdshader` wears them.

const InstrumentFont := preload("res://pilot/instrument_font.gd")
const WORN := preload("res://pilot/metal.gdshader")

const DARK := Color("14181c")
const FACE := Color("262c31")
const LIGHT := Color("353c42")
const RUBBER := Color("0a0c0e")
## Slightly transparent: the shader takes them off in flakes.
const EDGE := Color("8b959c", 0.8)
const PAINT := Color("b9bdb6", 0.62)
const ORANGE := Color("c8641e", 0.9)
const YELLOW := Color("c79a1c", 0.95)
const SHADOW := Color("050607")


## Gives `item` the wear of the metal, its drawing being `zoom` times its size.
static func wear(item: CanvasItem, zoom: float, seed := 0.0) -> void:
	var material: ShaderMaterial = item.material
	if material == null:
		material = ShaderMaterial.new()
		material.shader = WORN
		item.material = material
	material.set_shader_parameter("zoom", zoom)
	material.set_shader_parameter("seed", seed)


## The outline of `area` with its corners cut by `cut`.
static func outline(area: Rect2, cut: float) -> PackedVector2Array:
	var a := area.position
	var b := area.end
	return PackedVector2Array([Vector2(a.x + cut, a.y), Vector2(b.x - cut, a.y),
			Vector2(b.x, a.y + cut), Vector2(b.x, b.y - cut), Vector2(b.x - cut, b.y),
			Vector2(a.x + cut, b.y), Vector2(a.x, b.y - cut), Vector2(a.x, a.y + cut)])


## A plate standing out: its shadow, its face lit from above, its bare upper edge and a screw in each
## corner.
static func plate(item: CanvasItem, area: Rect2, zoom: float, colour := FACE, screws := true) -> void:
	var cut := 9.0 * zoom
	item.draw_colored_polygon(outline(area.grow(2.0 * zoom), cut), SHADOW)
	var points := outline(area, cut)
	var colours := PackedColorArray()
	for point in points:
		colours.append(colour.lightened(0.07).lerp(colour.darkened(0.3),
				(point.y - area.position.y) / maxf(area.size.y, 1.0)))
	item.draw_polygon(points, colours)
	item.draw_polyline(PackedVector2Array([points[7], points[0], points[1], points[2]]), EDGE,
			1.5 * zoom)
	if not screws:
		return
	var into := 11.0 * zoom
	for corner: Vector2 in [Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 1)]:
		screw(item, area.position + corner * area.size + (Vector2.ONE - 2.0 * corner) * into, zoom)


static func screw(item: CanvasItem, at: Vector2, zoom: float) -> void:
	item.draw_circle(at, 4.6 * zoom, SHADOW)
	item.draw_circle(at, 3.7 * zoom, Color("5d666d"))
	item.draw_circle(at + Vector2(0.0, 0.5) * zoom, 2.8 * zoom, Color("40484e"))
	# Each one stopped where the thread did.
	var slot := Vector2.from_angle(at.x * 1.7 + at.y * 2.3) * 3.0 * zoom
	item.draw_line(at - slot, at + slot, SHADOW, 1.3 * zoom)


## A hollow in the metal: dark above, where the rim hides the light, bare below.
static func hollow(item: CanvasItem, area: Rect2, zoom: float, colour := RUBBER) -> void:
	item.draw_rect(area.grow(2.0 * zoom), SHADOW)
	item.draw_rect(area, colour)
	item.draw_line(Vector2(area.position.x, area.end.y + 2.0 * zoom), area.end + Vector2(0.0, 2.0 * zoom),
			EDGE, 1.5 * zoom)


## Louvres, one every eight units.
static func louvres(item: CanvasItem, area: Rect2, zoom: float) -> void:
	var step := 8.0 * zoom
	for at in floori(area.size.y / step):
		var line := Rect2(area.position + Vector2(0.0, at * step), Vector2(area.size.x, step * 0.55))
		item.draw_rect(line, SHADOW)
		item.draw_line(Vector2(line.position.x, line.end.y), line.end, EDGE, zoom)


## Black and yellow bands along `area`.
static func hazard(item: CanvasItem, area: Rect2, zoom: float) -> void:
	item.draw_rect(area, SHADOW)
	var wide := 10.0 * zoom
	var lean := area.size.y
	var x := area.position.x
	while x < area.end.x:
		var right := minf(x + wide, area.end.x)
		var points := PackedVector2Array()
		_append_distinct(points, Vector2(x, area.end.y))
		_append_distinct(points, Vector2(right, area.end.y))
		_append_distinct(points, Vector2(minf(right + lean, area.end.x), area.position.y))
		_append_distinct(points, Vector2(minf(x + lean, area.end.x), area.position.y))
		if points.size() > 2 and points[-1].distance_squared_to(points[0]) < 0.0001:
			points.remove_at(points.size() - 1)
		if points.size() > 2 and absf(_signed_area(points)) > 0.0001:
			item.draw_colored_polygon(points, YELLOW)
		x += 2.0 * wide


static func _append_distinct(points: PackedVector2Array, point: Vector2) -> void:
	if points.is_empty() or points[-1].distance_squared_to(point) >= 0.0001:
		points.append(point)


static func _signed_area(points: PackedVector2Array) -> float:
	var area := 0.0
	for index in points.size():
		var next := (index + 1) % points.size()
		area += points[index].x * points[next].y - points[next].x * points[index].y
	return area * 0.5


## A mark painted on the metal, from its baseline at `at`, turned by `turn`.
static func mark(item: CanvasItem, at: Vector2, words: String, height: float, turn := 0.0,
		colour := PAINT) -> void:
	item.draw_set_transform(at, turn)
	item.draw_string(InstrumentFont.PANEL, Vector2.ZERO, words, HORIZONTAL_ALIGNMENT_LEFT, -1,
			maxi(roundi(height), 1), colour)
	item.draw_set_transform(Vector2.ZERO)
