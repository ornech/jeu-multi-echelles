extends Node2D
## The visit of a port seen from above (specs/noyau/visite-d-un-port.md): pick an establishment of
## a layout, walk in its plan. Run with the layout file as argument, after `--`.

const PortPlan := preload("res://visit/port_plan.gd")
const PlanBoard := preload("res://visit/plan_board.gd")
const FurnitureDrawing := preload("res://visit/furniture_drawing.gd")
const Texts := preload("res://scripts/texts.gd")

## Pixels per metre of the drawing.
const PPM := 32.0
const WALKING := 1.8
const HASTE := 4.0
const ZOOM_STEP := 1.15
const ZOOM_MIN := 0.15
const ZOOM_MAX := 4.0

## Left the port, when the visit is part of another scene.
signal closed

## Set before entering the tree by the scene that opens the visit of one port: `base`, one entry of
## the `bases` of a layout, empty when there is no plan of it.
var embedded := false
var base: Dictionary = {}

var _texts := Texts.new()
var _bases: Array = []
var _plan: PortPlan
var _at := Vector2.ZERO
var _heading := Vector2.UP

@onready var _camera: Camera2D = $Camera
@onready var _list: ItemList = $Screen/Bases
@onready var _title: Label = $Screen/Title
@onready var _hint: Label = $Screen/Hint
@onready var _board: PlanBoard = $Screen/Board


func _ready() -> void:
	_list.item_activated.connect(_enter)
	_list.item_clicked.connect(func(index: int, _position: Vector2, button: int) -> void:
		if button == MOUSE_BUTTON_LEFT:
			_enter(index))
	if embedded:
		_list.hide()
		if base.is_empty():
			_title.text = _texts.text("client.port_visit.no_plan")
			_hint.text = _texts.text("client.port_visit.back")
		else:
			_open(base)
		return
	var args := OS.get_cmdline_user_args()
	var text := FileAccess.get_file_as_string(args[0]) if not args.is_empty() else ""
	var layout: Variant = JSON.parse_string(text) if not text.is_empty() else null
	if not layout is Dictionary or not layout.has("bases"):
		push_error("port visit: no layout; see specs/noyau/visite-d-un-port.md")
		get_tree().quit(1)
		return
	_bases = layout.bases
	for base: Dictionary in _bases:
		_list.add_item("%s (%d)" % [base.name, int(base.docks)])
	_leave()


func _process(delta: float) -> void:
	if _plan == null or _board.visible:
		return
	var way := Vector2(_axis(KEY_A, KEY_LEFT, KEY_D, KEY_RIGHT),
			_axis(KEY_W, KEY_UP, KEY_S, KEY_DOWN))
	if way == Vector2.ZERO:
		return
	_heading = way.normalized()
	var speed := WALKING * (HASTE if Input.is_physical_key_pressed(KEY_SHIFT) else 1.0)
	_move_to(_plan.step(_at, _heading * speed * delta))


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and event.physical_keycode == KEY_ESCAPE:
		if _board.visible:
			_board.close()
		else:
			_leave()
	elif _plan != null and (event.is_action_pressed("ui_accept")
			or (event is InputEventKey and event.pressed and not event.echo
					and event.physical_keycode == KEY_E)):
		_use()
	elif not _board.visible and event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			_zoom(ZOOM_STEP)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_zoom(1.0 / ZOOM_STEP)


## Reads the plan board within reach, else takes the lift.
func _use() -> void:
	if _board.visible:
		_board.close()
	elif _plan.board_near(_at):
		_board.show_plan(_plan, _at)
	else:
		_move_to(_plan.across_lift(_at))


func _enter(index: int) -> void:
	_open(_bases[index])


func _open(port: Dictionary) -> void:
	_plan = PortPlan.new(port)
	_move_to(_arrival())
	_camera.zoom = Vector2.ONE
	_list.hide()
	_list.release_focus()
	_title.text = " · ".join(_plan.sign_lines)
	_title.add_theme_color_override("font_color", _plan.style.accent)


func _move_to(at: Vector2) -> void:
	_at = at
	_camera.position = at * PPM
	if _plan.board_near(at):
		_hint.text = _texts.text("client.port_visit.consult")
	else:
		var away := _texts.text("client.port_visit.back") if embedded else ""
		_hint.text = _texts.text("client.port_visit.lift") if _plan.across_lift(at) != at else away
	queue_redraw()


## One comes from a ship by a dock of the port, else starts at its centre.
func _arrival() -> Vector2:
	if embedded:
		for module: Dictionary in _plan.modules:
			if module.role == "berth":
				return module.centre
	return _plan.modules[0].centre


func _leave() -> void:
	if embedded:
		closed.emit()
		return
	_plan = null
	_board.close()
	_title.text = ""
	_hint.text = ""
	_camera.position = Vector2.ZERO
	_camera.zoom = Vector2.ONE
	_list.show()
	_list.grab_focus()
	if _list.item_count > 0 and not _list.is_anything_selected():
		_list.select(0)
	queue_redraw()


## Physical keys: WASD is ZQSD on a French keyboard.
func _axis(less: Key, less_arrow: Key, more: Key, more_arrow: Key) -> float:
	var back := Input.is_physical_key_pressed(less) or Input.is_physical_key_pressed(less_arrow)
	var on := Input.is_physical_key_pressed(more) or Input.is_physical_key_pressed(more_arrow)
	return float(on) - float(back)


func _zoom(factor: float) -> void:
	_camera.zoom = (_camera.zoom * factor).clampf(ZOOM_MIN, ZOOM_MAX)


## In a station only the zone of the walker is drawn, the ring three times so that its ends meet.
func _draw() -> void:
	if _plan == null:
		return
	var ringed := _plan.on_ring(_at)
	for turn: float in [-1.0, 0.0, 1.0] if ringed else [0.0]:
		draw_set_transform(Vector2(turn * _plan.ring.size.x * PPM, 0.0))
		_draw_zone(ringed)
	draw_set_transform(Vector2.ZERO)
	if _plan.on_ring(_plan.modules[0].centre) == ringed:
		_draw_sign(_plan.modules[0].centre)
	var centre := _at * PPM
	draw_circle(centre, PortPlan.RADIUS * PPM, Color("5fe0f0"))
	draw_line(centre, centre + _heading * PortPlan.RADIUS * PPM * 1.8, Color("5fe0f0"), 3.0)


## The ring when `ringed`, else what is not the ring: the hub, or the whole port on the ground.
func _draw_zone(ringed: bool) -> void:
	for room: Dictionary in _plan.rooms:
		if _plan.on_ring((room.rect as Rect2).get_center()) != ringed:
			continue
		var colour: Color = PortPlan.ROLE_COLOURS.get(room.role, Color.GRAY)
		# The material of the port, tinted by what the room is for.
		var ground: Color = _plan.style.floor
		draw_rect(_pixels(room.rect), ground.lerp(colour, 0.22))
		_draw_wear(room.rect)
		var stripe := _pixels(room.rect).grow(-0.2 * PPM)
		if stripe.has_area():
			draw_rect(stripe, Color(_plan.style.accent, 0.55), false, 3.0)
	for door: Dictionary in _plan.doorways:
		var vertical: bool = door.axis == "v"
		var from := Vector2(door.line, door.lo) if vertical else Vector2(door.lo, door.line)
		var to := Vector2(door.line, door.hi) if vertical else Vector2(door.hi, door.line)
		if _plan.on_ring((from + to) * 0.5) == ringed:
			draw_line(from * PPM, to * PPM, _plan.style.accent, 4.0)
	for wall: Rect2 in _plan.walls:
		if _plan.on_ring(wall.get_center()) == ringed:
			draw_rect(_pixels(wall), _plan.style.walls)
	for item: Dictionary in _plan.furniture:
		if _plan.on_ring((item.rect as Rect2).get_center()) == ringed:
			FurnitureDrawing.paint(self, item.kind, _pixels(item.rect), item.variant)
	for board: Vector2 in _plan.boards:
		if _plan.on_ring(board) == ringed:
			_draw_board(board)
	var font := ThemeDB.fallback_font
	for module: Dictionary in _plan.modules:
		if _plan.on_ring(module.centre) != ringed:
			continue
		var width := font.get_string_size(module.function, HORIZONTAL_ALIGNMENT_LEFT, -1, 18).x
		draw_string(font, module.centre * PPM - Vector2(width * 0.5, 0.0), module.function,
				HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color(1, 1, 1, 0.55))


## Stains of a worn floor: their places come from the square of the floor, so they never move.
func _draw_wear(room: Rect2) -> void:
	for x in range(floori(room.position.x), floori(room.end.x)):
		for y in range(floori(room.position.y), floori(room.end.y)):
			var mark := posmod(hash(Vector2i(x, y)), 10000)
			if mark % 100 >= int(_plan.style.wear):
				continue
			var spot := Vector2(x, y) + Vector2(mark / 100 % 10, mark / 1000) * 0.08 + Vector2(0.14, 0.14)
			draw_circle(spot * PPM, (0.08 + 0.02 * (mark % 7)) * PPM, Color(0, 0, 0, 0.28))


## A plan board: a post bearing a small plan.
func _draw_board(at: Vector2) -> void:
	var post := _pixels(Rect2(at - Vector2(0.55, 0.55), Vector2(1.1, 1.1)))
	draw_rect(post, Color(0.05, 0.06, 0.08))
	draw_rect(post, _plan.style.accent, false, 3.0)
	for cell: Rect2 in [Rect2(0.16, 0.16, 0.34, 0.46), Rect2(0.58, 0.16, 0.34, 0.2),
			Rect2(0.58, 0.44, 0.34, 0.18)]:
		draw_rect(Rect2(post.position + cell.position * post.size, cell.size * post.size),
				Color(_plan.style.accent, 0.7))
	var word := _texts.text("client.port_visit.plan_sign")
	var font := ThemeDB.fallback_font
	var width := font.get_string_size(word, HORIZONTAL_ALIGNMENT_LEFT, -1, 11).x
	draw_string(font, post.position + Vector2((post.size.x - width) * 0.5, post.size.y - 3.0), word,
			HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color.WHITE)


## The name of the port and who holds it, above the centre of the port.
func _draw_sign(centre: Vector2) -> void:
	var font := ThemeDB.fallback_font
	var sizes: Array[int] = [36, 18]
	var widths: Array[float] = []
	for line in _plan.sign_lines.size():
		widths.append(font.get_string_size(_plan.sign_lines[line], HORIZONTAL_ALIGNMENT_LEFT, -1,
				sizes[line]).x)
	var plate := Vector2(float(widths.max()) + 32.0, 76.0 if widths.size() > 1 else 52.0)
	var at := centre * PPM - Vector2(plate.x * 0.5, plate.y + 1.0 * PPM)
	draw_rect(Rect2(at, plate), Color(0.05, 0.06, 0.08, 0.85))
	draw_rect(Rect2(at, plate), _plan.style.accent, false, 3.0)
	var down := 0.0
	for line in _plan.sign_lines.size():
		down += sizes[line] + 6.0
		draw_string(font, at + Vector2((plate.x - widths[line]) * 0.5, down), _plan.sign_lines[line],
				HORIZONTAL_ALIGNMENT_LEFT, -1, sizes[line],
				_plan.style.accent if line == 0 else Color(1, 1, 1, 0.8))


func _pixels(rect: Rect2) -> Rect2:
	return Rect2(rect.position * PPM, rect.size * PPM)
