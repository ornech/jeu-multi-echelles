extends SceneTree
const PortPlan = preload("res://deck/port_plan.gd")
const DeckPlan = preload("res://deck/deck_plan.gd")
const WalkGrid = preload("res://deck/walk_grid.gd")
const Passers = preload("res://deck/port_passers.gd")
var failures := 0
func _initialize() -> void:
	call_deferred("run")
func run() -> void:
	for module_name: String in ["compact_clinique", "clinique"]:
		var layout := {"public_hall": 0, "modules": [{"id": 0, "module": module_name, "function": "clinique", "role": "service", "rect": [0,0,9000,8000], "joints": []}]}
		var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://data/bord.json"))
		var plan := DeckPlan.new(PortPlan.build(layout, 0, {}), settings)
		if plan.pieces.size() != 1 or not plan.doors.is_empty():
			failures += 1
			printerr("clinic remains a single place")
		if plan.pieces[0].look.floor != "clinic_floor":
			failures += 1
		var chairs := 0
		var plants := 0
		var boundaries := 0
		var partitions := 0
		var scope_count := 0
		var bed_count := 0
		for prop: Dictionary in plan.props:
			if prop.kind == "clinic_wait":
				chairs += 1
				var room_rect: Rect2 = plan.piece_named("port_0_room").rect
				var x: float = (prop.rect as Rect2).get_center().x - room_rect.position.x
				if x > 1.5 and x < (2.0 if module_name == "compact_clinique" else 3.0) - 0.7:
					failures += 1
			if prop.kind == "clinic_plant":
				plants += 1
			if prop.kind == "clinic_boundary":
				boundaries += 1
			if prop.kind == "clinic_partition":
				partitions += 1
			if prop.kind == "clinic_scope":
				scope_count += 1
			if prop.kind == "clinic_bed":
				bed_count += 1
				var room_rect: Rect2 = plan.piece_named("port_0_room").rect
				if (prop.rect as Rect2).position.y - room_rect.position.y > 0.7 and (prop.rect as Rect2).end.y - room_rect.position.y < room_rect.size.y - 0.7:
					failures += 1
			if prop.kind in ["lockers", "desk", "console"]:
				failures += 1
		if scope_count != bed_count or bed_count != 4 or chairs != 8 or partitions != 2 or plants != 2 or boundaries != 1:
			failures += 1
		var grid := WalkGrid.new(plan, 0.1)
		var passers := Passers.new()
		passers.configure(plan, grid, layout)
		root.add_child(passers)
		if passers._clinic.get_child_count() != 2:
			failures += 1
			printerr("exactly one doctor and one nurse")
		if passers._clinic.rooms.get("port_0_room",{}).get("seats",[]).size() != 8:
			failures += 1
			printerr("all eight waiting chairs must be usable")
		passers.sync([{"slot":0,"room":"port_0_room","alive":true}], {})
		var entrance: Rect2 = plan.piece_named("port_0_room").rect
		passers.avatar_of(0).position = (entrance.position + Vector2(0.8, entrance.size.y * 0.5)) * 96.0
		passers._people[0].path = PackedVector2Array()
		passers._enter_clinic(0, passers._people[0])
		if not passers._clinic.visits.has(0) or not passers._people[0].path.is_empty():
			failures += 1
			printerr("entry assigns an available waiting chair immediately")
		var phases := {}
		var slept := false
		var woke := false
		for frame in 3600:
			passers.advance(1.0 / 30.0)
			while passers.paths_pending():
				await process_frame
			var actor = passers.avatar_of(0)
			if passers._clinic.visits.has(0):
				phases[passers._clinic.visits[0].phase] = true
			if actor.pose == "patient":
				slept = true
			elif slept:
				woke = true
		print(module_name, phases)
		if not slept or not woke or not phases.has("fetch") or not phases.has("escort") or not phases.has("care"):
			failures += 1
			printerr(module_name, " rest cycle incomplete")
		var PlayerAvatar = preload("res://deck/avatar.gd")
		var player = PlayerAvatar.new()
		root.add_child(player)
		var available: Array = passers.available_clinic_seats("port_0_room")
		if available.is_empty():
			failures += 1
		else:
			var player_seat: Dictionary = passers.reserve_clinic_seat("port_0_room", str(available[0].key), player)
			if player_seat.is_empty():
				failures += 1
			else:
				player.position = Vector2(player_seat.centre) * 96.0
				player.seated = true
				var called := false
				for tick in 2400:
					passers.advance(1.0 / 30.0)
					if str(passers.clinic_player_state().get("phase", "")) == "player_follow":
						called = true
						break
				if not called:
					failures += 1
					printerr("doctor calls the waiting player")
				else:
					passers.clinic_player_stand()
					player.seated = false
					var reserved: Vector2 = passers.clinic_player_lie()
					if not reserved.is_finite():
						failures += 1
					else:
							player.position = reserved * 96.0
							var cared := false
							for tick in 2400:
								passers.advance(1.0 / 30.0)
								if str(passers.clinic_player_state().get("phase", "")) == "player_done":
									cared = true
									break
							if not cared:
								failures += 1
								printerr("nurse completes player care")
							passers.clinic_player_stand()
		player.free()
		passers.free()
		await process_frame
	print("clinic failures: ", failures)
	quit(failures)
