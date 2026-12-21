extends Node2D
## Standalone local preview of the same passer controller used by the port.

const Texts := preload("res://scripts/texts.gd")
const PortPlan := preload("res://deck/port_plan.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const DeckDrawing := preload("res://deck/deck_drawing.gd")
const Passers := preload("res://deck/port_passers.gd")
const PX := 96.0

@export_file("*.json") var layout_path := "res://data/canteen_preview.json"
@export_range(1, 12) var passer_count := 4
var _passers: Passers
var _plan: DeckPlan
var _camera: Camera2D
var _status: Label
var _paused := false
var _speed := 1.0
var _canteen_room := ""
var _variant := 0
var _standard := false
var _texts := Texts.new()
var _restarting := false


func _ready() -> void:
	_build()


func _build() -> void:
	RenderingServer.set_default_clear_color(Color("18212a"))
	var layout: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(layout_path))
	var variant := _variant
	var standard := _standard
	var profile_data: Dictionary = layout.profiles[1 if standard else 0]
	for module: Dictionary in layout.modules:
		if module.function == "cantine":
			module["furniture_variant"] = variant
			module.module = profile_data.module
			module.rect = profile_data.rect
	var display: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
	_plan = DeckPlan.new(PortPlan.build(layout, 0, {}), display)
	var grid := WalkGrid.new(_plan, 0.1)
	var drawing := DeckDrawing.new()
	add_child(drawing)
	drawing.build(_plan)
	_passers = Passers.new()
	_passers.configure(_plan, grid, layout)
	add_child(_passers)
	for module: Dictionary in layout.modules:
		if module.function == "cantine":
			_canteen_room = "port_%d_room" % int(module.id)
	var entries: Array = []
	for slot in passer_count:
		entries.append({"slot": slot, "room": _canteen_room, "alive": true})
	_passers.sync(entries, {})
	_camera = Camera2D.new()
	var bounds := Rect2()
	for piece: Dictionary in _plan.pieces:
		bounds = piece.rect if bounds.size == Vector2.ZERO else bounds.merge(piece.rect)
	if not _canteen_room.is_empty():
		bounds = (_plan.piece_named(_canteen_room).rect as Rect2).grow(0.7)
	_camera.position = bounds.get_center() * PX
	var viewport := get_viewport_rect().size
	var scale_value := minf(viewport.x / (bounds.size.x * PX + 120.0), (viewport.y - 150.0) / (bounds.size.y * PX + 120.0))
	_camera.zoom = Vector2.ONE * scale_value
	_camera.position.y -= 70.0 / scale_value
	add_child(_camera)
	var ui := CanvasLayer.new()
	add_child(ui)
	var panel := VBoxContainer.new()
	panel.position = Vector2(18, 12)
	ui.add_child(panel)
	var title := Label.new()
	title.add_theme_font_size_override("font_size", 22)
	panel.add_child(title)
	var controls := HFlowContainer.new()
	controls.custom_minimum_size.x = 1000
	panel.add_child(controls)
	var pause := Button.new()
	pause.text = _texts.text("canteen.preview.pause")
	pause.pressed.connect(func() -> void: _paused = not _paused)
	controls.add_child(pause)
	var speed := Button.new()
	speed.text = _texts.text("canteen.preview.speed")
	speed.pressed.connect(func() -> void: _speed = 4.0 if _speed == 1.0 else 1.0)
	controls.add_child(speed)
	var alarm := Button.new()
	alarm.text = _texts.text("canteen.preview.alarm")
	alarm.pressed.connect(func() -> void: _passers.on_shot(_plan.centre_of(_canteen_room), _canteen_room))
	controls.add_child(alarm)
	var reset := Button.new()
	reset.text = _texts.text("canteen.preview.reset")
	reset.pressed.connect(func() -> void: _restart.call_deferred())
	controls.add_child(reset)
	var next_layout := Button.new()
	next_layout.text = _texts.text("canteen.preview.next")
	next_layout.pressed.connect(func() -> void:
		_variant = (variant + 1) % 3
		_restart.call_deferred())
	controls.add_child(next_layout)
	var room_size := Button.new()
	room_size.text = _texts.text("canteen.preview.size_toggle")
	room_size.pressed.connect(func() -> void:
		_standard = not standard
		_restart.call_deferred())
	controls.add_child(room_size)
	var layouts: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/canteen_layouts.json"))
	var profile := str(profile_data.furniture_profile)
	title.text = _texts.text("canteen.preview.title", {
		"size": _texts.text("canteen.preview.size", {"width": int(profile_data.rect[2]) / 1000, "height": int(profile_data.rect[3]) / 1000}),
		"layout": _texts.text(str(layouts[profile][variant].name))})
	_status = Label.new()
	panel.add_child(_status)
	var help := Label.new()
	help.text = _texts.text("canteen.preview.help")
	panel.add_child(help)


func _process(delta: float) -> void:
	if _passers == null:
		return
	if not _paused:
		_passers.advance(minf(delta, 0.1) * _speed)
	var text: Array[String] = []
	for slot in passer_count:
		var state: Dictionary = _passers.canteen_activity_of(slot)
		var phase := str(state.get("phase", "walk"))
		text.append(_texts.text("canteen.preview.person", {"number": slot + 1, "phase": _texts.text("canteen.phase." + phase)}))
	_status.text = " · ".join(text)
	var direction := Vector2.ZERO
	if Input.is_physical_key_pressed(KEY_LEFT): direction.x -= 1.0
	if Input.is_physical_key_pressed(KEY_RIGHT): direction.x += 1.0
	if Input.is_physical_key_pressed(KEY_UP): direction.y -= 1.0
	if Input.is_physical_key_pressed(KEY_DOWN): direction.y += 1.0
	_camera.position += direction * delta * 500.0 / _camera.zoom.x


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			_camera.zoom = Vector2.ONE * minf(2.0, _camera.zoom.x * 1.15)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_camera.zoom = Vector2.ONE * maxf(0.15, _camera.zoom.x / 1.15)


func _restart() -> void:
	if _restarting:
		return
	_restarting = true
	_paused = true
	while _passers.paths_pending():
		await get_tree().process_frame
	await get_tree().process_frame
	for child: Node in get_children():
		child.free()
	_paused = false
	_speed = 1.0
	_build()
	_restarting = false
