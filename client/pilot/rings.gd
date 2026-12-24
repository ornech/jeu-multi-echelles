extends MeshInstance3D
## The rings of a body in the windshield (specs/noyau/vue-pilote.md, 3.5), from data/rings.json:
## a flat disc in the frame of the body, whose radius is 1, and the shadow it casts on the body.

## Points of the radial profile.
const POINTS := 4096
## The share of its light a ring loses where it is the thinnest of its band.
const DULLER := 0.22

## Laid over the surface of the body.
var shadow := ShaderMaterial.new()
var _material := ShaderMaterial.new()


func _init(entry: Dictionary, grain_km: Array, radius_m: float, ambient: Color) -> void:
	var bands: Array = entry.bands
	var inner := INF
	var outer := 0.0
	for band: Dictionary in bands:
		inner = minf(inner, float(band.from_km))
		outer = maxf(outer, float(band.to_km))
	var texture := ImageTexture.create_from_image(
			profile(bands, grain_km, float(entry.gain), inner, outer))
	_material.shader = preload("res://pilot/rings.gdshader")
	shadow.shader = preload("res://pilot/ring_shadow.gdshader")
	# The shadow on the ground is drawn before the rings that pass in front of it.
	shadow.render_priority = -1
	for material: ShaderMaterial in [_material, shadow]:
		material.set_shader_parameter("profile", texture)
		material.set_shader_parameter("inner", inner * 1000.0 / radius_m)
		material.set_shader_parameter("outer", outer * 1000.0 / radius_m)
	_material.set_shader_parameter("ambient", ambient)
	var disc := PlaneMesh.new()
	disc.size = Vector2.ONE * 2.0 * outer * 1000.0 / radius_m
	disc.material = _material
	mesh = disc
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF


## The Sun is towards `sunward` in the frame of the body.
func light(sunward: Vector3) -> void:
	_material.set_shader_parameter("sunward", sunward)
	shadow.set_shader_parameter("sunward", sunward)


## From `inner` to `outer` in km, the colour of the rings and the share of the light they stop
## straight through; a ring narrower than a point fills its share of it.
static func profile(bands: Array, grain_km: Array, gain: float, inner: float,
		outer: float) -> Image:
	var image := Image.create(POINTS, 1, false, Image.FORMAT_RGBA8)
	var step := (outer - inner) / POINTS
	var noise := FastNoiseLite.new()
	noise.noise_type = FastNoiseLite.TYPE_SIMPLEX
	noise.fractal_type = FastNoiseLite.FRACTAL_NONE
	noise.frequency = 1.0
	# The gaps keep the colour of a ring, so none turns black at its edge.
	image.fill(Color(Color(str(bands[0].colour)), 0.0))
	for band: Dictionary in bands:
		var from := float(band.from_km)
		var to := float(band.to_km)
		var colour := Color(str(band.colour))
		for point in range(maxi(floori((from - inner) / step), 0),
				mini(ceili((to - inner) / step), POINTS)):
			var start := inner + point * step
			var share := (minf(to, start + step) - maxf(from, start)) / step
			if share <= 0.0:
				continue
			var grain := 0.5
			for octave in grain_km.size():
				grain += noise.get_noise_2d(start / float(grain_km[octave]), octave * 50.0) \
						* 0.5 / (octave + 1)
			grain = clampf(grain, 0.0, 1.0)
			var depth := lerpf(float(band.depth[0]), float(band.depth[1]), grain)
			var before := image.get_pixel(point, 0).a
			image.set_pixel(point, 0, Color(colour.darkened((1.0 - grain) * DULLER),
					minf(before + share * (1.0 - exp(-depth * gain)), 1.0)))
	image.generate_mipmaps()
	return image


## The turn that lays the equator of a body in its plane: the pole at `ascension` and
## `declination`, in degrees (J2000), seen from the common plane of the windshield.
static func tilt(ascension: float, declination: float) -> Basis:
	var equatorial := Vector3(cos(deg_to_rad(declination)) * cos(deg_to_rad(ascension)),
			cos(deg_to_rad(declination)) * sin(deg_to_rad(ascension)), sin(deg_to_rad(declination)))
	var ecliptic := equatorial.rotated(Vector3.RIGHT, -deg_to_rad(23.4392911))
	return Basis(Quaternion(Vector3.UP, Vector3(ecliptic.x, ecliptic.z, -ecliptic.y)))
