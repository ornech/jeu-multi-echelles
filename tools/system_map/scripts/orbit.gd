extends RefCounted
## Two-body positions (provisional simplification two_body_propagation).
## A point is a PackedFloat64Array [x, y, z] in km, ecliptic J2000: Godot vectors
## are 32-bit and are only used for screen coordinates.


static func eccentric_anomaly(mean_rad: float, e: float) -> float:
	var mean := fposmod(mean_rad, TAU)
	var anomaly := mean if e < 0.8 else PI
	for _iteration in 60:
		var step := (anomaly - e * sin(anomaly) - mean) / (1.0 - e * cos(anomaly))
		anomaly -= step
		if absf(step) < 1e-15:
			break
	return anomaly


static func anomaly_at(orbit: Dictionary, jd: float) -> float:
	var days: float = jd - orbit.epoch_jd_tdb
	var mean: float = orbit.mean_anomaly_deg + orbit.mean_motion_deg_per_day * days
	return eccentric_anomaly(deg_to_rad(fposmod(mean, 360.0)), orbit.e)


## Position relative to the central body at a given eccentric anomaly.
static func point_at(orbit: Dictionary, anomaly: float) -> PackedFloat64Array:
	var a: float = orbit.a_km
	var e: float = orbit.e
	var x := a * (cos(anomaly) - e)
	var y := a * sqrt(1.0 - e * e) * sin(anomaly)

	var peri := deg_to_rad(orbit.peri_arg_deg)
	var x1 := x * cos(peri) - y * sin(peri)
	var y1 := x * sin(peri) + y * cos(peri)

	var inclination := deg_to_rad(orbit.i_deg)
	var y2 := y1 * cos(inclination)
	var z2 := y1 * sin(inclination)

	var node := deg_to_rad(orbit.node_deg)
	return PackedFloat64Array([
		x1 * cos(node) - y2 * sin(node),
		x1 * sin(node) + y2 * cos(node),
		z2,
	])


## Position relative to the star, which is at the origin.
static func position(model: Dictionary, id: String, jd: float) -> PackedFloat64Array:
	var point := PackedFloat64Array([0.0, 0.0, 0.0])
	var current := id
	while current != model.star_id:
		var body: Dictionary = model.bodies[current]
		var relative := point_at(body.orbit, anomaly_at(body.orbit, jd))
		for axis in 3:
			point[axis] += relative[axis]
		current = body.centre
	return point


## Closed line of segments + 1 points (flat x, y, z), relative to the central body.
## The middle point is the body at that date; points are denser around it.
## segments must be even.
static func line(orbit: Dictionary, jd: float, segments: int) -> PackedFloat64Array:
	var start := anomaly_at(orbit, jd)
	var e: float = orbit.e
	# point_at(E) = major * (cos E - e) + minor * sin E: the plane is oriented once.
	var near_side := point_at(orbit, 0.0)
	var far_side := point_at(orbit, PI)
	var quarter := point_at(orbit, PI / 2.0)
	var major := PackedFloat64Array()
	var minor := PackedFloat64Array()
	for axis in 3:
		major.append((near_side[axis] - far_side[axis]) / 2.0)
		minor.append(quarter[axis] + e * major[axis])
	var points := PackedFloat64Array()
	points.resize(3 * (segments + 1))
	for index in segments + 1:
		var t := 2.0 * index / segments - 1.0
		var anomaly := start + PI * t * t * t
		var along := cos(anomaly) - e
		var across := sin(anomaly)
		for axis in 3:
			points[3 * index + axis] = major[axis] * along + minor[axis] * across
	return points
