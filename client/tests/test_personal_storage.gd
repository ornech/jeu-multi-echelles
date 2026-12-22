extends SceneTree

const SIZES: Array[Vector2i] = [Vector2i(1100, 700), Vector2i(1280, 720)]
const PersonalStorage := preload("res://panels/personal_storage_panel.gd")
const Main := preload("res://scripts/main.gd")


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var failed := 0
	if Main._personal_item_is_equipped(1001, null):
		failed += 1
		push_error("An item is not equipped when the projection has no equipped item")
	if not Main._personal_item_is_equipped(1002, 1002):
		failed += 1
		push_error("The equipped item identity should match the projection")
	if Main._personal_item_is_equipped(1001, 1002):
		failed += 1
		push_error("An item with another identity should not appear equipped")
	for size in SIZES:
		var viewport: Window = root
		viewport.size = size
		var panel = PersonalStorage.new()
		var transfers: Array = []
		var equipment: Array = []
		panel.transfer_requested.connect(func(item_id: String, target: String) -> void:
			transfers.append([item_id, target]))
		panel.equip_requested.connect(func(item_id: String) -> void: equipment.append(item_id))
		panel.set_capacities(6, 8)
		panel.configure([
			{"id": "pistol", "designation": "Pistolet", "sprite": "pistolet",
				"description": "Arme de poing.", "owned": true, "use_lines": ["Tir — dégâts 2"]},
			{"id": "uniform", "designation": "Uniforme civil", "sprite": "veste",
				"equipable": true},
		], [])
		viewport.add_child(panel)
		await process_frame
		await process_frame
		var screen := Rect2(Vector2.ZERO, Vector2(size))
		for node in panel.find_children("*", "Control", true, false):
			var control := node as Control
			if control.is_visible_in_tree() and not screen.encloses(control.get_global_rect()):
				failed += 1
				push_error("Personal storage control outside %s at %s" % [size, control.get_global_rect()])
		if viewport.gui_get_focus_owner() == null:
			failed += 1
			push_error("Personal storage has no focus target at %s" % size)
		if not panel.find_children("*", "ScrollContainer", true, false).is_empty():
			failed += 1
			push_error("Personal storage should have no scrollable containers")
		for area: Control in [panel.get("_carried_area"), panel.get("_locker_area")]:
			var area_bounds := area.get_global_rect()
			var grid: Control = area.get("_slots")
			for slot in grid.get_children():
				if not area_bounds.encloses(slot.get_global_rect()):
					failed += 1
					push_error("An item slot does not fit its graphic area at %s" % size)
		var source_slot: Control = panel.get("_carried_area").get("_slots").get_child(0)
		var locker_area: Control = panel.get("_locker_area")
		var icons := source_slot.find_children("*", "TextureRect", true, false)
		if icons.is_empty() or (icons[0] as TextureRect).texture == null:
			failed += 1
			push_error("The item slot did not load its sprite from the inventory sheet")
		source_slot.mouse_entered.emit()
		var detail := "%s\n%s" % [panel.get("_detail_name").text, panel.get("_detail_text").text]
		for expected in ["Pistolet", "Arme de poing.", "Sur soi", "Vous appartient", "Tir — dégâts 2"]:
			if not detail.contains(expected):
				failed += 1
				push_error("The item detail does not show %s: %s" % [expected, detail])
		var locker_bounds := locker_area.get_global_rect()
		var blank_locker_point := Vector2(locker_bounds.end.x - 24, locker_bounds.get_center().y)
		for slot in locker_area.get("_slots").get_children():
			if slot.get_global_rect().has_point(blank_locker_point):
				failed += 1
				push_error("The drop target should exercise empty locker area, outside the slots")
		await _drag_item_to(viewport, source_slot, blank_locker_point)
		if panel.carried_items.size() != 2 or not panel.stored_items.is_empty():
			failed += 1
			push_error("The view changed before the server confirmed a transfer")
		if transfers != [["pistol", "locker"]]:
			failed += 1
			push_error("The drag did not emit the requested transfer")
		var uniform_slot: Control = panel.get("_carried_area").get("_slots").get_child(1)
		var equip_button: Button = uniform_slot.get_child(-1)
		equip_button.pressed.emit()
		if equipment != ["uniform"] or panel.carried_items[1].get("equipped", false):
			failed += 1
			push_error("Equipment intent changed local state before server confirmation")
		panel.configure([{"id": "uniform", "designation": "Uniforme civil",
			"equipable": true, "equipped": true}], [])
		uniform_slot = panel.get("_carried_area").get("_slots").get_child(0)
		equip_button = uniform_slot.get_child(-1)
		if equip_button.text != "Déséquiper":
			failed += 1
			push_error("The equipped state is not reflected in the equipment action")
		equip_button.pressed.emit()
		if equipment != ["uniform", ""]:
			failed += 1
			push_error("The unequip request was not emitted")
		panel.show_notice("Transfert refusé")
		panel.configure([
			{"id": "pistol", "designation": "Pistolet"},
			{"id": "uniform", "designation": "Uniforme civil"},
		], [])
		if panel.carried_items.size() != 2 or not panel.stored_items.is_empty():
			failed += 1
			push_error("The refused response changed the authoritative projection")
		if not str(panel.get("_notice").text).is_empty():
			failed += 1
			push_error("A fresh inventory projection should clear an old refusal notice")
		panel.configure([{"id": "uniform", "designation": "Uniforme civil"}],
			[{"id": "pistol", "designation": "Pistolet"}])
		if panel.carried_items.size() != 1 or panel.stored_items.size() != 1:
			failed += 1
			push_error("The confirmed server projection was not displayed")
		panel.set_transfer_pending(true)
		var target_slot: Control = panel.get("_locker_area").get("_slots").get_child(0)
		if target_slot._can_drop_data(Vector2.ZERO, {"id": "uniform", "source": "carried"}):
			failed += 1
			push_error("A second transfer was available while one was pending")
		var locker: Control = panel.get("_locker_area")
		if locker._can_drop_data(Vector2.ZERO, {"id": "uniform", "source": "carried"}):
			failed += 1
			push_error("The empty locker area accepted a drop while a transfer was pending")
		panel.set_transfer_pending(false)
		var stored: Array[Dictionary] = []
		for index in 7:
			stored.append({"id": "stored_%d" % index, "designation": "Objet"})
		locker.set_items(stored, 8)
		var empty_slot: Control = locker.get("_slots").get_child(7)
		if not empty_slot._can_drop_data(Vector2.ZERO, {"id": "last", "source": "carried"}):
			failed += 1
			push_error("The eighth item should fit in the locker")
		stored.append({"id": "stored_7", "designation": "Objet"})
		locker.set_items(stored, 8)
		empty_slot = locker.get("_slots").get_child(0)
		if empty_slot._can_drop_data(Vector2.ZERO, {"id": "ninth", "source": "carried"}):
			failed += 1
			push_error("The ninth item should not fit in the locker")
		if locker._can_drop_data(Vector2.ZERO, {"id": "ninth", "source": "carried"}):
			failed += 1
			push_error("The locker area accepted a drop beyond its eight-item capacity")
		var hands: Control = panel.get("_carried_area")
		var carried: Array[Dictionary] = []
		for index in 5:
			carried.append({"id": "carried_%d" % index, "designation": "Objet"})
		hands.set_items(carried, 6)
		if not hands._can_drop_data(Vector2.ZERO, {"id": "last", "source": "locker"}):
			failed += 1
			push_error("The sixth item should fit in the hands")
		carried.append({"id": "carried_5", "designation": "Objet"})
		hands.set_items(carried, 6)
		if hands._can_drop_data(Vector2.ZERO, {"id": "seventh", "source": "locker"}):
			failed += 1
			push_error("The hands accepted more items than their limit")
		viewport.remove_child(panel)
		panel.free()
	print("Personal storage layout: %d failure(s)" % failed)
	quit(1 if failed > 0 else 0)


func _drag_item(viewport: Viewport, source: Control, target: Control) -> void:
	var target_rect := target.get_global_rect()
	await _drag_item_to(viewport, source, target_rect.get_center())


func _drag_item_to(viewport: Viewport, source: Control, target_point: Vector2) -> void:
	var source_rect := source.get_global_rect()
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.position = source_rect.get_center()
	viewport.push_input(press, true)
	await process_frame
	var motion := InputEventMouseMotion.new()
	motion.position = target_point
	motion.relative = target_point - source_rect.get_center()
	motion.screen_relative = motion.relative
	motion.button_mask = MOUSE_BUTTON_MASK_LEFT
	viewport.push_input(motion, true)
	await process_frame
	var release := InputEventMouseButton.new()
	release.button_index = MOUSE_BUTTON_LEFT
	release.pressed = false
	release.position = target_point
	viewport.push_input(release, true)
	await process_frame
	await process_frame
