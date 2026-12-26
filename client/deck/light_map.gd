extends Node2D
## The light of the lamps of a deck, computed once for the whole deck instead of at every pixel of
## every layer at every frame: two small images of the deck (how much light, and from where) that
## the large layers read. They are drawn again only when a door moves or the ambience changes.
##
## Each image is a viewport on the same world, which sees only its own sheets; a sheet covers a few
## metres, so that only the lamps in reach of it count, and a door draws again only the sheets that
## the lamps around it reach, once they are in sight: the rest of the images stays as it is.

const SheetShader := preload("res://deck/light_sheet.gdshader")
const MapShader := preload("res://deck/light_map.gdshader")

## Pixels of the maps for one pixel of the deck.
const SCALE := 0.25
const TILE := 384.0
## The largest side of a map, in pixels: a wider deck is drawn coarser.
const LARGEST := 2048.0
## Seconds between two drawings.
const DRAWN_EVERY := 0.1
## The light masks of the sheets and of the layers that read the maps.
const SHEET_LIGHTS := 8
const LAYER_LIGHTS := 4
## The visibility layers of the sheets of each map.
const SHEET_LAYERS := [2, 4]

## The material of the layers lit by the maps.
var surface := ShaderMaterial.new()
var ambient := Color.WHITE:
	set(value):
		if value == ambient:
			return
		ambient = value
		_tell_ambient()
		touch_all()

## What the view shows of the deck, in pixels; without area, all of it.
var shown_area := Rect2()
var _maps: Array[SubViewport] = []
var _sheets: Array[ShaderMaterial] = []
var _tiles: Array[Polygon2D] = []
## The lamps, and what each reaches.
var _lamps: Array[PointLight2D] = []
var _reaches: Array[Rect2] = []
## What is to be drawn again, and whether all of it is.
var _stale: Array[Rect2] = []
var _all_stale := true
var _since := 0.0
var _glow: PointLight2D
var _framing := Transform2D.IDENTITY


## Covers `area`, in pixels of the deck, on the world `shown` draws; `lamps` no longer light the
## layers given to `light_layer`.
func configure(world: World2D, area: Rect2, lamps: Array[PointLight2D]) -> void:
	surface.shader = MapShader
	visibility_layer = 1
	for layer: int in SHEET_LAYERS:
		visibility_layer |= layer
	var scale_px := minf(SCALE, LARGEST / maxf(area.size.x, area.size.y))
	var size := Vector2i((area.size * scale_px).ceil()).max(Vector2i.ONE)
	_framing = Transform2D(0.0, Vector2.ONE * scale_px, 0.0, -area.position * scale_px)
	for i in SHEET_LAYERS.size():
		var sheet := ShaderMaterial.new()
		sheet.shader = SheetShader
		sheet.set_shader_parameter("directions", i == 1)
		_sheets.append(sheet)
		_add_tiles(area, sheet, SHEET_LAYERS[i])
		var map := SubViewport.new()
		map.size = size
		map.world_2d = world
		map.canvas_cull_mask = SHEET_LAYERS[i]
		map.render_target_clear_mode = SubViewport.CLEAR_MODE_ONCE
		map.render_target_update_mode = SubViewport.UPDATE_ONCE
		_maps.append(map)
	surface.set_shader_parameter("light_map", _maps[0].get_texture())
	surface.set_shader_parameter("direction_map", _maps[1].get_texture())
	surface.set_shader_parameter("covered", Vector4(area.position.x, area.position.y,
			size.x / scale_px, size.y / scale_px))
	_lamps = lamps
	for lamp in lamps:
		lamp.range_item_cull_mask |= SHEET_LIGHTS
		var reach := lamp.texture.get_size() * lamp.texture_scale
		_reaches.append(Rect2(lamp.position + lamp.offset - reach * 0.5, reach))
	_tell_ambient()


## A viewport only knows the canvas it frames once it is in the tree.
func _ready() -> void:
	for map in _maps:
		add_child(map)
		map.canvas_transform = _framing


func light_layer(layer: CanvasItem) -> void:
	layer.material = surface
	layer.light_mask = LAYER_LIGHTS


## The shadowless glow the character carries: the layers draw it themselves, wherever it goes.
func carry_glow(lamp: PointLight2D) -> void:
	surface.set_shader_parameter("glow_reach", lamp.texture_scale * lamp.texture.get_width() * 0.5)
	surface.set_shader_parameter("glow_height", lamp.height)
	surface.set_shader_parameter("glow_colour",
			Vector3(lamp.color.r, lamp.color.g, lamp.color.b) * lamp.energy)
	_glow = lamp


## What stops the light has moved at `point`.
func touch(point: Vector2) -> void:
	for reach in _reaches:
		if reach.has_point(point) and not _stale.has(reach):
			_stale.append(reach)


func _in_sight(reach: Rect2) -> bool:
	return not shown_area.has_area() or shown_area.intersects(reach)


func touch_all() -> void:
	_all_stale = true


func _process(delta: float) -> void:
	_since += delta
	if is_instance_valid(_glow):
		surface.set_shader_parameter("glow_at", _glow.global_position)
	var due := _stale.filter(_in_sight)
	if _since < DRAWN_EVERY or not _all_stale and due.is_empty():
		_light(_in_sight)
		return
	var drawn := Rect2()
	for tile in _tiles:
		var covered := Rect2(tile.position, Vector2(TILE, TILE))
		tile.visible = _all_stale or due.any(covered.intersects)
		if tile.visible:
			drawn = drawn.merge(covered) if drawn.has_area() else covered
	_light(func(reach: Rect2) -> bool: return _in_sight(reach) or drawn.intersects(reach))
	_stale = _stale.filter(func(reach: Rect2) -> bool:
		return not _all_stale and not _in_sight(reach))
	_all_stale = false
	_since = 0.0
	for map in _maps:
		map.render_target_update_mode = SubViewport.UPDATE_ONCE


## Only the lamps whose reach is `wanted` burn: each casts its shadows in every image that frames
## it, and those of the deck frame them all.
func _light(wanted: Callable) -> void:
	for i in _lamps.size():
		_lamps[i].visible = wanted.call(_reaches[i])


func _tell_ambient() -> void:
	var share := Vector3(ambient.r, ambient.g, ambient.b)
	surface.set_shader_parameter("ambient", share)
	for sheet in _sheets:
		sheet.set_shader_parameter("ambient", share)


func _add_tiles(area: Rect2, sheet: ShaderMaterial, layer: int) -> void:
	var count := Vector2i((area.size / TILE).ceil())
	for y in count.y:
		for x in count.x:
			var tile := Polygon2D.new()
			tile.polygon = PackedVector2Array([Vector2.ZERO, Vector2(TILE, 0.0),
					Vector2(TILE, TILE), Vector2(0.0, TILE)])
			tile.position = area.position + Vector2(x, y) * TILE
			tile.material = sheet
			tile.light_mask = SHEET_LIGHTS
			tile.visibility_layer = layer
			add_child(tile)
			_tiles.append(tile)
