extends Control
## Throwaway mock-up: the post of the engine room, with the engine display and the fuel gauge. It
## reads the same flight as the cockpit.

const MfdUnit := preload("res://mfd/mfd_unit.gd")
const Propulsion := preload("res://mfd/propulsion.gd")
const BoardState := preload("res://mfd/board_state.gd")
const Gauge := preload("res://engine/gauge.gd")
const PanelButton := preload("res://panel_button.gd")

signal leave

const SIZE := Vector2(1600, 900)
const SCREEN := Rect2(150, 50, 800, 800)
const GAUGE_HOUSING := Rect2(1070, 50, 450, 700)

## The cockpit, which holds the flight: data, vessel, time and sensors.
var flight: Control
var unit: MfdUnit
var gauge := Gauge.new()
var _fade := 1.0
var _since_redraw := 0.0


func _ready() -> void:
	size = SIZE
	unit = MfdUnit.new(false)
	unit.screen.data = flight.data
	unit.screen.board = flight.board
	unit.screen.vessel = flight.vessel
	unit.screen.message = flight.message
	unit.screen.page = "PROP"
	add_child(unit)
	unit.place(SCREEN)
	unit.key_pressed.connect(unit.refresh)
	gauge.position = GAUGE_HOUSING.position + Vector2(0, 50)
	gauge.size = Vector2(GAUGE_HOUSING.size.x, 480)
	add_child(gauge)
	var test := PanelButton.make(self, "TEST JAUGE", gauge.start_test)
	test.position = Vector2(GAUGE_HOUSING.get_center().x - 110, 650)
	test.size = Vector2(220, 60)
	test.add_theme_font_size_override("font_size", 20)
	var quit := PanelButton.make(self, "QUITTER LE PUPITRE", func() -> void: leave.emit())
	quit.position = Vector2(GAUGE_HOUSING.get_center().x - 110, 790)
	quit.size = Vector2(220, 40)


## Called each time the character comes to the post.
func enter() -> void:
	_fade = 1.0
	_since_redraw = 1.0
	unit.refresh()
	_read()
	gauge.shown = gauge.level


func _process(delta: float) -> void:
	if not is_visible_in_tree():
		return
	_fade = move_toward(_fade, 0.0, delta * 2.6)
	_since_redraw += delta
	if _since_redraw >= 0.2:
		_since_redraw = 0.0
		unit.screen.time_ms = flight.time_ms
		unit.screen.queue_redraw()
		_read()
	gauge.advance(delta)
	queue_redraw()


func _unhandled_input(event: InputEvent) -> void:
	if is_visible_in_tree() and event is InputEventKey and event.pressed and not event.echo \
			and event.keycode == KEY_T:
		gauge.start_test()


## The gauge shows what the ship receives, like the display beside it.
func _read() -> void:
	if not flight.message.is_empty():
		return
	var board: BoardState = flight.board
	var received := board.received_ms("propulsion", flight.time_ms)
	var now := Propulsion.reading(flight.data, flight.vessel, received)
	gauge.capacity = now.capacity
	gauge.level = clampf(now.fuel / now.capacity, 0.0, 1.0)
	gauge.arrival = now.arrival_fuel / now.capacity if now.thrusting else -1.0
	var state := board.state_of("propulsion")
	gauge.lost_since = flight.data.date_text(received).substr(11) if state == BoardState.LOST \
			else ""
	gauge.doubtful = state == BoardState.DOUBTFUL


func _draw() -> void:
	draw_polygon(PackedVector2Array([Vector2.ZERO, Vector2(SIZE.x, 0), SIZE, Vector2(0, SIZE.y)]),
			PackedColorArray([Color("1c232b"), Color("1c232b"), Color("2b3540"),
			Color("2b3540")]))
	_housing(SCREEN.grow_individual(72, 20, 72, 20))
	draw_rect(SCREEN.grow(3.0), Color("05080a"))
	_housing(GAUGE_HOUSING)
	var font := ThemeDB.fallback_font
	var tanks := 0
	if flight.message.is_empty():
		for system: Dictionary in flight.vessel.systemes:
			for module: Dictionary in system.modules:
				tanks += int(module.modele == "fuel_tank")
	draw_string(font, GAUGE_HOUSING.position + Vector2(0, 34), "JAUGE DU RÉSERVOIR%s" % (
			"" if tanks == 1 else "S (%d)" % tanks), HORIZONTAL_ALIGNMENT_CENTER,
			GAUGE_HOUSING.size.x, 18, Color("c3ced8"))
	draw_string(font, Vector2(GAUGE_HOUSING.position.x, 735), "T · tester      E · quitter",
			HORIZONTAL_ALIGNMENT_CENTER, GAUGE_HOUSING.size.x, 12, Color("6c7985"))
	draw_rect(Rect2(Vector2.ZERO, SIZE), Color(0, 0, 0, _fade))


func _housing(area: Rect2) -> void:
	var box := StyleBoxFlat.new()
	box.bg_color = Color("0e1318")
	box.border_color = Color("48545f")
	box.set_border_width_all(2)
	box.set_corner_radius_all(12)
	box.shadow_color = Color(0, 0, 0, 0.45)
	box.shadow_size = 14
	draw_style_box(box, area)
