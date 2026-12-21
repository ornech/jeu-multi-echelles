extends RefCounted
## Converts a materialized port layout into the local deck representation. Module scenes own
## their furniture and room geometry; the server supplies their placement and connections.

const PX := 96.0


static func public_hall(layout: Dictionary) -> int:
	if layout.has("public_hall"):
		return int(layout.public_hall)
	if not bool(layout.get("on_ground", false)):
		for module: Dictionary in layout.get("modules", []):
			if str(module.get("function", "")) == "moyeu":
				return int(module.get("id", 0))
	return 0


static func build(layout: Dictionary, dock: int, vessel: Dictionary) -> Dictionary:
	var reception := public_hall(layout)
	var hall_scene: PackedScene = load("res://lieux/hall.tscn")
	var hall_node := hall_scene.instantiate()
	var reception_props: Array = hall_node.geometry().get("pieces", [])[0].get("props", [])
	hall_node.free()
	var counter_prototype: Array = []
	if layout.has("hall_places"):
		var compact_scene: PackedScene = load("res://lieux/hall_public.tscn")
		var compact_node := compact_scene.instantiate()
		counter_prototype = compact_node.geometry().get("pieces", [])[0].get("props", [])
		compact_node.free()
	var result := {"map_transform": Transform2D.IDENTITY, "pieces": [], "doors": [], "portals": [], "dock_markings": [],
		"on_ground": bool(layout.get("on_ground", false))}
	var rooms := {}
	var berth_ids: Array[int] = []
	for module: Dictionary in layout.get("modules", []):
		var name := str(module.get("module", ""))
		var function_name := str(module.get("function", name))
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
		if root.has_method("configure_furniture"):
			root.configure_furniture("%s:%s" % [layout.get("id", ""), module.get("id", 0)],
				int(module.get("furniture_variant", -1)))
		var geometry: Dictionary = root.geometry()
		var origin := Vector2(float(rect[0]), float(rect[1])) / 1000.0
		var turns := int(module.get("turns", 0)) % 4
		var span := Vector2(float(rect[2]), float(rect[3])) / 1000.0
		var original := Vector2(span.y, span.x) if turns % 2 else span
		var ids := {}
		for owned: Dictionary in geometry.get("pieces", []):
			var is_reception := int(module.get("id", -1)) == reception
			var owned_props: Array = reception_props if is_reception and name == "moyeu" \
				else owned.get("props", [])
			var trade: Array = layout.get("trade_counters", [])
			if not module.get("places", []).is_empty():
				owned_props = _reception_kiosks({"hall_places": module.places,
					"information_terminals": []}, counter_prototype, owned.rect)
			elif is_reception and layout.has("hall_places"):
				owned_props = _reception_kiosks(layout, owned_props, owned.rect)
			elif is_reception and not trade.is_empty():
				owned_props = _reception_kiosks(layout, owned_props, owned.rect, false)
			owned_props = _fit_kiosk_counters(owned_props)
			var local := _turned_rect(owned.rect, original, turns)
			var id := "port_%s_%s" % [int(module.get("id", 0)), owned.id]
			ids[owned.id] = id
			var piece := {"piece": id, "kind": str(owned.kind), "local_only": true,
				"rect": _array_rect(origin + Vector2(local[0], local[1]),
					Vector2(local[2], local[3])), "props": [],
				"furnished": is_reception or bool(owned.get("furnished", false))}
			if bool(layout.get("on_ground", false)) and bool(module.get("terminal", false)):
				piece["open_deck"] = true
			if layout.get("style", {}) is Dictionary and not layout.get("style", {}).is_empty():
				piece["look"] = {"floor": "port_floor", "wall": "port_wall"}
			if owned.get("look", {}) is Dictionary:
				piece["look"] = piece.get("look", {}).merged(owned.get("look", {}), true)
			for prop: Dictionary in owned_props:
				if str(prop.get("interaction_id", "")) == "port_information" \
						and function_name in ["hall", "hall public", "moyeu"] and not is_reception:
					continue
				if str(prop.get("interaction_id", "")) == "port_information" \
						and layout.has("information_terminals"):
					if is_reception and layout.information_terminals.is_empty():
						continue
					if name == "galerie" and not layout.information_terminals.has(
								int(module.get("id", -1))):
						continue
				var service := str(prop.get("service_id", ""))
				if function_name in ["hall", "hall public", "moyeu"] and service not in ["", "trade"] \
						and not service.begins_with("hall_counter_") \
						and (not is_reception or service not in layout.get("hall_services", [])):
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
			if _rooms_touch(result.pieces, a, b):
				result.doors.append({"between": [a, b], "rect": _door_rect(p)})
			else:
				var other := p
				for back: Dictionary in layout.get("modules", [])[peer].get("joints", []):
					if int(back.get("peer", -1)) == id:
						var at_back: Array = back.get("at", [])
						other = Vector2(float(at_back[0]), float(at_back[1])) / 1000.0
						break
				var here := _inside(result.pieces, a, p)
				var there := _inside(result.pieces, b, other)
				result.portals.append({"piece": a, "at": here, "target": there,
					"target_piece": b})
				result.portals.append({"piece": b, "at": there, "target": here,
					"target_piece": a})
	# The generator declares the ring/hub lift separately from ordinary wall joints.
	var lift: Array = layout.get("lift", [])
	if lift.size() == 2 and rooms.has(int(lift[0])) and rooms.has(int(lift[1])):
		var a := str(rooms[int(lift[0])][0])
		var b := str(rooms[int(lift[1])][0])
		if not result.portals.any(func(portal: Dictionary) -> bool:
			return portal.piece == a and portal.target_piece == b):
			var points := {}
			for piece: Dictionary in result.pieces:
				if str(piece.piece) in [a, b]:
					points[str(piece.piece)] = Rect2(piece.rect[0], piece.rect[1], piece.rect[2], piece.rect[3]).get_center()
			result.portals.append({"piece": a, "at": points[a], "target": points[b], "target_piece": b})
			result.portals.append({"piece": b, "at": points[b], "target": points[a], "target_piece": a})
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


## The hall is fitted with service islands. The actual recorded services and represented
## factions determine the number of booths; unused floor is kept to their circulation lanes.
static func _reception_kiosks(layout: Dictionary, source: Array, room: Array, compact := true) -> Array:
	var catalogue: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/port_commerce.json"))
	var cfg: Dictionary = catalogue.compact if compact else catalogue
	var groups: Array = []
	var trade: Array = layout.get("trade_counters", [])
	for service: String in layout.get("hall_services", []):
		if service == "guichet" and not trade.is_empty():
			continue
		var group: Array = source.filter(func(prop: Dictionary) -> bool:
			return str(prop.get("service_id", "")) == service)
		if not group.is_empty():
			groups.append(group)
	var template: Array = source.filter(func(prop: Dictionary) -> bool:
		return str(prop.get("service_id", "")) == "guichet")
	for index in layout.get("hall_places", []).size():
		var group: Array = template.duplicate(true)
		var function_name := str(layout.hall_places[index])
		var commercial: bool = catalogue.get("commercial_services", []).has(function_name)
		var label := function_name.to_upper()
		if commercial:
			label += " %d" % (index + 1)
		for prop: Dictionary in group:
			prop.service_id = "hall_counter_%d" % index
			prop.service_label = label if prop.kind == "shopfront" else ""
			if not commercial:
				for key: String in ["interaction_id", "screen", "action"]:
					prop.erase(key)
		groups.append(group)
	var trading := _trade_props(trade, compact)
	for faction: Dictionary in trade.slice(0, int(cfg.maximum_counters)):
		var subject := str(int(faction.issuer))
		groups.append(trading.filter(func(prop: Dictionary) -> bool:
			return str(prop.get("subject", "")) == subject))
	var count := groups.size()
	var columns := mini(int(cfg.columns), maxi(1, ceili(sqrt(float(count)))))
	var aisle := float(cfg.aisle)
	var widths: Array[float] = []
	var heights: Array[float] = []
	var booths: Array = []
	for index in count:
		var group: Array = groups[index]
		var shops: Array = group.filter(func(prop: Dictionary) -> bool: return prop.kind == "shopfront")
		if shops.is_empty():
			continue
		var size: Vector2 = shops[0].size
		var row := floori(float(index) / columns)
		if row == widths.size():
			widths.append(0.0)
			heights.append(0.0)
		widths[row] += size.x
		heights[row] = maxf(heights[row], size.y)
		booths.append(shops[0])
	var tops: Array[float] = []
	var total_height := 0.0
	for row in heights.size():
		if row > 0 and row % 2 == 0:
			total_height += aisle
		tops.append(total_height)
		total_height += heights[row]
	var start_y := (float(room[3]) - total_height) * 0.5
	var result: Array = []
	var x := 0.0
	for index in count:
		var group: Array = groups[index]
		var shop: Dictionary = booths[index]
		var size: Vector2 = shop.size
		var old: Vector2 = shop.centre
		var old_turns := int(shop.get("quarter_turns", 0))
		var row := floori(float(index) / columns)
		if index % columns == 0:
			x = (float(room[2]) - widths[row]) * 0.5
		var y := start_y + tops[row] + (heights[row] - size.y * 0.5 if row % 2 == 0 else size.y * 0.5)
		var centre := Vector2(x + size.x * 0.5, y)
		x += size.x
		var turns := posmod((2 if row % 2 == 0 else 0) - old_turns, 4)
		for prop: Dictionary in group:
			var entry: Dictionary = prop.duplicate(true)
			entry.centre = centre + (Vector2(prop.centre) - old).rotated(turns * PI * 0.5)
			entry.quarter_turns = posmod(int(prop.get("quarter_turns", 0)) + turns, 4)
			result.append(entry)
	for prop: Dictionary in source:
		if str(prop.get("interaction_id", "")) == "port_information" \
				and (not layout.has("information_terminals") or not layout.information_terminals.is_empty()):
			var entry := prop.duplicate(true)
			if compact:
				entry.centre = Vector2(float(cfg.information_at[0]), float(cfg.information_at[1]))
			result.append(entry)
	return result


## Counters close the inside of the kiosk entrance from wall to wall. Terminals face the
## public aisle, slightly ahead of the desk so their own interaction can be selected.
static func _fit_kiosk_counters(source: Array) -> Array:
	var result: Array = source.duplicate(true)
	var cfg: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/port_commerce.json")).kiosk
	for shop: Dictionary in result:
		if str(shop.get("kind", "")) != "shopfront":
			continue
		var service := str(shop.get("service_id", ""))
		if service.is_empty():
			continue
		var subject := str(shop.get("subject", ""))
		var turns := int(shop.get("quarter_turns", 0))
		var front := Vector2.DOWN.rotated(turns * PI * 0.5)
		var right := Vector2.RIGHT.rotated(turns * PI * 0.5)
		var size: Vector2 = shop.size
		var face := size.y * 0.5 - float(cfg.wall_thickness) * 0.5
		for prop: Dictionary in result:
			if str(prop.get("service_id", "")) != service \
					or str(prop.get("subject", "")) != subject:
				continue
			var prop_size: Vector2 = prop.size
			if str(prop.kind) == "service_counter":
				prop.service_label = str(shop.get("service_label", ""))
				var left_end := -(size.x - float(cfg.wall_thickness)) * 0.5
				var right_end := -left_end
				if service in cfg.staff_gate_services:
					left_end = _front_opening_start(result, shop, service, subject, front, right) \
						+ float(cfg.staff_gate_width)
				prop.size = Vector2(right_end - left_end, prop_size.y)
				prop.centre = Vector2(shop.centre) + right * ((left_end + right_end) * 0.5) \
					+ front * (face - prop_size.y * 0.5)
				prop.quarter_turns = turns
			elif str(prop.kind) == "console":
				var offset := size.x * 0.5 - float(cfg.wall_thickness) * 0.5 \
					- prop_size.x * 0.5 - float(cfg.terminal_edge_margin)
				prop.centre = Vector2(shop.centre) + right * offset \
					+ front * (face + float(cfg.terminal_front_projection) - prop_size.y * 0.5)
				prop.quarter_turns = turns
	return result


## Where the front opening of a kiosk starts on its left side, measured along `right` from the
## kiosk centre: the inner edge of the left front wall segment.
static func _front_opening_start(props: Array, shop: Dictionary, service: String,
		subject: String, front: Vector2, right: Vector2) -> float:
	var start := -float(shop.size.x) * 0.5
	for wall: Dictionary in props:
		if str(wall.get("kind", "")) != "shop_wall" or str(wall.get("service_id", "")) != service \
				or str(wall.get("subject", "")) != subject:
			continue
		var offset: Vector2 = Vector2(wall.centre) - Vector2(shop.centre)
		if offset.dot(front) < float(shop.size.y) * 0.5 - 0.3 or offset.dot(right) > -0.1:
			continue
		var turned := int(wall.get("quarter_turns", 0)) % 2 == 1
		var length: float = Vector2(wall.size).y if turned else Vector2(wall.size).x
		start = maxf(start, offset.dot(right) + length * 0.5)
	return start


## Rebuild only reception furniture in the current attached coordinate system.
static func reception(layout: Dictionary, transform: Transform2D) -> Dictionary:
	var local := layout.duplicate(false)
	var public := public_hall(layout)
	local["modules"] = layout.get("modules", []).filter(func(module: Dictionary) -> bool:
		return int(module.id) == public)
	var result := build(local, 0, {})
	_rotate_plan(result, posmod(roundi(transform.get_rotation() / (PI * 0.5)), 4))
	for piece: Dictionary in result.pieces:
		piece.rect[0] += transform.origin.x
		piece.rect[1] += transform.origin.y
	return result


static func _trade_props(factions: Array, compact := false) -> Array:
	var cfg: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/port_commerce.json"))
	# Compact halls own their furniture layout; recorded legacy plans retain the old booths.
	if compact:
		cfg = cfg.duplicate(true)
		cfg.merge(cfg.compact, true)
	var area: Array = cfg.area
	var count := mini(factions.size(), int(cfg.maximum_counters))
	var columns := mini(maxi(1, int(cfg.columns)), maxi(1, count))
	var rows := maxi(1, ceili(float(count) / columns))
	var width := float(cfg.booth_width)
	var height := float(cfg.booth_height)
	var cell_width := width
	var cell_height := height
	var block_width := cell_width * columns
	var block_height := cell_height * rows
	var start := Vector2(float(area[0]) + (float(area[2]) - block_width) * 0.5,
		float(area[1]) + (float(area[3]) - block_height) * 0.5)
	var result: Array = []
	for index in count:
		var faction: Dictionary = factions[index]
		var issuer := str(int(faction.issuer))
		var column := index % columns
		var row := floori(float(index) / columns)
		# Two rows share their rear wall; the upper and lower rows face away from it.
		var turns := 2 if row == 0 else 0
		var angle := float(turns) * PI * 0.5
		var centre := start + Vector2((column + 0.5) * cell_width, (row + 0.5) * cell_height)
		var front := height * 0.5
		result.append({"kind": "shopfront", "centre": centre, "size": Vector2(width, height),
			"quarter_turns": turns, "solid": false, "service_id": "trade",
			"service_label": str(faction.faction), "subject": issuer})
		for wall: Array in [[Vector2(0, -front), Vector2(width, 0.22)],
			[Vector2(-width * 0.5, 0), Vector2(0.22, height)],
			[Vector2(width * 0.5, 0), Vector2(0.22, height)],
			[Vector2(-(width + 2.0) * 0.25, front), Vector2((width - 2.0) * 0.5, 0.22)],
			[Vector2((width + 2.0) * 0.25, front), Vector2((width - 2.0) * 0.5, 0.22)]]:
			result.append({"kind": "shop_wall", "centre": centre + (wall[0] as Vector2).rotated(angle),
				"size": wall[1],
				"quarter_turns": turns, "solid": true, "service_id": "trade", "subject": issuer})
		result.append({"kind": "service_counter",
			"centre": centre + Vector2(0, front - 1.4).rotated(angle),
			"size": Vector2(3.0, 0.8), "solid": true, "service_id": "trade",
			"interaction_id": "trade_clerk_" + issuer, "screen": "delivery_contracts",
			"quarter_turns": turns, "subject": issuer, "action": "screen"})
		result.append({"kind": "console", "centre": centre
			+ Vector2(width * 0.5 - 0.5, front - 1.4).rotated(angle),
			"size": Vector2(0.6, 0.8), "solid": true, "service_id": "trade",
			"interaction_id": "trade_terminal_" + issuer, "screen": "commercial_terminal",
			"quarter_turns": turns, "subject": issuer, "action": "screen"})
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
			for portal: Dictionary in joined.portals:
				portal["at"] = Vector2(portal.at) + shift
				portal["target"] = Vector2(portal.target) + shift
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


static func _rooms_touch(pieces: Array, first: String, second: String) -> bool:
	var a := Rect2()
	var b := Rect2()
	for piece: Dictionary in pieces:
		if piece.piece == first:
			a = Rect2(piece.rect[0], piece.rect[1], piece.rect[2], piece.rect[3])
		elif piece.piece == second:
			b = Rect2(piece.rect[0], piece.rect[1], piece.rect[2], piece.rect[3])
	var shared_y := minf(a.end.y, b.end.y) > maxf(a.position.y, b.position.y)
	var shared_x := minf(a.end.x, b.end.x) > maxf(a.position.x, b.position.x)
	return (shared_y and (is_equal_approx(a.end.x, b.position.x)
		or is_equal_approx(b.end.x, a.position.x))) \
		or (shared_x and (is_equal_approx(a.end.y, b.position.y)
		or is_equal_approx(b.end.y, a.position.y)))


static func _inside(pieces: Array, id: String, edge: Vector2) -> Vector2:
	for piece: Dictionary in pieces:
		if piece.piece == id:
			var r := Rect2(piece.rect[0], piece.rect[1], piece.rect[2], piece.rect[3])
			return edge + (r.get_center() - edge).normalized() * 0.8
	return edge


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
	for portal: Dictionary in plan.portals:
		portal["at"] = _turned_point(portal.at, Vector2.ZERO, turns)
		portal["target"] = _turned_point(portal.target, Vector2.ZERO, turns)
	for mark: Dictionary in plan.dock_markings:
		mark["at"] = _turned_point(mark.at, Vector2.ZERO, turns)
		if mark.has("footprint"):
			mark["footprint"] = _turned_rect(mark.footprint, Vector2.ZERO, turns)
			mark["nose"] = _turned_point(mark.nose, Vector2.ZERO, turns)
