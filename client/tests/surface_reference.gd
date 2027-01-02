extends SceneTree

const Flight := preload("res://pilot/mfd/flight.gd")
const FlightSuite := preload("res://tests/flight_suite.gd")
const NavPage := preload("res://pilot/mfd/nav_page.gd")
const SkyState := preload("res://pilot/sky_state.gd")
const FLIGHTS := "res://tests/flights.json"

var failures := 0


func _initialize() -> void:
	var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(FLIGHTS))
	var sky := SkyState.new()
	sky.take_sky(data.sky)
	var flight := {"from": "Colonie de Cérès", "to": "Colonie d'Ahuna",
			"from_body": "body.ceres", "to_body": "body.ceres"}
	check(Flight.is_surface_flight(sky, flight), "Cérès–Ahuna is a surface flight")
	var ahuna := sky.dock_named("Colonie d'Ahuna")
	var first := Vector2.ZERO
	for index in 3:
		var time := float(index) * 1_800_000.0
		var target := sky.place(ahuna, time)
		var raw := PackedFloat64Array([target[0], target[1], target[2], target[3], 3.0, 4.0])
		var surface := Flight.surface_motion(sky, "body.ceres", raw, time)
		if index == 0:
			first = surface.position
		else:
			check(surface.position.distance_to(first) < 0.1,
					"Ahuna remains fixed in the surface frame")
		check(surface.velocity.length() < 0.001, "a moored vessel is still in the surface frame")
		check(is_equal_approx(surface.thrust.length(), 5.0),
				"physical thrust is rotated, not replaced by apparent acceleration")
	check(not Flight.is_surface_flight(sky, {"from_body": "body.ceres", "to_body": "body.earth"}),
			"different bodies stay inertial")
	var trips: Array = data.get("trips", {}).get("hop", [])
	var sample: Dictionary = trips[1]
	var retained: Dictionary = sample.get("flight", {})
	sky.take_pilot({"state": "on", "time_ms": retained.departure_ms, "frame": "body.earth",
			"flight": retained, "vessel": {}}, 0)
	check(sky.last_flight.get("departure_ms") == retained.get("departure_ms"),
			"active flight is retained")
	sky.take_pilot({"state": "on", "time_ms": retained.arrival_ms + 1, "frame": "body.earth",
			"vessel": {"berth": retained.to}}, 1)
	check(sky.last_flight.get("arrival_ms") == retained.get("arrival_ms"),
			"completed flight remains retained after docking")
	sky.clear_last_flight()
	check(sky.last_flight.is_empty(), "voluntary reset clears the retained flight")
	check(FlightSuite.new().run() == 0, "existing flight representations remain coherent")
	print("surface reference: %d failure(s)" % failures)
	quit(1 if failures > 0 else 0)


func check(value: bool, label: String) -> void:
	if not value:
		failures += 1
		push_error("FAIL: " + label)
