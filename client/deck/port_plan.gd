extends RefCounted
## Converts a materialized port layout into the local deck representation. Module scenes own
## their furniture and room geometry; the server supplies their placement and connections.

const PX := 96.0


static func public_hall(layout: Dictionary) -> int:
	return int(layout.get("public_hall", 0))


## The modules that receive the faction trade desks: the commercial rooms (comptoirs), else the
## customs counter (guichet), else the public node. Factions are dealt to them in turn.
static func trade_rooms(layout: Dictionary) -> Array[int]:
	var cfg: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/port_commerce.json"))
	var rooms: Array[int] = []
	for wanted: Array in [cfg.get("commercial_services", []), ["guichet"]]:
		for module: Dictionary in layout.get("modules", []):
			if str(module.get("function", "")) in wanted:
				rooms.append(int(module.get("id", 0)))
		if not rooms.is_empty():
			return rooms
	rooms.append(public_hall(layout))
	return rooms


static func build(layout: Dictionary, dock: int, vessel: Dictionary) -> Dictionary:
	var trade: Array = layout.get("trade_counters", [])
	var hosts: Array[int] = []
	if not trade.is_empty():
		hosts = trade_rooms(layout)
	var result := {"map_transform": Transform2D.IDENTITY, "pieces": [], "doors": [], "dock_markings": [],
		"on_ground": bool(layout.get("on_ground", false))}
	var rooms := {}
	var berth_ids: Array[int] = []
	for module: Dictionary in layout.get("modules", []):
		var name := str(module.get("module", ""))
		if not name.is_valid_identifier():
			continue
		var path := "res://lieux/%s.tscn" % name
		if not ResourceLoader.exists(path):
			continue
		var scene: PackedScene = load(path)
		var root := scene.instantiate()
		var rect: Array = module.get("rect", [])
		if rect.size() != 4 or not root.has_method("geometry"):
			root.free()
			continue
		var geometry: Dictionary = root.geometry()
		var origin := Vector2(float(rect[0]), float(rect[1])) / 1000.0
		var turns := int(module.get("turns", 0)) % 4
		var span := Vector2(float(rect[2]), float(rect[3])) / 1000.0
		var original := Vector2(span.y, span.x) if turns % 2 else span
		var ids := {}
		var desks: Array = []
		for index in trade.size():
			if hosts[index % hosts.size()] == int(module.get("id", -1)):
				desks.append(trade[index])
		for owned: Dictionary in geometry.get("pieces", []):
			var owned_props: Array = owned.get("props", [])
			if not desks.is_empty():
				owned_props = _trade_desks(owned_props, desks, owned.rect)
			var local := _turned_rect(owned.rect, original, turns)
			var id := "port_%s_%s" % [int(module.get("id", 0)), owned.id]
			ids[owned.id] = id
			var piece := {"piece": id, "kind": str(owned.kind), "local_only": true,
				"rect": _array_rect(origin + Vector2(local[0], local[1]),
					Vector2(local[2], local[3])), "props": [],
				"furnished": not desks.is_empty() or bool(owned.get("furnished", false))}
			if bool(layout.get("on_ground", false)) and bool(module.get("terminal", false)):
				piece["open_deck"] = true
			if layout.get("style", {}) is Dictionary and not layout.get("style", {}).is_empty():
				piece["look"] = {"floor": "port_floor", "wall": "port_wall"}
			for prop: Dictionary in owned_props:
				if str(prop.get("interaction_id", "")) == "port_information" \
						and layout.has("information_terminals") \
						and not layout.information_terminals.has(int(module.get("id", -1))):
					continue
				var entry: Dictionary = prop.duplicate(true)
				var old_point: Vector2 = Vector2(float(owned.rect[0]),
					float(owned.rect[1])) + Vector2(entry.centre)
				var point := _turned_point(old_point, original, turns)
				entry["centre"] = point - Vector2(local[0], local[1])
				entry["quarter_turns"] = (int(entry.get("quarter_turns", 0)) + turns) % 4
				piece.props.append(entry)
			result.pieces.append(piece)
		for owned: Dictionary in geometry.get("doors", []):
			var between: Array = owned.between
			if between.size() != 2 or not ids.has(between[0]) or not ids.has(between[1]):
				continue
			var local := _turned_rect(owned.rect, original, turns)
			var door := {"between": [ids[between[0]], ids[between[1]]],
				"rect": _array_rect(origin + Vector2(local[0], local[1]),
					Vector2(local[2], local[3]))}
			if owned.has("service"):
				door["service"] = owned.service
			result.doors.append(door)
		rooms[int(module.get("id", 0))] = ids.values()
		if bool(module.get("terminal", false)):
			berth_ids.append(int(module.get("id", 0)))
		root.free()
	for module: Dictionary in layout.get("modules", []):
		var id := int(module.get("id", 0))
		for joint: Dictionary in module.get("joints", []):
			var peer := int(joint.get("peer", -1))
			if id >= peer or not rooms.has(id) or not rooms.has(peer):
				continue
			var at: Array = joint.get("at", [])
			if at.size() != 2:
				continue
			var p := Vector2(float(at[0]), float(at[1])) / 1000.0
			var a := _room_at(result.pieces, rooms[id], p)
			var b := _room_at(result.pieces, rooms[peer], p)
			if a.is_empty() or b.is_empty():
				continue
			result.doors.append({"between": [a, b], "rect": _door_rect(p)})
	berth_ids.sort_custom(func(a: int, b: int) -> bool:
		return int(layout.get("modules", [])[a].get("dock_number", a + 1)) \
			< int(layout.get("modules", [])[b].get("dock_number", b + 1)))
	var footprints: Array = layout.get("dock_footprints", [])
	for index in berth_ids.size():
		var berth_id := berth_ids[index]
		var berth: Dictionary = layout.get("modules", [])[berth_id]
		var raw_rect: Array = berth.get("rect", [])
		var raw_size: Array = footprints[index] if index < footprints.size() else []
		for piece: Dictionary in result.pieces:
			if not rooms[berth_id].has(str(piece.piece)):
				continue
			var room: Array = piece.rect
			var mark := {"number": index + 1, "piece": piece.piece,
				"at": Vector2(float(room[0]) + float(room[2]) * 0.5,
					float(room[1]) + float(room[3]) * 0.5)}
			if raw_rect.size() == 4 and raw_size.size() == 2:
				var joined_side := int(berth.get("joints", [{}])[0].get("side", 0))
				var free_side := (joined_side + 2) % 4
				var direction := [Vector2.UP, Vector2.RIGHT, Vector2.DOWN,
					Vector2.LEFT][free_side] as Vector2
				var face := Vector2(float(raw_rect[0]) + float(raw_rect[2]) * 0.5,
					float(raw_rect[1]) + float(raw_rect[3]) * 0.5) / 1000.0
				match free_side:
					0: face.y = float(raw_rect[1]) / 1000.0
					1: face.x = float(raw_rect[0] + raw_rect[2]) / 1000.0
					2: face.y = float(raw_rect[1] + raw_rect[3]) / 1000.0
					3: face.x = float(raw_rect[0]) / 1000.0
				var length := float(raw_size[0])
				var width := float(raw_size[1])
				var size := Vector2(width, length) if direction.x == 0.0 else Vector2(length, width)
				var centre := face + direction * (length * 0.5 + 1.0)
				mark["footprint"] = [centre.x - size.x * 0.5, centre.y - size.y * 0.5,
					size.x, size.y]
				mark["nose"] = direction
				mark["at"] = face + direction * (length + 3.0)
			result.dock_markings.append(mark)
			break
	if dock > 0 and dock <= berth_ids.size() and rooms.has(berth_ids[dock - 1]):
		var berth: Dictionary = layout.get("modules", [])[berth_ids[dock - 1]]
		var vessel_room := _vessel_exit(vessel)
		if not vessel_room.is_empty():
			var berth_piece: String = rooms[berth_ids[dock - 1]][0]
			var r: Array = berth.get("rect", [])
			var joined_side := int(berth.get("joints", [{}])[0].get("side", 0))
			var free_side := (joined_side + 2) % 4
			var p := Vector2(float(r[0]) + float(r[2]) * 0.5,
				float(r[1]) + float(r[3]) * 0.5) / 1000.0
			match free_side:
				0: p.y = float(r[1]) / 1000.0
				1: p.x = float(r[0] + r[2]) / 1000.0
				2: p.y = float(r[1] + r[3]) / 1000.0
				3: p.x = float(r[0]) / 1000.0
			_rotate_plan(result, (4 - free_side) % 4)
			var turned := _turned_point(p, Vector2.ZERO, (4 - free_side) % 4)
			result.doors.append({"between": [vessel_room, berth_piece],
				"rect": [turned.x - 0.5, turned.y, 1.0, 1.0]})
	return result


## Rebuild only the rooms holding trade desks in the current attached coordinate system.
static func reception(layout: Dictionary, transform: Transform2D) -> Dictionary:
	var local := layout.duplicate(false)
	var hosts := trade_rooms(layout)
	local["modules"] = layout.get("modules", []).filter(func(module: Dictionary) -> bool:
		return hosts.has(int(module.id)))
	var result := build(local, 0, {})
	_rotate_plan(result, posmod(roundi(transform.get_rotation() / (PI * 0.5)), 4))
	for piece: Dictionary in result.pieces:
		piece.rect[0] += transform.origin.x
		piece.rect[1] += transform.origin.y
	return result


## A commercial room seats its factions side by side along the wall facing its door: each desk
## is a counter whose public side faces the door, with the faction's contract terminal standing
## before its end. The room's own counter and console give way to them; the rest stays.
static func _trade_desks(source: Array, factions: Array, room: Array) -> Array:
	var cfg: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/port_commerce.json")).desk
	var result: Array = source.filter(func(prop: Dictionary) -> bool:
		return str(prop.get("kind", "")) not in ["counter", "console"])
	var margin := float(cfg.wall_margin)
	var pitch := (float(room[3]) - margin * 2.0) / factions.size()
	var depth := float(cfg.depth)
	var gap := float(cfg.gap)
	var terminal := Vector2(float(cfg.terminal[0]), float(cfg.terminal[1]))
	var x := float(room[2]) - float(cfg.staff_aisle) - depth * 0.5
	for index in factions.size():
		var faction: Dictionary = factions[index]
		var issuer := str(int(faction.issuer))
		var top := margin + pitch * index
		result.append({"kind": "service_counter", "solid": true, "service_id": "trade",
			"centre": Vector2(x, top + pitch * 0.5), "size": Vector2(pitch - gap, depth),
			"quarter_turns": 1, "subject": issuer, "service_label": str(faction.faction),
			"interaction_id": "trade_clerk_" + issuer, "screen": "delivery_contracts", "action": "screen"})
		result.append({"kind": "console", "solid": true, "service_id": "trade",
			"centre": Vector2(x - (depth + terminal.y) * 0.5, top + pitch - gap - terminal.x * 0.5),
			"size": terminal, "quarter_turns": 1, "subject": issuer,
			"interaction_id": "trade_terminal_" + issuer, "screen": "commercial_terminal",
			"action": "screen"})
	return result


## Place the selected port entrance at the end of one walkable gangway from the vessel hatch.
## Try each exposed side of the terminal so no port room covers the vessel or the gangway.
static func attach(port: Dictionary, vessel: Dictionary, gangway_length_m := 6.0) -> Dictionary:
	var exit_piece := _vessel_exit(vessel)
	var hatch := {}
	for door: Dictionary in vessel.get("exterior_doors", []):
		if str(door.get("piece", "")) == exit_piece:
			hatch = door
			break
	if hatch.is_empty():
		return {}
	var connection := {}
	for door: Dictionary in port.doors:
		if exit_piece in door.get("between", []):
			connection = door
			break
	if connection.is_empty():
		return {}
	var terminal := str(connection.between[0] if connection.between[1] == exit_piece
		else connection.between[1])
	var exit_rect: Array = hatch.rect
	var exit_bottom := float(exit_rect[1]) + float(exit_rect[3])
	var middle_x := float(exit_rect[0]) + float(exit_rect[2]) * 0.5
	var min_length: float = maxf(2.0, gangway_length_m)
	var ship_height := 0.0
	var port_extent := 0.0
	for piece: Dictionary in vessel.get("pieces", []):
		var r: Array = piece.get("rect", [])
		if r.size() == 4:
			ship_height = maxf(ship_height, float(r[1]) + float(r[3]) - exit_bottom)
	for piece: Dictionary in port.pieces:
		var r: Array = piece.rect
		port_extent = maxf(port_extent, maxf(absf(float(r[0])) + float(r[2]),
			absf(float(r[1])) + float(r[3])))
	var best := {}
	var best_length := INF
	for side in 4:
		var joined := port.duplicate(true)
		for door: Dictionary in joined.doors:
			if exit_piece in door.get("between", []):
				joined.doors.erase(door)
				break
		_rotate_plan(joined, (4 - side) % 4)
		var terminal_rect := Rect2()
		for piece: Dictionary in joined.pieces:
			if str(piece.piece) == terminal:
				var r: Array = piece.rect
				terminal_rect = Rect2(r[0], r[1], r[2], r[3])
				break
		if terminal_rect.size == Vector2.ZERO:
			continue
		var entrance := Vector2(terminal_rect.get_center().x, terminal_rect.position.y)
		var max_extra := ceili(ship_height + port_extent * 2.0 + 2.0)
		for extra in range(max_extra):
			var length := min_length + float(extra)
			if length >= best_length:
				break
			var shift := Vector2(middle_x - entrance.x, exit_bottom + length - entrance.y)
			var gangway := Rect2(Vector2(middle_x - 0.5, exit_bottom),
					Vector2(1.0, length))
			var port_on_gangway := false
			var port_on_ship := false
			for piece: Dictionary in joined.pieces:
				var rect: Array = piece.rect
				var placed := Rect2(float(rect[0]) + shift.x, float(rect[1]) + shift.y,
						float(rect[2]), float(rect[3]))
				if placed.intersects(gangway):
					port_on_gangway = true
					break
				for ship_piece: Dictionary in vessel.get("pieces", []):
					var own: Array = ship_piece.get("rect", [])
					if own.size() == 4 and placed.intersects(Rect2(own[0], own[1], own[2], own[3])):
						port_on_ship = true
						break
				if port_on_ship:
					break
			if port_on_gangway:
				break
			if port_on_ship:
				continue
			for item: Dictionary in joined.pieces + joined.doors:
				var rect: Array = item.rect
				item["rect"] = [float(rect[0]) + shift.x, float(rect[1]) + shift.y,
						rect[2], rect[3]]
			var map_transform: Transform2D = joined.get("map_transform", Transform2D.IDENTITY)
			map_transform.origin += shift
			joined["map_transform"] = map_transform
			for mark: Dictionary in joined.dock_markings:
				mark["at"] = Vector2(mark.at) + shift
				if mark.has("footprint"):
					var r: Array = mark.footprint
					mark["footprint"] = [float(r[0]) + shift.x, float(r[1]) + shift.y,
						r[2], r[3]]
			var passage := "port_gangway"
			joined.pieces.append({"piece": passage, "kind": "station_gangway",
				"rect": [middle_x - 0.5, exit_bottom, 1.0, length],
				"local_only": true, "open_deck": true})
			joined.doors.append({"between": [exit_piece, passage],
				"rect": [float(exit_rect[0]), exit_bottom, float(exit_rect[2]), 1.0]})
			joined.doors.append({"between": [passage, terminal],
				"rect": [middle_x - 0.5, exit_bottom + length, 1.0, 1.0]})
			best = joined
			best_length = length
			break
	return best


static func _vessel_exit(vessel: Dictionary) -> String:
	for door: Dictionary in vessel.get("exterior_doors", []):
		return str(door.get("piece", ""))
	return ""


static func _room_at(pieces: Array, ids: Array, point: Vector2) -> String:
	for piece: Dictionary in pieces:
		if not ids.has(piece.piece):
			continue
		var r: Array = piece.rect
		if Rect2(float(r[0]), float(r[1]), float(r[2]), float(r[3])).grow(0.01).has_point(point):
			return str(piece.piece)
	return str(ids[0]) if not ids.is_empty() else ""


static func _door_rect(point: Vector2) -> Array:
	return [point.x - 0.5, point.y - 0.5, 1.0, 1.0]


static func _turned_point(point: Vector2, original: Vector2, turns: int) -> Vector2:
	var span := original
	for i in range(turns):
		point = Vector2(span.y - point.y, point.x)
		span = Vector2(span.y, span.x)
	return point


static func _turned_rect(rect: Array, original: Vector2, turns: int) -> Array:
	var point := Vector2(float(rect[0]), float(rect[1]))
	var size := Vector2(float(rect[2]), float(rect[3]))
	var span := original
	for i in range(turns):
		point = Vector2(span.y - point.y - size.y, point.x)
		size = Vector2(size.y, size.x)
		span = Vector2(span.y, span.x)
	return [point.x, point.y, size.x, size.y]


static func _array_rect(point: Vector2, size: Vector2) -> Array:
	return [point.x, point.y, size.x, size.y]


static func _rotate_plan(plan: Dictionary, turns: int) -> void:
	if turns == 0:
		return
	plan["map_transform"] = Transform2D(float(turns) * PI * 0.5, Vector2.ZERO) \
		* plan.get("map_transform", Transform2D.IDENTITY)
	for piece: Dictionary in plan.pieces:
		var old: Array = piece.rect
		var rotated := _turned_rect(old, Vector2.ZERO, turns)
		for prop: Dictionary in piece.props:
			var absolute := Vector2(float(old[0]), float(old[1])) + Vector2(prop.centre)
			prop["centre"] = _turned_point(absolute, Vector2.ZERO, turns) \
					- Vector2(float(rotated[0]), float(rotated[1]))
			prop["quarter_turns"] = (int(prop.get("quarter_turns", 0)) + turns) % 4
		piece["rect"] = rotated
	for door: Dictionary in plan.doors:
		door["rect"] = _turned_rect(door.rect, Vector2.ZERO, turns)
	for mark: Dictionary in plan.dock_markings:
		mark["at"] = _turned_point(mark.at, Vector2.ZERO, turns)
		if mark.has("footprint"):
			mark["footprint"] = _turned_rect(mark.footprint, Vector2.ZERO, turns)
			mark["nose"] = _turned_point(mark.nose, Vector2.ZERO, turns)
