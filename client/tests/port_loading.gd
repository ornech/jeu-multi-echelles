extends SceneTree
## Loading and unloading on foot at a real dock, for every vessel with a cargo ramp: the character
## walks out of the hold to each container, the carrier brings the new ones and fetches the
## delivered ones (specs/noyau/conteneurs.md, R17, CT-T13, CT-T15 to CT-T17).

const Aboard := preload("res://deck/aboard_view.gd")
const Texts := preload("res://scripts/texts.gd")
const FOLDER := "res://interieurs"
const STEP := 1.0 / 30.0

var failures := 0


func check(condition: bool, message: String) -> void:
	if not condition:
		failures += 1
		printerr("FAIL " + message)


func _init() -> void:
	run()


func run() -> void:
	await process_frame
	var fixture: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	var tried := 0
	for file in DirAccess.get_files_at(FOLDER):
		if file.ends_with(".tscn"):
			var interior: Node = (load(FOLDER.path_join(file)) as PackedScene).instantiate()
			var view := _docked(fixture, interior.aboard_plan(), file.get_basename())
			if view._loading_ground() != null and view._slot_count() > 0:
				tried += 1
				_load_and_unload(view, file.get_basename())
			view.free()
			interior.free()
	check(tried > 0, "at least one vessel has a cargo ramp")
	print("Loading ground: %d vessels, %d failures" % [tried, failures])
	quit(1 if failures else 0)


var _message := {}


func _docked(fixture: Dictionary, plan: Dictionary, name: String) -> Aboard:
	var view := Aboard.new()
	view.texts = Texts.new()
	root.add_child(view)
	view.set_process(false)
	view.take_port_layout(fixture.port)
	_message = fixture.aboard.duplicate(true)
	_message.merge({"plan": plan, "vessel_class": "vessel_class." + name, "crew": [], "cargo": [],
			"drop_zone": [], "handling": []}, true)
	view.receive(_message)
	view.take_systems({"state": "on", "tick": 1, "vessel": {"berth": str(fixture.port.layout.name)}})
	return view


func _container(id: int, destination: String) -> Dictionary:
	return {"id": id, "quantity_kg": 9000, "capacity_kg": 10000, "contract": 3,
			"destination": destination}


func _walk(view: Aboard, to: Vector2, seconds := 20.0) -> void:
	for step in int(seconds / STEP):
		if view.position_m.distance_to(to) < 0.12:
			return
		view.advance(STEP, (to - view.position_m).normalized())


func _load_and_unload(view: Aboard, name: String) -> void:
	var ground := view._loading_ground()
	var hatch: Dictionary = view._cargo_hatches()[0]
	var gate: Vector2 = hatch.rect.get_center()
	var outward := ground.outward
	var count := view._slot_count()
	view.receive(_message)
	var staged := []
	for id in range(41, 41 + count):
		staged.append(_container(id, "Elsewhere"))
	_message.drop_zone = staged
	view.receive(_message)
	check(view._resting_crates().is_empty() and view._carrier.working(),
			"%s: the new containers come by the carrier" % name)
	check(view.drop_zone_points().size() == count, "%s: one place per container" % name)
	for step in int(count * 60.0 / STEP):
		view._carrier.advance(STEP, Vector2.INF)
	check(not view._carrier.working() and view._resting_crates().size() == count,
			"%s: the carrier set them all down and left" % name)
	var size := view._crate_size_m()
	for point in view.drop_zone_points():
		var rect := Rect2(point - size * 0.5, size)
		check(not rect.intersects(ground.pad), "%s: no container on the delivery pad" % name)
		for piece: Dictionary in view.plan.pieces:
			check(not rect.intersects(piece.rect), "%s: %s stands in %s" % [name, rect, piece.piece])
	# Out of the hold through the open ramp, then up to each container.
	view._request_ramp()
	view.ramp = 2
	view.outside = false
	view.position_m = gate - outward * 1.2
	_walk(view, gate + outward * 1.3)
	check(view.outside, "%s: the character leaves by the ramp" % name)
	var foot := gate + outward * 2.3
	for index in count:
		_walk(view, foot)
		check(view.position_m.distance_to(foot) < 0.2, "%s: foot of the ramp %s, at %s"
				% [name, foot, view.position_m])
		var row: Vector2 = view.drop_zone_points()[index]
		_walk(view, foot + (row - foot) * ground.across, 4.0)
		check(view._staged_near() == index, "%s: container %d at %s is out of reach from %s"
				% [name, index, row, view.position_m])
		check(view.interaction_near().get("action", "") == "pickup", "%s: E takes it" % name)
	# One goes, the others keep their place.
	var places := view.drop_zone_points()
	_message.cargo = [_container(41, "Elsewhere")]
	_message.cargo[0].slot = 1
	_message.drop_zone = staged.slice(1)
	view.receive(_message)
	check(view.drop_zone_points() == places.slice(1), "%s: the containers left keep their place" % name)
	# The same one delivered here: on the pad, confirmed, then fetched.
	_message.cargo[0].destination = view.dock_name
	view.receive(_message)
	view.carrying_container = 41
	_walk(view, foot)
	var beside: float = (ground.pad.get_center() - foot).dot(ground.across)
	_walk(view, foot + ground.across * beside, 30.0)
	_walk(view, ground.pad.get_center(), 6.0)
	check(view.interaction_near().get("action", "") == "delivery", "%s: E delivers on the pad, at %s"
			% [name, view.position_m])
	view._presume_delivery(41)
	check(ground.pad.has_point(view._staging.spot(41)), "%s: it is set down on the pad" % name)
	check(not view._carrier.fetches(41), "%s: nothing is fetched before the answer" % name)
	view.delivery_result({"type": "intent.result", "outcome": "accepted", "container": 41})
	check(view._carrier.fetches(41), "%s: the carrier comes for it" % name)
	_message.cargo = []
	view.receive(_message)
	view.receive(_message)
	check(view._resting_crates().any(func(crate: Dictionary) -> bool: return crate.item.id == 41),
			"%s: it stays on the pad until the carrier has it" % name)
	# It waits for whoever stands on its way, then works once the way is clear.
	var on_its_way: Vector2 = ground.pad.get_center()
	for step in int(60.0 / STEP):
		view._carrier.advance(STEP, on_its_way)
	check(view._carrier.fetches(41), "%s: the carrier waits for the character" % name)
	view.position_m = gate
	for step in int(60.0 / STEP):
		view._carrier.advance(STEP, view.position_m)
	check(not view._carrier.working() and view._resting_crates().size() == count - 1,
			"%s: the delivered container is gone" % name)
