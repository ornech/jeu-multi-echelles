extends Control
## The deck of the vessel in three-quarter view, made of pre-rendered sprites and drawn from the
## view `vessel` alone (specs/noyau/interieur-du-vaisseau.md). The view gives rectangles, names and
## posts; the client keeps only the appearance (VD3, TQ2, TQ3). Walking is a local display (IJ3):
## nothing is written, no request is sent. No 3D model is loaded at run time (IT-I7).

const Texts := preload("res://scripts/texts.gd")

## Projection and camera constants of the client (VD3): the world never sends them.
const PX_PER_UNIT := 128.0
const ANCHOR_PX := Vector2(256.0, 384.0)
const SPRITE_PX := 512.0
const INV_SQRT2 := 0.7071067811865476
const COS30 := 0.8660254037844386
const ZOOM_MIN := 70.0
const ZOOM_MAX := 180.0
const ZOOM_DEFAULT := 110.0
const ZOOM_STEP := 10.0
const FOLLOW_PER_S := 8.0
const POST_REACH_M := 2.0
const DOOR_REACH_M := 2.2
const DOOR_PER_S := 4.0
const DOOR_SLIDE := 0.85
const SPEED_M_PER_S := 4.0
const WALK_FRAME_S := 0.14
const TILE_M := 2.0
const CONSOLE_OFFSET_M := 0.9

## Palette of the display: a tint per piece kind, multiplied on the sprites (VD3).
const TINT := {
	"deck": Color(1.0, 1.0, 1.0),
	"hull": Color(0.72, 0.74, 0.78),
}
const VOID := Color("07090d")
const HUD := Color("c8d2dd")
const FONT_SIZE := 14

const SPRITE_NAMES := [
	"floor_2m", "floor_1m",
	"wall_x_2m", "wall_x_1m", "wall_z_2m", "wall_z_1m",
	"trim_x_2m", "trim_x_1m", "trim_z_2m", "trim_z_1m",
	"hull_floor_2m", "hull_floor_1m",
	"hull_wall_x_2m", "hull_wall_x_1m", "hull_wall_z_2m", "hull_wall_z_1m",
	"hull_trim_x_2m", "hull_trim_x_1m", "hull_trim_z_2m", "hull_trim_z_1m",
	"door_x_1m", "door_x_2m", "door_z_1m", "door_z_2m",
	"console",
	"character_0_0", "character_0_1", "character_1_0", "character_1_1",
	"character_2_0", "character_2_1", "character_3_0", "character_3_1",
]

## The piece the character now stands in, by identifier; emitted when it changes.
signal moved(piece: String)

var texts: Texts
## Length and width of the hull, in metres, as the view gives them.
var hull := Vector2.ZERO
## The pieces and doors of the view, as received, in metres.
var pieces: Array = []
var doors: Array = []
## Module identifier to designation key, from the view.
var modules := {}
## One entry per post: `{screen, designation, where, piece, position}`; position in metres.
var posts: Array = []
## Where the character stands, in metres; walking never leaves the drawn deck.
var player := Vector2.ZERO
## The piece the character now stands in, by identifier.
var player_piece := ""
## The centre of the camera, in projected units.
var camera_center := Vector2.ZERO
## Pixels per projected unit.
var zoom := ZOOM_DEFAULT

var _textures := {}
var _world: Node2D
var _character: Sprite2D
var _open_doors: Array = []
var _facing := 0
var _walk_time := 0.0
var _walking := false
var _frame := -1
var _hull_min := Vector2.ZERO
var _hull_max := Vector2.ZERO
var _wall_keys := {}
var _trim_keys := {}
var _wall_sprites: Array = []
var _door_infos: Array = []
var _floors := 0


func _ready() -> void:
	resized.connect(_relayout)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Takes the plan, the screens and the modules of a view that conforms.
func setup(plan: Dictionary, screens: Array, aboard: Array, view_texts: Texts) -> void:
	texts = view_texts
	_load_textures()
	hull = Vector2(float(plan.hull[0]), float(plan.hull[1]))
	pieces = []
	for piece: Dictionary in plan.pieces:
		pieces.append(piece.duplicate(true))
	doors = []
	for door: Dictionary in plan.doors:
		doors.append(door.duplicate(true))
	modules = {}
	for module: Dictionary in aboard:
		modules[module.module] = module.designation
	posts = _posts(screens)
	var bridge := _piece("bridge")
	player = _centre(bridge) if not bridge.is_empty() else hull * 0.5
	player_piece = "bridge" if not bridge.is_empty() else ""
	_facing = 0
	_walk_time = 0.0
	_walking = false
	_frame = -1
	_build_deck()
	camera_center = project(player)
	zoom = ZOOM_DEFAULT
	_relayout()
	_adjust_walls()
	_update_character()


## Whether every sprite of the deck is present; a missing one is a build fault, not a view one.
func assets_ready() -> bool:
	return _textures.size() == SPRITE_NAMES.size()


## The drawn pieces, as the view gives them: nothing is added, removed or moved (IT-I5).
func pieces_geometry() -> Array:
	var found := []
	for piece: Dictionary in pieces:
		found.append({
			"piece": piece.piece,
			"kind": piece.kind,
			"rect": piece.rect.duplicate(),
		})
	return found


## The translated name of a drawn piece: a fixed kind, a module or a category.
func piece_name(piece_id: String) -> String:
	return _name_of(_piece(piece_id))


## The screen of the post the character stands at, or empty.
func interact_screen() -> String:
	var post := post_here()
	return "" if post.is_empty() else post.screen


## The post within reach of the character, or empty.
func post_here() -> Dictionary:
	for post: Dictionary in posts:
		if player.distance_to(post.position) <= POST_REACH_M:
			return post
	return {}


## Moves the character, stopped by the walls and the hull; a move along one axis may succeed.
func walk(delta: Vector2) -> void:
	if delta == Vector2.ZERO:
		return
	var target := player + delta
	var before := player
	if is_walkable(target):
		player = target
	elif is_walkable(Vector2(target.x, player.y)):
		player = Vector2(target.x, player.y)
	elif is_walkable(Vector2(player.x, target.y)):
		player = Vector2(player.x, target.y)
	if player == before:
		_walking = false
		return
	_walking = true
	_face(delta)
	queue_redraw()
	var piece := _piece_at(player)
	if not piece.is_empty() and piece.piece != player_piece:
		player_piece = piece.piece
		_adjust_walls()
		moved.emit(player_piece)


## Whether a point of the deck may hold the character: a piece or a door, nothing else.
func is_walkable(point: Vector2) -> bool:
	for piece: Dictionary in pieces:
		if _rect(piece.rect).has_point(point):
			return true
	for door: Dictionary in doors:
		if _rect(door.rect).has_point(point):
			return true
	return false


## Projects a point of the plan, at height `height` in metres, to projected units.
func project(point: Vector2, height := 0.0) -> Vector2:
	return Vector2((point.x - point.y) * INV_SQRT2,
			(point.x + point.y) * 0.5 * INV_SQRT2 - COS30 * height)


## Sets the zoom, kept inside its bounds.
func set_zoom(value: float) -> void:
	zoom = clampf(value, ZOOM_MIN, ZOOM_MAX)
	_relayout()


## The number of floor tiles drawn for a piece, or for the whole deck.
func floor_tiles(piece_id := "") -> int:
	if piece_id.is_empty():
		return _floors
	return floor_cells(_rect(_piece(piece_id).rect)).size()


## The pieces the first increment furnishes: the bridge and the corridor (TQ8).
func furnished() -> Array:
	return ["bridge", "corridor"]


func _process(delta: float) -> void:
	if texts == null or not is_visible_in_tree():
		return
	var direction := Vector2.ZERO
	if Input.is_action_pressed("ui_right"):
		direction.x += 1.0
	if Input.is_action_pressed("ui_left"):
		direction.x -= 1.0
	if Input.is_action_pressed("ui_down"):
		direction.y += 1.0
	if Input.is_action_pressed("ui_up"):
		direction.y -= 1.0
	if direction != Vector2.ZERO:
		walk(direction.normalized() * SPEED_M_PER_S * delta)
	else:
		_walking = false
	_follow(delta)
	_open_doors_by(delta)
	_update_character()


func _unhandled_input(event: InputEvent) -> void:
	if not is_visible_in_tree():
		return
	if event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			set_zoom(zoom + ZOOM_STEP)
			get_viewport().set_input_as_handled()
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			set_zoom(zoom - ZOOM_STEP)
			get_viewport().set_input_as_handled()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), VOID)


## The number of sprites of a given kind currently in the deck (IT-T11, IT-T14).
func sprite_count(name: String) -> int:
	var count := 0
	if _world == null:
		return 0
	for child in _world.get_children():
		if child is Sprite2D and child.get_meta("sprite", "") == name:
			count += 1
	return count


## Whether the class frame is drawn around the pieces, with the void beyond (TQ4).
func hull_visible() -> bool:
	return _hull_min != Vector2.ZERO or _hull_max != Vector2.ZERO


## A high wall whose far side holds the character's piece would hide it from the camera: it is
## lowered to its low trim (cutaway, section 3.2). The walls behind the character stay full.
func _adjust_walls() -> void:
	var rect := _rect(_piece(player_piece).rect)
	if rect.size == Vector2.ZERO:
		return
	for entry: Dictionary in _wall_sprites:
		var hidden: bool = (rect.end.y if entry.axis == "x" else rect.end.x) <= float(entry.line) + 0.01
		entry.hidden = hidden
		var sprite: Sprite2D = entry.sprite
		sprite.texture = _textures.get(entry.low if hidden else entry.full)
	# A door on a cut wall goes with it; the low trim marks the passage. A door sits half a metre
	# inside one of the two pieces it joins, so its line is matched by tolerance.
	for entry: Dictionary in _open_doors:
		var info: Dictionary = entry.info
		var hidden := false
		for wall: Dictionary in _wall_sprites:
			if wall.axis == info.axis and wall.hidden \
					and absf(float(wall.line) - float(info.line)) <= 1.01:
				hidden = true
				break
		var sprite: Sprite2D = entry.sprite
		sprite.visible = not hidden


func _follow(delta: float) -> void:
	var target := project(player)
	var weight := 1.0 - exp(-FOLLOW_PER_S * delta)
	camera_center = camera_center.lerp(target, weight)
	camera_center.x = clampf(camera_center.x, _hull_min.x - 2.0, _hull_max.x + 2.0)
	camera_center.y = clampf(camera_center.y, _hull_min.y - 2.0, _hull_max.y + 2.0)
	_relayout()


func _build_deck() -> void:
	if _world != null:
		_world.queue_free()
	_world = Node2D.new()
	_world.name = "World"
	# Above the panel's own void, so the hull floor is not buried under it.
	_world.z_index = 10
	add_child(_world)
	move_child(_world, 0)
	_open_doors = []
	_wall_keys = {}
	_trim_keys = {}
	_wall_sprites = []
	_floors = 0
	_door_infos = _door_info()
	# The class frame, then the void beyond.
	var frame := Rect2(Vector2.ZERO, hull)
	_floor_field(frame, "hull_floor", TINT.hull, -2, true)
	# Far walls of the hull: west and north.
	_edge_line(frame, "x", true, "hull_wall", TINT.hull, 18)
	_edge_line(frame, "z", true, "hull_wall", TINT.hull, 18)
	# Near edges of the hull: low trim.
	_edge_line(frame, "x", false, "hull_trim", TINT.hull, 18)
	_edge_line(frame, "z", false, "hull_trim", TINT.hull, 18)
	# Piece floors, far walls and low near edges. Every floor plate lies on the deck's grid, so the
	# seams run through the whole vessel whatever the piece bounds (JF, 2026-11-30).
	for piece: Dictionary in pieces:
		var rect := _rect(piece.rect)
		_floor_field(rect, "floor", TINT.deck, 0, false)
		_edge_line(rect, "z", true, "wall", TINT.deck, 20)
		_edge_line(rect, "x", true, "wall", TINT.deck, 20)
		_edge_line(rect, "z", false, "trim", TINT.deck, 5)
		_edge_line(rect, "x", false, "trim", TINT.deck, 5)
	# Door panels, then the posts.
	for info: Dictionary in _door_infos:
		_add_door(info)
	for post: Dictionary in posts:
		var at: Vector2 = post.position
		if post.piece == "bridge":
			at += Vector2(0.0, -CONSOLE_OFFSET_M)
		_sprite("console", project(at), 30, Color(1, 1, 1))
	_character = Sprite2D.new()
	_character.z_index = 40
	_character.centered = false
	_world.add_child(_character)
	_hull_min = Vector2(INF, INF)
	_hull_max = Vector2(-INF, -INF)
	for corner: Vector2 in [Vector2(0, 0), Vector2(hull.x, 0), Vector2(0, hull.y), hull]:
		var p := project(corner)
		_hull_min = _hull_min.min(p)
		_hull_max = _hull_max.max(p)


## Fills a rectangle with the deck's plates; `skip_covered` leaves out the cells whose centre lies
## in a piece (the hull floor, under the rooms).
func _floor_field(rect: Rect2, prefix: String, tint: Color, layer: int, skip_covered: bool) -> void:
	for cell: Rect2 in floor_cells(rect):
		var centre := cell.get_center()
		if skip_covered and _piece_at(centre).size() > 0:
			continue
		var name := prefix + ("_2m" if is_equal_approx(cell.size.x, TILE_M) else "_1m")
		_sprite(name, project(centre), layer, tint)
		_floors += 1


## The plates that cover `rect` on the deck's single grid, anchored at the hull's corner: a 2 m
## plate wherever a whole 2 m block lies inside, a 1 m plate on the odd edges. The grid is common to
## every piece, so the seams line up from room to room (JF, 2026-11-30).
func floor_cells(rect: Rect2) -> Array:
	var found := []
	var used := {}
	var x0 := int(floorf(rect.position.x))
	var z0 := int(floorf(rect.position.y))
	var x1 := int(ceilf(rect.end.x))
	var z1 := int(ceilf(rect.end.y))
	var block_x0 := int(ceilf(rect.position.x / TILE_M)) * int(TILE_M)
	var block_z0 := int(ceilf(rect.position.y / TILE_M)) * int(TILE_M)
	for z in range(block_z0, z1 - 1, int(TILE_M)):
		for x in range(block_x0, x1 - 1, int(TILE_M)):
			var block := Rect2(x, z, TILE_M, TILE_M)
			if not rect.encloses(block):
				continue
			found.append(block)
			for dz in int(TILE_M):
				for dx in int(TILE_M):
					used[Vector2i(x + dx, z + dz)] = true
	for z in range(z0, z1):
		for x in range(x0, x1):
			if rect.encloses(Rect2(x, z, 1, 1)) and not used.has(Vector2i(x, z)):
				found.append(Rect2(x, z, 1, 1))
	return found


## A wall or a low edge along one side of `rect`: `axis` x is the north or south edge, z the west
## or east edge; `far` picks the west and north sides.
func _edge_line(rect: Rect2, axis: String, far: bool, prefix: String,
		tint: Color, layer: int) -> void:
	if axis == "x":
		var line := rect.position.y if far else rect.position.y + rect.size.y
		_wall_run("x", line, rect.position.x, rect.position.x + rect.size.x,
				prefix, tint, layer, far)
	else:
		var line := rect.position.x if far else rect.position.x + rect.size.x
		_wall_run("z", line, rect.position.y, rect.position.y + rect.size.y,
				prefix, tint, layer, far)


func _wall_run(axis: String, line: float, start: float, end: float,
		prefix: String, tint: Color, layer: int, far: bool) -> void:
	for strip: Vector2 in _strips(start, end - start):
		var lo := strip.x
		var hi := strip.x + strip.y
		if _opening(axis, line, lo, hi):
			continue
		var key := "%s|%s|%.3f|%.3f|%.3f" % [prefix, axis, line, lo, hi]
		var keys: Dictionary = _wall_keys if prefix.ends_with("wall") else _trim_keys
		if keys.has(key):
			continue
		keys[key] = true
		var name := prefix + "_" + axis + "_" + _size_name(strip.y)
		var at := Vector2((lo + hi) * 0.5, line) if axis == "x" \
				else Vector2(line, (lo + hi) * 0.5)
		var sprite := _sprite(name, project(at), layer, tint)
		if prefix == "wall":
			_wall_sprites.append({
				"sprite": sprite,
				"axis": axis,
				"line": line,
				"full": name,
				"low": "trim_%s_%s" % [axis, _size_name(strip.y)],
			})


func _size_name(size: float) -> String:
	return "2m" if is_equal_approx(size, TILE_M) else "1m"


## The strips of a run: 2 m each, 1 m for the last when the length is odd.
func _strips(start: float, length: float) -> Array:
	var found := []
	var at := start
	var left := length
	while left > 0.001:
		var size := TILE_M if left >= TILE_M else 1.0
		found.append(Vector2(at, size))
		at += size
		left -= size
	return found


## The doors, with their axis, their width and the wall line they interrupt.
func _door_info() -> Array:
	var found := []
	for door: Dictionary in doors:
		var r := _rect(door.rect)
		var axis := "z"
		if r.size.x > r.size.y + 0.001:
			axis = "x"
		elif is_equal_approx(r.size.x, r.size.y):
			axis = _door_axis_from_edges(r, door)
		var width := r.size.x if axis == "x" else r.size.y
		var line := r.get_center().y if axis == "x" else r.get_center().x
		var lo := r.position.x if axis == "x" else r.position.y
		var hi := lo + width
		found.append({
			"axis": axis,
			"line": line,
			"lo": lo,
			"hi": hi,
			"width": width,
			"centre": r.get_center(),
			"between": door.between,
		})
	return found


## For a square door, the wall it interrupts is the edge of a piece it touches.
func _door_axis_from_edges(r: Rect2, door: Dictionary) -> String:
	for piece: Dictionary in pieces:
		if not door.between.has(piece.piece):
			continue
		var p := _rect(piece.rect)
		if is_equal_approx(p.position.x, r.position.x) or \
				is_equal_approx(p.position.x + p.size.x, r.position.x):
			return "z"
		if is_equal_approx(p.position.y, r.position.y) or \
				is_equal_approx(p.position.y + p.size.y, r.position.y):
			return "x"
	return "z"


func _opening(axis: String, line: float, lo: float, hi: float) -> bool:
	for door: Dictionary in _door_infos:
		if door.axis != axis or absf(float(door.line) - line) > 1.01:
			continue
		if hi > float(door.lo) + 0.01 and lo < float(door.hi) - 0.01:
			return true
	return false


func _add_door(info: Dictionary) -> void:
	var name := "door_%s_%s" % [info.axis, _size_name(info.width)]
	var at: Vector2 = info.centre
	var sprite := _sprite(name, project(at), 10, Color(1, 1, 1))
	_open_doors.append({
		"sprite": sprite,
		"info": info,
		"open": 0.0,
		"anchor": project(at),
	})


## The panels slide sideways when the character comes near, and fade as they go.
func _open_doors_by(delta: float) -> void:
	for entry: Dictionary in _open_doors:
		var info: Dictionary = entry.info
		var near: bool = player.distance_to(info.centre) <= DOOR_REACH_M
		entry.open = move_toward(float(entry.open), 1.0 if near else 0.0,
				DOOR_PER_S * delta)
		var offset: float = float(entry.open) * float(info.width) * DOOR_SLIDE
		var move := Vector2(offset, 0.0) if info.axis == "x" else Vector2(0.0, offset)
		var at: Vector2 = entry.anchor + (project(move) - project(Vector2.ZERO))
		var sprite: Sprite2D = entry.sprite
		sprite.position = at * PX_PER_UNIT - ANCHOR_PX
		sprite.modulate.a = 1.0 - 0.62 * float(entry.open)


func _update_character() -> void:
	if _character == null:
		return
	var frame := 0
	if _walking:
		_walk_time += get_process_delta_time()
		frame = int(_walk_time / WALK_FRAME_S) % 2
	else:
		_walk_time = 0.0
	if frame != _frame:
		_frame = frame
		_character.texture = _textures.get("character_%d_%d" % [_facing, frame])
	var p := project(player)
	_character.position = p * PX_PER_UNIT - ANCHOR_PX


func _face(delta: Vector2) -> void:
	if absf(delta.x) >= absf(delta.y):
		_facing = 0 if delta.x > 0.0 else 2
	else:
		_facing = 1 if delta.y > 0.0 else 3
	_frame = -1


func _sprite(name: String, projected: Vector2, layer: int, tint: Color) -> Sprite2D:
	var sprite := Sprite2D.new()
	sprite.texture = _textures.get(name)
	sprite.centered = false
	sprite.position = projected * PX_PER_UNIT - ANCHOR_PX
	sprite.z_index = layer
	sprite.modulate = tint
	sprite.set_meta("sprite", name)
	_world.add_child(sprite)
	return sprite


func _posts(screens: Array) -> Array:
	var found := []
	var bridge := _piece("bridge")
	if not bridge.is_empty():
		found.append({
			"screen": "data",
			"designation": "screen.data",
			"where": "bridge",
			"piece": "bridge",
			"position": _centre(bridge),
		})
	for piece: Dictionary in pieces:
		if piece.kind != "module_bay" or not piece.has("module"):
			continue
		for screen: Dictionary in screens:
			if screen.where == piece.module:
				found.append({
					"screen": screen.screen,
					"designation": screen.designation,
					"where": piece.module,
					"piece": piece.piece,
					"position": _centre(piece),
				})
				break
	return found


func _piece(piece_id: String) -> Dictionary:
	for piece: Dictionary in pieces:
		if piece.piece == piece_id:
			return piece
	return {}


func _piece_at(point: Vector2) -> Dictionary:
	for piece: Dictionary in pieces:
		if _rect(piece.rect).has_point(point):
			return piece
	return {}


func _centre(piece: Dictionary) -> Vector2:
	if piece.is_empty():
		return Vector2.ZERO
	var rect: Array = piece.rect
	return Vector2(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5)


func _name_of(piece: Dictionary) -> String:
	if piece.is_empty():
		return ""
	match piece.kind:
		"module_bay":
			if piece.has("module"):
				var designation: String = modules.get(piece.module, "")
				if designation.is_empty():
					designation = "module." + piece.module
				return texts.text(designation)
			return texts.text("interior.place_libre")
		"system_room":
			return texts.text("system_category." + piece.category)
		_:
			return texts.text("interior.piece." + piece.kind)


func _rect(values: Array) -> Rect2:
	return Rect2(values[0], values[1], values[2], values[3])


func _load_textures() -> void:
	_textures = {}
	for name: String in SPRITE_NAMES:
		var texture: Texture2D = load("res://assets/deck/%s.png" % name)
		if texture != null:
			_textures[name] = texture


func _relayout() -> void:
	if _world == null:
		return
	_world.scale = Vector2.ONE * (zoom / PX_PER_UNIT)
	var centre := size * 0.5
	_world.position = centre - camera_center * zoom
	queue_redraw()
