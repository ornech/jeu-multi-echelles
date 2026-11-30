extends RefCounted
## Orientation of a body at a date (specs/noyau/carte-textures.md, 3.2). The body
## axes are three PackedFloat64Array [x, y, z] in ecliptic J2000: x at the prime
## meridian on the equator, z along the north pole. Coordinates on the body are
## planetocentric latitude and east longitude. No display node here.

const J2000_JD := 2451545.0
const DAYS_PER_CENTURY := 36525.0


## A body without a published orientation has its pole toward ecliptic north and
## does not turn (provisional simplification unknown_orientation).
static func is_published(model: Dictionary, id: String) -> bool:
	var rotation: Variant = model.bodies[id].get("rotation")
	return rotation is Dictionary and rotation.has("meridian_deg")


static func axes(model: Dictionary, id: String, jd: float) -> Array:
	if not is_published(model, id):
		return [PackedFloat64Array([1, 0, 0]), PackedFloat64Array([0, 1, 0]),
				PackedFloat64Array([0, 0, 1])]
	var rotation: Dictionary = model.bodies[id].rotation
	var days := jd - J2000_JD
	var centuries := days / DAYS_PER_CENTURY
	var node := deg_to_rad(_polynomial(rotation.pole_ra_deg, centuries) + 90.0)
	var tilt := deg_to_rad(90.0 - _polynomial(rotation.pole_dec_deg, centuries))
	var turn := deg_to_rad(fposmod(_polynomial(rotation.meridian_deg, days), 360.0))
	var obliquity := deg_to_rad(model.obliquity_arcsec / 3600.0)
	var found: Array = []
	for unit in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]:
		var vector := PackedFloat64Array(unit)
		# Rz(node) Rx(tilt) Rz(turn) to the equator, then to the ecliptic.
		vector = _about(vector, 2, turn)
		vector = _about(vector, 0, tilt)
		vector = _about(vector, 2, node)
		found.append(_about(vector, 0, -obliquity))
	return found


## Components of an ecliptic vector on the body axes.
static func to_body(body_axes: Array, vector: PackedFloat64Array) -> PackedFloat64Array:
	var found := PackedFloat64Array()
	for axis in body_axes:
		found.append(axis[0] * vector[0] + axis[1] * vector[1] + axis[2] * vector[2])
	return found


## [latitude, east longitude from 0 to 360] in degrees of a unit body vector.
static func lat_lon(vector: PackedFloat64Array) -> PackedFloat64Array:
	var longitude := fposmod(rad_to_deg(atan2(vector[1], vector[0])), 360.0)
	if longitude > 360.0 - 1e-9:
		longitude = 0.0
	return PackedFloat64Array([rad_to_deg(asin(clampf(vector[2], -1.0, 1.0))), longitude])


static func _polynomial(coefficients: Array, value: float) -> float:
	return coefficients[0] + (coefficients[1] + coefficients[2] * value) * value


## A vector turned by an angle about one of the three axes.
static func _about(vector: PackedFloat64Array, axis: int, angle: float) -> PackedFloat64Array:
	var i := (axis + 1) % 3
	var j := (axis + 2) % 3
	var turned := vector.duplicate()
	turned[i] = cos(angle) * vector[i] - sin(angle) * vector[j]
	turned[j] = sin(angle) * vector[i] + cos(angle) * vector[j]
	return turned
