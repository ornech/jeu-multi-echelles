extends RefCounted
## Geometry of a textured disc (specs/noyau/carte-textures.md, 3.5): the sphere in
## perspective, in a frame whose z goes from the camera to the centre of the body.
## A point of the disc is given from -1 to 1, x to the right and y up; k is the
## distance of the centre in radii. shaders/globe.gdshader computes the same. No
## display node here.

const MapView := preload("res://scripts/map_view.gd")
const Orientation := preload("res://scripts/orientation.gd")


## Outward unit normal of the sphere seen at a point of the disc, or an empty
## array outside the disc.
static func normal_at(x: float, y: float, k: float) -> PackedFloat64Array:
	if x * x + y * y > 1.0:
		return PackedFloat64Array()
	# Tangent of the half angle under which the sphere is seen.
	var tangent := 1.0 / sqrt(k * k - 1.0)
	var length := sqrt((x * x + y * y) * tangent * tangent + 1.0)
	var ray := [x * tangent / length, y * tangent / length, 1.0 / length]
	var across: float = ray[0] * ray[0] + ray[1] * ray[1]
	# Half the chord; written so that large distances lose no precision.
	var half := sqrt(maxf(0.0, 1.0 - k * k * across))
	return PackedFloat64Array([
		ray[0] * (k * ray[2] - half),
		ray[1] * (k * ray[2] - half),
		-k * across - half * ray[2],
	])


## Point of the disc where a visible point of the sphere is seen.
static func to_disc(normal: PackedFloat64Array, k: float) -> PackedFloat64Array:
	var scale := sqrt(k * k - 1.0) / (k + normal[2])
	return PackedFloat64Array([normal[0] * scale, normal[1] * scale])


## What the disc of a body needs: {"k", "frame": the local axes in body
## coordinates, "sun": its direction in body coordinates, "night"}.
static func disc(state: RefCounted, view: Dictionary, id: String) -> Dictionary:
	var at: PackedFloat64Array = state.position(id)
	var centre: PackedFloat64Array = state.centre()
	var seen := MapView.view_coordinates(
			view, at[0] - centre[0], at[1] - centre[1], at[2] - centre[2])
	var distance := sqrt(seen[0] ** 2 + seen[1] ** 2 + seen[2] ** 2)
	var forward := PackedFloat64Array(
			[seen[0] / distance, seen[1] / distance, seen[2] / distance])
	var right := _unit_without(PackedFloat64Array([1, 0, 0]), [forward])
	var up := _unit_without(PackedFloat64Array([0, 1, 0]), [forward, right])
	var axes: Array = Orientation.axes(state.model, id, state.jd)
	var frame: Array = []
	for local in [right, up, forward]:
		var ecliptic := PackedFloat64Array()
		for axis in 3:
			ecliptic.append(local[0] * view.right[axis] + local[1] * view.up[axis]
					+ local[2] * view.forward[axis])
		frame.append(Orientation.to_body(axes, ecliptic))
	# The star is at the origin and lights itself.
	var sun := PackedFloat64Array([0, 0, 0])
	var night := 1.0
	if id != state.model.star_id:
		var away := sqrt(at[0] ** 2 + at[1] ** 2 + at[2] ** 2)
		sun = Orientation.to_body(axes,
				PackedFloat64Array([-at[0] / away, -at[1] / away, -at[2] / away]))
		night = state.surfaces.night_brightness
	return {"k": distance / state.radius_km(id), "frame": frame, "sun": sun, "night": night}


## A local vector in the coordinates of the body.
static func to_body_point(found: Dictionary, local: PackedFloat64Array) -> PackedFloat64Array:
	var point := PackedFloat64Array([0, 0, 0])
	for column in 3:
		for axis in 3:
			point[axis] += found.frame[column][axis] * local[column]
	return point


## [u, v] in an equirectangular image whose middle is at the given longitude.
static func uv(latitude: float, longitude: float, centre: float) -> PackedFloat64Array:
	return PackedFloat64Array(
			[fposmod(0.5 + (longitude - centre) / 360.0, 1.0), 0.5 - latitude / 180.0])


## Share of the full brightness at a point, both vectors being unit ones.
static func lit(normal: PackedFloat64Array, sun: PackedFloat64Array, night: float) -> float:
	var facing := normal[0] * sun[0] + normal[1] * sun[1] + normal[2] * sun[2]
	return night + (1.0 - night) * maxf(0.0, facing)


## The part of a vector orthogonal to unit vectors, made unit.
static func _unit_without(vector: PackedFloat64Array, others: Array) -> PackedFloat64Array:
	var found := vector.duplicate()
	for other in others:
		var along: float = found[0] * other[0] + found[1] * other[1] + found[2] * other[2]
		for axis in 3:
			found[axis] -= along * other[axis]
	var length := sqrt(found[0] ** 2 + found[1] ** 2 + found[2] ** 2)
	for axis in 3:
		found[axis] /= length
	return found
