extends Control
## The deck of the vessel, drawn from the view `vessel` alone (specs/noyau/interieur-du-vaisseau.md).
## The view gives rectangles, names and posts; the client keeps only the appearance. Walking is a
## local display (IJ3): nothing is written, no request is sent.

const Texts := preload("res://scripts/texts.gd")

## Constants of appearance (VD3): the client owns them, the world never sends them.
const MARGIN_PX := 24.0
const WALL_PX := 2.0
const POST_RADIUS_M := 1.2
const POST_REACH_M := 2.0
const CHARACTER_RADIUS_M := 0.6
const SPEED_M_PER_S := 4.0
const FLOOR := Color("0d1117")
const PIECE_FLOOR := Color("1b242d")
const CORRIDOR_FLOOR := Color("161e26")
const BAY_FLOOR := Color("1f2b36")
const ROOM_FLOOR := Color("212a31")
const WALL := Color("6f7d8c")
const DOOR := Color("c9a86a")
const POST := Color(0.45, 0.75, 1.0, 0.3)
const CHARACTER := Color("f2f4f6")
const LABEL := Color("c8d2dd")
const FONT_SIZE := 12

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
## One entry per post: `{screen, where, piece, position}`; position in metres.
var posts: Array = []
## Where the character stands, in metres; walking never leaves the drawn deck.
var player := Vector2.ZERO
## The piece the character now stands in, by identifier.
var player_piece := ""

var _labels: Array[Label] = []
var _scale := 1.0
var _origin := Vector2.ZERO


func _ready() -> void:
	resized.connect(_relayout)


## Takes the plan, the screens and the modules of a view that conforms.
func setup(plan: Dictionary, screens: Array, aboard: Array, view_texts: Texts) -> void:
	texts = view_texts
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
	for label: Label in _labels:
		label.queue_free()
	_labels = []
	for piece: Dictionary in pieces:
		var label := Label.new()
		label.text = piece_name(piece.piece)
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		label.add_theme_color_override("font_color", LABEL)
		label.add_theme_font_size_override("font_size", FONT_SIZE)
		add_child(label)
		_labels.append(label)
	_relayout()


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


## The screen of the post the character stands at, or empty (only DATA opens).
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
	if is_walkable(target):
		player = target
	elif is_walkable(Vector2(target.x, player.y)):
		player = Vector2(target.x, player.y)
	elif is_walkable(Vector2(player.x, target.y)):
		player = Vector2(player.x, target.y)
	else:
		return
	queue_redraw()
	var piece := _piece_at(player)
	if not piece.is_empty() and piece.piece != player_piece:
		player_piece = piece.piece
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


func _draw() -> void:
	if hull == Vector2.ZERO or _scale <= 0.0:
		return
	draw_rect(Rect2(_origin, hull * _scale), FLOOR)
	for piece: Dictionary in pieces:
		draw_rect(_screen_rect(piece.rect), _floor(piece.kind))
	for piece: Dictionary in pieces:
		draw_rect(_screen_rect(piece.rect), WALL, false, WALL_PX)
	for door: Dictionary in doors:
		draw_rect(_screen_rect(door.rect), DOOR, true)
	for post: Dictionary in posts:
		draw_circle(_to_screen(post.position), maxf(4.0, POST_RADIUS_M * _scale), POST)
	draw_circle(_to_screen(player), maxf(3.0, CHARACTER_RADIUS_M * _scale), CHARACTER)


func _posts(screens: Array) -> Array:
	var found := []
	var bridge := _piece("bridge")
	if not bridge.is_empty():
		found.append({
			"screen": "data",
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


func _floor(kind: String) -> Color:
	match kind:
		"corridor":
			return CORRIDOR_FLOOR
		"module_bay":
			return BAY_FLOOR
		"system_room":
			return ROOM_FLOOR
		_:
			return PIECE_FLOOR


func _rect(values: Array) -> Rect2:
	return Rect2(values[0], values[1], values[2], values[3])


func _screen_rect(values: Array) -> Rect2:
	return Rect2(_to_screen(Vector2(values[0], values[1])),
			Vector2(values[2], values[3]) * _scale)


func _to_screen(point: Vector2) -> Vector2:
	return _origin + point * _scale


func _relayout() -> void:
	var usable := size - Vector2(MARGIN_PX * 2.0, MARGIN_PX * 2.0)
	if usable.x <= 0.0 or usable.y <= 0.0 or hull.x <= 0.0 or hull.y <= 0.0:
		_scale = 0.0
		return
	_scale = minf(usable.x / hull.x, usable.y / hull.y)
	_origin = (size - hull * _scale) * 0.5
	for index in _labels.size():
		var label := _labels[index]
		label.size = label.get_minimum_size()
		label.position = _to_screen(_centre(pieces[index])) - label.size * 0.5
	queue_redraw()
