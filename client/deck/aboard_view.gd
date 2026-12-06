extends SubViewportContainer
## The aboard view (specs/noyau/bord-du-vaisseau.md, 3.4): the character in its vessel, seen from
## above as in `tools/deck`, drawn from the plan of the last `aboard` message. The character walks
## freely in its room; that position is display only. Crossing a door into another room asks the
## server to move there (`move_requested`); the world knows only the room. No genre, class nor room
## is named here: all come from the message and from `client/data/bord.json`.

signal move_requested(room: String)
signal console_used
signal cargo_used(index: int)
signal cargo_delivery_requested(container: int, quantity: int)
## An order to the crew member numbered `member` (specs/noyau/marche-de-l-equipage.md, 3.7):
## `room` only for an order that names one, empty otherwise.
signal order_requested(member: int, kind: String, room: String)

const DeckPlan := preload("res://deck/deck_plan.gd")
const DeckDrawing := preload("res://deck/deck_drawing.gd")
const DeckLights := preload("res://deck/deck_lights.gd")
const Door := preload("res://deck/door.gd")
const Avatar := preload("res://deck/avatar.gd")
const Layer := preload("res://deck/layer.gd")
const Texts := preload("res://scripts/texts.gd")
const STATION_PLAN := "res://data/station_kourou.json"
const WalkGrid := preload("res://deck/walk_grid.gd")
const Crowd := preload("res://deck/crowd.gd")
const Places := preload("res://deck/places.gd")
const Stroll := preload("res://deck/stroll.gd")
const Bubble := preload("res://deck/bubble.gd")

const SETTINGS := "res://data/bord.json"
## The interior scenes of the classes (specs/noyau/amenagement-des-classes.md, 3.3).
const INTERIORS := "res://interieurs"
const PX := 96.0
enum AccessState { DOCKED, FLIGHT }
const SPEED := 2.8
const DOOR_REACH := 1.5
const DOOR_LEAVE := 1.9
## Distance to the console's desk under which E opens its screens, in metres (3.5).
const CONSOLE_REACH := 1.0
const ZOOM_MIN := 0.3
const ZOOM_MAX := 1.8
const ZOOM_START := 1.0
const AMBIENT := Color(0.44, 0.49, 0.60)
const CREW_SUITS: Array[Color] = [Color("4a7f9c"), Color("8a6d4a"), Color("5f7d55"),
		Color("7a5a7f"), Color("9c5a4a")]

var texts: Texts
## `waiting`, `aboard`, `ashore` or `ended`.
var state := "waiting"
var plan: DeckPlan
## Where the character is drawn, in metres.
var position_m := Vector2.ZERO
## The room the character is drawn in.
var shown_room := ""
## The room the server last gave, empty while the character walks.
var server_room := ""
## The room a move was asked for and not yet reached; the room it left.
var pending := ""
var left_room := ""
## The translated reason of the last refused move, shown on one line.
var notice := ""
## No walking while the screens of the console are open.
var frozen := false
var avatar: Avatar
## Avatars of the other crew members, by name.
var crew_avatars := {}
## The crew members walking (specs/noyau/marche-de-l-equipage.md), by name.
var crowd: Crowd
## The menu of the orders (3.7): closed (empty), the kinds, or the rooms of an order that names one.
var order_menu := ""
## The name of the crew member the menu of the orders speaks to.
var order_to := ""
## The first room shown by the list of rooms.
var _rooms_from := 0
## The last entry of each crew member in the message `aboard`, by name.
var _crew_entries := {}
var cargo := []
var market := []
var outside := false
var carrying_container := -1
var cargo_positions := {}
var cargo_piece := ""
var dock_area := Rect2(-1.0, 9.5, 20.0, 2.5)
var delivery_area := Rect2(10.0, 9.5, 5.0, 2.0)
var _dock_layer: Layer
var _dock_detail_layer: Layer
var _airlock_indicator_layer: Layer
var _cargo_layer: Layer
var _drawing: DeckDrawing
var _station_drawing: DeckDrawing
var _station_plan: DeckPlan
var _star_layer: Layer
var _background_fill: ColorRect
var docked := true
var access_state: AccessState = AccessState.DOCKED
var dock_name := ""
var _star_offset := Vector2.ZERO
var _gangway_light_time := 0.0
var _airlock_indicator_time := 0.0
var doors: Array = []
var camera: Camera2D

var _settings: Dictionary
var _viewport: SubViewport
var _world: Node2D
var _plan_key := ""
## The name drawn over each crew member, upright whatever its heading.
var _crew_tags := {}
## The speech bubble over each crew member who spoke, by name.
var bubbles := {}
## The place of each crew member's task, and its moves around it, by name (3.3, 3.10).
var homes := {}
var strolls := {}
## The room of each crew member, by name.
var rooms := {}
var _places: Places
var _status: Label
var _place: Label
var _prompt: Label
## The interior scene of each class, by designation.
var interiors := {}
## The problems of the interiors already reported, each once.
var _reported := {}
var _vessel_pieces := {}


func _ready() -> void:
	stretch = true
	_settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	_find_interiors(INTERIORS)
	_viewport = SubViewport.new()
	_viewport.handle_input_locally = false
	add_child(_viewport)
	_status = _label(Vector2(24, 20), 18)
	_place = _label(Vector2(24, 20), 18)
	_prompt = _label(Vector2(24, 52), 15)
	_prompt.add_theme_color_override("font_color", Color("5fe0f0"))
	_show_state()


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE:
		for interior: Node in interiors.values():
			interior.free()


func _label(at: Vector2, size_px: int) -> Label:
	var label := Label.new()
	label.position = at
	label.add_theme_font_size_override("font_size", size_px)
	label.add_theme_color_override("font_color", Color("c8d2dd"))
	label.add_theme_color_override("font_outline_color", Color("05080c"))
	label.add_theme_constant_override("outline_size", 5)
	add_child(label)
	return label


## Takes one `aboard` message of the server.
func receive(message: Dictionary) -> void:
	if message.get("state") != "aboard":
		state = "ashore"
		cargo.clear()
		market.clear()
		_clear_world()
		_show_state()
		return
	var key := JSON.stringify([message.get("vessel_class"), message.get("plan")])
	var first := key != _plan_key
	if first:
		var class_key := str(message.get("vessel_class", ""))
		var received_plan: Dictionary = message.plan
		if message.plan.get("exterior_doors", []).size() >= 4:
			received_plan = _combined_plan(received_plan)
		_build(received_plan, class_key)
		_plan_key = key
	state = "aboard"
	var me: Dictionary = message.get("me", {})
	server_room = str(me.get("room", ""))
	if first:
		pending = ""
		_place_in(server_room)
	elif not server_room.is_empty() and not plan.piece_named(shown_room).get("local_only", false):
		if not pending.is_empty() and server_room == pending:
			pending = ""
			if shown_room != server_room:
				_ask(shown_room, server_room)
		elif pending.is_empty() and server_room != shown_room:
			_place_in(server_room)
	_crew_entries.clear()
	cargo = message.get("cargo", [])
	market = message.get("market", [])
	_sync_cargo_positions()
	if _cargo_layer != null:
		_cargo_layer.queue_redraw()
	for member: Dictionary in message.get("crew", []):
		_crew_entries[str(member.get("name", ""))] = member
	_show_crew(message.get("crew", []))
	_show_speech(message.get("speech", []), message.get("crew", []))
	_show_state()


## The feed of the server has ended.
func end() -> void:
	state = "ended"
	_show_state()


## The result of an order asked by `order_requested`: an accepted result shows nothing, the
## acknowledgement comes as speech; a refusal is shown, translated, on one line.
func order_result(answer: Dictionary) -> void:
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		notice = ""
	else:
		notice = texts.text(str(answer.get("reason", "client.feed_failed")), answer.get("params", {}))
	_show_state()


## The crew member within reach of an order (3.7): in the character's room, the nearest within the
## reach of the settings; empty when none is.
func listener() -> String:
	if plan == null or crowd == null:
		return ""
	var reach := float(_settings.orders.reach)
	var found := ""
	for name: String in crowd.walkers:
		var at: Vector2 = crowd.walkers[name].position_m
		var apart := at.distance_to(position_m)
		if apart < reach and plan.piece_at(at).get("piece", "") == shown_room:
			reach = apart
			found = name
	return found


## The visual room used for crew placement when the source room is too cramped.
func crew_display_room(room: String) -> String:
	var fallback: Dictionary = _settings.places.get("display_fallback", {})
	var source := plan.piece_named(room)
	if source.is_empty() or str(source.get("kind", "")) != str(fallback.get("from", "")):
		return room
	for piece: Dictionary in plan.pieces:
		if str(piece.get("kind", "")) == str(fallback.get("to", "")):
			return str(piece.get("piece", room))
	return room


## The key `code` in the menu of the orders, whether it was used: F opens or closes it, Escape
## closes it, digits choose.
func _order_key(code: Key) -> bool:
	if code == KEY_F:
		if not order_menu.is_empty():
			order_menu = ""
		elif not listener().is_empty():
			order_to = listener()
			order_menu = "kinds"
		else:
			return false
		_show_state()
		return true
	if order_menu.is_empty():
		return false
	if code == KEY_ESCAPE:
		order_menu = ""
		_show_state()
		return true
	if code < KEY_0 or code > KEY_9:
		return false
	_choose(int(code - KEY_0))
	_show_state()
	return true


func _choose(digit: int) -> void:
	var orders: Dictionary = _settings.orders
	if order_menu == "kinds":
		var kinds := _kinds()
		if digit < 1 or digit > kinds.size():
			return
		var kind: String = kinds[digit - 1]
		if kind == str(orders.with_room):
			order_menu = "rooms"
			_rooms_from = 0
			return
		_send(kind, "")
	elif order_menu == "rooms":
		if digit == 0:
			_rooms_from = _rooms_from + 9 if _rooms_from + 9 < plan.pieces.size() else 0
			return
		var index := _rooms_from + digit - 1
		if index < plan.pieces.size():
			_send(str(orders.with_room), str(plan.pieces[index].piece))


func _send(kind: String, room: String) -> void:
	var entry: Dictionary = _crew_entries.get(order_to, {})
	order_menu = ""
	if not entry.is_empty():
		order_requested.emit(int(entry.get("handle", 0)), kind, room)


## The kinds of the menu: the follow order becomes the release of a member who follows.
func _kinds() -> Array:
	var orders: Dictionary = _settings.orders
	var entry: Dictionary = _crew_entries.get(order_to, {})
	var kinds: Array = orders.kinds.duplicate()
	if str(entry.get("activity", "")) == str(orders.following):
		kinds[kinds.find(orders.following)] = orders.release
	return kinds


func _order_lines() -> PackedStringArray:
	var lines := PackedStringArray([texts.text("client.aboard.order_title", {"name": order_to})])
	if order_menu == "kinds":
		var kinds := _kinds()
		for i in kinds.size():
			lines.append("%d : %s" % [i + 1, texts.text("client.aboard.order." + str(kinds[i]))])
	else:
		for i in range(_rooms_from, mini(_rooms_from + 9, plan.pieces.size())):
			lines.append("%d : %s" % [i - _rooms_from + 1, room_name(str(plan.pieces[i].piece))])
		if plan.pieces.size() > 9:
			lines.append(texts.text("client.aboard.order_more"))
	lines.append(texts.text("client.aboard.order_cancel"))
	return lines


## The result of a move asked by `move_requested`: an `intent.result` or a refusal.
func move_result(answer: Dictionary) -> void:
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		notice = ""
		return
	var reason := str(answer.get("reason", "client.feed_failed"))
	notice = texts.text(reason, answer.get("params", {}))
	pending = ""
	_place_in(left_room)
	_show_state()


## The server answer to the automatic delivery of one caisson.
func delivery_result(answer: Dictionary) -> void:
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		carrying_container = -1
		outside = false
		_place_in(cargo_piece)
		notice = ""
	else:
		notice = texts.text(str(answer.get("reason", "client.feed_failed")),
				answer.get("params", {}))
	_show_state()


## Whether the character stands close enough to the console to use it (3.5).
func near_console() -> bool:
	if plan == null or plan.console.is_empty():
		return false
	var rect: Rect2 = plan.console.rect
	return position_m.clamp(rect.position, rect.end).distance_to(position_m) < CONSOLE_REACH


func cargo_index_near() -> int:
	if plan == null or outside or carrying_container >= 0:
		return -1
	var props: Array = plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container")
	if not props.is_empty():
		cargo_piece = str(props[0].get("piece", ""))
	var nearest := -1
	var distance := 1.0
	for index in props.size():
		var rect: Rect2 = props[index].rect
		var apart := rect.get_center().distance_to(position_m)
		if apart < distance:
			distance = apart
			nearest = index
	return nearest


func _sync_cargo_positions() -> void:
	if plan == null:
		return
	var props: Array = plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container")
	for index in cargo.size():
		var id := int(cargo[index].get("id", 0))
		if not cargo_positions.has(id) and index < props.size():
			cargo_positions[id] = props[index].rect.get_center()


func _cargo_id_near() -> int:
	if outside or carrying_container >= 0:
		return -1
	var nearest := cargo_index_near()
	if nearest < 0 or nearest >= cargo.size():
		return -1
	return int(cargo[nearest].get("id", 0))


func _cargo_by_id(id: int) -> Dictionary:
	for item: Dictionary in cargo:
		if int(item.get("id", 0)) == id:
			return item
	return {}


func _cargo_door_near() -> bool:
	if plan == null:
		return false
	for hatch: Dictionary in _cargo_hatches():
		if hatch.rect.get_center().distance_to(position_m) < CONSOLE_REACH:
			return true
	return false


func _station_hatch() -> Dictionary:
	if plan == null:
		return {}
	var found := {}
	for hatch: Dictionary in plan.hatches:
		if hatch.piece != cargo_piece:
			if found.is_empty() or hatch.rect.get_center().y > found.rect.get_center().y:
				found = hatch
	return found


func _station_hatch_centre() -> Vector2:
	var hatch := _station_hatch()
	return hatch.get("rect", Rect2(3.0, 6.0, 0.2, 1.0)).get_center()


func _station_entry_point() -> Vector2:
	var hatch := _station_hatch()
	for door: Dictionary in plan.doors:
		if hatch.piece not in door.between:
			continue
		var other := str(door.between[0] if door.between[1] == hatch.piece else door.between[1])
		var piece := plan.piece_named(other)
		if piece.get("local_only", false):
			return door.centre + (piece.rect.get_center() - door.centre).normalized() * 0.8
	return _station_hatch_centre() + Vector2(-0.7, 0.0)


func _delivery_near() -> bool:
	return outside and delivery_area.grow(0.35).has_point(position_m)


func exterior_near() -> bool:
	if plan == null:
		return false
	for hatch: Dictionary in plan.hatches:
		if hatch.piece != cargo_piece and hatch.rect.get_center().distance_to(position_m) < CONSOLE_REACH:
			return true
	return false


func _process(delta: float) -> void:
	_airlock_indicator_time += delta
	if _airlock_indicator_layer != null:
		_airlock_indicator_layer.queue_redraw()
	if docked and _dock_layer != null:
		_gangway_light_time += delta
		_dock_layer.queue_redraw()
		if _dock_detail_layer != null:
			_dock_detail_layer.queue_redraw()
	if not docked and _star_layer != null:
		_star_offset += Vector2(18.0, 7.0) * delta
		_star_layer.position = _star_offset
	var heading := Vector2.ZERO
	if not frozen and has_focus_in_tree():
		heading = _input_heading()
	advance(delta, heading)
	_age_bubbles(delta)


func has_focus_in_tree() -> bool:
	var focused := get_viewport().gui_get_focus_owner()
	return focused == null or not focused is LineEdit


## One frame: the character walks along `heading`, doors open at its approach, and crossing into
## another room asks the server to move there.
func advance(delta: float, heading: Vector2) -> void:
	if plan == null:
		return
	if outside:
		if heading != Vector2.ZERO:
			position_m += heading * SPEED * delta
			position_m.x = clampf(position_m.x, dock_area.position.x, dock_area.end.x)
			position_m.y = clampf(position_m.y, dock_area.position.y, dock_area.end.y)
		avatar.position = position_m * PX
		avatar.advance(delta, heading)
		camera.position = camera.position.lerp(position_m * PX, 1.0 - exp(-5.0 * delta))
		_update_hatch_state()
		if _cargo_layer != null:
			_cargo_layer.queue_redraw()
		_show_state()
		return
	var openness := _openness()
	if heading != Vector2.ZERO:
		var before := position_m
		var next := plan.step(position_m, heading * SPEED * delta, openness)
		if crowd.lets_character_pass(before, next):
			position_m = next
		if position_m.is_equal_approx(before):
			heading = Vector2.ZERO
	for name: String in strolls:
		strolls[name].advance(delta, crowd.walkers[name], _standing_near(name))
	_start_talks()
	crowd.advance(delta, openness, position_m, true)
	_move_crew(delta)
	# A door opens for anyone near it, the character or a crew member (3.6).
	for door in doors:
		var reach := DOOR_LEAVE if door.wanted_open else DOOR_REACH
		var near := position_m.distance_to(door.centre) < reach
		for walker in crowd.walkers.values():
			near = near or walker.position_m.distance_to(door.centre) < reach
		door.advance(delta, near)
	var here: String = plan.piece_at(position_m).get("piece", "")
	if not here.is_empty() and here != shown_room:
		var from := shown_room
		shown_room = here
		if pending.is_empty() and here != server_room:
			_ask(here, from)
	avatar.position = position_m * PX
	avatar.advance(delta, heading)
	camera.position = camera.position.lerp(position_m * PX, 1.0 - exp(-5.0 * delta))
	_update_hatch_state()
	if _cargo_layer != null:
		_cargo_layer.queue_redraw()
	_show_state()


func _ask(room: String, from: String) -> void:
	if plan.piece_named(room).get("local_only", false):
		pending = ""
		return
	pending = room
	left_room = from
	move_requested.emit(room)


func _unhandled_input(event: InputEvent) -> void:
	if plan == null or frozen:
		return
	if event is InputEventKey and event.pressed and not event.echo \
			and _order_key(event.physical_keycode):
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode == KEY_E and near_console():
		console_used.emit()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode == KEY_E and cargo_index_near() >= 0:
		var id := _cargo_id_near()
		var item := _cargo_by_id(id)
		if int(item.get("quantity_kg", 0)) > 0:
			carrying_container = id
		else:
			cargo_used.emit(cargo_index_near())
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode == KEY_E and _cargo_door_near() \
			and carrying_container >= 0:
		outside = true
		position_m = Vector2(11.0, 9.9)
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode == KEY_E and outside and exterior_near():
		outside = false
		position_m = _station_entry_point()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode == KEY_E and exterior_near():
		outside = false
		position_m = _station_entry_point()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode == KEY_E and _delivery_near() \
			and carrying_container >= 0:
		var item := _cargo_by_id(carrying_container)
		cargo_delivery_requested.emit(carrying_container, int(item.get("quantity_kg", 0)))
		get_viewport().set_input_as_handled()
	elif event is InputEventMouseButton and event.pressed:
		var factor := 0.0
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			factor = 1.1
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			factor = 1.0 / 1.1
		if factor > 0.0:
			camera.zoom = Vector2.ONE * clampf(camera.zoom.x * factor, ZOOM_MIN, ZOOM_MAX)


func _input_heading() -> Vector2:
	var heading := Vector2.ZERO
	# Physical keys: WASD positions, which are ZQSD on a French keyboard.
	if Input.is_physical_key_pressed(KEY_D) or Input.is_physical_key_pressed(KEY_RIGHT):
		heading.x += 1.0
	if Input.is_physical_key_pressed(KEY_A) or Input.is_physical_key_pressed(KEY_LEFT):
		heading.x -= 1.0
	if Input.is_physical_key_pressed(KEY_S) or Input.is_physical_key_pressed(KEY_DOWN):
		heading.y += 1.0
	if Input.is_physical_key_pressed(KEY_W) or Input.is_physical_key_pressed(KEY_UP):
		heading.y -= 1.0
	return heading.normalized()


func _openness() -> Array:
	var found := []
	for door in doors:
		found.append(door.openness)
	return found


func _place_in(room: String) -> void:
	if plan == null or plan.piece_named(room).is_empty():
		return
	position_m = plan.centre_of(room)
	shown_room = room
	if avatar != null:
		avatar.position = position_m * PX
	if camera != null:
		camera.position = position_m * PX


func _vessel_room() -> String:
	if plan == null:
		return ""
	var hatch := _airlock_hatch()
	if not hatch.is_empty():
		return str(hatch.get("piece", ""))
	for piece: Dictionary in plan.pieces:
		if not bool(piece.get("local_only", false)):
			return str(piece.get("piece", ""))
	return ""


# ---------------------------------------------------------------- the crew

## Each other crew member walks to a place in its room, apart from the others (3.1, 3.2). Seen
## for the first time, it stands there already (TS3); when its room changes, it walks there.
func _show_crew(crew: Array) -> void:
	var seen := {}
	var taken := {}
	var ordered := crew.duplicate()
	ordered.sort_custom(func(x, y): return int(x.get("handle", 0)) < int(y.get("handle", 0)))
	for member: Dictionary in ordered:
		var name := str(member.get("name", ""))
		var source_room := str(member.get("room", ""))
		var room := crew_display_room(source_room)
		if plan.piece_named(source_room).is_empty():
			continue
		var activity := str(member.get("activity", ""))
		if not taken.has(room):
			taken[room] = []
		var at := _place_for(room, activity, taken[room])
		taken[room].append(at)
		var handle := int(member.get("handle", 0))
		if not crowd.walkers.has(name) or not homes.get(name, at + Vector2.ONE).is_equal_approx(at):
			crowd.send(name, handle, at, at)
			homes[name] = at
			var near: Array = [] if activity in _settings.stroll.still \
					else _places.floor_near(room, at, float(_settings.stroll.wander))
			strolls[name] = Stroll.new(handle, at, _spots(room, activity, at), near, _settings.stroll,
					func(point: Vector2) -> Vector2: return _places.face(room, point))
		rooms[name] = room
		var shown: Avatar = crew_avatars.get(name)
		if shown == null:
			shown = _add_avatar(CREW_SUITS[crew_avatars.size() % CREW_SUITS.size()])
			crew_avatars[name] = shown
			var tag := Label.new()
			tag.text = name
			tag.size = Vector2(160, 22)
			tag.z_index = 6
			tag.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			tag.add_theme_font_size_override("font_size", 16)
			tag.add_theme_color_override("font_outline_color", Color("05080c"))
			tag.add_theme_constant_override("outline_size", 6)
			_world.add_child(tag)
			_crew_tags[name] = tag
		seen[name] = true
	for name: String in crew_avatars.keys():
		if not seen.has(name):
			crew_avatars[name].queue_free()
			crew_avatars.erase(name)
			_crew_tags[name].queue_free()
			_crew_tags.erase(name)
			crowd.forget(name)
			homes.erase(name)
			strolls.erase(name)
			rooms.erase(name)
	_move_crew(0.0)


## Each crew member's avatar, name and bubble where it walks.
func _move_crew(delta: float) -> void:
	for name: String in crew_avatars:
		var walker = crowd.walkers.get(name)
		if walker == null:
			continue
		var at: Vector2 = walker.position_m * PX
		crew_avatars[name].position = at
		var stroll = strolls.get(name)
		if stroll != null:
			crew_avatars[name].pose = stroll.shown_pose()
			crew_avatars[name].facing = stroll.shown_facing()
		crew_avatars[name].advance(delta, walker.heading)
		_crew_tags[name].position = at + Vector2(-80, -58)
		if bubbles.has(name):
			bubbles[name].position = at - Vector2(0, float(_settings.bubble.lift))


## The positions, by name, of the crew members standing still in the room of `name`.
func _standing_near(name: String) -> Dictionary:
	var found := {}
	for other: String in rooms:
		var walker = crowd.walkers.get(other)
		if other != name and rooms[other] == rooms[name] and walker != null and not walker.walking():
			found[other] = walker.position_m
	return found


## A crew member arrived by its partner to talk: the partner turns to it and talks back (3.11).
func _start_talks() -> void:
	var reach := float(_settings.stroll.talk_distance) + float(_settings.walk.gap)
	for name: String in strolls:
		var stroll = strolls[name]
		var partner: String = stroll.partner
		if partner.is_empty() or not strolls.has(partner) or crowd.walkers[name].walking():
			continue
		var talker: Vector2 = crowd.walkers[name].position_m
		var listener: Vector2 = crowd.walkers[partner].position_m
		if not crowd.walkers[partner].walking() and talker.distance_to(listener) <= reach:
			strolls[partner].listen(talker, listener, stroll.time_left())


## What is said in the character's room (specs/noyau/paroles-de-l-equipage.md, 3.5): each
## utterance in a bubble over its speaker, translated from its key and variant; no sentence is
## made up here.
func _show_speech(speech: Array, crew: Array) -> void:
	var names := {}
	for member: Dictionary in crew:
		names[int(member.get("handle", 0))] = str(member.get("name", ""))
	for line: Dictionary in speech:
		var name: String = names.get(int(line.get("from", 0)), "")
		if name.is_empty() or not _crew_tags.has(name):
			continue
		var params: Dictionary = line.get("params", {}).duplicate()
		if params.has("room"):
			params.room = room_name(str(params.room))
		if params.has("kind"):
			params.kind = texts.text("speech.kind." + str(params.kind))
		var id := "speech.%s.%d" % [str(line.get("key", "")), int(line.get("variant", 1))]
		var bubble = bubbles.get(name)
		if bubble == null:
			bubble = Bubble.new(_settings.bubble)
			_world.add_child(bubble)
			bubbles[name] = bubble
		bubble.text = texts.text(id, params)
		bubble.left = Bubble.seconds_for(bubble.text, _settings.bubble)
	_move_crew(0.0)


## Bubbles fade out once their time is spent.
func _age_bubbles(delta: float) -> void:
	for name: String in bubbles.keys():
		bubbles[name].left -= delta
		if bubbles[name].left <= 0.0:
			bubbles[name].queue_free()
			bubbles.erase(name)


## The place of a crew member doing `activity` in `room` (3.3): the first place of its activity
## not `taken`, otherwise a free point of the floor near the centre of the room.
func _place_for(room: String, activity: String, taken: Array) -> Vector2:
	var spacing := float(_settings.places.spacing)
	var candidates := _places.of(room, activity)
	var centre := plan.centre_of(room)
	for ring in range(1, 8):
		candidates.append_array(_places.floor_near(room, centre, spacing * ring))
	for at: Vector2 in candidates:
		var free := true
		for other: Vector2 in taken:
			free = free and at.distance_to(other) >= spacing
		if free:
			return at
	return centre


## Where a crew member at `home` may walk for a while (3.10): the other places of its activity in
## the room, otherwise free floor within reach; nowhere when its activity keeps it still.
func _spots(room: String, activity: String, home: Vector2) -> Array:
	var stroll: Dictionary = _settings.stroll
	if activity in stroll.still:
		return []
	var spots := []
	for at: Vector2 in _places.all_of(room, activity):
		if at.distance_to(home) >= float(_settings.places.spacing):
			spots.append(at)
	if spots.is_empty():
		spots = _places.floor_near(room, home, float(stroll.wander))
	return spots


func _add_avatar(suit: Color) -> Avatar:
	var found := Avatar.new()
	found.z_index = 5
	found.light_mask = 2
	found.self_modulate = Color(0.84, 0.84, 0.86)
	found.rotation = -PI * 0.5
	found.suit = suit
	found.accent = suit.lightened(0.25)
	found.lamp = Color("ffb347")
	_world.add_child(found)
	return found


# ---------------------------------------------------------------- the scene

func _clear_world() -> void:
	if _world != null:
		_world.queue_free()
		_world = null
	plan = null
	crowd = null
	_plan_key = ""
	_vessel_pieces.clear()
	doors.clear()
	crew_avatars.clear()
	_crew_tags.clear()
	bubbles.clear()
	homes.clear()
	strolls.clear()
	rooms.clear()
	avatar = null
	camera = null
	_drawing = null
	_station_drawing = null
	_station_plan = null
	_dock_layer = null
	_dock_detail_layer = null
	_airlock_indicator_layer = null
	_cargo_layer = null
	_star_layer = null
	_background_fill = null
	outside = false
	carrying_container = -1
	cargo_positions.clear()
	cargo_piece = ""


## Indexes the interior scenes of `folder` by their designation, in the order of the file names;
## of two scenes with one designation, the first is kept and the other reported.
func _find_interiors(folder: String) -> void:
	interiors.clear()
	var names := Array(DirAccess.get_files_at(folder))
	names.sort()
	for file: String in names:
		if not (file.ends_with(".tscn") or file.ends_with(".tscn.remap")):
			continue
		var scene := load(folder.path_join(file.trim_suffix(".remap"))) as PackedScene
		if scene == null:
			continue
		var interior := scene.instantiate()
		var designation := str(interior.get("designation"))
		if interiors.has(designation):
			_report("interior: %s repeats the designation %s" % [file, designation])
			interior.free()
			continue
		interiors[designation] = interior


func _report(problem: String) -> void:
	if not _reported.has(problem):
		_reported[problem] = true
		printerr(problem)


func _build(received: Dictionary, vessel_class := "") -> void:
	var vessel_pieces := _vessel_pieces.duplicate()
	_clear_world()
	_vessel_pieces = vessel_pieces
	var layout := {}
	if interiors.has(vessel_class):
		layout = interiors[vessel_class].layout()
	plan = DeckPlan.new(received, _settings, layout)
	var station_source: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string(STATION_PLAN))
	_station_plan = DeckPlan.new(station_source, _settings)
	for problem: String in plan.reports:
		_report("interior %s: %s" % [vessel_class, problem])
	var walk: Dictionary = _settings.walk
	var centres: Array = []
	for door: Dictionary in plan.doors:
		centres.append(door.centre)
	crowd = Crowd.new(WalkGrid.new(plan, float(walk.cell)), walk, centres)
	_places = Places.new(plan, _settings.places)
	_world = Node2D.new()
	_viewport.add_child(_world)
	_background()
	var ambient := CanvasModulate.new()
	ambient.color = AMBIENT
	_world.add_child(ambient)
	var drawing := DeckDrawing.new()
	_drawing = drawing
	_world.add_child(drawing)
	var vessel_plan := received.duplicate(true)
	if not _vessel_pieces.is_empty():
		vessel_plan["pieces"] = received.get("pieces", []).filter(
				func(piece: Dictionary) -> bool: return _vessel_pieces.has(str(piece.get("piece", ""))))
		vessel_plan["doors"] = received.get("doors", []).filter(
				func(door: Dictionary) -> bool:
					return _vessel_pieces.has(str(door.between[0])) \
							and _vessel_pieces.has(str(door.between[1])))
	drawing.build(DeckPlan.new(vessel_plan, _settings, layout))
	_station_drawing = DeckDrawing.new()
	_world.add_child(_station_drawing)
	_station_drawing.build(_station_plan)
	for data: Dictionary in plan.doors:
		var door := Door.new()
		_world.add_child(door)
		door.setup(data)
		door.set_meta("between_first", str(data.between[0]))
		door.set_meta("between_second", str(data.between[1]))
		doors.append(door)
	if not plan.console.is_empty():
		var halo := Layer.new()
		halo.z_index = 3
		var point: Vector2 = plan.console.point * PX
		halo.painter = func(c: CanvasItem) -> void:
			c.draw_arc(point, PX * 0.38, 0.0, TAU, 40, Color(0.37, 0.88, 0.94, 0.4), 2.0, true)
			c.draw_circle(point, PX * 0.3, Color(0.37, 0.88, 0.94, 0.06))
		_world.add_child(halo)
	DeckLights.light_rooms(_world, plan, _settings.get("default", {}).get("light", "#ffffff"), layout)
	_remove_open_deck_lights()
	avatar = _add_avatar(Color("a7b1bb"))
	avatar.accent = Color("c8893b")
	avatar.lamp = Color("5fe0f0")
	var carried := DeckLights.lamp(Vector2.ZERO, 1.5, Color("dfeaff"), 0.35, false)
	carried.range_item_cull_mask = 1
	avatar.add_child(carried)
	camera = Camera2D.new()
	camera.zoom = Vector2.ONE * ZOOM_START
	_world.add_child(camera)
	camera.make_current()
	_dock_layer = Layer.new()
	_dock_layer.z_index = -12
	_dock_layer.painter = _paint_dock
	_world.add_child(_dock_layer)
	_dock_detail_layer = Layer.new()
	_dock_detail_layer.z_index = -7
	_dock_detail_layer.painter = _paint_dock_details
	var detail_material := CanvasItemMaterial.new()
	detail_material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_dock_detail_layer.material = detail_material
	_world.add_child(_dock_detail_layer)
	_airlock_indicator_layer = Layer.new()
	_airlock_indicator_layer.z_index = 9
	_airlock_indicator_layer.painter = _paint_airlock_indicator
	var indicator_material := CanvasItemMaterial.new()
	indicator_material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_airlock_indicator_layer.material = indicator_material
	_world.add_child(_airlock_indicator_layer)
	_cargo_layer = Layer.new()
	_cargo_layer.z_index = 10
	_cargo_layer.painter = _paint_external_cargo
	_world.add_child(_cargo_layer)
	_set_docked(docked)
	_update_hatch_state()


func _combined_plan(vessel: Dictionary) -> Dictionary:
	var combined := vessel.duplicate(true)
	var station: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string(STATION_PLAN))
	_vessel_pieces.clear()
	for piece: Dictionary in vessel.get("pieces", []):
		var piece_name := str(piece.get("piece", piece.get("id", "")))
		if not piece_name.is_empty():
			_vessel_pieces[piece_name] = true
	combined.get("pieces", []).append_array(station.get("pieces", []))
	combined.get("doors", []).append_array(station.get("doors", []))
	return combined


func _background() -> void:
	var layer := CanvasLayer.new()
	layer.layer = -5
	_world.add_child(layer)
	_background_fill = ColorRect.new()
	_background_fill.color = Color("#192931")
	_background_fill.position = Vector2(-500, -500)
	_background_fill.size = Vector2(4000, 4000)
	layer.add_child(_background_fill)
	_star_layer = Layer.new()
	_star_layer.painter = _paint_stars
	_star_layer.visible = false
	layer.add_child(_star_layer)


func _remove_open_deck_lights() -> void:
	for child: Node in _world.get_children():
		if not child is PointLight2D:
			continue
		var at: Vector2 = child.position / PX
		for piece: Dictionary in _station_plan.pieces:
			if bool(piece.get("open_deck", false)) and piece.rect.has_point(at):
				child.queue_free()
				break


func _paint_stars(c: CanvasItem) -> void:
	var area := Vector2(4000, 3000)
	c.draw_rect(Rect2(Vector2(-1000, -1000), area), Color("#03050a"))
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	for i in 700:
		var at := Vector2(rng.randf() * 4000.0 - 1000.0, rng.randf() * 3000.0 - 1000.0)
		var bright := rng.randf()
		c.draw_circle(at, 0.5 + bright * bright * 1.5,
				Color(0.75, 0.83, 1.0, 0.15 + bright * 0.6))


func _set_docked(value: bool) -> void:
	docked = value
	access_state = AccessState.DOCKED if value else AccessState.FLIGHT
	if _station_drawing != null:
		_station_drawing.visible = docked
	if _dock_layer != null:
		_dock_layer.visible = docked
	if _dock_detail_layer != null:
		_dock_detail_layer.visible = docked
	if _cargo_layer != null:
		_cargo_layer.visible = docked
	if _background_fill != null:
		_background_fill.visible = docked
	if _star_layer != null:
		_star_layer.visible = not docked
	for door: Door in doors:
		var first := plan.piece_named(str(door.get_meta("between_first", "")))
		var second := plan.piece_named(str(door.get_meta("between_second", "")))
		if not first.is_empty() and not second.is_empty():
			door.visible = docked or (not bool(first.get("local_only", false))
					and not bool(second.get("local_only", false)))
	for name: String in crew_avatars:
		var room := plan.piece_named(rooms.get(name, ""))
		var visible := docked or not bool(room.get("local_only", false))
		crew_avatars[name].visible = visible
		_crew_tags[name].visible = visible


func _lock_station_access() -> void:
	outside = false
	carrying_container = -1
	if plan != null:
		server_room = _vessel_room()
		_place_in(server_room)
	for door: Door in doors:
		door.wanted_open = false
		door.advance(1.0, false)
	_set_docked(false)
	_update_hatch_state()


func take_pilot(message: Dictionary) -> void:
	if message.get("state") != "on" or not message.has("vessel"):
		return
	var vessel: Dictionary = message.get("vessel", {})
	var flight: Dictionary = message.get("flight", {})
	dock_name = str(vessel.get("berth", ""))
	var at_dock: bool = message.get("state") == "on" and not dock_name.is_empty() \
			and flight.is_empty()
	if at_dock:
		_set_docked(true)
		_update_hatch_state()
	elif access_state != AccessState.FLIGHT:
		_lock_station_access()
	else:
		_set_docked(false)
		_update_hatch_state()


func _paint_dock(c: CanvasItem) -> void:
	var tarmac := _px_rect(Rect2(-40, -40, 80, 80))
	c.draw_rect(tarmac, Color("#aeb6b0"))
	for x in range(int(tarmac.position.x) + 192, int(tarmac.end.x), 384):
		c.draw_line(Vector2(x, tarmac.position.y),
				Vector2(x, tarmac.end.y), Color("#858f8d", 0.55), 2.0)
	for y in range(int(tarmac.position.y) + 192, int(tarmac.end.y), 384):
		c.draw_line(Vector2(tarmac.position.x, y),
				Vector2(tarmac.end.x, y), Color("#858f8d", 0.55), 2.0)
	var dock_strip := _px_rect(Rect2(-1, 9.0, 20, 3.0))
	c.draw_line(Vector2(dock_strip.position.x, dock_strip.get_center().y),
			Vector2(dock_strip.end.x, dock_strip.get_center().y), Color("#c4a94e", 3.0))
	var mark_rect := _px_rect(Rect2(5.5, 9.25, 4.5, 2.5))
	var mark := _dock_mark()
	var baseline := mark_rect.position.y + mark_rect.size.y * 0.78
	c.draw_string(ThemeDB.fallback_font, Vector2(mark_rect.position.x + 5.0, baseline + 6.0),
			mark, HORIZONTAL_ALIGNMENT_CENTER, mark_rect.size.x - 10.0, 78, Color("#3d4032", 0.85))
	c.draw_string(ThemeDB.fallback_font, Vector2(mark_rect.position.x, baseline),
			mark, HORIZONTAL_ALIGNMENT_CENTER, mark_rect.size.x, 78, Color("#d2b64f", 0.82))
	c.draw_rect(_px_rect(delivery_area), Color("#b87845", 0.65))
	c.draw_rect(_px_rect(delivery_area), Color("#f0c77c"), false, 3.0)


func _paint_dock_details(c: CanvasItem) -> void:
	for piece: Dictionary in _station_plan.pieces:
		if not bool(piece.get("open_deck", false)):
			continue
		var gangway: Rect2 = piece.rect
		var r := _px_rect(gangway)
		var positions: Array[float] = []
		for y in range(int(r.position.y) + 12, int(r.end.y), 28):
			positions.append(float(y))
		var count := positions.size()
		if count == 0:
			continue
		var step := 0.055
		var pause := 0.20
		var travel := step * float(count - 1)
		var cycle := travel * 2.0 + pause * 2.0
		var phase := fmod(_gangway_light_time, cycle)
		var wave_position: float
		if phase < travel:
			wave_position = phase / step
		elif phase < travel + pause:
			wave_position = float(count - 1)
		elif phase < travel * 2.0 + pause:
			wave_position = float(count - 1) - (phase - travel - pause) / step
		else:
			wave_position = 0.0
		for index in count:
			var glow := clampf(1.0 - absf(float(index) - wave_position) * 0.35, 0.16, 1.0)
			var y := positions[index]
			for x in [r.position.x + 5.0, r.end.x - 5.0]:
				c.draw_circle(Vector2(x, y), 6.0, Color("#4fe58b", 0.16 * glow))
				c.draw_circle(Vector2(x, y), 3.0, Color("#57e88d", glow))


func _airlock_hatch() -> Dictionary:
	if plan == null:
		return {}
	var airlock_piece := ""
	for door: Dictionary in plan.doors:
		var first := plan.piece_named(str(door.between[0]))
		var second := plan.piece_named(str(door.between[1]))
		if bool(first.get("local_only", false)) and not bool(second.get("local_only", false)):
			airlock_piece = str(second.get("piece", ""))
		elif bool(second.get("local_only", false)) and not bool(first.get("local_only", false)):
			airlock_piece = str(first.get("piece", ""))
		if not airlock_piece.is_empty():
			break
	if airlock_piece.is_empty():
		return {}
	var found := {}
	for hatch: Dictionary in plan.hatches:
		if hatch.piece == airlock_piece and (found.is_empty()
				or hatch.rect.get_center().y > found.rect.get_center().y):
			found = hatch
	return found


func _paint_airlock_indicator(c: CanvasItem) -> void:
	var hatch := _airlock_hatch()
	if hatch.is_empty():
		return
	var at: Vector2 = hatch.rect.get_center() + Vector2(0.0, -0.34)
	var point := at * PX
	c.draw_rect(Rect2(point - Vector2(13.0, 9.0), Vector2(26.0, 18.0)),
			Color("#172026", 0.95))
	var colour := Color("#4fe58b")
	var intensity := 1.0
	if not docked:
		colour = Color("#b54a4a")
		intensity = 0.38
	else:
		var blink := fposmod(_airlock_indicator_time, 0.9)
		intensity = 1.0 if blink < 0.58 else 0.22
	c.draw_circle(point, 11.0, Color(colour, 0.18 * intensity))
	c.draw_circle(point, 5.5, Color(colour, intensity))


func _dock_mark() -> String:
	var digits := ""
	for character in dock_name:
		if character >= "0" and character <= "9":
			digits += character
	if digits.is_empty():
		digits = "1"
	return "D" + digits


func _px_rect(rect: Rect2) -> Rect2:
	return Rect2(rect.position * PX, rect.size * PX)


func _cargo_hatches() -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	var piece_name := cargo_piece
	if piece_name.is_empty() and plan != null:
		for prop: Dictionary in plan.props:
			if prop.get("interaction_id", "") == "cargo_container":
				piece_name = str(prop.get("piece", ""))
				break
	for hatch: Dictionary in plan.hatches:
		var is_cargo: bool = hatch.piece == piece_name and not piece_name.is_empty()
		if piece_name.is_empty():
			is_cargo = hatch.axis == "h" and hatch.rect.size.x > 1.2
		if is_cargo:
			found.append(hatch)
	return found


func _paint_external_cargo(c: CanvasItem) -> void:
	for hatch: Dictionary in _cargo_hatches():
		var hatch_rect := _px_rect(hatch.rect)
		var door_rect := hatch_rect.grow(8.0)
		c.draw_rect(door_rect, Color("#f0c77c"), false, 6.0)
		c.draw_rect(hatch_rect, Color("#11181c", 0.95))
		for y in range(int(hatch_rect.position.y) + 10, int(hatch_rect.end.y), 14):
			c.draw_line(Vector2(hatch_rect.position.x + 5.0, y),
					Vector2(hatch_rect.end.x - 5.0, y), Color("#66737a"), 3.0)
	if carrying_container < 0:
		return
	var rect := Rect2(position_m * PX - Vector2(34, 24), Vector2(68, 48))
	c.draw_rect(rect, Color("#a97842"))
	c.draw_rect(rect, Color("#f0c77c"), false, 3.0)
	c.draw_line(rect.position + Vector2(10, 0), rect.end - Vector2(10, 0), Color("#5b3e28"), 3.0)
	c.draw_line(Vector2(rect.get_center().x, rect.position.y),
			Vector2(rect.get_center().x, rect.end.y), Color("#5b3e28"), 3.0)


func _update_hatch_state() -> void:
	if _drawing == null or plan == null:
		return
	var open := {}
	var station_connected: bool = bool(plan.piece_at(position_m).get("local_only", false))
	for index in plan.hatches.size():
		var hatch: Dictionary = plan.hatches[index]
		var near: bool = hatch.rect.get_center().distance_to(position_m) < DOOR_REACH
		var allowed: bool = hatch.piece != cargo_piece or carrying_container >= 0 or near
		open[index] = allowed and (near or station_connected or (outside and hatch.piece != cargo_piece))
	_drawing.set_hatches_open(open)


# ---------------------------------------------------------------- texts

func _show_state() -> void:
	_status.visible = state != "aboard"
	_place.visible = state == "aboard"
	_prompt.visible = state == "aboard"
	match state:
		"waiting":
			_status.text = texts.text("client.aboard.waiting")
		"ashore":
			_status.text = texts.text("client.aboard.ashore")
		"ended":
			_status.visible = true
			_status.position.y = 84
			_status.text = texts.text("client.aboard.feed_ended")
	if state != "aboard" and state != "ended":
		return
	var lines := PackedStringArray([texts.text("interior.where", {"piece": room_name(shown_room)})])
	if not notice.is_empty():
		lines.append(notice)
	_place.text = "\n".join(lines)
	_prompt.position.y = 20 + _place.get_line_count() * 26
	var cargo_index := cargo_index_near()
	if outside:
		_prompt.text = texts.text("client.cargo.deliver") if _delivery_near() and carrying_container >= 0 \
				else texts.text("client.cargo.return_to_ship")
	elif carrying_container >= 0:
		_prompt.text = texts.text("client.cargo.take_to_dock")
	else:
		_prompt.text = texts.text("client.aboard.use_console") if near_console() else (
				texts.text("client.aboard.use_cargo") if cargo_index >= 0 else (
				texts.text("client.cargo.open_door") if _cargo_door_near() else (
				texts.text("client.aboard.leave_ship") if exterior_near() else "")))
	if order_menu.is_empty() and not listener().is_empty():
		_prompt.text = texts.text("client.aboard.order_prompt", {"name": listener()})
	elif not order_menu.is_empty():
		_prompt.text = "\n".join(_order_lines())


## The translated name of a room, from the label template of its genre in the settings.
func room_name(room: String) -> String:
	if plan == null:
		return ""
	var piece := plan.piece_named(room)
	if piece.is_empty():
		return ""
	var look: Dictionary = piece.look
	var template := str(look.get("label", _settings.get("default", {}).get("label", "")))
	var field := template.get_slice("{", 1).get_slice("}", 0) if template.contains("{") else ""
	if not field.is_empty() and str(piece.get(field, "")).is_empty():
		return texts.text(str(look.get("label_empty", "")))
	return texts.text(template.replace("{" + field + "}", str(piece.get(field, ""))))
