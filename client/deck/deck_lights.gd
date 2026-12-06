@tool
extends RefCounted
## The lights of the deck, shared by the aboard view and the editor of class interiors
## (specs/noyau/amenagement-des-classes.md, AC-I3): one ceiling lamp per room, of the colour of its
## genre, or the lights a room carries in its interior scene instead.

const PX := 96.0

static var _texture: GradientTexture2D


## The soft round texture of every lamp.
static func texture() -> GradientTexture2D:
	if _texture == null:
		var gradient := Gradient.new()
		gradient.offsets = PackedFloat32Array([0.0, 0.35, 0.7, 1.0])
		gradient.colors = PackedColorArray([Color(1, 1, 1, 1), Color(1, 1, 1, 0.65),
				Color(1, 1, 1, 0.18), Color(1, 1, 1, 0)])
		_texture = GradientTexture2D.new()
		_texture.gradient = gradient
		_texture.width = 256
		_texture.height = 256
		_texture.fill = GradientTexture2D.FILL_RADIAL
		_texture.fill_from = Vector2(0.5, 0.5)
		_texture.fill_to = Vector2(1.0, 0.5)
	return _texture


## Lights every room of `plan` under `parent`. A room whose entry of `interior` lists lights gets
## copies of them, placed from its corner, and no automatic lamp; with `copy_scene_lights` false
## (the editor, where those lights are already in the scene) it gets neither.
static func light_rooms(parent: Node, plan: RefCounted, neutral: String, interior := {},
		copy_scene_lights := true) -> void:
	for piece: Dictionary in plan.pieces:
		if bool(piece.get("open_deck", false)):
			continue
		var rect: Rect2 = piece.rect
		var own: Array = interior.get(piece.piece, {}).get("lights", [])
		if not own.is_empty():
			if copy_scene_lights:
				for original: PointLight2D in own:
					var copy := original.duplicate() as PointLight2D
					if copy.texture == null:
						copy.texture = texture()
					copy.position = rect.position * PX + original.position
					parent.add_child(copy)
			continue
		var colour := Color(str(piece.look.get("light", neutral)))
		var long := maxf(rect.size.x, rect.size.y)
		var short := minf(rect.size.x, rect.size.y)
		var count := maxi(int(round(long / maxf(short, 4.0))), 1)
		for i in count:
			var share := (i + 0.5) / count
			var at := Vector2(rect.position.x + rect.size.x * share, rect.get_center().y) \
					if rect.size.x >= rect.size.y \
					else Vector2(rect.get_center().x, rect.position.y + rect.size.y * share)
			parent.add_child(lamp(at, maxf(short, long / count) * 0.85, colour, 0.95))


## One lamp at `at`, in metres, lighting `radius` metres around.
static func lamp(at: Vector2, radius: float, colour: Color, energy: float, shadows := true) -> PointLight2D:
	var light := PointLight2D.new()
	light.texture = texture()
	light.position = at * PX
	light.texture_scale = radius * PX / 128.0
	light.color = colour
	light.energy = energy
	light.height = 55.0
	light.range_item_cull_mask = 3
	light.shadow_enabled = shadows
	light.shadow_filter = PointLight2D.SHADOW_FILTER_PCF13
	light.shadow_filter_smooth = 3.0
	light.shadow_color = Color(0, 0, 0, 0.82)
	return light
