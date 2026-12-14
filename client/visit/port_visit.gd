extends Node2D
## The visit of a port seen from above (specs/noyau/visite-d-un-port.md): pick a ground base of a
## layout, walk in its plan. Run with the layout file as argument, after `--`.

const PortPlan := preload("res://visit/port_plan.gd")

## Pixels per metre of the drawing.
const PPM := 32.0
const WALKING := 1.8
const HASTE := 4.0
const ZOOM_STEP := 1.15
const ZOOM_MIN := 0.15
const ZOOM_MAX := 4.0
## Colours of the roles of a layout, those of the page of the plans.
const ROLE_COLOURS := {"circulation": Color("8c99a6"), "authority": Color("e8a35c"),
		"service": Color("7fc8a9"), "berth": Color("7e9fd6")}

var _bases: Array = []
var _plan: PortPlan
var _at := Vector2.ZERO
var _heading := Vector2.UP

@onready var _camera: Camera2D = $Camera
@onready var _list: ItemList = $Screen/Bases
@onready var _title: Label = $Screen/Title


func _ready() -> void:
	_list.item_activated.connect(_enter)
	_list.item_clicked.connect(func(index: int, _position: Vector2, button: int) -> void:
		if button == MOUSE_BUTTON_LEFT:
			_enter(index))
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
	if _plan == null:
		return
	var way := Vector2(_axis(KEY_A, KEY_LEFT, KEY_D, KEY_RIGHT),
			_axis(KEY_W, KEY_UP, KEY_S, KEY_DOWN))
	if way == Vector2.ZERO:
		return
	_heading = way.normalized()
	var speed := WALKING * (HASTE if Input.is_physical_key_pressed(KEY_SHIFT) else 1.0)
	_at = _plan.step(_at, _heading * speed * delta)
	_camera.position = _at * PPM
	queue_redraw()


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and event.physical_keycode == KEY_ESCAPE:
		_leave()
	elif event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			_zoom(ZOOM_STEP)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_zoom(1.0 / ZOOM_STEP)


func _enter(index: int) -> void:
	_plan = PortPlan.new(_bases[index])
	_at = _plan.modules[0].centre
	_camera.position = _at * PPM
	_camera.zoom = Vector2.ONE
	_list.hide()
	_list.release_focus()
	_title.text = str(_bases[index].name)
	queue_redraw()


func _leave() -> void:
	_plan = null
	_title.text = ""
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


func _draw() -> void:
	if _plan == null:
		return
	for room: Dictionary in _plan.rooms:
		var colour: Color = ROLE_COLOURS.get(room.role, Color.GRAY)
		draw_rect(_pixels(room.rect), colour.darkened(0.65))
	for door: Dictionary in _plan.doorways:
		var vertical: bool = door.axis == "v"
		var from := Vector2(door.line, door.lo) if vertical else Vector2(door.lo, door.line)
		var to := Vector2(door.line, door.hi) if vertical else Vector2(door.hi, door.line)
		draw_line(from * PPM, to * PPM, Color("e2a04b"), 2.0)
	for wall: Rect2 in _plan.walls:
		draw_rect(_pixels(wall), Color("d8dee4"))
	var font := ThemeDB.fallback_font
	for module: Dictionary in _plan.modules:
		var width := font.get_string_size(module.function, HORIZONTAL_ALIGNMENT_LEFT, -1, 18).x
		draw_string(font, module.centre * PPM - Vector2(width * 0.5, 0.0), module.function,
				HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color(1, 1, 1, 0.55))
	var centre := _at * PPM
	draw_circle(centre, PortPlan.RADIUS * PPM, Color("5fe0f0"))
	draw_line(centre, centre + _heading * PortPlan.RADIUS * PPM * 1.8, Color("5fe0f0"), 3.0)


func _pixels(rect: Rect2) -> Rect2:
	return Rect2(rect.position * PPM, rect.size * PPM)
