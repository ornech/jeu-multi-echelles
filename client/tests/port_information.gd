extends SceneTree

const Scene := preload("res://scripts/port_information.tscn")
const Texts := preload("res://scripts/texts.gd")
const Signs := preload("res://deck/port_signs.tscn")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var kiosk := Scene.instantiate()
	kiosk.texts = Texts.new()
	kiosk.configure({"id": "Essai", "lift": [0, 1], "modules": [
		{"id": 0, "function": "hall", "dock_number": null,
			"rect": [0, 0, 32000, 28000],
			"joints": []},
		{"id": 1, "function": "galerie", "dock_number": null,
			"rect": [32000, 12000, 12000, 4000],
			"joints": [{"peer": 2}]},
		{"id": 2, "function": "sas", "dock_number": 4,
			"rect": [44000, 12000, 12000, 4000], "joints": []},
	], "hall_services": ["police", "capitainerie"]},
		[{"dock": 4, "name": "Transit", "registration": "PI-42"}], "port_0_room", 4)
	root.add_child(kiosk)
	var signs := Signs.instantiate()
	signs.configure(kiosk.layout, kiosk.texts)
	root.add_child(signs)
	await process_frame
	var map: Control = kiosk._map
	assert(map.layout.modules.size() == 3)
	assert(map.current_room == "port_0_room")
	assert(kiosk._tabs.get_tab_count() == 3)
	assert(kiosk._room_module("port_2_room") == 2)
	kiosk._show_dock(4)
	assert(map.selected_module == 2)
	assert(map.route == [0, 1, 2])
	assert(kiosk._known("") == "Non communiqué")
	kiosk.update_vessels([{"dock": 4, "name": "Transit", "registration": "PI-43"}])
	assert(kiosk.vessels[0].registration == "PI-43")
	kiosk.queue_free()
	signs.queue_free()
	print("port information: OK")
	quit()
